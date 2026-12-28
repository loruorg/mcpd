//! The outbox and its sender, against a receiver that listens on a real port.

use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::Router;
use mcpd_server::mail::{MailConfig, Outbox};
use mcpd_server::outbound::{self, Channel, Destination, Event, Phase, WEBHOOK_SECRET};
use mcpd_server::{AppState, ServerConfig};
use mcpd_store::project_documents::{self, Expected};
use mcpd_store::{Delivery, DeliveryQuery, DeliveryState, SqliteStore, Store};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use time::{Duration, OffsetDateTime};

const KEY: &str = "0123456789abcdef0123456789abcdef";

fn temp_db() -> std::path::PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let stamp = OffsetDateTime::now_utc().unix_timestamp_nanos();
    let dir = std::env::temp_dir().join(format!("mcpd-outbound-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)))
}

async fn state(config: ServerConfig) -> AppState {
    let store = SqliteStore::open(temp_db(), 2).expect("open the store");
    store.migrate().await.expect("migrate the store");
    AppState::new(Arc::new(store) as Arc<dyn Store>, config)
}

fn config() -> ServerConfig {
    ServerConfig { secret_keys: vec![KEY.to_owned()], ..ServerConfig::default() }
}

/// What a receiver was sent, and what it answers.
#[derive(Default)]
struct Receiver {
    got: Mutex<Vec<(HeaderMap, String)>>,
    answers: Mutex<Vec<StatusCode>>,
}

impl Receiver {
    /// Start one that gives `answers` in order and then 200.
    async fn start(answers: &[StatusCode]) -> (Arc<Self>, String) {
        let r = Arc::new(Self::default());
        *r.answers.lock().unwrap() = answers.iter().rev().copied().collect();
        let app = Router::new()
            .route(
                "/hook",
                post(|Shared(r): Shared<Arc<Receiver>>, h: HeaderMap, body: String| async move {
                    r.got.lock().unwrap().push((h, body));
                    r.answers.lock().unwrap().pop().unwrap_or(StatusCode::OK)
                }),
            )
            .with_state(Arc::clone(&r));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/hook", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (r, url)
    }

    fn bodies(&self) -> Vec<Value> {
        let got = self.got.lock().unwrap();
        got.iter().map(|(_, b)| serde_json::from_str(b).expect("a JSON body")).collect()
    }
}

fn event(id: &str) -> Event {
    Event {
        id: id.to_owned(),
        kind: "monitor.tripped".to_owned(),
        at: OffsetDateTime::now_utc(),
        summary: "Error rate is above 0.1".to_owned(),
        detail: None,
        link: None,
        subject: "monitor:errors".to_owned(),
        phase: Phase::Open,
        data: json!({ "value": 0.4 }),
    }
}

async fn save(state: &AppState, project: &str, id: &str, channel: Channel) {
    let d = Destination { name: id.to_owned(), channel };
    let store = state.store.as_ref();
    project_documents::put(store, project, id, &d, Expected::Absent, None).await.expect("save");
}

async fn listed(state: &AppState, project: &str) -> Vec<Delivery> {
    let q = DeliveryQuery { project: project.to_owned(), limit: 50, ..Default::default() };
    state.store.list_deliveries(&q).await.expect("list")
}

fn soon() -> OffsetDateTime {
    OffsetDateTime::now_utc() + Duration::seconds(1)
}

#[tokio::test]
async fn a_signed_webhook_arrives_once_and_its_signature_checks_out() {
    let s = state(config()).await;
    let (receiver, url) = Receiver::start(&[]).await;
    let secret = s.notifications.sealer.seal("shop", WEBHOOK_SECRET, "whsec").unwrap();
    save(&s, "shop", "ops", Channel::Webhook { url, secret: Some(secret) }).await;

    let ids = outbound::enqueue(&s, "shop", "ops", &event("e1")).await.unwrap();
    let again = outbound::enqueue(&s, "shop", "ops", &event("e1")).await.unwrap();
    assert_eq!(ids, again, "one event to one destination is one delivery");
    assert_eq!(outbound::send_due(&s, soon()).await, 1);
    assert_eq!(outbound::send_due(&s, soon()).await, 0, "a delivered row is not due again");

    let (headers, body) = receiver.got.lock().unwrap()[0].clone();
    let header = headers[outbound::SIGNATURE_HEADER].to_str().unwrap().to_owned();
    let (t, v1) = header.strip_prefix("t=").unwrap().split_once(",v1=").unwrap();
    let key = aws_lc_rs::hmac::Key::new(aws_lc_rs::hmac::HMAC_SHA256, b"whsec");
    aws_lc_rs::hmac::verify(&key, format!("{t}.{body}").as_bytes(), &hex::decode(v1).unwrap())
        .expect("the receiver can check the signature");
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!((&body["id"], &body["project"]), (&json!("e1"), &json!("shop")));
    assert_eq!(listed(&s, "shop").await[0].state, DeliveryState::Delivered);
}

#[tokio::test]
async fn a_failed_delivery_waits_and_is_tried_again() {
    let s = state(config()).await;
    let (receiver, url) = Receiver::start(&[StatusCode::BAD_GATEWAY]).await;
    save(&s, "shop", "ops", Channel::Webhook { url, secret: None }).await;
    outbound::enqueue(&s, "shop", "ops", &event("e1")).await.unwrap();

    outbound::send_due(&s, soon()).await;
    let d = listed(&s, "shop").await.remove(0);
    assert_eq!((d.state, d.attempts), (DeliveryState::Pending, 1));
    assert!(d.last_error.unwrap().contains("502"));
    assert_eq!(outbound::send_due(&s, soon()).await, 0, "it waits for its next attempt");

    outbound::send_due(&s, OffsetDateTime::now_utc() + Duration::minutes(1)).await;
    let d = listed(&s, "shop").await.remove(0);
    assert_eq!((d.state, d.attempts, d.last_error), (DeliveryState::Delivered, 2, None));
    let ids: Vec<Value> = receiver.bodies().into_iter().map(|b| b["id"].clone()).collect();
    assert_eq!(ids, ["e1", "e1"], "both attempts carry one id");
}

#[tokio::test]
async fn a_delivery_dies_when_its_attempts_are_spent_or_it_is_refused() {
    let s = state(config()).await;
    let (_down, down) = Receiver::start(&[StatusCode::INTERNAL_SERVER_ERROR; 20]).await;
    let (_no, no) = Receiver::start(&[StatusCode::BAD_REQUEST]).await;
    save(&s, "shop", "down", Channel::Webhook { url: down, secret: None }).await;
    save(&s, "shop", "no", Channel::Webhook { url: no, secret: None }).await;
    save(&s, "shop", "gone", Channel::Webhook { url: "http://127.0.0.1:9/".into(), secret: None })
        .await;
    for d in ["down", "no", "gone"] {
        outbound::enqueue(&s, "shop", d, &event("e1")).await.unwrap();
    }
    project_documents::delete::<Destination, _>(s.store.as_ref(), "shop", "gone").await.unwrap();

    let mut now = soon();
    for _ in 0..12 {
        outbound::send_due(&s, now).await;
        now += Duration::days(1);
    }
    let of = |all: &[Delivery], id: &str| {
        let d = all.iter().find(|d| d.destination_id.as_deref() == Some(id)).unwrap().clone();
        assert_eq!(d.state, DeliveryState::Dead, "{id}");
        (d.attempts, d.last_error.unwrap())
    };
    let all = listed(&s, "shop").await;
    let (attempts, why) = of(&all, "down");
    assert_eq!(attempts as usize, outbound::RETRY_AFTER.len() + 1);
    assert!(why.contains("500"), "{why}");
    assert_eq!(of(&all, "no").0, 1, "a refusal is not repeated");
    assert_eq!(of(&all, "gone"), (1, "the destination was deleted".to_owned()));
}

/// The outbox is a table people list. Nothing in it may let them post.
#[tokio::test]
async fn secrets_are_sealed_at_rest_and_opened_only_to_send() {
    let mut s = state(config()).await;
    let (receiver, url) = Receiver::start(&[]).await;
    s.notifications.pagerduty_url = url.clone();
    let seal = |purpose: &str, v: &str| s.notifications.sealer.seal("shop", purpose, v).unwrap();
    save(&s, "shop", "slack", Channel::Slack { url: seal(Channel::SLACK_URL, &url) }).await;
    let routing_key = seal(Channel::ROUTING_KEY, "R0UTING");
    save(&s, "shop", "pager", Channel::Pagerduty { routing_key }).await;
    for d in ["slack", "pager"] {
        outbound::enqueue(&s, "shop", d, &event("e1")).await.unwrap();
    }
    let kind = <Destination as mcpd_store::DocumentBody>::KIND;
    let docs = s.store.list_project_documents("shop", kind).await.unwrap();
    let stored = format!("{docs:?}{:?}", listed(&s, "shop").await);
    assert!(!stored.contains("R0UTING") && !stored.contains(&url), "{stored}");

    outbound::send_due(&s, soon()).await;
    let bodies = receiver.bodies();
    assert!(bodies.iter().any(|b| b["text"].is_string()), "Slack takes a text");
    assert!(bodies.iter().any(|b| b["routing_key"] == "R0UTING"), "PagerDuty takes the key");
}

#[tokio::test]
async fn a_destination_of_another_project_is_not_found() {
    let s = state(config()).await;
    save(&s, "shop", "ops", Channel::Email { to: vec!["a@example.com".into()] }).await;
    let error = outbound::enqueue(&s, "bank", "ops", &event("e1")).await.unwrap_err();
    assert!(error.to_string().contains("no destination"), "{error}");
}

#[tokio::test]
async fn mail_goes_to_each_recipient_and_never_to_a_stranger_on_a_hosted_daemon() {
    let outbox = Outbox::default();
    let mut c = config();
    c.account_settings.mail = MailConfig::Memory(outbox.clone());
    let s = state(c.clone()).await;
    let to = vec!["a@example.com".to_owned(), "b@example.com".to_owned()];
    save(&s, "shop", "team", Channel::Email { to: to.clone() }).await;
    assert_eq!(outbound::enqueue(&s, "shop", "team", &event("e1")).await.unwrap().len(), 2);
    outbound::send_due(&s, soon()).await;
    assert!(to.iter().all(|t| outbox.last_to(t).is_some_and(|m| m.body.contains("shop"))));

    let hosted_outbox = Outbox::default();
    c.signup = true;
    c.account_settings.mail = MailConfig::Memory(hosted_outbox.clone());
    let s = state(c).await;
    save(&s, "shop", "team", Channel::Email { to }).await;
    outbound::enqueue(&s, "shop", "team", &event("e1")).await.unwrap();
    outbound::send_due(&s, soon()).await;
    assert!(hosted_outbox.all().is_empty(), "nobody there has an account that reads the project");
    assert!(listed(&s, "shop").await.iter().all(|d| d.state == DeliveryState::Dead));
}

/// The receiver is up and would answer. A daemon with accounts must refuse to
/// reach it, because it is on the daemon's own machine.
#[tokio::test]
async fn a_hosted_daemon_never_posts_to_its_own_network() {
    let (receiver, url) = Receiver::start(&[]).await;
    let hosted = ServerConfig { signup: true, ..config() };
    let s = state(hosted).await;
    for (id, url) in [("http", url.clone()), ("https", url.replace("http://", "https://"))] {
        save(&s, "shop", id, Channel::Webhook { url, secret: None }).await;
        outbound::enqueue(&s, "shop", id, &event(id)).await.unwrap();
    }
    outbound::enqueue_url(&s, "shop", &url, None, &event("direct")).await.unwrap();
    outbound::send_due(&s, soon()).await;
    assert!(receiver.got.lock().unwrap().is_empty());
    assert!(listed(&s, "shop").await.iter().all(|d| d.state == DeliveryState::Dead));
}

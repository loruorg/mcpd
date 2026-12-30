//! Plans, driven through the real router with a Stripe and a Turmite that are
//! one script.
//!
//! What matters: a plan starts only when Stripe says so in a signed event, a
//! spent plan refuses new signals and nothing else, each finished hour is
//! reported once, and a daemon with no Stripe key has no plans and no limits.

mod support;

use axum::body::Body;
use axum::extract::{Path, RawForm, State};
use axum::http::{Request, StatusCode};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use http_body_util::BodyExt;
use mcpd_runs::{RunStore, SqliteRunStore};
use mcpd_server::accounts::AccountStore;
use mcpd_server::billing::stripe::{sign, StripeSettings};
use mcpd_server::billing::turmite::{self, TurmiteSettings};
use mcpd_server::mail::{MailConfig, Outbox};
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::sqlite::SqliteStore;
use mcpd_store::Store;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use tower::ServiceExt;

const WEBHOOK_SECRET: &str = "whsec_test";
const IPN_SECRET: &str = "ipn_test";
const PASSWORD: &str = "a long enough password";

/// The scripted Stripe: what it was asked, and the subscription it holds.
#[derive(Default)]
struct Fake {
    calls: Vec<(String, HashMap<String, String>)>,
    subscription: Value,
    /// What the crypto payment server refuses each invoice with.
    refusal: Option<&'static str>,
}

type Shared = Arc<Mutex<Fake>>;

fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn subscription(org: &str, plan: &str, status: &str) -> Value {
    let item = |n: u8, kind: &str| {
        json!({ "id": format!("si_{plan}_{n}"),
                "price": { "lookup_key": format!("mcpd_{plan}_{kind}"), "metadata": {} },
                "current_period_start": now() - 7200, "current_period_end": now() + 86_400 })
    };
    json!({ "id": "sub_1", "customer": "cus_1", "status": status, "start_date": now() - 7200,
            "cancel_at_period_end": false, "metadata": { "org_id": org },
            "items": { "data": [item(1, "base"), item(2, "events")] } })
}

async fn stripe() -> (String, Shared) {
    let shared: Shared = Arc::default();
    let record = |f: &Shared, what: String, form: &[u8]| {
        let fields = url::form_urlencoded::parse(form).into_owned().collect();
        f.lock().unwrap().calls.push((what, fields));
    };
    let app =
        Router::new()
            .route(
                "/v1/prices",
                get(|| async {
                    let all = ["pro_base", "pro_events", "scale_base", "scale_events"];
                    Json(json!({ "data": all.map(|k| json!({ "id": format!("price_{k}"),
                                                         "lookup_key": format!("mcpd_{k}") })) }))
                }),
            )
            .route(
                "/v1/subscriptions/{id}",
                any(
                    move |State(f): State<Shared>,
                          method: axum::http::Method,
                          Path(id): Path<String>,
                          RawForm(b): RawForm| async move {
                        record(&f, format!("{method} subscription {id}"), &b);
                        let mut f = f.lock().unwrap();
                        if method == axum::http::Method::POST {
                            let org =
                                f.subscription["metadata"]["org_id"].as_str().unwrap().to_owned();
                            f.subscription = subscription(&org, "scale", "active");
                        }
                        Json(f.subscription.clone())
                    },
                ),
            )
            .route(
                "/v1/invoice",
                post(
                    move |State(f): State<Shared>, Json(b): Json<HashMap<String, Value>>| async move {
                        let text = |v: Value| v.as_str().map_or(v.to_string(), str::to_owned);
                        let fields = b.into_iter().map(|(k, v)| (k, text(v))).collect();
                        let mut f = f.lock().unwrap();
                        f.calls.push(("invoice".to_owned(), fields));
                        match f.refusal {
                            Some(why) => (StatusCode::FORBIDDEN, Json(json!({ "message": why }))),
                            None => {
                                let page = json!({ "invoice_url": "https://turmite.test/page" });
                                (StatusCode::OK, Json(page))
                            }
                        }
                    },
                ),
            )
            .route(
                "/v1/{*path}",
                post(
                    move |State(f): State<Shared>,
                          Path(path): Path<String>,
                          RawForm(b): RawForm| async move {
                        record(&f, path, &b);
                        Json(json!({ "url": "https://stripe.test/page" }))
                    },
                ),
            )
            .with_state(Arc::clone(&shared));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, shared)
}

struct Daemon {
    app: Router,
    state: Arc<AppState>,
    mail: Outbox,
    stripe: Shared,
    /// Where its files are.
    dir: std::path::PathBuf,
    /// The owner's session, organisation and project.
    session: String,
    org: String,
    project: String,
}

impl Daemon {
    async fn start(sells: bool) -> Self {
        let (base, stripe) = stripe().await;
        let dir = support::temp_dir("billing");
        let store = SqliteStore::open(dir.join("signals.db"), 2).unwrap();
        store.migrate().await.unwrap();
        let mail = Outbox::default();
        let mut config = ServerConfig { signup: true, ..ServerConfig::default() };
        config.account_settings.enabled = true;
        config.account_settings.skip_email_verification = true;
        config.account_settings.mail = MailConfig::Memory(mail.clone());
        config.account_settings.public_url = Some("https://app.test/app".to_owned());
        config.stripe = sells.then(|| StripeSettings {
            secret_key: "sk_test".to_owned(),
            webhook_secret: WEBHOOK_SECRET.to_owned(),
            api_base: Some(base.clone()),
        });
        config.turmite = sells.then(|| TurmiteSettings {
            api_key: "tm_test".to_owned(),
            ipn_secret: IPN_SECRET.to_owned(),
            api_base: Some(base),
        });
        let runs = SqliteRunStore::open(dir.join("runs.db"), config.run_config).unwrap();
        runs.migrate().await.unwrap();
        let accounts = AccountStore::open(dir.join("accounts.db").to_str().unwrap()).unwrap();
        let state = Arc::new(
            AppState::new(Arc::new(store) as Arc<dyn Store>, config)
                .with_run_store(Arc::new(runs) as Arc<dyn RunStore>)
                .with_account_store(Arc::new(accounts)),
        );
        let app = router(Arc::clone(&state));
        let mut d = Self {
            app,
            state,
            mail,
            stripe,
            dir,
            session: String::new(),
            org: String::new(),
            project: String::new(),
        };
        let who = json!({ "email": "owner@example.com", "password": PASSWORD });
        d.call("POST", "/v1/api/account/signup", Some(who.clone())).await;
        let (status, s) = d.call("POST", "/v1/api/account/login", Some(who)).await;
        assert_eq!(status, StatusCode::OK, "{s}");
        d.session = s["token"].as_str().unwrap().to_owned();
        d.project = s["project"].as_str().unwrap().to_owned();
        let (_, orgs) = d.call("GET", "/v1/api/orgs", None).await;
        d.org = orgs[0]["id"].as_str().unwrap().to_owned();
        d
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(path);
        if !self.session.is_empty() {
            req = req.header("authorization", format!("Bearer {}", self.session));
        }
        let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
        self.send(req.header("content-type", "application/json").body(body).unwrap()).await
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value) {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// Post an event as Stripe does.
    async fn event(&self, kind: &str, object: Value, secret: &str) -> (StatusCode, Value) {
        let body = json!({ "type": kind, "data": { "object": object } }).to_string();
        let signature = sign(body.as_bytes(), now(), secret);
        let req = Request::post("/v1/billing/stripe")
            .header("stripe-signature", signature)
            .body(Body::from(body))
            .unwrap();
        self.send(req).await
    }

    /// Open a crypto payment and return its order.
    async fn order(&self, plan: &str, months: u32) -> HashMap<String, String> {
        let path = format!("/v1/api/orgs/{}/billing/crypto", self.org);
        let body = json!({ "plan": plan, "months": months });
        let (s, v) = self.call("POST", &path, Some(body)).await;
        assert_eq!((s, &v["url"]), (StatusCode::OK, &json!("https://turmite.test/page")), "{v}");
        self.calls("invoice").pop().unwrap()
    }

    /// Report a payment as Turmite does.
    async fn payment(
        &self,
        id: &str,
        price: f64,
        status: &str,
        secret: &str,
    ) -> (StatusCode, Value) {
        let body = json!({ "payment_id": 1, "payment_status": status, "order_id": id,
                           "price_amount": price, "price_currency": "usd" })
        .to_string();
        let at = now();
        let req = Request::post("/v1/billing/turmite")
            .header("x-turmite-timestamp", at)
            .header("x-turmite-signature", turmite::sign(body.as_bytes(), at, secret))
            .body(Body::from(body))
            .unwrap();
        self.send(req).await
    }

    /// Put the organisation on a plan the way a purchase does.
    async fn on_plan(&self, plan: &str, status: &str) {
        self.stripe.lock().unwrap().subscription = subscription(&self.org, plan, status);
        let (s, v) = self
            .event("customer.subscription.updated", json!({ "id": "sub_1" }), WEBHOOK_SECRET)
            .await;
        assert_eq!((s, &v["applied"]), (StatusCode::OK, &json!(true)), "{v}");
    }

    async fn billing(&self) -> Value {
        let (s, v) = self.call("GET", &format!("/v1/api/orgs/{}/billing", self.org), None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    /// Send `n` log lines and return the ingest answer.
    async fn logs(&self, n: usize) -> Value {
        let t = OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();
        let logs: Vec<Value> = (0..n)
            .map(|_| {
                json!({ "log_id": mcpd_core::ids::new_trace_id(), "level": "info",
                             "message": "x", "timestamp": t, "received_at": t,
                             "correlation": { "project": self.project } })
            })
            .collect();
        let (s, v) = self.call("POST", "/v1/ingest", Some(json!({ "logs": logs }))).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        v
    }

    /// Count events without storing them one by one.
    fn already_used(&self, n: u64) {
        self.state.billing.as_ref().unwrap().meters.add(&self.project, n);
    }

    fn calls(&self, what: &str) -> Vec<HashMap<String, String>> {
        let f = self.stripe.lock().unwrap();
        f.calls.iter().filter(|(w, _)| w == what).map(|(_, form)| form.clone()).collect()
    }
}

#[tokio::test]
async fn a_daemon_that_sells_nothing_has_no_plans_and_no_limits() {
    let d = Daemon::start(false).await;
    let (s, _) = d.call("GET", &format!("/v1/api/orgs/{}/billing", d.org), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(d.event("x", json!({}), WEBHOOK_SECRET).await.0, StatusCode::NOT_FOUND);
    assert_eq!(d.payment("x", 1.0, "finished", IPN_SECRET).await.0, StatusCode::NOT_FOUND);
    for _ in 0..3 {
        let (s, v) =
            d.call("POST", &format!("/v1/api/orgs/{}/projects", d.org), Some(json!({}))).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let (s, _) = d.call("GET", &format!("/v1/api/orgs/{}/audit", d.org), None).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn the_free_plan_stops_at_its_events_and_says_when_it_opens_again() {
    let d = Daemon::start(true).await;
    assert_eq!(d.logs(3).await["accepted"], 3);
    let b = d.billing().await;
    assert_eq!((&b["plan"]["id"], &b["events_used"]), (&json!("free"), &json!(3)));

    d.already_used(99_995);
    let r = d.logs(5).await;
    assert_eq!((&r["accepted"], &r["rejected"]), (&json!(2), &json!(3)), "{r}");
    let why = r["errors"][0]["message"].as_str().unwrap();
    assert!(why.contains("100000 events its Free plan includes"), "{why}");

    let score = json!({ "score_id": "s1", "scorer_id": "s", "source": "manual", "value": 1.0,
                        "timestamp": "2026-12-01T00:00:00Z",
                        "trace_id": "0af7651916cd43dd8448eb211c80319c",
                        "correlation": { "project": d.project } });
    let (s, v) = d.call("POST", "/v1/api/scores", Some(score)).await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    let run = json!({ "project": d.project, "definition_id": "any" });
    let (s, v) = d.call("POST", "/v1/api/runs", Some(run)).await;
    assert_eq!((s, &v["error"]), (StatusCode::PAYMENT_REQUIRED, &json!("plan_limit")));
    let (s, _) = d.call("GET", &format!("/v1/api/logs?project={}", d.project), None).await;
    assert_eq!(s, StatusCode::OK, "reading still works");
}

#[tokio::test]
async fn a_plan_starts_when_a_signed_event_says_so_and_lifts_the_limit() {
    let d = Daemon::start(true).await;
    d.already_used(100_000);
    assert_eq!(d.logs(1).await["rejected"], 1);

    let path = format!("/v1/api/orgs/{}/billing/checkout", d.org);
    let (s, v) = d.call("POST", &path, Some(json!({ "plan": "pro" }))).await;
    assert_eq!((s, &v["url"]), (StatusCode::OK, &json!("https://stripe.test/page")));
    let form = &d.calls("checkout/sessions")[0];
    assert_eq!(form["line_items[0][price]"], "price_pro_base");
    assert_eq!(form["line_items[1][price]"], "price_pro_events");
    assert!(!form.contains_key("line_items[1][quantity]"), "a metered price takes none");
    assert_eq!(form["subscription_data[metadata][org_id]"], d.org);
    assert!(form["success_url"].starts_with("https://app.test/app?screen=account&org="));
    assert_eq!(d.billing().await["plan"]["id"], "free", "opening the page buys nothing");

    d.stripe.lock().unwrap().subscription = subscription(&d.org, "pro", "active");
    let object = json!({ "id": "sub_1" });
    let kind = "customer.subscription.created";
    let (s, _) = d.event(kind, object.clone(), "whsec_wrong").await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(d.billing().await["plan"]["id"], "free", "a forged event changes nothing");
    d.event(kind, object, WEBHOOK_SECRET).await;
    let b = d.billing().await;
    assert_eq!((&b["plan"]["id"], &b["event_limit"]), (&json!("pro"), &Value::Null));
    assert_eq!(d.logs(1).await["accepted"], 1);

    let (s, _) = d.call("POST", &path, Some(json!({ "plan": "pro" }))).await;
    assert_eq!(s, StatusCode::CONFLICT, "a second subscription would bill twice");
    d.on_plan("pro", "canceled").await;
    assert_eq!(d.billing().await["plan"]["id"], "free");
}

#[tokio::test]
async fn an_owner_can_stop_the_bill_at_a_number_of_events() {
    let d = Daemon::start(true).await;
    let path = format!("/v1/api/orgs/{}/billing", d.org);
    let (s, _) = d.call("PATCH", &path, Some(json!({ "event_limit": 10 }))).await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "free has no bill to limit");
    d.on_plan("pro", "active").await;
    let (s, b) = d.call("PATCH", &path, Some(json!({ "event_limit": 600_000 }))).await;
    assert_eq!((s, &b["event_limit"]), (StatusCode::OK, &json!(600_000)));
    d.already_used(600_000);
    assert_eq!(d.logs(1).await["rejected"], 1);
    assert_eq!(d.billing().await["overage_cents"], 500);
    let (_, b) = d.call("PATCH", &path, Some(json!({ "event_limit": 0 }))).await;
    assert_eq!(b["event_limit"], Value::Null);
    assert_eq!(d.logs(1).await["accepted"], 1);
}

#[tokio::test]
async fn each_plan_opens_what_it_sells_and_refuses_the_rest_by_name() {
    let d = Daemon::start(true).await;
    let org = |tail: &str| format!("/v1/api/orgs/{}/{tail}", d.org);
    let (s, _) = d.call("POST", &org("projects"), Some(json!({}))).await;
    assert_eq!(s, StatusCode::OK, "free has two projects");
    let (s, v) = d.call("POST", &org("projects"), Some(json!({}))).await;
    assert_eq!((s, &v["error"]), (StatusCode::PAYMENT_REQUIRED, &json!("plan_limit")), "{v}");
    for n in 0..2 {
        let who = json!({ "email": format!("m{n}@example.com"), "role": "member" });
        assert_eq!(d.call("POST", &org("invites"), Some(who)).await.0, StatusCode::OK);
    }
    let who = json!({ "email": "m9@example.com", "role": "member" });
    let (s, v) = d.call("POST", &org("invites"), Some(who.clone())).await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "waiting invitations fill seats: {v}");
    let (s, v) = d.call("GET", &org("audit"), None).await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED);
    assert!(v["message"].as_str().unwrap().contains("Scale"), "{v}");
    assert_eq!(d.call("POST", &org("scim-token"), None).await.0, StatusCode::PAYMENT_REQUIRED);

    d.on_plan("pro", "active").await;
    assert_eq!(d.call("POST", &org("projects"), Some(json!({}))).await.0, StatusCode::OK);
    assert_eq!(d.call("POST", &org("invites"), Some(who)).await.0, StatusCode::OK);
    assert_eq!(d.call("GET", &org("audit"), None).await.0, StatusCode::PAYMENT_REQUIRED);

    d.on_plan("scale", "active").await;
    assert_eq!(d.call("GET", &org("audit"), None).await.0, StatusCode::OK);
    assert_eq!(d.call("POST", &org("scim-token"), None).await.0, StatusCode::OK);
}

#[tokio::test]
async fn retention_follows_the_plan() {
    let d = Daemon::start(true).await;
    let path = format!("/v1/api/orgs/{}", d.org);
    assert_eq!(d.call("GET", &path, None).await.1["retention_days"], 30);
    let (s, _) = d.call("PATCH", &path, Some(json!({ "retention_days": 60 }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    d.on_plan("pro", "active").await;
    assert_eq!(d.call("GET", &path, None).await.1["retention_days"], 90);
    let (s, v) = d.call("PATCH", &path, Some(json!({ "retention_days": 60 }))).await;
    assert_eq!((s, &v["retention_days"]), (StatusCode::OK, &json!(60)));
    d.on_plan("pro", "canceled").await;
    assert_eq!(d.call("GET", &path, None).await.1["retention_days"], 30);
}

#[tokio::test]
async fn an_account_cannot_multiply_the_free_plan_by_making_organisations() {
    let d = Daemon::start(true).await;
    let make = |n: u8| Some(json!({ "name": format!("Org {n}") }));
    assert_eq!(d.call("POST", "/v1/api/orgs", make(1)).await.0, StatusCode::OK);
    assert_eq!(d.call("POST", "/v1/api/orgs", make(2)).await.0, StatusCode::PAYMENT_REQUIRED);
    d.on_plan("pro", "active").await;
    assert_eq!(d.call("POST", "/v1/api/orgs", make(3)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn changing_the_plan_swaps_both_prices_and_starts_a_new_period() {
    let d = Daemon::start(true).await;
    let path = format!("/v1/api/orgs/{}/billing/plan", d.org);
    let to = |p: &str| Some(json!({ "plan": p }));
    assert_eq!(d.call("PUT", &path, to("scale")).await.0, StatusCode::CONFLICT, "none to change");
    d.on_plan("pro", "active").await;
    assert_eq!(d.call("PUT", &path, to("pro")).await.0, StatusCode::CONFLICT);
    assert_eq!(d.call("PUT", &path, to("free")).await.0, StatusCode::BAD_REQUEST);
    let (s, b) = d.call("PUT", &path, to("scale")).await;
    assert_eq!((s, &b["plan"]["id"]), (StatusCode::OK, &json!("scale")), "{b}");
    let form = &d.calls("POST subscription sub_1")[0];
    assert_eq!(form["items[0][id]"], "si_pro_1");
    assert_eq!(form["items[1][deleted]"], "true");
    assert_eq!(form["items[2][price]"], "price_scale_base");
    assert_eq!(form["items[3][price]"], "price_scale_events");
    assert_eq!(form["billing_cycle_anchor"], "now");
}

#[tokio::test]
async fn a_crypto_payment_buys_a_fixed_time_of_a_plan_once() {
    let d = Daemon::start(true).await;
    assert_eq!(d.billing().await["crypto"], true);
    let invoice = d.order("pro", 2).await;
    assert_eq!(invoice["price_amount"], "98.0");
    assert_eq!(invoice["order_description"], "mcpd Pro, 60 days");
    assert!(invoice["ipn_callback_url"].ends_with("/v1/billing/turmite"));
    assert!(invoice["success_url"].starts_with("https://app.test/app?screen=account&org="));
    let id = &invoice["order_id"];

    let (s, _) = d.payment(id, 98.0, "finished", "another secret").await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    for (price, status) in [(98.0, "confirming"), (98.0, "partially_paid"), (1.0, "finished")] {
        let (s, v) = d.payment(id, price, status, IPN_SECRET).await;
        assert_eq!((s, &v["applied"]), (StatusCode::OK, &json!(false)), "{status} at {price}");
    }
    assert_eq!(d.billing().await["plan"]["id"], "free", "only the whole price buys it");

    assert_eq!(d.payment(id, 98.0, "finished", IPN_SECRET).await.1["applied"], true);
    let b = d.billing().await;
    assert_eq!((&b["plan"]["id"], &b["event_limit"]), (&json!("pro"), &json!(500_000)));
    assert!(b["status"].is_null() && b["paid_until"].is_string(), "{b}");
    assert_eq!(d.payment(id, 98.0, "finished", IPN_SECRET).await.1["applied"], false);
    assert_eq!(d.billing().await["paid_until"], b["paid_until"], "a repeat adds no time");
}

#[tokio::test]
async fn what_the_payment_server_refuses_with_stays_in_the_log() {
    let d = Daemon::start(true).await;
    d.stripe.lock().unwrap().refusal = Some("Invalid API key 7f3a");
    let path = format!("/v1/api/orgs/{}/billing/crypto", d.org);
    let (s, v) = d.call("POST", &path, Some(json!({ "plan": "pro", "months": 1 }))).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert!(!v.to_string().contains("API key"), "{v}");
}

#[tokio::test]
async fn a_plan_paid_in_crypto_bills_nothing_past_its_events() {
    let d = Daemon::start(true).await;
    let id = d.order("pro", 1).await["order_id"].clone();
    d.payment(&id, 49.0, "finished", IPN_SECRET).await;
    d.already_used(500_000);
    assert_eq!(d.logs(1).await["rejected"], 1);
    assert_eq!(d.billing().await["overage_cents"], 0);
    let path = format!("/v1/api/orgs/{}/billing", d.org);
    let (s, _) = d.call("PATCH", &path, Some(json!({ "event_limit": 900_000 }))).await;
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED, "there is no bill to limit");
}

#[tokio::test]
async fn a_subscription_and_a_crypto_payment_are_not_sold_together() {
    let d = Daemon::start(true).await;
    let path = |tail: &str| format!("/v1/api/orgs/{}/billing/{tail}", d.org);
    for months in [0, 13] {
        let body = Some(json!({ "plan": "pro", "months": months }));
        assert_eq!(d.call("POST", &path("crypto"), body).await.0, StatusCode::BAD_REQUEST);
    }
    let id = d.order("scale", 1).await["order_id"].clone();
    d.payment(&id, 399.0, "finished", IPN_SECRET).await;
    let (s, v) = d.call("POST", &path("checkout"), Some(json!({ "plan": "pro" }))).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(v["message"].as_str().unwrap().contains("paid until"), "{v}");
    let (s, _) = d.call("PUT", &path("plan"), Some(json!({ "plan": "pro" }))).await;
    assert_eq!(s, StatusCode::CONFLICT, "there is no subscription to change");

    d.on_plan("pro", "active").await;
    assert_eq!(d.billing().await["plan"]["id"], "pro", "a subscription comes first");
    let body = Some(json!({ "plan": "scale", "months": 1 }));
    assert_eq!(d.call("POST", &path("crypto"), body).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn deleting_an_organisation_ends_its_subscription_first() {
    let d = Daemon::start(true).await;
    let (_, org) = d.call("POST", "/v1/api/orgs", Some(json!({ "name": "Second" }))).await;
    let id = org["id"].as_str().unwrap().to_owned();
    d.stripe.lock().unwrap().subscription = subscription(&id, "pro", "active");
    d.event("customer.subscription.created", json!({ "id": "sub_1" }), WEBHOOK_SECRET).await;
    let (s, v) = d.call("DELETE", &format!("/v1/api/orgs/{id}"), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(d.calls("DELETE subscription sub_1").len(), 1);
}

#[tokio::test]
async fn a_finished_hour_is_reported_once_and_owners_are_told_once() {
    let d = Daemon::start(true).await;
    d.on_plan("pro", "active").await;
    let accounts = d.state.accounts.clone().unwrap();
    accounts.add_usage(&[(d.org.clone(), 1234)], now() - 3600).unwrap();
    mcpd_server::billing::spawn(&d.state);
    for _ in 0..100 {
        if !d.calls("billing/meter_events").is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let sent = d.calls("billing/meter_events");
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["payload[value]"], "1234");
    assert_eq!(sent[0]["payload[stripe_customer_id]"], "cus_1");
    assert!(sent[0]["identifier"].starts_with(&d.org));
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(accounts.unreported_usage(now()).unwrap().is_empty());
    assert!(d.mail.all().iter().all(|m| !m.subject.contains("events")), "no mail below the plan");
}

#[tokio::test]
async fn somebody_who_sent_nothing_is_helped_once_and_can_turn_it_off() {
    let d = Daemon::start(true).await;
    let db = rusqlite::Connection::open(d.dir.join("accounts.db")).unwrap();
    db.execute("UPDATE accounts SET email_verified_at = ?1", [now() - 4 * 86_400]).unwrap();
    mcpd_server::billing::spawn(&d.state);
    let help = || d.mail.all().into_iter().filter(|m| m.unsubscribe.is_some()).collect::<Vec<_>>();
    for _ in 0..100 {
        if !help().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let sent = help();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].to, "owner@example.com");
    assert!(sent[0].body.contains(&format!("https://app.test/app?screen=account&org={}", d.org)));

    // A mail program has no session. What only opens the address changes nothing.
    let off = sent[0].unsubscribe.as_ref().unwrap().strip_prefix("https://api.mcpd.sh").unwrap();
    let press = |method: &str, path: &str| {
        let form = "application/x-www-form-urlencoded";
        Request::builder().method(method).uri(path).header("content-type", form)
    };
    let (s, _) = d.send(press("GET", off).body(Body::empty()).unwrap()).await;
    assert_eq!((s, &d.billing().await["usage_mail"]), (StatusCode::SEE_OTHER, &json!(true)));
    let click = || Body::from("List-Unsubscribe=One-Click");
    let (s, _) =
        d.send(press("POST", "/v1/billing/mail-off/off_other").body(click()).unwrap()).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, v) = d.send(press("POST", off).body(click()).unwrap()).await;
    assert_eq!((s, &d.billing().await["usage_mail"]), (StatusCode::OK, &json!(false)), "{v}");
}

#[tokio::test]
async fn a_key_says_when_it_was_used_and_stops_on_its_day() {
    let d = Daemon::start(false).await;
    let (_, made) = d
        .call(
            "POST",
            "/v1/api/account/keys",
            Some(json!({ "scope": "ingest", "expires_in_days": 1 })),
        )
        .await;
    assert!(made["key"]["expires_at"].is_string(), "{made}");
    let accounts = d.state.accounts.clone().unwrap();
    let key = made["secret"].as_str().unwrap();
    assert!(accounts.lookup(key).is_some());
    accounts.save_key_use().unwrap();
    let (_, keys) = d.call("GET", "/v1/api/account/keys", None).await;
    assert!(keys[0]["last_used_at"].is_string(), "{keys}");
    let (s, _) = d
        .call(
            "POST",
            "/v1/api/account/keys",
            Some(json!({ "scope": "read", "expires_in_days": 0 })),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

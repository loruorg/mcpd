//! The part of Stripe's API that selling a plan needs.
//!
//! Stripe holds the truth about a subscription. The daemon keeps a copy, and
//! writes it only from an object it has just read back, never from the body of
//! an event, so events may arrive late, twice or out of order.

use super::plans::{Plan, PlanId};
use aws_lc_rs::hmac;
use serde_json::Value;
use std::time::Duration;

/// How old a signed event may be, in seconds: Stripe's own default.
const TOLERANCE_SECONDS: i64 = 300;

/// The name of the Stripe meter that counts events.
pub const METER_EVENT: &str = "mcpd_events";

/// The two secrets that turn billing on.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct StripeSettings {
    /// The secret or restricted key. `--stripe-secret-key`.
    pub secret_key: String,
    /// The signing secret of the webhook endpoint. `--stripe-webhook-secret`.
    pub webhook_secret: String,
    /// Where the API answers. Only a test changes it.
    pub api_base: Option<String>,
}

impl std::fmt::Debug for StripeSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StripeSettings { <set> }")
    }
}

impl StripeSettings {
    /// Read the two flags. `None` when neither is set.
    ///
    /// # Errors
    /// A sentence naming the missing one: a key without a webhook would sell
    /// plans that never start.
    pub fn from_flags(key: Option<&str>, webhook: Option<&str>) -> Result<Option<Self>, String> {
        let set = |v: Option<&str>| v.map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
        match (set(key), set(webhook)) {
            (None, None) => Ok(None),
            (Some(secret_key), Some(webhook_secret)) => {
                Ok(Some(Self { secret_key, webhook_secret, api_base: None }))
            }
            (Some(_), None) => Err("--stripe-secret-key needs --stripe-webhook-secret: without \
                                    it a paid plan never starts"
                .to_owned()),
            (None, Some(_)) => Err("--stripe-webhook-secret needs --stripe-secret-key".to_owned()),
        }
    }
}

/// Why Stripe could not be used.
#[derive(Debug, thiserror::Error)]
pub enum StripeError {
    /// It did not answer, or answered with a fault of its own.
    #[error("Stripe did not answer: {0}")]
    Unreachable(String),
    /// It refused the request.
    #[error("Stripe refused the request: {0}")]
    Refused(String),
}

/// A subscription as Stripe has it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    /// Its id.
    pub id: String,
    /// The organisation it was bought for, from its metadata.
    pub org_id: Option<String>,
    /// Who pays.
    pub customer: String,
    /// The plan its prices belong to.
    pub plan: PlanId,
    /// Its status, in Stripe's words.
    pub status: String,
    /// Its current period, in Unix seconds.
    pub period: (i64, i64),
    /// When it started.
    pub started: i64,
    /// Whether it ends with this period.
    pub cancel_at_period_end: bool,
    /// Its items: the monthly price and the metered one.
    pub items: Vec<String>,
}

impl Subscription {
    /// Read one from Stripe's object. `None` for a subscription to something
    /// this daemon does not sell.
    #[must_use]
    pub fn read(v: &Value) -> Option<Self> {
        let items = v["items"]["data"].as_array()?;
        let plan = items
            .iter()
            .find_map(|i| Plan::from_key(i["price"]["lookup_key"].as_str()?))
            .or_else(|| {
                // A price whose lookup key has moved to a newer price still
                // names its plan in its own metadata.
                items.iter().find_map(|i| {
                    let id = i["price"]["metadata"]["mcpd_plan"].as_str()?.parse().ok()?;
                    Some(Plan::of(id))
                })
            })?
            .id;
        // The period moved from the subscription to its items in newer API
        // versions; both are read.
        let time = |k: &str| v[k].as_i64().or_else(|| items.iter().find_map(|i| i[k].as_i64()));
        Some(Self {
            id: v["id"].as_str()?.to_owned(),
            org_id: v["metadata"]["org_id"].as_str().map(str::to_owned),
            customer: id_of(&v["customer"])?,
            plan,
            status: v["status"].as_str()?.to_owned(),
            period: (time("current_period_start")?, time("current_period_end")?),
            started: v["start_date"].as_i64().or_else(|| v["created"].as_i64())?,
            cancel_at_period_end: v["cancel_at_period_end"].as_bool().unwrap_or(false)
                || v["cancel_at"].is_i64(),
            items: items.iter().filter_map(|i| i["id"].as_str().map(str::to_owned)).collect(),
        })
    }
}

/// An id that Stripe sends bare or as the whole object.
fn id_of(v: &Value) -> Option<String> {
    v.as_str().or_else(|| v["id"].as_str()).map(str::to_owned)
}

/// The subscription a verified event is about. `None` for an event that is
/// about none, which is answered and ignored.
#[must_use]
pub fn subscription_of(event: &Value) -> Option<String> {
    let object = &event["data"]["object"];
    match event["type"].as_str()? {
        "checkout.session.completed" => id_of(&object["subscription"]),
        t if t.starts_with("customer.subscription.") => id_of(object),
        t if t.starts_with("invoice.") => {
            id_of(&object["parent"]["subscription_details"]["subscription"])
                .or_else(|| id_of(&object["subscription"]))
        }
        _ => None,
    }
}

/// Whether `header` signs `body` with `secret`, within the tolerance of `now`.
#[must_use]
pub fn verify(body: &[u8], header: &str, secret: &str, now: i64) -> bool {
    let mut at = None;
    let mut candidates = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => at = v.parse::<i64>().ok(),
            Some(("v1", v)) => candidates.extend(hex::decode(v)),
            _ => {}
        }
    }
    let Some(at) = at.filter(|t| (now - t).abs() <= TOLERANCE_SECONDS) else { return false };
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    candidates.iter().any(|c| hmac::verify(&key, &signed_bytes(body, at), c).is_ok())
}

/// What a signature covers: the time, a dot and the body.
fn signed_bytes(body: &[u8], at: i64) -> Vec<u8> {
    [at.to_string().as_bytes(), b".", body].concat()
}

type Form<'a> = Vec<(&'a str, String)>;

/// A client for one Stripe account.
pub struct Stripe {
    http: reqwest::Client,
    base: String,
    key: String,
    webhook_secret: String,
}

impl Stripe {
    /// Build the client. Nothing is contacted here.
    #[must_use]
    pub fn new(s: StripeSettings) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
                .unwrap_or_default(),
            base: s.api_base.unwrap_or_else(|| "https://api.stripe.com".to_owned()),
            key: s.secret_key,
            webhook_secret: s.webhook_secret,
        }
    }

    /// Whether Stripe signed this event.
    #[must_use]
    pub fn signed(&self, body: &[u8], header: &str, now: i64) -> bool {
        verify(body, header, &self.webhook_secret, now)
    }

    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        form: Form<'_>,
        idempotency_key: Option<&str>,
    ) -> Result<Value, StripeError> {
        let fields =
            url::form_urlencoded::Serializer::new(String::new()).extend_pairs(form).finish();
        let url = format!("{}{path}", self.base);
        let mut req = if method == reqwest::Method::GET {
            self.http.get(format!("{url}?{fields}"))
        } else {
            self.http
                .request(method, url)
                .header("content-type", "application/x-www-form-urlencoded")
                .body(fields)
        }
        .bearer_auth(&self.key);
        if let Some(k) = idempotency_key {
            req = req.header("Idempotency-Key", k);
        }
        let gone = |e: reqwest::Error| StripeError::Unreachable(crate::outbound_error(e));
        let res = req.send().await.map_err(gone)?;
        let status = res.status();
        let body: Value = res.json().await.map_err(gone)?;
        if status.is_success() {
            return Ok(body);
        }
        let why = body["error"]["message"].as_str().unwrap_or("no reason given").to_owned();
        Err(if status.is_server_error() || status.as_u16() == 429 {
            StripeError::Unreachable(why)
        } else {
            StripeError::Refused(why)
        })
    }

    async fn get(&self, path: &str, query: Form<'_>) -> Result<Value, StripeError> {
        self.call(reqwest::Method::GET, path, query, None).await
    }

    async fn post(&self, path: &str, form: Form<'_>) -> Result<Value, StripeError> {
        self.call(reqwest::Method::POST, path, form, None).await
    }

    /// The ids of a plan's monthly price and metered price.
    async fn prices(&self, plan: &Plan) -> Result<(String, String), StripeError> {
        let keys = [plan.base_key(), plan.events_key()];
        let found = self
            .get(
                "/v1/prices",
                vec![
                    ("active", "true".to_owned()),
                    ("lookup_keys[0]", keys[0].clone()),
                    ("lookup_keys[1]", keys[1].clone()),
                ],
            )
            .await?;
        let id = |key: &str| {
            found["data"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|p| p["lookup_key"] == key)
                .and_then(|p| p["id"].as_str().map(str::to_owned))
                .ok_or_else(|| StripeError::Refused(format!("no active price has the key {key}")))
        };
        Ok((id(&keys[0])?, id(&keys[1])?))
    }

    /// Open a Checkout page that sells `plan` to an organisation.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn checkout(
        &self,
        plan: &Plan,
        org_id: &str,
        customer: Option<&str>,
        email: &str,
        back: &str,
    ) -> Result<String, StripeError> {
        let (base, events) = self.prices(plan).await?;
        let mut form: Form<'_> = vec![
            ("mode", "subscription".to_owned()),
            ("line_items[0][price]", base),
            ("line_items[0][quantity]", "1".to_owned()),
            ("line_items[1][price]", events),
            ("allow_promotion_codes", "true".to_owned()),
            ("tax_id_collection[enabled]", "true".to_owned()),
            ("billing_address_collection", "required".to_owned()),
            ("client_reference_id", org_id.to_owned()),
            ("metadata[org_id]", org_id.to_owned()),
            ("subscription_data[metadata][org_id]", org_id.to_owned()),
            ("success_url", format!("{back}&billing=done")),
            ("cancel_url", back.to_owned()),
        ];
        match customer {
            Some(c) => {
                form.push(("customer", c.to_owned()));
                // Checkout may write the name and address a tax id needs onto
                // a customer it did not create only when it is told to.
                form.push(("customer_update[name]", "auto".to_owned()));
                form.push(("customer_update[address]", "auto".to_owned()));
            }
            None => form.push(("customer_email", email.to_owned())),
        }
        url_of(&self.post("/v1/checkout/sessions", form).await?)
    }

    /// Open the customer portal.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn portal(&self, customer: &str, back: &str) -> Result<String, StripeError> {
        let form = vec![("customer", customer.to_owned()), ("return_url", back.to_owned())];
        url_of(&self.post("/v1/billing_portal/sessions", form).await?)
    }

    /// Read a subscription. `None` when it is to something this daemon does
    /// not sell.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn subscription(&self, id: &str) -> Result<Option<Subscription>, StripeError> {
        Ok(Subscription::read(&self.get(&format!("/v1/subscriptions/{id}"), vec![]).await?))
    }

    /// Move a subscription to another plan now, starting a new period.
    ///
    /// The new period matters: the old one is invoiced with its usage at the
    /// old plan's rate, so the usage of one period is never priced by two plans.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn change(&self, sub: &Subscription, to: &Plan) -> Result<Value, StripeError> {
        let (base, events) = self.prices(to).await?;
        let old: Vec<String> = (0..sub.items.len())
            .flat_map(|i| [format!("items[{i}][id]"), format!("items[{i}][deleted]")])
            .collect();
        let new = sub.items.len();
        let new = [
            format!("items[{new}][price]"),
            format!("items[{new}][quantity]"),
            format!("items[{}][price]", new + 1),
        ];
        let mut form: Form<'_> = Vec::new();
        for (pair, id) in old.chunks(2).zip(&sub.items) {
            form.push((&pair[0], id.clone()));
            form.push((&pair[1], "true".to_owned()));
        }
        form.push((&new[0], base));
        form.push((&new[1], "1".to_owned()));
        form.push((&new[2], events));
        form.push(("billing_cycle_anchor", "now".to_owned()));
        form.push(("proration_behavior", "create_prorations".to_owned()));
        form.push(("cancel_at_period_end", "false".to_owned()));
        self.post(&format!("/v1/subscriptions/{}", sub.id), form).await
    }

    /// End a subscription now and invoice what it owes.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn cancel(&self, id: &str) -> Result<(), StripeError> {
        let form = vec![("invoice_now", "true".to_owned()), ("prorate", "true".to_owned())];
        self.call(reqwest::Method::DELETE, &format!("/v1/subscriptions/{id}"), form, None)
            .await
            .map(|_| ())
    }

    /// Report the events of one finished hour. Stripe drops a second report
    /// with the same identifier, so sending an hour again after a crash is
    /// safe.
    ///
    /// # Errors
    /// A [`StripeError`].
    pub async fn report(
        &self,
        customer: &str,
        events: u64,
        at: i64,
        identifier: &str,
    ) -> Result<(), StripeError> {
        let form = vec![
            ("event_name", METER_EVENT.to_owned()),
            ("identifier", identifier.to_owned()),
            ("timestamp", at.to_string()),
            ("payload[stripe_customer_id]", customer.to_owned()),
            ("payload[value]", events.to_string()),
        ];
        self.call(reqwest::Method::POST, "/v1/billing/meter_events", form, Some(identifier))
            .await
            .map(|_| ())
    }
}

fn url_of(v: &Value) -> Result<String, StripeError> {
    v["url"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| StripeError::Refused("it returned no page to open".to_owned()))
}

/// Sign `body` as Stripe does, for a test that posts an event.
#[doc(hidden)]
#[must_use]
pub fn sign(body: &[u8], at: i64, secret: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    format!("t={at},v1={}", hex::encode(hmac::sign(&key, &signed_bytes(body, at))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_signature_covers_the_body_the_time_and_the_secret() {
        let header = sign(b"{}", 1000, "whsec_a");
        assert!(verify(b"{}", &header, "whsec_a", 1000));
        assert!(verify(b"{}", &header, "whsec_a", 1300), "inside the tolerance");
        assert!(!verify(b"{}", &header, "whsec_a", 1301), "a replay from the past");
        assert!(!verify(b"{ }", &header, "whsec_a", 1000), "another body");
        assert!(!verify(b"{}", &header, "whsec_b", 1000), "another secret");
        assert!(!verify(b"{}", "t=1000", "whsec_a", 1000), "no signature at all");
        assert!(!verify(b"{}", "v1=zz", "whsec_a", 1000));
        let two = format!("{header},v1={}", "00".repeat(32));
        assert!(verify(b"{}", &two, "whsec_a", 1000), "a rolled secret signs twice");
    }

    #[test]
    fn a_subscription_is_read_in_both_shapes_stripe_sends() {
        let price = json!({"lookup_key": "mcpd_pro_base", "metadata": {}});
        let mut v = json!({
            "id": "sub_1", "status": "active", "customer": {"id": "cus_1"}, "start_date": 5,
            "metadata": {"org_id": "org_1"}, "cancel_at_period_end": false,
            "items": {"data": [{"id": "si_1", "price": price, "current_period_start": 10,
                                "current_period_end": 20}, {"id": "si_2", "price": {}}]},
        });
        let s = Subscription::read(&v).unwrap();
        assert_eq!((s.plan, s.period, s.customer.as_str()), (PlanId::Pro, (10, 20), "cus_1"));
        assert_eq!(s.items, ["si_1", "si_2"]);
        v["items"]["data"][0]["price"] =
            json!({"lookup_key": null, "metadata": {"mcpd_plan": "scale"}});
        v["cancel_at"] = json!(20);
        let s = Subscription::read(&v).unwrap();
        assert_eq!((s.plan, s.cancel_at_period_end), (PlanId::Scale, true));
        v["items"]["data"][0]["price"] = json!({"lookup_key": "something_else", "metadata": {}});
        assert_eq!(Subscription::read(&v), None);
    }

    #[test]
    fn one_secret_without_the_other_is_refused_with_the_name_of_the_missing_one() {
        assert_eq!(StripeSettings::from_flags(None, Some(" ")), Ok(None));
        assert!(StripeSettings::from_flags(Some("k"), None).unwrap_err().contains("webhook"));
        assert!(StripeSettings::from_flags(None, Some("w")).unwrap_err().contains("secret-key"));
        assert!(StripeSettings::from_flags(Some("k"), Some("w")).unwrap().is_some());
    }
}

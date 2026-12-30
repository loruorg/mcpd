//! The part of Turmite's API that selling a plan for crypto needs.
//!
//! Nothing renews a crypto payment and nobody can be billed after one, so a
//! payment buys a fixed time of a plan. An invoice is opened for an order the
//! account store holds, and the plan starts when Turmite reports the order's
//! payment as finished.

use super::signature;
use crate::accounts::order_store::Order;
use serde_json::{json, Value};
use std::time::Duration;

/// Where the payment server answers.
const API_BASE: &str = "https://pay.turmite.com";

/// The two secrets that let a daemon that sells plans take crypto.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct TurmiteSettings {
    /// The project's API key. `--turmite-api-key`.
    pub api_key: String,
    /// The secret its webhooks are signed with. `--turmite-ipn-secret`.
    pub ipn_secret: String,
    /// Where the API answers. Only a test changes it.
    pub api_base: Option<String>,
}

impl std::fmt::Debug for TurmiteSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TurmiteSettings { <set> }")
    }
}

impl TurmiteSettings {
    /// Read the two flags. `None` when neither is set.
    ///
    /// # Errors
    /// A sentence naming the missing one: a key without the webhook secret
    /// would take money for plans that never start.
    pub fn from_flags(key: Option<&str>, secret: Option<&str>) -> Result<Option<Self>, String> {
        let set = |v: Option<&str>| v.map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
        match (set(key), set(secret)) {
            (None, None) => Ok(None),
            (Some(api_key), Some(ipn_secret)) => {
                Ok(Some(Self { api_key, ipn_secret, api_base: None }))
            }
            (Some(_), None) => Err("--turmite-api-key needs --turmite-ipn-secret: without it a \
                                    paid plan never starts"
                .to_owned()),
            (None, Some(_)) => Err("--turmite-ipn-secret needs --turmite-api-key".to_owned()),
        }
    }
}

/// Why Turmite could not be used.
#[derive(Debug, thiserror::Error)]
pub enum TurmiteError {
    /// It did not answer, or answered with a fault of its own.
    #[error("the crypto payment server did not answer: {0}")]
    Unreachable(String),
    /// It refused the request.
    #[error("the crypto payment server refused the request: {0}")]
    Refused(String),
}

/// A payment that Turmite reports as finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// The order it pays.
    pub order_id: String,
    /// The price of the order in US cents, as Turmite has it.
    pub cents: i64,
}

impl Finished {
    /// Read a verified webhook body. `None` for any other state of a payment,
    /// which is answered and ignored.
    #[must_use]
    pub fn read(event: &Value) -> Option<Self> {
        if event["payment_status"] != "finished" || event["price_currency"] != "usd" {
            return None;
        }
        // Prices are whole cents, so the rounding only undoes the float.
        #[allow(clippy::cast_possible_truncation)]
        let cents = (event["price_amount"].as_f64()? * 100.0).round() as i64;
        Some(Self { order_id: event["order_id"].as_str()?.to_owned(), cents })
    }
}

/// A client for one Turmite project.
pub struct Turmite {
    http: reqwest::Client,
    base: String,
    key: String,
    ipn_secret: String,
}

impl Turmite {
    /// Build the client. Nothing is contacted here.
    #[must_use]
    pub fn new(s: TurmiteSettings) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
                .unwrap_or_default(),
            base: s.api_base.unwrap_or_else(|| API_BASE.to_owned()),
            key: s.api_key,
            ipn_secret: s.ipn_secret,
        }
    }

    /// Whether Turmite signed this webhook. `at` and `signature` are its
    /// `x-turmite-timestamp` and `x-turmite-signature` headers.
    #[must_use]
    pub fn signed(&self, body: &[u8], at: &str, signature: &str, now: i64) -> bool {
        let (Ok(at), Some(hex)) = (at.parse(), signature.strip_prefix("v1=")) else {
            return false;
        };
        signature::verify(body, at, &[hex], &self.ipn_secret, now)
    }

    /// Open an invoice for an order and return the page that takes the payment.
    ///
    /// # Errors
    /// A [`TurmiteError`].
    pub async fn invoice(
        &self,
        order: &Order,
        what: &str,
        webhook: &str,
        back: &str,
    ) -> Result<String, TurmiteError> {
        let body = json!({
            "price_amount": f64::from(order.cents) / 100.0,
            "price_currency": "usd",
            "order_id": order.id,
            "order_description": what,
            "ipn_callback_url": webhook,
            "success_url": format!("{back}&billing=done"),
            "cancel_url": back,
        });
        let gone = |e: reqwest::Error| TurmiteError::Unreachable(crate::outbound_error(e));
        let res = self
            .http
            .post(format!("{}/v1/invoice", self.base))
            .header("x-api-key", &self.key)
            .json(&body)
            .send()
            .await
            .map_err(gone)?;
        let status = res.status();
        let answer: Value = res.json().await.map_err(gone)?;
        if status.is_success() {
            return answer["invoice_url"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| TurmiteError::Refused("it returned no page to open".to_owned()));
        }
        let why = answer["message"].as_str().unwrap_or("no reason given").to_owned();
        Err(if status.is_server_error() || status.as_u16() == 429 {
            TurmiteError::Unreachable(why)
        } else {
            TurmiteError::Refused(why)
        })
    }
}

/// Sign `body` as Turmite does, for a test that posts a webhook.
#[doc(hidden)]
#[must_use]
pub fn sign(body: &[u8], at: i64, secret: &str) -> String {
    format!("v1={}", signature::sign(body, at, secret))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_webhook_is_signed_over_its_time_and_its_body() {
        let t = Turmite::new(TurmiteSettings {
            api_key: "tm_a".to_owned(),
            ipn_secret: "secret".to_owned(),
            api_base: None,
        });
        let signature = sign(b"{}", 1000, "secret");
        assert!(t.signed(b"{}", "1000", &signature, 1300), "inside the tolerance");
        assert!(!t.signed(b"{}", "1000", &signature, 1301), "a replay from the past");
        assert!(!t.signed(b"{}", "1001", &signature, 1000), "another time");
        assert!(!t.signed(b"{ }", "1000", &signature, 1000), "another body");
        assert!(!t.signed(b"{}", "1000", &sign(b"{}", 1000, "other"), 1000), "another secret");
        assert!(!t.signed(b"{}", "", &signature, 1000));
        assert!(!t.signed(b"{}", "1000", "", 1000));
    }

    #[test]
    fn only_a_finished_payment_in_dollars_pays_an_order() {
        let body = |status: &str, amount: Value, currency: &str| {
            json!({ "payment_status": status, "price_amount": amount, "price_currency": currency,
                    "order_id": "ord_1" })
        };
        let paid = Finished { order_id: "ord_1".to_owned(), cents: 4900 };
        assert_eq!(Finished::read(&body("finished", json!(49), "usd")), Some(paid));
        let odd = Finished::read(&body("finished", json!(478.8), "usd")).unwrap();
        assert_eq!(odd.cents, 47_880);
        for status in ["waiting", "confirmed", "partially_paid", "refunded", "expired"] {
            assert_eq!(Finished::read(&body(status, json!(49), "usd")), None, "{status}");
        }
        assert_eq!(Finished::read(&body("finished", json!(49), "eur")), None);
    }

    #[test]
    fn one_secret_without_the_other_is_refused_with_the_name_of_the_missing_one() {
        assert_eq!(TurmiteSettings::from_flags(Some(" "), None), Ok(None));
        assert!(TurmiteSettings::from_flags(Some("k"), None).unwrap_err().contains("ipn-secret"));
        assert!(TurmiteSettings::from_flags(None, Some("s")).unwrap_err().contains("api-key"));
        assert!(TurmiteSettings::from_flags(Some("k"), Some("s")).unwrap().is_some());
    }
}

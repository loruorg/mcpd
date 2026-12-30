//! The mails an owner can turn off: who is due the first one, and the address
//! in each that turns them off.

use super::{identifier, now_secs, AccountError, AccountStore};
use rusqlite::{params, OptionalExtension};

/// Somebody who signed up and has stored nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Starter {
    /// Their address.
    pub email: String,
    /// The organisation they joined first.
    pub org_id: String,
}

impl AccountStore {
    /// Claim the accounts that confirmed their address after `after` and by
    /// `by`, and whose organisations have stored nothing: each account once.
    /// An account that an identity provider manages is its company's to help.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn claim_starters(&self, after: i64, by: i64) -> Result<Vec<Starter>, AccountError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "UPDATE accounts SET start_mailed_at = ?3
             WHERE start_mailed_at IS NULL AND disabled_at IS NULL AND managed_by IS NULL
               AND email_verified_at > ?1 AND email_verified_at <= ?2
               AND EXISTS (SELECT 1 FROM org_members m WHERE m.account_id = accounts.id)
               AND NOT EXISTS (
                   SELECT 1 FROM org_members m
                   LEFT JOIN org_billing b ON b.org_id = m.org_id
                   WHERE m.account_id = accounts.id
                     AND (b.mail_off = 1
                          OR EXISTS (SELECT 1 FROM org_usage_hours u WHERE u.org_id = m.org_id)))
             RETURNING email, (SELECT m.org_id FROM org_members m WHERE m.account_id = accounts.id
                               ORDER BY m.created_at, m.org_id LIMIT 1)",
        )?;
        let rows = stmt.query_map(params![after, by, now_secs()], |r| {
            Ok(Starter { email: r.get(0)?, org_id: r.get(1)? })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// What the unsubscribe address of an organisation's mails ends in.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn mail_token(&self, org_id: &str) -> Result<String, AccountError> {
        Ok(self.conn()?.query_row(
            "INSERT INTO org_billing (org_id, mail_token, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (org_id) DO UPDATE
                SET mail_token = COALESCE(mail_token, excluded.mail_token)
             RETURNING mail_token",
            params![org_id, identifier("off_", 16), now_secs()],
            |r| r.get(0),
        )?)
    }

    /// Turn off the mails of the organisation that `token` names. False when it
    /// names none.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn turn_mail_off(&self, token: &str) -> Result<bool, AccountError> {
        let org = self
            .conn()?
            .query_row(
                "UPDATE org_billing SET mail_off = 1, updated_at = ?2 WHERE mail_token = ?1
                 RETURNING org_id",
                params![token, now_secs()],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        Ok(org.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;

    fn joined(s: &AccountStore, email: &str, days_ago: i64) -> String {
        let id = s.create_account(email, "x").unwrap().unwrap();
        s.conn()
            .unwrap()
            .execute(
                "UPDATE accounts SET email_verified_at = ?2 WHERE id = ?1",
                params![id, now_secs() - days_ago * DAY],
            )
            .unwrap();
        s.orgs_of(&id).unwrap()[0].id.clone()
    }

    fn claimed(s: &AccountStore) -> Vec<String> {
        let now = now_secs();
        let due = s.claim_starters(now - 10 * DAY, now - 3 * DAY).unwrap();
        due.into_iter().map(|d| d.email).collect()
    }

    #[test]
    fn only_somebody_who_stored_nothing_is_due_and_only_once() {
        let s = AccountStore::open(":memory:").unwrap();
        let quiet = joined(&s, "quiet@example.com", 4);
        let busy = joined(&s, "busy@example.com", 4);
        let off = joined(&s, "off@example.com", 4);
        joined(&s, "new@example.com", 1);
        joined(&s, "old@example.com", 30);
        s.create_account("unconfirmed@example.com", "x").unwrap().unwrap();
        s.add_usage(&[(busy, 1)], now_secs()).unwrap();
        s.update_billing(&off, None, Some(true)).unwrap();
        assert_eq!(claimed(&s), ["quiet@example.com"]);
        assert!(claimed(&s).is_empty(), "each account is told once");
        assert!(s.mail_token(&quiet).is_ok());
    }

    #[test]
    fn the_address_in_a_mail_turns_off_its_own_organisation() {
        let s = AccountStore::open(":memory:").unwrap();
        let (a, b) = (joined(&s, "a@example.com", 1), joined(&s, "b@example.com", 1));
        let token = s.mail_token(&a).unwrap();
        assert_eq!(s.mail_token(&a).unwrap(), token, "every mail has the same address");
        assert_ne!(s.mail_token(&b).unwrap(), token);
        assert!(!s.turn_mail_off("off_other").unwrap());
        assert!(s.turn_mail_off(&token).unwrap() && s.turn_mail_off(&token).unwrap());
        assert!(s.billing(&a).unwrap().mail_off && !s.billing(&b).unwrap().mail_off);
    }
}

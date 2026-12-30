//! An account that a program makes, and the person who takes it over.
//!
//! A coding agent has no inbox and cannot invent an address. So its account
//! starts with none: the answer to the sign-up carries keys that work at once
//! and a claim link for the person the agent works for. Opening it gives the
//! account an address and a password, and confirming the address makes it an
//! account like any other, with its data and its keys unchanged.
//!
//! An account nobody claims is deleted with its data after [`CLAIM_DAYS`]. The
//! link is the only way in, and no mail is sent before somebody uses it, so a
//! program cannot sign up in the name of an address it does not own.

use super::{
    at, blocking, check_password, client, erase_account, hash_bounded, limited, link, mail,
    mail_verify_link, normalise_email, now_secs, require_mail, scope_from_wire, store,
    AccountError, AccountStore, Deleter, TokenPurpose, VERIFY_TTL_SECONDS,
};
use crate::error::{ApiError, ApiResult};
use crate::query::Peer;
use crate::state::AppState;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{AccountClaim, AccountNotice, AgentAccount, AgentSignup, KeyScope};
use rusqlite::{params, OptionalExtension};
use std::sync::Arc;

/// How long an account waits for a person, in days. The hosted Free plan keeps
/// data as long, so nothing is lost sooner than it would be there.
pub const CLAIM_DAYS: i64 = 30;

/// The most accounts programs may open on one daemon in a day, over all
/// addresses. Each holds a project and data that nobody has answered for yet.
pub const AGENT_SIGNUPS_PER_DAY: u32 = 200;

/// The address of an account that has none. The domain is reserved, so no mail
/// to it could arrive, and [`mail`] sends none.
const UNCLAIMED_DOMAIN: &str = "@unclaimed.invalid";

/// Whether an address stands for "none yet".
pub(super) fn is_unclaimed(email: &str) -> bool {
    email.ends_with(UNCLAIMED_DOMAIN)
}

pub(super) fn unclaimed_email(account_id: &str) -> String {
    format!("{account_id}{UNCLAIMED_DOMAIN}")
}

impl AccountStore {
    /// Give an unclaimed account an address and a password. The address is not
    /// confirmed yet, so the link still works and a mistyped address can be
    /// given again. `false` when another account has the address.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn claim(&self, account_id: &str, email: &str, hash: &str) -> Result<bool, AccountError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction()?;
        let holder: Option<String> = tx
            .query_row("SELECT id FROM accounts WHERE email = ?1", [email], |r| r.get(0))
            .optional()?;
        if holder.is_some_and(|h| h != account_id) {
            return Ok(false);
        }
        // The account outlives the link that confirms the address, so a claim
        // on the last day is not cut off between its two steps.
        tx.execute(
            "UPDATE accounts SET email = ?2, password_hash = ?3,
                                 unclaimed_until = MAX(unclaimed_until, ?4)
             WHERE id = ?1 AND unclaimed_until IS NOT NULL",
            params![account_id, email, hash, now_secs() + 2 * VERIFY_TTL_SECONDS],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// The accounts nobody claimed in time.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn unclaimed_past(&self, now: i64) -> Result<Vec<String>, AccountError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare("SELECT id FROM accounts WHERE unclaimed_until <= ?1")?;
        let rows = stmt.query_map([now], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

/// `POST /v1/api/account/signup/agent`
pub async fn agent_signup(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Json(req): Json<AgentSignup>,
) -> ApiResult<Json<AgentAccount>> {
    if !state.config.signup {
        return Err(ApiError::NotFound(
            "this daemon does not offer sign-up; start it with --signup to turn it on, or use \
             it with the keys its operator gives you"
                .to_owned(),
        ));
    }
    let accounts = store(&state)?;
    let mut scopes = req.scopes.unwrap_or_else(|| vec![KeyScope::Ingest, KeyScope::Read]);
    scopes.sort_by_key(|s| scope_from_wire(*s).as_str());
    scopes.dedup();
    if scopes.is_empty() {
        return Err(ApiError::BadParam {
            field: "scopes".to_owned(),
            message: "name at least one scope, or leave `scopes` out for ingest and read"
                .to_owned(),
        });
    }
    let guards = &state.account_guards;
    guards
        .signup
        .hit(&client(&state, &headers, &peer))
        .map_err(|s| limited(s, "too many sign-ups from this address"))?;
    guards.agent_signup.hit("all").map_err(|s| {
        limited(s, "too many accounts were made by programs today; a person can still sign up")
    })?;

    let until = now_secs() + CLAIM_DAYS * 24 * 3600;
    let (account_id, project, keys, token) = blocking(move || {
        let (account_id, project) = accounts.create_unclaimed(until)?;
        let mut keys = Vec::new();
        for scope in scopes {
            let name = Some("made at sign-up".to_owned());
            keys.extend(accounts.create_key(
                &account_id,
                &project,
                scope_from_wire(scope),
                name,
                None,
            )?);
        }
        let ttl = CLAIM_DAYS * 24 * 3600;
        let token = accounts.issue_token(TokenPurpose::Claim, Some(&account_id), None, ttl)?;
        Ok((account_id, project, keys, token))
    })
    .await?;
    crate::orgs::sync_quotas(&state);
    tracing::info!(account = account_id, project, "a program made an account");
    Ok(Json(AgentAccount {
        project,
        keys,
        claim_url: link(&state, &format!("claim={token}")),
        expires_at: at(until),
    }))
}

/// `POST /v1/api/account/claim`
pub async fn claim_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Json(req): Json<AccountClaim>,
) -> ApiResult<Json<AccountNotice>> {
    let accounts = store(&state)?;
    let skip = state.config.account_settings.skip_email_verification;
    if !skip {
        require_mail(&state)?;
    }
    let email = normalise_email(&req.email)?;
    check_password(&req.password)?;
    state
        .account_guards
        .tokens
        .hit(&client(&state, &headers, &peer))
        .map_err(|s| limited(s, "too many link attempts from this address"))?;
    let a = Arc::clone(&accounts);
    let token = req.token;
    let found = blocking(move || a.peek_token(TokenPurpose::Claim, &token)).await?;
    let Some((Some(account_id), _)) = found else {
        return Err(ApiError::BadParam {
            field: "token".to_owned(),
            message: "that link is unknown, expired or already used; log in if you claimed the \
                      account before"
                .to_owned(),
        });
    };
    let hash = hash_bounded(&state, req.password).await?;
    let (a, id, wanted) = (Arc::clone(&accounts), account_id.clone(), email.clone());
    let claimed = blocking(move || {
        let claimed = a.claim(&id, &wanted, &hash)?;
        if claimed && skip {
            a.mark_verified(&id)?;
        }
        Ok(claimed)
    })
    .await?;
    if skip {
        // No mail to say it by, so the answer has to.
        return if claimed {
            Ok(Json(AccountNotice {
                message: format!("The account is yours. Log in as {email} with your password."),
            }))
        } else {
            Err(ApiError::Conflict(format!(
                "{email} already has an account; claim this one with another address"
            )))
        };
    }
    if claimed {
        mail_verify_link(&state, &accounts, &email, account_id).await?;
    } else {
        mail(
            &state,
            &email,
            "Your mcpd account",
            "Somebody tried to take over an account that an agent made, with this address, and \
             it already has an account of its own. If it was you, open the link again and give \
             another address.\n\nIf it was not you, nothing has changed.\n"
                .to_owned(),
            None,
        );
    }
    Ok(Json(AccountNotice {
        message: format!(
            "Check your email. We sent a link to {email}; open it to confirm the address and the \
             account is yours."
        ),
    }))
}

/// Delete the accounts nobody claimed, and what their projects hold.
pub fn spawn(state: &Arc<AppState>) {
    let Some(accounts) = state.accounts.clone() else { return };
    let app = Arc::clone(state);
    crate::spawn_loop(
        state,
        "unclaimed-accounts",
        std::time::Duration::from_secs(3600),
        crate::FirstPass::AfterInterval,
        move || {
            let (app, accounts) = (Arc::clone(&app), Arc::clone(&accounts));
            async move {
                if let Err(e) = delete_unclaimed(&app, &accounts, now_secs()).await {
                    tracing::error!("unclaimed accounts could not be deleted: {e}");
                }
            }
        },
    );
}

/// Delete every account whose time to be claimed ended before `now`.
///
/// # Errors
/// Returns an [`ApiError`] when the account file cannot be read or written.
pub async fn delete_unclaimed(
    state: &AppState,
    accounts: &Arc<AccountStore>,
    now: i64,
) -> ApiResult<u32> {
    let a = Arc::clone(accounts);
    let ids = blocking(move || a.unclaimed_past(now)).await?;
    let mut deleted = 0;
    for id in ids {
        let (a, of) = (Arc::clone(accounts), id.clone());
        let plan = blocking(move || a.deletion_plan(&of)).await?;
        let headers = HeaderMap::new();
        let by = Deleter { headers: &headers, peer: Peer(None), name: "nobody claimed it" };
        erase_account(state, accounts, &id, plan.orgs, &by).await?;
        tracing::info!(account = id, "deleted an account that nobody claimed");
        deleted += 1;
    }
    Ok(deleted)
}

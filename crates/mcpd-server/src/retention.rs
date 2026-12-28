//! How long each signal of each project is kept, and the pass that enforces it.
//!
//! Four settings can say, and the most particular one wins for each signal: a
//! project's `retention` block, its `retention_days`, the `retention` block at
//! the top of the config file, and `--retention-days`. An organisation's
//! projects take the organisation's window, and never keep a signal longer than
//! the daemon's own `retention` block says.

use crate::state::{AppState, ServerConfig};
use mcpd_store::RetentionPolicy;
use std::collections::BTreeMap;
use std::sync::Arc;
use time::OffsetDateTime;

/// How often the pass runs. Nobody is waiting for it.
const EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// What the configuration keeps, for each project it names and the default one.
///
/// A project a sender made up by naming it on a signal is not here and is never
/// swept: the configuration has said nothing about it, and deleting is the one
/// answer that cannot be taken back.
#[must_use]
pub fn plan(config: &ServerConfig) -> BTreeMap<String, RetentionPolicy> {
    let everywhere = config.retention.or(RetentionPolicy::every(config.retention_days));
    let mut plan: BTreeMap<String, RetentionPolicy> = config
        .projects
        .iter()
        .map(|(name, p)| {
            (name.clone(), p.retention.or(RetentionPolicy::every(p.retention_days)).or(everywhere))
        })
        .collect();
    plan.entry(config.default_project.clone()).or_insert(everywhere);
    plan.retain(|_, policy| !policy.keeps_everything());
    plan
}

/// Start the pass, when there is or can be anything for it to do.
pub fn spawn(state: &Arc<AppState>) {
    let plan = plan(&state.config);
    if plan.is_empty() && state.accounts.is_none() {
        return;
    }
    let (plan, own) = (Arc::new(plan), Arc::clone(state));
    crate::spawn_loop(state, "retention", EVERY, crate::FirstPass::AtStart, move || {
        let (plan, state) = (Arc::clone(&plan), Arc::clone(&own));
        async move { pass(&state, &plan, OffsetDateTime::now_utc()).await }
    });
}

/// Delete what every project has kept for long enough.
pub async fn pass(
    state: &Arc<AppState>,
    configured: &BTreeMap<String, RetentionPolicy>,
    now: OffsetDateTime,
) {
    let organisations = organisations(state, configured).await;
    for (project, policy) in configured.iter().chain(&organisations) {
        sweep(state, project, policy, now).await;
    }
}

/// The windows of the projects organisations own.
///
/// Read on every pass, because they are created while the daemon runs. One the
/// configuration names keeps the window the configuration gave it.
async fn organisations(
    state: &Arc<AppState>,
    configured: &BTreeMap<String, RetentionPolicy>,
) -> BTreeMap<String, RetentionPolicy> {
    let Some(accounts) = state.accounts.clone() else { return BTreeMap::new() };
    let projects = match tokio::task::spawn_blocking(move || accounts.retention_plan()).await {
        Ok(Ok(projects)) => projects,
        Ok(Err(e)) => {
            tracing::error!("retention could not list accounts: {e}");
            return BTreeMap::new();
        }
        Err(e) => {
            tracing::error!("retention could not list accounts: {e}");
            return BTreeMap::new();
        }
    };
    let config = &state.config;
    let default = config.account_settings.org_retention_days.or(config.retention_days);
    projects
        .into_iter()
        .filter(|(project, ..)| !configured.contains_key(project))
        .map(|(project, org, asked)| {
            let days = crate::billing::retention(state, &org, asked, default);
            (project, RetentionPolicy::every(days).within(config.retention))
        })
        .filter(|(_, policy)| !policy.keeps_everything())
        .collect()
}

async fn sweep(state: &AppState, project: &str, policy: &RetentionPolicy, now: OffsetDateTime) {
    match state.store.apply_retention(project, policy, now).await {
        Ok(done) if done.removed == 0 && done.partitions_dropped == 0 => {}
        Ok(done) => tracing::info!(
            project,
            rows = done.removed,
            partitions = done.partitions_dropped,
            "retention removed what was older than {policy}"
        ),
        Err(e) => tracing::error!(project, "retention pass failed: {e}"),
    }
    // The run store on the window of the runs. It keeps every durable run's
    // input, output and state as sent, so a project trimmed in the trace store
    // and not here kept the payloads anyway. Only run trees that have ended go.
    let (Some(runs), Some(cutoff)) = (&state.runs, RetentionPolicy::cutoff(policy.traces, now))
    else {
        return;
    };
    match runs.apply_retention(project, cutoff).await {
        Ok(r) if r.runs_deleted == 0 => {}
        Ok(r) => tracing::info!(
            project,
            runs = r.runs_deleted,
            rows = r.rows_deleted,
            "retention removed ended runs"
        ),
        Err(e) => tracing::error!(project, "run retention pass failed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ProjectConfig;

    fn logs(days: u32) -> RetentionPolicy {
        RetentionPolicy { logs: Some(days), ..RetentionPolicy::default() }
    }

    #[test]
    fn the_most_particular_setting_wins_for_each_signal() {
        let mut c = ServerConfig {
            retention_days: Some(30),
            retention: RetentionPolicy { scores: Some(365), ..logs(7) },
            ..ServerConfig::default()
        };
        c.projects.insert("plain".into(), ProjectConfig::default());
        c.projects.insert(
            "own".into(),
            ProjectConfig {
                retention_days: Some(90),
                retention: logs(14),
                ..ProjectConfig::default()
            },
        );
        let plan = plan(&c);
        let everywhere =
            RetentionPolicy { logs: Some(7), scores: Some(365), ..RetentionPolicy::uniform(30) };
        assert_eq!(plan["plain"], everywhere);
        assert_eq!(plan["default"], everywhere, "the project of the flag is swept as well");
        assert_eq!(
            plan["own"],
            RetentionPolicy { logs: Some(14), ..RetentionPolicy::uniform(90) },
            "a project's own number comes before the daemon's block"
        );
        assert_eq!(plan.len(), 3, "and no project nobody wrote down");
    }

    #[test]
    fn a_project_with_no_window_is_not_swept() {
        let mut c = ServerConfig::default();
        c.projects.insert("kept".into(), ProjectConfig::default());
        assert!(plan(&c).is_empty());
        c.projects
            .insert("some".into(), ProjectConfig { retention: logs(7), ..Default::default() });
        assert_eq!(plan(&c), BTreeMap::from([("some".to_owned(), logs(7))]));
    }

    #[test]
    fn an_organisation_keeps_nothing_longer_than_the_daemon_does() {
        let org = RetentionPolicy::every(Some(90)).within(logs(7));
        assert_eq!(org, RetentionPolicy { logs: Some(7), ..RetentionPolicy::uniform(90) });
        assert_eq!(RetentionPolicy::every(None).within(logs(7)), logs(7));
        assert_eq!(RetentionPolicy::uniform(3).within(logs(7)), RetentionPolicy::uniform(3));
    }
}

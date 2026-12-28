//! Which projects a read covers.
//!
//! `project` names one, several with commas between them, or `*` for every
//! project the key reaches. What comes out is a list the key has been checked
//! against name by name, so a store never sees a project the caller may not
//! read, and there is no form of a read that means "without a project".

use crate::analytics::project_of;
use crate::auth::{authorize, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::http::HeaderMap;
use mcpd_store::Projects;

/// Every project the key reaches.
pub(crate) const EVERY: &str = "*";

/// The most projects one read covers. Each is a value in every query and a row
/// in the audit log.
const MOST: usize = 100;

/// The projects a read is about, and whether the key reaches all of them.
///
/// The names come back with a refusal as well, because the audit row of a
/// refused read is filed under what was asked for.
pub(crate) async fn reach(
    state: &AppState,
    headers: &HeaderMap,
    named: Option<&str>,
) -> (ApiResult<Grant>, Projects) {
    let one = || Projects::one(project_of(None, state, headers));
    let asked = named.map(str::trim).filter(|n| !n.is_empty());
    let grant = match authorize(state, headers, Scope::Read) {
        Ok(grant) => grant,
        Err(e) => {
            let names = asked.filter(|n| *n != EVERY).and_then(split);
            return (Err(e), names.unwrap_or_else(one));
        }
    };
    let projects = match asked {
        None => one(),
        Some(EVERY) => match every(state, &grant).await {
            Ok(all) => all.unwrap_or_else(one),
            Err(e) => return (Err(e), one()),
        },
        Some(list) => split(list).unwrap_or_else(one),
    };
    let checked = check(&grant, &projects);
    (checked.map(|()| grant), projects)
}

/// Every project with something stored that the grant reaches, or `None` when
/// there is none yet.
async fn every(state: &AppState, grant: &Grant) -> ApiResult<Option<Projects>> {
    let names = match grant.projects() {
        Some(reached) => reached.iter().cloned().collect(),
        None => state.store.list_projects().await?,
    };
    Ok(Projects::many(names))
}

/// The names in a comma-separated list. Past the limit one more is kept, which
/// is what [`check`] refuses, so a long list cannot grow the audit log.
fn split(list: &str) -> Option<Projects> {
    let names = list.split(',').map(str::trim).filter(|n| !n.is_empty());
    Projects::many(names.take(MOST + 1).map(str::to_owned))
}

fn check(grant: &Grant, projects: &Projects) -> ApiResult<()> {
    let names = projects.names();
    if let Some(name) = names.iter().find(|n| !grant.covers(n)) {
        return Err(ApiError::Forbidden(format!("that key does not reach the project {name:?}")));
    }
    if names.len() > MOST {
        return Err(ApiError::BadParam {
            field: "project".to_owned(),
            message: format!("one read covers at most {MOST} projects; name the ones you need"),
        });
    }
    Ok(())
}

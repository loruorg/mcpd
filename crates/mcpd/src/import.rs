//! `mcpd import`: copy the history another tracing service holds into a
//! running daemon.
//!
//! A source is read page by page through its public API, each page is put into
//! mcpd's own shape, and the result goes in through the native ingest door,
//! so an imported span is redacted, sampled, priced and metered as any other.
//!
//! Running an import twice stores nothing twice. Every id is the source's own
//! or a digest of it, so the second copy of a span lands on the first.

mod http;
mod langfuse;
mod langsmith;
mod shape;
mod state;
mod target;

use anyhow::{bail, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use shape::Page;
use state::Saved;
use std::path::PathBuf;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

/// The `import` subcommand.
#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    from: From,
}

/// Where the history is.
#[derive(Debug, clap::Subcommand)]
enum From {
    /// Import traces and scores from a Langfuse project.
    ///
    /// The keys are the project's own, so they say which project it is.
    Langfuse {
        #[command(flatten)]
        account: langfuse::Account,
        #[command(flatten)]
        how: How,
    },
    /// Import runs and feedback from a LangSmith tracing project.
    Langsmith {
        #[command(flatten)]
        account: langsmith::Account,
        #[command(flatten)]
        how: How,
    },
}

/// What every import takes.
#[derive(Debug, clap::Args)]
struct How {
    /// How far back to go: an age such as 30d or 12h, a date such as
    /// 2026-11-01, or a full RFC 3339 time.
    #[arg(long, required_unless_present = "resume")]
    since: Option<String>,

    /// Where to stop, written as --since is. Now when omitted.
    #[arg(long, conflicts_with = "resume")]
    until: Option<String>,

    /// Read and convert everything, store nothing, and print what an import
    /// would do.
    #[arg(long)]
    dry_run: bool,

    /// Go on from where an import that stopped had come to. It keeps that
    /// import's --since and --until.
    #[arg(long, conflicts_with = "dry_run")]
    resume: bool,

    /// Where to note how far the import is. Written after each page and
    /// removed at the end. mcpd-import-<source>.json in the working directory
    /// when omitted.
    #[arg(long)]
    state: Option<PathBuf>,

    /// The running daemon to import into. This is a client: it opens no store.
    #[arg(long, env = "MCPD_ENDPOINT", default_value = "http://127.0.0.1:4317")]
    endpoint: String,

    /// A key for that daemon with the ingest scope. Omit when the daemon has
    /// no keys set.
    #[arg(long, env = "MCPD_API_KEY", hide_env_values = true)]
    api_key: Option<String>,
}

/// The stretch of time an import covers: from `since`, up to `until`.
///
/// `until` is fixed when an import starts, so runs that arrive while it reads
/// do not move the pages under it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Window {
    #[serde(with = "time::serde::rfc3339")]
    since: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    until: OffsetDateTime,
}

/// A service whose history can be read a page at a time.
trait Source {
    /// Where in the history a page starts. It is kept in the state file.
    type Position: Clone + Serialize + DeserializeOwned;

    /// The name in messages and on imported spans.
    const NAME: &'static str;

    /// Which account and project it reads, without any secret.
    fn describe(&self) -> String;

    fn start(&self) -> Self::Position;

    async fn page(&self, window: Window, at: &Self::Position) -> Result<Page<Self::Position>>;
}

/// Run `mcpd import`.
///
/// # Errors
/// When a flag cannot be read, when the source or the daemon cannot be reached
/// or refuses the request, and when the state file cannot be written.
pub async fn run(args: &Args, project: &str) -> Result<()> {
    match &args.from {
        From::Langfuse { account, how } => {
            import(langfuse::Langfuse::open(account, project)?, how, project).await
        }
        From::Langsmith { account, how } => {
            import(langsmith::Langsmith::open(account, project).await?, how, project).await
        }
    }
}

async fn import<S: Source>(source: S, how: &How, project: &str) -> Result<()> {
    let target = target::Target::new(&how.endpoint, how.api_key.as_deref());
    let path =
        how.state.clone().unwrap_or_else(|| PathBuf::from(format!("mcpd-import-{}.json", S::NAME)));
    let into = format!("project {project} at {}", target.endpoint());
    let mut progress: Saved<S::Position> = if how.resume {
        state::load(&path, &source.describe(), &into)?
    } else {
        if !how.dry_run && path.exists() {
            bail!(
                "{} is left from an import that stopped; continue it with --resume, or delete \
                 the file to start again",
                path.display()
            );
        }
        Saved {
            from: source.describe(),
            into,
            window: window(how, OffsetDateTime::now_utc())?,
            position: source.start(),
            tally: shape::Tally::default(),
        }
    };
    // An ingest key cannot read the window, so this cannot say whether it bites.
    eprintln!(
        "A run is kept for the project's retention, counted from when the run started. The daemon \
         deletes older ones within the hour, imported or not."
    );
    eprintln!(
        "{} to {}, {} into {}",
        progress.window.since.format(&Rfc3339)?,
        progress.window.until.format(&Rfc3339)?,
        progress.from,
        progress.into,
    );

    let stopped = || {
        if how.dry_run {
            "nothing was stored".to_owned()
        } else {
            "what came before is stored; run the same command with --resume to go on".to_owned()
        }
    };
    loop {
        let page = source.page(progress.window, &progress.position).await.with_context(stopped)?;
        progress.tally.read(&page);
        if !how.dry_run {
            target.send(page.items, &mut progress.tally).await.with_context(stopped)?;
        }
        eprintln!("{}", progress.tally.so_far());
        let Some(next) = page.next else { break };
        progress.position = next;
        if !how.dry_run {
            state::save(&path, &progress)?;
        }
    }
    if !how.dry_run {
        state::remove(&path)?;
    }
    println!("{}", progress.tally.report(how.dry_run));
    Ok(())
}

fn window(how: &How, now: OffsetDateTime) -> Result<Window> {
    let since = moment("--since", how.since.as_deref().unwrap_or_default(), now)?;
    let until = how.until.as_deref().map_or(Ok(now), |raw| moment("--until", raw, now))?;
    if since >= until {
        bail!("--since is not before --until");
    }
    Ok(Window { since, until })
}

/// Read `30d`, `2026-11-01` or `2026-11-01T08:00:00Z`.
fn moment(flag: &str, raw: &str, now: OffsetDateTime) -> Result<OffsetDateTime> {
    let units = [('d', 86_400), ('h', 3_600), ('m', 60)];
    let age = units.iter().find_map(|(unit, seconds)| {
        let n: i64 = raw.strip_suffix(*unit)?.parse().ok().filter(|n| *n >= 0)?;
        now.checked_sub(Duration::seconds(n.checked_mul(*seconds)?))
    });
    age.or_else(|| OffsetDateTime::parse(raw, &Rfc3339).ok())
        .or_else(|| OffsetDateTime::parse(&format!("{raw}T00:00:00Z"), &Rfc3339).ok())
        .with_context(|| {
            format!(
                "{flag} {raw:?} is not a time; write 30d, 12h, 2026-11-01 or 2026-11-01T08:00:00Z"
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn a_time_is_an_age_a_date_or_a_full_timestamp() {
        let now = datetime!(2026-12-28 12:00 UTC);
        let at = |raw| moment("--since", raw, now).unwrap();
        assert_eq!(at("30d"), datetime!(2026-11-28 12:00 UTC));
        assert_eq!(at("12h"), datetime!(2026-12-28 00:00 UTC));
        assert_eq!(at("2026-11-01"), datetime!(2026-11-01 00:00 UTC));
        assert_eq!(at("2026-11-01T08:00:00+02:00"), datetime!(2026-11-01 06:00 UTC));
        for bad in ["", "d", "-3d", "yesterday", "99999999999999d", "2026-13-01"] {
            let e = moment("--since", bad, now).unwrap_err().to_string();
            assert!(e.contains("--since"), "{e}");
        }
    }
}

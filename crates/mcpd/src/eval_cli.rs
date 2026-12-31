//! `mcpd eval`: judge an experiment on a running daemon and say so with an
//! exit code, so a CI job can gate a deploy on it.
//!
//! Two questions, one command. `--experiment` holds one experiment to pass
//! marks and needs nothing to compare it with. `--baseline` and `--candidate`
//! ask whether one version got worse than another.
//!
//! The decision is the daemon's own: the same verdict that
//! `POST /v1/api/experiments/{id}/verdict` stores, and the same Welch interval
//! and direction per scorer that `GET /v1/api/experiments/compare` reports.
//! This command only prints it and turns it into an exit code: 0 when it holds,
//! 1 when it does not, 2 when there was nothing to decide from.

use anyhow::{Context, Result};
use mcpd_core::{
    ExperimentComparison, ExperimentResults, ExperimentVerdict, PassMarkKind, PassMarks,
    ScoreDirection, ScoreThreshold, VerdictStatus,
};
use serde::de::DeserializeOwned;

/// The experiment is good enough, or did not regress.
const HOLDS: i32 = 0;
/// A pass mark does not hold, or a scorer regressed.
const FAILS: i32 = 1;
/// The daemon could not be asked, or has nothing to decide from.
const UNDECIDED: i32 = 2;

/// The `eval` subcommand.
#[derive(Debug, clap::Args)]
#[command(after_help = "Exit codes: 0 when the experiment passes or did not regress, 1 when a \
                        pass mark does not hold or a scorer regressed, 2 when there was nothing \
                        to decide from: the daemon did not answer, the key was refused, or the \
                        experiment has no score or no pass mark.")]
pub struct Args {
    /// Hold this experiment to pass marks, with no baseline. Without --gate,
    /// --min or --max it is held to the marks stored on it.
    #[arg(long, required_unless_present_all = ["baseline", "candidate"], conflicts_with_all = ["baseline", "candidate"])]
    experiment: Option<String>,

    /// A scorer whose every score must be perfect: 1.0, or 0.0 for a scorer
    /// where lower is better. A run with no score fails it. Repeat for more.
    #[arg(long, value_name = "SCORER", requires = "experiment", conflicts_with = "baseline")]
    gate: Vec<String>,

    /// The lowest mean a scorer may have, as `faithfulness=0.7`. Repeat for more.
    #[arg(long, value_name = "SCORER=N", value_parser = limit, requires = "experiment", conflicts_with = "baseline")]
    min: Vec<(String, f64)>,

    /// The highest mean a scorer may have, as `toxicity=0.1`. Repeat for more.
    #[arg(long, value_name = "SCORER=N", value_parser = limit, requires = "experiment", conflicts_with = "baseline")]
    max: Vec<(String, f64)>,

    /// Decide without storing the verdict and the marks on the experiment. A
    /// read key is then enough.
    #[arg(long, requires = "experiment", conflicts_with = "baseline")]
    no_store: bool,

    /// The experiment to compare against.
    #[arg(long, requires = "candidate")]
    baseline: Option<String>,

    /// The experiment under test.
    #[arg(long, requires = "baseline")]
    candidate: Option<String>,

    /// The running daemon to ask. This is a client: it opens no store.
    #[arg(long, env = "MCPD_ENDPOINT", default_value = "http://127.0.0.1:4317")]
    endpoint: String,

    /// A key for that daemon: a write key for --experiment, or a read key with
    /// --no-store and for a comparison. Omit when the daemon has no keys set.
    /// MCPD_WRITE_KEY or MCPD_READ_KEY is used first when it is set.
    #[arg(long, env = "MCPD_API_KEY", hide_env_values = true)]
    api_key: Option<String>,

    /// Fail when a scorer has too few observations to decide, as well as on a
    /// regression. Off by default: an undecidable comparison is not a failure.
    #[arg(long, requires = "baseline", conflicts_with = "experiment")]
    require_decidable: bool,

    /// Print the answer as JSON instead of a table.
    #[arg(long)]
    json: bool,
}

fn limit(raw: &str) -> Result<(String, f64), String> {
    let (scorer, value) = raw
        .rsplit_once('=')
        .filter(|(s, _)| !s.trim().is_empty())
        .ok_or_else(|| format!("{raw:?} is not a scorer and a number, as faithfulness=0.7"))?;
    let value: f64 = value
        .trim()
        .parse()
        .map_err(|_| format!("{value:?} is not a number, as in {}=0.7", scorer.trim()))?;
    Ok((scorer.trim().to_owned(), value))
}

/// The marks the flags name, or `None` when they name none.
fn marks(args: &Args) -> Option<PassMarks> {
    let mut thresholds: Vec<ScoreThreshold> = Vec::new();
    let mut at = |id: &str, set: &dyn Fn(&mut ScoreThreshold)| {
        let found = thresholds.iter().position(|t| t.scorer_id == id);
        let i = found.unwrap_or_else(|| {
            thresholds.push(ScoreThreshold { scorer_id: id.to_owned(), min: None, max: None });
            thresholds.len() - 1
        });
        set(&mut thresholds[i]);
    };
    for (id, v) in &args.min {
        at(id, &|t| t.min = Some(*v));
    }
    for (id, v) in &args.max {
        at(id, &|t| t.max = Some(*v));
    }
    let marks = PassMarks { gates: args.gate.clone(), thresholds };
    (!marks.gates.is_empty() || !marks.thresholds.is_empty()).then_some(marks)
}

fn fixed(v: Option<f64>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}"))
}

/// Say why there is no decision, and stop.
fn undecided(why: impl std::fmt::Display) -> ! {
    eprintln!("mcpd eval: {why}");
    std::process::exit(UNDECIDED);
}

/// Ask the daemon with a key of `scope`, or stop with what it said.
async fn ask<T: DeserializeOwned>(args: &Args, scope: &str, req: reqwest::RequestBuilder) -> T {
    let mut req = req.timeout(std::time::Duration::from_secs(60));
    if let Some(k) = crate::agents::key_for(args.api_key.as_deref(), scope) {
        req = req.bearer_auth(k);
    }
    let res = match req.send().await.with_context(|| format!("asking {}", args.endpoint)) {
        Ok(r) => r,
        Err(e) => undecided(format!("{e:#}")),
    };
    let status = res.status();
    let body = res.text().await.unwrap_or_default();
    if !status.is_success() {
        let hint = if args.experiment.is_some() && !args.no_store && status.as_u16() == 403 {
            ". Storing the verdict needs a write key; pass --no-store to decide with a read key"
        } else {
            ""
        };
        undecided(format!("the daemon answered {status}: {body}{hint}"));
    }
    match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => undecided(format!("the daemon's answer could not be read: {e}")),
    }
}

/// Run `mcpd eval` and exit with its verdict.
///
/// # Errors
/// An answer that cannot be printed. Everything else ends the process with
/// one of the three exit codes.
pub async fn run(args: &Args, project: &str) -> Result<()> {
    let code = match (&args.experiment, &args.baseline, &args.candidate) {
        (Some(id), _, _) => verdict(args, project, id).await?,
        (None, Some(b), Some(c)) => compare(args, project, b, c).await?,
        // clap requires one of the two, so this is only a defence.
        _ => undecided("pass --experiment, or --baseline and --candidate"),
    };
    std::process::exit(code);
}

async fn verdict(args: &Args, project: &str, id: &str) -> Result<i32> {
    let given = marks(args);
    if let Some(m) = &given {
        if let Err(e) = mcpd_core::verdict::check(m) {
            undecided(e);
        }
    }
    let mut url = reqwest::Url::parse(&args.endpoint)
        .with_context(|| format!("{:?} is not a URL", args.endpoint))?;
    url.path_segments_mut()
        .map_err(|()| anyhow::anyhow!("{:?} is not an http URL", args.endpoint))?
        .pop_if_empty()
        .extend([
            "v1",
            "api",
            "experiments",
            id,
            if args.no_store { "results" } else { "verdict" },
        ]);
    url.query_pairs_mut().append_pair("project", project);
    let http = reqwest::Client::new();
    let v: ExperimentVerdict = if args.no_store {
        let r: ExperimentResults = ask(args, "read", http.get(url)).await;
        let now = time::OffsetDateTime::now_utc();
        mcpd_core::verdict::decide(given.as_ref().or(r.pass_marks.as_ref()), &r.scorers, now)
    } else {
        ask(args, "write", http.post(url).json(&serde_json::json!({ "pass_marks": given }))).await
    };
    if args.json {
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        print_verdict(&v);
    }
    if v.status == VerdictStatus::Scored {
        undecided(format!(
            "experiment {id} has no pass marks; pass --gate, --min or --max, or store some on it"
        ));
    }
    if v.marks.iter().all(|m| m.n == 0) {
        undecided(format!(
            "experiment {id} has no score from any of these scorers in project {project:?}; \
             score it first"
        ));
    }
    let failed: Vec<&str> =
        v.marks.iter().filter(|m| !m.passed).map(|m| m.scorer_id.as_str()).collect();
    if failed.is_empty() {
        return Ok(HOLDS);
    }
    eprintln!("mcpd eval: {id} does not pass: {}", failed.join(", "));
    Ok(FAILS)
}

fn print_verdict(v: &ExperimentVerdict) {
    println!("{:<24} {:<10} {:>14} {:>8} {:>6}  reading", "scorer", "mark", "needs", "mean", "n");
    for m in &v.marks {
        let needs = match (m.kind, m.min, m.max) {
            (PassMarkKind::Gate, _, _) => "all perfect".to_owned(),
            (_, Some(min), Some(max)) => format!("{min} to {max}"),
            (_, Some(min), None) => format!("at least {min}"),
            (_, None, Some(max)) => format!("at most {max}"),
            (_, None, None) => String::new(),
        };
        println!(
            "{:<24} {:<10} {:>14} {:>8} {:>6}  {}: {}",
            m.scorer_id,
            m.kind.as_str(),
            needs,
            fixed(m.mean),
            m.n,
            if m.passed { "ok" } else { "FAILED" },
            m.reason,
        );
    }
}

async fn compare(args: &Args, project: &str, baseline: &str, candidate: &str) -> Result<i32> {
    let url = format!("{}/v1/api/experiments/compare", args.endpoint.trim_end_matches('/'));
    let req = reqwest::Client::new().get(&url).query(&[
        ("project", project),
        ("baseline", baseline),
        ("candidate", candidate),
    ]);
    let c: ExperimentComparison = ask(args, "read", req).await;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&c)?);
    } else {
        print_comparison(&c);
    }
    if c.regressed {
        eprintln!("mcpd eval: {} regressed against {}", c.candidate, c.baseline);
        return Ok(FAILS);
    }
    if args.require_decidable && c.scorers.iter().any(|s| !s.decidable) {
        eprintln!(
            "mcpd eval: at least one scorer has fewer than twenty observations a side, and \
             --require-decidable is set"
        );
        return Ok(FAILS);
    }
    if c.scorers.is_empty() {
        undecided(format!(
            "neither experiment has a score in project {project:?}; tag scores with the \
             experiment id"
        ));
    }
    Ok(HOLDS)
}

fn print_comparison(c: &ExperimentComparison) {
    println!(
        "{:<24} {:>16} {:>16} {:>8} {:>20}  reading",
        "scorer", "baseline", "candidate", "delta", "95% interval"
    );
    for s in &c.scorers {
        let reading = if !s.decidable {
            "too few runs to decide"
        } else if s.regressed {
            "REGRESSED"
        } else if s.direction == ScoreDirection::LowerIsBetter {
            "ok, lower is better"
        } else {
            "ok"
        };
        let interval = match (s.ci_low, s.ci_high) {
            (Some(l), Some(h)) => format!("{l:.3} to {h:.3}"),
            _ => "-".to_owned(),
        };
        println!(
            "{:<24} {:>16} {:>16} {:>8} {:>20}  {reading}",
            s.scorer_id,
            format!("{} n={}", fixed(s.baseline_mean), s.baseline_n),
            format!("{} n={}", fixed(s.candidate_mean), s.candidate_n),
            fixed(s.delta),
            interval,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        args: Args,
    }

    fn parse(line: &str) -> Result<Args, String> {
        let words = std::iter::once("eval").chain(line.split_whitespace());
        Cli::try_parse_from(words).map(|c| c.args).map_err(|e| e.to_string())
    }

    #[test]
    fn the_flags_make_the_marks() {
        let a = parse("--experiment x --gate no_errors --min f=0.7 --max f=0.9 --max t=0.1");
        let m = marks(&a.unwrap()).unwrap();
        assert_eq!(m.gates, ["no_errors"]);
        let t: Vec<_> = m.thresholds.iter().map(|t| (t.scorer_id.as_str(), t.min, t.max)).collect();
        assert_eq!(t, [("f", Some(0.7), Some(0.9)), ("t", None, Some(0.1))]);
        assert!(marks(&parse("--experiment x").unwrap()).is_none());
    }

    #[test]
    fn one_question_at_a_time() {
        assert!(parse("--baseline a --candidate b").is_ok());
        for bad in [
            "",
            "--baseline a",
            "--experiment x --baseline a --candidate b",
            "--baseline a --candidate b --gate g",
            "--experiment x --require-decidable",
            "--experiment x --min faithfulness",
            "--experiment x --min f=high",
        ] {
            assert!(parse(bad).is_err(), "{bad:?} was accepted");
        }
    }
}

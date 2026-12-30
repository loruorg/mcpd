//! The commands a coding agent starts with: `instructions`, `init`, `signup`
//! and `check`.
//!
//! None of them asks a question, and none prints a secret. `signup` writes the
//! keys to a file, so they stay out of the agent's context and out of every
//! transcript of it.

use anyhow::{bail, Context, Result};
use mcpd_core::{AgentAccount, AgentSignup, KeyScope};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

const HOSTED: &str = "https://api.mcpd.sh";
const LOCAL: &str = "http://127.0.0.1:4317";

/// The guide, which https://mcpd.sh/docs/agents renders from the same file.
const GUIDE: &str = include_str!("instructions.md");

/// What an agent installs to know that mcpd is there. It only points at
/// `mcpd instructions`, so it does not go stale with a release.
const SKILL: &str = include_str!("../../../skills/mcpd/SKILL.md");

/// Where coding agents look for skills in a project.
const SKILL_FOLDERS: [&str; 2] = [".claude/skills/mcpd", ".agents/skills/mcpd"];

/// `mcpd instructions`.
pub fn instructions() {
    println!("# mcpd for coding agents\n\n{}", GUIDE.trim_end());
}

/// Where `mcpd init` writes.
#[derive(Debug, Clone, clap::Args)]
pub struct InitArgs {
    /// The project folder.
    #[arg(long, default_value = ".")]
    dir: PathBuf,

    /// Replace a skill file that somebody changed.
    #[arg(long)]
    force: bool,
}

/// `mcpd init`: give a project the skill that sends its agents here.
///
/// # Errors
/// When a file cannot be written, or holds something else and `--force` is not
/// given.
pub fn init(args: &InitArgs) -> Result<()> {
    for folder in SKILL_FOLDERS {
        let file = args.dir.join(folder).join("SKILL.md");
        let there = std::fs::read_to_string(&file).ok();
        if there.as_deref() == Some(SKILL) {
            println!("ok       {}", file.display());
            continue;
        }
        if there.is_some() && !args.force {
            bail!("{} has other content; --force replaces it", file.display());
        }
        std::fs::create_dir_all(args.dir.join(folder))
            .and_then(|()| std::fs::write(&file, SKILL))
            .with_context(|| format!("writing {}", file.display()))?;
        println!("written  {}", file.display());
    }
    println!("\nNext: mcpd instructions");
    Ok(())
}

/// Where `mcpd signup` makes the account and puts the keys.
#[derive(Debug, Clone, clap::Args)]
pub struct SignupArgs {
    /// The daemon that makes the account: the hosted one, or your own when it
    /// runs with --signup.
    #[arg(long, env = "MCPD_ENDPOINT", default_value = HOSTED)]
    endpoint: String,

    /// Make a key for this scope: ingest, read, write, execute, worker or
    /// admin. Repeat it for more. Without it, ingest and read.
    #[arg(long = "scope", value_parser = scope)]
    scopes: Vec<KeyScope>,

    /// The file for the endpoint, the project, the keys and the claim link. It
    /// must not exist yet.
    #[arg(long, default_value = "mcpd.env")]
    env_file: PathBuf,
}

fn scope(raw: &str) -> std::result::Result<KeyScope, String> {
    KeyScope::from_str(raw)
        .map_err(|_| "use ingest, read, write, execute, worker or admin".to_owned())
}

/// The variable that holds the key of a scope. The app that sends runs reads
/// `MCPD_API_KEY`, which every SDK does, so the ingest key has that name.
fn variable(scope: KeyScope) -> String {
    match scope {
        KeyScope::Ingest => "MCPD_API_KEY".to_owned(),
        other => format!("MCPD_{}_KEY", other.as_str().to_uppercase()),
    }
}

/// The key a client command sends for a scope.
///
/// `mcpd signup` writes one key for each scope, so a shell that loaded its file
/// holds the ingest key in `MCPD_API_KEY` and the read key beside it. A key
/// given with `--api-key` is used as it is; `given` differs from the variable
/// only then, because clap fills it from there otherwise.
pub fn key_for(given: Option<&str>, scope: &str) -> Option<String> {
    let set = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let given = given.map(str::to_owned);
    if given.is_some() && given != set("MCPD_API_KEY") {
        return given;
    }
    set(&format!("MCPD_{}_KEY", scope.to_uppercase())).or(given)
}

/// `mcpd signup`: make an account with no person, and keep its keys in a file.
///
/// # Errors
/// When the file exists or cannot be written, and when the daemon cannot be
/// reached or refuses.
pub async fn signup(args: &SignupArgs) -> Result<()> {
    let endpoint = args.endpoint.trim_end_matches('/');
    let path = &args.env_file;
    // Opened before the account is made, so there is never an account whose
    // keys had nowhere to go.
    let mut file = private_file(path)?;
    let ask = AgentSignup { scopes: (!args.scopes.is_empty()).then(|| args.scopes.clone()) };
    let made = match post(&format!("{endpoint}/v1/api/account/signup/agent"), &ask).await {
        Ok(made) => made,
        Err(e) => {
            drop(file);
            let _ = std::fs::remove_file(path);
            return Err(e);
        }
    };
    use std::io::Write;
    file.write_all(env_file(endpoint, &made).as_bytes())
        .with_context(|| format!("writing {}", path.display()))?;

    let day = made.expires_at.date();
    println!("project    {}", made.project);
    println!("keys       {} (secret: do not print or commit it)", path.display());
    println!("claim      {}", made.claim_url);
    println!(
        "\nGive the claim link to the person you work for. With it they set an address and a\n\
         password, and the account is theirs. Without that, it is deleted with its data on {day}."
    );
    println!("\nNext: mcpd check --env-file {}", path.display());
    Ok(())
}

/// Create a file that only this user can read.
fn private_file(path: &Path) -> Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            anyhow::anyhow!(
                "{0} exists, and may hold the keys of an account. Use it with `mcpd check \
                 --env-file {0}`, or name another file with --env-file",
                path.display()
            )
        } else {
            anyhow::Error::new(e).context(format!("creating {}", path.display()))
        }
    })
}

fn env_file(endpoint: &str, made: &AgentAccount) -> String {
    let mut out = format!(
        "# An mcpd account, made by `mcpd signup`. Do not commit this file.\n\
         MCPD_ENDPOINT={endpoint}\nMCPD_PROJECT={}\n",
        made.project
    );
    for key in &made.keys {
        out.push_str(&format!("{}={}\n", variable(key.key.scope), key.secret));
    }
    out.push_str(&format!("MCPD_CLAIM_URL={}\n", made.claim_url));
    out
}

async fn post(url: &str, body: &AgentSignup) -> Result<AgentAccount> {
    let response = client()?.post(url).json(body).send().await.map_err(|e| unreachable(url, e))?;
    let status = response.status();
    let text = response.text().await.context("reading the answer")?;
    if !status.is_success() {
        bail!("no account was made: the daemon answered {status}: {}", message_of(&text));
    }
    serde_json::from_str(&text).context("the daemon's answer is not an account; upgrade mcpd")
}

fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("mcpd/{}", mcpd_core::VERSION))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .context("building the HTTP client")
}

fn unreachable(url: &str, e: reqwest::Error) -> anyhow::Error {
    anyhow::anyhow!("cannot reach {url}: {}", mcpd_server::outbound_error(e))
}

fn message_of(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v["message"].as_str().map(str::to_owned))
        .unwrap_or_else(|| body.chars().take(200).collect())
}

/// What `mcpd check` looks at.
#[derive(Debug, Clone, clap::Args)]
pub struct CheckArgs {
    /// Read the settings from this file, as `mcpd signup` writes it. The
    /// environment is used for what the file does not name.
    #[arg(long)]
    env_file: Option<PathBuf>,
}

/// One line of the report.
struct Finding {
    done: bool,
    what: String,
    /// The command or the step that makes it done.
    next: Option<String>,
}

fn done(what: impl Into<String>) -> Finding {
    Finding { done: true, what: what.into(), next: None }
}

fn todo(what: impl Into<String>, next: impl Into<String>) -> Finding {
    Finding { done: false, what: what.into(), next: Some(next.into()) }
}

/// `mcpd check`: say what an app still needs before its runs can be read.
/// Returns whether everything is done.
///
/// # Errors
/// When the file cannot be read or the HTTP client cannot be built.
pub async fn check(args: &CheckArgs) -> Result<bool> {
    let file = match &args.env_file {
        Some(path) => read_env_file(path)?,
        None => BTreeMap::new(),
    };
    let setting = |name: &str| {
        file.get(name).cloned().or_else(|| std::env::var(name).ok()).filter(|v| !v.is_empty())
    };
    let from = args.env_file.as_ref().map(|p| format!(" --env-file {}", p.display()));
    let findings = inspect(&client()?, &setting, from.as_deref().unwrap_or_default()).await;
    for f in &findings {
        println!("{}  {}", if f.done { "ok  " } else { "todo" }, f.what);
        if let Some(next) = &f.next {
            println!("      {next}");
        }
    }
    Ok(findings.iter().all(|f| f.done))
}

async fn inspect(
    http: &reqwest::Client,
    setting: &dyn Fn(&str) -> Option<String>,
    from: &str,
) -> Vec<Finding> {
    let endpoint = setting("MCPD_ENDPOINT").unwrap_or_else(|| LOCAL.to_owned());
    let endpoint = endpoint.trim_end_matches('/');
    let project = setting("MCPD_PROJECT").unwrap_or_else(|| "default".to_owned());
    let api_key = setting("MCPD_API_KEY");
    // A daemon with no keys, and a person who has one key, both have no
    // separate read key.
    let read_key = setting("MCPD_READ_KEY").or_else(|| api_key.clone());

    let health = http.get(format!("{endpoint}/healthz")).send().await;
    let version = match health {
        Ok(r) if r.status().is_success() => r
            .json::<serde_json::Value>()
            .await
            .ok()
            .and_then(|v| v["version"].as_str().map(str::to_owned)),
        _ => None,
    };
    let Some(version) = version else {
        return vec![todo(
            format!("no daemon answers at {endpoint}"),
            "Start one with `mcpd`, or set MCPD_ENDPOINT to the address of a running one.",
        )];
    };
    let mut out = vec![done(format!("daemon {version} answers at {endpoint}"))];

    // An empty batch stores nothing, and is refused like any other.
    let send = |r: reqwest::RequestBuilder, key: &Option<String>| match key {
        Some(k) => r.bearer_auth(k),
        None => r,
    };
    let ingest =
        http.post(format!("{endpoint}/v1/ingest")).json(&serde_json::json!({ "spans": [] }));
    let sent = send(ingest, &api_key).send().await.map(|r| r.status().as_u16());
    let can_send = matches!(sent, Ok(200));
    out.push(match sent {
        Ok(200) => done("runs can be sent"),
        Ok(401 | 403) => todo(
            "MCPD_API_KEY cannot send runs",
            "Set it to an ingest key: `mcpd signup` makes one, and so does a person's account \
             screen at https://mcpd.sh/app.",
        ),
        Ok(402) => todo(
            "the plan has no events left in this month",
            "A person can change the plan at https://mcpd.sh/app.",
        ),
        Ok(status) => todo(format!("sending a run answers {status}"), "Read the daemon's log."),
        Err(e) => todo(
            format!("sending a run fails: {}", mcpd_server::outbound_error(e)),
            "Try again; if it stays, read the daemon's log.",
        ),
    });

    let url = format!("{endpoint}/v1/api/traces");
    let query = [("project", project.as_str()), ("limit", "1")];
    let read = match send(http.get(url).query(&query), &read_key).send().await {
        Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.ok(),
        _ => None,
    };
    let Some(page) = read else {
        out.push(todo(
            format!("the runs of project {project} cannot be read"),
            "Set MCPD_READ_KEY to a read key of that project, and MCPD_PROJECT to its name.",
        ));
        return out;
    };
    let newest = page["traces"][0].clone();
    out.push(done(format!("the runs of project {project} can be read")));
    out.push(match newest["trace_id"].as_str() {
        Some(id) => done(format!(
            "the newest run is {} ({id})",
            newest["name"].as_str().unwrap_or("unnamed")
        )),
        None if can_send => match elsewhere(http, endpoint, &read_key, &project).await {
            Some(other) => todo(
                format!("no run in project {project}, but there are runs in {other}"),
                "A project named in code wins over MCPD_PROJECT. Remove it there, or set \
                 MCPD_PROJECT to its name.",
            ),
            None => todo(
                "no run has arrived yet",
                format!("Start your app with these settings, then run `mcpd check{from}` again."),
            ),
        },
        None => todo("no run has arrived yet", "First make the key above work."),
    });
    if let Some(url) = setting("MCPD_CLAIM_URL") {
        // Only the person can know whether they opened it, so it is a note
        // and never the reason this command fails.
        out.push(done(format!("a person takes the account over at {url}")));
    }
    out
}

/// The other projects with data that the key reads, for a line of the report.
async fn elsewhere(
    http: &reqwest::Client,
    endpoint: &str,
    key: &Option<String>,
    project: &str,
) -> Option<String> {
    let mut request = http.get(format!("{endpoint}/v1/api/projects"));
    if let Some(k) = key {
        request = request.bearer_auth(k);
    }
    let mut names: Vec<String> = request.send().await.ok()?.json().await.ok()?;
    names.retain(|n| n != project);
    (!names.is_empty()).then(|| names.iter().take(5).cloned().collect::<Vec<_>>().join(", "))
}

fn read_env_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading {}; `mcpd signup` writes one", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.strip_prefix("export ").unwrap_or(l).split_once('='))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().trim_matches(['"', '\'']).to_owned()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skill_only_sends_the_agent_to_the_guide() {
        let body = SKILL.splitn(3, "---").nth(2).expect("front matter");
        assert!(body.contains("mcpd instructions"));
        assert!(body.len() < 900, "a skill is read in full each time; keep it to a pointer");
    }

    #[test]
    fn an_env_file_is_read_the_way_a_shell_reads_it() {
        let dir = std::env::temp_dir().join(format!("mcpd-env-{}", std::process::id()));
        std::fs::write(&dir, "# note\nA=1\nexport B=\"two\"\n\nC='x=y'\n").unwrap();
        let read = read_env_file(&dir).unwrap();
        std::fs::remove_file(&dir).unwrap();
        assert_eq!(read["A"], "1");
        assert_eq!(read["B"], "two");
        assert_eq!(read["C"], "x=y");
    }
}

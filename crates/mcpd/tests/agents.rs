//! What a coding agent does first: read the guide, make an account, check the
//! setup, and send a run. Through the built binary, because the promise is
//! about commands that ask nothing and print what the guide says.
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

const GUIDE: &str = include_str!("../src/instructions.md");
const LOCAL: &str = "http://localhost:4317";

struct Daemon {
    child: Child,
    endpoint: String,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("a free port")
        .port()
}

fn mcpd() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mcpd"));
    c.env_clear().env("PATH", std::env::var("PATH").unwrap_or_default());
    c.stdin(Stdio::null());
    c
}

fn folder(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir =
        std::env::temp_dir().join(format!("mcpd-agents-{name}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// A daemon that anyone may sign up on, with no mail.
///
/// It takes a port of its own choice and the log names it. A port picked here
/// and released can go to another process first, and a connection to it then
/// says nothing about this daemon.
fn open_daemon(dir: &Path) -> Daemon {
    let mut child = mcpd()
        .arg("--data")
        .arg(dir.join("mcpd.db"))
        .args(["--listen", "127.0.0.1:0", "--signup", "--skip-email-verification"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start mcpd");
    let mut log = BufReader::new(child.stdout.take().expect("the log")).lines();
    let mut seen = Vec::new();
    let endpoint = log.by_ref().map_while(Result::ok).find_map(|line| {
        let at = line.split_once("listening on http://").map(|(_, at)| format!("http://{at}"));
        seen.push(line);
        at
    });
    // The rest is read and dropped, so that a full pipe never stops the daemon.
    std::thread::spawn(move || log.for_each(drop));
    let mut daemon = Daemon { child, endpoint: String::new() };
    daemon.endpoint = endpoint.unwrap_or_else(|| panic!("mcpd never listened: {seen:#?}"));
    daemon
}

fn out(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn an_agent_signs_up_and_its_keys_stay_in_the_file() {
    let dir = folder("signup");
    let daemon = open_daemon(&dir);
    let signup = || {
        let mut c = mcpd();
        c.current_dir(&dir).args(["signup", "--scope", "read", "--scope", "ingest"]);
        c.args(["--endpoint", &daemon.endpoint]).output().expect("run mcpd signup")
    };
    let made = signup();
    assert!(made.status.success(), "{}", out(&made));
    let env = std::fs::read_to_string(dir.join("mcpd.env")).expect("the env file");
    let value = |name: &str| {
        let line = env.lines().find_map(|l| l.strip_prefix(&format!("{name}=")));
        line.unwrap_or_else(|| panic!("no {name} in {env}")).to_owned()
    };
    assert_eq!(value("MCPD_ENDPOINT"), daemon.endpoint);
    for secret in ["MCPD_API_KEY", "MCPD_READ_KEY"] {
        assert!(value(secret).starts_with("mcpdk_"));
        assert!(!out(&made).contains(&value(secret)), "{secret} was printed");
    }
    assert!(out(&made).contains(&value("MCPD_CLAIM_URL")), "{}", out(&made));
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(dir.join("mcpd.env")).unwrap().permissions(),
    );
    assert_eq!(mode & 0o777, 0o600, "another user could read the keys");

    // A second run would lose the first account's keys.
    let again = signup();
    assert!(!again.status.success());
    assert!(out(&again).contains("mcpd check --env-file"), "{}", out(&again));
    assert_eq!(std::fs::read_to_string(dir.join("mcpd.env")).unwrap(), env);

    let check = || {
        let mut c = mcpd();
        c.current_dir(&dir).args(["check", "--env-file", "mcpd.env"]);
        c.output().expect("run mcpd check")
    };
    let before = check();
    assert_eq!(before.status.code(), Some(1), "{}", out(&before));
    assert!(out(&before).contains("todo  no run has arrived yet"), "{}", out(&before));

    // `mcpd api` takes the key of the scope the endpoint needs.
    let api = |id: &str, args: &str| {
        let mut c = mcpd();
        for line in env.lines().filter(|l| !l.starts_with('#')) {
            let (k, v) = line.split_once('=').unwrap();
            c.env(k, v);
        }
        c.args(["api", id, args]).output().expect("run mcpd api")
    };
    let span = format!(
        r#"{{"spans":[{{"trace_id":"0af7651916cd43dd8448eb211c80319c","span_id":"b7ad6b7169203331",
        "name":"support_agent","kind":"agent_run","status":"ok","start_time":"2026-12-01T00:00:00Z",
        "received_at":"2026-12-01T00:00:00Z","is_root":true,"is_event":false,
        "correlation":{{"project":"{}"}}}}]}}"#,
        value("MCPD_PROJECT")
    );
    let sent = api("ingest_native", &span);
    assert!(out(&sent).contains("\"accepted\": 1"), "{}", out(&sent));
    let read = api("list_traces", r#"{"limit":1}"#);
    assert!(out(&read).contains("support_agent"), "{}", out(&read));
    let after = check();
    assert_eq!(after.status.code(), Some(0), "{}", out(&after));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_refused_sign_up_leaves_no_file_and_says_why() {
    let dir = folder("refused");
    let r = mcpd()
        .current_dir(&dir)
        .args(["signup", "--endpoint", "http://127.0.0.1:1"])
        .output()
        .expect("run mcpd signup");
    assert!(!r.status.success());
    assert!(out(&r).contains("cannot reach"), "{}", out(&r));
    assert!(!dir.join("mcpd.env").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn init_writes_the_skill_and_keeps_a_changed_one() {
    let dir = folder("init");
    let init = |more: &[&str]| {
        mcpd().current_dir(&dir).arg("init").args(more).output().expect("run mcpd init")
    };
    assert!(init(&[]).status.success());
    let file = dir.join(".claude/skills/mcpd/SKILL.md");
    let skill = std::fs::read_to_string(&file).expect("the skill");
    assert!(skill.starts_with("---\nname: mcpd\n"), "{skill}");
    assert!(dir.join(".agents/skills/mcpd/SKILL.md").exists());
    assert!(init(&[]).status.success(), "a second run changes nothing");
    std::fs::write(&file, "mine").unwrap();
    assert!(!init(&[]).status.success());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");
    assert!(init(&["--force"]).status.success());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), skill);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn help_and_instructions_lead_to_the_guide() {
    let help = out(&mcpd().arg("--help").output().unwrap());
    assert!(help.contains("For agents:"), "{help}");
    let printed = mcpd().arg("instructions").output().unwrap();
    let text = String::from_utf8(printed.stdout).unwrap();
    assert!(text.starts_with("# mcpd for coding agents\n"));
    assert!(text.contains(GUIDE.trim_end()));
}

/// The code blocks of the guide: language and text.
fn blocks() -> Vec<(&'static str, &'static str)> {
    let mut parts = GUIDE.split("```");
    let mut out = Vec::new();
    while let (Some(_), Some(block)) = (parts.next(), parts.next()) {
        out.push(block.split_once('\n').expect("a language"));
    }
    out
}

/// Every command of the guide runs as it is written, and prints what the guide
/// shows below it. Left out: what installs software, changes another tool's
/// settings, or makes an account on the hosted daemon.
#[test]
fn the_commands_of_the_guide_do_what_it_says() {
    const ELSEWHERE: [&str; 4] = ["install.sh", "docker run", "claude mcp", "mcpd signup"];
    let dir = folder("guide");
    let port = free_port();
    let here = format!("http://localhost:{port}");
    let mut script = String::from("set -e\n");
    let mut shown = Vec::new();
    let mut ran = false;
    let mut count = 0;
    for (language, text) in blocks() {
        if language == "sh" {
            ran = !ELSEWHERE.iter().any(|e| text.contains(e));
            if ran {
                count += 1;
                // `|| true`: `mcpd check` exits 1 by design before a run.
                script.push_str(&format!("echo '@@{count}'\n"));
                script.push_str(&text.replace("mcpd check\n", "mcpd check || true\n"));
            }
        } else if ran {
            shown.push((count, text));
        }
    }
    script.push_str("kill %1\n");
    let script = script
        .replace("--listen 127.0.0.1:4317", &format!("--listen 127.0.0.1:{port}"))
        .replace(LOCAL, &here);
    let bin = Path::new(env!("CARGO_BIN_EXE_mcpd")).parent().unwrap().display().to_string();
    let path = format!("{bin}:{}", std::env::var("PATH").unwrap_or_default());
    let run = Command::new("bash")
        .env_clear()
        .env("PATH", path)
        .current_dir(&dir)
        .args(["-mc", &script])
        .output()
        .expect("run bash");
    let printed = String::from_utf8_lossy(&run.stdout).replace(&here, LOCAL);
    assert!(run.status.success(), "{printed}\n{}", String::from_utf8_lossy(&run.stderr));
    assert!(count >= 5 && shown.len() >= 2, "the guide lost its blocks: {count}, {shown:?}");
    for (n, expected) in shown {
        let from = printed.split_once(&format!("@@{n}\n")).expect("the block ran").1;
        let got = from.split("@@").next().unwrap_or_default();
        assert_eq!(got.trim(), expected.trim(), "block {n} prints something else");
    }
    for read in ["I could not look it up.", "the orders API did not answer", "\"has_more\""] {
        assert!(printed.contains(read), "{read:?} was not read back:\n{printed}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

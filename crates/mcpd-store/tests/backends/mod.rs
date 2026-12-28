//! The backends a suite here runs on, and a database as a release wrote it.
//!
//! SQLite needs nothing. Postgres runs when `MCPD_TEST_POSTGRES_URL` names a
//! server and ClickHouse when `MCPD_TEST_CLICKHOUSE_URL` does. With
//! `MCPD_REQUIRE_LIVE` set, reaching neither is a failure rather than a skip.

// Each suite that includes this module uses part of it.
#![allow(dead_code)]

use mcpd_core::{Correlation, Span, SpanKind, SpanStatus};
use mcpd_store::{
    Batch, ClickHouseConfig, ClickHouseStore, PostgresConfig, PostgresStore, SqliteStore, Store,
};
use std::path::PathBuf;
use time::{Duration, OffsetDateTime};

/// A backend under test.
pub struct Backend {
    /// The store, already migrated.
    pub store: Box<dyn Store>,
}

/// A name no other run of any suite will produce. The servers keep what
/// earlier runs wrote, so a fixed project name would read its predecessor's
/// rows.
pub fn unique(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "{prefix}-{}-{}-{}",
        std::process::id(),
        OffsetDateTime::now_utc().unix_timestamp_nanos(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

fn url_of(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn urls() -> (Option<String>, Option<String>) {
    let (pg, ch) = (url_of("MCPD_TEST_POSTGRES_URL"), url_of("MCPD_TEST_CLICKHOUSE_URL"));
    if pg.is_none() && ch.is_none() {
        assert!(
            std::env::var("MCPD_REQUIRE_LIVE").is_err(),
            "MCPD_REQUIRE_LIVE is set but neither MCPD_TEST_POSTGRES_URL nor \
             MCPD_TEST_CLICKHOUSE_URL is, so this suite would have reported green having reached \
             SQLite and nothing else"
        );
        eprintln!("no server is named, so only SQLite is tested here");
    }
    (pg, ch)
}

/// Every backend this run can reach, each on a migrated database.
///
/// `suite` names the ClickHouse database, so two suites running at once do not
/// migrate one database together.
pub async fn reach(suite: &str) -> Vec<Backend> {
    let (pg, ch) = urls();
    let dir = std::env::temp_dir().join(unique(&format!("mcpd-{suite}")));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let sqlite = SqliteStore::open(dir.join("store.db"), 2).expect("open sqlite");
    let mut stores: Vec<Box<dyn Store>> = vec![Box::new(sqlite)];
    if let Some(url) = pg {
        stores.push(Box::new(postgres(url)));
    }
    if let Some(url) = ch {
        let database = format!("mcpd_{suite}_{}", std::process::id());
        stores.push(Box::new(clickhouse(url, database)));
    }
    let mut out = Vec::new();
    for store in stores {
        store.migrate().await.unwrap_or_else(|e| panic!("migrate {}: {e}", store.name()));
        out.push(Backend { store });
    }
    out
}

fn postgres(url: String) -> PostgresStore {
    PostgresStore::new(PostgresConfig { url, ..Default::default() }).expect("a postgres store")
}

fn clickhouse(url: String, database: String) -> ClickHouseStore {
    ClickHouseStore::new(ClickHouseConfig { url, database, ..Default::default() })
        .expect("a clickhouse store")
}

/// One finished step of `kind`, a hundred milliseconds long. `n` makes its id
/// and its place in the run.
pub fn span(project: &str, trace: &str, n: u64, parent: Option<u64>, kind: SpanKind) -> Span {
    let start = OffsetDateTime::now_utc() - Duration::minutes(5) + Duration::milliseconds(n as i64);
    let id = |n: u64| format!("{:08x}{n:08x}", fnv(trace));
    Span {
        trace_id: trace.to_owned(),
        span_id: id(n),
        parent_span_id: parent.map(id),
        external_parent_span_id: None,
        name: format!("{}-{n}", kind.as_str()),
        kind,
        status: SpanStatus::Ok,
        start_time: start,
        end_time: Some(start + Duration::milliseconds(100)),
        duration_ns: Some(100_000_000),
        is_root: parent.is_none(),
        is_event: false,
        entity_kind: None,
        entity_id: None,
        entity_name: None,
        input: None,
        output: None,
        attributes: None,
        metadata: None,
        usage: None,
        cost: None,
        model_parameters: None,
        time_to_first_token_ms: None,
        finish_reason: None,
        outcome: None,
        tool_version: None,
        mcp_server: None,
        error: None,
        links: None,
        tags: None,
        correlation: Correlation::for_project(project.to_owned(), None),
        model: None,
        provider: None,
        received_at: start,
        ingest_key: None,
    }
}

/// Span ids are unique across a project in these suites, so they carry a hash
/// of the trace they belong to.
fn fnv(s: &str) -> u32 {
    s.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

/// A database the last released schema created, before this build opens it.
pub enum Released {
    /// A file, written by schema version 8.
    Sqlite(PathBuf),
    /// A database of its own, written by schema version 8.
    Postgres {
        /// The server's own database, which the scratch one is dropped from.
        server: String,
        /// The scratch database's name.
        name: String,
        /// How to reach it.
        url: String,
    },
    /// A database of its own, written by schema version 5.
    ClickHouse {
        /// The server.
        url: String,
        /// The scratch database's name.
        name: String,
    },
}

/// A released database on every backend this run can reach.
pub async fn released() -> Vec<Released> {
    let (pg, ch) = urls();
    let name = unique("mcpd_released").replace('-', "_");
    let path = std::env::temp_dir().join(format!("{name}.db"));
    {
        let c = rusqlite::Connection::open(&path).expect("a scratch file");
        c.execute_batch(include_str!("../fixtures/sqlite-schema-v8.sql")).expect("the old schema");
        c.execute("INSERT INTO schema_version (version, applied_at) VALUES (8, 0)", [])
            .expect("record version 8");
    }
    let mut out = vec![Released::Sqlite(path)];
    if let Some(server) = pg {
        let (base, _) = server.rsplit_once('/').expect("the URL names a database");
        let url = format!("{base}/{name}");
        pg_batch(&server, &format!("CREATE DATABASE {name}")).await;
        pg_batch(&url, include_str!("../fixtures/postgres-schema-v8.sql")).await;
        pg_batch(&url, "INSERT INTO schema_version VALUES (8, 0)").await;
        out.push(Released::Postgres { server, name: name.clone(), url });
    }
    if let Some(url) = ch {
        for sql in include_str!("../fixtures/clickhouse-schema-v5.sql").split(';') {
            let sql = sql.trim();
            if sql.is_empty() {
                continue;
            }
            let sql = if sql.starts_with("CREATE DATABASE") {
                format!("CREATE DATABASE {name}")
            } else {
                sql.replace("mcpd.", &format!("{name}."))
            };
            ch_run(&url, &sql, String::new()).await;
        }
        let row = "INSERT INTO DB.schema_version VALUES (5, 'released', now64(9))";
        ch_run(&url, &row.replace("DB", &name), String::new()).await;
        out.push(Released::ClickHouse { url, name });
    }
    out
}

impl Released {
    /// Write spans the way the released build did: the columns it had, and a
    /// `traces` row that carries nothing newer.
    pub async fn insert_as_released(&self, batch: &Batch) {
        let nanos = |t: OffsetDateTime| t.unix_timestamp_nanos() as i64;
        let text = |v: Option<String>| match v {
            Some(v) => format!("'{}'", v.replace('\'', "''")),
            None => "NULL".to_owned(),
        };
        let json = |v: &Option<serde_json::Value>| v.as_ref().map(ToString::to_string);
        let columns = "trace_id, span_id, parent_span_id, name, kind, status, start_time, \
                       end_time, duration_ns, is_root, is_event, attributes, metadata, project, \
                       resource_id, run_id, received_at";
        let flag = |b: bool| match self {
            Self::Postgres { .. } => b.to_string(),
            _ => u8::from(b).to_string(),
        };
        let rows: Vec<String> = batch
            .spans
            .iter()
            .map(|s| {
                [
                    text(Some(s.trace_id.clone())),
                    text(Some(s.span_id.clone())),
                    text(s.parent_span_id.clone()),
                    text(Some(s.name.clone())),
                    text(Some(s.kind.to_string())),
                    text(Some(s.status.to_string())),
                    nanos(s.start_time).to_string(),
                    s.end_time.map_or("NULL".to_owned(), |t| nanos(t).to_string()),
                    s.duration_ns.map_or("NULL".to_owned(), |d| d.to_string()),
                    flag(s.parent_span_id.is_none()),
                    flag(s.is_event),
                    text(json(&s.attributes)),
                    text(json(&s.metadata)),
                    text(Some(s.correlation.project.clone())),
                    text(s.correlation.resource_id.clone()),
                    text(s.correlation.run_id.clone()),
                    nanos(s.received_at).to_string(),
                ]
                .join(", ")
            })
            .collect();
        let values = format!("({})", rows.join("), ("));
        match self {
            Self::Sqlite(path) => rusqlite::Connection::open(path)
                .and_then(|c| {
                    c.execute_batch(&format!("INSERT INTO spans ({columns}) VALUES {values}"))
                })
                .expect("insert as released"),
            Self::Postgres { url, .. } => {
                pg_batch(url, &format!("INSERT INTO spans ({columns}) VALUES {values}")).await;
            }
            Self::ClickHouse { url, name } => {
                // The default format reads a number into a DateTime64 as
                // seconds, so the rows go in as JSON with the nanoseconds
                // written out, which is what the store itself sends.
                let stamp = |t: OffsetDateTime| {
                    let f = time::macros::format_description!(
                        "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:9]"
                    );
                    t.format(&f).expect("a timestamp")
                };
                let body: Vec<String> = batch
                    .spans
                    .iter()
                    .map(|s| {
                        serde_json::json!({
                            "trace_id": s.trace_id, "span_id": s.span_id,
                            "parent_span_id": s.parent_span_id.clone().unwrap_or_default(),
                            "name": s.name, "kind": s.kind.as_str(), "status": s.status.as_str(),
                            "start_time": stamp(s.start_time), "end_time": s.end_time.map(stamp),
                            "duration_ns": s.duration_ns,
                            "is_root": u8::from(s.parent_span_id.is_none()),
                            "is_event": u8::from(s.is_event),
                            "attributes": json(&s.attributes).unwrap_or_default(),
                            "metadata": json(&s.metadata).unwrap_or_default(),
                            "project": s.correlation.project,
                            "resource_id": s.correlation.resource_id.clone().unwrap_or_default(),
                            "run_id": s.correlation.run_id.clone().unwrap_or_default(),
                            "received_at": stamp(s.received_at),
                        })
                        .to_string()
                    })
                    .collect();
                let sql = format!("INSERT INTO {name}.spans FORMAT JSONEachRow");
                ch_run(url, &sql, body.join("\n")).await;
            }
        }
    }

    /// Open the database with this build, without migrating it.
    pub async fn open(&self) -> Box<dyn Store> {
        match self {
            Self::Sqlite(path) => Box::new(SqliteStore::open(path, 1).expect("open sqlite")),
            Self::Postgres { url, .. } => Box::new(postgres(url.clone())),
            Self::ClickHouse { url, name } => Box::new(clickhouse(url.clone(), name.clone())),
        }
    }

    /// Close the store and remove the database.
    pub async fn drop(self, store: Box<dyn Store>) {
        std::mem::drop(store);
        match self {
            Self::Sqlite(path) => {
                for end in ["", "-wal", "-shm"] {
                    let _ = std::fs::remove_file(format!("{}{end}", path.display()));
                }
            }
            Self::Postgres { server, name, .. } => {
                pg_batch(&server, &format!("DROP DATABASE {name} WITH (FORCE)")).await;
            }
            Self::ClickHouse { url, name } => {
                ch_run(&url, &format!("DROP DATABASE {name}"), String::new()).await;
            }
        }
    }
}

async fn pg_batch(url: &str, sql: &str) {
    let (client, conn) =
        tokio_postgres::connect(url, tokio_postgres::NoTls).await.expect("reach postgres");
    tokio::spawn(async move {
        let _ = conn.await;
    });
    client.batch_execute(sql).await.unwrap_or_else(|e| panic!("{e:?}: {sql:.200}"));
}

async fn ch_run(url: &str, sql: &str, body: String) {
    let res = reqwest::Client::new()
        .post(url)
        .query(&[("query", sql)])
        .header("content-length", body.len())
        .body(body)
        .send()
        .await
        .expect("reach clickhouse");
    let status = res.status();
    let text = res.text().await.unwrap_or_default();
    assert!(status.is_success(), "{status}: {text}: {sql:.200}");
}

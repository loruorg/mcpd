//! Datasets and experiments, through the `Store` trait.
//!
//! Every assertion in this file runs against each backend the build can reach:
//! SQLite always, and Postgres too when `MCPD_TEST_POSTGRES_URL` names a server,
//! the same gate `postgres.rs` uses. The backends were written from different
//! statements, so a behaviour proved on one of them is not proved.
//!
//! ClickHouse is the third, when `MCPD_TEST_CLICKHOUSE_URL` names a server.

use mcpd_core::{
    Correlation, Cost, Dataset, DatasetItem, DatasetItemChangeKind, DatasetTurn, Experiment,
    ExperimentStatus, ExperimentVerdict, ExperimentWorkflow, PassMarks, ScorerConfig, Span,
    VerdictStatus,
};
use mcpd_store::{
    Batch, CaseState, ClickHouseConfig, ClickHouseStore, DocKind, ExperimentCase, NewDocument,
    PostgresConfig, PostgresStore, SqliteStore, Store,
};
use serde_json::json;
use time::{Duration, OffsetDateTime};

/// A backend under test, with the name to name in a failure. Without it a
/// failing assertion says nothing about which store is wrong.
type Backend = (&'static str, Box<dyn Store>);

/// Every backend this build can reach, each already migrated.
///
/// SQLite gets a fresh file per call, so tests cannot see each other's rows.
/// Postgres is shared and durable, which is what `unique` is for.
async fn backends() -> Vec<Backend> {
    require_live();
    let mut out: Vec<Backend> = Vec::new();

    let dir = std::env::temp_dir().join(format!("mcpd-datasets-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let sqlite =
        SqliteStore::open(dir.join(format!("{}.db", unique("store"))), 2).expect("open sqlite");
    sqlite.migrate().await.expect("migrate sqlite");
    out.push(("sqlite", Box::new(sqlite)));

    if let Ok(url) = std::env::var("MCPD_TEST_POSTGRES_URL") {
        let pg = PostgresStore::new(PostgresConfig { url, ..Default::default() })
            .expect("build the postgres store");
        pg.migrate().await.expect("migrate postgres");
        out.push(("postgres", Box::new(pg)));
    }
    if let Some(ch) = clickhouse_store().await {
        out.push(("clickhouse", Box::new(ch)));
    }
    out
}

/// The ClickHouse store, when `MCPD_TEST_CLICKHOUSE_URL` names a server.
///
/// A database of its own per process, the way `clickhouse.rs` does it, so a run
/// of this file cannot read rows another test binary wrote.
///
/// Guarded like [`backends`], so the ClickHouse-only test below cannot skip
/// unnoticed in a job that set `MCPD_REQUIRE_LIVE` and then reached nothing.
async fn clickhouse_store() -> Option<ClickHouseStore> {
    require_live();
    let url = std::env::var("MCPD_TEST_CLICKHOUSE_URL").ok()?;
    let ch = ClickHouseStore::new(ClickHouseConfig {
        url,
        database: format!("mcpd_datasets_{}", std::process::id()),
        ..Default::default()
    })
    .expect("build the clickhouse store");
    ch.migrate().await.expect("migrate clickhouse");
    Some(ch)
}

/// Fail rather than skip when a job that started a service loses the variable
/// pointing at it.
///
/// SQLite is always here, so this file can never skip outright, and that makes
/// the silence worse rather than better: with no URL the suite still reports
/// every test green, having proved on one backend what it meant to prove on
/// two. `MCPD_REQUIRE_LIVE` turns that into a failure. It is the same guard
/// `postgres.rs` and `clickhouse.rs` carry, and the same one the SDK live
/// suites carry.
///
/// It asks for one live URL rather than naming which. The Postgres job supplies
/// Postgres and the ClickHouse job supplies ClickHouse, and neither has the
/// other, so demanding a particular one would fail a job that was configured
/// correctly.
fn require_live() {
    if std::env::var("MCPD_REQUIRE_LIVE").is_err() {
        return;
    }
    let names = ["MCPD_TEST_POSTGRES_URL", "MCPD_TEST_CLICKHOUSE_URL"];
    assert!(
        names.iter().any(|n| std::env::var(n).is_ok()),
        "MCPD_REQUIRE_LIVE is set but neither MCPD_TEST_POSTGRES_URL nor \
         MCPD_TEST_CLICKHOUSE_URL is, so this suite would have reported green \
         having reached SQLite and nothing else. That is the exact silence this \
         variable exists to break."
    );
}

/// A name no other run of this suite will produce.
///
/// Postgres keeps what earlier runs wrote. A fixed dataset id or project name
/// would make the second run of this file read the first run's rows, so the
/// tests would only pass against a database nobody had used.
fn unique(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "{prefix}-{}-{}-{}",
        std::process::id(),
        OffsetDateTime::now_utc().unix_timestamp_nanos(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

/// Only the project and the environment have a column on a dataset or an
/// experiment. The rest of a `Correlation` is left empty here so the fixture
/// can be compared with what came back, whole.
fn corr(project: &str) -> Correlation {
    Correlation {
        project: project.to_owned(),
        environment: Some("staging".into()),
        service_name: None,
        service_version: None,
        session_id: None,
        thread_id: None,
        user_id: None,
        resource_id: None,
        run_id: None,
        request_id: None,
        experiment_id: None,
        release: None,
    }
}

/// A fixed instant carrying a nanosecond part, so a column that rounded to the
/// second or the millisecond would not survive a comparison.
fn created() -> OffsetDateTime {
    OffsetDateTime::UNIX_EPOCH
        + Duration::seconds(1_700_000_000)
        + Duration::nanoseconds(123_456_789)
}

fn dataset(id: &str, project: &str) -> Dataset {
    Dataset {
        dataset_id: id.to_owned(),
        name: "Refunds a person marked wrong".into(),
        description: Some("Captured from production, one case per complaint".into()),
        item_count: 0,
        input_schema: Some(json!({ "type": "object" })),
        expected_schema: None,
        created_at: created(),
        correlation: corr(project),
    }
}

fn item(dataset_id: &str, n: u32) -> DatasetItem {
    DatasetItem {
        item_id: format!("{dataset_id}-item-{n}"),
        dataset_id: dataset_id.to_owned(),
        input: json!({ "question": format!("where is order {n}") }),
        expected: Some(json!({ "text": "it shipped on Tuesday" })),
        turns: Some(vec![DatasetTurn {
            input: json!("and the refund?"),
            expected: Some(json!("on its way")),
            scorers: Some(vec!["contains".into()]),
        }]),
        tool_mocks: Some(Vec::new()),
        scorers: Some(vec!["answered".into()]),
        metadata: Some(json!({ "difficulty": "hard" })),
        source_trace_id: Some(format!("{:032x}", 0x00c0_ffee_u64 + u64::from(n))),
    }
}

fn find_dataset(list: &[Dataset], id: &str, backend: &str) -> Dataset {
    list.iter()
        .find(|d| d.dataset_id == id)
        .unwrap_or_else(|| panic!("{backend} did not list dataset {id}"))
        .clone()
}

fn find_experiment(list: &[Experiment], id: &str, backend: &str) -> Experiment {
    list.iter()
        .find(|e| e.experiment_id == id)
        .unwrap_or_else(|| panic!("{backend} did not list experiment {id}"))
        .clone()
}

#[tokio::test]
async fn a_dataset_comes_back_exactly_as_it_went_in() {
    let project = unique("project");
    let id = unique("dataset");
    let want = dataset(&id, &project);

    for (backend, store) in backends().await {
        store.put_dataset(&want).await.expect("put the dataset");

        let listed = store.list_datasets(&project).await.expect("list datasets");
        let got = find_dataset(&listed, &id, backend);
        // Compared whole: the name, the description, the item count, the
        // nanosecond-precise instant and the correlation all have to survive,
        // and nothing may be invented on the way back.
        assert_eq!(got, want, "{backend} changed the dataset");
        assert_eq!(got.created_at, created(), "{backend} lost time precision");
        assert_eq!(got.correlation.project, project, "{backend} lost the project");
        assert_eq!(
            got.correlation.environment.as_deref(),
            Some("staging"),
            "{backend} lost the environment"
        );
    }
}

#[tokio::test]
async fn adding_the_same_item_twice_does_not_double_the_item_count() {
    let project = unique("project");
    let id = unique("dataset");

    for (backend, store) in backends().await {
        store.put_dataset(&dataset(&id, &project)).await.expect("put the dataset");

        let first: Vec<DatasetItem> = (0..3).map(|n| item(&id, n)).collect();
        let added = store.add_dataset_items(&id, &first, None).await.expect("add three cases");
        assert_eq!(added, 3, "{backend} did not report three cases added");

        let after_first = find_dataset(
            &store.list_datasets(&project).await.expect("list datasets"),
            &id,
            backend,
        );
        assert_eq!(after_first.item_count, 3, "{backend} counted the first add wrong");

        // The count is recomputed rather than incremented for exactly this
        // case: a capture that is retried, or an item edited in place, must not
        // inflate the number the dataset page shows.
        store.add_dataset_items(&id, &first, None).await.expect("add the same three again");
        let after_repeat = find_dataset(
            &store.list_datasets(&project).await.expect("list datasets"),
            &id,
            backend,
        );
        assert_eq!(
            after_repeat.item_count, 3,
            "{backend} double counted three items that were added twice"
        );
        assert_eq!(
            store.list_dataset_items(&id, 100).await.expect("read the cases").len(),
            3,
            "{backend} stored a second copy of an item id"
        );

        // A repeat mixed with something new still has to land on the true
        // total, which an implementation that only skipped duplicates would
        // also pass, and one that incremented by the batch size would not.
        store
            .add_dataset_items(&id, &[item(&id, 1), item(&id, 9)], None)
            .await
            .expect("add one repeat and one new case");
        let after_mixed = find_dataset(
            &store.list_datasets(&project).await.expect("list datasets"),
            &id,
            backend,
        );
        assert_eq!(after_mixed.item_count, 4, "{backend} miscounted a mixed add");
    }
}

#[tokio::test]
async fn listing_dataset_items_stops_at_the_limit_and_keeps_the_source_trace() {
    let project = unique("project");
    let id = unique("dataset");
    let items: Vec<DatasetItem> = (0..5).map(|n| item(&id, n)).collect();

    for (backend, store) in backends().await {
        store.put_dataset(&dataset(&id, &project)).await.expect("put the dataset");
        store.add_dataset_items(&id, &items, None).await.expect("add five cases");

        let page = store.list_dataset_items(&id, 2).await.expect("read a short page");
        assert_eq!(page.len(), 2, "{backend} returned more than the limit asked for");
        // Which two arrive is not specified, and the backends do order them
        // differently, so each one is matched by id rather than by position.
        for got in &page {
            let want = items
                .iter()
                .find(|w| w.item_id == got.item_id)
                .unwrap_or_else(|| panic!("{backend} returned an item nobody added"));
            assert_eq!(got, want, "{backend} altered a case");
        }

        let all = store.list_dataset_items(&id, 100).await.expect("read every case");
        assert_eq!(all.len(), 5, "{backend} lost a case");
        for want in &items {
            let got = all
                .iter()
                .find(|g| g.item_id == want.item_id)
                .unwrap_or_else(|| panic!("{backend} did not return {}", want.item_id));
            // The trace id is the whole point of a captured case: it is how a
            // bug report stays traceable back to the run it came from.
            assert_eq!(
                got.source_trace_id, want.source_trace_id,
                "{backend} lost the source trace of {}",
                want.item_id
            );
            assert_eq!(got, want, "{backend} altered {}", want.item_id);
        }
    }
}

#[tokio::test]
async fn an_experiment_comes_back_whole_including_one_that_never_started() {
    let project = unique("project");
    let dataset_id = unique("dataset");
    let ran_id = unique("experiment");
    let pending_id = unique("experiment");

    let ran = Experiment {
        experiment_id: ran_id.clone(),
        name: "gpt-4o against the refund set".into(),
        dataset_id: dataset_id.clone(),
        dataset_version: Some(3),
        status: ExperimentStatus::Succeeded,
        started_at: Some(created()),
        finished_at: Some(created() + Duration::minutes(4)),
        item_count: 42,
        scorers: Some(vec!["exact_match".into()]),
        config: Some(ScorerConfig { max_ms: Some(900.0), ..Default::default() }),
        pass_marks: Some(PassMarks { gates: vec!["no_errors".into()], thresholds: Vec::new() }),
        verdict: Some(ExperimentVerdict {
            status: VerdictStatus::Passed,
            marks: Vec::new(),
            decided_at: created(),
        }),
        workflow: Some(ExperimentWorkflow {
            definition_id: "refunds".into(),
            version: 2,
            concurrency: 4,
        }),
        summary: Some(json!({ "exact_match": { "mean": 0.75, "count": 42 } })),
        baseline_id: Some("baseline-7".into()),
        cost: Some(Cost {
            currency: "USD".into(),
            input_cost: Some(0.25),
            output_cost: Some(0.5),
            total_cost: Some(0.75),
            price_book: Some("builtin".into()),
            is_estimated: true,
        }),
        error: None,
        metadata: Some(json!({ "git_sha": "9f1c2ab" })),
        correlation: corr(&project),
    };
    // Created and not started yet, which is the state every experiment passes
    // through and the one a nullable column gets wrong.
    let pending = Experiment {
        experiment_id: pending_id.clone(),
        name: "queued rerun".into(),
        dataset_id: dataset_id.clone(),
        dataset_version: None,
        status: ExperimentStatus::Pending,
        started_at: None,
        finished_at: None,
        item_count: 0,
        scorers: None,
        config: None,
        pass_marks: None,
        verdict: None,
        workflow: None,
        summary: None,
        baseline_id: None,
        cost: None,
        error: None,
        metadata: None,
        correlation: corr(&project),
    };

    for (backend, store) in backends().await {
        store.put_experiment(&ran).await.expect("put the finished experiment");
        store.put_experiment(&pending).await.expect("put the pending experiment");

        let listed = store.list_experiments(&project).await.expect("list experiments");
        assert_eq!(listed.len(), 2, "{backend} listed the wrong number of experiments");

        assert_eq!(find_experiment(&listed, &ran_id, backend), ran, "{backend} changed the run");
        let got_pending = find_experiment(&listed, &pending_id, backend);
        assert_eq!(got_pending, pending, "{backend} changed the pending experiment");
        assert!(
            got_pending.started_at.is_none(),
            "{backend} invented a start time for an experiment that never started"
        );

        // Newest first, and one that never started has nothing to be newest
        // by, so it sorts last rather than to the top.
        assert_eq!(listed[0].experiment_id, ran_id, "{backend} did not list the newest first");
        assert_eq!(listed[1].experiment_id, pending_id, "{backend} sorted a null start to the top");
    }
}

#[tokio::test]
async fn a_dataset_in_one_project_is_never_listed_under_another() {
    let project_a = unique("project");
    let project_b = unique("project");
    let in_a = unique("dataset");
    let in_b = unique("dataset");

    for (backend, store) in backends().await {
        store.put_dataset(&dataset(&in_a, &project_a)).await.expect("put A");
        store.put_dataset(&dataset(&in_b, &project_b)).await.expect("put B");

        let a = store.list_datasets(&project_a).await.expect("list A");
        let b = store.list_datasets(&project_b).await.expect("list B");

        assert_eq!(a.len(), 1, "{backend} listed more than project A's own dataset");
        assert_eq!(a[0].dataset_id, in_a, "{backend} listed the wrong dataset for A");
        assert_eq!(b.len(), 1, "{backend} listed more than project B's own dataset");
        assert_eq!(b[0].dataset_id, in_b, "{backend} listed the wrong dataset for B");
        assert!(
            !a.iter().any(|d| d.dataset_id == in_b),
            "{backend} leaked project B's dataset into project A"
        );
    }
}

#[tokio::test]
async fn an_experiment_in_one_project_is_never_listed_under_another() {
    let project_a = unique("project");
    let project_b = unique("project");
    let in_a = unique("experiment");
    let in_b = unique("experiment");

    let experiment = |id: &str, project: &str| Experiment {
        experiment_id: id.to_owned(),
        name: "nightly".into(),
        dataset_id: "shared-dataset".into(),
        dataset_version: None,
        status: ExperimentStatus::Running,
        started_at: Some(created()),
        finished_at: None,
        item_count: 3,
        scorers: None,
        config: None,
        pass_marks: None,
        verdict: None,
        workflow: None,
        summary: None,
        baseline_id: None,
        cost: None,
        error: None,
        metadata: None,
        correlation: corr(project),
    };

    for (backend, store) in backends().await {
        store.put_experiment(&experiment(&in_a, &project_a)).await.expect("put A");
        store.put_experiment(&experiment(&in_b, &project_b)).await.expect("put B");

        let a = store.list_experiments(&project_a).await.expect("list A");
        let b = store.list_experiments(&project_b).await.expect("list B");

        assert_eq!(a.len(), 1, "{backend} listed more than project A's own experiment");
        assert_eq!(a[0].experiment_id, in_a, "{backend} listed the wrong experiment for A");
        assert_eq!(b.len(), 1, "{backend} listed more than project B's own experiment");
        assert_eq!(b[0].experiment_id, in_b, "{backend} listed the wrong experiment for B");
        // A dataset shared between two projects must not make one project's
        // runs visible from the other.
        assert!(
            !a.iter().any(|e| e.experiment_id == in_b),
            "{backend} leaked project B's experiment into project A"
        );
    }
}

#[tokio::test]
async fn a_dataset_id_resolves_to_its_own_project_and_an_unknown_one_to_nothing() {
    let project = unique("project");
    let id = unique("dataset");
    let never_written = unique("dataset");

    for (backend, store) in backends().await {
        // Asked before the row exists. A backend that answers this one with a
        // project has invented an owner, which is the failure that matters most
        // here: it authorises a read of something that is not there.
        assert_eq!(
            store.dataset_project(&id).await.expect("ask before the dataset exists"),
            None,
            "{backend} named an owner for a dataset that had not been created"
        );

        store.put_dataset(&dataset(&id, &project)).await.expect("put the dataset");

        assert_eq!(
            store.dataset_project(&id).await.expect("ask who owns it"),
            Some(project.clone()),
            "{backend} named the wrong owner"
        );
        assert_eq!(
            store.dataset_project(&never_written).await.expect("ask about an unknown id"),
            None,
            "{backend} named an owner for an id nobody wrote"
        );
    }
}

#[tokio::test]
async fn clickhouse_refuses_a_dataset_id_that_two_projects_claim() {
    let Some(store) = clickhouse_store().await else {
        eprintln!("MCPD_TEST_CLICKHOUSE_URL not set, skipping");
        return;
    };
    let project_a = unique("project");
    let project_b = unique("project");
    let shared = unique("dataset");
    let rewritten = unique("dataset");

    // Rewriting a dataset in place is the ordinary case and must still answer.
    // `datasets` is a replacing table, so this leaves two rows under one key
    // until a merge folds them, and a refusal counted by rows rather than by
    // project would fire on it.
    store.put_dataset(&dataset(&rewritten, &project_a)).await.expect("put it once");
    let mut edited = dataset(&rewritten, &project_a);
    edited.name = "Renamed after the first capture".into();
    store.put_dataset(&edited).await.expect("write it again");
    assert_eq!(
        store.dataset_project(&rewritten).await.expect("ask who owns the rewritten dataset"),
        Some(project_a.clone()),
        "a dataset rewritten in its own project should still name that project"
    );

    // Two tenants, one id. ClickHouse sorts `datasets` by (project, dataset_id),
    // so both rows survive every merge and neither is the answer.
    store.put_dataset(&dataset(&shared, &project_a)).await.expect("put A");
    store.put_dataset(&dataset(&shared, &project_b)).await.expect("put B");

    let err = store
        .dataset_project(&shared)
        .await
        .expect_err("an id two projects claim has no owner to authorise against");
    let message = err.to_string();
    assert!(
        message.contains(&shared),
        "the refusal should name the dataset it is about, got: {message}"
    );
    // The caller supplied an id and holds no grant for either tenant, so the
    // refusal must not hand back the names of the projects it found.
    assert!(
        !message.contains(&project_a) && !message.contains(&project_b),
        "the refusal leaked a project name: {message}"
    );
}

/// Freeze `items` as the dataset's next version, the way the server does.
async fn freeze(store: &dyn Store, project: &str, id: &str) {
    let items = store.list_dataset_items(id, 5000).await.expect("read the cases to freeze");
    store
        .put_document(&NewDocument {
            project: project.to_owned(),
            kind: DocKind::DatasetVersion,
            id: id.to_owned(),
            body: json!({ "items": items }),
            note: None,
            created_by: None,
            created_at: OffsetDateTime::now_utc(),
        })
        .await
        .expect("freeze a version");
}

async fn frozen_inputs(store: &dyn Store, project: &str, id: &str) -> Vec<serde_json::Value> {
    let doc = store
        .get_document(project, DocKind::DatasetVersion, id, Some(1))
        .await
        .expect("read the version")
        .expect("the version is still there");
    doc.body["items"].as_array().expect("items").iter().map(|i| i["input"].clone()).collect()
}

#[tokio::test]
async fn a_case_written_again_is_replaced_and_its_history_says_so() {
    let project = unique("project");
    let id = unique("dataset");
    for (backend, store) in backends().await {
        store.put_dataset(&dataset(&id, &project)).await.expect("put the dataset");
        let first = item(&id, 1);
        store
            .add_dataset_items(&id, std::slice::from_ref(&first), Some("alice"))
            .await
            .expect("add");
        store
            .add_dataset_items(&id, std::slice::from_ref(&first), Some("alice"))
            .await
            .expect("repeat");
        let edited = DatasetItem { input: json!("edited"), expected: None, ..first.clone() };
        let n = store
            .add_dataset_items(&id, std::slice::from_ref(&edited), Some("bob"))
            .await
            .expect("edit");
        assert_eq!(n, 1, "{backend} did not count a replaced case as stored");
        let held = store.list_dataset_items(&id, 10).await.expect("read");
        assert_eq!(held, std::slice::from_ref(&edited), "{backend} kept the old case");
        let one = store.get_dataset_item(&id, &first.item_id).await.expect("read one");
        assert_eq!(one, Some(edited.clone()), "{backend} reads one case differently");
        let elsewhere = store.get_dataset_item("another", &first.item_id).await.expect("read one");
        assert_eq!(elsewhere, None, "{backend} read a case through another dataset");

        let history =
            store.list_dataset_item_changes(&id, &first.item_id, 10).await.expect("history");
        let told: Vec<_> =
            history.iter().map(|c| (c.change, c.changed_by.as_deref(), &c.item)).collect();
        assert_eq!(
            told,
            [
                (DatasetItemChangeKind::Updated, Some("bob"), &edited),
                (DatasetItemChangeKind::Created, Some("alice"), &first),
            ],
            "{backend} tells a different history"
        );
    }
}

#[tokio::test]
async fn a_deleted_case_keeps_its_history_and_a_purged_one_leaves_nothing() {
    let project = unique("project");
    let id = unique("dataset");
    for (backend, store) in backends().await {
        let store = store.as_ref();
        store.put_dataset(&dataset(&id, &project)).await.expect("put the dataset");
        let (one, two) = (item(&id, 1), item(&id, 2));
        store.add_dataset_items(&id, &[one.clone(), two.clone()], None).await.expect("add");
        freeze(store, &project, &id).await;

        let del = |item: String, purge: bool| {
            let (p, d) = (project.clone(), id.clone());
            async move {
                store.delete_dataset_item(&p, &d, &item, purge, Some("k")).await.expect("delete")
            }
        };
        assert!(del(one.item_id.clone(), false).await, "{backend} found no case to delete");
        assert!(!del(one.item_id.clone(), false).await, "{backend} deleted a case twice");
        let count = find_dataset(&store.list_datasets(&project).await.unwrap(), &id, backend);
        assert_eq!(count.item_count, 1, "{backend} did not count the deletion");
        let history = store.list_dataset_item_changes(&id, &one.item_id, 10).await.unwrap();
        assert_eq!(history[0].change, DatasetItemChangeKind::Deleted, "{backend}");
        assert_eq!(history[0].item, one, "{backend} lost what was deleted");
        assert_eq!(
            frozen_inputs(store, &project, &id).await,
            [one.input.clone(), two.input.clone()],
            "{backend} changed a frozen version on an ordinary deletion"
        );

        assert!(del(one.item_id.clone(), true).await, "{backend} had nothing left to purge");
        assert!(!del(one.item_id.clone(), true).await, "{backend} purged a case twice");
        let history = store.list_dataset_item_changes(&id, &one.item_id, 10).await.unwrap();
        assert!(history.is_empty(), "{backend} kept a purged history");
        assert_eq!(
            frozen_inputs(store, &project, &id).await,
            [json!({ "erased": true }), two.input.clone()],
            "{backend} kept a purged case in a frozen version, or emptied its neighbour"
        );
    }
}

#[tokio::test]
async fn deleting_a_dataset_takes_everything_it_held_and_nothing_else() {
    let project = unique("project");
    let (id, other) = (unique("dataset"), unique("dataset"));
    for (backend, store) in backends().await {
        let store = store.as_ref();
        for d in [&id, &other] {
            store.put_dataset(&dataset(d, &project)).await.expect("put");
            store.add_dataset_items(d, &[item(d, 1), item(d, 2)], None).await.expect("add");
            freeze(store, &project, d).await;
        }
        assert_eq!(
            store.delete_dataset("somebody-else", &id).await.unwrap(),
            None,
            "{backend} deleted another project's dataset"
        );
        assert_eq!(store.delete_dataset(&project, &id).await.unwrap(), Some(2), "{backend}");
        assert_eq!(store.delete_dataset(&project, &id).await.unwrap(), None, "{backend}");
        assert_eq!(store.dataset_project(&id).await.unwrap(), None, "{backend}");
        assert!(store.list_dataset_items(&id, 10).await.unwrap().is_empty(), "{backend}");
        let gone = store.list_dataset_item_changes(&id, &item(&id, 1).item_id, 10).await.unwrap();
        assert!(gone.is_empty(), "{backend} kept the history");
        let versions = store.list_documents(&project, DocKind::DatasetVersion, Some(&id)).await;
        assert!(versions.unwrap().is_empty(), "{backend} kept the versions");
        assert_eq!(store.list_dataset_items(&other, 10).await.unwrap().len(), 2, "{backend}");
        assert_eq!(frozen_inputs(store, &project, &other).await.len(), 2, "{backend}");
    }
}

#[tokio::test]
async fn erasing_a_person_empties_every_copy_of_a_captured_case() {
    let project = unique("project");
    let id = unique("dataset");
    let user = unique("user");
    let trace = format!("{:032x}", OffsetDateTime::now_utc().unix_timestamp_nanos());
    let span: Span = serde_json::from_value(json!({
        "trace_id": trace, "span_id": "00f067aa0ba902b7", "name": "agent", "kind": "agent_run",
        "status": "ok", "is_root": true, "is_event": false,
        "start_time": "2026-10-01T00:00:00Z", "received_at": "2026-10-01T00:00:00Z",
        "correlation": { "project": project, "user_id": user }
    }))
    .expect("a span");
    for (backend, store) in backends().await {
        let store = store.as_ref();
        store.ingest(Batch { spans: vec![span.clone()], ..Batch::default() }).await.unwrap();
        store.put_dataset(&dataset(&id, &project)).await.unwrap();
        let mine = DatasetItem { source_trace_id: Some(trace.clone()), ..item(&id, 1) };
        let theirs = item(&id, 2);
        store.add_dataset_items(&id, &[mine.clone(), theirs.clone()], None).await.unwrap();
        freeze(store, &project, &id).await;
        let edited = DatasetItem { input: json!("still their words"), ..mine.clone() };
        store.add_dataset_items(&id, &[edited], None).await.unwrap();

        let out = store.erase_subject(&project, &user).await.expect("erase");
        assert_eq!(out.dataset_items, 1, "{backend} miscounted the emptied cases");
        assert_eq!(out.datasets, std::slice::from_ref(&id), "{backend}");
        let erased = json!({ "erased": true });
        let held = store.list_dataset_items(&id, 10).await.unwrap();
        assert_eq!(held[0].input, erased, "{backend} kept the case");
        assert!(held[0].turns.is_none(), "{backend} kept the turns");
        assert_eq!(held[1], theirs, "{backend} changed a case nobody asked about");
        let history = store.list_dataset_item_changes(&id, &mine.item_id, 10).await.unwrap();
        assert_eq!(history.len(), 2, "{backend}");
        assert!(history.iter().all(|c| c.item.input == erased), "{backend} kept a history row");
        assert_eq!(
            frozen_inputs(store, &project, &id).await,
            [erased, theirs.input],
            "{backend} kept the words in a frozen version"
        );
        let again = store.erase_subject(&project, &user).await.expect("erase again");
        assert_eq!(again.dataset_items, 0, "{backend} emptied the same case twice");
    }
}

#[tokio::test]
async fn an_experiment_is_replaced_whole_and_deleted_in_its_own_project() {
    let project = unique("project");
    let id = unique("experiment");
    let first = Experiment {
        experiment_id: id.clone(),
        name: "first".into(),
        dataset_id: "a".into(),
        dataset_version: Some(1),
        status: ExperimentStatus::Running,
        started_at: None,
        finished_at: None,
        item_count: 0,
        scorers: None,
        config: None,
        pass_marks: None,
        verdict: None,
        workflow: None,
        summary: None,
        baseline_id: None,
        cost: None,
        error: None,
        metadata: None,
        correlation: corr(&project),
    };
    let second = Experiment {
        name: "second".into(),
        dataset_id: "b".into(),
        dataset_version: Some(2),
        started_at: Some(created()),
        baseline_id: Some("base".into()),
        ..first.clone()
    };
    let going = Experiment {
        experiment_id: unique("experiment"),
        workflow: Some(ExperimentWorkflow {
            definition_id: "w".into(),
            version: 1,
            concurrency: 1,
        }),
        ..first.clone()
    };
    for (backend, store) in backends().await {
        store.put_experiment(&going).await.expect("put one the daemon runs");
        let mine = |v: Vec<Experiment>| {
            v.into_iter().filter(|e| e.correlation.project == project).collect::<Vec<_>>()
        };
        store.put_experiment(&first).await.expect("put one an SDK runs");
        let running = mine(store.running_workflow_experiments().await.expect("list running"));
        assert_eq!(running, std::slice::from_ref(&going), "{backend} lists the wrong ones");
        let ended = Experiment { status: ExperimentStatus::Cancelled, ..going.clone() };
        store.put_experiment(&ended).await.expect("cancel it");
        let running = mine(store.running_workflow_experiments().await.expect("list running"));
        assert!(running.is_empty(), "{backend} still runs a cancelled experiment");
        assert!(store.delete_experiment(&project, &going.experiment_id).await.unwrap());
        store.put_experiment(&second).await.expect("replace");
        let held = store.list_experiments(&project).await.expect("list");
        assert_eq!(held, std::slice::from_ref(&second), "{backend} kept part of the old record");
        let case = |item: &str, turn, state| ExperimentCase {
            experiment_id: id.clone(),
            item_id: item.into(),
            turn,
            run_id: format!("run-{item}-{turn}"),
            trace_id: format!("trace-{item}-{turn}"),
            state,
        };
        for c in [
            case("b", 1, CaseState::Started),
            case("a", 2, CaseState::Started),
            case("a", 1, CaseState::Scored),
            case("b", 1, CaseState::Ended),
        ] {
            store.put_experiment_case(&project, &c).await.expect("record a case");
        }
        assert_eq!(
            store.list_experiment_cases(&project, &id).await.unwrap(),
            [
                case("a", 1, CaseState::Scored),
                case("a", 2, CaseState::Started),
                case("b", 1, CaseState::Ended),
            ],
            "{backend} lost how far a case got"
        );
        assert!(store.list_experiment_cases("else", &id).await.unwrap().is_empty(), "{backend}");
        assert!(!store.delete_experiment("somebody-else", &id).await.unwrap(), "{backend}");
        assert_eq!(store.list_experiment_cases(&project, &id).await.unwrap().len(), 3);
        assert!(store.delete_experiment(&project, &id).await.unwrap(), "{backend}");
        assert!(!store.delete_experiment(&project, &id).await.unwrap(), "{backend}");
        assert!(store.list_experiments(&project).await.unwrap().is_empty(), "{backend}");
        assert!(store.list_experiment_cases(&project, &id).await.unwrap().is_empty(), "{backend}");
    }
}

#[tokio::test]
async fn erasing_a_project_leaves_no_record_of_it() {
    let (project, other) = (unique("project"), unique("project"));
    for (backend, store) in backends().await {
        let store = store.as_ref();
        for p in [&project, &other] {
            let id = format!("{p}-set");
            store.put_dataset(&dataset(&id, p)).await.unwrap();
            store.add_dataset_items(&id, &[item(&id, 1)], None).await.unwrap();
            freeze(store, p, &id).await;
        }
        store.erase_project_records(&project).await.expect("erase the project");
        assert!(store.list_datasets(&project).await.unwrap().is_empty(), "{backend}");
        let id = format!("{project}-set");
        assert!(store.list_dataset_items(&id, 10).await.unwrap().is_empty(), "{backend}");
        let docs = store.list_documents(&project, DocKind::DatasetVersion, None).await.unwrap();
        assert!(docs.is_empty(), "{backend}");
        assert_eq!(store.list_datasets(&other).await.unwrap().len(), 1, "{backend}");
        let docs = store.list_documents(&other, DocKind::DatasetVersion, None).await.unwrap();
        assert_eq!(docs.len(), 1, "{backend} erased another project's version");
    }
}

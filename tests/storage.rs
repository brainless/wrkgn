use serde_json::json;
use tempfile::tempdir;
use wrkgn::store::{FetchFailure, SourceItem, Store};

fn item(id: i64, parent_id: Option<i64>, sibling_position: i64) -> SourceItem {
    SourceItem {
        item_id: id,
        thread_id: 100,
        parent_id,
        sibling_position,
        author: Some(format!("user-{id}")),
        created_at: Some(1_700_000_000 + id),
        body: Some(format!("body-{id}")),
        raw_payload: json!({"id": id, "text": format!("body-{id}")}),
        deleted: false,
        dead: false,
    }
}

#[test]
fn migration_persists_nested_source_and_order() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("nested/source.sqlite");
    let mut store = Store::open(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 10);
    let run = store.begin_run(100, 10).unwrap();
    store.upsert_item(run, 11, &item(100, None, 0)).unwrap();
    store
        .upsert_item(run, 12, &item(102, Some(100), 1))
        .unwrap();
    store
        .upsert_item(run, 13, &item(101, Some(100), 0))
        .unwrap();
    store
        .upsert_item(run, 14, &item(103, Some(101), 0))
        .unwrap();
    store.finish_run(run, 15).unwrap();
    drop(store);

    let store = Store::open(&path).unwrap();
    let children = store.children_of(100).unwrap();
    assert_eq!(
        children
            .iter()
            .map(|child| child.source.item_id)
            .collect::<Vec<_>>(),
        vec![101, 102]
    );
    assert_eq!(
        store.children_of(101).unwrap()[0].source.parent_id,
        Some(101)
    );
    let child = store.get_item(101).unwrap().unwrap();
    assert_eq!(child.source.author.as_deref(), Some("user-101"));
    assert_eq!(child.source.created_at, Some(1_700_000_101));
    assert_eq!(child.source.raw_payload["id"], 101);
    assert_eq!(child.first_collected_at, 13);
    assert_eq!(store.get_run(run).unwrap().unwrap().status, "complete");
    let tree = store.conversation_groups(100).unwrap();
    assert_eq!(tree.thread.source.item_id, 100);
    assert_eq!(
        tree.groups
            .iter()
            .map(|group| group.item.source.item_id)
            .collect::<Vec<_>>(),
        vec![101, 102]
    );
    assert_eq!(tree.groups[0].replies[0].item.source.item_id, 103);
}

#[test]
fn version_one_database_upgrades_without_losing_source() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("v1.sqlite");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute_batch(include_str!("../migrations/001_source_storage.sql"))
        .unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    connection.execute("INSERT INTO collection_runs (id, thread_id, started_at, status) VALUES (1, 100, 10, 'running')", []).unwrap();
    drop(connection);

    let store = Store::open(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 10);
    assert_eq!(store.get_run(1).unwrap().unwrap().status, "running");
    assert!(!store.get_run(1).unwrap().unwrap().interrupted);
}

#[test]
fn version_three_upgrade_repairs_missing_failure_table_and_preserves_history() {
    for missing_table in [true, false] {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v3.sqlite");
        let mut store = Store::open(&path).unwrap();
        let run = store.begin_run(100, 10).unwrap();
        store.upsert_item(run, 11, &item(100, None, 0)).unwrap();
        store.finish_run(run, 12).unwrap();
        let source_before = store.get_item(100).unwrap().unwrap();
        drop(store);

        let connection = rusqlite::Connection::open(&path).unwrap();
        connection.execute("INSERT INTO processing_runs (id, thread_id, started_at, status, prompt_version, schema_version, model) VALUES (1, 100, 10, 'running', 'p1', 's1', 'fixture')", []).unwrap();
        connection.execute("INSERT INTO projects (id, identity_key, slug, created_at) VALUES (1, 'fixture', 'stable-slug', 10)", []).unwrap();
        connection.execute("INSERT INTO review_corrections (mention_key, field, value) VALUES ('fixture', 'description', 'Reviewed description')", []).unwrap();
        if missing_table {
            connection
                .execute_batch("DROP TABLE processing_failures")
                .unwrap();
        } else {
            connection
                .execute(
                    "INSERT INTO processing_failures(run_id,root_item_id,item_count,processed_item_count,error) VALUES (1, 100, 1, 0, 'previous failure')",
                    [],
                )
                .unwrap();
            connection
                .execute_batch("ALTER TABLE processing_failures DROP COLUMN rejected_output")
                .unwrap();
        }
        connection
            .execute_batch(
                "DROP TABLE run_errors; DROP TABLE run_queue; DROP TABLE coverage_units; DROP TABLE driver_runs; DROP TABLE mention_evidence; DROP TABLE show_chunk_cache; DROP TABLE show_processing_results; DROP TABLE thread_extraction_modes; DROP TABLE mention_builders; ALTER TABLE mentions DROP COLUMN source_excerpt;",
            )
            .unwrap();
        connection.pragma_update(None, "user_version", 3).unwrap();
        drop(connection);

        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 10);
        assert_eq!(store.get_item(100).unwrap().unwrap(), source_before);
        assert_eq!(store.get_run(run).unwrap().unwrap().status, "complete");
        drop(store);
        let connection = rusqlite::Connection::open(&path).unwrap();
        let failures: i64 = connection
            .query_row("SELECT count(*) FROM processing_failures", [], |r| r.get(0))
            .unwrap();
        assert_eq!(failures, if missing_table { 0 } else { 1 });
        connection
            .execute(
                "INSERT INTO processing_failures(run_id,root_item_id,item_count,processed_item_count,error) VALUES (1, 101, 1, 0, 'new failure')",
                [],
            )
            .unwrap();
        let slug: String = connection
            .query_row("SELECT slug FROM projects WHERE id=1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(slug, "stable-slug");
        let correction: String = connection
            .query_row(
                "SELECT value FROM review_corrections WHERE mention_key='fixture'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(correction, "Reviewed description");
        drop(connection);
        // Reopening is idempotent and retains newly recorded failures.
        drop(Store::open(&path).unwrap());
        let connection = rusqlite::Connection::open(&path).unwrap();
        let count: i64 = connection
            .query_row("SELECT count(*) FROM processing_failures", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, failures + 1);
    }
}

#[test]
fn repeat_refresh_is_idempotent_and_edit_creates_revision() {
    let directory = tempdir().unwrap();
    let mut store = Store::open(directory.path().join("source.sqlite")).unwrap();
    let first = store.begin_run(100, 10).unwrap();
    let original = item(101, Some(100), 0);
    assert!(store.upsert_item(first, 11, &original).unwrap());
    store.finish_run(first, 12).unwrap();

    let repeat = store.begin_run(100, 20).unwrap();
    assert!(!store.upsert_item(repeat, 21, &original).unwrap());
    assert!(store.changed_item_ids_for_run(repeat).unwrap().is_empty());
    assert_eq!(store.revisions_for_item(101).unwrap().len(), 1);

    let mut edited = original.clone();
    edited.body = Some("edited body".into());
    edited.raw_payload["text"] = json!("edited body");
    assert!(store.upsert_item(repeat, 22, &edited).unwrap());
    store.finish_run(repeat, 23).unwrap();
    let current = store.get_item(101).unwrap().unwrap();
    let revisions = store.revisions_for_item(101).unwrap();
    assert_eq!(current.first_collected_at, 11);
    assert_eq!(current.last_fetched_at, 22);
    assert_eq!(current.revision, 2);
    assert_ne!(
        revisions[0].content_fingerprint,
        revisions[1].content_fingerprint
    );
    assert_eq!(revisions[0].source.body.as_deref(), Some("body-101"));
    assert_eq!(revisions[1].source.body.as_deref(), Some("edited body"));
    assert_eq!(store.changed_item_ids_for_run(repeat).unwrap(), vec![101]);
}

#[test]
fn failure_keeps_last_successful_item_and_explicit_deletion_is_separate() {
    let directory = tempdir().unwrap();
    let mut store = Store::open(directory.path().join("source.sqlite")).unwrap();
    let first = store.begin_run(100, 10).unwrap();
    let original = item(101, Some(100), 0);
    store.upsert_item(first, 11, &original).unwrap();
    store.finish_run(first, 12).unwrap();

    let failed = store.begin_run(100, 20).unwrap();
    store
        .record_fetch_failure(
            failed,
            &FetchFailure {
                item_id: 101,
                kind: "unavailable".into(),
                detail: "API returned null".into(),
                occurred_at: 21,
            },
        )
        .unwrap();
    store.finish_run(failed, 22).unwrap();
    assert_eq!(store.get_run(failed).unwrap().unwrap().status, "incomplete");
    assert_eq!(store.failures_for_run(failed).unwrap()[0].item_id, 101);
    assert_eq!(store.get_item(101).unwrap().unwrap().source, original);

    let deletion = store.begin_run(100, 30).unwrap();
    let mut deleted = original;
    deleted.deleted = true;
    deleted.body = None;
    deleted.raw_payload = json!({"id": 101, "deleted": true});
    store.upsert_item(deletion, 31, &deleted).unwrap();
    store.finish_run(deletion, 32).unwrap();
    assert!(store.get_item(101).unwrap().unwrap().source.deleted);
    assert_eq!(store.revisions_for_item(101).unwrap().len(), 2);
    assert_eq!(store.get_run(deletion).unwrap().unwrap().status, "complete");
}

mod run_tables {
    use super::*;
    use wrkgn::run::ErrorGroup;
    use wrkgn::store::{ItemState, ItemUpdate, QueueKind, RunCounts, UnitState, UnitUpdate};

    fn open() -> (tempfile::TempDir, Store) {
        let directory = tempdir().unwrap();
        let store = Store::open(directory.path().join("runs.sqlite")).unwrap();
        (directory, store)
    }

    #[test]
    fn schema_8_creates_the_run_tables() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v8.sqlite");
        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 10);
        drop(store);
        let connection = rusqlite::Connection::open(&path).unwrap();
        for table in ["driver_runs", "coverage_units", "run_queue", "run_errors"] {
            let found: i64 = connection
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [table],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(found, 1, "{table}");
        }
    }

    #[test]
    fn failed_units_stop_retrying_at_the_attempt_cap() {
        let (_directory, mut store) = open();
        let run = store.begin_driver_run("monthly", 1, 10).unwrap();
        for attempt in 1..=3u32 {
            assert_eq!(
                store
                    .begin_unit_attempt("monthly", "2026-08", run, 20)
                    .unwrap(),
                attempt
            );
            store
                .finish_unit(&UnitUpdate {
                    command: "monthly",
                    unit: "2026-08",
                    state: UnitState::Failed,
                    run_id: Some(run),
                    error: Some("boom"),
                    now: 30,
                })
                .unwrap();
            let retry = store
                .units_in_state("monthly", &[UnitState::Failed], 3)
                .unwrap();
            assert_eq!(retry.len(), usize::from(attempt < 3));
        }
        let exhausted = store.exhausted_units("monthly", 3).unwrap();
        assert_eq!(exhausted.len(), 1);
        assert_eq!(exhausted[0].unit_key, "2026-08");
        assert_eq!(exhausted[0].last_error.as_deref(), Some("boom"));
        // Other commands and states are unaffected.
        assert!(store.exhausted_units("show_hn", 3).unwrap().is_empty());
    }

    #[test]
    fn done_units_are_not_downgraded_by_upsert() {
        let (_directory, mut store) = open();
        store
            .upsert_unit("monthly", "2026-09", UnitState::Pending, 1)
            .unwrap();
        store
            .upsert_unit("monthly", "2026-09", UnitState::Done, 2)
            .unwrap();
        store
            .upsert_unit("monthly", "2026-09", UnitState::Pending, 3)
            .unwrap();
        store
            .upsert_unit("monthly", "2026-09", UnitState::Failed, 4)
            .unwrap();
        let unit = store.unit("monthly", "2026-09").unwrap().unwrap();
        assert_eq!(unit.state, UnitState::Done);
        assert_eq!(unit.completed_at, Some(2));
        assert_eq!(unit.first_seen_at, 1);
        assert!(store.unit("monthly", "2026-10").unwrap().is_none());
    }

    #[test]
    fn queue_items_resume_in_order_and_respect_the_cap() {
        let (_directory, mut store) = open();
        let run = store.begin_driver_run("show_hn", 1, 10).unwrap();
        assert_eq!(
            store
                .enqueue_items("show_hn", QueueKind::Story, "2026-11-20", &[30, 10, 20], 11)
                .unwrap(),
            3
        );
        // Re-enqueueing keeps existing rows and states.
        let again = store
            .enqueue_items("show_hn", QueueKind::Story, "2026-11-20", &[10, 40], 12)
            .unwrap();
        assert_eq!(again, 1);
        let update = |item_id, state| ItemUpdate {
            command: "show_hn",
            kind: QueueKind::Story,
            item_id,
            state,
            run_id: Some(run),
            error: Some("e"),
            now: 13,
        };
        store.finish_item(&update(30, ItemState::Done)).unwrap();
        for _ in 0..3 {
            store.finish_item(&update(10, ItemState::Failed)).unwrap();
        }
        let pending = store.pending_items("show_hn", "2026-11-20", 3).unwrap();
        assert_eq!(
            pending.iter().map(|i| i.item_id).collect::<Vec<_>>(),
            vec![20, 40]
        );
        let retry = store.pending_items("show_hn", "2026-11-20", 4).unwrap();
        assert_eq!(retry.len(), 3);
        assert_eq!(retry.iter().find(|i| i.item_id == 10).unwrap().attempts, 3);
        assert!(store.unit("show_hn", "2026-11-20").unwrap().is_some());
    }

    #[test]
    fn run_errors_round_trip_and_samples_are_truncated() {
        let (_directory, mut store) = open();
        let run = store.begin_driver_run("monthly", 1, 10).unwrap();
        let group = |signature: &str, count, sample: String| ErrorGroup {
            signature: signature.into(),
            stage: "collect".into(),
            kind: "transport".into(),
            count,
            first_item: Some(1),
            last_item: Some(9),
            sample,
        };
        store
            .record_run_error(run, &group("b", 2, "s".into()))
            .unwrap();
        store
            .record_run_error(run, &group("a", 5, "z".repeat(3000)))
            .unwrap();
        // Recording the same group again replaces it.
        store
            .record_run_error(run, &group("b", 3, "s2".into()))
            .unwrap();
        let errors = store.run_errors(run).unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!((errors[0].signature.as_str(), errors[0].count), ("a", 5));
        assert_eq!(errors[0].sample.chars().count(), 2100);
        assert_eq!((errors[1].count, errors[1].sample.as_str()), (3, "s2"));
        assert_eq!(errors[1].first_item, Some(1));
        assert_eq!(errors[1].last_item, Some(9));
    }

    #[test]
    fn driver_runs_finish_and_killed_detection_is_per_command() {
        let (_directory, mut store) = open();
        let a = store.begin_driver_run("monthly", 7, 10).unwrap();
        let b = store.begin_driver_run("monthly", 8, 11).unwrap();
        let c = store.begin_driver_run("show_hn", 9, 12).unwrap();
        let counts = RunCounts {
            units_done: 1,
            items_collected: 2,
            items_processed: 3,
            items_approved: 4,
            failures: 5,
        };
        store
            .finish_driver_run(b, "completed", 20, &counts)
            .unwrap();
        assert_eq!(store.driver_run(b).unwrap().unwrap().counts, counts);
        assert!(store.finish_driver_run(b, "bogus", 21, &counts).is_err());
        assert_eq!(
            store
                .mark_running_driver_runs_killed("monthly", 30)
                .unwrap(),
            vec![a]
        );
        assert_eq!(
            store.driver_run(a).unwrap().unwrap().status,
            "killed_detected"
        );
        assert_eq!(store.driver_run(c).unwrap().unwrap().status, "running");
        assert!(
            store
                .mark_running_driver_runs_killed("monthly", 31)
                .unwrap()
                .is_empty()
        );
    }
}

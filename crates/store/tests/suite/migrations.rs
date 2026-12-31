//! What opening a database written by an older Verkstead does to it.
//!
//! Two shapes of before, and both become the one stop. The Interruptions that
//! were a table of their own become the Notices and stops they are now; the
//! halts and open Pauses that were tables beside the Conversations are read onto
//! the Conversations themselves as the columns arrive. What is worth a test
//! about either is what a promise could not keep — that a database from before
//! opens at all, that every stop on a Timeline is still readable, that the ones
//! still open still stop their Conversation, and that opening the same database
//! twice does not do it twice.
//!
//! And one rename: the state off the ladder was stored as `aborted` while the
//! press was called Abort, in the state column and in the body of the move that
//! says the work got there. Both become `closed`.
//!
//! And one table rebuilt: a commit used to be the Conversation's and the sha's,
//! there being one repository per Conversation to be in. It is now the
//! Conversation's, the Repo's and the sha's — so the rows already there are
//! attributed to the Conversation's own repository, and the rule that keeps one
//! commit per Conversation is rebuilt around the new column.
//!
//! And another rebuilt, for the same reason and against the same rule: a pull
//! request used to be the Conversation's alone, and is now the Conversation's and
//! the Repo's — a Conversation ends on one per repository it was worked in.
//!
//! And two more that follow from that one: a fix session was counted against the
//! Conversation and a check, and a settled suite was the Conversation's, both of
//! which are a pull request's now. What was already written down is the
//! Conversation's own repository's, that being the only pull request it could
//! have been about.
//!
//! And one column added holding nothing: what a Conversation branched from used
//! to be a sha alone, and the branch that sha was resolved through is kept
//! beside it now. Nothing knows what branch the Conversations from before came
//! off, so the column arrives empty and they sweep by the Repo's default branch.
//!
//! And one column added holding its default: a merge used to be an ordinary
//! commit as far as the record went, and says which it is now. Nothing knows
//! whether the commits from before were merges without asking git about every
//! one of them, so the column arrives saying they are not — which is the card
//! they have always drawn.
//!
//! And one column added: a branch name used to be one thing, prefilled randomly
//! and typed over or not, and is now two — the name Verkstead invented and the
//! name somebody settled on, of which only the second is drawn. Every
//! Conversation from before takes the name it is carrying as settled, because
//! that is the name the human has been reading it by.
//!
//! And two `NOT NULL`s dropped, which SQLite cannot do in place at all: an
//! Agent Profile may go unnamed now, and so may the record of what a session ran
//! under. Each table is rebuilt beside itself with the rows copied across, so
//! every Profile saved before this keeps the name it has — and both uniqueness
//! rules hold over the rebuilt table afterwards.
//!
//! And one column added holding its default: an Agent Profile says whether its
//! sessions share the account's memory. Every Profile from before arrives on,
//! because the shared store is what they have always been given.
//!
//! And one more column added holding nothing: a half-written steer keeps one slot
//! per target's payload, and Investigating's arrives with the target. Nobody
//! could have written into it, so it comes in empty — which is what an empty slot
//! means on every other one of the form's fields too.
//!
//! And one more column added holding nothing: the record of which roadmap a
//! Conversation is a stage of says which stage of it now. The label arrives with
//! the column and nothing can recover one — a label read off the branch is the
//! guess the record exists to stop — so every stage from before has the roadmap
//! it always had and no stage beside it.
//!
//! And six more rebuilt, for one repository holding more than one pull request —
//! a stack. The record of what was opened, the check rollup, the merge reading,
//! the standing, what the wrap-up had settled and what its checks had been given
//! each move off the repository and onto the pull request, so what was written
//! down about the pull request a repository held stays about it and another number
//! can stand beside it. The record gains the head branch with the rebuild, and it
//! comes in empty: nothing wrote a head down, and nothing can recover one. The
//! goes spent on a conflict stay keyed by the repository, that being per stack,
//! and so are the one thing here that no rewrite touches.
//! And one column added empty on purpose, which is the one arrival an open cannot
//! finish: where a Conversation sits in the sidebar is a Rank, and a Rank names
//! the device that issued it — an id read out of the very pool the open is
//! running on. So the column arrives and nothing fills it here; what does is
//! `rank_the_conversations`, at the first start that has an identity in hand, and
//! what it does with the rows is tested in `ranks.rs`.
//!
//! Both old shapes are written here by hand rather than by the code that used to
//! write them: that code has gone, and what has to keep working is a database
//! rather than a function.

use std::path::Path;

use std::path::PathBuf;

use sqlx::SqlitePool;
use verkstead_store::replicated::{Record, merge, records};
use verkstead_store::{
    Account, Binding, Bindings, Clash, Commit, Decision, Event, Finished, Merging, Minted, Pairing,
    ProfileFacts, ProfileRecord, Profiles, PullRequest, RanUnder, RoadmapStage, Rollup, Saving,
    StageOf, Standing, State, WaitingOn, asked_to_stop, binding_uuid, check_rollup, clear_stop,
    commit_repo, conflict_fix_attempts, conversations, create_profile, finish_wrap_up,
    fix_attempts, load_conversation, load_profile, merging, open_database, open_pending_steer,
    pending_steer, profiles, pull_request, pull_request_repo, pull_requests,
    record_another_pull_request, record_check_rollup, record_commit, record_conflict_fix_attempt,
    record_fix_attempt, recorded_commits, register_repo, renumbered_profiles, save_brief,
    save_pending_steer, settle_wrap_up, stack, stage_roadmap, stamp_the_profiles, standing,
    start_capture, start_conversation, start_in, start_stage, start_unnamed_conversation, stop,
    stopped, timeline, update_profile, wrap_up_settled,
};

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// A database with the old table in it, and a Conversation to hang stops off.
///
/// The pool is handed back so the old rows can be written, and the path so the
/// database can be opened again — which is when the rewrite runs.
async fn before(dir: &Path) -> (SqlitePool, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/data/worktrees/verkstead-rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    // The table as a Verkstead of before declared it, index and all: the
    // migration finds a database rather than a call, so this is the database.
    sqlx::query(
        "CREATE TABLE interruptions (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             step            TEXT NOT NULL,
             what            TEXT NOT NULL,
             how             TEXT NOT NULL,
             git_status      TEXT NOT NULL,
             tail            TEXT NOT NULL,
             remedy          TEXT,
             note            TEXT,
             settled_at      TEXT
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE UNIQUE INDEX interruptions_open
             ON interruptions (conversation_id) WHERE remedy IS NULL",
    )
    .execute(&pool)
    .await
    .unwrap();

    (pool, id)
}

/// One Interruption as the old shape held it: an Event of the old kind, and the
/// row of facts beside it.
///
/// `settled` is the remedy and the note where the human answered it, or `None`
/// where the stop was left open — which is the one that was stopping the run.
async fn interruption(
    pool: &SqlitePool,
    conversation_id: i64,
    what: &str,
    settled: Option<(&str, &str)>,
) -> i64 {
    let (event_id,): (i64,) = sqlx::query_as(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'interruption', '')
         RETURNING id",
    )
    .bind(conversation_id)
    .fetch_one(pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO interruptions
             (event_id, conversation_id, step, what, how, git_status, tail,
              remedy, note, settled_at)
         VALUES (?, ?, 'task', ?, 'the session exited with status 1',
                 '## rate-limiting\n M limiter.rs', 'error: could not compile',
                 ?, ?, ?)",
    )
    .bind(event_id)
    .bind(conversation_id)
    .bind(what)
    .bind(settled.map(|(remedy, _)| remedy))
    .bind(settled.map(|(_, note)| note))
    .bind(settled.map(|_| "2026-08-02T11:02:04.000Z"))
    .execute(pool)
    .await
    .unwrap();

    event_id
}

/// The Notices on a Conversation's Timeline, in Timeline order.
async fn notices(pool: &SqlitePool, id: i64) -> Vec<String> {
    timeline(pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.event {
            Event::Notice(markdown) => Some(markdown),
            _ => None,
        })
        .collect()
}

/// Every stop is readable afterwards, whether it was answered or not: the
/// Timeline is the record, and a rewrite that lost one would be a run nobody
/// could account for.
#[tokio::test]
async fn every_stop_of_before_is_a_notice_afterwards() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    interruption(
        &pool,
        id,
        "the task in .tasks/02-window.md",
        Some(("retry", "try again but leave the migration alone")),
    )
    .await;
    interruption(&pool, id, "the task in .tasks/03-counter.md", None).await;

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let said = notices(&pool, id).await;

    assert_eq!(said.len(), 2, "both of them, in the order they happened");

    assert!(
        said[0].starts_with("**The task in .tasks/02-window.md** stopped."),
        "{:?}",
        said[0],
    );
    assert!(
        said[0].contains("the session exited with status 1"),
        "the reason survives: {:?}",
        said[0],
    );
    assert!(
        said[0].contains("    ## rate-limiting")
            && said[0].contains("    error: could not compile"),
        "and both pieces of evidence: {:?}",
        said[0],
    );
    assert!(
        said[0].contains("The step was run again, on 2026-08-02T11:02:04.000Z.")
            && said[0].contains("try again but leave the migration alone"),
        "and what the human did about it: {:?}",
        said[0],
    );

    assert!(
        !said[1].contains("What was done about it"),
        "the open one had nothing done about it: {:?}",
        said[1],
    );
}

/// And the one that was still open still stops the Conversation — as the one
/// stop, which is now the only thing that does. Deliberate, because an open stop
/// was a run waiting on the human, and a restart must not drive past one.
#[tokio::test]
async fn a_stop_that_was_open_becomes_the_one_stop_it_now_is() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    interruption(
        &pool,
        id,
        "the task in .tasks/02-window.md",
        Some(("abort", "")),
    )
    .await;
    let open = interruption(&pool, id, "the task in .tasks/03-counter.md", None).await;

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let it = stopped(&pool, id).await.unwrap().expect("it was open");

    assert_eq!(
        it.decision,
        Decision::Verkstead,
        "a step of before that failed was Verkstead pulling the brake, so it \
         keeps the marks a stop the human pressed would not",
    );
    assert_eq!(
        it.notice, open,
        "the badge points at the Notice the open stop became",
    );
    assert_eq!(
        it.at, "2026-08-01T09:14:22.000Z",
        "stamped when the run stopped rather than when the server was upgraded",
    );

    assert!(
        conversations(&pool, false)
            .await
            .unwrap()
            .into_iter()
            .any(|row| row.id == id && row.waiting),
        "and it is still waiting on the human",
    );
}

/// A stop the human answered is a run that got going again or one they ended,
/// so nothing is waiting on it: no stop, and no badge.
#[tokio::test]
async fn a_stop_that_was_settled_stops_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    interruption(
        &pool,
        id,
        "the task in .tasks/02-window.md",
        Some(("take-over", "")),
    )
    .await;

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert!(stopped(&pool, id).await.unwrap().is_none());
    assert!(
        !conversations(&pool, false)
            .await
            .unwrap()
            .into_iter()
            .any(|row| row.id == id && row.waiting),
    );
}

/// A Conversation that has stopped since keeps the stop it has: there is one
/// per Conversation, and the first Notice is the one that explains it.
#[tokio::test]
async fn a_conversation_already_stopped_keeps_the_stop_it_has() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    interruption(&pool, id, "the task in .tasks/03-counter.md", None).await;

    let now = stop(
        &pool,
        id,
        Decision::Circumstance,
        "**Implementing the work** stopped.",
        None,
    )
    .await
    .unwrap()
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let it = stopped(&pool, id).await.unwrap().unwrap();

    assert_eq!(it.notice, now);
    assert_eq!(it.decision, Decision::Circumstance);
}

/// Opening it again does nothing: the table has gone, which is what says the
/// rewrite has run — and the Notices are left exactly as they were rather than
/// rewritten from rows that are no longer there.
#[tokio::test]
async fn a_database_opened_twice_is_rewritten_once() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    interruption(&pool, id, "the task in .tasks/03-counter.md", None).await;

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    let once = notices(&pool, id).await;
    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(notices(&pool, id).await, once);

    let table: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind("interruptions")
            .fetch_optional(&pool)
            .await
            .unwrap();

    assert!(table.is_none(), "the table the stops were in has gone");
}

/// And a database that never had one opens with nothing to do, which is every
/// database made from now on.
#[tokio::test]
async fn a_database_made_today_has_nothing_to_rewrite() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert!(conversations(&pool, false).await.unwrap().is_empty());
}

/// A database whose stops were kept in tables beside the Conversations, as one
/// written before the merge holds them.
///
/// Built by taking the columns back off a database this build made, which is
/// exactly what a database from before is: the tables were there and the columns
/// were not. The pool is handed back so the old rows can be written, and the
/// path so the database can be opened again.
async fn beside(dir: &Path) -> (SqlitePool, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/data/worktrees/verkstead-rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    // The two tables as a Verkstead of before declared them, index and all.
    for statement in [
        "CREATE TABLE halts (
             conversation_id INTEGER PRIMARY KEY REFERENCES conversations(id),
             at              TEXT NOT NULL,
             halt            TEXT NOT NULL,
             event_id        INTEGER NOT NULL REFERENCES timeline_events(id)
         ) STRICT",
        "CREATE TABLE stops_asked (
             conversation_id INTEGER PRIMARY KEY REFERENCES conversations(id),
             at              TEXT NOT NULL
         ) STRICT",
        "CREATE UNIQUE INDEX pauses_open
             ON pauses (conversation_id) WHERE resumed_at IS NULL",
    ] {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }

    // And the columns off, which is the whole of what says this database is one
    // from before: the copying runs as they arrive.
    for column in [
        "stopped_at",
        "stopped_by",
        "stopped_notice",
        "stopped_resets",
        "stop_asked_at",
    ] {
        sqlx::query(&format!("ALTER TABLE conversations DROP COLUMN {column}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    (pool, id)
}

/// One Event on a Conversation's Timeline, for a halt or a Pause to hang off.
async fn event(pool: &SqlitePool, conversation_id: i64, kind: &str, body: &str) -> i64 {
    let (event_id,): (i64,) = sqlx::query_as(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', ?, ?)
         RETURNING id",
    )
    .bind(conversation_id)
    .bind(kind)
    .bind(body)
    .fetch_one(pool)
    .await
    .unwrap();

    event_id
}

/// An open halt reads back as the one stop, kind, Notice, stamp and all.
#[tokio::test]
async fn an_open_halt_reads_back_as_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = beside(dir.path()).await;

    let notice = event(&pool, id, "notice", "**Implementing the work** stopped.").await;

    sqlx::query(
        "INSERT INTO halts (conversation_id, at, halt, event_id)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'circumstance', ?)",
    )
    .bind(id)
    .bind(notice)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let it = stopped(&pool, id).await.unwrap().expect("it was halted");

    assert_eq!(it.decision, Decision::Circumstance, "nobody chose it");
    assert_eq!(
        it.notice, notice,
        "and the badge still points at its Notice"
    );
    assert_eq!(
        it.at, "2026-08-01T09:14:22.000Z",
        "stamped when the run stopped rather than when the server was upgraded",
    );

    let rows: Vec<(i64,)> = sqlx::query_as("SELECT conversation_id FROM halts")
        .fetch_all(&pool)
        .await
        .unwrap();

    assert_eq!(
        rows.len(),
        1,
        "and the table it was in is left exactly where it was",
    );
}

/// An open Pause reads back as the one stop too, Verkstead's — it pulled the
/// brake on the window — and carrying the words about when the account comes
/// back. The Event stays the Pause it always was.
#[tokio::test]
async fn an_open_pause_reads_back_as_a_stop_with_reset_words() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = beside(dir.path()).await;

    let waiting = event(&pool, id, "pause", "").await;

    sqlx::query(
        "INSERT INTO pauses (event_id, conversation_id, profile, said, resets_at)
         VALUES (?, ?, 'fable', 'Usage limit reached', '2026-08-24T05:00:00Z')",
    )
    .bind(waiting)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let it = stopped(&pool, id).await.unwrap().expect("it was waiting");

    assert_eq!(
        it.decision,
        Decision::Verkstead,
        "it waits for a press, and for a reason the human has to be shown",
    );
    assert_eq!(it.notice, waiting, "the badge points at the Pause Event");
    assert_eq!(it.resets.as_deref(), Some("2026-08-24T05:00:00Z"));
    assert_eq!(
        it.at, "2026-08-01T09:14:22.000Z",
        "stamped when the run stopped",
    );

    assert!(
        conversations(&pool, false)
            .await
            .unwrap()
            .into_iter()
            .any(|row| row.id == id && row.waiting),
        "and the sidebar still says it is waiting on the human",
    );

    let rows: Vec<(Option<String>,)> = sqlx::query_as("SELECT resumed_at FROM pauses")
        .fetch_all(&pool)
        .await
        .unwrap();

    assert_eq!(
        rows,
        vec![(None,)],
        "with the Pause left open exactly as it was written: nothing rewrote it",
    );
}

/// A Pause that had already ended stops nothing, and neither does one on a
/// Conversation that had a halt of its own — the halt is the stop that names
/// its own Notice.
#[tokio::test]
async fn a_halt_wins_over_a_pause_and_an_ended_pause_stops_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = beside(dir.path()).await;

    let notice = event(&pool, id, "notice", "**Implementing the work** stopped.").await;
    let waiting = event(&pool, id, "pause", "").await;

    sqlx::query(
        "INSERT INTO halts (conversation_id, at, halt, event_id)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'deliberate', ?)",
    )
    .bind(id)
    .bind(notice)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO pauses (event_id, conversation_id, profile, said, resets_at)
         VALUES (?, ?, 'fable', 'Usage limit reached', '2026-08-24T05:00:00Z')",
    )
    .bind(waiting)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let it = stopped(&pool, id).await.unwrap().unwrap();

    assert_eq!(it.notice, notice, "the halt is the stop that stands");
    assert_eq!(
        it.resets, None,
        "and it carries nothing about a window, because it is not one",
    );
}

/// A Stop the human pressed that never landed is still pressed afterwards: a
/// server that read nothing here would take the run up as though nobody had
/// asked.
#[tokio::test]
async fn a_stop_asked_for_before_is_still_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = beside(dir.path()).await;

    sqlx::query(
        "INSERT INTO stops_asked (conversation_id, at) VALUES (?, '2026-08-01T09:14:22.000Z')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert!(asked_to_stop(&pool, id).await.unwrap());
}

/// And opening it again copies nothing: the columns are what says the reading
/// has happened, so a stop the human has since resumed stays resumed rather than
/// arriving all over again on the next restart.
#[tokio::test]
async fn a_stop_read_across_is_not_read_across_twice() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = beside(dir.path()).await;

    let notice = event(&pool, id, "notice", "**Implementing the work** stopped.").await;

    sqlx::query(
        "INSERT INTO halts (conversation_id, at, halt, event_id)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'deliberate', ?)",
    )
    .bind(id)
    .bind(notice)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    clear_stop(&pool, id).await.unwrap();
    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        stopped(&pool, id).await.unwrap(),
        None,
        "the run the human started again is still going",
    );
}

/// The states a Conversation's moves say it went through, in Timeline order.
async fn moves(pool: &SqlitePool, id: i64) -> Vec<State> {
    timeline(pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.event {
            Event::Moved(state) => Some(state),
            _ => None,
        })
        .collect()
}

/// The state and the move that says the work got there both move to the word
/// the press is called now, so the Conversation is described in one vocabulary
/// rather than two.
#[tokio::test]
async fn a_conversation_that_was_aborted_reads_as_closed() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    // The state and the Event as a Verkstead of before left them: the word in
    // the column, and the same word as the body of the move.
    sqlx::query("UPDATE conversations SET state = 'aborted' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'moved', 'aborted')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        load_conversation(&pool, id).await.unwrap().unwrap().state,
        State::closed(),
    );
    assert_eq!(
        moves(&pool, id).await,
        [State::named("grilling"), State::closed()]
    );

    let (stored,): (String,) = sqlx::query_as("SELECT state FROM conversations WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(
        stored, "closed",
        "the stored word moved rather than the reading"
    );

    let left: Vec<(String,)> = sqlx::query_as(
        "SELECT body FROM timeline_events WHERE kind = 'moved' AND body = 'aborted'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert!(left.is_empty(), "and the move's body moved with it");
}

/// A Brief that happens to hold the word is prose somebody wrote, not a state:
/// the rename is the `moved` Events and the state column, and nothing wider.
#[tokio::test]
async fn a_brief_that_says_aborted_is_left_exactly_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    sqlx::query(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'brief', 'aborted')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let briefs: Vec<String> = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.event {
            Event::Brief(markdown) => Some(markdown),
            _ => None,
        })
        .collect();

    // The empty one the Conversation started with, and then this one.
    assert_eq!(briefs.last().unwrap(), "aborted");
}

/// And the old word is still read, for a row no migration reached: a database
/// restored from a backup taken before it ran, or one somebody wrote by hand.
#[tokio::test]
async fn the_old_word_is_still_a_state_this_verkstead_can_read() {
    let dir = tempfile::tempdir().unwrap();
    let (pool, id) = before(dir.path()).await;

    sqlx::query("UPDATE conversations SET state = 'aborted' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(
        load_conversation(&pool, id).await.unwrap().unwrap().state,
        State::closed(),
    );
}

/// A database whose commits are the Conversation's and the sha's, which is what
/// every commit recorded before Verkstead swept more than one repository is.
///
/// The table is written out as the Verkstead that made it declared it — the
/// migration finds a database rather than a call — and one commit put in it, with
/// the Commit Summary that hangs off the same Event.
async fn commits_of_before(dir: &Path) -> (i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    sqlx::query("DROP TABLE commits")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE commits (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             sha             TEXT NOT NULL,
             subject         TEXT NOT NULL,
             files           INTEGER NOT NULL,
             insertions      INTEGER NOT NULL,
             deletions       INTEGER NOT NULL,
             UNIQUE (conversation_id, sha)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (event_id,): (i64,) = sqlx::query_as(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'commit', '')
         RETURNING id",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO commits
             (event_id, conversation_id, sha, subject, files, insertions, deletions)
         VALUES (?, ?, 'a1b2c3d', 'feat: rate limiting', 2, 31, 4)",
    )
    .bind(event_id)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO commit_summaries (event_id, summary) VALUES (?, 'A bucket per account.')",
    )
    .bind(event_id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    (id, repo)
}

/// The commits on a Conversation's Timeline, in Timeline order.
async fn commits(pool: &SqlitePool, id: i64) -> Vec<Commit> {
    timeline(pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.event {
            Event::Commit(commit) => Some(commit),
            _ => None,
        })
        .collect()
}

/// A commit recorded before this is the Conversation's own repository's, which
/// is the only repository it was possible for it to be in — and it reads back
/// exactly as it always did, unlabeled, with what it said about itself.
#[tokio::test]
async fn every_commit_of_before_is_the_conversations_own_repositorys() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = commits_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let landed = commits(&pool, id).await;

    assert_eq!(landed.len(), 1, "the commit is still on the Timeline");
    assert_eq!(landed[0].sha, "a1b2c3d");
    assert_eq!(landed[0].subject, "feat: rate limiting");
    assert_eq!(landed[0].files, 2);
    assert_eq!(landed[0].insertions, 31);
    assert_eq!(landed[0].deletions, 4);
    assert_eq!(
        landed[0].summary.as_deref(),
        Some("A bucket per account."),
        "and what it said about itself, which hangs off the same Event",
    );
    assert_eq!(
        landed[0].repo, None,
        "unlabeled, which is what the work's own repository draws as",
    );

    assert_eq!(
        recorded_commits(&pool, id, repo).await.unwrap(),
        vec!["a1b2c3d".to_owned()],
        "and the sweep of that repository knows it has it",
    );

    let event = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .find(|event| matches!(event.event, Event::Commit(_)))
        .expect("the commit is on the Timeline")
        .id;

    assert_eq!(
        commit_repo(&pool, id, event)
            .await
            .unwrap()
            .map(|repo| repo.path),
        Some(Path::new("/watched/verkstead").to_owned()),
        "so the details pane reads its diff out of the Conversation's own repository",
    );
}

/// And the rule the table carries is the rebuilt one: the same commit offered
/// again is refused, and opening the database a second time rewrites nothing.
#[tokio::test]
async fn the_rebuilt_commits_table_keeps_one_commit_per_conversation_per_repo() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = commits_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let again = Commit {
        sha: "a1b2c3d".to_owned(),
        subject: "feat: rate limiting".to_owned(),
        files: 2,
        insertions: 31,
        deletions: 4,
        summary: None,
        repo: None,
        merge: false,
    };

    assert_eq!(
        record_commit(&pool, id, repo, &again).await.unwrap(),
        None,
        "the next sweep of that branch finds nothing left to do",
    );

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        commits(&pool, id).await.len(),
        1,
        "and a database opened twice is rewritten once",
    );
}

/// A database whose pull requests are the Conversation's alone, which is what
/// every one recorded before a Conversation could end on more than one is.
///
/// The table is written out as the Verkstead that made it declared it — the
/// migration finds a database rather than a call — and one pull request put in
/// it, on the Event it hangs off.
async fn pull_requests_of_before(dir: &Path) -> (i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    sqlx::query("DROP TABLE pull_requests")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE pull_requests (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             number          INTEGER NOT NULL,
             title           TEXT NOT NULL,
             url             TEXT NOT NULL,
             UNIQUE (conversation_id)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (event_id,): (i64,) = sqlx::query_as(
        "INSERT INTO timeline_events (conversation_id, at, kind, body)
         VALUES (?, '2026-08-01T09:14:22.000Z', 'pull-request', '')
         RETURNING id",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO pull_requests (event_id, conversation_id, number, title, url)
         VALUES (?, ?, 41, 'Rate limiting', 'https://github.com/tobico/verkstead/pull/41')",
    )
    .bind(event_id)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    (id, repo)
}

/// A pull request recorded before this is the Conversation's own repository's,
/// which is the only repository it was possible for it to be in — and it reads
/// back exactly as it always did, unlabeled, in the repository the details pane
/// asks GitHub in.
#[tokio::test]
async fn every_pull_request_of_before_is_the_conversations_own_repositorys() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = pull_requests_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        pull_request(&pool, id, repo).await.unwrap(),
        Some(PullRequest {
            number: 41,
            title: "Rate limiting".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/41".to_owned(),
            // Nothing wrote the head down when this row was written, and nothing
            // can recover it now — which for the Conversation's own repository is
            // its own branch, and is the empty column the rebuild leaves.
            head: None,
            base: None,
            repo: None,
        }),
        "the wrap-up's watchers still find the pull request they always did",
    );

    let event = timeline(&pool, id)
        .await
        .unwrap()
        .into_iter()
        .find(|event| matches!(event.event, Event::PullRequest(_)))
        .expect("the pull request is on the Timeline")
        .id;

    assert_eq!(
        pull_request_repo(&pool, id, event)
            .await
            .unwrap()
            .map(|repo| repo.path),
        Some(Path::new("/watched/verkstead").to_owned()),
        "so the details pane asks GitHub in the Conversation's own repository",
    );
}

/// And the rule the table carries is the rebuilt one: another repository's pull
/// request stands beside the one that is there, and opening the database a
/// second time rewrites nothing.
#[tokio::test]
async fn the_rebuilt_pull_requests_table_keeps_one_per_conversation_per_repo() {
    let dir = tempfile::tempdir().unwrap();
    let (id, _) = pull_requests_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let beside = register_repo(&pool, Path::new("/watched/askance"), "askance", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let companions = PullRequest {
        number: 7,
        title: "Rate limiting".to_owned(),
        url: "https://github.com/tobico/askance/pull/7".to_owned(),
        head: Some("rate-limiting".to_owned()),
        base: None,
        repo: None,
    };

    assert!(
        record_another_pull_request(&pool, id, beside, &companions)
            .await
            .unwrap(),
        "the old rule would have refused this outright",
    );
    assert!(
        record_another_pull_request(&pool, id, beside, &companions)
            .await
            .unwrap(),
        "and the new one keeps the row that repository already has",
    );

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        timeline(&pool, id)
            .await
            .unwrap()
            .into_iter()
            .filter(|event| matches!(event.event, Event::PullRequest(_)))
            .count(),
        2,
        "and a database opened twice is rewritten once",
    );
}

/// A database whose pull requests are one per repository, which is what every one
/// written before a repository could hold a stack is: the record keyed by the
/// Conversation and the Repo and carrying no head branch, the merge and the
/// standing keyed the same way, and the check rollup keyed by the Conversation
/// alone.
///
/// Two pull requests in it, the Conversation's own and a read-write companion's,
/// because the rollup's rewrite is only visible where there are two: one row
/// between them is what the shape of before could hold, and what the row says is
/// whichever watcher asked last.
///
/// The tables are written out as the Verkstead that made them declared them — the
/// migration finds a database rather than a call — with the rows put in by hand
/// underneath.
async fn pull_request_readings_of_before(dir: &Path) -> (i64, i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let beside = register_repo(&pool, Path::new("/watched/askance"), "askance", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    for table in [
        "pull_requests",
        "pull_request_checks",
        "pull_request_merges",
        "pull_request_standings",
    ] {
        sqlx::query(&format!("DROP TABLE {table}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    sqlx::query(
        "CREATE TABLE pull_requests (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             title           TEXT NOT NULL,
             url             TEXT NOT NULL,
             UNIQUE (conversation_id, repo_id)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE pull_request_checks (
             conversation_id INTEGER PRIMARY KEY REFERENCES conversations(id),
             rollup          TEXT NOT NULL,
             at              TEXT NOT NULL
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE pull_request_merges (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             merging         TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE pull_request_standings (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             standing        TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (in_repo, number, url) in [
        (repo, 41, "https://github.com/tobico/verkstead/pull/41"),
        (beside, 7, "https://github.com/tobico/askance/pull/7"),
    ] {
        let (event_id,): (i64,) = sqlx::query_as(
            "INSERT INTO timeline_events (conversation_id, at, kind, body)
             VALUES (?, '2026-08-01T09:14:22.000Z', 'pull-request', '')
             RETURNING id",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO pull_requests (event_id, conversation_id, repo_id, number, title, url)
             VALUES (?, ?, ?, ?, 'Rate limiting', ?)",
        )
        .bind(event_id)
        .bind(id)
        .bind(in_repo)
        .bind(number)
        .bind(url)
        .execute(&pool)
        .await
        .unwrap();
    }

    // The one rollup the shape of before could hold, which both watchers were
    // writing into.
    sqlx::query(
        "INSERT INTO pull_request_checks (conversation_id, rollup, at)
         VALUES (?, 'failed', '2026-08-01T09:14:22.000Z')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    // And the merge and the standing, which were already one per repository.
    for (in_repo, merging, standing) in
        [(repo, "conflicting", "open"), (beside, "cleanly", "merged")]
    {
        sqlx::query(
            "INSERT INTO pull_request_merges (conversation_id, repo_id, merging, at)
             VALUES (?, ?, ?, '2026-08-01T09:14:22.000Z')",
        )
        .bind(id)
        .bind(in_repo)
        .bind(merging)
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO pull_request_standings (conversation_id, repo_id, standing, at)
             VALUES (?, ?, ?, '2026-08-01T09:14:22.000Z')",
        )
        .bind(id)
        .bind(in_repo)
        .bind(standing)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;

    (id, repo, beside)
}

/// Every reading written before this is the pull request it was about, and every
/// row the database held is still there.
///
/// The merge and the standing were each already one per repository, so each keeps
/// the pull request that repository holds. The rollup was the Conversation's
/// alone, so it goes to the Conversation's own repository's pull request — the only
/// one it was possible for it to have been about — and the companion's has none,
/// which is *nobody has asked* rather than a word borrowed from the other.
#[tokio::test]
async fn every_reading_of_before_is_the_pull_request_it_was_about() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo, beside) = pull_request_readings_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        check_rollup(&pool, id, repo, 41).await.unwrap(),
        Some(Rollup::Failed),
        "the one rollup of before is the work's own pull request's",
    );
    assert_eq!(
        check_rollup(&pool, id, beside, 7).await.unwrap(),
        None,
        "and the companion's suite is one nobody ever asked GitHub about",
    );

    assert_eq!(
        merging(&pool, id, repo, 41).await.unwrap(),
        Some(Merging::Conflicting),
    );
    assert_eq!(
        merging(&pool, id, beside, 7).await.unwrap(),
        Some(Merging::Cleanly),
        "each merge reading keeps the pull request its repository holds",
    );

    assert_eq!(
        standing(&pool, id, repo, 41).await.unwrap(),
        Some(Standing::Open),
    );
    assert_eq!(
        standing(&pool, id, beside, 7).await.unwrap(),
        Some(Standing::Merged),
        "and so does each standing",
    );

    assert_eq!(
        pull_requests(&pool, id)
            .await
            .unwrap()
            .into_iter()
            .map(|(in_repo, opened)| (in_repo.id, opened.number, opened.head))
            .collect::<Vec<_>>(),
        [(repo, 41, None), (beside, 7, None)],
        "both pull requests read back as they always did, with the head column \
         standing empty — nothing wrote it down, and nothing can recover it",
    );
}

/// And the rule the rebuilt tables carry is the new one: a second pull request of
/// the same repository stands beside the one that is there with readings of its
/// own, and opening the database a second time rewrites nothing.
#[tokio::test]
async fn the_rebuilt_tables_hold_a_stack_and_are_rewritten_once() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo, _) = pull_request_readings_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert!(
        record_another_pull_request(
            &pool,
            id,
            repo,
            &PullRequest {
                number: 42,
                title: "Rate limiting".to_owned(),
                url: "https://github.com/tobico/verkstead/pull/42".to_owned(),
                head: Some("rate-limiting-2".to_owned()),
                base: None,
                repo: None,
            },
        )
        .await
        .unwrap(),
        "the old rule would have kept the row that repository already had",
    );

    record_check_rollup(&pool, id, repo, 42, Rollup::Passed)
        .await
        .unwrap();

    assert_eq!(
        check_rollup(&pool, id, repo, 42).await.unwrap(),
        Some(Rollup::Passed),
    );
    assert_eq!(
        check_rollup(&pool, id, repo, 41).await.unwrap(),
        Some(Rollup::Failed),
        "and the one below it in the stack keeps the suite it had",
    );

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        check_rollup(&pool, id, repo, 41).await.unwrap(),
        Some(Rollup::Failed),
        "a database opened twice is rewritten once",
    );
    assert_eq!(
        timeline(&pool, id)
            .await
            .unwrap()
            .into_iter()
            .filter(|event| matches!(event.event, Event::PullRequest(_)))
            .count(),
        3,
        "and every pull request it held is still on the Timeline",
    );
}

/// A database whose wrap-up bookkeeping is the shape it was before a
/// Conversation could end on more than one pull request: a fix session counted
/// against the Conversation and a check, and a suite settled for the Conversation
/// itself.
///
/// The Conversation is walked to Wrapping first, so what the rewrite attributes
/// is a wrap-up that was really under way — and the pull request it is on is the
/// one its settled checks turn out to have been about.
async fn wrap_up_of_before(dir: &Path) -> (i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "c0ffee",
        Path::new("/state/worktrees/rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    verkstead_store::pick_direction(&pool, id, verkstead_schema::Direction::Inline)
        .await
        .unwrap();

    verkstead_store::record_pull_request(
        &pool,
        id,
        repo,
        &PullRequest {
            number: 41,
            title: "Rate limiting".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/41".to_owned(),
            head: Some("rate-limiting".to_owned()),
            base: None,
            repo: None,
        },
        &State::named("wrapping"),
    )
    .await
    .unwrap();

    for table in [
        "check_fix_attempts",
        "wrap_up_settled",
        "addressed_comments",
    ] {
        sqlx::query(&format!("DROP TABLE {table}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    sqlx::query(
        "CREATE TABLE check_fix_attempts (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             check_name      TEXT NOT NULL,
             attempts        INTEGER NOT NULL,
             PRIMARY KEY (conversation_id, check_name)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE wrap_up_settled (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             waiting_on      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, waiting_on)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE addressed_comments (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             comment_id      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, comment_id)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO check_fix_attempts (conversation_id, check_name, attempts)
         VALUES (?, 'Rust', 1)",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO addressed_comments (conversation_id, comment_id, at)
         VALUES (?, 'IC_1', '2026-08-01T09:14:22.000Z')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    for waiting_on in ["checks", "review", "comments"] {
        sqlx::query(
            "INSERT INTO wrap_up_settled (conversation_id, waiting_on, at)
             VALUES (?, ?, '2026-08-01T09:14:22.000Z')",
        )
        .bind(id)
        .bind(waiting_on)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;

    (id, repo)
}

/// A comment a session was dispatched about before this was dispatched about on
/// the Conversation's own pull request, which is the only one it could have been
/// left on — so the comment stays answered there, and the same pull request's
/// watcher does not dispatch a second session about yesterday's feedback.
#[tokio::test]
async fn every_comment_dispatched_for_before_this_was_the_conversations_own_pull_requests() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = wrap_up_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        verkstead_store::addressed_comments(&pool, id, repo)
            .await
            .unwrap(),
        vec!["IC_1".to_owned()],
        "the comment somebody was sent to deal with is still dealt with",
    );

    let beside = register_repo(&pool, Path::new("/watched/askance"), "askance", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    assert_eq!(
        verkstead_store::addressed_comments(&pool, id, beside)
            .await
            .unwrap(),
        Vec::<String>::new(),
        "and a companion's pull request has had nothing dispatched about it",
    );

    pool.close().await;

    // And a database opened twice is rewritten once.
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        verkstead_store::addressed_comments(&pool, id, repo)
            .await
            .unwrap(),
        vec!["IC_1".to_owned()],
    );
}

/// A fix session counted before this was counted against the Conversation's own
/// repository, which is the only pull request it was possible for it to have been
/// about — so the check that had a go left has one, and the same check name on
/// another pull request has its own two.
#[tokio::test]
async fn every_fix_session_counted_before_this_was_the_conversations_own_repositorys() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = wrap_up_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        fix_attempts(&pool, id, repo, 41, "Rust", None)
            .await
            .unwrap(),
        1,
        "the go it has already had is still spent",
    );

    let beside = register_repo(&pool, Path::new("/watched/askance"), "askance", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    assert_eq!(
        fix_attempts(&pool, id, beside, 7, "Rust", None)
            .await
            .unwrap(),
        0,
        "and the same check name on another pull request starts from its own two",
    );
    assert_eq!(
        record_fix_attempt(&pool, id, beside, 7, "Rust", None)
            .await
            .unwrap(),
        1,
        "which the rebuilt key is what makes room for",
    );
}

/// And a settled suite, and a pull request nothing was left unaddressed on, were
/// both about that same pull request — while the review stays what it always
/// was: one review, about no pull request in particular.
///
/// Which together are what keeps a wrap-up that was nearly over from starting
/// again: what it had settled is still settled, so a server that came back up to
/// this database is waiting on what it was waiting on before — which here is
/// nothing but the one thing this Verkstead asks and the one that wrote the
/// database did not.
#[tokio::test]
async fn every_settled_suite_of_before_is_the_conversations_own_pull_requests() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = wrap_up_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let mut settled = wrap_up_settled(&pool, id).await.unwrap();
    settled.sort_by_key(|one| format!("{one:?}"));

    assert_eq!(
        settled,
        vec![
            WaitingOn::Checks {
                repo_id: repo,
                number: 41
            },
            WaitingOn::Comments {
                repo_id: repo,
                number: 41
            },
            WaitingOn::Review,
        ],
        "the suite that was green and the pull request that was quiet are the one \
         pull request's they could have been",
    );

    // And the rule that ends a wrap-up reads them as it always did, with one
    // more thing to read: whether GitHub can merge the pull request, which the
    // Verkstead that wrote this database never asked. Nothing has asked it here
    // either, and *not asked* is not *conflicted* — so the wrap-up waits for the
    // answer the watcher brings a poll after the server comes up.
    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Mergeable {
            repo_id: repo,
            number: 41,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::Done
    );

    pool.close().await;

    // And a database opened twice is rewritten once: a second run over the
    // rebuilt tables would find nothing to attribute and drop what is there.
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        fix_attempts(&pool, id, repo, 41, "Rust", None)
            .await
            .unwrap(),
        1,
        "what a check had been given is where the first run left it",
    );
    assert_eq!(wrap_up_settled(&pool, id).await.unwrap().len(), 4);
}

/// A database whose wrap-up bookkeeping is one per repository, which is what
/// every one written before a repository could hold a stack is: what the wrap-up
/// had settled keyed by the Conversation and the Repo, and the goes a red check
/// had spent keyed the same way.
///
/// Two pull requests in it, the Conversation's own and a read-write companion's,
/// because one repository holding one of them is the whole of what the shape of
/// before could say — and the rows are attributed to the pull request each
/// repository held.
///
/// The goes spent on a conflict are written as they stand: that table is keyed by
/// the Repo now as it was then, and deliberately, a repository's pull requests
/// being a stack that one resolution session takes whole.
///
/// The two tables are written out as the Verkstead that made them declared them —
/// the migration finds a database rather than a call — with the rows put in by
/// hand underneath.
async fn wrap_up_bookkeeping_of_before(dir: &Path) -> (i64, i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let beside = register_repo(&pool, Path::new("/watched/askance"), "askance", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "c0ffee",
        Path::new("/state/worktrees/rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    verkstead_store::pick_direction(&pool, id, verkstead_schema::Direction::Inline)
        .await
        .unwrap();

    verkstead_store::record_pull_request(
        &pool,
        id,
        repo,
        &PullRequest {
            number: 41,
            title: "Rate limiting".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/41".to_owned(),
            head: Some("rate-limiting".to_owned()),
            base: None,
            repo: None,
        },
        &State::named("wrapping"),
    )
    .await
    .unwrap();

    record_another_pull_request(
        &pool,
        id,
        beside,
        &PullRequest {
            number: 7,
            title: "The other half".to_owned(),
            url: "https://github.com/tobico/askance/pull/7".to_owned(),
            head: Some("the-other-half".to_owned()),
            base: None,
            repo: None,
        },
    )
    .await
    .unwrap();

    // The goes spent on this repository's conflict, written through the call
    // because that table is not what changes here — what it proves is that it did
    // not change.
    record_conflict_fix_attempt(&pool, id, repo).await.unwrap();

    for table in ["wrap_up_settled", "check_fix_attempts"] {
        sqlx::query(&format!("DROP TABLE {table}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    sqlx::query(
        "CREATE TABLE wrap_up_settled (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL,
             waiting_on      TEXT NOT NULL,
             at              TEXT NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, waiting_on)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE check_fix_attempts (
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             check_name      TEXT NOT NULL,
             attempts        INTEGER NOT NULL,
             PRIMARY KEY (conversation_id, repo_id, check_name)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    // A wrap-up that had settled nearly everything: the review once, and the
    // work's own pull request green, quiet and merging, with the companion's
    // suite green and nothing else about it said.
    for (in_repo, waiting_on) in [
        (0, "review"),
        (repo, "checks"),
        (repo, "comments"),
        (repo, "mergeable"),
        (beside, "checks"),
    ] {
        sqlx::query(
            "INSERT INTO wrap_up_settled (conversation_id, repo_id, waiting_on, at)
             VALUES (?, ?, ?, '2026-08-01T09:14:22.000Z')",
        )
        .bind(id)
        .bind(in_repo)
        .bind(waiting_on)
        .execute(&pool)
        .await
        .unwrap();
    }

    // And one `Rust` red in each repository, each with goes of its own spent on
    // it — which is what the shape of before could already tell apart, and what
    // has to stay told apart.
    for (in_repo, attempts) in [(repo, 1), (beside, 2)] {
        sqlx::query(
            "INSERT INTO check_fix_attempts (conversation_id, repo_id, check_name, attempts)
             VALUES (?, ?, 'Rust', ?)",
        )
        .bind(id)
        .bind(in_repo)
        .bind(attempts)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;

    (id, repo, beside)
}

/// Everything such a wrap-up had settled is still settled, about the pull request
/// each repository held — and the goes its checks had spent are still spent.
///
/// Which is what keeps a wrap-up that was nearly over from starting again: a
/// server that came back up to this database waits on what it was waiting on
/// before, and dispatches no session for a check that has already had its goes.
#[tokio::test]
async fn a_wrap_up_of_before_is_still_waiting_on_what_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo, beside) = wrap_up_bookkeeping_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let mut settled = wrap_up_settled(&pool, id).await.unwrap();
    settled.sort_by_key(|one| format!("{one:?}"));

    assert_eq!(
        settled,
        vec![
            WaitingOn::Checks {
                repo_id: repo,
                number: 41,
            },
            WaitingOn::Checks {
                repo_id: beside,
                number: 7,
            },
            WaitingOn::Comments {
                repo_id: repo,
                number: 41,
            },
            WaitingOn::Mergeable {
                repo_id: repo,
                number: 41,
            },
            WaitingOn::Review,
        ],
        "each settlement is the pull request its repository held, and the review \
         is about none of them",
    );

    assert_eq!(
        fix_attempts(&pool, id, repo, 41, "Rust", None)
            .await
            .unwrap(),
        1,
        "the go this check has already had is still spent",
    );
    assert_eq!(
        fix_attempts(&pool, id, beside, 7, "Rust", None)
            .await
            .unwrap(),
        2,
        "and the same check name on the other pull request keeps its own count",
    );

    assert_eq!(
        conflict_fix_attempts(&pool, id, repo).await.unwrap(),
        1,
        "and the goes spent on the conflict are where they were, counted per \
         repository — which is per stack",
    );

    // Which leaves the wrap-up one thing short of over, exactly as it was: what
    // was said on the companion's pull request, and whether GitHub can merge it.
    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
    );

    for waiting_on in [
        WaitingOn::Comments {
            repo_id: beside,
            number: 7,
        },
        WaitingOn::Mergeable {
            repo_id: beside,
            number: 7,
        },
    ] {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::Done
    );
}

/// And the rule the rebuilt tables carry is the new one: a second pull request of
/// the same repository settles and counts on its own account, and opening the
/// database a second time rewrites nothing.
#[tokio::test]
async fn the_rebuilt_wrap_up_tables_hold_a_stack_and_are_rewritten_once() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo, _) = wrap_up_bookkeeping_of_before(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    record_another_pull_request(
        &pool,
        id,
        repo,
        &PullRequest {
            number: 42,
            title: "Rate limiting".to_owned(),
            url: "https://github.com/tobico/verkstead/pull/42".to_owned(),
            head: Some("rate-limiting-2".to_owned()),
            base: None,
            repo: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        record_fix_attempt(&pool, id, repo, 42, "Rust", None)
            .await
            .unwrap(),
        1,
        "the branch above in the stack counts `Rust` from its own two, which the \
         old key had no room for",
    );
    assert_eq!(
        fix_attempts(&pool, id, repo, 41, "Rust", None)
            .await
            .unwrap(),
        1,
        "and what the one below it had spent is left where it was",
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: 42,
        },
    )
    .await
    .unwrap();

    assert!(
        wrap_up_settled(&pool, id)
            .await
            .unwrap()
            .contains(&WaitingOn::Checks {
                repo_id: repo,
                number: 41,
            }),
        "which is a settlement beside the one below it rather than over the top \
         of it",
    );

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        fix_attempts(&pool, id, repo, 41, "Rust", None)
            .await
            .unwrap(),
        1,
        "a database opened twice is rewritten once",
    );
    assert_eq!(
        wrap_up_settled(&pool, id).await.unwrap().len(),
        6,
        "and everything it had settled is still there",
    );
}

/// A Conversation whose Pairings were columns opens with them rows of
/// `conversation_pairings`, keyed by the role's name — and the review role of a
/// database from before there was one reads as unchosen.
///
/// Unchosen rather than filled in from what it was built by: what such a
/// Conversation was reviewed under was the implementation Pairing, and writing
/// that in would be recording a choice nobody made.
#[tokio::test]
async fn pairings_that_were_columns_open_as_rows_keyed_by_the_roles_name() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    let profile = create_profile(
        &pool,
        &ProfileFacts {
            name: Some("fable".to_owned()),
            account: Account::claude(
                PathBuf::from("/watched/accounts/fable/.claude"),
                PathBuf::from("/watched/accounts/fable/.claude.json"),
            ),
            models: vec!["claude-fable-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .expect("a Profile to be paired with");

    // The two columns the Pairings lived in, back on the table with the
    // review's one absent and the rows gone, which is the whole of what says
    // this database is one from before: nothing else about such a Conversation
    // is any different.
    for statement in [
        "DELETE FROM conversation_pairings",
        "ALTER TABLE conversations ADD COLUMN grilling_profile_id TEXT",
        "ALTER TABLE conversations ADD COLUMN implementation_profile_id TEXT",
    ] {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }

    sqlx::query(
        "UPDATE conversations
         SET grilling_profile_id = ?, implementation_profile_id = ?
         WHERE id = ?",
    )
    .bind(&profile.id)
    .bind(&profile.id)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let conversation = load_conversation(&pool, id)
        .await
        .unwrap()
        .expect("it opens, which is most of what this is about");

    for role in [
        verkstead_store::Role::grilling(),
        verkstead_store::Role::implementation(),
    ] {
        assert_eq!(
            conversation
                .pairings
                .under(&role)
                .map(|pairing| pairing.profile.id.clone()),
            Some(profile.id.clone()),
            "the column's Profile reads back under the role's name",
        );
    }

    assert!(
        !conversation
            .pairings
            .of(&verkstead_store::Role::review())
            .picked(),
        "and the picker it arrives with is the one a Conversation with no memory gets",
    );

    pool.close().await;

    // And a database opened twice is rewritten once: the second run finds the
    // columns gone and leaves the rows alone.
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let again = load_conversation(&pool, id)
        .await
        .unwrap()
        .expect("it opens again");

    assert_eq!(
        again
            .pairings
            .under(&verkstead_store::Role::grilling())
            .map(|pairing| pairing.profile.id.clone()),
        Some(profile.id.clone()),
    );
    assert!(!again.pairings.of(&verkstead_store::Role::review()).picked());
}

/// A Conversation written before a branch name had an owner keeps the name it
/// has been read by, as one somebody settled on.
///
/// Whichever of the two it really was. It is the name the human has been reading
/// in the sidebar all along, and a Conversation that started reading *Draft* on
/// account of an upgrade would be one they could no longer find.
#[tokio::test]
async fn a_conversation_from_before_the_branch_name_had_an_owner_keeps_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: a branch was one name, drawn wherever the Conversation was.
    sqlx::query("ALTER TABLE conversations DROP COLUMN named_branch")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let conversation = load_conversation(&pool, id).await.unwrap().expect(opening);

        assert_eq!(conversation.branch, "rate-limiting");
        assert!(
            conversation.branch_named,
            "the name it has been read by is one to go on reading it by",
        );

        pool.close().await;
    }
}

/// And a Conversation written before the base's branch was kept has none
/// recorded — which is the record saying what is true rather than a value
/// missing.
///
/// Nothing knows what branch those Conversations came off, and a name guessed at
/// now would be a worse answer than none: the sweep falls back to the Repo's
/// default branch, which is the rule an unpicked base started under anyway.
#[tokio::test]
async fn a_conversation_from_before_the_base_branch_was_kept_records_none() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "c0ffee",
        Path::new("/data/worktrees/rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: what the work branched from was a sha and nothing else.
    sqlx::query("ALTER TABLE conversations DROP COLUMN base_ref")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let conversation = load_conversation(&pool, id).await.unwrap().expect(opening);

        assert_eq!(
            conversation.base_ref, None,
            "nothing recorded a branch before there was a column to record it in",
        );
        assert_eq!(conversation.base_commit.as_deref(), Some("c0ffee"));

        pool.close().await;
    }
}

/// And a commit recorded before a merge was told apart from an ordinary commit
/// says it is not one, which is the card it has always drawn.
///
/// Whether a commit is a merge is read off git when the sweep describes it, and
/// every row this reaches was described before there was anywhere to put the
/// answer. So the column arrives with its default and nothing under it says so a
/// second time: asking git about those commits now would be a Timeline's worth of
/// git processes at the moment a database opens, over commits a rebase may have
/// taken away.
#[tokio::test]
async fn a_commit_from_before_merges_were_told_apart_is_no_merge() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    record_commit(
        &pool,
        id,
        repo,
        &Commit {
            sha: "a1b2c3d".to_owned(),
            subject: "feat: rate limiting".to_owned(),
            files: 2,
            insertions: 31,
            deletions: 4,
            summary: None,
            repo: None,
            merge: false,
        },
    )
    .await
    .unwrap()
    .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: a commit was what it changed, and nothing said which kind it was.
    sqlx::query("ALTER TABLE commits DROP COLUMN merge")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let landed = commits(&pool, id).await;

        assert_eq!(landed.len(), 1, "{opening}");
        assert!(
            !landed[0].merge,
            "nothing said it was a merge before there was a column to say it in",
        );
        assert_eq!(
            landed[0].subject, "feat: rate limiting",
            "and the rest of the commit is where it was",
        );
        assert_eq!(landed[0].files, 2);

        pool.close().await;
    }
}

/// And a Conversation written before a branch could be left to its first session
/// to name has nobody naming it.
///
/// There was no instruction to leave it to when it was started, so whatever it
/// is called it is called that: the column arrives with the answer already in
/// its default, and nothing under it has to say so a second time.
#[tokio::test]
async fn a_conversation_from_before_the_naming_instruction_is_waiting_on_nobody() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    // The one that would be waiting if anything were: started on a name
    // Verkstead invented, and past drafting, which is where the instruction goes
    // out.
    let id = start_unnamed_conversation(&pool, repo, "brave-otter", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "c0ffee",
        Path::new("/data/worktrees/brave-otter"),
        &[],
    )
    .await
    .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: a branch nobody had named was still the name it was drawn by.
    sqlx::query("ALTER TABLE conversations DROP COLUMN naming")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let conversation = load_conversation(&pool, id).await.unwrap().expect(opening);

        assert!(
            !conversation.naming,
            "nobody was told to name a branch before there was an instruction to tell them with",
        );
        assert_eq!(conversation.branch, "brave-otter");

        pool.close().await;
    }
}

/// A database whose Profiles all had to be named, which is every Verkstead
/// before an account nobody typed a word for could be saved.
///
/// The table is written out as the Verkstead that made it declared it — the
/// migration finds a database rather than a call — with two Profiles in it and
/// the models of one of them hung off it, so that what is copied across is the
/// row and what points at the row alike.
async fn profiles_of_before(dir: &Path) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    sqlx::query("DROP TABLE profiles")
        .execute(&pool)
        .await
        .unwrap();

    // Nor had it taken them up as records, there being no records.
    sqlx::query("DELETE FROM replicated_taken_up WHERE kind = 'profiles'")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE profiles (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT NOT NULL UNIQUE,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (id, name) in [(1, "work"), (2, "personal")] {
        sqlx::query(
            "INSERT INTO profiles (id, name, claude_dir, config_file, model, agent_type)
             VALUES (?, ?, ?, ?, 'claude-opus-5', 'claude')",
        )
        .bind(id)
        .bind(name)
        .bind(format!("/watched/accounts/{name}/.claude"))
        .bind(format!("/watched/accounts/{name}/.claude.json"))
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO profile_models (profile_id, position, model)
             VALUES (?, 0, 'claude-opus-5')",
        )
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;
}

/// A Claude account under `name`, which is the shape every Profile in this file
/// has.
fn claude(name: &str) -> Account {
    Account::claude(
        PathBuf::from(format!("/watched/accounts/{name}/.claude")),
        PathBuf::from(format!("/watched/accounts/{name}/.claude.json")),
    )
}

/// The integer a Profile of this device's own had before the uuids, as its
/// record keeps it — read off the table, because the device half of where it
/// was minted arrives only at the serve.
async fn minted_id(pool: &SqlitePool, id: &str) -> Option<i64> {
    let (minted,): (Option<i64>,) = sqlx::query_as(
        "SELECT json_extract(body, '$.minted_id') FROM replicated
         WHERE kind = 'profiles' AND uuid = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();

    minted
}

/// The uuid of this device's own Profile called `name`.
async fn named(pool: &SqlitePool, name: &str) -> String {
    profiles(pool)
        .await
        .unwrap()
        .into_iter()
        .find(|profile| profile.name.as_deref() == Some(name) && profile.unbound.is_none())
        .expect("a Profile of this device's own called that")
        .id
}

/// Every saved Profile keeps its name, its account and its models — nothing here
/// writes a null over what somebody typed — and both uniqueness rules hold over
/// the rebuilt table afterwards.
#[tokio::test]
async fn the_profiles_of_before_keep_their_names_and_both_rules_hold() {
    let dir = tempfile::tempdir().unwrap();
    profiles_of_before(dir.path()).await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let saved = profiles(&pool).await.unwrap();
        assert_eq!(saved.len(), 2, "{opening}");
        assert_eq!(saved[0].name.as_deref(), Some("personal"));
        assert_eq!(saved[1].name.as_deref(), Some("work"));
        assert_eq!(
            minted_id(&pool, &saved[1].id).await,
            Some(1),
            "the ids come across as where each was minted, being what a mirror of it holds"
        );
        assert_eq!(saved[1].account, claude("work"));
        assert_eq!(saved[1].models, ["claude-opus-5"]);
        assert!(
            saved.iter().all(|profile| profile.memory),
            "a Profile from before the switch shares its memory, as it always did"
        );

        pool.close().await;
    }

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    // The rule the old table carried, over the new one.
    assert_eq!(
        create_profile(
            &pool,
            &ProfileFacts {
                name: Some("work".to_owned()),
                account: claude("second"),
                models: vec!["claude-opus-5".to_owned()],
                memory: true,
            }
        )
        .await
        .unwrap(),
        Err(Clash::NameTaken),
    );

    // And the rule the rewrite brought with it, which the old table had no index
    // for at all.
    let unnamed = |account| ProfileFacts {
        name: None,
        account,
        models: vec!["claude-opus-5".to_owned()],
        memory: true,
    };

    let fresh = create_profile(&pool, &unnamed(claude("default")))
        .await
        .unwrap()
        .expect("a harness with no unnamed Profile takes one");
    assert_eq!(
        minted_id(&pool, &fresh.id).await,
        None,
        "a Profile saved after the rebuild was never numbered anything else",
    );
    assert_eq!(
        create_profile(&pool, &unnamed(claude("second")))
            .await
            .unwrap(),
        Err(Clash::DefaultTaken),
    );
}

/// A database whose Profiles could go unnamed but had no memory switch, which
/// is every Verkstead before a session could be started with memory of its own.
///
/// The table is written out as that Verkstead declared it, with one Profile
/// that is named and one that is not.
async fn profiles_without_a_memory_switch(dir: &Path) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    sqlx::query("DROP TABLE profiles")
        .execute(&pool)
        .await
        .unwrap();

    // Nor had it taken them up as records, there being no records.
    sqlx::query("DELETE FROM replicated_taken_up WHERE kind = 'profiles'")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE profiles (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT UNIQUE,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (id, name) in [(1, Some("work")), (2, None)] {
        let account = name.unwrap_or("default");

        sqlx::query(
            "INSERT INTO profiles (id, name, claude_dir, config_file, model, agent_type)
             VALUES (?, ?, ?, ?, 'claude-opus-5', 'claude')",
        )
        .bind(id)
        .bind(name)
        .bind(format!("/watched/accounts/{account}/.claude"))
        .bind(format!("/watched/accounts/{account}/.claude.json"))
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;
}

/// Every Profile saved before the switch reads as memory on, opening twice adds
/// the column once, and a switch turned off after the migration stays off.
#[tokio::test]
async fn the_profiles_of_before_the_memory_switch_share_their_memory() {
    let dir = tempfile::tempdir().unwrap();
    profiles_without_a_memory_switch(dir.path()).await;

    for opening in [
        "it opens, and the switch arrives on",
        "it opens again, and the column is not added twice",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let saved = profiles(&pool).await.unwrap();
        assert_eq!(saved.len(), 2, "{opening}");
        assert!(saved.iter().all(|profile| profile.memory), "{opening}");

        pool.close().await;
    }

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let work = named(&pool, "work").await;

    assert_eq!(
        update_profile(
            &pool,
            &work,
            &ProfileFacts {
                name: Some("work".to_owned()),
                account: claude("work"),
                models: vec!["claude-opus-5".to_owned()],
                memory: false,
            }
        )
        .await
        .unwrap(),
        Saving::Saved,
    );
    pool.close().await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    assert!(
        !load_profile(&pool, &work).await.unwrap().unwrap().memory,
        "a reopening does not switch it back on"
    );
}

/// A database whose Profile names were unique across every device, which is
/// every Verkstead before a member's account could be written down here.
///
/// The table is written out as that Verkstead declared it — the name `UNIQUE` on
/// the column, and no room at all for a device to be named — with two Profiles
/// in it and the models of each hung off, so that what is copied across is the
/// row and what points at the row alike.
async fn profiles_named_across_every_device(dir: &Path) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    sqlx::query("DROP TABLE profiles")
        .execute(&pool)
        .await
        .unwrap();

    // Nor had it taken them up as records, there being no records.
    sqlx::query("DELETE FROM replicated_taken_up WHERE kind = 'profiles'")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE profiles (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT UNIQUE,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL,
             memory      INTEGER NOT NULL DEFAULT 1
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Both rules as that Verkstead held them: the name over every row, and one
    // unnamed Profile per harness.
    sqlx::query(
        "CREATE UNIQUE INDEX profiles_one_unnamed_per_agent
         ON profiles (agent_type) WHERE name IS NULL",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (id, name) in [(1, Some("work")), (2, None)] {
        sqlx::query(
            "INSERT INTO profiles (id, name, claude_dir, config_file, model, agent_type, memory)
             VALUES (?, ?, ?, ?, 'claude-opus-5', 'claude', 1)",
        )
        .bind(id)
        .bind(name)
        .bind(format!(
            "/watched/accounts/{}/.claude",
            name.unwrap_or("here")
        ))
        .bind(format!(
            "/watched/accounts/{}/.claude.json",
            name.unwrap_or("here")
        ))
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO profile_models (profile_id, position, model)
             VALUES (?, 0, 'claude-opus-5')",
        )
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;
}

/// Every saved Profile keeps its name and stays this device's own, and a
/// member's account called the same thing goes in beside it — which is the whole
/// of what the rewrite is for.
#[tokio::test]
async fn the_profiles_of_before_the_mirrors_take_a_members_beside_them() {
    let dir = tempfile::tempdir().unwrap();
    profiles_named_across_every_device(dir.path()).await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again, and the table is not rebuilt twice",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let saved = profiles(&pool).await.unwrap();
        assert_eq!(saved.len(), 2, "{opening}");
        assert_eq!(saved[0].name, None, "the unnamed one sorts first");
        assert_eq!(saved[1].name.as_deref(), Some("work"));
        assert_eq!(
            minted_id(&pool, &saved[1].id).await,
            Some(1),
            "the ids come across as where each was minted, being what a mirror of it holds"
        );
        assert_eq!(saved[1].account, claude("work"));
        assert_eq!(saved[1].models, ["claude-opus-5"]);
        assert!(
            saved.iter().all(|profile| profile.unbound.is_none()),
            "and every one of them is still this device's own: {opening}",
        );

        pool.close().await;
    }

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    // A member's account called what this device already calls one of its own,
    // and a member's unnamed Claude account beside this device's: two rows the
    // old table's rules would each have refused.
    for (uuid, name) in [("theirs-work", Some("work")), ("theirs-default", None)] {
        arrived(&pool, uuid, "0011223344556677889900aabbccddee", name).await;
    }

    assert_eq!(profiles(&pool).await.unwrap().len(), 4);

    // And both rules hold at the press against every record.
    assert_eq!(
        create_profile(
            &pool,
            &ProfileFacts {
                name: Some("work".to_owned()),
                account: claude("second"),
                models: vec!["claude-opus-5".to_owned()],
                memory: true,
            }
        )
        .await
        .unwrap(),
        Err(Clash::NameTaken),
    );

    assert_eq!(
        create_profile(
            &pool,
            &ProfileFacts {
                name: None,
                account: claude("second"),
                models: vec!["claude-opus-5".to_owned()],
                memory: true,
            }
        )
        .await
        .unwrap(),
        Err(Clash::DefaultTaken),
    );
}

/// And the column that said whether a mirror's account had a login at home
/// survives every rewrite the open puts the table through, the mirrors held
/// from before the uuids being rows of it still.
///
/// **Which is not a thing to take away and put back.** The column arrives on an
/// old table by `ALTER`, and the rewrite that lets two devices call an account
/// the same thing remakes the table — so it carries the column across rather
/// than dropping it and asking for it again: the pool hands the pragma that
/// looks for a column and the `ALTER` that adds it to whichever connections are
/// free, and one that has not caught up with the drop refuses it as one it
/// already has.
///
/// Opened twice for the reason every rewrite here is: the second open must find
/// nothing to do.
#[tokio::test]
async fn a_mirrors_login_at_home_survives_the_rewrites() {
    let dir = tempfile::tempdir().unwrap();
    profiles_named_across_every_device(dir.path()).await;

    for opening in ["it opens", "it opens again"] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let declared: Option<(String,)> = sqlx::query_as(
            "SELECT type FROM pragma_table_info('profiles') WHERE name = 'home_login'",
        )
        .fetch_optional(&pool)
        .await
        .unwrap();

        assert_eq!(
            declared,
            Some(("INTEGER".to_owned(),)),
            "the rewritten table carries the column: {opening}",
        );

        pool.close().await;
    }
}

/// A member's Profile, arrived by replication: its record and its binding,
/// both written by `device`.
async fn arrived(pool: &SqlitePool, uuid: &str, device: &str, name: Option<&str>) {
    merge::<Profiles>(
        pool,
        &[Record {
            uuid: uuid.to_owned(),
            updated_at: 1,
            deleted_at: None,
            written_by: device.to_owned(),
            fields: ProfileRecord {
                name: name.map(str::to_owned),
                harness: "claude".to_owned(),
                models: vec!["claude-opus-5".to_owned()],
                memory: true,
                minted_on: None,
                minted_id: None,
            },
        }],
    )
    .await
    .unwrap();

    merge::<Bindings>(
        pool,
        &[Record {
            uuid: binding_uuid(uuid, device),
            updated_at: 1,
            deleted_at: None,
            written_by: device.to_owned(),
            fields: Binding {
                claude_dir: Some("/theirs/.claude".to_owned()),
                config_file: Some("/theirs/.claude.json".to_owned()),
                home: None,
                paths: Default::default(),
                login: true,
            },
        }],
    )
    .await
    .unwrap();
}

/// A database made fresh has the switch in its own table, rather than waiting
/// on a migration to add it.
#[tokio::test]
async fn a_fresh_database_declares_the_memory_switch() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let declared: (String, i64, String) = sqlx::query_as(
        "SELECT type, \"notnull\", dflt_value FROM pragma_table_info('profiles')
         WHERE name = 'memory'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(declared, ("INTEGER".to_owned(), 1, "1".to_owned()));
}

/// And a fresh database declares where a Conversation sits in the sidebar,
/// nullable: the column is a Rank's, and the rank itself is written by the start
/// that makes the row rather than by anything here — see `ranks.rs`.
#[tokio::test]
async fn a_fresh_database_declares_the_rank_column() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let declared: (String, i64) = sqlx::query_as(
        "SELECT type, \"notnull\" FROM pragma_table_info('conversations')
         WHERE name = 'rank'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(declared, ("TEXT".to_owned(), 0));
}

/// A database whose every session record had to name a Profile, which is every
/// Verkstead before a Profile could go unnamed.
///
/// The Conversation and its Timeline are written through the store's own calls
/// — those have not changed — and only `session_pairings` is put back the way
/// the Verkstead that made it declared it, because that table is what the
/// rewrite is about. Two records in it: one launched on a model and one from
/// before a model was paired beside a Profile, so what is carried across is
/// both shapes a row comes in.
async fn sessions_of_before(dir: &Path) -> i64 {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    sqlx::query("DROP TABLE session_pairings")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE session_pairings (
             event_id INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             profile  TEXT NOT NULL,
             model    TEXT
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (profile, model) in [("work", Some("claude-opus-5")), ("personal", None)] {
        let (event_id,): (i64,) = sqlx::query_as(
            "INSERT INTO timeline_events (conversation_id, at, kind, body)
             VALUES (?, '2026-08-01T09:14:22.000Z', 'agent-output', '')
             RETURNING id",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

        sqlx::query("INSERT INTO captures (event_id, lines, latest) VALUES (?, 3, 'Done')")
            .bind(event_id)
            .execute(&pool)
            .await
            .unwrap();

        sqlx::query("INSERT INTO session_pairings (event_id, profile, model) VALUES (?, ?, ?)")
            .bind(event_id)
            .bind(profile)
            .bind(model)
            .execute(&pool)
            .await
            .unwrap();
    }

    pool.close().await;

    id
}

/// What every session on a Conversation's Timeline ran under, in Timeline
/// order.
async fn ran_under(pool: &SqlitePool, id: i64) -> Vec<Option<RanUnder>> {
    timeline(pool, id)
        .await
        .unwrap()
        .into_iter()
        .filter_map(|event| match event.event {
            Event::AgentOutput(_, ran_under) => Some(ran_under),
            _ => None,
        })
        .collect()
}

/// Every recorded session keeps the name it ran under — nothing here writes a
/// null over what was written down — and a session launched afterwards under a
/// Profile nobody named records no name at all, which the old column could not
/// have held.
#[tokio::test]
async fn the_sessions_of_before_keep_their_names_and_a_new_one_may_have_none() {
    let dir = tempfile::tempdir().unwrap();
    let id = sessions_of_before(dir.path()).await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let recorded = ran_under(&pool, id).await;

        assert_eq!(recorded.len(), 2, "{opening}");
        assert_eq!(
            recorded[0].as_ref().map(|ran| ran.profile.as_deref()),
            Some(Some("work")),
            "the name the session ran under is what the record is for",
        );
        assert_eq!(
            recorded[0].as_ref().and_then(|ran| ran.model.as_deref()),
            Some("claude-opus-5"),
        );
        assert_eq!(
            recorded[1].as_ref().map(|ran| ran.profile.as_deref()),
            Some(Some("personal")),
            "and a record with no model keeps its name as much as the other",
        );

        pool.close().await;
    }

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    // And the reason for the rewrite: a Profile nobody named has no name to
    // copy, which the column as it was would have refused outright.
    let account = dir.path().join("account");
    std::fs::create_dir_all(&account).unwrap();

    let profile = create_profile(
        &pool,
        &ProfileFacts {
            name: None,
            account: Account::claude(account.clone(), account.join("claude.json")),
            models: vec!["claude-opus-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .expect("no harness here has an unnamed Profile yet");

    start_capture(
        &pool,
        id,
        None,
        Some(&Pairing {
            profile,
            model: Some("claude-opus-5".to_owned()),
        }),
        None,
    )
    .await
    .unwrap();

    assert_eq!(
        ran_under(&pool, id).await[2]
            .as_ref()
            .map(|ran| ran.profile.as_deref()),
        Some(None),
        "the session ran under a Profile with no name, so the record has none — \
         which reads as the harness and the model alone, exactly as a record \
         from before Verkstead wrote a name down does",
    );
}

/// And a half-written steer from before Investigating was a target has no
/// question written on it, which is what every slot of that form means empty.
///
/// The target arrives with the column, so there was never a form whose human
/// could have picked it: the column's own emptiness is the whole of the rewrite,
/// and the rest of what somebody had typed is exactly where they left it.
#[tokio::test]
async fn a_half_written_steer_from_before_investigating_has_no_question_on_it() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    open_pending_steer(&pool, id).await.unwrap();

    // An afternoon's typing on the targets that were there, which is what has to
    // come back unchanged.
    save_pending_steer(
        &pool,
        id,
        &verkstead_store::PendingForm {
            target: Some(State::named("follow-up")),
            follow_up: Some("Does it count the 429s it sends?".to_owned()),
            ..verkstead_store::PendingForm::default()
        },
    )
    .await
    .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: there was no Investigating to steer into.
    sqlx::query("ALTER TABLE pending_steers DROP COLUMN investigation")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let form = pending_steer(&pool, id).await.unwrap().expect(opening).form;

        assert_eq!(
            form.investigation, None,
            "nobody could have asked for an investigation before there was one to ask for",
        );
        assert_eq!(
            form.follow_up.as_deref(),
            Some("Does it count the 429s it sends?"),
            "and what they had written is where they left it",
        );
        assert_eq!(form.target, Some(State::named("follow-up")));

        pool.close().await;
    }
}

/// A database whose pull requests carry a head branch and no base, which is what
/// every one recorded before the chain was worth reading is.
///
/// The table is written out as the Verkstead that made it declared it — one row
/// per Conversation, Repo and number, with the head written down and nothing
/// saying what it merges into — and two pull requests of one repository put in
/// it, which is the shape a stack leaves.
async fn pull_requests_before_the_base_branch(dir: &Path) -> (i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    sqlx::query("DROP TABLE pull_requests")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE pull_requests (
             event_id        INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             conversation_id INTEGER NOT NULL REFERENCES conversations(id),
             repo_id         INTEGER NOT NULL REFERENCES repos(id),
             number          INTEGER NOT NULL,
             title           TEXT NOT NULL,
             url             TEXT NOT NULL,
             head_branch     TEXT,
             UNIQUE (conversation_id, repo_id, number)
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (number, head) in [(41, "rate-limiting"), (42, "rate-limiting-2")] {
        let (event_id,): (i64,) = sqlx::query_as(
            "INSERT INTO timeline_events (conversation_id, at, kind, body)
             VALUES (?, '2026-08-01T09:14:22.000Z', 'pull-request', '')
             RETURNING id",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO pull_requests
                 (event_id, conversation_id, repo_id, number, title, url, head_branch)
             VALUES (?, ?, ?, ?, 'Rate limiting',
                     'https://github.com/tobico/verkstead/pull/' || ?, ?)",
        )
        .bind(event_id)
        .bind(id)
        .bind(repo)
        .bind(number)
        .bind(number)
        .bind(head)
        .execute(&pool)
        .await
        .unwrap();
    }

    pool.close().await;

    (id, repo)
}

/// The column arrives empty and everything the table held is still there — and a
/// repository whose rows say nothing about what sits on what reads in the order
/// it was recorded in, which is the order it always read in.
#[tokio::test]
async fn pull_requests_recorded_before_the_base_branch_keep_what_they_held() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = pull_requests_before_the_base_branch(dir.path()).await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        assert_eq!(
            pull_requests(&pool, id)
                .await
                .unwrap()
                .into_iter()
                .map(|(_, opened)| (opened.number, opened.head, opened.base))
                .collect::<Vec<_>>(),
            [
                (41, Some("rate-limiting".to_owned()), None),
                (42, Some("rate-limiting-2".to_owned()), None),
            ],
            "{opening}, and both rows are where they were with the new column empty",
        );

        assert_eq!(
            stack(&pool, id, repo)
                .await
                .unwrap()
                .into_iter()
                .map(|opened| opened.number)
                .collect::<Vec<_>>(),
            [41, 42],
            "and rows that say nothing about the chain are read as they were recorded",
        );

        pool.close().await;
    }
}

/// And a pull request recorded from here on writes its base down, beside the rows
/// that never could.
#[tokio::test]
async fn a_pull_request_recorded_after_the_column_arrives_names_its_base() {
    let dir = tempfile::tempdir().unwrap();
    let (id, repo) = pull_requests_before_the_base_branch(dir.path()).await;

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert!(
        record_another_pull_request(
            &pool,
            id,
            repo,
            &PullRequest {
                number: 43,
                title: "Rate limiting".to_owned(),
                url: "https://github.com/tobico/verkstead/pull/43".to_owned(),
                head: Some("rate-limiting-3".to_owned()),
                base: Some("rate-limiting-2".to_owned()),
                repo: None,
            },
        )
        .await
        .unwrap(),
    );

    assert_eq!(
        pull_requests(&pool, id)
            .await
            .unwrap()
            .into_iter()
            .map(|(_, opened)| (opened.number, opened.base))
            .collect::<Vec<_>>(),
        [
            (41, None),
            (42, None),
            (43, Some("rate-limiting-2".to_owned())),
        ],
    );
}

/// And a stage recorded before Verkstead wrote down *which* stage it was keeps
/// the roadmap it had, with nothing said about the stage.
///
/// The label arrives with the column, so every row this reaches was written when
/// the record held the roadmap alone — and there is nothing to recover one from:
/// the branch the stage was worked on names a stage, and reading it off there is
/// the guess the record exists to stop. So the column comes in empty, which is
/// the record saying nobody wrote a label, and the roadmap beside it is exactly
/// where it was left.
///
/// The column is taken off rather than an old database stood up, which is the
/// same state read from the other side: what a stage from before this looks like
/// is a stage whose row says the roadmap and no more.
#[tokio::test]
async fn a_stage_recorded_before_the_label_keeps_its_roadmap_and_no_stage() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    save_brief(&pool, id, "# 05. Wrap up\n").await.unwrap();

    start_stage(
        &pool,
        id,
        &State::named("implementing"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/data/worktrees/verkstead-stage"),
        Some("roadmaps/mvp/04-implementation"),
        RoadmapStage {
            roadmap: "mvp",
            label: "05",
        },
        &[],
    )
    .await
    .unwrap();

    // The column off, which is the whole of what says this database is one from
    // before: the record held which roadmap and never which stage of it.
    sqlx::query("ALTER TABLE stage_roadmaps DROP COLUMN stage")
        .execute(&pool)
        .await
        .unwrap();

    pool.close().await;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        assert_eq!(
            stage_roadmap(&pool, id).await.unwrap(),
            Some(StageOf {
                roadmap: "mvp".to_owned(),
                stage: None,
            }),
            "{opening}: the roadmap where it was left, and no stage — nothing \
             knows which one this was and the branch is not asked",
        );

        pool.close().await;
    }
}

/// The member a mirror in the database below is at home on.
const A_MEMBER: &str = "0011223344556677889900aabbccddee";

/// A database whose Profiles were numbered, which is every Verkstead before a
/// Profile was the cluster's (ADR-0028): `work` is this device's own and
/// numbered 1, and `theirs` is a mirror numbered 2 here of the Profile a member
/// numbers 5.
///
/// One Conversation names both, in every place a Profile was named: its three
/// Pairings, a signed-out stop, its pending steer and a recorded steer — and
/// its Repo remembers the mirror. Everything that holds a Profile is put back
/// in the shape it had, columns of integers, and the rest is left as today's.
async fn profiles_numbered_before_uuids(dir: &Path) -> (i64, i64) {
    let pool = open_database(&dir.join("verkstead.db")).await.unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;

    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    start_in(
        &pool,
        id,
        &State::named("grilling"),
        "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
        Path::new("/data/worktrees/verkstead-rate-limiting"),
        &[],
    )
    .await
    .unwrap();

    open_pending_steer(&pool, id).await.unwrap();

    let mut conn = pool.acquire().await.unwrap();

    for statement in [
        "DROP TABLE profile_models",
        "DROP TABLE profile_homes",
        "DROP TABLE repo_pairings",
        "DROP TABLE profiles",
        "DELETE FROM replicated_taken_up WHERE kind = 'profiles'",
        "CREATE TABLE profiles (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             name        TEXT,
             claude_dir  TEXT NOT NULL,
             config_file TEXT NOT NULL,
             model       TEXT NOT NULL,
             agent_type  TEXT NOT NULL,
             memory      INTEGER NOT NULL DEFAULT 1,
             home_device TEXT,
             home_id     INTEGER,
             home_login  INTEGER
         ) STRICT",
        "CREATE TABLE profile_models (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             position   INTEGER NOT NULL,
             model      TEXT NOT NULL,
             PRIMARY KEY (profile_id, position)
         ) STRICT",
        "CREATE TABLE profile_homes (
             profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
             home       TEXT NOT NULL
         ) STRICT",
        "CREATE TABLE repo_pairings (
             repo_id    INTEGER NOT NULL REFERENCES repos(id),
             role       TEXT NOT NULL,
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             model      TEXT NOT NULL,
             PRIMARY KEY (repo_id, role)
         ) STRICT",
        "DELETE FROM conversation_pairings",
        "ALTER TABLE conversations ADD COLUMN grilling_profile_id INTEGER REFERENCES profiles(id)",
        "ALTER TABLE conversations ADD COLUMN implementation_profile_id INTEGER \
         REFERENCES profiles(id)",
        "ALTER TABLE conversations ADD COLUMN review_profile_id INTEGER REFERENCES profiles(id)",
        "ALTER TABLE conversations DROP COLUMN stopped_signed_out",
        "ALTER TABLE conversations ADD COLUMN stopped_signed_out INTEGER",
        "ALTER TABLE pending_steers DROP COLUMN profile_id",
        "ALTER TABLE pending_steers ADD COLUMN profile_id INTEGER REFERENCES profiles(id)",
        "ALTER TABLE steers DROP COLUMN profile_id",
        "ALTER TABLE steers ADD COLUMN profile_id INTEGER",
    ] {
        // On the one connection: a column dropped on one and added on another
        // that has not caught up with the drop is refused as one it has.
        sqlx::query(statement).execute(&mut *conn).await.unwrap();
    }

    drop(conn);

    for (number, account, home) in [(1, "work", None), (2, "theirs", Some((A_MEMBER, 5)))] {
        sqlx::query(
            "INSERT INTO profiles
                 (id, name, claude_dir, config_file, model, agent_type, home_device, home_id,
                  home_login)
             VALUES (?, 'work', ?, ?, 'claude-opus-5', 'claude', ?, ?, ?)",
        )
        .bind(number)
        .bind(format!("/watched/accounts/{account}/.claude"))
        .bind(format!("/watched/accounts/{account}/.claude.json"))
        .bind(home.map(|(device, _)| device))
        .bind(home.map(|(_, id)| id))
        .bind(home.map(|_| true))
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO profile_models (profile_id, position, model)
             VALUES (?, 0, 'claude-opus-5'), (?, 1, 'claude-fable-5')",
        )
        .bind(number)
        .bind(number)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query(
        "UPDATE conversations
         SET grilling_profile_id = 1, implementation_profile_id = 2, review_profile_id = 1,
             stopped_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), stopped_by = 'verkstead',
             stopped_notice = (SELECT max(id) FROM timeline_events WHERE conversation_id = ?),
             stopped_signed_out = 1
         WHERE id = ?",
    )
    .bind(id)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    for role in ["grilling", "implementation", "review"] {
        sqlx::query(
            "INSERT INTO pairing_models (conversation_id, role, model) VALUES (?, ?, 'claude-fable-5')",
        )
        .bind(id)
        .bind(role)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query(
        "INSERT INTO repo_pairings (repo_id, role, profile_id, model)
         VALUES (?, 'grilling', 2, 'claude-opus-5')",
    )
    .bind(repo)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "UPDATE pending_steers SET profile_id = 2, model = 'claude-opus-5'
         WHERE conversation_id = ?",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO steers (event_id, conversation_id, digest, interrupt, profile_id, model)
         SELECT max(id), ?, 0, 0, 1, 'claude-opus-5' FROM timeline_events WHERE conversation_id = ?",
    )
    .bind(id)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    (repo, id)
}

/// Every Profile is named by a uuid after the switch, and everything that named
/// one by its integer names the same Profile by that uuid: a Conversation's
/// three Pairings, the Profile its signed-out stop is waiting on, its pending
/// steer, a recorded steer and the Repo's memory. This device's own keeps where
/// it was minted; a mirror keeps the device and the id it had at home, held
/// provisional and in no list until its home's record bridges it; and a second
/// open mints nothing again.
#[tokio::test]
async fn the_profiles_of_before_the_uuids_are_named_by_one_everywhere() {
    let dir = tempfile::tempdir().unwrap();
    let (repo, id) = profiles_numbered_before_uuids(dir.path()).await;

    let mut first: Option<(String, String)> = None;

    for opening in [
        "it opens, which is most of what this is about",
        "it opens again, and nothing is minted twice",
    ] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();
        stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

        let saved = profiles(&pool).await.unwrap();
        assert_eq!(
            saved.len(),
            1,
            "the provisional mirror is in no list: {opening}"
        );

        let ours = &saved[0];
        assert_eq!(ours.unbound, None, "this device's own: {opening}");

        let (theirs, home, was): (String, String, i64) =
            sqlx::query_as("SELECT id, home_device, home_id FROM profiles")
                .fetch_one(&pool)
                .await
                .unwrap();

        for id in [&ours.id, &theirs] {
            assert_eq!(id.len(), 36, "a uuid: {id}");
            assert_eq!(&id[14..15], "4", "of version four: {id}");
        }
        assert_eq!(ours.models, ["claude-opus-5", "claude-fable-5"]);
        assert_ne!(ours.id, theirs);

        assert_eq!(
            ours.minted,
            Some(Minted {
                device: THIS_DEVICE.to_owned(),
                id: 1,
            }),
            "this device's own keeps where it was minted: {opening}",
        );
        assert_eq!(
            (home.as_str(), was),
            (A_MEMBER, 5),
            "a mirror keeps where it is at home and the id it had there: {opening}",
        );

        let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
        let named = |pairing: Option<&Pairing>| {
            pairing.map(|pairing| (pairing.profile.id.clone(), pairing.model.clone()))
        };
        let model = Some("claude-fable-5".to_owned());

        assert_eq!(
            named(
                conversation
                    .pairings
                    .under(&verkstead_store::Role::grilling())
                    .as_ref()
            ),
            Some((ours.id.clone(), model.clone())),
            "the grilling Pairing: {opening}",
        );
        let (implementation,): (String,) = sqlx::query_as(
            "SELECT profile_id FROM conversation_pairings
             WHERE conversation_id = ? AND role = 'implementation'",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            implementation, theirs,
            "the implementation Pairing still names the mirror: {opening}",
        );
        assert_eq!(
            named(
                conversation
                    .pairings
                    .under(&verkstead_store::Role::review())
                    .as_ref()
            ),
            Some((ours.id.clone(), model.clone())),
            "the review Pairing: {opening}",
        );

        assert_eq!(
            stopped(&pool, id).await.unwrap().unwrap().signed_out,
            Some(ours.id.clone()),
            "the login a signed-out stop is waiting on: {opening}",
        );

        let (remembered,): (String,) =
            sqlx::query_as("SELECT profile_id FROM repo_pairings WHERE repo_id = ?")
                .bind(repo)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            remembered, theirs,
            "the Repo's memory of its last Pairing: {opening}",
        );

        assert_eq!(
            pending_steer(&pool, id)
                .await
                .unwrap()
                .unwrap()
                .form
                .pairing
                .map(|pairing| pairing.profile_id),
            Some(theirs.clone()),
            "the pending steer's picker: {opening}",
        );

        let (recorded,): (Option<String>,) =
            sqlx::query_as("SELECT profile_id FROM steers WHERE conversation_id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            recorded,
            Some(ours.id.clone()),
            "the recorded steer: {opening}"
        );

        // This device's own is a record now, its paths this device's binding,
        // and only the mirror is left a row of the old table.
        let (bound,): (String,) = sqlx::query_as(
            "SELECT json_extract(body, '$.claude_dir') FROM replicated
             WHERE kind = 'profile_bindings' AND uuid = ?",
        )
        .bind(binding_uuid(&ours.id, THIS_DEVICE))
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(bound, "/watched/accounts/work/.claude", "{opening}");

        let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM profiles WHERE id = ?")
            .bind(&ours.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(rows, 0, "taken up out of the old table: {opening}");

        let (keys,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM (
                 SELECT * FROM pragma_foreign_key_list('conversations')
                 UNION ALL SELECT * FROM pragma_foreign_key_list('pending_steers')
                 UNION ALL SELECT * FROM pragma_foreign_key_list('repo_pairings')
             ) WHERE \"table\" = 'profiles'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            keys, 0,
            "nothing names a Profile by a foreign key: {opening}"
        );

        assert_eq!(
            renumbered_profiles(&pool).await.unwrap(),
            vec![(1, ours.id.clone()), (2, theirs.clone())],
            "and which integer became which uuid, for the serve to move what is named by \
             one outside the database: {opening}",
        );

        match &first {
            None => first = Some((ours.id.clone(), theirs.clone())),
            Some(was) => assert_eq!(was, &(ours.id.clone(), theirs.clone()), "{opening}"),
        }

        pool.close().await;
    }
}

/// A database made fresh keys its Profiles by uuid and has nothing to renumber.
#[tokio::test]
async fn a_fresh_database_keys_its_profiles_by_uuid() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let declared: Option<(String,)> =
        sqlx::query_as("SELECT type FROM pragma_table_info('profiles') WHERE name = 'id'")
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(declared, Some(("TEXT".to_owned(),)));
    assert_eq!(renumbered_profiles(&pool).await.unwrap(), Vec::new());
}

/// A mirror held under the uuid its home knows the Profile by is written down
/// at the open as that Profile's record and its home's binding, both stamped at
/// the epoch and written by the home — so the home's own wins the first pull —
/// and the row is taken away. A Pairing that named it draws it as before.
#[tokio::test]
async fn a_mirror_under_its_homes_uuid_is_written_down_as_a_record() {
    let dir = tempfile::tempdir().unwrap();
    let theirs = "5a1e0c3d-7b2f-4e8a-9c6d-1f0e2d3c4b5a";

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    stamp_the_profiles(&pool, THIS_DEVICE).await.unwrap();

    sqlx::query(
        "INSERT INTO profiles
             (id, name, claude_dir, config_file, model, agent_type, memory, home_device)
         VALUES (?, 'theirs', '/home/them/.claude', '/home/them/.claude.json',
                 'claude-opus-5', 'claude', 1, ?)",
    )
    .bind(theirs)
    .bind(A_MEMBER)
    .execute(&pool)
    .await
    .unwrap();

    let repo = register_repo(&pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .unwrap()
        .id;
    let id = start_conversation(&pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    sqlx::query(
        "INSERT INTO conversation_pairings (conversation_id, role, profile_id)
         VALUES (?, 'grilling', ?)",
    )
    .bind(id)
    .bind(theirs)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO pairing_models (conversation_id, role, model)
         VALUES (?, 'grilling', 'claude-opus-5')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    pool.close().await;

    for opening in ["it opens", "it opens again, and nothing is written twice"] {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM profiles")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(rows, 0, "no mirror row is left: {opening}");

        let record = records::<Profiles>(&pool)
            .await
            .unwrap()
            .into_iter()
            .find(|record| record.uuid == theirs)
            .expect("the mirror is a record");
        assert_eq!(
            (record.updated_at, record.written_by.as_str()),
            (0, A_MEMBER),
            "stamped at the epoch, by its home: {opening}",
        );
        assert_eq!(record.fields.name.as_deref(), Some("theirs"));
        assert_eq!(record.fields.models, ["claude-opus-5"]);

        let bindings = records::<Bindings>(&pool).await.unwrap();
        assert_eq!(bindings.len(), 1, "{opening}");
        assert_eq!(bindings[0].uuid, binding_uuid(theirs, A_MEMBER));
        assert_eq!(bindings[0].updated_at, 0);
        assert_eq!(
            bindings[0].fields.claude_dir.as_deref(),
            Some("/home/them/.claude"),
            "the home's paths are its binding, and none is this device's",
        );

        let listed = load_profile(&pool, theirs).await.unwrap().unwrap();
        assert!(listed.unbound.is_some(), "not bound here: {opening}");

        assert_eq!(
            load_conversation(&pool, id)
                .await
                .unwrap()
                .unwrap()
                .pairings
                .under(&verkstead_store::Role::grilling())
                .map(|pairing| pairing.profile.id),
            Some(theirs.to_owned()),
            "the Pairing that named the mirror draws the record: {opening}",
        );

        pool.close().await;
    }
}

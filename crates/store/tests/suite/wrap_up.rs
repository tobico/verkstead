//! What wrap-up is still waiting on, how many goes the machine has had at a red
//! check, which comments it has already dispatched about — and the move to Done
//! that having settled all of it is.
//!
//! The first three are bookkeeping rather than Timeline Events, and every one of
//! them has to survive a restart — which is the whole reason they are in the
//! database at all. So what these ask is what a second reader sees: a fresh pool
//! over the same file, as a restarted server has.

use std::path::Path;

use sqlx::SqlitePool;
use verkstead_store::{
    Ask, Event, Finished, Locking, Recorded, Settlements, State, Steer, Steering, Submission,
    WAITED_ON, WaitingOn, addressed_comments, ask, batch_over, conflict_fix_attempts,
    finish_wrap_up, fix_attempts, forget_addressed_comments, forget_every_addressed_comment,
    forget_fix_attempts, give_back_conflict_fix_attempt, give_back_fix_attempt, implement_again,
    last_batch_proposal, last_proposal, load_conversation, load_response, lock_set,
    most_fix_attempts, open_database, pick_direction, pull_requests, record_addressed_comments,
    record_another_pull_request, record_conflict_fix_attempt, record_fix_attempt,
    record_pull_request, register_repo, review_over, save_brief, settle_wrap_up,
    start_conversation, start_in, steer_conversation, submit_response, timeline, unsettle_wrap_up,
    wrap_up_settled,
};

/// The number GitHub gave the Conversation's own pull request, which every
/// settlement about it names beside the Repo — see [`wrapping`].
const OWN: i64 = 41;

/// And the number the companion's has in the repository beside it, `#41` there
/// being something else entirely or nothing at all — see [`beside`].
const BESIDE: i64 = 7;
/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// A Conversation whose work is on a pull request, which is the only state any
/// of this is about.
///
/// Walked there rather than moved by hand, exactly as the wrapping tests walk
/// one: every state on the way records something, and a Conversation dropped
/// straight into Wrapping would be one nothing else in the store agrees about.
async fn wrapping(pool: &SqlitePool) -> i64 {
    let repo = register_repo(pool, Path::new("/srv/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .expect("nothing is registered at that path yet");

    let id = start_conversation(pool, repo.id, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .expect("the Repo was just registered");

    save_brief(pool, id, "# Rate limiting\n").await.unwrap();
    start_in(
        pool,
        id,
        &State::named("grilling"),
        "c0ffee",
        Path::new("/state/worktrees/rate-limiting"),
        &[],
    )
    .await
    .unwrap();
    pick_direction(pool, id, verkstead_schema::Direction::Inline)
        .await
        .unwrap();
    record_pull_request(
        pool,
        id,
        repo.id,
        &verkstead_store::PullRequest {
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

    id
}

/// The Repo a Conversation's own pull request was opened in, which is what its
/// checks settle against and what its fix sessions are counted in.
async fn own(pool: &SqlitePool, id: i64) -> i64 {
    load_conversation(pool, id)
        .await
        .unwrap()
        .expect("the Conversation is there")
        .repo
        .id
}

/// Everything one Conversation's wrap-up waits on: the review, and the checks,
/// the comments and the merge of every pull request it is on.
///
/// Read off the record rather than written out, exactly as the rule that ends a
/// wrap-up reads them — a Conversation ends on one pull request per repository it
/// was worked in, and each of them has a suite, a conversation and a base of its
/// own.
async fn waiting_on(pool: &SqlitePool, id: i64) -> Vec<WaitingOn> {
    let opened = pull_requests(pool, id).await.unwrap();

    WAITED_ON
        .into_iter()
        .chain(opened.into_iter().flat_map(|(repo, opened)| {
            let (repo_id, number) = (repo.id, opened.number);

            [
                WaitingOn::Checks { repo_id, number },
                WaitingOn::Comments { repo_id, number },
                WaitingOn::Mergeable { repo_id, number },
            ]
        }))
        .collect()
}

/// A second registered repository, checked out beside the work's own — and the
/// pull request the finish opened in it.
///
/// What a Conversation with a read-write companion it committed in ends on, and
/// the only shape any of the per-pull-request bookkeeping is visible in: one
/// repository is one suite, and two are two.
async fn beside(pool: &SqlitePool, id: i64) -> i64 {
    let repo = register_repo(pool, Path::new("/srv/askance"), "askance", "main")
        .await
        .unwrap()
        .expect("nothing is registered at that path yet");

    record_another_pull_request(
        pool,
        id,
        repo.id,
        &verkstead_store::PullRequest {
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

    repo.id
}

/// The numbers of the chain above the Conversation's own pull request, in the
/// one repository — which is what a **stack** is: branches each based on the one
/// below, all in the same place.
const ABOVE: [i64; 2] = [42, 43];

/// Record that chain, so the Conversation is on three pull requests of one Repo.
///
/// The other shape the per-pull-request bookkeeping is visible in, and the one
/// the Repo alone cannot tell apart: three suites, three conversations and three
/// bases to merge into, with nothing but the number between them.
async fn stacked(pool: &SqlitePool, id: i64, repo_id: i64) {
    for number in ABOVE {
        record_another_pull_request(
            pool,
            id,
            repo_id,
            &verkstead_store::PullRequest {
                number,
                title: "Rate limiting".to_owned(),
                url: format!("https://github.com/tobico/verkstead/pull/{number}"),
                head: Some(format!("rate-limiting-{number}")),
                base: None,
                repo: None,
            },
        )
        .await
        .unwrap();
    }
}

/// A pool over a fresh database, plus the directory keeping it alive.
async fn fresh_pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    (dir, pool)
}

/// A wrap-up that has settled nothing, which is every wrap-up the moment its
/// pull request opens.
#[tokio::test]
async fn a_wrap_up_that_has_just_started_is_waiting_on_everything() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    assert_eq!(wrap_up_settled(&pool, id).await.unwrap(), Vec::new());
}

/// The green suite, and the same green suite on the next poll: settling is a
/// statement about how things are rather than an event, so saying it twice says
/// the same thing twice.
#[tokio::test]
async fn settling_the_checks_twice_settles_them_once() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();
    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        wrap_up_settled(&pool, id).await.unwrap(),
        vec![WaitingOn::Checks {
            repo_id: repo,
            number: OWN
        }],
    );
}

/// And the reason settling is written this way round: a commit pushed to the
/// pull request is a new run to wait on, so yesterday's green must be able to
/// stop standing.
#[tokio::test]
async fn checks_that_go_red_again_stop_being_settled() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();
    unsettle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();

    assert_eq!(wrap_up_settled(&pool, id).await.unwrap(), Vec::new());

    // And unsettling what was never settled is the ordinary case for as long as
    // a suite is running, rather than anything to refuse.
    unsettle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();
    assert_eq!(wrap_up_settled(&pool, id).await.unwrap(), Vec::new());
}

/// A review that is over is a push, so the green every pull request had goes
/// with it: what GitHub called green was the commit before whatever the review
/// landed, and a wrap-up that kept it would finish on a suite that never saw the
/// work the human accepted.
///
/// Every pull request rather than the Conversation's own, a review reading the
/// work whole and pushing into whichever worktree it fixed something in. What is
/// settled about them otherwise is left where it is: the comments the review
/// folded in are still addressed and the base has not moved.
#[tokio::test]
async fn a_review_that_is_over_puts_every_pull_requests_checks_back_to_waiting() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;
    let companion = beside(&pool, id).await;

    for settled in [
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
        WaitingOn::Checks {
            repo_id: companion,
            number: BESIDE,
        },
        WaitingOn::Comments {
            repo_id: repo,
            number: OWN,
        },
        WaitingOn::Mergeable {
            repo_id: repo,
            number: OWN,
        },
    ] {
        settle_wrap_up(&pool, id, settled).await.unwrap();
    }

    review_over(&pool, id).await.unwrap();

    let mut settled = wrap_up_settled(&pool, id).await.unwrap();
    settled.sort_by_key(|one| format!("{one:?}"));

    assert_eq!(
        settled,
        vec![
            WaitingOn::Comments {
                repo_id: repo,
                number: OWN
            },
            WaitingOn::Mergeable {
                repo_id: repo,
                number: OWN
            },
            WaitingOn::Review,
        ],
        "the review settled and both suites went back to being waited on",
    );

    // And the checks settle again as soon as a poll has read the run the push
    // started, which is the ordinary way round: this took nothing away that a
    // green cannot earn back.
    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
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
                number: OWN
            }),
    );
}

/// And a batch session that is over takes the same green with it, for the same
/// reason: what it landed on the human's say-so is pushed as it ends, so every
/// suite standing green at that moment is green about the commit before it.
///
/// The review's settle is what carries that act for a review — see above. A
/// batch has no settle of its own to be carried by: what settles it is the
/// comments watcher noticing on its next poll that nothing is left unaddressed,
/// which is another writer entirely. So the unsettle is the whole act, and it
/// lands before that poll can.
///
/// What is settled about them otherwise is left exactly where it is. The review
/// is still over, the base has not moved, and the comments this batch answered
/// are the watcher's to settle rather than this function's to guess at.
#[tokio::test]
async fn a_batch_session_that_is_over_puts_every_pull_requests_checks_back_to_waiting() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;
    let companion = beside(&pool, id).await;

    for settled in [
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
        WaitingOn::Checks {
            repo_id: companion,
            number: BESIDE,
        },
        WaitingOn::Comments {
            repo_id: repo,
            number: OWN,
        },
        WaitingOn::Mergeable {
            repo_id: repo,
            number: OWN,
        },
        WaitingOn::Review,
    ] {
        settle_wrap_up(&pool, id, settled).await.unwrap();
    }

    batch_over(&pool, id).await.unwrap();

    let mut settled = wrap_up_settled(&pool, id).await.unwrap();
    settled.sort_by_key(|one| format!("{one:?}"));

    assert_eq!(
        settled,
        vec![
            WaitingOn::Comments {
                repo_id: repo,
                number: OWN
            },
            WaitingOn::Mergeable {
                repo_id: repo,
                number: OWN
            },
            WaitingOn::Review,
        ],
        "both suites went back to being waited on, and nothing else moved",
    );

    // And they settle again as soon as a poll has read the run the push started,
    // which is the ordinary way round: this took nothing away that a green
    // cannot earn back.
    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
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
                number: OWN
            }),
    );
}

/// A batch session on a Conversation whose pull requests were never found puts
/// nothing back to waiting and refuses nothing: there is no suite to be green
/// about, and an end that failed over it would stop a run for having nothing to
/// do.
#[tokio::test]
async fn a_batch_session_on_a_conversation_with_no_pull_request_settles_nothing_and_refuses_nothing()
 {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    batch_over(&pool, id).await.unwrap();

    assert!(wrap_up_settled(&pool, id).await.unwrap().is_empty());
}

/// The count is per check rather than per Conversation: a suite where one job
/// fails and is fixed and then a different one fails has not spent its attempts.
#[tokio::test]
async fn fix_attempts_are_counted_against_the_check_rather_than_the_conversation() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;

    assert_eq!(
        fix_attempts(&pool, id, repo, OWN, "Rust", None)
            .await
            .unwrap(),
        0,
        "nothing has been tried about a check that has only just gone red",
    );

    assert_eq!(
        record_fix_attempt(&pool, id, repo, OWN, "Rust", None)
            .await
            .unwrap(),
        1,
    );
    assert_eq!(
        record_fix_attempt(&pool, id, repo, OWN, "Rust", None)
            .await
            .unwrap(),
        2,
    );

    assert_eq!(
        fix_attempts(&pool, id, repo, OWN, "Rust", None)
            .await
            .unwrap(),
        2
    );
    assert_eq!(
        fix_attempts(&pool, id, repo, OWN, "Viewer", None)
            .await
            .unwrap(),
        0,
        "and the job beside it has spent nothing",
    );
}

/// What is counted is the sessions in a row that pushed nothing, so a branch that
/// has moved since the last of them starts the count again. A head nobody could
/// read concludes nothing, and the count stands.
#[tokio::test]
async fn fix_attempts_start_again_once_the_branch_has_moved() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let repo = own(&pool, id).await;

    for (head, counted) in [
        (Some("aaa"), 1),
        (Some("aaa"), 2),
        (None, 3),
        (Some("bbb"), 1),
        (Some("bbb"), 2),
    ] {
        assert_eq!(
            record_fix_attempt(&pool, id, repo, OWN, "Rust", head)
                .await
                .unwrap(),
            counted,
            "counted at {head:?}",
        );
    }

    for (head, spent) in [(Some("bbb"), 2), (None, 2), (Some("ccc"), 0)] {
        assert_eq!(
            fix_attempts(&pool, id, repo, OWN, "Rust", head)
                .await
                .unwrap(),
            spent,
            "read at {head:?}",
        );
        assert_eq!(
            most_fix_attempts(&pool, id, repo, OWN, head).await.unwrap(),
            spent,
            "and the most of them at {head:?}",
        );
    }
}

/// A go given back is one the check has in hand again, and there is never less
/// than nothing spent.
#[tokio::test]
async fn a_go_given_back_is_not_counted() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let repo = own(&pool, id).await;

    record_fix_attempt(&pool, id, repo, OWN, "Rust", None)
        .await
        .unwrap();
    record_conflict_fix_attempt(&pool, id, repo).await.unwrap();

    for _ in 0..2 {
        give_back_fix_attempt(&pool, id, repo, OWN, "Rust")
            .await
            .unwrap();
        give_back_conflict_fix_attempt(&pool, id, repo)
            .await
            .unwrap();

        assert_eq!(
            fix_attempts(&pool, id, repo, OWN, "Rust", None)
                .await
                .unwrap(),
            0,
        );
        assert_eq!(conflict_fix_attempts(&pool, id, repo).await.unwrap(), 0);
    }
}

/// And per pull request beside that: the same check name red on two of a
/// Conversation's pull requests is two different failures, and one spending the
/// other's attempts would stop a run that still had somewhere to go.
#[tokio::test]
async fn fix_attempts_are_counted_against_the_pull_request_the_check_is_red_on() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let own = own(&pool, id).await;
    let beside = beside(&pool, id).await;

    assert_eq!(
        record_fix_attempt(&pool, id, own, OWN, "Rust", None)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        record_fix_attempt(&pool, id, own, OWN, "Rust", None)
            .await
            .unwrap(),
        2
    );

    assert_eq!(
        fix_attempts(&pool, id, beside, BESIDE, "Rust", None)
            .await
            .unwrap(),
        0,
        "the companion's own `Rust` has had nothing tried about it",
    );

    assert_eq!(
        record_fix_attempt(&pool, id, beside, BESIDE, "Rust", None)
            .await
            .unwrap(),
        1,
        "and it counts from the first of its own two",
    );
    assert_eq!(
        fix_attempts(&pool, id, own, OWN, "Rust", None)
            .await
            .unwrap(),
        2,
        "while what the other pull request has spent is left where it was",
    );
}

/// The whole reason the count is in the database: a server that came back up
/// having forgotten would dispatch fix sessions at the same check for ever,
/// which is exactly what *two attempts, then ask the human* exists to prevent.
#[tokio::test]
async fn what_a_check_has_already_been_given_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("verkstead.db");

    let id = {
        let pool = open_database(&database).await.unwrap();
        let id = wrapping(&pool).await;

        let repo = own(&pool, id).await;

        record_fix_attempt(&pool, id, repo, OWN, "Rust", None)
            .await
            .unwrap();
        settle_wrap_up(
            &pool,
            id,
            WaitingOn::Checks {
                repo_id: repo,
                number: OWN,
            },
        )
        .await
        .unwrap();

        pool.close().await;
        id
    };

    let restarted = open_database(&database).await.unwrap();
    let repo = own(&restarted, id).await;

    assert_eq!(
        fix_attempts(&restarted, id, repo, OWN, "Rust", None)
            .await
            .unwrap(),
        1,
    );
    assert_eq!(
        wrap_up_settled(&restarted, id).await.unwrap(),
        vec![WaitingOn::Checks {
            repo_id: repo,
            number: OWN
        }],
    );
}

/// What Resume does. The human has read the Notice of what stopped and asked
/// for another go, and a count left standing would be a watcher that stopped all
/// over again on its next poll without dispatching anything.
#[tokio::test]
async fn resuming_gives_every_check_its_attempts_back() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let own = own(&pool, id).await;
    let beside = beside(&pool, id).await;

    record_fix_attempt(&pool, id, own, OWN, "Rust", None)
        .await
        .unwrap();
    record_fix_attempt(&pool, id, own, OWN, "Rust", None)
        .await
        .unwrap();
    record_fix_attempt(&pool, id, own, OWN, "Viewer", None)
        .await
        .unwrap();
    record_fix_attempt(&pool, id, beside, BESIDE, "Rust", None)
        .await
        .unwrap();

    forget_fix_attempts(&pool, id).await.unwrap();

    assert_eq!(
        fix_attempts(&pool, id, own, OWN, "Rust", None)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        fix_attempts(&pool, id, own, OWN, "Viewer", None)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        fix_attempts(&pool, id, beside, BESIDE, "Rust", None)
            .await
            .unwrap(),
        0,
        "every pull request's, the press being one about the whole run",
    );
}

/// Which comments have already had a session dispatched about them, and the
/// whole reason it is in the database: a server that came back up having
/// forgotten would dispatch a session about feedback that was addressed
/// yesterday.
#[tokio::test]
async fn which_comments_have_been_dispatched_for_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("verkstead.db");

    let id = {
        let pool = open_database(&database).await.unwrap();
        let id = wrapping(&pool).await;

        assert_eq!(
            addressed_comments(&pool, id, own(&pool, id).await)
                .await
                .unwrap(),
            Vec::<String>::new(),
            "nothing has been dispatched for on a pull request nobody has said anything on",
        );

        // One batch, one write: three replies in a minute are one point being
        // made, and one session is dispatched about all of them.
        record_addressed_comments(
            &pool,
            id,
            own(&pool, id).await,
            &["IC_1".to_owned(), "IC_2".to_owned()],
        )
        .await
        .unwrap();

        pool.close().await;
        id
    };

    let restarted = open_database(&database).await.unwrap();
    let own = own(&restarted, id).await;
    let mut already = addressed_comments(&restarted, id, own).await.unwrap();
    already.sort();

    assert_eq!(already, vec!["IC_1".to_owned(), "IC_2".to_owned()]);

    // And a batch that overlaps one already written down is the same comments
    // rather than a refusal: the poll that dispatched for `IC_2` may have been a
    // server that then restarted, and what matters is that it is written once.
    record_addressed_comments(&restarted, id, own, &["IC_2".to_owned(), "IC_3".to_owned()])
        .await
        .unwrap();

    let mut already = addressed_comments(&restarted, id, own).await.unwrap();
    already.sort();

    assert_eq!(
        already,
        vec!["IC_1".to_owned(), "IC_2".to_owned(), "IC_3".to_owned()],
    );
}

/// And which pull request each of them was left on is part of what is written
/// down, so that one going quiet says nothing about the other.
///
/// The same comment id on two pull requests could not happen — GitHub hands them
/// out across the whole of it — so what this is about is the reading rather than
/// the writing: a watcher asks *which of the comments I have just read have
/// already been dispatched for*, and it has just read one pull request's.
#[tokio::test]
async fn which_comments_have_been_dispatched_for_is_asked_of_one_pull_request() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let own = own(&pool, id).await;
    let beside = beside(&pool, id).await;

    record_addressed_comments(&pool, id, own, &["IC_1".to_owned()])
        .await
        .unwrap();

    assert_eq!(
        addressed_comments(&pool, id, own).await.unwrap(),
        vec!["IC_1".to_owned()],
    );
    assert_eq!(
        addressed_comments(&pool, id, beside).await.unwrap(),
        Vec::<String>::new(),
        "the companion's pull request has had nothing dispatched about it",
    );

    // And forgetting one pull request's batch leaves the other's alone.
    record_addressed_comments(&pool, id, beside, &["IC_2".to_owned()])
        .await
        .unwrap();

    forget_addressed_comments(&pool, id, own, &["IC_1".to_owned()])
        .await
        .unwrap();

    assert_eq!(
        addressed_comments(&pool, id, own).await.unwrap(),
        Vec::<String>::new(),
    );
    assert_eq!(
        addressed_comments(&pool, id, beside).await.unwrap(),
        vec!["IC_2".to_owned()],
        "a batch nobody answered on one pull request is not the other's to read again",
    );

    // Where nobody can say which pull request the gone session was answering,
    // every one of them is read again.
    forget_every_addressed_comment(&pool, id).await.unwrap();

    assert_eq!(
        addressed_comments(&pool, id, beside).await.unwrap(),
        Vec::<String>::new(),
    );
}

/// The rule that ends a wrap-up: the checks green, the review answered, nothing
/// said left unaddressed and the pull request merging, all four together.
///
/// Verkstead decides it itself and records the move like every other — there is
/// nobody at the workbench to press anything, which is the whole of what running
/// unattended means.
#[tokio::test]
async fn a_wrap_up_with_everything_settled_is_done_and_the_move_is_on_the_timeline() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    for waiting_on in waiting_on(&pool, id).await {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::Done
    );

    let conversation = load_conversation(&pool, id).await.unwrap().unwrap();
    assert_eq!(conversation.state, State::done());

    let timeline = timeline(&pool, id).await.unwrap();

    assert_eq!(
        timeline.iter().rev().find_map(|event| match &event.event {
            Event::Moved(state) => Some(state.clone()),
            _ => None,
        }),
        Some(State::done()),
        "the move is the last thing to have happened, on the record like every other",
    );

    // Nothing waited on the pull request being merged: the PR this walked through
    // is open, nothing here ever asked whether it was not, and the Conversation
    // is finished all the same. Done means Verkstead has finished with the work,
    // not that it is on `main`.

    // And a second watcher asking finds the move already made rather than making
    // it twice.
    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::NotWrapping,
    );
}

/// A second round wraps up from nothing. The round before it settled everything
/// it waited on and addressed whatever was said on the pull request; a round
/// that inherited the first would be over the moment it reached Wrapping.
///
/// The comments are what it keeps, and deliberately: a comment somebody wrote and
/// a session answered stays answered, where every check and every review belongs
/// to the round that ran them.
#[tokio::test]
async fn a_second_round_forgets_what_the_round_before_it_settled() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    for waiting_on in waiting_on(&pool, id).await {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }
    record_fix_attempt(&pool, id, own(&pool, id).await, OWN, "build", None)
        .await
        .unwrap();
    record_addressed_comments(&pool, id, own(&pool, id).await, &["IC_1".to_owned()])
        .await
        .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::Done
    );

    assert_eq!(
        steer_conversation(
            &pool,
            id,
            Steer {
                target: State::named("grilling"),
                // The state running the Interview, so this steer opens a
                // round — as `steering::submit` reads it off the manifest.
                opens_a_round: true,
                wraps_up: false,
                pairings: &[],
                brief: Some("# Rate limiting, per account\n"),
                instruction: None,
                direction: None,
                worktree: Some(Path::new("/state/worktrees/rate-limiting")),
                base: None,
                companions: &[],
                opened: &[],
                checkouts: &[],
                said: None,
                recorded: Recorded::default(),
                scratch: &[],
            },
        )
        .await
        .unwrap(),
        Steering::Steered
    );

    assert_eq!(
        wrap_up_settled(&pool, id).await.unwrap(),
        Vec::new(),
        "the new round waits on all of it again"
    );
    assert_eq!(
        fix_attempts(&pool, id, own(&pool, id).await, OWN, "build", None)
            .await
            .unwrap(),
        0,
        "and its checks start from no attempts spent"
    );
    assert_eq!(
        addressed_comments(&pool, id, own(&pool, id).await)
            .await
            .unwrap(),
        vec!["IC_1".to_owned()],
        "but a comment already answered stays answered"
    );
}
/// Any one of the four missing keeps it in Wrapping — each of them in turn,
/// because a rule that held for three of the four would be a wrap-up that
/// finished with work outstanding.
#[tokio::test]
async fn missing_any_one_of_the_four_keeps_the_conversation_wrapping() {
    // Every one of them in turn, which on a Conversation with a companion is
    // seven: the review, and a suite, a conversation and a merge per pull
    // request.
    let (_dir, counting) = fresh_pool().await;
    let counted = wrapping(&counting).await;
    beside(&counting, counted).await;

    for missing in waiting_on(&counting, counted).await {
        let (_dir, pool) = fresh_pool().await;
        let id = wrapping(&pool).await;
        beside(&pool, id).await;

        // The Repos are registered in the same order in every one of these
        // databases, so what is missing here is the same thing it named there.
        for waiting_on in waiting_on(&pool, id)
            .await
            .into_iter()
            .filter(|one| *one != missing)
        {
            settle_wrap_up(&pool, id, waiting_on).await.unwrap();
        }

        assert_eq!(
            finish_wrap_up(&pool, id, &State::named("wrapping"))
                .await
                .unwrap(),
            Finished::StillWaiting,
            "{missing:?} is outstanding, so the wrap-up is not over",
        );

        assert_eq!(
            load_conversation(&pool, id).await.unwrap().unwrap().state,
            State::named("wrapping"),
        );

        // And settling the last of them is what finishes it.
        settle_wrap_up(&pool, id, missing).await.unwrap();
        assert_eq!(
            finish_wrap_up(&pool, id, &State::named("wrapping"))
                .await
                .unwrap(),
            Finished::Done
        );
    }
}

/// A companion's pull request found after the Conversation's own went green is
/// one more suite, one more conversation and one more merge to wait on, and the
/// wrap-up waits.
///
/// The order this actually happens in: the finish opens both, Verkstead records
/// its own and moves the Conversation, and the companion's is discovered a poll
/// later. A rule written out as *four things* would have finished the wrap-up in
/// between and left the second pull request red on a Conversation that was
/// already Done.
#[tokio::test]
async fn a_companions_pull_request_is_one_more_thing_to_wait_on() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    for waiting_on in waiting_on(&pool, id).await {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    let beside = beside(&pool, id).await;

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
        "the companion's checks are nobody's idea of green yet",
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: beside,
            number: BESIDE,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
        "and nobody has read what was said on it either",
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Comments {
            repo_id: beside,
            number: BESIDE,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
        "and nothing has said GitHub can merge it",
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Mergeable {
            repo_id: beside,
            number: BESIDE,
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
}

/// And a stack is three more of them in the one repository: three suites, three
/// conversations and three merges, with only the number between them.
///
/// Which is the whole of what this slice is for. A wrap-up over a stack that
/// settled *the* checks of *that repository* would be one where the top of the
/// chain going green stood for the bottom of it — so Done waits until every
/// number has settled everything about itself, and one red check anywhere holds
/// the lot.
#[tokio::test]
async fn every_pull_request_of_a_stack_is_waited_on_in_its_own_right() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let repo_id = own(&pool, id).await;

    stacked(&pool, id, repo_id).await;

    assert_eq!(
        waiting_on(&pool, id).await.len(),
        1 + 3 * 3,
        "the review, and the three things each of the three pull requests is \
         waited on for",
    );

    // Everything but the checks of the one at the bottom, which is the red suite
    // the human would go and look at.
    for waiting_on in waiting_on(&pool, id).await {
        if waiting_on
            == (WaitingOn::Checks {
                repo_id,
                number: OWN,
            })
        {
            continue;
        }

        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
        "one red check anywhere in the stack is a wrap-up still going",
    );

    // And each of the three separately, which is what says the rule reads every
    // number rather than any one of them: the suite that was red goes green, and
    // then each of the others is taken away in turn.
    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id,
            number: OWN,
        },
    )
    .await
    .unwrap();

    for number in ABOVE {
        unsettle_wrap_up(&pool, id, WaitingOn::Mergeable { repo_id, number })
            .await
            .unwrap();

        assert_eq!(
            finish_wrap_up(&pool, id, &State::named("wrapping"))
                .await
                .unwrap(),
            Finished::StillWaiting,
            "pull request #{number} of the stack conflicts, so nothing can land \
             what is above it",
        );

        settle_wrap_up(&pool, id, WaitingOn::Mergeable { repo_id, number })
            .await
            .unwrap();
    }

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::Done,
        "every one of the three is green and merges, which is the whole of it",
    );
}

/// And the goes a red check has are the pull request's own, wherever it is red:
/// the same check name on two of a stack's branches is two different failures,
/// and one spending the other's would stop a run that still had somewhere to go.
///
/// The Repo cannot tell them apart, which is why the count moved onto the number.
#[tokio::test]
async fn one_check_name_red_across_a_stack_has_two_goes_on_each_pull_request() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let repo_id = own(&pool, id).await;

    stacked(&pool, id, repo_id).await;

    let above = ABOVE[0];

    assert_eq!(
        record_fix_attempt(&pool, id, repo_id, OWN, "Rust", None)
            .await
            .unwrap(),
        1,
    );
    assert_eq!(
        record_fix_attempt(&pool, id, repo_id, OWN, "Rust", None)
            .await
            .unwrap(),
        2,
        "the bottom of the stack has had both of its goes at `Rust`",
    );

    assert_eq!(
        fix_attempts(&pool, id, repo_id, above, "Rust", None)
            .await
            .unwrap(),
        0,
        "and `Rust` on the branch above it has had nothing tried about it",
    );
    assert_eq!(
        record_fix_attempt(&pool, id, repo_id, above, "Rust", None)
            .await
            .unwrap(),
        1,
        "so it counts from the first of its own two",
    );

    assert_eq!(
        most_fix_attempts(&pool, id, repo_id, OWN, None)
            .await
            .unwrap(),
        2,
        "what the bottom has spent is where it was left",
    );
    assert_eq!(
        most_fix_attempts(&pool, id, repo_id, above, None)
            .await
            .unwrap(),
        1,
        "and the one above it has a go still coming, which is what keeps the run \
         from being stopped over it",
    );
}

/// A pull request GitHub cannot merge keeps the wrap-up where it is, however
/// green everything else about it is — and the wrap-up finishes the moment the
/// conflict is resolved.
///
/// The whole point of the fourth settlement: a Conversation carried to Done over
/// a conflicted pull request would be work Verkstead had called finished and
/// nobody could land. Which is also what closes the race the settle fact exists
/// for — a base moving under the branch just as the last suite goes green.
#[tokio::test]
async fn a_pull_request_that_conflicts_keeps_the_wrap_up_going() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;
    let repo = own(&pool, id).await;

    for waiting_on in waiting_on(&pool, id).await {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    unsettle_wrap_up(
        &pool,
        id,
        WaitingOn::Mergeable {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
        "nothing can land a conflicted pull request, so the work is not finished with",
    );
    assert_eq!(
        load_conversation(&pool, id).await.unwrap().unwrap().state,
        State::named("wrapping"),
    );

    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Mergeable {
            repo_id: repo,
            number: OWN,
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
}

/// A wrap-up that settled everything and then had one of them come undone — a
/// commit landing on the pull request is a new run to wait on — is a wrap-up
/// still going.
#[tokio::test]
async fn checks_that_stop_being_settled_leave_a_finished_wrap_up_unfinishable() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    for waiting_on in waiting_on(&pool, id).await {
        settle_wrap_up(&pool, id, waiting_on).await.unwrap();
    }

    unsettle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: own(&pool, id).await,
            number: OWN,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        finish_wrap_up(&pool, id, &State::named("wrapping"))
            .await
            .unwrap(),
        Finished::StillWaiting,
    );
}

/// The review's Set as the reviewing skill writes one: a Question per finding,
/// each offering a way to fix it beside leaving it alone.
fn reviewing() -> verkstead_schema::QuestionSet {
    verkstead_schema::QuestionSet::from_yaml(
        r#"
title: Review of the rate limiter branch
questions:
  - label: Q1
    text: The window counter is never reset between windows.
    options:
      - n: 1
        text: Fix it
        recommended: true
      - n: 2
        text: Leave it
  - label: Q2
    text: Two clocks now, and the tests pin both.
    options:
      - n: 1
        text: Fix it
      - n: 2
        text: Leave it
        recommended: true
"#,
    )
    .unwrap()
}

/// Answering the review moves nothing at all.
///
/// The session that raised the findings is still running, waiting on exactly
/// this Response: it fixes what was accepted and pushes, and its ending cleanly
/// is what settles the review. A store that settled it here would call the
/// review over at the moment the decisions were made rather than the moment they
/// were carried out.
///
/// What the Answers *are* is kept beside the Questions they answer, which is
/// what the human reads back and what the exchange is drawn from. Nothing here
/// acts on them: the session that asked is the one thing that reads a pick.
#[tokio::test]
async fn answering_the_review_settles_nothing_and_leaves_the_answers_on_the_set() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let asked = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .expect("the Conversation is there to ask from");

    let taken = submit_response(
        &pool,
        &Settlements::new(8),
        asked.id,
        &verkstead_schema::Response::from_yaml(
            "answers:\n  \
             - label: Q1\n    selected: 1\n    free_text: Keep the signature.\n  \
             - label: Q2\n    selected: 2\n",
        )
        .unwrap(),
    )
    .await
    .unwrap();

    let Submission::Accepted(_) = taken else {
        panic!("the Response resolves the Set, so it should be taken: {taken:?}");
    };

    assert!(
        !wrap_up_settled(&pool, id)
            .await
            .unwrap()
            .contains(&WaitingOn::Review),
        "the review is still what wrap-up is waiting on: its session has the answers \
         and the fixing to do",
    );

    // And what they said is on the Set where the human can read it back: the
    // exchange the page draws, and the record of a decision that was made. What
    // it is not is anything Verkstead acts on — the session that asked is the one
    // thing that reads these picks, and it has them.
    let answered = load_response(&pool, asked.id)
        .await
        .unwrap()
        .expect("the Response was just stored")
        .response;

    assert_eq!(
        answered.answers[0].free_text.as_deref(),
        Some("Keep the signature."),
        "what they said beside their Answer is kept as they wrote it",
    );
}

/// Which Set the review is on is read off the Sets themselves, so that nothing
/// has to be written down twice — and it is whatever this wrap last asked,
/// because nothing marks a review's Set as one.
///
/// Which is the point of it: a review's Set is an ordinary Set, and what says
/// there is one asking is a Set of this wrap's standing on the Timeline. One
/// Worktree holds one agent and nothing advances past a stop, so the newest is
/// the one the session that is running put up.
#[tokio::test]
async fn the_review_is_whatever_set_this_wrap_last_asked() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        None,
        "a wrap-up nobody has asked anything on has no review to find",
    );

    let first = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(last_proposal(&pool, id).await.unwrap(), Some(first.id));

    let asked_since = ask(&pool, id, &answering_the_comments(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(asked_since.id),
        "and anything asked since is what is standing now",
    );
}

/// A proposal closed unanswered is one nothing is left to act on, so it stops
/// counting as this wrap's review.
///
/// Which is what lets a review be run again after the session that asked has
/// gone: Verkstead closes the Set nobody is behind, and the branch is read afresh
/// by a session whose findings are then the review's. A closed Set left counting
/// would make that second reading a review nothing recognised — and the first,
/// which nobody will ever answer, the one every later question was asked of.
#[tokio::test]
async fn a_proposal_closed_unanswered_stops_being_the_review() {
    let (_dir, pool) = fresh_pool().await;
    let settlements = Settlements::new(8);
    let id = wrapping(&pool).await;

    let abandoned = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(last_proposal(&pool, id).await.unwrap(), Some(abandoned.id));

    assert!(
        matches!(
            lock_set(&pool, &settlements, abandoned.id).await.unwrap(),
            Locking::Locked(_),
        ),
        "the Set nobody is behind is closed unanswered",
    );

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        None,
        "so this wrap reads as one nobody has reviewed, and as one nothing has been \
         proposed about",
    );

    let read_again = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(read_again.id),
        "and what the session that read the branch again asks is the review's",
    );
}

/// A Deferred Ask is nobody's proposal, however long it stands unanswered.
///
/// The one thing "every Set this wrap asked" must not swallow. A Deferred Ask
/// idles nobody — the session that sent one carried straight on, and its Answers
/// reach a later session by design — so it is unanswered for as long as the
/// human likes with nothing owed on it. Counting one would have a wrap-up stop
/// over a question that was working exactly as it was meant to, and close it on
/// the human's behalf as it went.
#[tokio::test]
async fn a_deferred_ask_is_no_proposal_of_the_wraps() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let deferred = ask(&pool, id, &reviewing(), Ask::Deferred)
        .await
        .unwrap()
        .expect("the Conversation is there to ask from");

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        None,
        "a wrap-up whose only ask idles nobody has nothing standing on it",
    );

    let blocking = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(blocking.id),
        "and the Blocking Set beside it is the proposal, whichever was asked last",
    );

    settle_wrap_up(&pool, id, WaitingOn::Review).await.unwrap();

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let after = ask(&pool, id, &reviewing(), Ask::Deferred)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        None,
        "and one deferred after the review settled is no batch's proposal either",
    );
    assert_ne!(
        deferred.id, after.id,
        "the two Deferred Asks are different Sets, neither of them counted",
    );
}

/// A store-and-nudge ask is a proposal like any other, stored though it is.
///
/// The line the reading above draws is *who is idling on it* rather than *was it
/// waited on*: the session that sent one has ended its turn and is waiting for
/// the nudge, so a review settled over the top of one would be settled over a
/// question its own session is still standing behind.
#[tokio::test]
async fn a_store_and_nudge_ask_is_a_proposal_of_the_wraps() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let stored = ask(&pool, id, &reviewing(), Ask::StoreAndNudge)
        .await
        .unwrap()
        .expect("the Conversation is there to ask from");

    assert!(
        stored.stored,
        "the reply says there is nothing to wait on, which is what the CLI reads",
    );
    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(stored.id),
        "and the wrap-up counts it, because a session is idling on it",
    );

    settle_wrap_up(&pool, id, WaitingOn::Review).await.unwrap();

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let batch = ask(&pool, id, &answering_the_comments(), Ask::StoreAndNudge)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        Some(batch.id),
        "and one asked after the review settled is the batch's proposal",
    );
}

/// The Set a batch session asked with, which is the review's shape about what
/// somebody said rather than about the branch.
fn answering_the_comments() -> verkstead_schema::QuestionSet {
    verkstead_schema::QuestionSet::from_yaml(
        r#"
title: What was said on the rate limiter's pull request
questions:
  - label: Q1
    text: You said the reset is the wrong way round. It is.
    options:
      - n: 1
        text: Do it
        recommended: true
      - n: 2
        text: Leave it
"#,
    )
    .unwrap()
}

/// A batch's own proposal is told from the review's by the review's settle, and
/// by nothing on the Set itself.
///
/// Two proposals stand on a wrap-up that has been commented on: the review's,
/// which settled first, and the batch's, which is only ever asked afterwards.
/// Which is which is the question this decides — and nothing about a Set says
/// it, so the moment the review settled is the line: put up before it and the
/// Set is the review's own, after it and it is a batch's.
#[tokio::test]
async fn a_batchs_own_proposal_is_told_from_the_reviews_by_the_reviews_settle() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        None,
        "a wrap-up nobody has proposed anything on has no proposal to find",
    );
    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        None,
        "and none of it is a batch's",
    );

    let reviewed = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        None,
        "a review still running is no batch's proposal: nothing is dispatched about \
         what was said until it is over",
    );

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    settle_wrap_up(&pool, id, WaitingOn::Review).await.unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(reviewed.id),
        "the review's is the newest proposal on the Timeline until a batch asks",
    );
    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        None,
        "and it is still not a batch's, however it reads",
    );

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    let batch = ask(&pool, id, &answering_the_comments(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(batch.id),
        "what a batch asks after the settle is the newest proposal",
    );
    assert_eq!(
        last_batch_proposal(&pool, id).await.unwrap(),
        Some(batch.id),
        "and it is the batch's own",
    );
}

/// A batch nobody answered is one the comments are forgotten for, so that the
/// session a retry starts is about the same words rather than about nothing.
#[tokio::test]
async fn comments_forgotten_are_dispatched_for_again() {
    let (dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let own = own(&pool, id).await;

    record_addressed_comments(&pool, id, own, &["IC_1".to_owned(), "IC_2".to_owned()])
        .await
        .unwrap();

    forget_addressed_comments(&pool, id, own, &["IC_1".to_owned(), "IC_2".to_owned()])
        .await
        .unwrap();

    pool.close().await;

    // A second reader over the same file, as a restarted server has: forgetting
    // is a fact about the database rather than about the process.
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    assert_eq!(
        addressed_comments(&pool, id, own).await.unwrap(),
        Vec::<String>::new(),
        "nothing has been dispatched about, so the next poll dispatches again",
    );
}

/// *Settled once and stays settled* is a rule about one wrap. A review that
/// split its findings out into a backlog sends the work back to be built, and
/// what comes back is a branch nobody has read — so leaving Wrapping takes the
/// review's settle with it.
///
/// The checks it leaves alone: they are asked of GitHub on every poll, so a
/// second wrap settles them from the answers it gets rather than from what the
/// first one wrote down.
#[tokio::test]
async fn leaving_wrapping_puts_the_review_back_to_waiting_and_nothing_else() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let repo = own(&pool, id).await;

    settle_wrap_up(&pool, id, WaitingOn::Review).await.unwrap();
    settle_wrap_up(
        &pool,
        id,
        WaitingOn::Checks {
            repo_id: repo,
            number: OWN,
        },
    )
    .await
    .unwrap();

    implement_again(
        &pool,
        id,
        &State::named("wrapping"),
        &State::named("implementing"),
    )
    .await
    .unwrap();

    assert_eq!(
        wrap_up_settled(&pool, id).await.unwrap(),
        vec![WaitingOn::Checks {
            repo_id: repo,
            number: OWN
        }],
        "the review is waiting again and the checks are left where they were",
    );
}

/// And the first wrap's proposals are not the second's. The review Set it asked
/// was answered and acted on, and a second wrap that counted it would be one
/// that never reviewed anything: what it found asking was the wrap before.
#[tokio::test]
async fn the_first_wraps_review_is_not_the_second_wraps() {
    let (_dir, pool) = fresh_pool().await;
    let id = wrapping(&pool).await;

    let asked = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(last_proposal(&pool, id).await.unwrap(), Some(asked.id));

    implement_again(
        &pool,
        id,
        &State::named("wrapping"),
        &State::named("implementing"),
    )
    .await
    .unwrap();

    let repo = load_conversation(&pool, id).await.unwrap().unwrap().repo.id;

    record_pull_request(
        &pool,
        id,
        repo,
        &verkstead_store::PullRequest {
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

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        None,
        "the second wrap has been reviewed by nobody, so a review runs over the branch \
         and nothing of the first wrap's is what a batch session is measured against",
    );

    let again = ask(&pool, id, &reviewing(), Ask::Blocking)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        last_proposal(&pool, id).await.unwrap(),
        Some(again.id),
        "the second wrap's own review is the one it finds",
    );
}

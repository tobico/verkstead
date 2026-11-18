//! The session a launch on this device **carries on from**: the conversation a
//! transferred agent was having when the work moved (ADR-0020, *Transfer*).
//!
//! What is worth a test here is the part a reader could not check for itself.
//! The row is written once, by the arrival, and read once, by the launch — and
//! the reading **spends** it, which is the whole of what makes the session after
//! an arrival the one that carries a conversation on and the session after *that*
//! an ordinary session of the work. A second reader that got the same answer
//! would be a task session primed with a note about a move it had already been
//! told about.
//!
//! And what it is written *from*: the newest session on the record, with the
//! harness that ran it. The newest is what the agent was having, so a lookup that
//! answered with an older one would resume a conversation somebody had already
//! left — and the harness is what says a Conversation whose Profile was changed
//! under it has a log no other backend could read.
//!
//! What the launch then does with the answer is the server's — see its
//! `tests/suite/transfer.rs`, where a grilling really carries on across two machines.

use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::SqlitePool;
use verkstead_store::{
    Account, AgentType, Continued, Ended, Pairing, ProfileFacts, carrying_a_conversation,
    continue_on_arrival, create_profile, end_session, memory_kills_in_a_row, open_database,
    register_repo, start_capture, start_conversation, take_up_the_conversation, the_last_ending,
    the_last_session,
};

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one.
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// A pool over a fresh database, plus the directory keeping it alive.
async fn fresh_pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    (dir, pool)
}

/// A Conversation to hang sessions off.
async fn conversation(pool: &SqlitePool) -> i64 {
    let repo = register_repo(pool, Path::new("/watched/verkstead"), "verkstead", "main")
        .await
        .unwrap()
        .expect("nothing was registered at that path yet")
        .id;

    start_conversation(pool, repo, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .expect("the Repo was just registered")
}

/// A session of that Conversation, named and paired the way a launch names and
/// pairs one — which is what the lookup below reads — and ended on its own
/// account, which is what writes down how it went.
async fn ran(pool: &SqlitePool, id: i64, session: &str, agent_type: AgentType) {
    let event = killed(pool, id, session, agent_type).await;

    end_session(pool, event, Some(0), Duration::from_millis(400), true, None)
        .await
        .unwrap();
}

/// The same session, **taken away while it was running**: Verkstead ended it, so
/// nothing is written down about how it went — which is the one ending that is
/// not a session going wrong, and the absence a launch reads as the live kill.
///
/// Answers with the Event it printed into, which is what an ending is written
/// against.
async fn killed(pool: &SqlitePool, id: i64, session: &str, agent_type: AgentType) -> i64 {
    let profile = create_profile(
        pool,
        &ProfileFacts {
            name: Some(session.to_owned()),
            account: match agent_type {
                AgentType::CLAUDE => Account::claude(
                    PathBuf::from("/watched/accounts/work/.claude"),
                    PathBuf::from("/watched/accounts/work/.claude.json"),
                ),
                _ => Account::home(
                    AgentType::CODEX,
                    PathBuf::from("/watched/accounts/work/.codex"),
                ),
            },
            models: vec!["claude-opus-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .expect("nothing is called that yet");

    let pairing = Pairing {
        profile,
        model: Some("claude-opus-5".to_owned()),
    };

    start_capture(pool, id, Some(session), Some(&pairing), None)
        .await
        .unwrap()
}

/// The **newest** session is the one to carry on from, with the harness that ran
/// it — which is the conversation the agent was having when the work moved.
#[tokio::test]
async fn the_last_session_is_the_one_to_carry_on_from() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    ran(
        &pool,
        id,
        "11111111-1111-4111-8111-111111111111",
        AgentType::CLAUDE,
    )
    .await;
    ran(
        &pool,
        id,
        "22222222-2222-4222-8222-222222222222",
        AgentType::CLAUDE,
    )
    .await;

    assert_eq!(
        the_last_session(&pool, id).await.unwrap(),
        Some(Continued {
            session_id: "22222222-2222-4222-8222-222222222222".to_owned(),
            agent_type: AgentType::CLAUDE,
            widened_by: None,
            kept_here_by: None,
            cut_off: false,
            memory_killed: None,
        }),
        "the newest of them, rather than the first: an older one is a conversation \
         somebody had already left",
    );
}

/// And the harness it names is the harness that really ran it, whatever the
/// Conversation is paired with now.
#[tokio::test]
async fn the_harness_is_the_one_that_ran_that_session() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    ran(
        &pool,
        id,
        "33333333-3333-4333-8333-333333333333",
        AgentType::CODEX,
    )
    .await;

    assert_eq!(
        the_last_session(&pool, id)
            .await
            .unwrap()
            .map(|continued| continued.agent_type),
        Some(AgentType::CODEX),
    );
}

/// A Conversation whose work never started has nothing to carry on from.
#[tokio::test]
async fn a_conversation_with_no_session_has_nothing_to_carry_on_from() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(the_last_session(&pool, id).await.unwrap(), None);
}

/// **Taking the conversation up spends it**, so the session after the one that
/// carried it on is an ordinary session of the work.
#[tokio::test]
async fn taking_the_conversation_up_spends_it() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let continued = Continued {
        session_id: "44444444-4444-4444-8444-444444444444".to_owned(),
        agent_type: AgentType::CLAUDE,
        widened_by: None,
        kept_here_by: None,
        cut_off: false,
        memory_killed: None,
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "the first launch after the arrival takes it up",
    );

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        None,
        "and the launch after that has nothing to take up: what it would have \
         been primed with is a note about a move the session before it was \
         already told about",
    );
}

/// **And asking whether there is one to take up does not spend it**, which is
/// what lets the question be asked in front of the launch as well as by it.
///
/// A relaunch holds the Question Sets it would otherwise lock where a conversation
/// is standing to be carried on, and that reading comes before the launch that
/// spends the row — so a peek that spent it would be the relaunch resuming nothing
/// and locking nothing.
#[tokio::test]
async fn asking_whether_there_is_a_conversation_to_carry_on_does_not_spend_it() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert!(
        !carrying_a_conversation(&pool, id).await.unwrap(),
        "nothing has arrived on it, which is every ordinary launch",
    );

    let continued = Continued {
        session_id: "77777777-7777-4777-8777-777777777777".to_owned(),
        agent_type: AgentType::CLAUDE,
        widened_by: None,
        kept_here_by: None,
        cut_off: false,
        memory_killed: None,
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert!(
        carrying_a_conversation(&pool, id).await.unwrap(),
        "and there is one now",
    );
    assert!(
        carrying_a_conversation(&pool, id).await.unwrap(),
        "asked twice over, the looking having taken nothing",
    );

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "and the launch after the peeking is still the one that takes it up",
    );
}

/// **And a row an answer wrote names the Set that widened the sandbox**, which is
/// what parts the note it primes from a move's (ADR-0028): the agent is told the
/// sandbox changed and which Set to read the Answers of, rather than that it is
/// on another machine.
#[tokio::test]
async fn a_conversation_carried_on_for_an_answer_names_its_set() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let continued = Continued {
        session_id: "88888888-8888-4888-8888-888888888888".to_owned(),
        agent_type: AgentType::CLAUDE,
        widened_by: Some(12),
        kept_here_by: None,
        cut_off: false,
        memory_killed: None,
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "the Set comes back with the session it widened",
    );
}

/// **And a row *Keep it here* wrote names its Set**, which parts the note from
/// both of the others (ADR-0029): the agent is told the work stays where it is.
#[tokio::test]
async fn a_conversation_kept_here_names_its_set() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let continued = Continued {
        session_id: "99999999-9999-4999-8999-999999999999".to_owned(),
        agent_type: AgentType::CLAUDE,
        widened_by: None,
        kept_here_by: Some(14),
        cut_off: false,
        memory_killed: None,
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "the Set comes back with the session it kept here",
    );
}

/// **And a row a cut-off wrote says so with no Set at all**, which is what parts
/// the third occasion from the two answers: a session stopped part way through
/// its step is nobody's answer, so there is no Question Set to name — and the
/// launch that reads the record is what writes the row.
#[tokio::test]
async fn a_conversation_carried_on_after_a_cut_off_names_no_set() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let continued = Continued {
        session_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa".to_owned(),
        agent_type: AgentType::Claude,
        widened_by: None,
        kept_here_by: None,
        cut_off: true,
        memory_killed: None,
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "the cut-off comes back with the session it stopped, and no Set beside it",
    );
}

/// **And a cut-off the kernel made carries the ceiling it passed**, which is the
/// fifth occasion and the one whose note says why the session before it ended
/// (ADR-0032, amending ADR-0030).
///
/// A cut-off with a figure beside it rather than an occasion of its own in the
/// record: what the kill changes is one sentence the launch writes, so the flag
/// still says the session was stopped part way through its step and the figure
/// says what stopped it. Written here rather than read at the launch because by
/// then the newest session of the Conversation is the carried one, and its own
/// ending is unwritten.
#[tokio::test]
async fn a_conversation_carried_on_after_a_memory_kill_carries_the_ceiling() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    let continued = Continued {
        session_id: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb".to_owned(),
        agent_type: AgentType::Claude,
        widened_by: None,
        kept_here_by: None,
        cut_off: true,
        memory_killed: Some(8 * 1024 * 1024 * 1024),
    };

    continue_on_arrival(&pool, id, &continued).await.unwrap();

    assert_eq!(
        take_up_the_conversation(&pool, id).await.unwrap(),
        Some(continued),
        "the figure that was in force comes back with the session it killed, and \
         the cut-off beside it",
    );
}

/// And a Conversation nothing has arrived on has nothing to take up, which is
/// every ordinary launch.
#[tokio::test]
async fn an_ordinary_launch_has_nothing_to_take_up() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(take_up_the_conversation(&pool, id).await.unwrap(), None);
}

/// **A Conversation that comes home again carries on from the newest session it
/// had**, rather than from the one an earlier arrival wrote down.
///
/// Work moved four times has been away twice, and the conversation to pick up the
/// second time is the one the other machine was having then — two moves ago is a
/// session nothing is part way through.
#[tokio::test]
async fn coming_back_again_carries_on_from_the_newer_session() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    for session in [
        "55555555-5555-4555-8555-555555555555",
        "66666666-6666-4666-8666-666666666666",
    ] {
        continue_on_arrival(
            &pool,
            id,
            &Continued {
                session_id: session.to_owned(),
                agent_type: AgentType::CLAUDE,
                widened_by: None,
                kept_here_by: None,
                cut_off: false,
                memory_killed: None,
            },
        )
        .await
        .unwrap();
    }

    assert_eq!(
        take_up_the_conversation(&pool, id)
            .await
            .unwrap()
            .map(|continued| continued.session_id),
        Some("66666666-6666-4666-8666-666666666666".to_owned()),
    );
}

/// **How the newest session ended is what a follow-up's cut-off is read off**,
/// and the reading it is after is the absence of a row: a session Verkstead ended
/// itself — force-stopped, signed out, out of window — is one that was taken away
/// while it was running.
///
/// A follow-up's rounds are a conversation rather than a step with a commit at
/// the end of it, so there is nothing on the branch to read and nothing the state
/// alone can say. What tells a round cut off mid-sentence from one that finished
/// the turn it was having is this. See the server's `resume::mid_round`.
#[tokio::test]
async fn the_last_ending_is_the_newest_sessions_and_is_absent_for_one_verkstead_ended() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(
        the_last_ending(&pool, id).await.unwrap(),
        None,
        "a Conversation with no sessions at all has no ending to read, which is \
         asked about by nobody: the launch reads whether a session ran first",
    );

    ran(
        &pool,
        id,
        "11111111-1111-4111-8111-111111111111",
        AgentType::Claude,
    )
    .await;

    assert_eq!(
        the_last_ending(&pool, id)
            .await
            .unwrap()
            .map(|ended| ended.code),
        Some(Some(0)),
        "a session that exited on its own account wrote down how it went",
    );

    killed(
        &pool,
        id,
        "22222222-2222-4222-8222-222222222222",
        AgentType::Claude,
    )
    .await;

    assert_eq!(
        the_last_ending(&pool, id).await.unwrap(),
        None,
        "and the newest session is still the newest where nothing was written \
         down about how it ended: a session Verkstead took away while it was \
         running, which is the live kill the launch is looking for",
    );
}

/// **And a row that is there says which ending it was**: a session that fell
/// over is a cut-off like one taken away, and the clean exit is the one ending
/// of the three that finished the turn it was having.
///
/// Every way of ending badly, because what the reading turns on is the exit code
/// and two of the three ways have none: a status the agent chose, a process
/// something else killed, and a relay that could not reap one at all. See the
/// server's `resume::mid_round`, which is where the three are read.
#[tokio::test]
async fn an_ending_fell_over_unless_the_session_exited_with_nothing_wrong() {
    assert!(
        !Ended {
            code: Some(0),
            lived: Duration::from_millis(400),
            printed: true,
            memory_killed: None,
        }
        .fell_over(),
        "a session that ran its turn out and exited zero — which is not the same \
         as having done the work, an agent with nothing to do exiting zero too",
    );

    assert!(
        Ended {
            code: Some(1),
            lived: Duration::from_millis(400),
            printed: true,
            memory_killed: None,
        }
        .fell_over(),
        "a status the agent chose",
    );

    assert!(
        Ended {
            code: None,
            lived: Duration::from_millis(400),
            printed: false,
            memory_killed: None,
        }
        .fell_over(),
        "and no status at all, which is a process something else killed or a \
         relay that could not reap one: no code to read, and no account of \
         itself either",
    );
}

/// **And the row says whether the kernel killed the session for passing its
/// Memory Ceiling**, which is the one thing about an ending that an exit status
/// cannot say: a process killed for memory exits by signal with no code, and so
/// does a process killed for anything else.
///
/// All three endings here, because the fact is only worth anything if it tells
/// them apart — a clean exit, an ordinary crash with no code to read, and the
/// memory kill, which from outside the cgroup looks exactly like that crash. The
/// reading itself is the server's: see its `sandbox::ceiling::Ceiling::passed`,
/// which asks the cgroup at the reap and hands what it says to `end_session`.
#[tokio::test]
async fn an_ending_says_whether_the_session_was_killed_for_passing_its_ceiling() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    ran(
        &pool,
        id,
        "11111111-1111-4111-8111-111111111111",
        AgentType::Claude,
    )
    .await;

    assert_eq!(
        the_last_ending(&pool, id)
            .await
            .unwrap()
            .map(|ended| ended.memory_killed),
        Some(None),
        "a session that ran its turn out and exited zero was killed for nothing",
    );

    // An ordinary crash: something else killed the process, so there is no code
    // to read — and its cgroup said nothing about an OOM kill.
    let event = killed(
        &pool,
        id,
        "22222222-2222-4222-8222-222222222222",
        AgentType::Claude,
    )
    .await;

    end_session(&pool, event, None, Duration::from_secs(12), true, None)
        .await
        .unwrap();

    let ended = the_last_ending(&pool, id)
        .await
        .unwrap()
        .expect("the session wrote down how it ended");

    assert_eq!(
        ended.memory_killed, None,
        "a signal kill is not a memory kill unless the cgroup said it was",
    );
    assert!(
        ended.fell_over(),
        "which is a session that fell over all the same, the way it always was",
    );

    // And the memory kill, which has exactly that crash's exit status and is
    // told from it by the ceiling it passed.
    let event = killed(
        &pool,
        id,
        "33333333-3333-4333-8333-333333333333",
        AgentType::Claude,
    )
    .await;

    end_session(
        &pool,
        event,
        None,
        Duration::from_secs(12),
        true,
        Some(8 * 1024 * 1024 * 1024),
    )
    .await
    .unwrap();

    assert_eq!(
        the_last_ending(&pool, id)
            .await
            .unwrap()
            .map(|ended| ended.memory_killed),
        Some(Some(8 * 1024 * 1024 * 1024)),
        "the figure that was in force as well as the fact, because the sentence \
         a carried session is told names the ceiling it passed",
    );
}

/// A session of that Conversation **killed for passing its memory ceiling**:
/// ended by the kernel, so it exits by signal with no code and its row names the
/// figure it passed.
///
/// Answers with the Event it printed into, as its neighbours do.
async fn ran_out(pool: &SqlitePool, id: i64, session: &str) -> i64 {
    let event = killed(pool, id, session, AgentType::Claude).await;

    end_session(
        pool,
        event,
        None,
        Duration::from_secs(94),
        true,
        Some(8 * 1024 * 1024 * 1024),
    )
    .await
    .unwrap();

    event
}

/// **The row of memory kills is counted back from the newest session**, which is
/// what the brake is held against: two carry the Conversation on and the third
/// stops it for the human (ADR-0032).
///
/// Counted back rather than up, because what the count has to read is *this
/// Conversation is looping now*. A Conversation with a kill in its history and
/// work done since is working, and a counter would have to remember to forget
/// that.
#[tokio::test]
async fn the_memory_kills_in_a_row_are_counted_back_from_the_newest_session() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        0,
        "a Conversation no session has ever run on is in no row of anything",
    );

    ran_out(&pool, id, "11111111-1111-4111-8111-111111111111").await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        1,
        "the kill in hand is itself the first of the row, the relay having \
         written its row as it reaped",
    );

    ran_out(&pool, id, "22222222-2222-4222-8222-222222222222").await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        2,
        "two in a row, which is the second carry-on rather than the stop",
    );

    ran_out(&pool, id, "33333333-3333-4333-8333-333333333333").await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        3,
        "and the third, which is where the brake comes on",
    );
}

/// **And a session that ended any other way breaks the row**, which is the whole
/// of what makes the count consecutive: an occasional kill scattered across a
/// long Conversation never accumulates to a stop.
///
/// All three of the other endings, because each is a different shape of *not a
/// memory kill* and the reading has to be the same for all of them: a clean
/// exit, an ordinary signal kill with nothing in the cgroup to say why, and a
/// session Verkstead ended itself, which leaves no ending row at all.
#[tokio::test]
async fn a_session_that_ended_any_other_way_breaks_the_row_of_kills() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    ran_out(&pool, id, "11111111-1111-4111-8111-111111111111").await;
    ran_out(&pool, id, "22222222-2222-4222-8222-222222222222").await;

    // A clean exit: the agent came back from being told what it did, narrowed
    // the thing it was doing, and ran its turn out.
    ran(
        &pool,
        id,
        "33333333-3333-4333-8333-333333333333",
        AgentType::Claude,
    )
    .await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        0,
        "the two behind it are history rather than a row, so the next kill is a \
         first one again",
    );

    ran_out(&pool, id, "44444444-4444-4444-8444-444444444444").await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        1,
        "which is what keeps a Conversation that hits the ceiling once a day \
         from stopping on the third day",
    );

    // An ordinary crash: something else killed the process, so there is no code
    // to read and nothing in its cgroup said this was the memory.
    let event = killed(
        &pool,
        id,
        "55555555-5555-4555-8555-555555555555",
        AgentType::Claude,
    )
    .await;

    end_session(&pool, event, None, Duration::from_secs(12), true, None)
        .await
        .unwrap();

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        0,
        "a signal kill the cgroup said nothing about breaks the row too, the \
         two endings being told apart by the figure and nothing else",
    );

    ran_out(&pool, id, "66666666-6666-4666-8666-666666666666").await;

    // And a session Verkstead ended itself, which writes no ending row at all:
    // its step had landed, or the human pressed something, and neither is a
    // session that ran out of memory.
    killed(
        &pool,
        id,
        "77777777-7777-4777-8777-777777777777",
        AgentType::Claude,
    )
    .await;

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        0,
        "a session with no ending row is one Verkstead ended, which is work \
         between the kills rather than another of them",
    );
}

/// And the count never looks further back than it was asked to, which is what
/// keeps it one small read on a Conversation with hundreds of sessions behind
/// it: the answer at the horizon is *at least this many*, and what the brake
/// does with a longer row is what it does with that one.
#[tokio::test]
async fn the_count_stops_at_the_horizon_it_was_given() {
    let (_dir, pool) = fresh_pool().await;
    let id = conversation(&pool).await;

    for session in [
        "11111111-1111-4111-8111-111111111111",
        "22222222-2222-4222-8222-222222222222",
        "33333333-3333-4333-8333-333333333333",
        "44444444-4444-4444-8444-444444444444",
    ] {
        ran_out(&pool, id, session).await;
    }

    assert_eq!(
        memory_kills_in_a_row(&pool, id, 3).await.unwrap(),
        3,
        "four kills in a row answered as the three the question went back to",
    );
    assert_eq!(
        memory_kills_in_a_row(&pool, id, 1).await.unwrap(),
        1,
        "and the newest session alone where that is the whole of the question",
    );
}

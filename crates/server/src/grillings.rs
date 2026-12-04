//! Starting a grilling again: on a Conversation whose grilling session died, and
//! on one the human has steered into a round of its own.
//!
//! The one relaunch that cannot pick up where the last one left off. A run's
//! driver reads what is next off the repository and a wrap-up's watchers ask the
//! pull request, so both of those take up work that is written down somewhere —
//! but a grilling is an interview, and an interview lives in the session having
//! it. Nothing survives the process it ran in, so what a retried grilling is, is
//! a fresh one: the round's Brief, from the beginning.
//!
//! **Except for what was already settled**, where the press says so. The
//! Questions the dead session asked and the Answers the human gave are on the
//! Timeline, which is the one part of an interview that does outlive it — so
//! they go into the prompt as a digest under the Brief, in the order they were
//! asked. A retry that opened by asking again what the human had already decided
//! would cost them the interview twice, which is why Resume always carries it;
//! a steer is the human opening a round on their own account, so there it is a
//! choice — see [`Digest`].
//!
//! **And except for what was left hanging.** A session that died mid-question
//! leaves a **Blocking Ask** open with nothing waiting on the Answer: the human
//! can still see it, still answer it, and nothing will ever read what they
//! write. So the relaunch locks it unanswered first — the same locking the
//! human reaches by hand for a Set whose agent has gone.
//!
//! **Unless the conversation itself is about to be carried on**, which is the one
//! case in which the reader has not gone: a Conversation moved onto this device is
//! relaunched here, and where its harness has a resume of its own the session that
//! starts is that resume rather than a fresh one (ADR-0020, *Transfer*). So the
//! Sets are held rather than locked, and the launch is what makes the holding good
//! — it names them in the note it primes the resumed session with, or locks them
//! after all where the resume turns out not to be possible. See
//! [`held_for_a_resume`] and [`crate::sessions::Held`].
//!
//! **A Deferred Ask is left standing**, and that is the same rule read the other
//! way. Nothing was ever waiting on one — see [`crate::deferrals`] — so a dead
//! session takes nothing away from it, and what the human writes is folded into
//! the prompt of whichever session builds next. Locking one here would close a
//! question they were meant to answer in their own time, and close it on the
//! grounds that nobody would read the answer, which is the one thing that is not
//! true of it.

use crate::AppState;
use crate::answer_files::OnAnswers;
use crate::drivers::Driving;
use crate::exchanges::exchange;
use crate::sessions;
use crate::skills;
use crate::store;

/// Whether the fresh session is primed with everything the human has already
/// answered.
///
/// A choice because a steer made it one. Resume is a relaunch of the interview
/// that died, so it carries what that interview settled and always will; a steer
/// into Grilling is the human opening a round on their own account, often on a
/// brief they have just written, and priming that with the whole of the last
/// interview would be steering into the argument they have just left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Digest {
    /// Under the Brief, in the order it was asked.
    Prime,

    /// The Brief alone, which is where every grilling starts.
    Skip,
}

/// Grill the work again, because the human pressed Resume on a Conversation
/// nothing was grilling — or steered one into Grilling.
///
/// Nothing else is carried from either press. What the fresh session is given is
/// the Brief of the round it is in and, where `digest` says so, what has already
/// been settled — which is the whole of what survives an interview.
///
/// `driving` is the registration the press took as it arrived, held across the
/// launch and let go once the session is registered.
/// What drives a grilling is its session and nothing else — see
/// [`crate::drivers`] — so this is a handover to the session rather than to a
/// task of Verkstead's, and it is over the moment there is one.
pub(crate) async fn again(state: AppState, conversation_id: i64, driving: Driving, digest: Digest) {
    // Waited for rather than tried for: the human presses Resume whenever they
    // get to it, and nothing is holding a request open on what it starts. So
    // whatever is running — a session they steered the work into while it stood
    // still — finishes, and this goes next rather than killing it mid-sentence.
    let _turn = state.sessions.turn(conversation_id).await;

    // One read for all three of the things a relaunch needs off the record: the
    // Brief it starts from, what has already been settled, and what was left
    // hanging. A grilling's Timeline runs to hundreds of Events by the time
    // anything has gone wrong with it, and one relaunch is no reason to read it
    // three times.
    let timeline = match store::timeline(&state.pool, conversation_id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a grilling had got to failed");
            return;
        }
    };

    // What the dead grilling left open: locked here as it always has been, or
    // held for the resume that is about to be tried — in which case the launch is
    // what makes the holding good, either by naming those Sets in the note it
    // primes the resumed session with or by locking them after all. See
    // [`orphaned`].
    //
    // **The moment the Timeline has been read, and locked here where nothing is
    // standing**, because everything below this is a way the relaunch can give
    // up: a Set locked any later than this is one the human could answer into a
    // session that is never going to exist. Where a conversation *is* standing
    // the holding runs past all of that instead, and what makes it good is the
    // answer [`relaunching`] comes back with.
    let held = if held_for_a_resume(&state, conversation_id).await {
        let held = crate::sets::open(&timeline, crate::sets::Open::Idled);

        tracing::info!(
            conversation_id,
            sets = ?held,
            "a conversation is standing to be carried on here, so the Question Sets this \
             grilling left open are held rather than locked",
        );

        held
    } else {
        orphaned(&state, conversation_id, &timeline).await;
        Vec::new()
    };

    let started = relaunching(&state, conversation_id, &timeline, digest, &held).await;

    // And where no session came of it, whatever was held is made good here
    // instead: the launch settles what it was handed, and a launch that did not
    // happen — or that was never reached — settled nothing. Which leaves this
    // relaunch exactly where one that held nothing leaves it: a Conversation with
    // no session, and no question standing in front of the human with nobody
    // behind it.
    if !held.is_empty() && !started {
        orphaned(&state, conversation_id, &timeline).await;
    }

    // Whatever came of it, the registration goes now: either there is a session
    // driving the Conversation or there is nothing to drive it with, and the
    // second of those is a stall the next sweep should find.
    drop(driving);
}

/// The relaunch itself: the prompt built, the Conversation and the Pairing it
/// runs under read back, and the session started. `true` where there is a session
/// driving the Conversation at the end of it.
///
/// **Its own function so that every way of giving up is one answer.** What the
/// caller owes the Question Sets it held turns on whether a session started, and
/// there are four ways to leave here without one — a server with no grilling
/// skill to name, a Conversation that has gone, a grilling Pairing that has gone,
/// and the launch itself. Each of them is `false`, and the caller makes the
/// holding good once rather than at four returns that would each have to remember
/// to.
///
/// `held` is what the caller held and is passed on to the launch and nowhere
/// else: the launch names those Sets in the note it primes a resumed session
/// with, or locks them where the resume turns out not to be possible — see
/// [`crate::sessions::Held`].
async fn relaunching(
    state: &AppState,
    conversation_id: i64,
    timeline: &[store::TimelineEvent],
    digest: Digest,
    held: &[i64],
) -> bool {
    // What the prompt names first is the grilling skill, by the path this
    // server installed it at — and a server that installed none runs no
    // sessions to name it to.
    let Some(skills) = state.sessions.skills() else {
        tracing::error!(
            conversation_id,
            "this server has no grilling skill to send a session into, so none was started"
        );
        return false;
    };

    // The round's own Brief either way — the newest on the Timeline, which is
    // the one the round this session belongs to was opened with.
    //
    // And, where the digest is carried, the files the human put on those
    // Answers: a relaunch is primed with what was settled, and what came with a
    // decision is part of it. Read only where there is a digest to name them
    // under — a steer into Grilling carries none, and neither does the reading.
    let prompt = match digest {
        Digest::Prime => skills::grilling_again(
            skills,
            &brief(timeline),
            &settled(timeline, &OnAnswers::of(state, conversation_id).await),
        ),
        Digest::Skip => skills::grilling(skills, &brief(timeline)),
    };

    // Read back here rather than carried from anywhere: a stall may be answered
    // the next morning, and where an agent is about to be let loose is the one
    // thing that must not be guessed at.
    let conversation = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => {
            tracing::error!(conversation_id, "there is no Conversation left to grill");
            return false;
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the Conversation to grill again failed");
            return false;
        }
    };

    // The grilling Pairing, which is the one a grilling runs under whatever else
    // has happened since — the implementation one is what the work is built
    // under, and this session is not building anything.
    let Some(pairing) = conversation.grilling_pairing.clone() else {
        tracing::error!(
            conversation_id,
            "the grilling Pairing is gone, so the grilling was not started again"
        );
        return false;
    };

    // One Worktree holds one agent. The session this is replacing died rather
    // than being ended, so a register still holding a relay that has not
    // finished unwinding would be two agents editing each other's files.
    state.sessions.end(conversation_id).await;

    let started = state
        .sessions
        .start(
            &state.pool,
            &state.nudges,
            state.devices.as_ref(),
            &conversation,
            &pairing,
            &prompt,
            // A grilling may not retire a Memo, so it is not told how.
            false,
            sessions::Held {
                sets: held,
                // Nothing to say about a Set already answered: a grilling's
                // relaunch holds what the dead session was idling on and the
                // round's Answers reach the session after it either way — the
                // review's is the one promise of that kind. See
                // [`crate::review::picked_up`].
                stranded: None,
                settlements: &state.settlements,
            },
        )
        .await;

    match &started {
        Ok(Some(session)) => tracing::info!(
            conversation_id,
            event_id = session.event_id,
            "a stalled grilling is being grilled again"
        ),
        Ok(None) => tracing::error!(
            conversation_id,
            "no session could be started to grill the work again"
        ),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "a relaunched grilling could not be started");
        }
    }

    matches!(started, Ok(Some(_)))
}

/// Lock every Question Set the dead grilling left open, so that nothing is left
/// for the human to answer into.
///
/// The reader has gone: the session that asked is not there any more, or is
/// about to not be. What locking one means and what it costs is
/// [`crate::sets::lock`], which a Conversation closing reaches for too — this
/// is which Sets a relaunch means.
///
/// The same on a steer, and for the same reason read forward rather than back: a
/// session that is about to be replaced is a reader that has gone, and the
/// question it left standing is one the human would be answering into nothing.
///
/// Every one of them rather than the newest. One Worktree holds one agent, so
/// more than one open at once is unusual, but they were all orphaned by the same
/// thing and none of them has anybody waiting on it.
///
/// **The ones a session was idling on, and never a Deferred Ask.** A Deferred
/// Ask is one nothing was ever waiting on, so the session dying takes nothing
/// away from it and it is left where it is — see the module note. A
/// store-and-nudge ask is locked with the blocking ones, stored though it is:
/// the session that was idling on it is the one that has gone.
///
/// **And not at all where a conversation is standing to be carried on**, which is
/// the one case in which the premise does not hold: the reader has not gone, it is
/// about to come back on another machine as the harness's own resume of the very
/// session that asked (ADR-0020, *Transfer*). See [`held_for_a_resume`], and
/// [`crate::sessions`] for the launch that makes the holding good either way — a
/// resume names those Sets in its note and leaves them open, and a launch that
/// finds it cannot resume after all locks them as this would have.
async fn orphaned(state: &AppState, conversation_id: i64, timeline: &[store::TimelineEvent]) {
    crate::sets::lock(
        state,
        conversation_id,
        &crate::sets::open(timeline, crate::sets::Open::Idled),
        "the grilling that asked it is gone",
    )
    .await;
}

/// Whether the launch this relaunch is about to make will be the harness's own
/// **resume** of the session that asked — in which case the Sets it left open are
/// held rather than locked (ADR-0020, *Transfer*).
///
/// **Read without spending, which is what parts it from the launch's own reading.**
/// A conversation standing to be carried on is spent by the launch that takes it
/// up — see [`store::take_up_the_conversation`] — and this is a question asked in
/// front of that, so it only looks. See [`store::carrying_a_conversation`].
///
/// **And it is the question this can answer rather than the one it would like
/// to.** Whether the resume really happens turns on the log having come across
/// with the memory sync, which is not settled until the launch has run that sync —
/// so what is read here is that a resume is *going to be tried*. A try that fails
/// leaves the Sets open a launch longer than they would have been, and the launch
/// locks them on its way through: the answer is late rather than wrong.
///
/// **What holding costs is a window, and it is the price of the reversal.** Until
/// this stage the locking was the first thing a relaunch did, so a Set whose reader
/// had gone was shut before the human could write into it. Held, it stays open for
/// the length of a launch — and where the resume then cannot be made, an Answer
/// given inside that window is one nobody reads. The other way round is worse and
/// is certain rather than possible: locking a Set the resumed session is coming
/// back for throws away an interview the human was part way through, every time.
///
/// A read that fails is read as *no*, which closes the window rather than opening
/// it: a Set locked over a resume that would have read it is a question asked
/// twice, which is the mistake Verkstead made until this stage and the one it can
/// afford.
async fn held_for_a_resume(state: &AppState, conversation_id: i64) -> bool {
    match store::carrying_a_conversation(&state.pool, conversation_id).await {
        Ok(carrying) => carrying,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a conversation is standing to be carried on here failed, so the Question Sets this grilling left open are locked as they always were");
            false
        }
    }
}

/// The Brief the round started from, which is what a grilling is a grilling of.
///
/// The last, as [`crate::conversations::documents`] reads it: a Brief is frozen
/// the moment its round moves out of Draft, and the newest on the Timeline is the
/// one the dead session was primed with.
fn brief(timeline: &[store::TimelineEvent]) -> String {
    timeline
        .iter()
        .rev()
        .find_map(|event| match &event.event {
            store::Event::Brief(markdown) => Some(markdown.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Everything the human has already answered on this stretch of Timeline, as one
/// markdown document in the order it was asked.
///
/// Answered Sets only. One locked unanswered is one nobody ever replied to —
/// including, now, the one this very relaunch locked — and a heading over
/// nothing would tell the new session that something had been said.
///
/// Empty where nothing has been answered, which is a grilling that died before
/// its first Set came back. What that leaves is the Brief alone, which is where
/// every grilling starts.
///
/// A stretch rather than the whole Timeline, which is what lets a follow-up
/// being picked up again use this one: what it is primed with is the rounds
/// under its own steer rather than every Set the Conversation has ever answered
/// — see [`crate::follow_ups`]. A grilling hands in the whole of it, that being
/// the whole of what it settled.
///
/// `files` is what the human put on those Answers, told apart by the Set each
/// exchange is of: the session this primes never saw a file handed over, so what
/// came with a decision is named under it. See [`crate::exchanges::exchange`].
pub(crate) fn settled(timeline: &[store::TimelineEvent], files: &OnAnswers) -> String {
    let mut digest = String::new();

    for event in timeline {
        let store::Event::QuestionSet(asked) = &event.event else {
            continue;
        };

        let Some(store::Settlement::Answered(answered)) = &asked.settlement else {
            continue;
        };

        // A Set this build cannot read has no exchange to write down: the
        // Questions it was asked with are in a body nothing here can take
        // apart. It is passed over rather than failing the digest — the rest of
        // what the human has answered is still worth priming a session with.
        let Some(set) = asked.set.set() else {
            continue;
        };

        digest.push_str(&exchange(set, &answered.response, files.on(asked.set_id)));
    }

    digest
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use verkstead_schema::{QuestionSet, Response};

    use super::*;

    /// A Set with one of everything a digest has to carry: a Question answered
    /// by an Option, one answered in the human's own words beside the Option
    /// they picked, one left open, and a Heading over a Sub-question.
    const ASKED: &str = r#"
title: How the limiter counts
questions:
  - label: Q1
    text: Per key or per address?
    options:
      - n: 1
        text: Per key
      - n: 2
        text: Per address
  - label: Q2
    text: Where does the counter live?
    options:
      - n: 1
        text: In process
      - n: 2
        text: In Redis
  - label: Q3
    text: What happens when it trips?
    options:
      - n: 1
        text: 429
  - label: Q4
    text: The window
    subquestions:
      - letter: a
        text: How long is it?
        options:
          - n: 1
            text: A minute
"#;

    /// And the human's answers to it, in the four shapes an Answer comes in.
    const ANSWERED: &str = r#"
answers:
  - label: Q1
    selected: 1
  - label: Q2
    selected: 1
    free_text: until it needs to survive a restart
  - label: Q3
    unanswered: true
  - label: Q4a
    free_text: whatever the client's plan says
comment: none of this is settled about the burst allowance
"#;

    /// The Set as the store holds it on a Timeline, settled however the caller
    /// says — or still waiting on the human, where they say nothing.
    fn on_timeline(
        id: i64,
        set_id: i64,
        settlement: Option<store::Settlement>,
    ) -> store::TimelineEvent {
        store::TimelineEvent {
            id,
            at: "2026-08-23T12:00:00Z".to_owned(),
            event: store::Event::QuestionSet(Box::new(store::SetOnTimeline {
                set_id,
                set: store::Asked::Set(
                    QuestionSet::from_yaml(ASKED).expect("the example Set parses"),
                ),
                settlement,
                // A grilling's digest is made of what was answered rather than
                // of how it was asked: a stored ask the human answered is
                // something they decided, and the relaunch is owed it exactly as
                // it is owed a blocking one's.
                ask: store::Ask::Blocking,
            })),
        }
    }

    /// Nothing was put on any of these Answers, which is nearly every Set: the
    /// digest is of what was decided, and most decisions come with no file.
    fn nothing_attached() -> OnAnswers {
        OnAnswers::holding(Vec::new(), PathBuf::from(crate::attachments::INSIDE))
    }

    /// A file the human put on one Set's Answer to one Question, as the record
    /// holds it.
    fn attached(set: i64, label: &str, name: &str) -> store::Attachment {
        store::Attachment {
            id: 7,
            origin: store::Origin::Answer {
                set,
                label: label.to_owned(),
            },
            name: name.to_owned(),
            bytes: 512,
            added_at: "2026-08-23T12:04:00.000Z".to_owned(),
        }
    }

    /// Answered, which is the settlement a digest is made of.
    fn answered(set_id: i64) -> store::Settlement {
        store::Settlement::Answered(store::StoredResponse {
            set_id,
            submitted_at: "2026-08-23T12:05:00Z".to_owned(),
            response: Response::from_yaml(ANSWERED).expect("the example Response parses"),
        })
    }

    /// What the new session is brought up to speed by: every question it has
    /// already been round, against what the human decided.
    #[test]
    fn the_digest_carries_each_question_against_what_was_decided() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(ANSWERED).unwrap();

        let digest = exchange(&set, &response, nothing_attached().on(11));

        assert!(
            digest.contains("## How the limiter counts"),
            "the Set is named, so a digest of several reads as several: {digest}"
        );
        assert!(
            digest.contains("**Q1** Per key or per address?\n\nPer key\n"),
            "an Option picked is the Option's own words: {digest}"
        );
        assert!(
            digest.contains("In process — until it needs to survive a restart"),
            "and what they wrote beside it goes with it, being the qualification: {digest}"
        );
        assert!(
            digest.contains("**Q4a** How long is it?\n\nwhatever the client's plan says"),
            "a Sub-question is asked and answered like any other: {digest}"
        );
        assert!(
            digest.contains("none of this is settled about the burst allowance"),
            "and what they said about the Set as a whole is said about it: {digest}"
        );
    }

    /// And what the human handed over with an Answer is named under it, at the
    /// path the session reading the digest opens it at.
    ///
    /// The session being primed never saw the file arrive — that is what being
    /// primed on an exchange means — so a decision that came with one says so
    /// where the decision is.
    #[test]
    fn the_files_put_on_an_answer_are_named_under_the_decision() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(ANSWERED).unwrap();

        let files = OnAnswers::holding(
            vec![
                attached(11, "Q2", "trace.txt"),
                attached(11, "Q2", "graph.png"),
                attached(11, "Q4a", "window.md"),
                attached(12, "Q1", "another-sets.csv"),
            ],
            PathBuf::from(crate::attachments::INSIDE),
        );

        let digest = exchange(&set, &response, files.on(11));

        assert!(
            digest.contains(
                "In process — until it needs to survive a restart\n\n\
                 _Attached:_ `/verkstead/attachments/trace.txt`, \
                 `/verkstead/attachments/graph.png`\n"
            ),
            "the files are named under the decision they came with, in the order \
             they were attached: {digest}"
        );
        assert!(
            digest.contains(
                "**Q4a** How long is it?\n\nwhatever the client's plan says\n\n\
                 _Attached:_ `/verkstead/attachments/window.md`\n"
            ),
            "a Sub-question's Answer carries its own the same way: {digest}"
        );
        assert!(
            !digest.contains("another-sets.csv"),
            "and another Set's files are not this exchange's to draw: {digest}"
        );
        assert!(
            !digest.contains("**Q1** Per key or per address?\n\nPer key\n\n_Attached:_"),
            "an Answer nothing was put on says nothing about files: {digest}"
        );
    }

    /// A file put at the Set's comment box is named after the comment, and
    /// under no Question: it answers none (ADR-0028).
    #[test]
    fn a_file_on_the_set_as_a_whole_is_named_after_the_comment() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(ANSWERED).unwrap();

        let files = OnAnswers::holding(
            vec![store::Attachment {
                origin: store::Origin::Set { set: 11 },
                ..attached(11, "Q1", "limits.csv")
            }],
            PathBuf::from(crate::attachments::INSIDE),
        );

        let digest = exchange(&set, &response, files.on(11));

        assert!(
            digest.ends_with(
                "none of this is settled about the burst allowance\n\n\
                 _Attached:_ `/verkstead/attachments/limits.csv`\n\n"
            ),
            "{digest}"
        );
        assert_eq!(
            digest.matches("limits.csv").count(),
            1,
            "and it is under no Question: {digest}"
        );
        assert!(
            !exchange(&set, &response, files.on(12)).contains("limits.csv"),
            "nor on another Set's exchange"
        );
    }

    /// What an answer added is named under the decision it came with, and what
    /// was added at the comment box after the comment, and only on its own
    /// Set's exchange (ADR-0028).
    #[test]
    fn what_an_answer_added_is_named_under_its_decision() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(ANSWERED).unwrap();

        let said = |label: Option<&str>, said: &str| crate::answer_additions::Said {
            set_id: 11,
            label: label.map(str::to_owned),
            said: said.to_owned(),
        };

        let files = nothing_attached().adding(vec![
            said(
                Some("Q2"),
                "The device laptop (`22222222222222222222222222222222`), which this work may now \
                 be moved to with `verkstead transfer laptop`.",
            ),
            said(
                Some("Q2"),
                "The MCP server `docs`, whose tools are named `mcp__docs__<tool>`.",
            ),
            said(None, "The repo `infra`, read-only."),
        ]);

        let digest = exchange(&set, &response, files.on(11));

        assert!(
            digest.contains(
                "until it needs to survive a restart\n\n\
                 _Added:_\n\n\
                 - The device laptop (`22222222222222222222222222222222`), which this work may \
                 now be moved to with `verkstead transfer laptop`.\n\
                 - The MCP server `docs`, whose tools are named `mcp__docs__<tool>`.\n\n"
            ),
            "{digest}"
        );
        assert!(
            digest.ends_with(
                "none of this is settled about the burst allowance\n\n\
                 _Added:_ The repo `infra`, read-only.\n\n"
            ),
            "{digest}"
        );
        assert!(
            !exchange(&set, &response, files.on(12)).contains("_Added:_"),
            "nor on another Set's exchange"
        );
    }

    /// And a question the file *is* the Answer to says so, rather than reading
    /// as one the human passed over.
    ///
    /// A file alone is an Answer everywhere else the branch reads one — the
    /// check a submission goes through, what the sheet submits, and the record
    /// of a settled Set — so the digest a later session is primed with cannot be
    /// the one place it says the opposite. `_Left open._` invites that session
    /// to ask the question again, and there is nothing here to ask.
    ///
    /// The marker is still the human's to mean, though: a question they left
    /// open on purpose is open whatever came with it.
    #[test]
    fn a_question_answered_with_a_file_alone_does_not_read_as_left_open() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(
            "
answers:
  - label: Q1
  - label: Q2
    selected: 1
  - label: Q3
    unanswered: true
  - label: Q4a
    free_text: whatever the client's plan says
",
        )
        .unwrap();

        let files = OnAnswers::holding(
            vec![
                attached(11, "Q1", "the-keys-we-see.csv"),
                attached(11, "Q3", "what-we-log.txt"),
            ],
            PathBuf::from(crate::attachments::INSIDE),
        );

        let digest = exchange(&set, &response, files.on(11));

        assert!(
            digest.contains(
                "**Q1** Per key or per address?\n\n\
                 _Answered with what was attached._\n\n\
                 _Attached:_ `/verkstead/attachments/the-keys-we-see.csv`\n"
            ),
            "the file is the whole of this Answer, and the line under it is what \
             was handed over: {digest}"
        );
        assert!(
            digest.contains(
                "**Q3** What happens when it trips?\n\n_Left open._\n\n\
                 _Attached:_ `/verkstead/attachments/what-we-log.txt`\n"
            ),
            "and one left open on purpose is open, file or no file: {digest}"
        );
        assert!(
            !digest.contains("**Q1** Per key or per address?\n\n_Left open._"),
            "which is the reading this is here to keep out: {digest}"
        );
    }

    /// A question the human deliberately left open is worth more than a blank:
    /// the new grilling may ask it again, and this is what says it may.
    #[test]
    fn a_question_left_open_says_so() {
        let set = QuestionSet::from_yaml(ASKED).unwrap();
        let response = Response::from_yaml(ANSWERED).unwrap();

        let digest = exchange(&set, &response, nothing_attached().on(11));

        assert!(
            digest.contains("**Q3** What happens when it trips?\n\n_Left open._"),
            "the human saw it and settled nothing: {digest}"
        );
        assert!(
            digest.contains("**Q4** The window\n\n**Q4a**"),
            "and a Heading asks nothing of its own, so nothing is written under it: {digest}"
        );
    }

    /// Answered Sets, in the order they were asked, and nothing else. One
    /// nobody ever replied to is one nothing was said about — including the one
    /// the relaunch has just locked on its way past.
    #[test]
    fn only_what_was_answered_reaches_the_digest() {
        let timeline = vec![
            on_timeline(1, 11, Some(answered(11))),
            on_timeline(2, 12, None),
            on_timeline(
                3,
                13,
                Some(store::Settlement::LockedUnanswered(store::SetLocked {
                    set_id: 13,
                    locked_at: "2026-08-23T12:06:00Z".to_owned(),
                })),
            ),
        ];

        assert_eq!(
            settled(&timeline, &nothing_attached())
                .matches("## How the limiter counts")
                .count(),
            1,
            "one of the three was answered, and it is the one that is said",
        );
        assert_eq!(
            crate::sets::open(&timeline, crate::sets::Open::Idled),
            vec![12],
            "and the one still waiting on the human is the one to lock as orphaned",
        );
    }

    /// A grilling that died before its first Set came back has nothing to say,
    /// and says nothing. What that leaves is the Brief alone — see
    /// [`skills::grilling_again`].
    #[test]
    fn a_conversation_with_nothing_answered_yields_no_digest() {
        let timeline = vec![store::TimelineEvent {
            id: 1,
            at: "2026-08-23T12:00:00Z".to_owned(),
            event: store::Event::Brief("# Rate limiting\n".to_owned()),
        }];

        assert_eq!(settled(&timeline, &nothing_attached()), "");
        assert_eq!(brief(&timeline), "# Rate limiting\n");
        assert!(crate::sets::open(&timeline, crate::sets::Open::Idled).is_empty());
    }
}

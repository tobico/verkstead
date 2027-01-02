//! A **Memory Kill**: the session the kernel ended for passing its **Memory
//! Ceiling**, and what Verkstead does about one (ADR-0032).
//!
//! **A kill is not a stop.** Every other way a session goes wrong leaves the run
//! stopped and waiting for a press: nobody at the terminal knows what to do about
//! an unresolved import, so the human is told and the Conversation sits until they
//! have read it. A session that has just taken 46 GB is the opposite case — there
//! is somewhere obvious to go next, and the agent is the one who knows where —
//! so the Conversation is carried on by itself and nothing reaches a phone, there
//! being nothing anybody is being asked.
//!
//! **Until it is the third in a row**, which is where it becomes one. An
//! auto-continue with nothing at the end of it is the same restart loop quieter:
//! an agent sure of its command runs it again every time it is asked. So the
//! kills are counted back from the newest session, the first two carry on, and
//! the third stops the Conversation for the human — a stop that waits for a
//! press, carries the marks and reaches a phone, because by then there is
//! something only they can decide. See [`ENOUGH`].
//!
//! **And the count is consecutive**: a session that ended any other way breaks
//! the run, so a Conversation that hits the ceiling once a day never accumulates
//! to a stop and one that hits it three times with nothing in between does. Read
//! off the endings of the Conversation's own sessions in Event order rather than
//! kept in a counter — see [`store::memory_kills_in_a_row`] — because a counter
//! is a thing something has to remember to reset, and the endings already say it.
//!
//! **Read off what the reap recorded**, rather than off the ending the driver has
//! in hand. A process the kernel killed for memory exits by signal with no code,
//! which is every other signal kill as well; what tells them apart is `oom_kill`
//! in the cgroup that session ran in, and that cgroup goes with the session — so
//! the relay asks it at the reap and writes the ceiling on the session's ending
//! row, and this reads the row. See [`crate::sandbox::ceiling::Ceiling::passed`],
//! and [`store::Ended::memory_killed`].
//!
//! **Where each driver would otherwise stop.** The decision is one — a kill is a
//! kill whichever direction the work was being built in — and the six drivers
//! reach it at the one point they all have the same thing in hand: a session that
//! has ended, not on purpose, with its step not landed. Each of them asks here
//! before it writes its stop, and writes it where the answer is *not a memory
//! kill*: the ordinary Notice, in the ordinary words, over every other way a
//! session goes wrong. See [`crate::runner`].
//!
//! **The brake's own stop is written here rather than by them**, which is the one
//! place this parts from that. What a third kill has to say is a sentence about a
//! *run* of sessions, and no driver has the run in hand — each of them knows the
//! one session it was seeing out. So the stop goes in from here, named by where
//! the Conversation stands the way an out-of-window stop is named, and the driver
//! that asked returns as it does for a carry-on. See [`crate::limits`], whose
//! stop is the same shape for the same reason.
//!
//! **And what the carried session is told is the amendment**, which is not here:
//! the sentence naming the ceiling is the note the launch primes it with, written
//! where every other carried session's note is written — see
//! [`crate::skills::cut_off`] and [`crate::resume::cut_off`]. What this module
//! settles is that there is a launch at all.

use sqlx::SqlitePool;

use crate::AppState;
use crate::nudge::Nudges;
use crate::store;

/// How many memory kills in an unbroken row stop the Conversation for the human
/// rather than carrying it on again.
///
/// Three, so two carry on. One is the kill that is worth nothing but a Notice —
/// the agent is told what it did and narrows the thing it was doing. Two is the
/// same agent having another go at narrowing it, which is a fair second chance.
/// By the third the evidence is that it is not narrowing anything, and what is on
/// the other side of carrying on again is an account spent overnight on one
/// command.
const ENOUGH: usize = 3;

/// Whether the session that printed into `event_id` was killed for passing its
/// ceiling — and where it was, the whole of what that means: the **Notice** on
/// the Timeline and the Conversation driven on, or, where this is the third kill
/// in a row, the stop that waits for the human instead.
///
/// `true` is *this ending has been answered for*: the caller writes no stop and
/// returns, the launch being on its way or the brake already on the record.
/// `false` is every other ending there is, and leaves the caller's own stop
/// exactly as it was — which is what keeps a crash, a bad exit status and a step
/// that never landed reading the way they always read.
///
/// **Asked of the record rather than of the ending in hand**, for the reason the
/// relay wrote the row at all: the fact is a count in a cgroup that no longer
/// exists, and the row is where it survives. One small read per session that went
/// wrong, which is a rare enough moment to spend one in.
///
/// **Best effort, and a read that fails is not a memory kill.** The ending row is
/// one fact about a session that has already gone; a store that will not answer
/// leaves the caller to stop the run the way it stops every other run, which is
/// the right way round — a Conversation stopped that could have been carried on
/// is a press, and one carried on that should have stopped is the loop. Which is
/// the way round the count falls too: a row of kills that could not be counted
/// leaves the caller's own stop standing rather than guessing a carry-on.
///
/// Nothing on a Mac or a Windows box, and nothing on a Linux whose unit
/// delegates no subtree: no session there runs under a ceiling, so no row there
/// names one.
pub(crate) async fn carried_on(state: &AppState, conversation_id: i64, event_id: i64) -> bool {
    let Some(ceiling) = passed(&state.pool, conversation_id, event_id).await else {
        return false;
    };

    let Some(in_a_row) = kills_in_a_row(&state.pool, conversation_id).await else {
        return false;
    };

    // The brake. This ending's own row is already written — the relay writes it
    // as it reaps, before the driver that asks this has anything in hand — so the
    // run counted here is one that includes this kill, and the third of them is
    // the one that answers `ENOUGH`.
    if in_a_row >= ENOUGH {
        tracing::warn!(
            conversation_id,
            event_id,
            ceiling,
            in_a_row,
            "sessions have been killed for passing their memory ceiling enough times in a row, \
             so the Conversation is being stopped for the human rather than carried on again",
        );

        return braked(state, conversation_id, event_id, ceiling, in_a_row).await;
    }

    tracing::warn!(
        conversation_id,
        event_id,
        ceiling,
        in_a_row,
        "a session was killed for passing its memory ceiling, so the Conversation is being \
         carried on rather than stopped",
    );

    noted(&state.pool, &state.nudges, conversation_id, ceiling).await;

    crate::resume::ran_out_of_memory(state, conversation_id).await;

    true
}

/// How long the run of memory kills ending at the Conversation's newest session
/// is — or `None` where the store would not say, which the caller reads as *stop
/// the run the ordinary way*.
///
/// Never further back than [`ENOUGH`], the answer past it being the same answer:
/// what the caller does with a longer row is what it does with this one. See
/// [`store::memory_kills_in_a_row`], where the consecutive rule lives.
async fn kills_in_a_row(pool: &SqlitePool, conversation_id: i64) -> Option<usize> {
    match store::memory_kills_in_a_row(pool, conversation_id, ENOUGH).await {
        Ok(in_a_row) => Some(in_a_row),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "counting how many sessions in a row were killed for passing their memory ceiling failed, so the run stops the way it stops over anything else");
            None
        }
    }
}

/// Pull the brake: stop the run for the human, with the marks, the press and the
/// push a stop Verkstead decided on carries.
///
/// **[`crate::stopping::Decided::Verkstead`]**, which is the whole reason this is
/// a stop rather than a longer Notice: it is what sends the push, and it is what
/// keeps the next server up from taking the Conversation on unasked. A run that
/// kept killing itself is exactly the one a restart must not pick up.
///
/// `what` is where the Conversation stands rather than the step the driver was
/// seeing out, the way an out-of-window stop names itself — see
/// [`crate::limits`]. One brake, one sentence, whichever direction the work was
/// being built in.
///
/// `true` is *answered for*, which covers the stop written, the Conversation
/// already stopped by something else, and the Conversation gone. `false` is a
/// stop that could not be written at all, which hands the caller back its own:
/// the run must not advance with nothing holding it off, and the driver's stop
/// says less but says it in the same place.
async fn braked(
    state: &AppState,
    conversation_id: i64,
    event_id: i64,
    ceiling: u64,
    in_a_row: usize,
) -> bool {
    let lifecycle = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation.state,

        // Gone from under the brake, which leaves nobody to tell and nothing to
        // stop. Answered for, because the caller's own stop would find the same
        // thing.
        Ok(None) => return true,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading where a Conversation that kept running out of memory stood failed, so the run stops the way it stops over anything else");
            return false;
        }
    };

    match crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        crate::stopping::Decided::Verkstead,
        crate::stalls::driving(&lifecycle),
        &enough(ceiling, in_a_row),
        Some(event_id),
    )
    .await
    {
        Ok(_) => true,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "stopping a Conversation that kept running out of memory failed, so the run stops the way it stops over anything else");
            false
        }
    }
}

/// The ceiling the session that printed into `event_id` was killed for passing,
/// off its own ending row.
///
/// Parted from the acting so that the classification is one small question with
/// one answer: the figure, or nothing. See [`store::session_ending`], which is
/// asked with the Conversation in hand rather than the Event alone, for the
/// reason every read of that table is.
pub(crate) async fn passed(pool: &SqlitePool, conversation_id: i64, event_id: i64) -> Option<u64> {
    match store::session_ending(pool, conversation_id, event_id).await {
        Ok(ended) => ended.and_then(|ended| ended.memory_killed),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, event_id, "reading whether a session was killed for passing its memory ceiling failed, so the run stops the way it stops over anything else");
            None
        }
    }
}

/// One sentence on the Conversation's Timeline, and the pages told it is there.
///
/// **A Notice rather than a stop**, which is the whole of what this module
/// decides: a stop carries the marks, waits for a press and reaches a phone, and
/// none of the three is right for a Conversation that is already carrying on. The
/// human reads this when they next look, which is when there is something for
/// them to do about it.
async fn noted(pool: &SqlitePool, nudges: &Nudges, conversation_id: i64, ceiling: u64) {
    match store::note(pool, conversation_id, &saying(ceiling)).await {
        Ok(_) => nudges.announce(verkstead_schema::Nudge::Conversation {
            conversation: conversation_id,
        }),

        Err(error) => tracing::error!(
            error = ?error,
            conversation_id,
            ceiling,
            "saying on the Timeline that a session ran out of memory could not be written, so \
             the Conversation is carried on with nothing saying why",
        ),
    }
}

/// The Notice, whole — parted from the writing so that what the human reads can
/// be read by a test.
///
/// Three facts and no more: what happened to the session, the figure it passed,
/// and that nothing is waiting on them. The last of those is the one worth
/// saying outright, because every other Notice about a session that went wrong
/// is a Conversation asking to be looked at and this one is not.
fn saying(ceiling: u64) -> String {
    format!(
        "A session ran out of memory and the kernel ended it. It passed this device's ceiling \
         of {ceiling} for one session. Verkstead is carrying the conversation on, so there's \
         nothing waiting on you.",
        ceiling = crate::sandbox::ceiling::said(ceiling),
    )
}

/// And the brake's sentence, which is the `how` of the stop — parted from the
/// writing for the reason the Notice's is.
///
/// Three facts and no more, as the Notice has three: that it kept happening, how
/// many times and against what figure, and that Verkstead is what stopped. The
/// last is the one worth saying outright here, because the first thing the human
/// will want to know about a Conversation standing still is whether anybody
/// decided it should.
///
/// What to do about it is not said, and deliberately: narrowing the work, running
/// it somewhere else and raising the device's figure are all open, and a stop
/// that picked one of them would be guessing at the decision it was written to
/// hand over.
fn enough(ceiling: u64, in_a_row: usize) -> String {
    format!(
        "The last {in_a_row} sessions all ran out of memory, each passing this device's ceiling \
         of {ceiling} for one session. Verkstead has stopped rather than carrying the \
         conversation on again.",
        ceiling = crate::sandbox::ceiling::said(ceiling),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The Notice names the figure and says nothing is waiting**, which is the
    /// pair that makes this a carry-on rather than a stop: a Conversation whose
    /// session fell over is one to go and look at, and this one has already
    /// started again.
    #[test]
    fn the_notice_names_the_ceiling_and_says_nothing_is_waiting() {
        let said = saying(8 * 1024 * 1024 * 1024);

        assert!(
            said.contains("A session ran out of memory and the kernel ended it."),
            "what happened to it: {said:?}",
        );
        assert!(
            said.contains("ceiling of 8 GB"),
            "the figure it passed, in the figure everything written about the \
             ceiling uses: {said:?}",
        );
        assert!(
            said.contains("carrying the conversation on")
                && said.contains("nothing waiting on you"),
            "and that this is not a Conversation to come and look at: {said:?}",
        );
    }

    /// And it is screen copy: no em-dash, nothing capitalised that `CONTEXT.md`
    /// capitalises only to mark a term, and no word from the list **Memory
    /// Kill** keeps — a kill is not a crash, and *OOM* is not a word anybody
    /// reads on a phone. See `docs/copy.md`.
    #[test]
    fn the_notice_is_written_the_way_a_screen_is_written() {
        let said = saying(20 * 1024 * 1024 * 1024);

        assert!(!said.contains('—'), "no em-dash on a screen: {said:?}");
        assert!(
            !said.contains("Conversation") && !said.contains("Memory"),
            "and the vocabulary lowercase, there being nothing on a screen to \
             point at: {said:?}",
        );
        assert!(
            !said.contains("OOM") && !said.contains("crash") && !said.contains("out-of-memory"),
            "and none of the words this one is told from: {said:?}",
        );
        assert!(
            said.contains("ceiling of 20 GB"),
            "and the device's own figure rather than the default: {said:?}",
        );
    }

    /// A figure the device set itself is said as the device set it, which is
    /// what makes the Notice worth reading on a box whose ceiling is not the
    /// default: the ceiling travels from the cgroup the session ran in, so it is
    /// what was in force rather than what `config.yaml` says by now.
    #[test]
    fn the_figure_is_the_one_that_was_in_force() {
        assert!(saying(12 * 1024 * 1024 * 1024).contains("12 GB"));
        assert!(saying(512 * 1024 * 1024).contains("512 MB"));
    }

    /// **Two carry on and the third stops**, which is the figure ADR-0032
    /// decided and the one the sentences beside it are written to. The count the
    /// brake is held against is the row *including* the kill in hand, so three
    /// is the third kill rather than the fourth.
    #[test]
    fn the_third_kill_in_a_row_is_the_one_that_stops() {
        assert_eq!(
            ENOUGH, 3,
            "two carry-ons and a stop, which is what the Notice and the stop are \
             both worded for",
        );
    }

    /// **The brake's sentence says it kept happening, and who stopped it.** A
    /// stop is read by somebody deciding what to do next, and the pair of facts
    /// they need before anything else is that this was not one bad session and
    /// that Verkstead is what pulled up.
    #[test]
    fn the_stop_says_how_many_times_and_who_stopped_it() {
        let said = enough(8 * 1024 * 1024 * 1024, ENOUGH);

        assert!(
            said.contains("The last 3 sessions all ran out of memory"),
            "that it kept happening, and how many times: {said:?}",
        );
        assert!(
            said.contains("ceiling of 8 GB"),
            "the figure each of them passed, in the figure everything written \
             about the ceiling uses: {said:?}",
        );
        assert!(
            said.contains("Verkstead has stopped"),
            "and that Verkstead is what stopped, which is what says somebody \
             decided this: {said:?}",
        );
    }

    /// And it reads nothing like the carry-on's, which is the point of there
    /// being two: one says nothing is waiting on the human and the other is a
    /// Conversation standing still until they press something.
    #[test]
    fn the_stop_does_not_say_the_conversation_is_being_carried_on() {
        let said = enough(8 * 1024 * 1024 * 1024, ENOUGH);

        assert!(
            !said.contains("nothing waiting on you"),
            "something is waiting on them now: {said:?}",
        );
        assert!(
            !said.contains("carrying the conversation on."),
            "and the carrying on is what has stopped: {said:?}",
        );
    }

    /// And it is screen copy, held to the same rules the Notice beside it is:
    /// `docs/copy.md`'s em-dash, the vocabulary lowercase, and none of the words
    /// a **Memory Kill** is told from.
    #[test]
    fn the_stop_is_written_the_way_a_screen_is_written() {
        let said = enough(20 * 1024 * 1024 * 1024, 4);

        assert!(!said.contains('—'), "no em-dash on a screen: {said:?}");
        assert!(
            !said.contains("Conversation") && !said.contains("Memory"),
            "and the vocabulary lowercase, there being nothing on a screen to \
             point at: {said:?}",
        );
        assert!(
            !said.contains("OOM") && !said.contains("crash") && !said.contains("out-of-memory"),
            "and none of the words this one is told from: {said:?}",
        );
        assert!(
            said.contains("The last 4 sessions") && said.contains("ceiling of 20 GB"),
            "and a longer row than the threshold is said as the row it was, the \
             count being read rather than assumed: {said:?}",
        );
    }
}

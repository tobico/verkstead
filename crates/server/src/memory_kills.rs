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
//! **Read off what the reap recorded**, rather than off the ending the driver has
//! in hand. A process the kernel killed for memory exits by signal with no code,
//! which is every other signal kill as well; what tells them apart is `oom_kill`
//! in the cgroup that session ran in, and that cgroup goes with the session — so
//! the relay asks it at the reap and writes the ceiling on the session's ending
//! row, and this reads the row. See [`crate::sandbox::ceiling::Ceiling::passed`],
//! and [`store::Ended::memory_killed`].
//!
//! **Where each driver would otherwise stop.** The decision is one — a kill is a
//! kill whichever direction the work was being built in — and the five drivers
//! reach it at the one point they all have the same thing in hand: a session that
//! has ended, not on purpose, with its step not landed. Each of them asks here
//! before it writes its stop, and writes it where the answer is *not a memory
//! kill*: the ordinary Notice, in the ordinary words, over every other way a
//! session goes wrong. See [`crate::runner`].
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

/// Whether the session that printed into `event_id` was killed for passing its
/// ceiling — and where it was, the whole of what that means: the **Notice** on
/// the Timeline, and the Conversation driven on.
///
/// `true` is *this ending has been answered for*: the caller writes no stop and
/// returns, the launch being on its way. `false` is every other ending there is,
/// and leaves the caller's own stop exactly as it was — which is what keeps a
/// crash, a bad exit status and a step that never landed reading the way they
/// always read.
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
/// is a press, and one carried on that should have stopped is the loop.
///
/// Nothing on a Mac or a Windows box, and nothing on a Linux whose unit
/// delegates no subtree: no session there runs under a ceiling, so no row there
/// names one.
pub(crate) async fn carried_on(state: &AppState, conversation_id: i64, event_id: i64) -> bool {
    let Some(ceiling) = passed(&state.pool, conversation_id, event_id).await else {
        return false;
    };

    tracing::warn!(
        conversation_id,
        event_id,
        ceiling,
        "a session was killed for passing its memory ceiling, so the Conversation is being \
         carried on rather than stopped",
    );

    noted(&state.pool, &state.nudges, conversation_id, ceiling).await;

    crate::resume::ran_out_of_memory(state, conversation_id).await;

    true
}

/// The ceiling the session that printed into `event_id` was killed for passing,
/// off its own ending row.
///
/// Parted from the acting so that the classification is one small question with
/// one answer: the figure, or nothing. See [`store::session_ending`], which is
/// asked with the Conversation in hand rather than the Event alone, for the
/// reason every read of that table is.
async fn passed(pool: &SqlitePool, conversation_id: i64, event_id: i64) -> Option<u64> {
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
}

//! The check that finds a Conversation nothing is driving, and writes down that
//! it has stopped.
//!
//! **Stalled** is three things at once: the state is one work goes on in —
//! Grilling, Implementing, Wrapping or Follow-up; nothing is registered as
//! driving it — see [`crate::drivers`]; and nothing has stopped it on purpose.
//! Each of the four is doing work. The state is
//! what says something ought to be happening, so Draft and Direction waiting on
//! the human, Done finished and Closed stopped are none of them a Conversation
//! standing still. The register is what says nothing is, rather than a stopwatch
//! — a wrapping Conversation idles for days under live watchers and is perfectly
//! healthy, and so are the gaps between an unattended run's steps. And a stop is
//! already the record of a Conversation that stopped, so one that has one is one
//! that has been written down — an account out of window included, that being a
//! run stopped on purpose and said on its own Timeline. It is all the one
//! question [`crate::stopping::stopped`] answers.
//!
//! What it records is a **stop** — see [`crate::stopping`] — of the kind nobody
//! chose: a stall is a driver that went away rather than a decision anybody
//! took, so a restarting server is free to start the work again unasked. The
//! Notice beside it reads as a report of a Conversation standing still rather
//! than of a session that failed, because nothing failed and nothing exited:
//! there was no session there at all.
//!
//! **When it looks.** At startup, and every [`crate::Pace::stalls`] while the
//! server runs. Startup is the one that matters least, and deliberately: no
//! driver survives the process, so a server coming back holds no registrations
//! at all — and what puts that right is the restart's own resume, which runs
//! first and takes up everything it can. See [`crate::resume::at_startup`] and
//! [`sweeping`], which waits for it. What is left over when the sweep looks is
//! what genuinely has nobody.
//!
//! And never, on a server that runs no sessions: there, nobody is what every
//! Conversation mid-run has and always will have, so the sweep has nothing to
//! tell the human. See [`sweeping`].

use std::time::Duration;

use tokio::sync::watch;

use crate::AppState;
use crate::store::{self, State};

/// How often every Conversation is looked over, as [`crate::Pace`] has it by
/// default.
///
/// A minute. A stall is a Conversation standing still rather than something on
/// fire, so noticing one a minute late costs nothing — and the sweep is a list
/// of Conversations and a register read, which is not a thing to do in a tight
/// loop for the years a server is up.
pub(crate) const SWEPT_EVERY: Duration = Duration::from_secs(60);

/// Sweep for stalled Conversations from now until the process stops: once as
/// soon as `resumed` says so, and every [`crate::Pace::stalls`] after that.
///
/// `resumed` is the signal that the startup has taken up again everything it was
/// going to before anything is judged — the restart's own resume over every
/// Conversation it was left driving, which registers as it goes; see
/// [`crate::resume::taken_up`]. Waited for rather than raced, because the two
/// answer the same question from opposite ends: a Conversation left mid-run has
/// nothing driving it for exactly as long as it takes to take it up again, and a
/// sweep that got there first would call every healthy one of them stalled.
pub(crate) fn sweeping(state: &AppState, mut resumed: watch::Receiver<bool>) {
    // Nothing to sweep for on a server that runs no sessions — see
    // [`crate::sessions::Sessions::runs_sessions`]. A stall is a Conversation
    // *nothing is driving*, and a server with no agents drives nothing by
    // construction: every Conversation mid-run is one, forever. So the sweep
    // would be a minute-by-minute stop on each of them saying so.
    //
    // Only the tests' routers are ever built that way, and what it costs them
    // is what it would cost a server: `router()` over a store held still is
    // exactly how the viewer's fixtures are written, and a sweep landing
    // mid-write puts a stall on the Timeline being serialised.
    if !state.sessions.runs_sessions() {
        return;
    }

    let state = state.clone();

    tokio::spawn(async move {
        if resumed.wait_for(|done| *done).await.is_err() {
            tracing::error!(
                "the signal saying what was left running had been taken up again is gone, so \
                 the stall sweep stands down",
            );

            return;
        }

        loop {
            sweep(&state).await;

            tokio::time::sleep(state.sessions.pace().stalls).await;
        }
    });
}

/// One look over every Conversation: stop each one that has stalled.
///
/// Nothing is refused for and nothing is returned. This runs unattended with
/// nobody watching, and what it has to say it says on the Timeline or in the
/// log.
async fn sweep(state: &AppState) {
    // Archived Conversations and all, whatever the switch stands at: a stall is
    // a fact about work in a driven state, and what has been archived is Closed
    // — passed over below for its state rather than left off the list for having
    // been put away.
    let conversations = match store::conversations(&state.pool, true).await {
        Ok(conversations) => conversations,
        Err(error) => {
            tracing::error!(error = ?error, "listing the Conversations to look for a stall among failed");
            return;
        }
    };

    // Read once for the whole sweep, which is what it is shaped for: a sweep is
    // a list of Conversations, and asking the register per Conversation would be
    // a list of lock acquisitions — see [`crate::sessions::Sessions::working`].
    let working = state.sessions.working();

    for conversation in conversations {
        // And a *Transfer to…* the human pressed, whose session has since ended
        // — which is a Conversation nothing is driving because the thing that
        // was driving it is about to hand it to another machine. Not a stall,
        // and this is also where a request left behind by a server that has
        // restarted since is taken up: nothing survives a process, and a move
        // nobody is making is exactly what this sweep is for. A copy whose work
        // has already gone is the same answer for a plainer reason — a tombstone
        // is nothing anything was driving. See
        // [`crate::transfers::moving`].
        //
        // **Ahead of the register, because a move is asked for out of states
        // nothing drives.** *Transfer to…* is offered from every state but Draft
        // and Closed, Done among them — and [`crate::drivers::Drivers::driven`]
        // answers that a Done Conversation is fine as it stands, which is the
        // right answer about stalls and would leave this question unasked on the
        // one state that most needs it. A request a restart left behind on a Done
        // Conversation would then be a row reading *Transferring to* for good,
        // with nothing able to launch behind it and no press to take it back. So
        // it is asked of every row, at the cost of two reads on a Conversation
        // something is already driving.
        if crate::transfers::moving(state, conversation.id).await {
            continue;
        }

        // Whether its session is what drives it, which is the manifest's to
        // say: the Interview is the one Activity of Verkstead's whose own
        // session holds the Conversation up — see
        // [`crate::drivers::Drivers::driven`].
        let by_its_session = crate::processes::runs(
            state,
            &conversation.process,
            conversation.state.stored(),
            crate::processes::INTERVIEW,
        );

        if state.drivers.driven(
            &working,
            conversation.id,
            &conversation.state,
            by_its_session,
        ) {
            continue;
        }

        // Asked before the evidence is gathered rather than left to
        // [`store::stop`] to refuse, which would answer the same way: gathering
        // it is a `git status` on a Worktree and a Timeline read, and a
        // Conversation already stopped is not one to spend either on. It is also
        // not stalled — being written down is the half of a stall that is
        // missing.
        //
        // One question, an account out of window included: a run waiting a window
        // out is stopped on purpose, said on its own Timeline and already pushed,
        // and stopping it again would be telling the human twice about one wait
        // and calling a deliberate stop a failure.
        match store::stopped(&state.pool, conversation.id).await {
            Ok(Some(_)) => continue,
            Ok(None) => {}
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = conversation.id, "asking whether a Conversation had already stopped failed");
                continue;
            }
        }

        // A Stop the human pressed while something was running, whose run then
        // came to rest without launching anything else — a backlog that finished
        // its last task, a session that was the whole of the work. There was no
        // next launch for the request to land at, so it lands here, and what is
        // written is their stop rather than a stall: nobody is owed a Notice
        // saying nothing was driving a Conversation they stopped themselves. See
        // [`crate::stops::asked`].
        if crate::stops::asked(state, conversation.id).await {
            continue;
        }

        stalled(state, conversation.id, &conversation.state, by_its_session).await;
    }
}

/// Stop a stalled Conversation, and say so on its own Timeline.
///
/// The evidence is the ordinary evidence with nothing invented to fill it: the
/// state it is in, that nothing was driving it, what git makes of the Worktree,
/// and the tail of whatever the last session to run said — which is usually the
/// reason there is no session running now.
///
/// [`store::Decision::Circumstance`], because that is what a stall is: nobody
/// decided to stop, a driver went away. What that buys is a restart free to
/// start the work again without asking — a stop somebody decided is the one
/// that waits for a press.
async fn stalled(state: &AppState, conversation_id: i64, standing: &State, by_its_session: bool) {
    tracing::warn!(
        conversation_id,
        state = standing.stored(),
        "nothing is driving a Conversation that says it is being worked on",
    );

    // Asked again as the stop is written rather than trusted from the sweep's
    // look: gathering the evidence is a `git status` and a Timeline read, and
    // a Resume pressed meanwhile has registered by the time it is done. See
    // [`store::stop_undriven`].
    let driven = || {
        state.drivers.driven(
            &state.sessions.working(),
            conversation_id,
            standing,
            by_its_session,
        )
    };

    let stopped = crate::stopping::stall(
        &state.pool,
        &state.nudges,
        conversation_id,
        driving(standing),
        "Nothing is driving it. No session is running, and nothing is left to start one.",
        said_last(state, conversation_id).await,
        &driven,
    )
    .await;

    if let Err(error) = stopped {
        tracing::error!(
            error = ?error,
            conversation_id,
            "a Conversation has stalled and the stop saying so could not be recorded"
        );
    }
}

/// What ought to have been happening, in the words the rest of the evidence uses
/// — the sentence the Timeline draws above how it ended.
///
/// **The state it stands in, by the id its Process gives it** (Set 1765, Q29):
/// for a stall the state is the whole of what says what was not happening, and
/// what a state is called is the Process's. Every other stop names a step a
/// session was launched for; this one names the thing nobody was doing.
///
/// The id rather than the manifest's `word` because the two places that write
/// this sentence off the record alone — an account signing out, a window
/// running out — are watchers inside a session's relay task, which holds the
/// pool and the Nudges and no register of plugins to read a manifest from. The
/// engine's own stops read the word instead, see [`crate::processes::doing`].
///
/// **And the five states Verkstead ships say what they are for rather than what
/// they are called**, which is the sentence this has always drawn: *implementing
/// the work*, not *implementing*. A badge word names a state and this names the
/// thing nobody was doing, and the two are not the same sentence — see
/// `docs/copy.md`. Keyed on the id all the same, so nothing here reads a
/// manifest: a state some other Process declares is named by its id, there
/// being nothing else to call it from inside a relay task.
///
/// The three states nothing drives never reach here — [`sweep`] leaves them
/// alone, and [`crate::drivers::Drivers::driven`] is where that is decided — so
/// the plain sentence is only ever read for a Conversation whose state is one of
/// Verkstead's own three.
///
/// Shared with [`crate::resume::refused`], which is the same sentence about the
/// same Conversation: what nobody was doing, said as a startup resume gives up on
/// starting it.
pub(crate) fn driving(standing: &State) -> &str {
    match standing.declared() {
        None => "driving the conversation",
        Some("grilling") => "grilling the work",
        Some("implementing") => "implementing the work",
        Some("wrapping") => "wrapping the work up",
        Some("follow-up") => "following the work up",
        Some("investigating") => "finding out what was asked",
        Some(declared) => declared,
    }
}

/// Which Timeline Event the last session to run printed into, so the evidence
/// carries the tail of what it said — or `None` where no session has ever run.
///
/// Off the Timeline rather than off the sessions register, which is the one
/// place it could not be: what makes this a stall is that the register holds
/// nothing. The newest agent output is the nearest thing there is to a last
/// word, and on a Conversation whose session died it is where the reason is
/// written down.
///
/// A Timeline read per stalled Conversation, which is a read per Conversation
/// nothing is driving rather than per Conversation — the sweep asks this only
/// once it has one to raise about. [`crate::resume::refused`] asks it on the same
/// terms, having likewise found one to stop about.
pub(crate) async fn said_last(state: &AppState, conversation_id: i64) -> Option<i64> {
    let timeline = match store::timeline(&state.pool, conversation_id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading back what a stalled Conversation last had running failed");
            return None;
        }
    };

    timeline
        .iter()
        .rev()
        .find_map(|event| matches!(event.event, store::Event::AgentOutput(..)).then_some(event.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every state a stall can be found in says what was not being done, in its
    /// own words. The evidence is read on a phone, and "nothing is driving it"
    /// is only half an answer without what *it* was meant to be doing.
    #[test]
    fn each_driven_state_says_what_nobody_was_doing() {
        let states: Vec<State> = [
            "grilling",
            "implementing",
            "wrapping",
            "follow-up",
            "investigating",
        ]
        .into_iter()
        .map(State::named)
        .collect();

        let said: Vec<&str> = states.iter().map(driving).collect();

        assert_eq!(
            said,
            vec![
                "grilling the work",
                "implementing the work",
                "wrapping the work up",
                "following the work up",
                "finding out what was asked",
            ],
        );
    }

    /// And a state some other Process declares says its own id, there being
    /// nothing else to call it from inside a relay task — rather than the
    /// plain sentence, which would say nothing about the work at all.
    #[test]
    fn a_state_verkstead_does_not_ship_says_its_own_id() {
        assert_eq!(driving(&State::named("exporting")), "exporting");
    }

    /// The three states nothing drives have no work to name, and a sweep never
    /// reaches here for one — see [`sweep`].
    #[test]
    fn a_state_nothing_drives_says_the_plain_sentence() {
        assert_eq!(driving(&State::draft()), "driving the conversation");
        assert_eq!(driving(&State::done()), "driving the conversation");
        assert_eq!(driving(&State::closed()), "driving the conversation");
    }
}

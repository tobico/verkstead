//! The human stopping a Conversation on purpose: the two presses beside Close,
//! and what each of them costs.
//!
//! Resume's opposite number, and shaped the same way — one act, recomputed from
//! where the work now stands, that either does something or refuses by name. The
//! difference between the two presses is only what they are willing to wait for:
//!
//! - **Stop** pauses after the current task. Nothing new is started, whatever is
//!   running now runs to its own end, and the Conversation stops before the next
//!   launch. Pressed with nothing running, there is nothing to see out and it
//!   stops where it stands.
//! - **Force stop** ends what is running now and stops at once. The step is left
//!   wherever the session had got to, uncommitted work and all, because that is
//!   what stopping immediately means.
//!
//! Both are **deliberate** — see [`crate::stopping::Decided`] — so neither
//! is one a restart picks up unasked, and neither reaches a phone: the human is
//! the one person a notification about their own press would be telling nothing.
//! Both are undone by the one Resume, which recomputes what ought to be running
//! and starts it.
//!
//! Nothing here touches the Worktree, the branch, or a Question Set left
//! standing. A stop is driving stopping rather than work being thrown away —
//! that is Close, which is a different press and says so.

use anyhow::Result;
use verkstead_render::ConversationStopped;

use crate::AppState;
use crate::stopping::Decided;
use crate::store::{self, State};

/// Why the Notice says the run stopped, for each way of pressing.
///
/// The human's own words back to them, because that is the whole of the reason:
/// nothing failed, nothing was decided about the work, somebody pressed a
/// button. Written as the *how* half of a stop's Notice — see
/// [`crate::stopping::stop`].
const AFTER_THE_STEP: &str = "You pressed **Stop**, so the session that was running \
     was carried to its end and nothing was started after it.";
const NOTHING_RUNNING: &str =
    "You pressed **Stop**, and nothing was running to see out, so it stopped where it stood.";
const AT_ONCE: &str = "You pressed **Force stop**, so what was running was ended where it stood.";

/// Press Stop: pause after the current task.
///
/// Where a session is running, that session is left alone and the stop is
/// recorded for the run to find at its next launch — see [`asked`], which is
/// where it lands. Where none is, there is nothing to see out and the stop is
/// written now.
///
/// One being launched is one running: the launch has already asked whether it
/// may, so a stop written now would have a session come up behind it.
///
/// The session is what is asked about rather than the register of drivers, and
/// deliberately: a run between steps has a driver and no session, and what Stop
/// promises there is a Conversation that has already stopped rather than one
/// that stops when a poll loop next gets round to it.
pub(crate) async fn stop(state: &AppState, conversation_id: i64) -> Result<ConversationStopped> {
    let Some(standing) = standing(state, conversation_id).await? else {
        return Ok(ConversationStopped::NoSuchConversation);
    };

    let standing = match standing {
        Standing::Driven(standing) => standing,
        Standing::Refused(refusal) => return Ok(refusal),
    };

    if !state.sessions.working_or_underway(conversation_id) {
        by_hand(state, conversation_id, &standing, NOTHING_RUNNING).await?;

        return Ok(ConversationStopped::Stopped);
    }

    store::ask_to_stop(&state.pool, conversation_id).await?;

    tracing::info!(
        conversation_id,
        state = standing.stored(),
        "the human asked the run to stop after the step it is on",
    );

    Ok(ConversationStopped::Stopping)
}

/// Press Force stop: stop now, and end whatever is running.
///
/// The stop goes first and the ending second, which is the one thing here that
/// has to be that way round. A session ended by Verkstead advances nothing —
/// see [`crate::sessions::Ended::on_purpose`] — so the driver that was seeing it
/// out goes straight to its next launch, and what must be there when it looks is
/// the stop. Ending first would be a race with the very run being stopped.
///
/// One session, because a Conversation has one: [`crate::sessions::Sessions`]
/// keeps a session per Conversation and starting a second ends the first, so
/// ending the Conversation's is ending everything of its that runs — the
/// grilling included.
pub(crate) async fn force(state: &AppState, conversation_id: i64) -> Result<ConversationStopped> {
    let Some(standing) = standing(state, conversation_id).await? else {
        return Ok(ConversationStopped::NoSuchConversation);
    };

    let standing = match standing {
        Standing::Driven(standing) => standing,
        Standing::Refused(refusal) => return Ok(refusal),
    };

    by_hand(state, conversation_id, &standing, AT_ONCE).await?;

    state.sessions.end_launching_too(conversation_id).await;

    tracing::info!(
        conversation_id,
        state = standing.stored(),
        "the human stopped the run where it stood, and what was running was ended",
    );

    Ok(ConversationStopped::Stopped)
}

/// Whether a Stop the human pressed earlier is waiting to land, and the stop
/// that answers it where one is.
///
/// Asked in front of every launch, through [`crate::stopping::stopped`]: this
/// *is* the next launch the press asked to come before, so the stop is written
/// here and the launch does not happen.
///
/// `true` is *do not launch*, which is also what a store that will not answer
/// gets, for the reason [`crate::stopping::stopped`] reads its own failures that
/// way: what is on the other side of this is spending an account, and something
/// that cannot tell whether the human asked it to stop should wait. Nothing is
/// written down in that case — the sweep finds the Conversation standing still a
/// minute later and says so in its own words.
///
/// **The request is read twice**, and the second read is the one that decides:
/// the write goes through [`crate::stopping::stop_as_asked`], which asks again
/// inside the transaction it writes in. Between the two, a Steer or a Resume may
/// have taken the request back — and a stop written after that is one on the far
/// side of a press that undid it, stopping a run that has only just started.
/// Withdrawn is not a stop and not a reason to hold a launch, so it reads here
/// as `false`.
pub(crate) async fn asked(state: &AppState, conversation_id: i64) -> bool {
    match store::asked_to_stop(&state.pool, conversation_id).await {
        Ok(false) => return false,
        Ok(true) => {}
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether the human had asked the run to stop failed");
            return true;
        }
    }

    let standing = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation.state,
        Ok(None) => return true,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the Conversation the human asked to stop failed");
            return true;
        }
    };

    tracing::info!(
        conversation_id,
        state = standing.stored(),
        "the step the human asked to stop after has finished, so the run stops here",
    );

    match landing(state, conversation_id, &standing, AFTER_THE_STEP).await {
        Ok(store::Stopping::Withdrawn) => false,
        // Driven is only ever the stall sweep's answer, never a request's.
        Ok(store::Stopping::Stopped(_) | store::Stopping::Already | store::Stopping::Driven) => {
            true
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "a run the human stopped could not be recorded as stopped");
            true
        }
    }
}

/// Whether Stop and Force stop are worth offering: the Conversation is in a
/// state something ought to be driving, and it has not stopped already.
///
/// The rule the two buttons are drawn by, said once here so that the page and
/// the presses cannot come to different answers about it — the same job
/// [`crate::resume::ready`] does for the button beside them.
///
/// Nothing about what is running. A Conversation between one step and the next
/// is one to stop as much as a busy one: what Stop is for is the run, and the
/// run is what will launch the next session the moment it can.
pub(crate) fn ready(standing: &State, stopped: bool) -> bool {
    standing.declared().is_some() && !stopped
}

/// What a press finds when it arrives: a Conversation to stop, or the refusal to
/// answer with.
enum Standing {
    /// A Conversation to stop, by the state it stands in — which is what says
    /// what ought to have been happening.
    Driven(State),
    Refused(ConversationStopped),
}

/// The rule [`ready`] draws the buttons by, asked again as the press arrives —
/// which is the same order Resume does it in, and for the same reason: the page
/// was drawn a moment ago and the record is what decides.
///
/// `None` is a Conversation that is not there at all.
async fn standing(state: &AppState, conversation_id: i64) -> Result<Option<Standing>> {
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id).await? else {
        return Ok(None);
    };

    let stopped = store::stopped(&state.pool, conversation_id)
        .await?
        .is_some();

    Ok(Some(if !ready(&conversation.state, stopped) {
        Standing::Refused(if stopped {
            ConversationStopped::AlreadyStopped
        } else {
            ConversationStopped::NotDriven
        })
    } else {
        Standing::Driven(conversation.state)
    }))
}

/// Write the stop the human's press is, and forget the asking.
///
/// The ordinary stop with the ordinary evidence — what ought to have been
/// happening, why it is not, what git makes of the Worktree and the tail of what
/// the last session said. Nothing about a press deserves a Notice of its own
/// shape: the human reading this tomorrow wants what every other stop tells
/// them, and the reason line is what says this one was theirs.
///
/// The asking is forgotten whether or not a Notice was written. A Conversation
/// that had already stopped keeps the stop it has — there is one per
/// Conversation — and leaving the request behind either way would be a stop that
/// landed again on the far side of the next Resume.
async fn by_hand(
    state: &AppState,
    conversation_id: i64,
    standing: &State,
    how: &str,
) -> Result<()> {
    let stopped = crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        Decided::Human,
        crate::stalls::driving(standing),
        how,
        crate::stalls::said_last(state, conversation_id).await,
    )
    .await;

    store::forget_stop(&state.pool, conversation_id).await?;

    stopped?;

    Ok(())
}

/// And the stop a press made earlier lands as, which is [`by_hand`] with one
/// difference: the request is the condition of the write rather than the cue for
/// it — see [`crate::stopping::stop_as_asked`], and [`asked`], which is the one
/// caller.
///
/// The asking is forgotten by the write itself, in the transaction that wrote
/// it, so there is nothing to take away afterwards. Where nothing was written
/// there is nothing to take away either: a request that has been withdrawn is
/// already gone, and one on a Conversation that had stopped already is the
/// Resume's to clear along with the stop it belongs to.
async fn landing(
    state: &AppState,
    conversation_id: i64,
    standing: &State,
    how: &str,
) -> Result<store::Stopping> {
    crate::stopping::stop_as_asked(
        &state.pool,
        &state.nudges,
        conversation_id,
        Decided::Human,
        crate::stalls::driving(standing),
        how,
        crate::stalls::said_last(state, conversation_id).await,
    )
    .await
}

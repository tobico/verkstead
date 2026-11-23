//! Steer: the human saying where the work goes, from wherever it has got to.
//!
//! Two presses rather than one, and the gap between them is the point. Pressing
//! **Steer** stops the drive and writes a **pending steer** beside the
//! Conversation; the workbench draws that as the last item on the Timeline and
//! the form is its details pane, so the human composes over a Conversation
//! nothing is going to launch into — and over a workbench they can go on
//! reading, which is the whole of why the form came out of a window over it.
//! What they submit lands as the move.
//!
//! **The press stops it, and that is deliberate.** It is the ordinary Stop —
//! nothing new starts, and a session already running is left exactly where it
//! is — so the world the form is written against is the world the submit
//! arrives in. **Cancel leaves the Conversation stopped**, with Resume on
//! offer: the press is what froze it, and unfreezing is a press of its own
//! rather than something a dismissed form does behind the human's back. What
//! Cancel posts is nothing but the pending steer's deletion — a steer that
//! decided nothing is no Event, and the stop's own Notice already says the
//! human pressed.
//!
//! **One pending steer per Conversation, and the second press finds the
//! first.** A Conversation already carrying a half-written form is not one to
//! start another beside, so the second press stops nothing a second time and
//! writes no second row: it says where the form is, and the page goes there.
//! See [`store::open_pending_steer`], which answers which of the two happened.
//!
//! **The form keeps itself on that row as it is typed**, which is what makes
//! the item something to come back to: a steer that takes an afternoon is
//! written the way anything long is written — coming and going, on whichever
//! device is to hand. [`save`] is the whole form in one act, the draft Brief's
//! shape down to the pause the pane keeps before it posts, and it is refused by
//! name where there is nothing left to save into: a submit or a cancel from
//! another device landing mid-edit is the commonest thing that happens to a
//! form sitting open. What the Conversation's view hands back is that same form
//! — see [`filled`] — so the pane is prefilled from the row rather than opened
//! empty.
//!
//! **What the rest of the workbench does about a pending steer.** **Resume** is
//! the opposite decision, so a press that starts something takes the row with
//! it and a refused one leaves it — see [`crate::resume`]. **Close** takes it
//! in the transaction that closes the Conversation, the way it shuts every Set
//! it finds open: a form asking where the work goes next is about work that is
//! over. **Stop** and **Force stop** leave it alone, both being about the run
//! rather than about the move — the run is already stopped, and neither press
//! decides anything about where the work is headed. And a pending steer
//! **waits on the human**: it joins the one rule the sidebar disc and the
//! status button's *Waiting on you* are read from, beside an open Set and a
//! stop nobody chose — see `store::waiting`. It raises no notification, the
//! press being the human's own.
//!
//! **What ends that session is the submit rather than the press.** One Worktree
//! holds one agent, so the session a steer starts takes the Worktree from
//! whatever is still in it — see [`crate::lending`]'s launch, which waits for
//! a session that cannot be displaced and ends one that can. So a steer into a
//! target something runs in ends what was running, at once or once a review
//! waiting on an ask has finished; a steer into Done launches nothing and ends
//! nothing. **Interrupt current task** is what ends it where it stands instead:
//! the wait saved in the first case, and the only ending there is in the second.
//!
//! **Every state is a source.** Unlike every other move here, a steer answers to
//! no rung of the ladder: a draft nothing has run in, a run in flight and a
//! Conversation Verkstead has finished with are all somewhere to be steered
//! from. What the targets are is [`SteerTarget`]'s to say, and it is the short
//! list — the states work is *done in*, with Draft and Closed left out because
//! each has a way in of its own, and Follow-up in because a steer is the only
//! way into it at all. So every refusal here is about the *target*: work that
//! cannot be set going from what the record holds.
//!
//! **What is missing is made again**, and the further from a running state the
//! source is the more of it there is to make. A Worktree whose directory has
//! gone is checked out afresh from the branch, exactly as a pressed Resume does
//! it — the branch holds everything that was committed, and a Conversation stuck
//! behind a deleted directory is the very thing this button is for. A closed
//! Conversation kept its branch and lost its Worktree, so it gets one back on
//! the branch. And a Draft has neither, so the branch is cut where a grill start
//! would have cut it: off the base the human fixed, resolved at this moment, and
//! under a name settled the way a grill start settles one — a name Verkstead
//! invented that some repository already answers to is swapped for a free one
//! rather than worked over, that branch being somebody else's.
//!
//! **Every companion checkout the record says is missing is made again too**,
//! beside the Conversation's own, because the two sources with nothing on disk
//! have companions with nothing on disk: a Draft's were recorded on the setup
//! card and never checked out, and a Conversation steered back out of Closed had
//! its directories removed and its rows forgotten while its branches were kept.
//! Without this either would reach a running state with companions the sandbox
//! skips in silence — a session quietly missing the repository it was given. See
//! [`plan`], which is the one place any of it is decided, and [`make`], which is
//! the one place any of it is created.
//!
//! **And an archived Conversation is put back on the sidebar.** Only a Closed
//! Conversation is ever archived, and a steer out of one is the work starting
//! again, so the archive row goes with the move — into any target, Done
//! included, and an Investigating that ends by going back to Closed lands there
//! on the sidebar, putting it away again being the human's press. It is the
//! store's to do rather than this module's, in the steer's own transaction: the
//! Cleanup trims and deletes by that row alone, so a row outliving the state it
//! was written beside would trim a live Conversation under its session. Nothing
//! is announced for it beyond the steer's own nudge, which redraws the list.
//!
//! **And a steer may widen the set it works alongside, and open a row of it
//! up.** The form's companion section puts another registered Repo in and ticks
//! a read-only one up to read-write, and the steer checks each out as part of
//! the move: fetch, resolve, cut or detach, bind — the grill start's shape,
//! including the fetch this deliberately skips for the Conversation's own
//! repository, a companion joining now being new work rather than an old
//! checkout being put back. An upgrade is fresh for that reason and not pinned:
//! the commit its detached checkout stands at is where that repository was when
//! the Conversation started, and its branch is cut from where the base stands
//! at the steer instead. The detached directory is then replaced, one companion
//! being one checkout.
//!
//! **One direction, and never the other.** Nothing here removes a companion or
//! narrows one, and the payload cannot spell either: what a session was once
//! given is never taken back mid-Conversation.
//!
//! **And a steer back into work may find somebody else on the pull request.**
//! There is one *open* Conversation per pull request — see ADR-0020 — so a
//! Conversation closed to make way for a Review or a Fix Merge Issues, or closed
//! by hand long before, is steered back onto a pull request that has been taken
//! over since. Into a state something runs in, that is asked about before any
//! checkout is planned: a holder that has finished with it is closed by the
//! ordinary Close and the steer carries on, one already Closed or Archived has
//! nothing to give up, and one still at work refuses the steer and leads there.
//! The branch is the whole reason for it — git holds one checkout per branch, so
//! a steer onto a branch somebody is standing on answered *git would not make the
//! worktree*, which is the refusal with nothing in it for the human to correct,
//! and here there was something. A close discards what was uncommitted,
//! so that is asked about first and nothing else is, exactly as at the take-up.
//! Into Done nothing runs and nothing is asked. See [`giving_way`].
//!
//! **Stacks are not walked here.** A steer is about the Conversation's own pull
//! request; the neighbours above and below it are a Fix Merge Issues start's to
//! clear.
//!
//! **The record is two Events, a Pairing and whatever was made.** The Steer is
//! the human's — *I moved this* — the machine's plain Moved line stands under
//! it, which is the order the moment happened in, and beside them go the Pairing
//! the form settled and the Worktree and base commit the steer had to make:
//! steering re-settles what runs the work rather than picking for one session.
//! The Steer carries what was written with it, too: an instruction, or the brief
//! a follow-up is opened on, is the Event's own body, so reading it back is
//! reading the job that was set. See [`store::steer_conversation`], which writes
//! all of it in one transaction.
//!
//! **What each target starts is the ordinary recompute.** Into Grilling it is a
//! fresh grilling on the round's own Brief, primed with the digest of what has
//! already been answered where the human asked for it — which is
//! [`crate::grillings::again`], the relaunch a pressed Resume makes, reused
//! rather than forked. Into Implementing it is one of two things: the next step
//! read off the branch — the backlog's own answer to what is next, or the
//! roadmap it has written, which is [`crate::runner::implementing_again`], the
//! same relaunch — or, where the human wrote one, the instruction itself, in a
//! session that drives the Conversation and hands the pipeline on when it is
//! done; see [`crate::activities::one_session::instructed`]. One or the other
//! and never neither: an instruction is required exactly where nothing stands
//! to be carried on, which is what [`standing`] answers. Into Wrapping it is
//! the wrap-up's own watchers over whatever the branch now holds, with the fix
//! attempts forgotten, which is what that press does there. Into Follow-up it
//! is a session on the follow-up skill, started on the brief the human wrote
//! and required to have one — see [`crate::activities::follow_up_rounds::run`].
//! Into Done there is nothing to start at all.
//!
//! Nothing is reverted, reset or stashed, here or anywhere a stop is written:
//! the Worktree is left exactly as whatever was running left it.

use std::path::{Path, PathBuf};

use verkstead_render::{
    CompanionAddition, CompanionMode, CompanionUpgrade, ConversationSteered, ProfileChoice,
    SteerBrief, SteerCancelled, SteerCompanionRefusal, SteerForm, SteerOpened, SteerRow,
    SteerSaved, SteerSubmission, SteerTarget,
};
use verkstead_schema::{Direction, Nudge};

use crate::AppState;
use crate::grillings::Digest;
use crate::profiles::Unlisted;
use crate::store::{self, Conversation, Role, Settling, State};

/// Press Steer: stop the drive and open the pending steer the form is written
/// on.
///
/// The ordinary Stop, through the ordinary press — see [`crate::stops::stop`],
/// which writes the stop where nothing is running and records the request to
/// stop where something is. Its refusals are not this press's refusals: a
/// Conversation that has already stopped is already still, and one in a state
/// nothing drives never had a drive to stop. Both are a form that opens.
///
/// **The pending steer is what the form is drawn on**, and it is the server's
/// rather than the device's: it survives a reload, it is found from the next
/// device the human picks up, and the workbench draws it as the last item on
/// the Timeline until the submit or the cancel takes it away. See
/// [`store::open_pending_steer`].
///
/// **A second press writes nothing and stops nothing a second time.** A
/// Conversation already carrying one is one somebody is part-way through
/// steering, so the press says where that form is and the page goes to it. The
/// stop above it is made either way and is the same stop: a Conversation that
/// stopped at the first press has nothing left for the second to stop.
///
/// Which of the two presses it was is nothing the page asks — either way it
/// goes to the item at the end of the Timeline — so it is said in the log and
/// nowhere else. And what was running is not said at all: the item may sit open
/// for hours, so the **Interrupt current task** tick follows the live
/// Conversation rather than the moment of the press.
pub(crate) async fn click(state: &AppState, conversation_id: i64) -> anyhow::Result<SteerOpened> {
    // The press and the read in one: the insert selects from `conversations`,
    // so what says there is no Conversation to steer is the row not landing
    // rather than a look before it. See [`store::open_pending_steer`].
    let already = match store::open_pending_steer(&state.pool, conversation_id).await? {
        store::Pending::NoSuchConversation => return Ok(SteerOpened::NoSuchConversation),
        store::Pending::Standing => true,
        store::Pending::Opened => false,
    };

    let stopped = crate::stops::stop(state, conversation_id).await?;

    tracing::info!(
        conversation_id,
        ?stopped,
        already,
        "the human is steering a Conversation, so the drive has stopped while they compose",
    );

    Ok(SteerOpened::Opened)
}

/// Save the form onto the pending steer: what the pane posts as it is typed.
///
/// **The whole form in one act**, which is what keeps the row a thing somebody
/// could have been looking at: the pane sends what is on the screen rather than
/// the field that moved, so the row is never the target of one keystroke beside
/// the instruction of another. See [`store::save_pending_steer`], which writes
/// the companion rows the same way, and the pane in `web/src/workbench/Steer.tsx`,
/// which puts every field through one keeper for the same reason.
///
/// **Both refusals are permanent, and that is what the pane needs of them.** A
/// Conversation that is gone does not come back and a pending steer that was
/// submitted or cancelled is not reopened, so a field told either of them stops
/// saving and says so rather than asking again on every pause. Which is also
/// why they are two rather than one: what the human should go and look at
/// differs, and a steer somebody decided from their phone is much the commoner.
///
/// Nothing is logged. A save is a pause in somebody's typing rather than an act
/// on the Conversation, and a line per sentence would bury the ones that are.
pub(crate) async fn save(
    state: &AppState,
    conversation_id: i64,
    form: &SteerForm,
) -> anyhow::Result<SteerSaved> {
    if store::load_conversation(&state.pool, conversation_id)
        .await?
        .is_none()
    {
        return Ok(SteerSaved::NoSuchConversation);
    }

    if !store::save_pending_steer(&state.pool, conversation_id, &held(form)).await? {
        return Ok(SteerSaved::NoPendingSteer);
    }

    Ok(SteerSaved::Saved)
}

/// The form as the record keeps it, out of the form as the wire carries it.
///
/// The two vocabularies held to each other, which is what every pair here needs
/// between them — see [`target`] for the states and [`mode`] for how far into a
/// companion the work reaches.
fn held(form: &SteerForm) -> store::PendingForm {
    store::PendingForm {
        target: form
            .target
            .and_then(|picked| target(picked, form.state.as_deref())),
        brief: form.brief.clone(),
        digest: form.digest,
        instruction: form.instruction.clone(),
        follow_up: form.follow_up.clone(),
        investigation: form.investigation.clone(),
        pairing: form.pairing.as_ref().map(|picked| store::PendingPairing {
            profile_id: picked.profile_id.clone(),
            model: picked.model.clone(),
        }),
        interrupt: form.interrupt,
        added: form
            .added
            .iter()
            .map(|addition| store::PendingAddition {
                repo_id: addition.repo_id,
                mode: mode(addition.mode),
                base_ref: addition.base_ref.clone(),
                branch: addition.branch.clone(),
            })
            .collect(),
        upgraded: form
            .upgraded
            .iter()
            .map(|upgrade| store::PendingUpgrade {
                repo_id: upgrade.repo_id,
                branch: upgrade.branch.clone(),
            })
            .collect(),
    }
}

/// And the same read the other way, for the Conversation's own view: the form
/// the pane is prefilled from.
///
/// A target nothing can be steered into reads as none picked — no form could
/// have been left on one, [`steered`] being what wrote the row in the first
/// place — which is what a form nobody has answered yet holds anyway.
pub(crate) fn filled(form: store::PendingForm) -> SteerForm {
    SteerForm {
        // The state's own id where the target is one a Process declared
        // itself, and nothing for Verkstead's own rows — which is the field's
        // own rule, read the way [`held`] wrote it.
        state: form
            .target
            .as_ref()
            .filter(|state| steered(state) == Some(SteerTarget::Declared))
            .map(|state| state.stored().to_owned()),
        target: form.target.as_ref().and_then(steered),
        brief: form.brief,
        digest: form.digest,
        instruction: form.instruction,
        follow_up: form.follow_up,
        investigation: form.investigation,
        pairing: form.pairing.map(|picked| ProfileChoice {
            profile_id: picked.profile_id,
            model: picked.model,
        }),
        interrupt: form.interrupt,
        added: form
            .added
            .into_iter()
            .map(|addition| CompanionAddition {
                repo_id: addition.repo_id,
                mode: reaching(addition.mode),
                base_ref: addition.base_ref,
                branch: addition.branch,
            })
            .collect(),
        upgraded: form
            .upgraded
            .into_iter()
            .map(|upgrade| CompanionUpgrade {
                repo_id: upgrade.repo_id,
                branch: upgrade.branch,
            })
            .collect(),
    }
}

/// Cancel the pending steer: take the form away and leave the Conversation
/// exactly as the press left it.
///
/// Stopped, with Resume on offer. The press is what froze the Conversation and
/// unfreezing is a press of its own, so nothing here clears the stop and
/// nothing here launches anything — the human who wants it going again presses
/// Resume, which is the opposite decision said out loud.
///
/// And nothing is posted to the Timeline. A steer that decided nothing is no
/// Event, and the stop's own Notice already says a human pressed: a line saying
/// they then changed their mind is the record keeping score of somebody
/// thinking.
///
/// Nothing to cancel is [`SteerCancelled::Cancelled`] all the same — a cancel
/// landing behind a submit, or behind another device's cancel, has got what it
/// asked for. What is refused by name is a Conversation that is not there.
pub(crate) async fn cancel(
    state: &AppState,
    conversation_id: i64,
) -> anyhow::Result<SteerCancelled> {
    if store::load_conversation(&state.pool, conversation_id)
        .await?
        .is_none()
    {
        return Ok(SteerCancelled::NoSuchConversation);
    }

    let discarded = store::discard_pending_steer(&state.pool, conversation_id).await?;

    tracing::info!(
        conversation_id,
        discarded,
        "the human has cancelled a steer, so the Conversation is left stopped",
    );

    Ok(SteerCancelled::Cancelled)
}

/// Submit the form: move the Conversation where the human said, and record that
/// they said it.
///
/// In order: refuse what cannot be done at all; work out every checkout the
/// work needs and has not got, without making any of it; end what is running
/// where **Interrupt current task** was ticked; make those checkouts and replace
/// the ones they take the place of; clear the stop the click left; move the
/// Conversation, recording the Steer, the Brief, the Pairing, the companions —
/// the ones that came in and the ones that were opened up — and what was just
/// made as one act; and then start whatever the target needs starting.
///
/// **Every question goes first**, before anything is ended, rebuilt or cleared —
/// the ones asked of the record and the ones asked of git alike. The browser is
/// holding the request open for the answer, and a refusal that had already ended
/// somebody's session would be a press that half happened. See [`refusal`],
/// which is every one asked of the record alone, [`additions`] and [`upgrades`],
/// which are what the record is asked about the companion section's two halves,
/// [`giving_way`], which is who else is on this Conversation's pull request, and
/// [`plan`], which asks git everything a directory turns on and makes none of it.
/// What is after them either happens or is a failure.
///
/// **With one act between the questions and the making**, and it is the one thing
/// here that moves another Conversation: a holder that has finished with this
/// pull request is closed to make way, because git holds one checkout per branch
/// and the checkout this steer is about to make is on that branch. It goes after
/// [`plan`] and before [`make`] — every refusal that costs nobody their
/// Conversation is asked in front of it, and what a close would discard has been
/// asked about in front of all of them. A refusal reached past it is said on the
/// log rather than undone; see [`refused_having_made_way`].
///
/// The stop goes before the move rather than after, because what it is in front
/// of is the launch: a run does not advance past a stop — see
/// [`crate::stopping::stopped`] — so anything started behind one would find the
/// Conversation stopped and start nothing. Into Done there is nothing to start,
/// and the stop is cleared all the same: a Conversation Verkstead has finished
/// with wearing *blocked on you* would be a word with nothing behind it to
/// answer.
pub(crate) async fn submit(
    state: &AppState,
    conversation_id: i64,
    submission: &SteerSubmission,
) -> anyhow::Result<ConversationSteered> {
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id).await? else {
        return Ok(ConversationSteered::NoSuchConversation);
    };

    // A Declared row with no state named is a body no form could have sent —
    // see [`target`] — so it is the refusal every unsteerable target gets.
    let Some(target) = target(submission.target, submission.state.as_deref()) else {
        return Ok(ConversationSteered::NotSteerable {
            state: submission.state.clone().unwrap_or_default(),
        });
    };

    if let Some(refusal) = refusal(state, &conversation, submission).await? {
        return Ok(refusal);
    }

    // Close, which is Verkstead's and on every form: the ordinary Close, which
    // takes the pending steer with it.
    if submission.target == SteerTarget::Close {
        crate::conversations::close(state, conversation_id).await?;

        tracing::info!(
            conversation_id,
            "the human closed a Conversation from the Steer form"
        );

        return Ok(ConversationSteered::Steered);
    }

    // And the mark of the declared state it goes into, where it is one.
    let marked = declared_mark(state, &conversation, submission);
    let written = marked.and_then(|mark| written(submission, mark.brief));

    // Taken before the Worktree is touched and held across the spawn, which is
    // what [`crate::resume`] does with its own and for the same reason: from
    // here until something is registered the Conversation is being driven with
    // nothing on the register, and a stall sweep that looked in between would
    // read it as standing still and stop it all over again. Dropped on every
    // path out that does not launch — which is what leaving it to the `?` and
    // the early returns does.
    let driving = state.drivers.driving(conversation_id);

    // Which registered Repos the form named, read back as rows and held against
    // what the Conversation already has — and then everything git is asked about
    // a directory: what has to be made, and whether any of it can be.
    //
    // Both in front of the interrupt below, which is what makes a steer refused
    // for a companion a press that did not happen: no directory, no branch, no
    // row, nothing ended and no stop cleared. The registration above is dropped
    // on each of these by the early return.
    let added = match additions(state, &conversation, submission).await? {
        Additions::Refused(refusal) => return Ok(refusal),
        Additions::Ready(added) => added,
    };

    // And which of the companions it already has are being opened up, read back
    // as the rows they will become: read-write, with the branch the form typed
    // or mirroring where it typed none.
    let opened = match upgrades(state, &conversation, submission).await? {
        Upgrades::Refused(refusal) => return Ok(refusal),
        Upgrades::Ready(opened) => opened,
    };

    // And who else is on this Conversation's pull request, which is the last
    // question asked of the record and the last one asked before git is asked
    // anything: there is one *open* Conversation per pull request, and a
    // Conversation steered back into work may find the pull request it is on has
    // been taken over since — see [`giving_way`], which is the whole of that
    // reading.
    let giving_way = match giving_way(state, &conversation, submission.target).await? {
        GivingWay::Refused(refusal) => return Ok(refusal),
        GivingWay::Ready(holder) => holder,
    };

    // And the one thing a close cannot give back: a Worktree goes by force, so
    // whatever was left uncommitted in it goes with it. That is what the human is
    // asked about and it is the only thing they are asked about — see ADR-0020 —
    // so a holder whose checkouts are clean is closed without a word, and one
    // that is holding something stops the submit until a submit that names it
    // says to go ahead. The pending steer stands either way, a stopped submit
    // being a press that did not happen.
    let holding = crate::conversations::to_lose(&giving_way, &submission.discarding).await;

    if !holding.is_empty() {
        return Ok(ConversationSteered::WouldDiscard {
            uncommitted: holding,
        });
    }

    let planned = match plan(state, &conversation, submission.target, &added, &opened).await? {
        Planning::Refused(refusal) => return Ok(refusal),
        Planning::Ready(planned) => planned,
    };

    // The way made, now that everything that could refuse this steer without
    // moving anything has been asked: the holder closed by the ordinary Close,
    // and its branch kept for this Conversation's own Timeline.
    //
    // After [`plan`] and before [`make`], which is where the close is *needed*:
    // git holds one checkout per branch, so a steer onto a branch somebody is
    // still standing on would be refused all over again as
    // [`ConversationSteered::WorktreeRefused`] — the refusal the way back was
    // written for. Planning asks git nothing this changes the answer to, and
    // leaving the close behind it is one more refusal that costs nobody their
    // Conversation.
    let mut made_way = None;

    for holder in giving_way {
        made_way = crate::conversations::close_to_make_way(state, holder).await?;
    }

    if submission.interrupt {
        // Ended rather than force-stopped, because the stop is already written:
        // the click wrote one, or recorded the request that the next launch
        // turns into one. A session Verkstead ended advances nothing — see
        // [`crate::sessions::Ended::on_purpose`] — so what was following it
        // reads its ending as the ending it is, and what it leaves in the
        // Worktree is left there.
        //
        // Here rather than left to the launch, which is what ends it otherwise
        // and which cannot end every session: a review waiting on an ask holds
        // the Worktree against being displaced, and into Done nothing launches
        // at all. This is the one ending that answers to neither.
        state.sessions.end(conversation_id).await;

        tracing::info!(
            conversation_id,
            "the steer's Interrupt was ticked, so the session running was ended where it stood",
        );
    }

    // From here to the record naming what this makes, as a grill start holds it
    // and for its reason: a directory made and not yet recorded is one the sweep
    // of orphaned worktrees would read as nobody's. See
    // [`crate::AppState::checkouts`].
    let making = state.checkouts.lock().await;

    // And from here on a refusal is one reached over a close that has already
    // happened, which is a thing to say rather than a thing to undo — see
    // [`refused_having_made_way`].
    let refused = |refusal| refused_having_made_way(refusal, conversation_id, made_way.as_deref());

    let made = match make(planned).await? {
        Making::Refused(refusal) => return Ok(refused(refusal)),
        Making::Ready(made) => made,
    };

    clear(state, conversation_id).await?;

    let instruction = instruction(submission);
    let follow_up = follow_up(submission);
    let investigation = investigation(submission);

    // A declared state's round brief lands as a Brief, as a grilling's does;
    // the rest of what it takes is the Steer Event's own body.
    let round = marked
        .filter(|mark| mark.brief == crate::plugins::manifest::process::Brief::Round)
        .and(written);
    let written = written.filter(|_| round.is_none());

    // The rows the added companions become, borrowed off what was read back
    // above rather than off the submit: an empty branch name is *mirroring* and
    // a whitespace base is the rule, and both were settled once already.
    let joining: Vec<store::Joining<'_>> = added
        .iter()
        .map(|companion| store::Joining {
            repo_id: companion.repo.id,
            mode: companion.mode,
            base_ref: companion.base_ref.as_deref(),
            branch: &companion.branch,
        })
        .collect();

    // And the rows the opened companions become, borrowed the same way: the
    // branch each was given, mirroring where the field was left empty.
    let opening: Vec<store::Opening<'_>> = opened
        .iter()
        .map(|companion| store::Opening {
            repo_id: companion.repo.id,
            branch: &companion.branch,
        })
        .collect();

    // The name the work is on, which this steer settled: the one the
    // Conversation was carrying, or another invented one where a repository
    // already answered to that. The record catches up before anything is
    // written against it — see [`crate::conversations::name_to_cut`].
    let branch = made
        .branch
        .clone()
        .unwrap_or_else(|| conversation.branch.clone());

    if branch != conversation.branch {
        store::reinvent_branch(&state.pool, conversation_id, &branch).await?;
    }

    let said = announced(&added, &opened, &branch, made_way.as_deref());

    let settling = settling(state, &conversation, submission);

    // And what every checkout the session may write in already holds, for the
    // targets whose ending has to put them back to it: every state its Process
    // marks as a **detour**, which is the mark that says the Conversation comes
    // back to where it was steered from and so that whatever was written in
    // there is in the way the moment it is over (ADR-0030, *Process*). The five
    // Verkstead ships mark their Investigating, which is the target this used to
    // name on its own; a plugin's Process marks its own.
    //
    // Read here — after `make`, so a checkout this steer cut or rebuilt reads
    // clean, and before anything is started in any of them — and written down
    // beside the Event, because by the time the ending wants it the detour has
    // been writing in there for hours. See [`crate::investigations::tidied`],
    // which is what reads it back, for a declared detour as for an
    // investigation.
    let detour = crate::processes::of(state, &conversation.process)
        .and_then(|loaded| crate::processes::mark(&loaded, target.stored()))
        .is_some_and(|mark| mark.detour);

    let scratch = match detour {
        true => already_held(&conversation, &added, &opened).await,
        false => Vec::new(),
    };

    let scratch: Vec<store::Scratch<'_>> = scratch
        .iter()
        .map(|(repo_id, paths)| store::Scratch {
            repo_id: *repo_id,
            paths,
        })
        .collect();

    // Both read off the target's own manifest, which is where what a state does
    // is written (ADR-0030, *Process*): a steer into the state that runs the
    // Interview opens a round, and one into the state that wraps up reads the
    // branch afresh.
    let opens_a_round = crate::processes::runs(
        state,
        &conversation.process,
        target.stored(),
        crate::processes::INTERVIEW,
    );
    let wraps_up = crate::processes::runs(
        state,
        &conversation.process,
        target.stored(),
        crate::processes::WRAP_UP,
    );

    let steer = store::Steer {
        target: target.clone(),
        opens_a_round,
        wraps_up,
        pairings: &settling,
        brief: brief(submission).or(round),
        // Whichever of the three the target takes, all of them landing in the
        // one place: the Steer Event's own body is what the human wrote to steer
        // it with, whatever field the form drew it in.
        instruction: instruction.or(follow_up).or(investigation).or(written),
        direction: directing(&conversation, instruction),
        worktree: made.worktree.as_deref(),
        base: made.base_commit.as_deref().map(|commit| store::Base {
            commit,
            named: made.base_ref.as_deref(),
        }),
        companions: &joining,
        opened: &opening,
        checkouts: &made.checkouts,
        said: said.as_deref(),
        // And the rest of the form, for the record beside the Event. As the
        // form *sent* it rather than as [`settling`] read it: what this is is
        // what the human picked, and the pick that changed nothing about the
        // Conversation is still the pick they made. The ticks the same way —
        // the digest is what primes a grilling and means nothing under another
        // target, and the record keeps what the box said rather than what the
        // target made of it.
        recorded: store::Recorded {
            digest: submission.digest,
            interrupt: submission.interrupt,
            pairing: submission
                .pairing
                .as_ref()
                .map(|choice| store::PickedPairing {
                    profile_id: &choice.profile_id,
                    model: &choice.model,
                }),
        },
        scratch: &scratch,
    };

    match store::steer_conversation(&state.pool, conversation_id, steer).await? {
        store::Steering::NoSuchConversation => {
            return Ok(refused(ConversationSteered::NoSuchConversation));
        }
        store::Steering::NoSuchProfile => return Ok(refused(ConversationSteered::NoSuchProfile)),
        store::Steering::Steered => {}
    }

    // Recorded, so the sweep would keep them. What follows is a launch, and
    // holding a lock across one would hold every other start behind it.
    drop(making);

    match submission.target {
        // A grilling from the beginning, which is the only kind there is: an
        // interview lives in the session having it, so there is never one to
        // pick up. What that session is primed with is the round's own Brief —
        // the one the form just wrote, or the one that was already there — and
        // the digest of everything answered where the human asked for it. See
        // [`crate::grillings::again`], which is the same launch a pressed Resume
        // makes and which holds the registration until its session has one.
        SteerTarget::Grilling => {
            tokio::spawn(crate::grillings::again(
                state.clone(),
                conversation_id,
                driving,
                match submission.digest {
                    true => Digest::Prime,
                    false => Digest::Skip,
                },
            ));
        }

        // One of two, and which of them is what the human wrote rather than
        // anything read off the branch.
        //
        // Nothing here can come to nothing either way: [`standing`] has already
        // refused a steer with neither an instruction nor anything to carry on,
        // which is the reading this one is the second of.
        SteerTarget::Implementing => match instruction {
            // A session started on the instruction, driving the Conversation
            // while it runs and handing the pipeline on from whatever the
            // branch then holds. See
            // [`crate::activities::one_session::instructed`], which is what
            // makes this a driver rather than an errand standing beside the
            // work.
            Some(instruction) => {
                tokio::spawn(crate::activities::one_session::instructed(
                    state.clone(),
                    conversation_id,
                    instruction.to_owned(),
                    driving,
                ));
            }

            // Or the next step read off the branch, which is the direction's to
            // say: the backlog's own answer to what is next, or the roadmap the
            // branch has written. Exactly what a pressed Resume does for an
            // implementing Conversation, reused rather than forked — see
            // [`crate::runner::implementing_again`], which reads the branch
            // again for itself a moment after this and holds the registration
            // until its session has one.
            //
            // **Told it is a steer**, which is the one thing the two of them do
            // not share: a way back in carries a session cut off part way
            // through on, and a steer is the human saying what is to happen
            // instead. [`clear`] above has already spent whatever conversation
            // was standing to be carried on, and this is what stops a fresh row
            // being written in its place — see [`crate::runner::Again`].
            None => {
                tokio::spawn(crate::runner::implementing_again(
                    state.clone(),
                    conversation_id,
                    driving,
                    crate::runner::Again::ASteer,
                ));
            }
        },

        // The wrap-up's five watchers over the top of whatever the branch now
        // holds, with the fix attempts forgotten: exactly what a pressed Resume
        // does for a wrapping Conversation, reused rather than forked. Each of
        // the five decides for itself whether there is anything left to do, so
        // there is nothing here that can come to nothing.
        SteerTarget::Wrapping => {
            let state = state.clone();

            tokio::spawn(async move {
                // Held until the five watchers have registrations of their own,
                // which is what [`crate::wrapping::watching`] takes as it spawns
                // them: dropping first would leave a moment where a sweep could
                // find the Conversation undriven all over again.
                let _driving = driving;

                crate::wrapping::afresh(state, conversation_id).await;
            });
        }

        // A session on the follow-up skill, started on the brief the human
        // steered with — which is required, so [`refusal`] has already made
        // sure there is one and this cannot come to nothing. See
        // [`crate::activities::follow_up_rounds::run`], which is what drives
        // the Conversation while it runs.
        SteerTarget::FollowUp => match follow_up {
            // Read back off the Steer Event by the Activity rather than handed
            // in, which is written by now.
            Some(_) => {
                tokio::spawn(crate::activities::follow_up_rounds::run(
                    state.clone(),
                    conversation_id,
                    driving,
                ));
            }

            // Refused above, so nothing reaches here. Said rather than
            // unwrapped — a panic in a handler is a request the browser is left
            // holding — and nothing is refused at this end: the move is written
            // by now, and an answer saying it was refused would be an answer
            // about a Conversation that had already moved. What is left is a
            // Conversation nothing is driving, which the stall sweep says out
            // loud a minute later.
            None => {
                tracing::error!(
                    conversation_id,
                    "a steer into Follow-up got past the refusals with no brief, so nothing \
                     was started",
                );

                drop(driving);
            }
        },

        // And a session on the investigating skill, started on the question the
        // human wants found out — which is required, so [`refusal`] has already
        // made sure there is one and this cannot come to nothing. See
        // [`crate::activities::follow_up_rounds::investigating`], which drives
        // the Conversation while it runs.
        SteerTarget::Investigating => match investigation {
            Some(brief) => {
                tokio::spawn(crate::activities::follow_up_rounds::investigating(
                    state.clone(),
                    conversation_id,
                    crate::investigations::Investigation::opening(brief.to_owned()),
                    driving,
                ));
            }

            // Refused above, so nothing reaches here — said rather than
            // unwrapped, exactly as the follow-up's own impossible case is.
            None => {
                tracing::error!(
                    conversation_id,
                    "a steer into Investigating got past the refusals with no brief, so \
                     nothing was started",
                );

                drop(driving);
            }
        },

        // And nothing at all: a steer into Done is the move alone.
        SteerTarget::Done => drop(driving),

        // A declared state's Activity, run by the Process engine, which reads
        // what was written under the steer back off the record — see
        // [`crate::processes::run`].
        SteerTarget::Declared => {
            tokio::spawn(crate::processes::run(
                state.clone(),
                conversation_id,
                driving,
            ));
        }

        // Closed above, before anything was made.
        SteerTarget::Close => drop(driving),
    }

    state.nudges.announce(Nudge::Conversation {
        conversation: conversation_id,
    });

    tracing::info!(
        conversation_id,
        was = conversation.state.stored(),
        target = target.stored(),
        interrupted = submission.interrupt,
        "the human steered a Conversation",
    );

    Ok(ConversationSteered::Steered)
}

/// Who has to make way for this steer, or the refusal that says nobody will.
///
/// **The rule read the other way round.** A take-up is pointed at a pull request
/// that is already somebody's; a steer takes a Conversation back to the pull
/// request that is *its own* and may find somebody else there — closed to make way
/// for a Review or a Fix Merge Issues, or closed by hand long before, and steered
/// back into work while the Conversation that took it over is still on it. One
/// open Conversation per pull request either way: see ADR-0020, and
/// [`crate::conversations::making_way`], which is the one reading of a holder's
/// state that both doors ask.
///
/// **A steer into Done asks none of it.** Nothing runs there and nothing is
/// checked out, so there is no branch to want and nobody to want it from — see
/// [`SteerTarget::runs`], which is the same question the rest of this form's shape
/// follows.
///
/// **Nor does a Conversation on no pull request**, which is most of them: there
/// is nothing for a second Conversation to be on.
///
/// **And stacks are not walked here.** A steer is about the Conversation's own
/// pull request; the neighbours above and below are a Fix Merge Issues start's to
/// clear, which is what walks the chain and why.
///
/// Nothing is closed. What comes back is the holder to close, and the close itself
/// waits until what it would discard has been asked about — see
/// [`crate::conversations::to_lose`].
async fn giving_way(
    state: &AppState,
    conversation: &Conversation,
    target: SteerTarget,
) -> anyhow::Result<GivingWay> {
    if !target.runs() {
        return Ok(GivingWay::Ready(Vec::new()));
    }

    let Some(held) =
        store::pull_request(&state.pool, conversation.id, conversation.repo.id).await?
    else {
        return Ok(GivingWay::Ready(Vec::new()));
    };

    let Some(other) = store::other_conversation_on_pull_request(
        &state.pool,
        conversation.repo.id,
        held.number,
        conversation.id,
    )
    .await?
    else {
        return Ok(GivingWay::Ready(Vec::new()));
    };

    Ok(
        match crate::conversations::making_way(state, other).await? {
            crate::conversations::MadeWay::ToClose(holder) => GivingWay::Ready(vec![holder]),
            crate::conversations::MadeWay::NothingToGiveUp => GivingWay::Ready(Vec::new()),
            crate::conversations::MadeWay::StillAtWork => {
                GivingWay::Refused(ConversationSteered::AlreadyHeld {
                    conversation: other,
                })
            }
        },
    )
}

/// What [`giving_way`] answered: the Conversations to close, or the refusal that
/// stops the steer where it stands.
///
/// A list of what to close rather than one of them, because that is the shape
/// [`crate::conversations::to_lose`] and
/// [`crate::conversations::close_to_make_way`] are written against — a take-up of
/// a stack closes one per link. A steer never finds more than one, this being one
/// pull request.
enum GivingWay {
    /// Boxed apiece, because that is how [`crate::conversations::MadeWay::ToClose`]
    /// hands one over and a record is a large thing to copy out of its box and
    /// back in.
    #[allow(clippy::vec_box)]
    Ready(Vec<Box<store::Conversation>>),

    Refused(ConversationSteered),
}

/// Say on the log that a steer was refused after it had already closed the
/// Conversation that had taken its pull request over, and hand the refusal back.
///
/// Nothing is undone, exactly as at the take-up — see
/// [`crate::conversations::refused_having_made_way`], which says the same about
/// the same close. A close is sessions ended and directories given back, so there
/// is nothing to put back, and a Steer is the way into a Closed Conversation. What
/// is owed is the *saying*, because the human submitted a form about one
/// Conversation and a different one moved.
///
/// Only where something was closed. Every other refusal is what it has always
/// been, and a log line about a close that never happened would be a line about
/// nothing.
fn refused_having_made_way(
    refusal: ConversationSteered,
    conversation_id: i64,
    made_way: Option<&str>,
) -> ConversationSteered {
    if let Some(branch) = made_way {
        tracing::warn!(
            conversation_id,
            closed = branch,
            refusal = ?refusal,
            "a steer was refused after the Conversation that had taken its pull request over had \
             been closed to make way for it, so that Conversation stays Closed — a Steer is the \
             way back into it",
        );
    }

    refusal
}

/// Why this steer cannot be made at all, or `None` where it can.
///
/// Everything asked of the record and of the branch as it already stands, so
/// that all of it can be asked before a session is ended, a Worktree is rebuilt
/// or a stop is taken away. The state the Conversation is *in* is not among them
/// and never will be — every state is a source — so each of these is about the
/// state it is going *to*: work that cannot be set going from what there is.
async fn refusal(
    state: &AppState,
    conversation: &Conversation,
    submission: &SteerSubmission,
) -> anyhow::Result<Option<ConversationSteered>> {
    // Every steer target but Close is a state the Process marks as taking one,
    // where its Process is data: refused naming the state otherwise.
    if let Some(state) = unmarked(state, conversation, submission) {
        return Ok(Some(ConversationSteered::NotSteerable { state }));
    }

    if submission.target == SteerTarget::Close {
        return Ok(None);
    }

    // And what a declared state's brief requires, as the same targets' briefs
    // require it: a follow-up and a question are always written, and a round
    // needs a Brief from somewhere.
    if let Some(mark) = declared_mark(state, conversation, submission) {
        use crate::plugins::manifest::process::Brief;

        let written = written(submission, mark.brief);
        match mark.brief {
            Brief::FollowUp if written.is_none() => {
                return Ok(Some(ConversationSteered::NoFollowUpBrief));
            }
            Brief::Question if written.is_none() => {
                return Ok(Some(ConversationSteered::NoInvestigationBrief));
            }
            Brief::Round
                if written.is_none()
                    && crate::conversations::brief(&state.pool, conversation.id)
                        .await?
                        .trim()
                        .is_empty() =>
            {
                return Ok(Some(ConversationSteered::EmptyBrief));
            }
            _ => {}
        }
    }

    // A wrapping Conversation is defined by the pull request under it, so a steer
    // into Wrapping is a move onto one that is already there — and a follow-up is
    // the human taking something up about work that is already pushed, so it
    // turns on the same fact and is refused by the same name. The Conversation's
    // own repository's either way: a companion's is something a wrap-up covers
    // rather than something that makes one. The form offers neither where there
    // is none; this is the same rule asked again on arrival.
    if matches!(
        submission.target,
        SteerTarget::Wrapping | SteerTarget::FollowUp
    ) && store::pull_request(&state.pool, conversation.id, conversation.repo.id)
        .await?
        .is_none()
    {
        return Ok(Some(ConversationSteered::NoPullRequest));
    }

    // And a follow-up is whatever the human wrote it about. Nothing on the branch
    // could stand in for it — a follow-up is not a step of the run to be picked
    // up — so it is one of the two written payloads with no quiet meaning, and
    // the form holds the submit shut without one rather than offering it.
    if submission.target == SteerTarget::FollowUp && follow_up(submission).is_none() {
        return Ok(Some(ConversationSteered::NoFollowUpBrief));
    }

    // And an investigation is whatever the human asked about, which is the same
    // rule on the payload beside it: a question is a thing they wanted asked
    // rather than a step of the run, so nothing on the branch could stand in for
    // one. Refused under its own name because the follow-up's words name a pull
    // request, and an investigation is steerable from states that have none.
    if submission.target == SteerTarget::Investigating && investigation(submission).is_none() {
        return Ok(Some(ConversationSteered::NoInvestigationBrief));
    }

    // And a steer into Implementing either carries on what the branch already
    // holds or does what the human wrote, so a branch holding nothing to carry
    // on and a form holding nothing written is a session with no job. The form
    // requires the instruction there rather than offering the submit —
    // [`standing`] is what it draws that by, and this is that same reading asked
    // again on arrival.
    //
    // A Worktree that is not there to be read is not a branch holding nothing:
    // the steer checks one out of the branch a moment after this, and refusing
    // here would refuse the Conversation this button was written for. See
    // [`Standing::Unreadable`].
    if submission.target == SteerTarget::Implementing
        && instruction(submission).is_none()
        && !standing(
            conversation.direction,
            conversation.worktree.clone(),
            conversation.base_commit.clone(),
        )
        .await
        .offerable()
    {
        return Ok(Some(ConversationSteered::NoInstruction));
    }

    // And a grilling starts from a Brief, so a round opened with none written in
    // the form and none already on the Timeline is an interview about nothing.
    // The rule a pressed *Start grilling* is refused by — see
    // [`crate::conversations::start_grilling`] — asked of the other way in, and
    // it has to be asked here rather than left to the session: the Brief a
    // steered round lands with is frozen where it lands, so there is no draft to
    // go back and write one in.
    if submission.target == SteerTarget::Grilling
        && brief(submission).is_none()
        && crate::conversations::brief(&state.pool, conversation.id)
            .await?
            .trim()
            .is_empty()
    {
        return Ok(Some(ConversationSteered::EmptyBrief));
    }

    let roles = roles(state, conversation, submission);

    if roles.is_empty() {
        return Ok(None);
    }

    // What the human picked, judged the way the drafting pickers judge theirs: a
    // Profile that has gone and a model it no longer lists are both a list that
    // was edited between the read and the pick.
    if let Some(choice) = &submission.pairing {
        return Ok(
            match crate::profiles::unlisted(&state.pool, choice).await? {
                Some(Unlisted::NoSuchProfile) => Some(ConversationSteered::NoSuchProfile),
                Some(Unlisted::NoSuchModel) => Some(ConversationSteered::NoSuchModel),
                None => None,
            },
        );
    }

    // Nothing picked, which is the human leaving the picker on what the
    // Conversation already had — and a refusal where it had none. A session is
    // launched under a Pairing, so a state something runs in with none settled is
    // a move into work nothing could start. Every role the target runs under,
    // because any one of them missing is a session the wrap-up could not start.
    //
    // A role picked away is settled: what it says is that the state runs no
    // session there, which is not a session that could not be started.
    Ok(roles
        .iter()
        .any(|role| !fixed(conversation, role).picked())
        .then_some(ConversationSteered::NoPairing))
}

/// The new round's Brief to write with the move, or `None` where there is none
/// to write.
///
/// Whitespace alone counts as none: a textarea the human tabbed through is a
/// steer without a brief, and a Brief Event holding a blank line would be a
/// round that says it was started from nothing in particular. What is written is
/// what they typed, though, exactly as the drafting field saves it — a document
/// is kept as its author left it.
///
/// Only where a round is being opened. A brief that arrived beside another
/// target is a page sending a field it should not have drawn, and what a Brief
/// Event under a wrap-up would mean is nothing at all.
fn brief(submission: &SteerSubmission) -> Option<&str> {
    if submission.target != SteerTarget::Grilling {
        return None;
    }

    submission
        .brief
        .as_deref()
        .filter(|brief| !brief.trim().is_empty())
}

/// The hand-written work to send a session off with, or `None` where the human
/// wrote none.
///
/// Whitespace alone counts as none, exactly as the brief above it: a textarea
/// somebody tabbed through is a steer that carries on what stands rather than an
/// instruction to do nothing. What is written is what they typed, trimmed at the
/// ends the way every document reaching a prompt is.
///
/// Only where a session could be started on it. An instruction that arrived
/// beside another target is a page sending a field it should not have drawn, and
/// what a wrap-up would do with one is nothing at all.
fn instruction(submission: &SteerSubmission) -> Option<&str> {
    if submission.target != SteerTarget::Implementing {
        return None;
    }

    submission
        .instruction
        .as_deref()
        .map(str::trim)
        .filter(|instruction| !instruction.is_empty())
}

/// What the human wants followed up on, or `None` where they wrote nothing.
///
/// Read exactly as the instruction above it is, and it lands in the same place —
/// the Steer Event's own body. What differs is that `None` is a refusal rather
/// than an ordinary case: an instruction left empty carries on what the branch
/// holds, and there is nothing a follow-up could carry on instead. See
/// [`refusal`].
///
/// Only where a follow-up could be started on it. A brief that arrived beside
/// another target is a page sending a field it should not have drawn.
fn follow_up(submission: &SteerSubmission) -> Option<&str> {
    if submission.target != SteerTarget::FollowUp {
        return None;
    }

    submission
        .follow_up
        .as_deref()
        .map(str::trim)
        .filter(|follow_up| !follow_up.is_empty())
}

/// What every checkout this Conversation's sessions can write in already holds
/// uncommitted, by the Repo it is of.
///
/// One entry per writable checkout, **including the ones that hold nothing**: a
/// checkout that was read and was clean and a checkout that was never read are
/// different answers to the ending that reads this back, and only one of them
/// means *take away everything you find* — see [`store::scratch`].
///
/// Which is why the checkouts this steer is itself making are in the list with
/// nothing against them rather than left out of it. They were cut a moment ago and
/// hold nothing, so there is nothing to read; what says so has to be written down
/// all the same, or a probe the investigation writes in a companion it was given
/// would be one nothing takes back out.
///
/// The rest is read off the record's own checkouts, after `make` has run: one it
/// had to rebuild is clean by then, so the reading of it is empty and right. Both
/// ends of a rename, because either end of one is a path the investigation did not
/// put there.
///
/// A checkout git will not answer about is left out rather than recorded empty,
/// which is the safe way round: nothing is tidied in a directory nothing could
/// read.
///
/// Blocking, so it is done on a worker of its own — a `git status` of a large
/// repository is not a quick call, and a steer is served on the request's thread.
async fn already_held(
    conversation: &store::Conversation,
    added: &[store::Companion],
    opened: &[store::Companion],
) -> Vec<(i64, Vec<String>)> {
    let mut checkouts = Vec::new();

    if let Some(worktree) = conversation.worktree.clone() {
        checkouts.push((conversation.repo.id, worktree));
    }

    for companion in &conversation.companions {
        if companion.mode != store::CompanionMode::ReadWrite {
            continue;
        }

        if let Some(worktree) = companion.worktree.clone() {
            checkouts.push((companion.repo.id, worktree));
        }
    }

    let mut held: Vec<(i64, Vec<String>)> = tokio::task::spawn_blocking(move || {
        checkouts
            .into_iter()
            .filter_map(|(repo_id, worktree)| {
                let changed = crate::diffs::changed(&worktree)?;

                let mut paths = Vec::with_capacity(changed.len());

                for change in changed {
                    paths.extend(change.from);
                    paths.push(change.path);
                }

                Some((repo_id, paths))
            })
            .collect()
    })
    .await
    .unwrap_or_default();

    // And the ones the steer is cutting, which hold nothing and are recorded as
    // holding nothing. A read-only companion is not among them: it is bound
    // read-only, so there is nothing for an investigation to leave in it.
    let cut = added
        .iter()
        .filter(|companion| companion.mode == store::CompanionMode::ReadWrite)
        .map(|companion| companion.repo.id)
        .chain(opened.iter().map(|companion| companion.repo.id));

    for repo_id in cut {
        if held.iter().any(|(already, _)| *already == repo_id) {
            continue;
        }

        held.push((repo_id, Vec::new()));
    }

    held
}

/// And what the human wants found out, or `None` where they wrote nothing.
///
/// The follow-up's reading word for word, on the field beside it: whitespace
/// alone is nothing written, what is written is trimmed at the ends the way every
/// document reaching a prompt is, and `None` is a refusal rather than an ordinary
/// case — there is nothing on the branch an investigation could carry on instead.
/// See [`refusal`].
///
/// A reading of its own rather than the follow-up's read twice, because the form
/// keeps the two payloads apart: a question that arrived beside another target is
/// a page sending a field it should not have drawn.
fn investigation(submission: &SteerSubmission) -> Option<&str> {
    if submission.target != SteerTarget::Investigating {
        return None;
    }

    submission
        .investigation
        .as_deref()
        .map(str::trim)
        .filter(|investigation| !investigation.is_empty())
}

/// How the work is built from here, or `None` where the Conversation has already
/// said.
///
/// The one thing a steer settles that the human did not pick, and it is settled
/// rather than asked because there is only one answer it could have: an
/// instruction session is the whole of the work in one session, which is what
/// **inline** means. A Conversation that has been grilled has already picked,
/// and what it picked is left exactly as it is — see
/// [`store::steer_conversation`], which will not write over one.
///
/// Written at all because of what comes after the steer rather than what comes
/// with it. A Conversation implementing with nothing saying how its work is
/// built is a record a pressed Resume refuses on by name, so a steer that set a
/// session going in one would leave the Conversation unable to be started again
/// the moment that session ended.
fn directing(conversation: &Conversation, instruction: Option<&str>) -> Option<Direction> {
    instruction?;

    conversation
        .direction
        .is_none()
        .then_some(Direction::Inline)
}

/// The Pairings to write with the move, one per role the target runs under —
/// empty where there are none to write.
///
/// Empty twice over: a target nothing runs in settles nothing, and a human who
/// left the picker alone has changed nothing — [`refusal`] has already made sure
/// that the Conversation's own is there in that case.
///
/// And a role the human picked away is left picked away. The form's one pick is
/// what the sessions run under, and a role that runs none is not among them:
/// writing a Pairing over it would turn a review back on that nobody asked for.
///
/// **The state's first role is settled and the rest are filled**, which is the
/// difference the one picker on the form makes. It is labelled for the state's
/// own work, so a human who steers a wrap-up and changes nothing has picked
/// nothing about its review — and writing that over an account they chose on
/// the setup card to be a fresh set of eyes would undo the whole point of
/// picking it apart. So every role after the first takes the pick only where
/// nothing was picked for it, which is still what lets a Conversation that
/// never fixed one — a steered Draft — be steered into a wrap-up at all.
fn settling<'a>(
    state: &AppState,
    conversation: &Conversation,
    submission: &'a SteerSubmission,
) -> Vec<Settling<'a>> {
    let Some(choice) = submission.pairing.as_ref() else {
        return Vec::new();
    };

    let roles = roles(state, conversation, submission);

    roles
        .iter()
        .enumerate()
        .filter(|(index, role)| {
            let fixed = fixed(conversation, role);

            // Nothing picked or nothing at all: a role the picker is not
            // labelled for takes this pick only to fill one that has none,
            // never to replace one that has.
            if *index > 0 {
                return !fixed.picked();
            }

            // The Conversation's own is left exactly as it is rather than
            // rewritten with itself: a re-choice takes the model row away and
            // puts it back, and a Pairing that did not change is not something
            // to rewrite.
            //
            // Both halves, because both halves are what a pick is. The picker
            // offers one row per Profile-and-model, so the same Profile on
            // another of its models is a different pick — and a comparison that
            // asked about the Profile alone would answer *Steered* to a change
            // of model and write none of it.
            !fixed.skipped()
                && !fixed.pairing().is_some_and(|pairing| {
                    pairing.profile.id == choice.profile_id
                        && pairing.model.as_deref() == Some(&choice.model)
                })
        })
        .map(|(_, role)| Settling {
            role: role.clone(),
            profile_id: &choice.profile_id,
            model: &choice.model,
        })
        .collect()
}

/// What a steer into Implementing would find on the branch to carry on.
///
/// Three answers rather than two, because a Worktree that is not there is not
/// the same thing as one that is there and empty — see [`Standing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Standing {
    /// The Worktree is there, and it holds work left to do.
    Stands,

    /// It is there, and it holds none — or the Conversation's work is not the
    /// kind anything on a branch could be carried on from.
    ///
    /// The one answer that refuses: a steer into Implementing here either does
    /// what the human wrote or does nothing at all.
    Nothing,

    /// There was nothing to read: no Worktree on the record, or one git will not
    /// answer about any more.
    ///
    /// **Not a refusal**, and that is the whole of why this is three answers.
    /// The steer checks the branch out again before anything runs in it — see
    /// [`plan`] — so a directory that has gone says nothing about what the
    /// branch holds, and the Conversation stuck behind a deleted one is the very
    /// thing this button is for. What decides it instead is
    /// [`crate::runner::implementing_again`], which reads the Worktree the steer
    /// has just made and starts nothing where there is nothing — exactly as it
    /// does for a pressed Resume.
    Unreadable,
}

impl Standing {
    /// Whether *carrying on* is worth offering, which is everything but a
    /// Worktree that was read and held nothing.
    ///
    /// What [`crate::ui`] draws the form by and what [`refusal`] refuses by,
    /// said once so that the page and the press cannot come to different answers
    /// about it.
    pub(crate) fn offerable(self) -> bool {
        self != Self::Nothing
    }
}

/// Whether there is work standing on the branch for a steer into Implementing
/// to carry on.
///
/// The one question that target turns on, said once here because the form
/// draws by it and the submit refuses by it — see
/// [`ConversationSteered::NoInstruction`], which is what a steer into
/// Implementing is refused with where nothing stands and nothing was written.
/// Two things can stand, and the
/// direction is what says which of them this run would be:
///
/// - **a backlog with work left in it**, which is `.tasks/` asked exactly as
///   every turn of a task-list run asks it — the finish step included, a list
///   whose tasks are all worked still having the finish to run; and
/// - **a roadmap the branch has written**, which is the reading a stalled
///   roadmap run makes of itself before it decides whether to write one.
///
/// An inline run stands for nothing here, and that is the point of the
/// distinction rather than an omission: its work is the one session, so there
/// is nothing on the branch to pick up where it left off. What such a
/// Conversation is steered into Implementing with is an instruction of the
/// human's own, which is what [`Standing::Nothing`] asks the form for — and it
/// is answered before the directory is looked at, no reading of one being able
/// to change it.
///
/// Read of the Worktree as it stands, which is how everything else pinned to a
/// Timeline is read. Nothing is made here to find out — this is asked in front
/// of a refusal, and a refusal that had rebuilt a Worktree first would be a
/// press that half happened — but a Worktree that is not there to be read is
/// [`Standing::Unreadable`] rather than nothing standing, because the steer
/// makes one out of the branch a moment later and the branch is what holds the
/// backlog.
///
/// **One `stat` for whether there is a directory to read**, rather than asking
/// git whether it would still call the place a worktree. Two reasons, and the
/// second is the one that decides it: what is read below is `.tasks/` and what
/// the branch has written, and a directory that answers those answers them
/// however git feels about its registration — and this runs on every draw of
/// every Conversation, which a workbench re-reads on every Nudge, so three git
/// processes here would be three git processes a second on a page nobody is
/// touching. [`plan`] asks git the harder question a moment later, where it
/// is asked once and a rebuild turns on it.
///
/// Off the runtime's threads, every one of these readings being a filesystem or
/// git call.
pub(crate) async fn standing(
    direction: Option<Direction>,
    worktree: Option<PathBuf>,
    base_commit: Option<String>,
) -> Standing {
    // A Conversation that has never said how its work is built has nothing to
    // carry on whatever is on its branch: what says what is next is the
    // direction, and there is none.
    let Some(direction) = direction else {
        return Standing::Nothing;
    };

    if direction == Direction::Inline {
        return Standing::Nothing;
    }

    let Some(worktree) = worktree else {
        return Standing::Unreadable;
    };

    let there = {
        let worktree = worktree.clone();

        tokio::task::spawn_blocking(move || worktree.is_dir())
            .await
            .unwrap_or(false)
    };

    if !there {
        return Standing::Unreadable;
    }

    match direction {
        Direction::TaskList => match crate::runner::anything_to_work(&worktree).await {
            true => Standing::Stands,
            false => Standing::Nothing,
        },

        // What a roadmap Conversation has written since it branched, committed
        // or not — see [`crate::stages::touched`], which is the same reading
        // [`crate::runner::implementing_again`] makes a moment later to decide
        // what to start. No base commit is a Conversation that has never
        // branched, which has a Worktree it did not get from one.
        Direction::Roadmap => {
            let Some(base) = base_commit else {
                return Standing::Nothing;
            };

            let touched = tokio::task::spawn_blocking(move || {
                !crate::stages::touched(&worktree, &base).is_empty()
            })
            .await
            .unwrap_or(false);

            match touched {
                true => Standing::Stands,
                false => Standing::Nothing,
            }
        }

        // Answered above, before anything was read.
        Direction::Inline => Standing::Nothing,
    }
}

/// Which roles' Pairings a target's sessions run under, empty where nothing
/// runs there.
///
/// **Read off the target state's own `roles`** (Set 1765, Q26), which is why
/// the Process is asked about here at all: a state declares the roles its
/// sessions run under, or none and runs under the building role, and that is
/// what a steer into it settles. The five Verkstead ships declare exactly what
/// this used to be a table of, and the table is gone.
///
/// Which is one role for most of them, because Implementing, Follow-up and
/// Investigating are one run seen at three moments: the task sessions build the
/// work, a follow-up session does whatever the human wants doing about it
/// afterwards, and what an investigation does is read, write and run the code,
/// which is building in everything but what it leaves behind. A grilling
/// declares its own, which is what an interview runs under whatever else has
/// happened since.
///
/// Wrapping is the state that declares two, because a wrap-up both builds and
/// reviews — unless its own `review` option is off, which is how **Fix Merge
/// Issues** declares the one: that wrap-up never reads the branch, so waiting
/// on a review Pairing here would refuse the steer on account of a role whose
/// sessions this Conversation has none of. What the human's one pick does to
/// each of the two is not the same thing — see [`settling`]: it settles what
/// builds, and it fills the review role only where nothing was picked for it,
/// which is what lets a Conversation that has never fixed a review Pairing — a
/// steered draft — be steered into a wrap-up at all without replacing one that
/// was chosen.
///
/// **Close is Verkstead's own and runs nothing**, as is Done, so neither has a
/// state to read roles off.
///
/// **And one of Verkstead's own targets its Process declares no state for**
/// falls back to what that state has always run under. The five built-ins still
/// steer by Verkstead's own targets and every one of those is on their form —
/// so a **Tinker** can be steered into a Grilling its manifest declares no
/// state for, and the round that opens runs an interview whether or not the
/// Process has a word for one. Which is the last of the table, and it goes with
/// the targets when the five are Processes a plugin provides like any other.
fn roles(state: &AppState, conversation: &Conversation, submission: &SteerSubmission) -> Vec<Role> {
    // A declared state is named by the form rather than by its target, every
    // one of them arriving as [`SteerTarget::Declared`].
    let Some(standing) = target(submission.target, submission.state.as_deref())
        .filter(|state| state.declared().is_some())
    else {
        return Vec::new();
    };

    let declared: Vec<Role> =
        crate::processes::roles_in(state, &conversation.process, standing.stored())
            .iter()
            .map(|role| Role::named(&role.name))
            .collect();

    if !declared.is_empty() || submission.target == SteerTarget::Declared {
        return declared;
    }

    match submission.target {
        SteerTarget::Grilling => vec![Role::grilling()],
        SteerTarget::Wrapping => vec![Role::implementation(), Role::review()],
        _ => vec![Role::implementation()],
    }
}

/// What the Conversation has settled for that role already, whole.
///
/// Both halves rather than the Profile it names, because both are what a pick is
/// held against — see [`settling`]. A Pairing carrying no model is a Profile
/// chosen before pairings existed, which is half a choice and so never the same
/// choice as one made now.
///
/// And whether the role was picked away rather than paired, which is settled
/// too: a Conversation that will not be reviewed is not one with a Pairing
/// missing, and the difference is what the readers below turn on. A skip stored
/// for the grilling role is read as nothing chosen — *No grilling* retired —
/// which is what lets a steer settle that role afresh; the reading is
/// [`crate::conversations::picked_for`]'s, so the press and the pane cannot come
/// to different answers about it.
fn fixed(conversation: &Conversation, role: &Role) -> store::Picked {
    crate::conversations::picked_for(conversation, role)
}

/// The line that goes under the Steer, naming every companion the steer put in
/// and the mode it went in at, every one it opened up and the branch it was
/// given, and the Conversation it closed to get here — or `None` where it did
/// none of it.
///
/// What a Conversation was configured with is read on the Brief's details pane
/// ever after, and that pane says only what the set *is*. This is what says when
/// it changed and who changed it: it sits under the human's own Event, so the
/// Timeline reads as one moment rather than as a machine's aside beside it.
///
/// The mode with each addition, because that is the difference between a
/// repository a session may read and one it may commit in — and the whole of
/// what a companion costs whoever reads the work afterwards. The branch with
/// each upgrade, for the same reason turned the other way: a companion that may
/// now be committed in is a pull request somebody will have to look at, and the
/// branch is where to find it.
///
/// Two sentences where a steer did both, because they are two different things
/// to have done: one widened the set and the other opened a row that was
/// already in it.
///
/// **And a sentence of its own for what was closed to make way**, which is a
/// third different thing to have done and the one that moved a Conversation
/// somebody else is looking at. `made_way` is the branch of the Conversation that
/// had taken this pull request over and had finished with it — see
/// [`crate::conversations::making_way`] — named by its branch for the reason the
/// take-up's own note names one by it: that is what a Conversation is called once
/// anybody has named one. Worth saying because the human submitted a form about
/// this Conversation and a different one moved, and this Timeline is the one they
/// are looking at when it did. `None` is every steer over a pull request nobody
/// else was on, which is nearly all of them.
fn announced(
    added: &[store::Companion],
    opened: &[store::Companion],
    branch: &str,
    made_way: Option<&str>,
) -> Option<String> {
    let mut said = Vec::new();

    if !added.is_empty() {
        let named: Vec<String> = added
            .iter()
            .map(|companion| {
                let mode = match companion.mode {
                    store::CompanionMode::ReadOnly => "read-only",
                    store::CompanionMode::ReadWrite => "read-write",
                };

                format!("`{}` {mode}", companion.repo.name)
            })
            .collect();

        said.push(format!("Steered into the sandbox: {}.", named.join(", ")));
    }

    if !opened.is_empty() {
        // Mirroring resolved, which is the record's own business rather than
        // this line's: what the human reads is the branch that was cut, whether
        // they typed the name or left the field to follow the Conversation's.
        let named: Vec<String> = opened
            .iter()
            .map(|companion| {
                let cut = companion.branch_for(branch).unwrap_or_default();

                format!("`{}` on `{cut}`", companion.repo.name)
            })
            .collect();

        said.push(format!("Opened up for writing: {}.", named.join(", ")));
    }

    if let Some(closed) = made_way {
        said.push(format!(
            "The conversation on `{closed}` had taken this pull request over and finished with \
             it, so it was closed to make way. There's one open conversation per pull request, \
             and a steer is the way back into it.",
        ));
    }

    (!said.is_empty()).then(|| said.join(" "))
}

/// Which registered Repos the steer is putting into the sandbox, read back as
/// rows — or why one of them cannot go in.
///
/// The three questions the setup card asks the moment a row is pressed, asked
/// here because a steer is where they are asked past drafting: a Conversation is
/// not a companion of itself, a Repo added twice would be one repository with
/// two checkouts in one sandbox, and a Repo that is not registered is outside
/// the boundary Verkstead may operate in.
///
/// The Conversation's own and the set it already has come before the registry,
/// for the reason [`store::add_companion`] asks them in that order: they are the
/// cheaper questions and the more specific answers, and each of them can say
/// which repository it was. The registry cannot — see
/// [`ConversationSteered::NoSuchCompanionRepo`], which is the one refusal here
/// with no repository in it.
///
/// **Nothing here changes a row that is already there.** A submit naming a
/// companion the Conversation already has is refused rather than obeyed: the
/// frozen set only widens, and an add that landed on an existing row would be a
/// downgrade dressed as an add.
///
/// **And nothing at all where the target runs nothing.** Done has no sandbox to
/// set up, so the form draws no section there and a submit carrying one is
/// answered the way [`brief`] and [`instruction`] answer a payload beside the
/// wrong target: as a page sending a field it should not have drawn.
///
/// What comes back is a [`store::Companion`] apiece, the shape the record holds
/// — so everything past this treats a companion the form has just named and one
/// the Conversation has had all along as the one kind of thing.
async fn additions(
    state: &AppState,
    conversation: &Conversation,
    submission: &SteerSubmission,
) -> anyhow::Result<Additions> {
    // Nothing at all where the target runs nothing, whatever arrived: Done has
    // no sandbox to set up and nothing a companion could be for, so the form
    // does not draw the section there and a submit carrying one is a page
    // sending a field it should not have drawn. The rule [`brief`] and
    // [`instruction`] follow, asked of the third payload.
    if !submission.target.runs() {
        return Ok(Additions::Ready(Vec::new()));
    }

    joining(state, conversation, &submission.added).await
}

/// [`additions`]' questions, asked of any list of companions joining the work:
/// the steer's, and an Answer's (ADR-0028).
pub(crate) async fn joining(
    state: &AppState,
    conversation: &Conversation,
    joining: &[CompanionAddition],
) -> anyhow::Result<Additions> {
    let mut added: Vec<store::Companion> = Vec::new();

    for addition in joining {
        let refused = |repo: &str, why| {
            Additions::Refused(ConversationSteered::Companion {
                repo: repo.to_owned(),
                why,
            })
        };

        if addition.repo_id == conversation.repo.id {
            return Ok(refused(
                &conversation.repo.name,
                SteerCompanionRefusal::OwnRepo,
            ));
        }

        // The set as the record holds it and the set this submit has built up so
        // far, because one page sending the same Repo twice is the same mistake
        // as one sending a Repo that is there already.
        if let Some(already) = conversation
            .companions
            .iter()
            .map(|companion| &companion.repo)
            .chain(added.iter().map(|companion| &companion.repo))
            .find(|repo| repo.id == addition.repo_id)
        {
            return Ok(refused(&already.name, SteerCompanionRefusal::AlreadyAdded));
        }

        // On the registry, not merely in the table: a steer may widen what a
        // Conversation works alongside, and what it may widen to is what the
        // human has registered. One that has been taken off it is refused by the
        // same name as one that never existed.
        let Some(repo) = store::registered_repo(&state.pool, addition.repo_id).await? else {
            return Ok(Additions::Refused(ConversationSteered::NoSuchCompanionRepo));
        };

        // And of the Conversation's own Repo's Author, for the add's reason:
        // one sandbox works as one author (ADR-0025).
        if let Some(other) = crate::conversations::other_author(
            &state.settings.config(),
            &conversation.repo,
            [&repo],
        ) {
            return Ok(refused(
                &other.companion,
                SteerCompanionRefusal::OtherAuthor {
                    companion_author: other.companion_author,
                    author: other.author,
                },
            ));
        }

        added.push(store::Companion {
            repo,
            mode: mode(addition.mode),

            // Whitespace alone is the rule rather than a branch called nothing,
            // exactly as the setup card's picker records it: what the dropdown's
            // first entry sends is the override taken away.
            base_ref: addition
                .base_ref
                .as_deref()
                .map(str::trim)
                .filter(|base| !base.is_empty())
                .map(str::to_owned),
            branch: addition.branch.trim().to_owned(),

            // Nothing on disk yet, which is what makes it one of the checkouts
            // [`plan`] has to make.
            worktree: None,
            base_commit: None,
        });
    }

    Ok(Additions::Ready(added))
}

/// What reading the companions the form named came to.
pub(crate) enum Additions {
    Ready(Vec<store::Companion>),

    /// One of them cannot go in, and the human is told which and why.
    Refused(ConversationSteered),
}

/// How far into a companion the form said the work may reach.
///
/// The wire's word and the record's held to each other, which is what the two
/// vocabularies always need between them — see [`target`], which does the same
/// job for the states.
fn mode(mode: CompanionMode) -> store::CompanionMode {
    match mode {
        CompanionMode::ReadOnly => store::CompanionMode::ReadOnly,
        CompanionMode::ReadWrite => store::CompanionMode::ReadWrite,
    }
}

/// And the same rule read the other way: the record's word, said on the wire.
///
/// Said for the row a pending steer hands back to be prefilled from — see
/// [`filled`] — and for the companions a Conversation already holds and the
/// ones a steer recorded, which is [`crate::ui`]'s two readers of it. One
/// function for all three because a second copy would be a second place for the
/// third mode to be forgotten.
pub(crate) fn reaching(mode: store::CompanionMode) -> CompanionMode {
    match mode {
        store::CompanionMode::ReadOnly => CompanionMode::ReadOnly,
        store::CompanionMode::ReadWrite => CompanionMode::ReadWrite,
    }
}

/// Which companions the steer is opening up, read back as the rows they will
/// become — or why one of them cannot be opened.
///
/// **One direction, and the payload is what makes it one.** An upgrade carries
/// a Repo and a branch name and nothing else, so read-only is not something
/// this can be asked for and neither is removal: what a session was once given
/// is never taken back mid-Conversation, and the wire cannot spell the taking
/// back. What is left to refuse is the two ways of naming the wrong row.
///
/// The Conversation's own set comes before the registry, for [`additions`]'
/// reason: it is the cheaper question and the more specific answer, and a Repo
/// this Conversation holds carries its name on the row. The registry is asked
/// only about an id the set does not answer to, and only to say which
/// repository the human was talking about — a registered Repo that is no
/// companion of this Conversation is named, and an unregistered one is
/// [`ConversationSteered::NoSuchCompanionRepo`], the refusal with no repository
/// in it.
///
/// **Nothing here changes a row that is already open.** A companion that is
/// read-write has nothing left to open, and obeying such a submit would be
/// cutting its branch a second time over whatever has been committed to the
/// first — see [`SteerCompanionRefusal::AlreadyReadWrite`]. Which is also what
/// answers a page naming one Repo twice: the second row meets the first one's
/// upgrade.
///
/// **And nothing at all where the target runs nothing**, for [`additions`]'
/// reason: Done has no sandbox to open up.
///
/// What comes back is a [`store::Companion`] apiece — the row as it will stand
/// after the steer, mode moved and branch set, with the worktree it is about to
/// lose still on it. That directory is what [`alongside`] replaces.
async fn upgrades(
    state: &AppState,
    conversation: &Conversation,
    submission: &SteerSubmission,
) -> anyhow::Result<Upgrades> {
    if !submission.target.runs() {
        return Ok(Upgrades::Ready(Vec::new()));
    }

    opening(state, conversation, &submission.upgraded).await
}

/// [`upgrades`]' questions, asked of any list of companions being opened up:
/// the steer's, and an Answer's (ADR-0028).
pub(crate) async fn opening(
    state: &AppState,
    conversation: &Conversation,
    opening: &[CompanionUpgrade],
) -> anyhow::Result<Upgrades> {
    let mut opened: Vec<store::Companion> = Vec::new();

    for upgrade in opening {
        let refused = |repo: &str, why| {
            Upgrades::Refused(ConversationSteered::Companion {
                repo: repo.to_owned(),
                why,
            })
        };

        // The set this submit has opened so far before the record's own, so
        // that one page naming a Repo twice meets the row it has already
        // opened rather than the read-only one the record still holds.
        if let Some(already) = opened
            .iter()
            .find(|companion| companion.repo.id == upgrade.repo_id)
        {
            return Ok(refused(
                &already.repo.name,
                SteerCompanionRefusal::AlreadyReadWrite,
            ));
        }

        let Some(companion) = conversation
            .companions
            .iter()
            .find(|companion| companion.repo.id == upgrade.repo_id)
        else {
            // The Conversation's own repository first, which is the one Repo a
            // page could plausibly send here by mistake and the one the record
            // has already named; then the registry, which can say what any
            // other id is called; and then the refusal with nothing to name.
            let named = match upgrade.repo_id == conversation.repo.id {
                true => Some(conversation.repo.name.clone()),
                false => store::load_repo(&state.pool, upgrade.repo_id)
                    .await?
                    .map(|repo| repo.name),
            };

            let Some(named) = named else {
                return Ok(Upgrades::Refused(ConversationSteered::NoSuchCompanionRepo));
            };

            return Ok(refused(&named, SteerCompanionRefusal::NotACompanion));
        };

        if companion.mode == store::CompanionMode::ReadWrite {
            return Ok(refused(
                &companion.repo.name,
                SteerCompanionRefusal::AlreadyReadWrite,
            ));
        }

        opened.push(store::Companion {
            mode: store::CompanionMode::ReadWrite,
            branch: upgrade.branch.trim().to_owned(),

            // The base stays exactly as the human picked it while drafting.
            // What moves is where that name points: the upgrade fetches and
            // resolves it again, the companion joining the work now rather than
            // where that repository stood when the Conversation started.
            //
            // And the worktree it has now comes with it, which is the detached
            // directory this upgrade replaces.
            ..companion.clone()
        });
    }

    Ok(Upgrades::Ready(opened))
}

/// What reading the companions the form opened up came to.
pub(crate) enum Upgrades {
    Ready(Vec<store::Companion>),

    /// One of them cannot be opened, and the human is told which and why.
    Refused(ConversationSteered),
}

/// Whether a companion is joining the work now, being opened up, or coming back
/// to a checkout it lost.
///
/// The one thing that reads differently between them, and it is the whole of why
/// this is a distinction: a branch already taken in that repository is somebody
/// else's work where a companion is joining, and is *this* companion's own work
/// where it is coming back. So the first is refused and the second is checked
/// out again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joining {
    /// The form has just named it. Everything about its checkout is new.
    Added,

    /// The form has just opened it up. It is joining the work now as much as an
    /// added one is — the commit its detached checkout stands at is where that
    /// repository was when the Conversation started, and this is a companion
    /// beginning to be worked in *now* — so git is asked exactly what
    /// [`Self::Added`] is asked, in the same order.
    ///
    /// What is different is on the far side of it: the detached directory it
    /// had is replaced rather than left beside the new one. One companion is
    /// one checkout, and a detached checkout has nothing left to be.
    Opened,

    /// The record holds it and nothing on disk does: a steered Draft's
    /// companion, recorded on the setup card and never checked out, or one of a
    /// Conversation steered back out of Closed, whose directory was removed and
    /// whose row was forgotten while its branch was kept.
    Recorded,
}

/// Work out every checkout this steer has to make, and ask git everything each
/// of them turns on — without making any of it.
///
/// Nothing planned and nothing looked at where the target runs nothing: Done
/// needs no directory, and a steer into it must not turn on whether one is still
/// there.
///
/// **The Conversation's own** is the three cases, cheapest first, and which one
/// a Conversation is in is a fact about it rather than a choice:
///
/// - **A Worktree git can still answer about is left exactly as it stands**,
///   uncommitted changes and all — see [`crate::worktrees::healthy`], which is
///   the same reading a pressed Resume makes. There is nothing to make, so
///   nothing is planned for it.
/// - **A branch with no Worktree on it gets one**: a directory deleted, hollowed
///   out or dropped from the repository's list of worktrees, and a closed
///   Conversation whose Worktree was taken away and whose branch was kept. A
///   worktree is derived state, so it is made again rather than refused on.
/// - **A branch that was never made is cut**, off the base the human fixed while
///   drafting or the Repo's default branch where they fixed none — resolved at
///   this moment, exactly as [`crate::conversations::start_grilling`] resolves
///   it, because what they picked is a branch and what they meant by picking it
///   is wherever it stands now. And under a name settled the same way: a Draft
///   has never had a branch cut, so a name Verkstead invented that a repository
///   already answers to is another Conversation's or a stranger's rather than
///   this one's own coming back, and it is swapped for a free one — see
///   [`crate::conversations::name_to_cut`]. Which is what leaves the *Kept*
///   reading above to the Conversations it was written for.
///
/// Which is why the path is chosen here where the record holds none: it is
/// chosen the way a first grilling chooses one, and this is a first grilling for
/// everything but the Conversation's name.
///
/// [`crate::worktrees::branch_taken`] rather than `branch_exists` for the one
/// question that decides between the last two: cutting a branch over somebody
/// else's work is the mistake pressing the button again cannot undo, so a read
/// git would not answer counts as a branch that is there.
///
/// **And every companion with nothing on disk**, which is three sources between
/// them: the ones the form has just added, a steered Draft's — recorded on the
/// setup card and never checked out — and those of a Conversation steered back
/// out of Closed, whose directories were removed and whose rows were forgotten
/// while their branches were kept. All three would otherwise reach a running
/// state with companions the sandbox skips in silence, which is a session
/// quietly missing the repository it was given. A companion the record already
/// holds a directory for is left exactly where it is.
///
/// **Every question is asked before any of them is answered**, as at a grill
/// start, which is what lets a steer refused over one companion leave no
/// directory and no branch anywhere. See [`make`], which is the one place any of
/// this creates anything.
///
/// Off the runtime's threads, a checkout of a large repository being no quick
/// call and every part of this blocking.
async fn plan(
    state: &AppState,
    conversation: &Conversation,
    target: SteerTarget,
    added: &[store::Companion],
    opened: &[store::Companion],
) -> anyhow::Result<Planning> {
    if !target.runs() {
        return Ok(Planning::Ready(Planned::default()));
    }

    let worked_in = conversation.worktree.clone();
    let repo = conversation.repo.path.clone();
    let repo_name = conversation.repo.name.clone();
    let branch = conversation.branch.clone();
    let id = conversation.id;
    let data_dir = state.data_dir.clone();

    // Whether the name this steer would work under is one it may pick again.
    //
    // A Draft has never had a branch cut, so a repository already holding that
    // name is holding somebody else's work rather than this Conversation's own
    // coming back — and a name Verkstead invented is one nobody chose, so it is
    // swapped for a free one exactly as a grill start swaps it. See
    // [`crate::conversations::name_to_cut`], which is the same choosing.
    //
    // Everything else steered through here has worked before: picking its own
    // branch back up is the whole point of this path, and the name on it is
    // either the human's or the one a session settled.
    let prefill = conversation.state == State::DRAFT && !conversation.branch_named;

    // What a branch that has never been cut comes off, named rather than
    // resolved: a drafting Conversation's column holds the *branch* the human
    // picked, and where they picked none the rule is the Repo's default branch.
    let named = conversation
        .base_commit
        .clone()
        .unwrap_or_else(|| conversation.repo.default_branch.clone());

    // Every companion this steer has to check out: the ones just added, the
    // ones just opened up, and the ones the record holds with nowhere on disk.
    // The added and the opened first because that is what the human is standing
    // at; nothing else turns on the order.
    //
    // A companion being opened is left out of the last group whether or not it
    // has a directory, because the upgrade is what says what its checkout will
    // be: one recorded with nowhere on disk — a steered Draft's read-only
    // companion, ticked up in the same form — would otherwise be planned twice
    // and handed two directories.
    let opening: Vec<i64> = opened.iter().map(|companion| companion.repo.id).collect();

    let checking_out: Vec<(Joining, store::Companion)> = added
        .iter()
        .cloned()
        .map(|companion| (Joining::Added, companion))
        .chain(
            opened
                .iter()
                .cloned()
                .map(|companion| (Joining::Opened, companion)),
        )
        .chain(
            conversation
                .companions
                .iter()
                .filter(|companion| companion.worktree.is_none())
                .filter(|companion| !opening.contains(&companion.repo.id))
                .cloned()
                .map(|companion| (Joining::Recorded, companion)),
        )
        .collect();

    // Every repository the Conversation's own name would be cut in, for the
    // choosing below: read off the checkouts this steer is about to make, so a
    // companion mirroring that name is asked about it too.
    let cut_in = crate::conversations::cut_in(
        &repo,
        &checking_out
            .iter()
            .map(|(_, companion)| companion.clone())
            .collect::<Vec<store::Companion>>(),
    );

    let planned = tokio::task::spawn_blocking({
        let branch = branch.clone();
        let gh = state.github.clone();

        move || {
            // The name before anything else, the directory being named for it.
            let branch = match prefill {
                true => crate::conversations::name_to_cut(id, branch, &cut_in),
                false => branch,
            };

            let path = worked_in.unwrap_or_else(|| {
                crate::worktrees::worktree_path(&data_dir, id, &repo_name, &branch)
            });

            let mut checkouts = Vec::new();
            let mut base_commit = None;
            let mut base_ref = None;

            // The Conversation's own first, so that whatever directory it takes
            // is taken before any companion asks for one.
            if !crate::worktrees::healthy(&repo, &path, &branch) {
                let holding = match crate::worktrees::branch_taken(&repo, &branch) {
                    true => Holding::Kept(branch.clone()),
                    false => {
                        let Some(commit) = crate::worktrees::resolve(&repo, &named) else {
                            return Err(ConversationSteered::NoBaseCommit);
                        };

                        base_commit = Some(commit.clone());
                        base_ref = Some(named.clone());

                        Holding::Cut(branch.clone(), commit)
                    }
                };

                checkouts.push(Checkout {
                    companion: None,
                    repo,
                    path: path.clone(),
                    holding,
                    replacing: None,
                });
            }

            for (joining, companion) in checking_out {
                // Whatever the Conversation's own holds and whatever has been
                // planned so far: until they exist the filesystem cannot tell
                // two directories apart, so two companions coming off one branch
                // name would otherwise be handed the same one. See
                // [`crate::worktrees::unclaimed_path`].
                let claimed: Vec<PathBuf> = std::iter::once(path.clone())
                    .chain(checkouts.iter().map(|checkout| checkout.path.clone()))
                    .collect();

                checkouts.push(alongside(
                    &data_dir, &gh, id, &branch, joining, companion, &claimed,
                )?);
            }

            Ok(Planned {
                worktree: Some(path),
                base_commit,
                base_ref,
                checkouts,
                branch: Some(branch),
            })
        }
    })
    .await?;

    Ok(match planned {
        Ok(planned) => Planning::Ready(planned),
        Err(refusal) => Planning::Refused(refusal),
    })
}

/// Ask git everything one companion's checkout turns on, and come back with what
/// it will be.
///
/// Fetch, then resolve, then check the branch — the grill start's order, for the
/// grill start's reasons, and each failure refused by the same name with the
/// repository said. Including the fetch that this module deliberately skips for
/// the Conversation's own repository: a companion joining now is new work rather
/// than an old checkout being put back, so it comes off what the remote is
/// holding at this moment. A companion whose repository has no remote has
/// nothing to fetch and is never refused for it.
///
/// **A companion being opened up is asked all of it too**, and for the same
/// reason twice over: the commit its detached checkout stands at is where that
/// repository was when the Conversation started, and it is joining the work
/// now. So the base on its row is re-resolved against what the fetch has just
/// brought down, and the branch is cut from that tip. What it had is not a
/// branch and cannot be carried forward — a detached checkout holds none — so
/// there is nothing here that could be kept.
///
/// **A companion coming back to a branch it still holds asks git none of it.**
/// That branch was cut for this Conversation and holds everything that was
/// committed to it, so it is checked out again rather than cut, and there is no
/// base for a branch that is already there to come off — which is why the row
/// that comes back records no base commit. See [`Joining`], which is the whole
/// of the difference between that and the same branch under a companion joining
/// now: there, a name already taken is somebody else's work and refuses the
/// steer.
///
/// Otherwise a read-write companion is cut a branch of its own from its base,
/// mirroring the Conversation's where the row names none, and a read-only one is
/// checked out detached at whatever that base comes to at this moment — that
/// being the only commit anything can still name.
///
/// Nothing is made here. What comes back is a plan, and the making waits until
/// every checkout has one: that is what lets a steer that cannot deliver one
/// companion refuse without having made another.
fn alongside(
    data: &Path,
    gh: &crate::github::Gh,
    id: i64,
    branch: &str,
    joining: Joining,
    companion: store::Companion,
    claimed: &[PathBuf],
) -> Result<Checkout, ConversationSteered> {
    let repo = companion.repo.path.clone();
    let refused = |why| ConversationSteered::Companion {
        repo: companion.repo.name.clone(),
        why,
    };

    // A read-write companion is cut a branch of its own: the one that was typed,
    // or the Conversation's where nothing was, which is what mirroring is. A
    // read-only one takes no name at all.
    let cut = companion.branch_for(branch);

    // The one checkout that asks git nothing else: the branch is there, it is
    // this companion's own, and what is missing is only the directory it was
    // worked in.
    if joining == Joining::Recorded
        && let Some(cut) = &cut
        && crate::worktrees::branch_taken(&repo, cut)
    {
        return Ok(Checkout {
            companion: Some((companion.repo.id, companion.repo.name.clone())),
            path: crate::worktrees::unclaimed_path(data, id, &companion.repo.name, cut, claimed),
            repo,
            holding: Holding::Kept(cut.clone()),
            replacing: None,
        });
    }

    // The detached directory an upgrade takes the place of, carried through to
    // [`make`] and removed there rather than here: nothing is unmade until every
    // checkout has been planned and made, which is what leaves a companion the
    // steer then refuses over read-only with its checkout exactly where it was.
    //
    // `None` on anything else, and on an opened companion the record holds no
    // directory for — a steered Draft's, which was never checked out.
    let replacing = match joining {
        Joining::Opened => companion.worktree.clone(),
        Joining::Added | Joining::Recorded => None,
    };

    // As the companion's own Author, whose token reaches it.
    let credential = gh.as_author(companion.repo.author.as_deref()).credential();

    if let crate::worktrees::Fetched::Failed(said) = crate::worktrees::fetch(&repo, &credential) {
        tracing::error!(
            said,
            repo = %repo.display(),
            "fetching a companion Repo's remotes failed, so the steer is not being made",
        );

        return Err(refused(SteerCompanionRefusal::FetchFailed));
    }

    // The branch of that repository's own the human picked, or its default
    // branch as origin holds it — the rule the Conversation's base follows,
    // asked of the companion's repository.
    let named = match companion.base_ref.clone() {
        Some(picked) => picked,
        None => crate::worktrees::default_ref(&repo, &companion.repo.default_branch),
    };

    let Some(commit) = crate::worktrees::resolve(&repo, &named) else {
        return Err(refused(SteerCompanionRefusal::NoBaseCommit));
    };

    if let Some(cut) = &cut
        && crate::worktrees::branch_exists(&repo, cut)
    {
        return Err(refused(SteerCompanionRefusal::BranchExists));
    }

    // Named for the Repo and what the checkout holds, as the Conversation's own
    // is: the branch where there is one, and otherwise the base it stands at —
    // a read-only companion holds no branch to be named for.
    let holds = cut.clone().unwrap_or(named);

    Ok(Checkout {
        companion: Some((companion.repo.id, companion.repo.name.clone())),
        path: crate::worktrees::unclaimed_path(data, id, &companion.repo.name, &holds, claimed),
        repo,
        holding: match cut {
            Some(cut) => Holding::Cut(cut, commit),
            None => Holding::Detached(commit),
        },
        replacing,
    })
}

/// The companion half of [`plan`] and [`make`], for an Answer that adds to the
/// work rather than a steer that moves it (ADR-0028): the same questions of
/// git for each companion joining or being opened up, asked before the Response
/// is stored, and the same making after them.
///
/// Three steps rather than [`make`]'s one, because a Response can still be
/// refused between them — answered from another device, locked — and what is
/// made has to be taken back then: [`Self::check_out`], then
/// [`Self::retire`] once the record holds the new checkouts, or
/// [`Self::unmake`] where it does not.
pub(crate) struct Alongside(Vec<Checkout>);

impl Alongside {
    /// Nothing to check out, which is a Conversation nothing has been checked
    /// out for yet: its grill start makes every companion it holds.
    pub(crate) fn none() -> Self {
        Self(Vec::new())
    }

    /// Ask git everything each checkout turns on, as [`alongside`] asks it for
    /// a steer, and make none of it.
    pub(crate) async fn plan(
        state: &AppState,
        conversation: &Conversation,
        added: Vec<store::Companion>,
        opened: Vec<store::Companion>,
    ) -> anyhow::Result<Result<Self, ConversationSteered>> {
        let data = state.data_dir.clone();
        let gh = state.github.clone();
        let id = conversation.id;
        let branch = conversation.branch.clone();

        // What this Conversation's checkouts already stand in, which a new one
        // must not be put on top of.
        let held: Vec<PathBuf> = conversation
            .worktree
            .iter()
            .cloned()
            .chain(
                conversation
                    .companions
                    .iter()
                    .filter_map(|companion| companion.worktree.clone()),
            )
            .collect();

        let checking_out: Vec<(Joining, store::Companion)> = added
            .into_iter()
            .map(|companion| (Joining::Added, companion))
            .chain(
                opened
                    .into_iter()
                    .map(|companion| (Joining::Opened, companion)),
            )
            .collect();

        Ok(tokio::task::spawn_blocking(move || {
            let mut checkouts: Vec<Checkout> = Vec::new();

            for (joining, companion) in checking_out {
                let claimed: Vec<PathBuf> = held
                    .iter()
                    .cloned()
                    .chain(checkouts.iter().map(|checkout| checkout.path.clone()))
                    .collect();

                checkouts.push(alongside(
                    &data, &gh, id, &branch, joining, companion, &claimed,
                )?);
            }

            Ok(Self(checkouts))
        })
        .await?)
    }

    /// Make every checkout planned, or none of them; and where each went, for
    /// the record.
    pub(crate) async fn check_out(
        self,
    ) -> anyhow::Result<Result<(Self, Vec<store::CompanionWorktree>), ConversationSteered>> {
        Ok(tokio::task::spawn_blocking(move || {
            check_out(&self.0)?;
            let recorded = recorded(&self.0);

            Ok((self, recorded))
        })
        .await?)
    }

    /// The record holds the new checkouts, so the detached ones they replace
    /// go.
    pub(crate) async fn retire(self) -> anyhow::Result<()> {
        Ok(tokio::task::spawn_blocking(move || retire(&self.0)).await?)
    }

    /// The record never came to hold them, so they go again.
    pub(crate) async fn unmake(self) -> anyhow::Result<()> {
        Ok(tokio::task::spawn_blocking(move || unmake(&self.0)).await?)
    }
}

/// Make every checkout the plan holds, or unmake the ones already made and say
/// which one would not be.
///
/// The one place a steer creates anything, which is what makes *leaves nothing
/// behind* something to hold rather than something to hope for. What is unwound
/// is directory and branch together for a branch this steer cut — see
/// [`crate::worktrees::unmake`], a branch cut moments ago by a steer that then
/// refused holding nothing worth keeping — and the directory alone for one it
/// did not: a branch that was already there is work somebody committed, and a
/// checkout taken away again is the nothing this Conversation already had.
///
/// **And then, and only then, the directories the new ones replace**: the
/// detached checkout of every companion the steer opened up. Last because a
/// refusal anywhere in the plan has to leave those companions read-only with
/// their checkouts where they were, and a directory removed on the way through
/// could not be put back.
///
/// Off the runtime's threads, every part of this blocking.
async fn make(planned: Planned) -> anyhow::Result<Making> {
    let Planned {
        worktree,
        base_commit,
        base_ref,
        branch,
        checkouts,
    } = planned;

    let made = tokio::task::spawn_blocking(move || {
        check_out(&checkouts)?;
        retire(&checkouts);

        Ok(recorded(&checkouts))
    })
    .await?;

    Ok(match made {
        // The path either way, healthy or made: the record may never have held
        // one, and writing back the one it did hold changes nothing.
        Ok(checkouts) => Making::Ready(Made {
            worktree,
            base_commit,
            base_ref,
            branch,
            checkouts,
        }),
        Err(refusal) => Making::Refused(refusal),
    })
}

/// Make each checkout in turn, or unmake the ones already made and say which
/// one would not be: the first half of [`make`], blocking.
fn check_out(checkouts: &[Checkout]) -> Result<(), ConversationSteered> {
    for (nth, checkout) in checkouts.iter().enumerate() {
        let made = match &checkout.holding {
            Holding::Cut(branch, commit) => {
                crate::worktrees::add(&checkout.repo, &checkout.path, branch, commit)
            }
            Holding::Kept(branch) => {
                crate::worktrees::rebuild(&checkout.repo, &checkout.path, branch)
            }
            Holding::Detached(commit) => {
                crate::worktrees::add_detached(&checkout.repo, &checkout.path, commit)
            }
        };

        if made {
            continue;
        }

        // This one included, and first: an `add` that fell over may have
        // made the directory, or the branch, or neither, and what is being
        // unwound is whatever it did get as far as.
        unmake(&checkouts[..=nth]);

        return Err(checkout.refused());
    }

    Ok(())
}

/// Take back checkouts [`check_out`] made, newest first, and the branches
/// they cut with them. Blocking.
///
/// Newest first, which is the order they were made in reversed.
fn unmake(checkouts: &[Checkout]) {
    for done in checkouts.iter().rev() {
        crate::worktrees::unmake(&done.repo, &done.path, done.holding.cut());
    }
}

/// Remove the detached checkouts the made ones take the place of: the second
/// half of [`make`], and only ever after the first has gone through. Blocking.
///
/// After the whole plan is made rather than beside each one, which is what
/// leaves a companion a refusal went on to cover read-only with its checkout
/// exactly where it stood.
///
/// Nothing is refused for a directory that will not go. The branch is cut, the
/// new worktree is there and the record is about to name it, so what is left
/// is a directory nothing points at — worth the log it gets and not worth
/// undoing the work for.
fn retire(checkouts: &[Checkout]) {
    for checkout in checkouts {
        let Some(replacing) = &checkout.replacing else {
            continue;
        };

        if !crate::worktrees::remove(&checkout.repo, replacing) {
            tracing::error!(
                path = %replacing.display(),
                "the detached checkout of a companion a steer opened up could not be removed",
            );
        }
    }
}

/// Where each companion checkout of a steer went and what it came off, for the
/// record that follows the work.
///
/// The Conversation's own is not among them: it goes on the row the store has
/// always kept for it, one per Conversation.
fn recorded(checkouts: &[Checkout]) -> Vec<store::CompanionWorktree> {
    checkouts
        .iter()
        .filter_map(|checkout| {
            let (repo_id, _) = checkout.companion.as_ref()?;

            Some(store::CompanionWorktree {
                repo_id: *repo_id,
                path: checkout.path.clone(),
                base_commit: checkout.holding.commit().map(str::to_owned),
            })
        })
        .collect()
}

/// One checkout a steer is about to make: which repository, where it goes and
/// what it will hold.
///
/// The Conversation's own and each companion in the one shape, because from the
/// moment they are planned they are the same thing — a worktree of a registered
/// repository. What differs between them is which repository is named where git
/// will not make it.
struct Checkout {
    /// The companion Repo this is a checkout of — its id and what it is called —
    /// or `None` for the Conversation's own.
    companion: Option<(i64, String)>,

    /// The repository the worktree is made from.
    repo: PathBuf,

    /// Where the checkout goes, under the Data Directory.
    path: PathBuf,

    holding: Holding,

    /// The directory this checkout takes the place of, where it takes the place
    /// of one: the detached checkout of a companion being opened up.
    ///
    /// Removed once every checkout is made rather than before this one is — see
    /// [`make`]. One companion is one checkout, and a detached directory has
    /// nothing left to be once the branch is cut; but a steer refused over
    /// another companion has to leave this one exactly where it was, and a
    /// directory removed early could not be put back.
    ///
    /// `None` on everything else, including an opened companion the record
    /// holds no directory for.
    replacing: Option<PathBuf>,
}

impl Checkout {
    /// How git refusing to make this checkout is refused back: the
    /// Conversation's own repository says only that git would not, and a
    /// companion says which repository it was.
    fn refused(&self) -> ConversationSteered {
        match &self.companion {
            Some((_, repo)) => ConversationSteered::Companion {
                repo: repo.clone(),
                why: SteerCompanionRefusal::WorktreeRefused,
            },
            None => ConversationSteered::WorktreeRefused,
        }
    }
}

/// What a checkout will hold, which is the whole of how it is made.
enum Holding {
    /// A branch to cut, and the commit its base resolved to.
    Cut(String, String),

    /// A branch that is already there, checked out again into a directory that
    /// has gone — the Conversation's own after a close, and a read-write
    /// companion's the same way. Nothing was resolved for it: the branch holds
    /// what was committed to it, and what it was cut from is not this steer's to
    /// say.
    Kept(String),

    /// No branch at all: a read-only companion, detached at the commit its base
    /// resolved to.
    Detached(String),
}

impl Holding {
    /// The branch this steer would be cutting, which is the only one an unwind
    /// may take away — see [`make`].
    fn cut(&self) -> Option<&str> {
        match self {
            Self::Cut(branch, _) => Some(branch.as_str()),
            Self::Kept(_) | Self::Detached(_) => None,
        }
    }

    /// The commit a base resolved to, where anything resolved one.
    fn commit(&self) -> Option<&str> {
        match self {
            Self::Cut(_, commit) | Self::Detached(commit) => Some(commit.as_str()),
            Self::Kept(_) => None,
        }
    }
}

/// What working out where a steer will run came to.
enum Planning {
    Ready(Planned),

    /// Something the record or git was asked says it cannot run there, and the
    /// human is told which way — see [`ConversationSteered::NoBaseCommit`] and
    /// [`ConversationSteered::Companion`].
    Refused(ConversationSteered),
}

/// Everywhere the steer will work, before any of it exists.
///
/// All of it empty for a target nothing runs in, which is what [`Default`] is
/// here for: a steer into Done plans nothing and writes nothing about a
/// directory.
#[derive(Default)]
struct Planned {
    /// Where the Conversation's own work goes on.
    worktree: Option<PathBuf>,

    /// What its branch will be cut from, where this steer is what cuts it.
    base_commit: Option<String>,

    /// And the branch that commit was resolved through, which is recorded with
    /// it — see [`store::Conversation::base_ref`]. Set exactly where
    /// [`Self::base_commit`] is, the two being one answer.
    base_ref: Option<String>,

    /// The name the work will be on, where this steer is what settles
    /// it — the name the Conversation was carrying, or another invented
    /// one where a repository already answered to that. `None` where
    /// nothing was planned at all, a steer into Done settling nothing.
    branch: Option<String>,

    /// Every checkout to make, the Conversation's own first.
    checkouts: Vec<Checkout>,
}

/// What making them came to.
enum Making {
    Ready(Made),

    /// Git would not, and the human is told which way it would not — see
    /// [`ConversationSteered::WorktreeRefused`] and
    /// [`ConversationSteered::Companion`].
    Refused(ConversationSteered),
}

/// What the steer has to record about where the work will run.
///
/// All of it empty for a target nothing runs in: a steer into Done makes nothing
/// and writes nothing about a directory.
struct Made {
    /// Where the work goes on.
    worktree: Option<PathBuf>,

    /// What the branch was cut from, where this is what cut it. `None` on every
    /// Conversation that had a branch already: what it branched from was
    /// resolved once, and it is not resolved again.
    base_commit: Option<String>,

    /// And the branch it was resolved through, recorded beside it — see
    /// [`Planned::base_ref`].
    base_ref: Option<String>,

    /// The name the work is on, where this steer settled it — see
    /// [`Planned::branch`].
    branch: Option<String>,

    /// And where each companion's checkout went.
    checkouts: Vec<store::CompanionWorktree>,
}

/// The state a target names, by the word the record holds for it.
///
/// The one place the form's vocabulary and the record's are held to each other,
/// and the reason the two are separate lists at all: every state is somewhere to
/// steer *from*, and only some of them are somewhere to steer *to*.
///
/// **Verkstead's own five targets carry the words the column has always held**,
/// which is what the five Processes it ships name their states — see
/// [`rows`], which words those rows off the manifest all the same. A
/// [`SteerTarget::Declared`] carries the state's own id, which the form sends
/// beside the target. `None` is a Declared row with no state named, which is a
/// body no form could have sent.
fn target(target: SteerTarget, declared: Option<&str>) -> Option<State> {
    Some(match target {
        SteerTarget::Grilling => State::named("grilling"),
        SteerTarget::Implementing => State::named("implementing"),
        SteerTarget::Wrapping => State::named(crate::processes::WRAPPING),
        SteerTarget::FollowUp => State::named("follow-up"),
        SteerTarget::Investigating => State::named("investigating"),
        SteerTarget::Done => State::done(),
        SteerTarget::Close => State::closed(),
        SteerTarget::Declared => State::named(declared?),
    })
}

/// And the target a state names, which is the same rule read the other way.
///
/// What the pending steer's row is drawn back through: the record keeps where a
/// half-written form says the work is going as a state, and the item on the
/// Timeline says it in the form's own words. `None` is a state nothing can be
/// steered into — Draft and Closed, each of which has a way in of its own — and
/// no form can have been left on one, so it reads as a target nobody picked.
pub(crate) fn steered(state: &State) -> Option<SteerTarget> {
    Some(match state.stored() {
        "grilling" => SteerTarget::Grilling,
        "implementing" => SteerTarget::Implementing,
        crate::processes::WRAPPING => SteerTarget::Wrapping,
        "follow-up" => SteerTarget::FollowUp,
        "investigating" => SteerTarget::Investigating,
        State::DONE => SteerTarget::Done,
        State::CLOSED => SteerTarget::Close,
        State::DRAFT => return None,
        // Any other word is a state a Process declared itself.
        _ => SteerTarget::Declared,
    })
}

/// Take the stop the press wrote away, along with any request to stop that has
/// not landed yet — and the conversation an arrival left to be carried on.
///
/// The first two, for the reason a Resume clears both: the request is what the
/// *next* launch turns into a stop, so one left behind would stop the
/// Conversation all over again on the far side of the steer. See
/// [`crate::resume`], which does the same two things for the same reason.
///
/// **And the third because a steer is the human replacing what a session is
/// doing.** A Conversation that arrived stopped by a decision waits for a press,
/// and the press may be a steer rather than a Resume — which is somebody saying
/// what is to happen instead. What the steer launches is primed with their words;
/// a conversation left standing to be carried on would have primed it with a note
/// about a move and nothing else. See [`store::take_up_the_conversation`], which
/// is read and spent in one step here as it is at a launch.
///
/// Nothing to clear is an ordinary outcome for all three. A steer from a state
/// nothing drives found nothing to stop at the click, and nearly every
/// Conversation has never been moved anywhere.
async fn clear(state: &AppState, conversation_id: i64) -> anyhow::Result<()> {
    store::clear_stop(&state.pool, conversation_id).await?;
    store::forget_stop(&state.pool, conversation_id).await?;
    store::take_up_the_conversation(&state.pool, conversation_id).await?;

    Ok(())
}

/// The state a submission names, as the record and the manifest spell it: a
/// declared state by its id, one of Verkstead's by its word.
fn named(submission: &SteerSubmission) -> String {
    target(submission.target, submission.state.as_deref())
        .map(|state| state.stored().to_owned())
        .unwrap_or_default()
}

/// The state a submission names where the Conversation's Process does not
/// mark it as taking a steer — `None` where the steer may go there.
///
/// **Where a plugin provides the Process, every target is one of its
/// states**, a mark on each saying it takes a steer (ADR-0030, *Process*;
/// Set 1765, Q28): Close alone is Verkstead's, and on every form. The five
/// built-ins are data too, and are still run by Verkstead's own targets and
/// take every one of them, as they always have: their states are the words
/// the record holds rather than declared ones, so none of them takes a
/// declared target.
fn unmarked(
    state: &AppState,
    conversation: &Conversation,
    submission: &SteerSubmission,
) -> Option<String> {
    if submission.target == SteerTarget::Close {
        return None;
    }

    let provided = !conversation.process.built_in();
    if provided != (submission.target == SteerTarget::Declared) {
        return Some(named(submission));
    }
    if !provided {
        return None;
    }

    let Some(loaded) = crate::processes::of(state, &conversation.process) else {
        return Some(named(submission));
    };

    let word = named(submission);
    crate::processes::mark(&loaded, &word)
        .is_none()
        .then_some(word)
}

/// The mark of the declared state a submission names, where it names one
/// its Process marks.
fn declared_mark(
    state: &AppState,
    conversation: &Conversation,
    submission: &SteerSubmission,
) -> Option<crate::processes::Mark> {
    if submission.target != SteerTarget::Declared {
        return None;
    }

    let loaded = crate::processes::of(state, &conversation.process)?;
    crate::processes::mark(&loaded, submission.state.as_deref()?)
}

/// What the human wrote under a declared state's brief of kind `brief`: the
/// field of the form that kind draws, whitespace alone being nothing.
fn written(
    submission: &SteerSubmission,
    brief: crate::plugins::manifest::process::Brief,
) -> Option<&str> {
    use crate::plugins::manifest::process::Brief;

    let field = match brief {
        Brief::Round => &submission.brief,
        Brief::Instruction => &submission.instruction,
        Brief::FollowUp => &submission.follow_up,
        Brief::Question => &submission.investigation,
        Brief::None => return None,
    };

    field
        .as_deref()
        .map(str::trim)
        .filter(|written| !written.is_empty())
}

/// The rows the Steer form draws for `conversation`: each state its Process
/// marks as taking a steer, in the order written, then Close.
///
/// The five built-ins take Verkstead's own targets, as they always have,
/// each worded by the state its manifest marks for that target where it marks
/// one — Develop's `grilling`, `implementing`, `wrapping`, `follow-up` and
/// `investigating` among them; then Close, as on every form.
///
/// And a Process in trouble — its plugin missing, switched off or unreadable —
/// has no marks to draw, so its form is Close alone: a Conversation on one
/// stops where it stands and carries on from its state once the plugin is
/// back, which is a steer nowhere.
pub(crate) fn rows(state: &AppState, conversation: &Conversation) -> Vec<SteerRow> {
    use crate::plugins::manifest::process::Brief;

    let provided = !conversation.process.built_in();
    let loaded = crate::processes::of(state, &conversation.process);
    let mut rows: Vec<SteerRow> = match (loaded.as_ref(), provided) {
        (Some(loaded), true) => crate::processes::steerable(loaded)
            .into_iter()
            .map(|(declared, mark)| SteerRow {
                target: SteerTarget::Declared,
                state: Some(declared.id.clone()),
                word: declared.word.clone(),
                brief: match mark.brief {
                    Brief::Round => SteerBrief::Round,
                    Brief::Instruction => SteerBrief::Instruction,
                    Brief::FollowUp => SteerBrief::FollowUp,
                    Brief::Question => SteerBrief::Question,
                    Brief::None => SteerBrief::None,
                },
                detour: mark.detour,
                role: loaded
                    .process
                    .roles_in(&declared.id)
                    .first()
                    .map(|role| role.name.clone()),
            })
            .collect(),
        (None, true) => Vec::new(),
        _ => {
            let row = |target, word: &str, brief, detour, role: Option<&str>| SteerRow {
                target,
                state: None,
                word: word.to_owned(),
                brief,
                detour,
                role: role.map(str::to_owned),
            };
            vec![
                row(
                    SteerTarget::Grilling,
                    "Grilling",
                    SteerBrief::Round,
                    false,
                    Some("grilling"),
                ),
                row(
                    SteerTarget::Implementing,
                    "Implementing",
                    SteerBrief::Instruction,
                    false,
                    Some("implementation"),
                ),
                row(
                    SteerTarget::Wrapping,
                    "Wrapping up",
                    SteerBrief::None,
                    false,
                    Some("implementation"),
                ),
                row(
                    SteerTarget::FollowUp,
                    "Follow-up",
                    SteerBrief::FollowUp,
                    false,
                    Some("implementation"),
                ),
                row(
                    SteerTarget::Investigating,
                    "Investigating",
                    SteerBrief::Question,
                    true,
                    Some("implementation"),
                ),
                row(SteerTarget::Done, "Done", SteerBrief::None, false, None),
            ]
            .into_iter()
            .map(|row| worded(row, loaded.as_ref()))
            .collect()
        }
    };

    rows.push(SteerRow {
        target: SteerTarget::Close,
        state: None,
        word: "Close".to_owned(),
        brief: SteerBrief::None,
        detour: false,
        role: None,
    });

    rows
}

/// One of Verkstead's own rows for a built-in Process, worded by the state
/// its manifest marks for that target where it marks one — and run under the
/// first of the roles that state declares, which is the role its one picker
/// settles (see [`settling`]).
fn worded(row: SteerRow, loaded: Option<&crate::processes::Loaded>) -> SteerRow {
    let Some(loaded) = loaded else {
        return row;
    };
    let Some(standing) = target(row.target, None) else {
        return row;
    };
    let Some(declared) = loaded
        .process
        .state(standing.stored())
        .filter(|declared| declared.steer.is_some())
    else {
        return row;
    };

    SteerRow {
        word: declared.word.clone(),
        role: row.role.and(
            loaded
                .process
                .roles_in(&declared.id)
                .first()
                .map(|role| role.name.clone()),
        ),
        ..row
    }
}

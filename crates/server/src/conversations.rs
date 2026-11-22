//! Starting a Conversation and changing what the human may change about one:
//! everything between a workbench form and a row in the store.
//!
//! Two of the three edits are decided against the repository rather than taken
//! on trust, and git is the one asked both times — whether a name is one it
//! would take for a branch, and whether the repository has the branch the work
//! is to come off. Refused here rather than at grill start, where a bad name or
//! a branch that is not there would be a failure with nobody watching.
//!
//! Starting the grilling is where a Conversation stops being a record and gets
//! somewhere to work — see [`start_grilling`] — and where the session that does
//! the work is launched in it. Adopting is the same moment by the second door:
//! a roadmap Verkstead did not write has its next stage started here, with the
//! human's press standing in for the predecessor that would otherwise have
//! started it — see [`adopt`]. Taking one up is the third, at the far end of
//! the pipeline: a pull request Verkstead did not open has its head branch
//! checked out and its wrap-up started, the work on it being built already —
//! see [`take_up`]. Closing is where all three are given back: the session
//! ends, and then the worktree goes.
//!
//! **The two that cut a branch for new work clear the task list it inherited**
//! before anything runs in it — [`start_grilling`] and [`adopt`], each through
//! [`clearing`]. A `.tasks/` at the tip is what says a branch has planned, read
//! off the tree rather than off the branch's history, so a branch cut from a
//! base that was still carrying one arrives looking like a branch whose planning
//! is already done: the session about to start in it would be ended before it
//! had asked anything. The removal is a commit of its own on the fresh branch,
//! by the configured git author — and both presses are refused by name where
//! there is no author to make it as, whether or not the base turns out to carry
//! a list.
//!
//! **Where a press cuts nothing it clears nothing and refuses nothing**, which
//! is the other half of the same rule: [`take_up`], and a [`start_grilling`]
//! whose Conversation already has a Worktree. What is in those trees is work
//! somebody has already done rather than anything they inherited, and there is
//! no commit to want an author for.

use std::path::{Path, PathBuf};

use anyhow::Result;
use sqlx::SqlitePool;
use verkstead_render::{
    Adopted, Attached, AttachedPackView, AttachedServerView, AttachmentRemoved, AttachmentView,
    BaseRecorded, BranchRenamed, BriefSaved, CheckedOut, CompanionAdded, CompanionBaseRecorded,
    CompanionBranchRenamed, CompanionMode, CompanionModeChosen, CompanionRefusal, CompanionRemoved,
    Confirming, ConversationClosed, ConversationMove, GrillingStarted, Moving, OfferedPack,
    OtherAuthor, PackAttached, PackRemoved, PairingView, PickedView, Process, ProcessPicked,
    ProfileEntry, ProfileTrouble, RepoPairingsView, RepoSwitched, ServerAttached, ServerRemoved,
    Started, TakenUp, TargetRecorded, Uncommitted, Worktree,
};
use verkstead_schema::{Direction, Nudge};

use crate::AppState;
use crate::attachments::{self, Attachments};
use crate::boundaries;
use crate::github::Gh;

use crate::handoffs::Handoffs;
use crate::merging;
use crate::repos::git;
use crate::settings::{Author, Config, Declaration, Signature, Unauthored};
use crate::skills;
use crate::stages::Startable;
use crate::store;
use crate::tasks::{self, Clearing};
use crate::worktrees;

/// Start a Conversation against a registered Repo, on a branch name nobody has
/// had to think of yet.
///
/// The name is the server's because the record is: a name the browser invented
/// would be one the server never saw, and there has to be a branch to cut
/// whether or not the human ever types one.
///
/// It stays Verkstead's until they do, which is what the record is started
/// saying: while the Conversation drafts the workbench draws that name nowhere,
/// calls it a Draft, and leaves the branch field empty for a name of theirs.
///
/// The Pairings are prefilled the same way, off what the Repo was last
/// grilled with — see [`prefill`].
pub(crate) async fn start(state: &AppState, repo_id: i64) -> Result<Started> {
    let top = merging::top(state).await;

    Ok(
        match store::start_unnamed_conversation(
            &state.pool,
            repo_id,
            &branch_name(),
            &state.device,
            top.as_deref(),
        )
        .await?
        {
            Some(id) => {
                prefill(state, id, repo_id).await;
                Started::Started { id }
            }
            None => Started::NoSuchRepo,
        },
    )
}

/// Start a Conversation to adopt `roadmap` in a registered Repo with.
///
/// The same start as any other, with the roadmap written beside it: that mark
/// is what draws the adoption-shaped page, and it is the only thing about the
/// roadmap Verkstead keeps. The branch name is the server's here too, and it is
/// discarded at the press — a stage is worked on its own name — so what it does
/// until then is stand in the record for a branch nobody has named. The row
/// reads *Draft* the whole time, which is what it is.
///
/// The roadmap is taken as the notice gave it. Whether it is still there with a
/// stage to start is a question about a repository at a commit, and it is asked
/// where the page is drawn and asked again when Adopt is pressed: a roadmap
/// somebody finished between the notice and the click is a thing to say on the
/// page rather than a start to refuse.
///
/// `base` is the branch the notice found the roadmap on, and it is fixed on the
/// Conversation here rather than left to the human: a roadmap staged on an
/// unmerged branch exists nowhere else, so a Conversation started against the
/// default branch would draw *nothing to adopt at this base commit* about the
/// very roadmap that was just clicked. `None` is the default branch, which is
/// what a Conversation with no base fixed already reads.
pub(crate) async fn start_adopting(
    state: &AppState,
    repo_id: i64,
    roadmap: &str,
    base: Option<&str>,
) -> Result<Started> {
    let top = merging::top(state).await;

    Ok(
        match store::start_adoption(
            &state.pool,
            repo_id,
            &branch_name(),
            roadmap,
            &state.device,
            top.as_deref(),
        )
        .await?
        {
            Some(id) => {
                if let Some(base) = base {
                    fix(state, id, base).await;
                }

                prefill(state, id, repo_id).await;
                Started::Started { id }
            }
            None => Started::NoSuchRepo,
        },
    )
}

/// Fix a new adopting Conversation's base to the branch its roadmap was found
/// on.
///
/// Nothing refuses the start over this, for [`prefill`]'s reason: the
/// Conversation exists by the time this runs. What a base that failed to write
/// costs is a page saying there is nothing to adopt at the base it does have,
/// with the picker that fixes it sitting on the same page — so it is logged and
/// the human is left somewhere they can get themselves out of.
async fn fix(state: &AppState, id: i64, base: &str) {
    if let Err(error) = store::set_base_commit(&state.pool, id, Some(base)).await {
        tracing::warn!(
            error = ?error,
            conversation_id = id,
            base,
            "fixing an adopting Conversation to the branch its roadmap was found on failed",
        );
    }
}

/// Fill a new Conversation's pickers with what its Repo was last grilled with —
/// or, for a Repo never grilled, with what [`pairing_prefill`] offers instead.
///
/// A default and not a lock: both are still the human's to change, and changing
/// one before pressing Start Grilling is what the Repo remembers next — the
/// memory is written from the Conversation at grill start, whatever it says by
/// then.
///
/// **Each half is judged before it is applied**, against the same reading the
/// pane gives a chosen Pairing: a Profile whose pair has gone, or which no
/// longer lists the model it was remembered with, is a Pairing that would fail
/// to start a session, and a picker prefilled with one would be worse than a
/// picker left empty. What does not survive the judging is simply not applied,
/// which leaves that picker exactly as a Repo with no memory leaves it.
///
/// **And its Process, where Develop is not offered**: a Draft with no row of
/// its own reads as Develop, so one started while Develop is unticked is put
/// on the first Process still offered instead — see [`default_process`].
///
/// Nothing here refuses the start. The Conversation exists by the time this
/// runs, and answering the button with a failure would say that it does not —
/// so a memory that could not be read is logged and the human gets the empty
/// pickers they would have got anyway.
async fn prefill(state: &AppState, id: i64, repo_id: i64) {
    if let Err(error) = remembered(state, id, repo_id).await {
        tracing::warn!(
            error = ?error,
            conversation_id = id,
            "the Repo's remembered Pairings could not be applied to a new Conversation"
        );
    }
}

/// What [`prefill`] does, with somewhere for a store error to go.
async fn remembered(state: &AppState, id: i64, repo_id: i64) -> Result<()> {
    if !crate::processes::offered(state, &store::Process::Develop).await
        && let Some(process) = default_process(state).await
    {
        store::set_process(&state.pool, id, process).await?;
    }

    let prefill = pairing_prefill(state, repo_id).await?;

    if let Some(pairing) = &prefill.grilling {
        store::set_grilling_pairing(
            &state.pool,
            id,
            &pairing.profile.id,
            pairing.model.as_deref(),
        )
        .await?;
    }

    if let Some(pairing) = &prefill.implementation {
        store::set_implementation_pairing(
            &state.pool,
            id,
            &pairing.profile.id,
            pairing.model.as_deref(),
        )
        .await?;
    }

    // And the same one role along: a Repo last started with no review opens its
    // next Conversation on that row too.
    if prefill.review.skipped() {
        store::skip_review(&state.pool, id).await?;
    } else if let Some(pairing) = prefill.review.pairing() {
        store::set_review_pairing(
            &state.pool,
            id,
            &pairing.profile.id,
            pairing.model.as_deref(),
        )
        .await?;
    }

    Ok(())
}

/// What a Repo was last grilled with, judged as something to prefill pickers
/// with — the whole of what [`prefill`] applies, and what the compose page
/// fills its own pickers from before there is a Conversation to apply it to.
///
/// Read here rather than beside the Repo's other endpoints because the judging
/// is this module's: what a new Conversation on this Repo would arrive showing
/// is the question, and a second reading of the memory somewhere else would be
/// a second answer to it.
///
/// **A Repo that has never been grilled is prefilled all the same**, off the
/// last Conversation to start work anywhere and, where that leaves a role
/// empty, the platform default — see [`unremembered`]. Never been grilled is
/// all three roles with nothing remembered, a skip being as much a memory as a
/// Pairing: a Repo remembering even one role was grilled, and gets its memory
/// and nothing else, exactly as before.
pub(crate) async fn pairing_prefill(state: &AppState, repo_id: i64) -> Result<RepoPairingsView> {
    let remembered = store::remembered_pairings(&state.pool, repo_id).await?;

    if !(remembered.grilling.picked()
        || remembered.implementation.picked()
        || remembered.review.picked())
    {
        return unremembered(state).await;
    }

    Ok(RepoPairingsView {
        // A skip is read and not applied, which is [`usable`]'s answer to one:
        // the grilling picker has no row to prefill onto since *No grilling*
        // retired, so a Repo remembering one arrives exactly as a Repo with
        // nothing remembered for the role does.
        grilling: usable(state, remembered.grilling).await?,
        implementation: usable(state, remembered.implementation).await?,
        review: prefilled(state, remembered.review).await?,
    })
}

/// What a Repo with no memory of its own is prefilled with: the Pairings the
/// last Conversation to start work anywhere started under, and the platform
/// default for whatever that leaves unfilled.
///
/// A fresh Repo is most likely to be worked on the way the last piece of work
/// was, which is why the last start comes first — and it is read as *started*
/// rather than drafted, for the reason the memory is written at the press: a
/// picker somebody left half-filled is not a choice anybody ran.
///
/// **Composed role by role.** Each of the three takes the last start's Pairing
/// where it is still usable, and the platform default where it is not — and
/// where there was no last start at all, or it left that role empty. A role it
/// picked away is one of those: *No review* is a pick about that piece of work,
/// and a brand-new Repo silently wrapping up unreviewed on the strength of
/// another Repo's would be a surprise, so the skip is not carried across. The
/// Repo's own memory carries it as it always has; only this copy drops it.
///
/// Both candidates go through [`usable`], so neither is trusted any further than
/// a remembered Pairing is. One candidate a source: a last start that does not
/// survive the judging is not a reason to look further back through the history,
/// and a default that does not is an empty picker.
async fn unremembered(state: &AppState) -> Result<RepoPairingsView> {
    let last = store::last_started_pairings(&state.pool).await?;
    let profiles = store::profiles_as_saved(&state.pool).await?;

    let under = |pairing: Option<PairingView>| match pairing {
        Some(pairing) => PickedView::Under(pairing),
        None => PickedView::Nothing,
    };

    Ok(RepoPairingsView {
        grilling: filled(state, last.grilling, &profiles, store::Role::Grilling).await?,
        implementation: filled(
            state,
            last.implementation,
            &profiles,
            store::Role::Implementation,
        )
        .await?,
        review: under(filled(state, last.review, &profiles, store::Role::Review).await?),
    })
}

/// One role of [`unremembered`]: the last start's pick where it is a usable
/// Pairing, and the platform default where it is anything else.
async fn filled(
    state: &AppState,
    copied: store::Picked,
    profiles: &[store::Profile],
    role: store::Role,
) -> Result<Option<PairingView>> {
    if let Some(pairing) = usable(state, copied).await? {
        return Ok(Some(pairing));
    }

    usable(
        state,
        crate::pairing_defaults::platform_default(
            profiles,
            role,
            &state.plugins.harnesses(),
            &crate::profiles::unticked(&state.pool).await?,
        ),
    )
    .await
}

/// One role's memory as a picker would show it, for the one role that can
/// remember the row that runs no session.
///
/// The row is not judged — there is no Profile to have gone — so it comes back
/// as itself, and everything else goes through [`usable`].
async fn prefilled(state: &AppState, remembered: store::Picked) -> Result<PickedView> {
    if remembered.skipped() {
        return Ok(PickedView::Skipped);
    }

    Ok(match usable(state, remembered).await? {
        Some(pairing) => PickedView::Under(pairing),
        None => PickedView::Nothing,
    })
}

/// A remembered Pairing as something to prefill a picker with, or `None` where
/// it is not one any more.
///
/// Read as a row rather than trusted as a pair of ids, which is the reading
/// [`start_grilling`] gives the Pairings it is about to launch under: whether
/// the Profile's pair is still where it was left is a question for the
/// filesystem, and whether it still lists the model is a question for the
/// Profile's own list.
///
/// A remembered role that was picked away is `None` here too — it is nothing to
/// prefill a *Pairing* with. The review's caller applies that on its own
/// account, and the grilling's does not: the row it would have prefilled onto
/// retired with *No grilling*, so this is the whole of that role's reading.
///
/// What comes back is the Pairing whole, both halves settled: it is what one
/// caller writes onto a new Conversation and what the other hands to a page, and
/// neither of them should have to put the two together again.
async fn usable(state: &AppState, remembered: store::Picked) -> Result<Option<PairingView>> {
    let Some(model) = remembered
        .pairing()
        .and_then(|pairing| pairing.model.clone())
    else {
        return Ok(None);
    };

    let Some(pairing) = crate::profiles::pairing(state, remembered.pairing().cloned()).await?
    else {
        return Ok(None);
    };

    Ok(
        (pairing.profile.broken.is_none() && pairing.profile.models.contains(&model))
            .then_some(pairing),
    )
}

/// Finish what answering a Question Set started, and say what it did to the
/// Conversation it was asked from.
///
/// The store hands back what happened and says nothing about it — see
/// [`store::Taken`] — so this is where a proposal settled becomes a line in the
/// log. All of the outcomes are unremarkable but one, which cannot happen — and
/// that is exactly why it is worth saying when it does.
///
/// An accepted proposal settles the Direction, and the session that proposed is
/// the one that produces what it asked for.
///
/// **Whatever a pick asks for is written there, by the session that proposed.**
/// That session is idling on the ask and the Response is on its way back to it,
/// so nothing is ended and nothing is launched: what Verkstead does is tell the
/// interview waiting on the session already running, which sees the artifact
/// out and carries the Conversation on from there — see [`write_the_artifact`]. The Conversation
/// stays grilling until then, because the grilling is what is still happening.
///
/// Which artifact differs, and inline's is the handoff itself: the work runs
/// under the other Profile in a session of its own, so everything the grilling
/// settled has to be written down before it ends — and written *after* the pick,
/// shaped by whatever the human said beside it.
///
/// Nothing here is refused for: by the time this runs the Response is stored and
/// the store has recorded the pick. What a session that could not be picked up
/// leaves behind is something to see in the log, and no more than that. A stop
/// is written about a run that stopped — see [`crate::stopping`] — and this is not
/// one.
pub(crate) async fn settle_a_proposal(
    state: &AppState,
    set_id: i64,
    proposed: Option<store::Proposed>,
) {
    use store::{Directing, Proposed};

    let picked = match proposed {
        // The ordinary Set, carrying no proposal at all — which is nearly every
        // Set a grilling asks.
        None => return,
        Some(Proposed::SentBack) => {
            tracing::info!(
                set_id,
                "a wrap-up proposal was not accepted; the grilling carries on with the Response"
            );
            return;
        }
        Some(Proposed::Accepted {
            direction,
            directing: Directing::Writing,
        }) => {
            tracing::info!(
                set_id,
                ?direction,
                "a wrap-up proposal was accepted with a direction picked on it"
            );
            direction
        }
        Some(Proposed::Accepted {
            directing: Directing::NotGrilling,
            ..
        }) => {
            tracing::debug!(
                set_id,
                "a wrap-up proposal was accepted for a Conversation that had already left grilling"
            );
            return;
        }
        Some(Proposed::Accepted {
            directing: Directing::NoSuchConversation,
            ..
        }) => {
            tracing::error!(
                set_id,
                "a wrap-up proposal names a Conversation that is not there, so nothing was armed"
            );
            return;
        }
    };

    // Which Conversation the grilling was of. Read back rather than passed in:
    // one of the two endpoints that take a Response knows and the other does
    // not, and a Set is on exactly one Timeline either way.
    let conversation_id = match store::asked_from(&state.pool, set_id).await {
        Ok(Some(id)) => id,
        Ok(None) => {
            tracing::error!(set_id, "an accepted proposal is on no Timeline");
            return;
        }
        Err(error) => {
            tracing::error!(error = ?error, set_id, "reading which Conversation a proposal was asked from failed");
            return;
        }
    };

    if !write_the_artifact(state, conversation_id, picked) {
        // A Conversation grilling with nothing grilling it, which is a thing to
        // see in the log: the pick is recorded, so the human's answer stands, and
        // there is nothing here to stop over — no session ran and went wrong.
        tracing::error!(
            conversation_id,
            ?picked,
            "the grilling session is not running, so nothing is watching for what the pick asked for"
        );
    }
}

/// Tell the interview waiting on the grilling session what the human picked, so
/// the session's Done signal is checked against the picked Direction's artifact.
///
/// Nothing is started: the session is the one that proposed, it is idling on the
/// blocking ask the Response is being delivered through, and it goes on from
/// there with the whole thread still in its context. What changes is the wait
/// the **Interview** Activity is holding on it — the session's Done signal,
/// checked against the artifact the pick asked for, is what ends it, and the
/// Direction is the Outcome it ends in. Which artifact each direction ends on,
/// and where each Outcome carries the Conversation, is
/// [`crate::activities::interview::run`]'s.
///
/// **Latest pick wins.** A pick lets the agent proceed and never makes it: it
/// may come back with another Set instead, with a fresh proposal on it if it
/// wants the direction reconsidered, and a pick on that one supersedes — see
/// [`crate::followers`].
///
/// Whether the interview was there to hear it. `false` is a Conversation with no
/// interview running, which has nothing to check a signal *against*: the pick is
/// recorded, so the human's answer stands, and what to make of a pick with
/// nothing grilling it is said by the caller rather than here.
fn write_the_artifact(state: &AppState, id: i64, direction: Direction) -> bool {
    state.followers.picked(id, direction)
}

/// Record that the grilling is over and the work is being built.
///
/// Called once a grilling's own tail has landed and the session has been seen
/// out — the backlog a task list writes, or the handoff an inline build is
/// primed from — which is the one moment the artifact it was writing is
/// certainly finished.
///
/// A roadmap tail has no counterpart here. Its session goes on past the artifact
/// to the pull request, and what records *that* is the move it makes — see
/// [`crate::wrapping::opened`].
///
/// Nothing is refused for: the artifact is in hand by the time this runs, and a
/// move that would not record is something to see in the log.
pub(crate) async fn grilling_over(state: &AppState, id: i64) {
    match store::start_implementing(&state.pool, id).await {
        Ok(store::Implementing::Started) => {
            tracing::info!(
                conversation_id = id,
                "a grilling's tail has landed, so the work is being built"
            )
        }
        Ok(store::Implementing::NotGrilling) => tracing::debug!(
            conversation_id = id,
            "a grilling's tail landed for a Conversation that had already left grilling"
        ),
        Ok(store::Implementing::NoSuchConversation) => tracing::error!(
            conversation_id = id,
            "a grilling's tail landed for a Conversation that is not there"
        ),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "the work could not be recorded as being built")
        }
    }
}

/// Put the row that says the backlog landed on the Conversation's Timeline.
///
/// Called where the runner sees the landing, which is the moment it moves the
/// Conversation on: the plan commit is what puts `.tasks/` under version
/// control, and from here there is a list to work through. What the row fixes is
/// the position — the card drawn at it is read off the Worktree when somebody
/// looks, exactly as the pinned one is.
///
/// Refusing for nothing, and its own call rather than part of the move beside
/// it. A Conversation implementing without a row is a Conversation whose backlog
/// landed before there were rows — which is every one of them from before this,
/// and none of them is broken by it.
pub(crate) async fn backlog_landed(state: &AppState, id: i64) {
    landed(id, store::record_backlog(&state.pool, id).await, "backlog")
}

/// And the row that says the roadmap landed, which is the same thing one level
/// up: the staging session committed `docs/roadmaps/`, and the stages it names
/// are what the effort is against from here.
///
/// This is also where a roadmap Conversation's **own** roadmap is recorded, and
/// it is the one moment there is to do it: writing the roadmap was the
/// selection, so the name is settled the moment Verkstead sees it land. Recorded
/// only where the branch created exactly one — see [`crate::stages::created`].
/// A branch that created two planned two efforts in one go and there is nothing
/// to prefer between them; a branch that created none amended somebody else's.
/// Either way nothing is recorded and the wrap-up starts no stage, saying so.
///
/// `worktree` is `None` for a Conversation whose Worktree has gone, which is
/// nowhere to read a branch off: the Timeline row is still stamped, because
/// where the roadmap landed is a fact about the past.
pub(crate) async fn roadmap_landed(state: &AppState, id: i64, worktree: Option<&Path>, base: &str) {
    let wrote = match worktree {
        Some(worktree) => {
            let worktree = worktree.to_owned();
            let base = base.to_owned();

            // Off the runtime's threads: two git reads against a checkout.
            match tokio::task::spawn_blocking(move || crate::stages::created(&worktree, &base))
                .await
            {
                Ok(created) => only(created),
                Err(error) => {
                    tracing::error!(error = ?error, conversation_id = id, "reading which roadmap a branch wrote failed");
                    None
                }
            }
        }
        None => None,
    };

    if wrote.is_none() {
        tracing::info!(
            conversation_id = id,
            "the branch did not write exactly one roadmap, so none was recorded against it",
        );
    }

    landed(
        id,
        store::record_roadmap(&state.pool, id, wrote.as_deref()).await,
        "roadmap",
    )
}

/// The one thing in a set, or `None` where there is not exactly one.
///
/// Two roadmaps written in one go are two efforts planned together, and nothing
/// here gets to pick between them: picking the first in name order is the bug
/// this whole change is about, stored rather than re-derived.
fn only(created: std::collections::BTreeSet<String>) -> Option<String> {
    let mut created = created.into_iter();

    created.next().filter(|_| created.next().is_none())
}

/// What the two above do with what the store answered, which is the same thing
/// twice: say what happened, and carry on either way.
fn landed(id: i64, stamped: Result<store::Landed>, what: &str) {
    match stamped {
        Ok(store::Landed::Stamped) => {
            tracing::info!(
                conversation_id = id,
                what,
                "a list has landed, so it is on the record"
            )
        }
        Ok(store::Landed::Already) => tracing::debug!(
            conversation_id = id,
            what,
            "a list landed a second time, and the record already says where it landed"
        ),
        Ok(store::Landed::NoSuchConversation) => tracing::error!(
            conversation_id = id,
            what,
            "a list landed for a Conversation that is not there"
        ),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, what, "a list landing could not be recorded")
        }
    }
}

/// Put the handoff the grilling wrote on the Timeline, refusing for nothing —
/// which is [`take_handoff`] with the one thing its caller does about a failure
/// done where the reason for it is.
///
/// The inline tail alone, because inline is the one direction whose work crosses
/// into a session of its own: what a task list or a roadmap settled is the
/// artifact it committed, read by whoever comes next out of the repository. And
/// it is called where the Conversation is about to move, so a handoff that could
/// not be read is a thing to see in the log rather than something to stop for —
/// what it costs is the document beside the work, and the work itself is where
/// it is either way.
pub(crate) async fn hand_over(state: &AppState, id: i64) {
    if let Err(error) = take_handoff(state, id).await {
        tracing::error!(error = ?error, conversation_id = id, "the handoff could not be put on the Timeline");
    }
}

/// Take the handoff document the grilling wrote and put it on the Timeline.
///
/// Taken after the session has ended, so that what is read is a finished
/// document rather than one still being written. A grilling that never wrote one
/// leaves nothing to take, which is a thing to note and not a failure — see
/// [`crate::handoffs::Handoffs::take`].
async fn take_handoff(state: &AppState, conversation_id: i64) -> Result<()> {
    let handoffs = Handoffs::under(&state.data_dir);

    let written = tokio::task::spawn_blocking(move || handoffs.take(conversation_id)).await?;

    let Some(written) = written else {
        tracing::warn!(
            conversation_id,
            "a grilling ended without writing a handoff, so what follows has the Brief alone"
        );
        return Ok(());
    };

    if !store::record_handoff(&state.pool, conversation_id, &written).await? {
        tracing::error!(
            conversation_id,
            "a handoff was written for a Conversation that is not there"
        );
    }

    Ok(())
}

/// Save what the human has written into the Brief.
///
/// **And fill the Target out of it.** A pull request URL or a `#number` is
/// unambiguous anywhere in prose, so a Brief that names one names the work this
/// Conversation is about — and the field is where Start looks, so a page
/// showing it empty over a name the press would have found would be the field
/// lying about what is going to happen.
///
/// **A Brief that is one pull request URL and nothing else fills two more**: the
/// Repo, onto the registered one whose origin is the URL's repository, and the
/// Process, with Fix Merge Issues. Pasting a pull request and nothing besides is
/// asking for it to be made mergeable; prose about one is not, and nor is a
/// bare `#41`, which names no repository. See ADR-0020.
///
/// Never over what the human picked. Each field is the fill's while it holds
/// what the fill last wrote — so it corrects itself as the URL is typed — and
/// the human's own from the moment they write in it, which is
/// [`store::fill_target`]'s, [`store::fill_repo`]'s and
/// [`store::fill_process`]'s whole job. Nothing is undone when the name leaves
/// the Brief. And only where the save landed — a Brief refused for being frozen
/// is one whose fields froze with it.
pub(crate) async fn save_brief(
    pool: &SqlitePool,
    config: &Config,
    id: i64,
    markdown: &str,
) -> Result<BriefSaved> {
    let saved = match store::save_brief(pool, id, markdown).await? {
        store::Edited::Saved => BriefSaved::Saved,
        store::Edited::NoSuchConversation => BriefSaved::NoSuchConversation,
        store::Edited::NotDrafting => BriefSaved::NotDrafting,
    };

    if saved != BriefSaved::Saved {
        return Ok(saved);
    }

    if let Some(named) = crate::targets::pull_request_in(markdown) {
        store::fill_target(pool, id, &written(&named)).await?;
    }

    if let Some(repository) =
        crate::targets::pull_request_named(markdown).and_then(|named| named.repository)
    {
        fill_repo(pool, config, id, &repository).await?;
        store::fill_process(pool, id, store::Process::FixMergeIssues).await?;
    }

    Ok(saved)
}

/// Move a Draft onto the registered Repo whose origin is `repository` on GitHub,
/// where its Repo is still the Brief's to fill.
///
/// **By origin and nothing else**, compared without regard to case: a directory
/// name is not a repository, which is [`crate::matching`]'s stance. Where two
/// registered Repos are clones of it, the one the Draft is already on stays,
/// and otherwise the first the registry lists is taken.
///
/// No Repo with that origin leaves the Draft where it is, and so does every
/// refusal a move would meet — a companion under another Author, an adoption, a
/// branch already made — without a word: Start names a mismatch between the
/// Repo and the pull request by itself, should the human press on regardless.
async fn fill_repo(pool: &SqlitePool, config: &Config, id: i64, repository: &str) -> Result<()> {
    let Some(standing) = store::repo_to_fill(pool, id).await? else {
        return Ok(());
    };

    let registered = store::registered_repos(pool).await?;
    let repository = repository.to_owned();
    let matching: Vec<i64> = tokio::task::spawn_blocking(move || {
        registered
            .into_iter()
            .filter(|repo| {
                crate::repos::origin(&repo.path)
                    .and_then(|origin| crate::matching::github_repository(&origin))
                    .is_some_and(|theirs| theirs.eq_ignore_ascii_case(&repository))
            })
            .map(|repo| repo.id)
            .collect()
    })
    .await?;

    let onto = if matching.contains(&standing) {
        standing
    } else if let Some(&first) = matching.first() {
        first
    } else {
        return Ok(());
    };

    if onto != standing && other_author_onto(pool, config, id, onto).await?.is_some() {
        return Ok(());
    }

    store::fill_repo(pool, id, onto).await?;

    Ok(())
}

/// A pull request the Brief named, written back into the Target field the way
/// somebody typing it there would have written it.
///
/// The URL where the Brief carried one and `#<n>` where it carried a bare
/// number, which is what the human wrote either way — the field is theirs to
/// read and to correct, so what stands in it is their own name for the thing
/// rather than a rendering of what was parsed out of it.
fn written(named: &crate::targets::NamedPullRequest) -> String {
    match &named.repository {
        Some(repository) => format!("https://github.com/{repository}/pull/{}", named.number),
        None => format!("#{}", named.number),
    }
}

/// Name what a drafting Conversation is pointed at, or take the name away.
///
/// The **Target**: a pull request URL, a `#number` or a branch, in one field
/// because which of the three it is, is decided at Start and not while it is
/// being typed. Blank is the field cleared — what the human means by emptying
/// it is *nothing yet*, and there is no target called nothing.
///
/// **Nothing is asked of git or of GitHub here.** The Branch field beside it
/// runs `git check-ref-format`, which is exactly why this is not that field: a
/// pull request URL is not a well-formed ref and is the commonest thing to put
/// here. What the string names is settled at the press, where there is a GitHub
/// to ask about a number and an origin to ask about a branch.
pub(crate) async fn set_target(pool: &SqlitePool, id: i64, target: &str) -> Result<TargetRecorded> {
    let target = target.trim();
    let named = (!target.is_empty()).then_some(target);

    Ok(match store::set_target(pool, id, named).await? {
        store::Edited::Saved => TargetRecorded::Recorded,
        store::Edited::NoSuchConversation => TargetRecorded::NoSuchConversation,
        store::Edited::NotDrafting => TargetRecorded::NotDrafting,
    })
}

/// Put a file on a Conversation for its sessions to read.
///
/// Two writes in one order that matters: the bytes into the Conversation's own
/// directory, and then the row that says they are there. A file on disk with no
/// row is a stray the Cleanup takes with the directory; a row naming a file
/// nobody wrote is a pill that opens nothing and a listing an agent cannot
/// follow.
///
/// The name comes back as it stands on disk rather than as it was sent: a name
/// already taken is counted up rather than overwritten — see
/// [`crate::attachments::Attachments::keep`] — and the composer draws what the
/// record says.
///
/// Refused off the state the Brief is refused off, which is the same freeze:
/// attachments are attached and removed while the round drafts, and fixed once
/// the work starts. Asked twice: once before the bytes are written, so that the
/// ordinary refusal writes nothing, and again where the row is, under the lock
/// it is written under — see [`store::attach_to_draft`]. A start pressed between
/// the two is refused there, and the file already written is taken away again.
pub(crate) async fn attach(state: &AppState, id: i64, name: &str, body: &[u8]) -> Result<Attached> {
    if body.len() > attachments::MAX_BYTES {
        return Ok(Attached::TooLarge);
    }

    if !attachments::plain(name) {
        return Ok(Attached::NotAName);
    }

    if let Some(refusal) = not_drafting(&state.pool, id).await? {
        return Ok(match refusal {
            Frozen::NoSuchConversation => Attached::NoSuchConversation,
            Frozen::NotDrafting => Attached::NotDrafting,
        });
    }

    let directories = Attachments::under(&state.data_dir);

    // Blocking work, off the runtime's threads: a 32 MB write is not something
    // to do in the middle of an async task other requests are waiting behind.
    let kept = {
        let name = name.to_owned();
        let body = body.to_vec();
        tokio::task::spawn_blocking(move || directories.keep(id, &name, &body)).await??
    };

    let refused = match store::attach_to_draft(&state.pool, id, &kept, body.len() as i64).await? {
        store::Attaching::Attached(attachment) => {
            return Ok(Attached::Attached {
                attachment: attachments::view(attachment),
            });
        }
        store::Attaching::NoSuchConversation => Attached::NoSuchConversation,
        store::Attaching::NotDrafting => Attached::NotDrafting,
    };

    let directories = Attachments::under(&state.data_dir);
    tokio::task::spawn_blocking(move || directories.drop_file(id, &kept)).await??;

    Ok(refused)
}

/// And take one off again, file and row together.
///
/// The row first, refused off the freeze under the lock it is taken under — see
/// [`store::detach_from_draft`] — and handing back the name, which is the only
/// thing that says which file in the directory this is. The file after it, for
/// [`attach`]'s reason: a file left with no row is a stray the Cleanup takes,
/// where a row left with no file is a pill that opens nothing.
///
/// An attachment that is not there is [`AttachmentRemoved::Removed`] rather
/// than a refusal, the way a companion's removal is: what the press asked for
/// is that it be gone.
pub(crate) async fn detach(
    state: &AppState,
    id: i64,
    attachment: i64,
) -> Result<AttachmentRemoved> {
    let found = match store::detach_from_draft(&state.pool, id, attachment).await? {
        store::Detaching::Detached(found) => found,
        store::Detaching::NoSuchConversation => return Ok(AttachmentRemoved::NoSuchConversation),
        store::Detaching::NotDrafting => return Ok(AttachmentRemoved::NotDrafting),
    };

    if let Some(found) = found {
        let directories = Attachments::under(&state.data_dir);
        tokio::task::spawn_blocking(move || directories.drop_file(id, &found.name)).await??;
    }

    Ok(AttachmentRemoved::Removed)
}

/// One attached file, for reading it back: the name it is stored under and
/// where it stands on disk.
///
/// **The one read of an attachment there is.** Everything else about them is
/// written and taken away — the row and the bytes go up together and come off
/// together — and what wants a file back is the compose page moving a saved
/// draft onto another device (ADR-0020, *Drafting on a device*): a file on the
/// old device's Data Directory is read off it and put on the new Conversation
/// through the route a paperclip uses.
///
/// Refused by nothing but the pair naming no row. The Brief's freeze is what
/// stops a file being *changed*, and a Conversation past drafting is one whose
/// files are worth reading like any other — a Share's row of pills names them,
/// and a session in the worktree reads them off the disk.
///
/// The path is not opened here: what a reader does with it is hand it to the
/// browser as it arrives — see `read_attachment` in [`crate::ui`] — so a file
/// the row names and the directory no longer holds is that reader's to refuse.
pub(crate) async fn attached_file(
    state: &AppState,
    id: i64,
    attachment: i64,
) -> Result<Option<(String, PathBuf)>> {
    let Some(found) = store::attachment(&state.pool, id, attachment).await? else {
        return Ok(None);
    };

    let path = Attachments::under(&state.data_dir).file(id, &found.name);

    Ok(Some((found.name, path)))
}

/// The draft's work has moved to another device: say so on its Timeline, and
/// close it.
///
/// **Two acts in one request because they are one act.** A move is the compose
/// page's replay run against a Conversation that already exists — the Brief, the
/// branch and the files replayed onto a Conversation made on the other device —
/// and the last thing it does is finish with the draft here. A close alone would
/// leave a Closed draft that says nothing about where its work went, which is
/// exactly what the human coming back to it weeks later needs to read; a notice
/// alone would leave two drafts of one piece of work.
///
/// **The notice first, so that it is on the record whatever the close does.**
/// Closing walks a session, a worktree per checkout and a directory, and the
/// words are what this request is here for — a notice written after a close that
/// failed would be a move nothing recorded. Nothing between them can be lost the
/// other way round: a Closed Conversation takes a notice like any other.
///
/// **Named by the machine rather than by its id**, which is what the browser
/// sends along — see [`ConversationMove`]. The device the work
/// went to is a member of *the browser's* device rather than necessarily of this
/// one: a laptop moves a draft from the desktop to the WSL beside it, and the
/// desktop may never have been linked to the WSL. So the name comes with the id
/// from the one machine that knows both, and the id is written beside it for
/// whoever reads this back against a cluster whose names have moved.
pub(crate) async fn moved(
    state: &AppState,
    id: i64,
    to: &ConversationMove,
) -> Result<ConversationClosed> {
    let said = format!(
        "This draft's work moved to **{}**, where it's conversation {}. \
         Nothing was left to do here, so this one is closed.\n\n\
         The device is `{}`.",
        to.name, to.conversation, to.device,
    );

    if !store::note(&state.pool, id, &said).await? {
        return Ok(ConversationClosed::NoSuchConversation);
    }

    close(state, id).await
}

/// The Brief's files, in the shape the workbench draws them.
///
/// The Brief's alone rather than every file in the Conversation's directory:
/// what this fills is the row of pills under the Brief — the composer's while it
/// drafts, the frozen pane's after it, and a Share's copy of that row — and a
/// file put on an Answer is drawn under the Question it answers, on that Set's
/// own page. Both are in the one directory all the same, which is what the
/// record says and what a session's prompt lists.
pub(crate) async fn attached(pool: &SqlitePool, id: i64) -> Result<Vec<AttachmentView>> {
    Ok(store::attachments(pool, id)
        .await?
        .into_iter()
        .filter(|attachment| attachment.origin == store::Origin::Brief)
        .map(attachments::view)
        .collect())
}

/// Put a declared MCP server on a Conversation, for every session of it to be
/// launched with.
///
/// **The name and nothing else.** What is written down is a reference to a
/// declaration on the settings page, read afresh wherever the URL and the
/// headers are actually wanted — so a URL corrected there fixes every
/// Conversation that attached that server, and this never has to be written
/// again.
///
/// Refused off the state a file is refused off, which is the same freeze: a
/// Conversation's servers are attached and taken off while the round drafts,
/// and fixed once the work starts.
///
/// And refused where nothing of that name is declared. The menu is drawn from
/// what the settings held a moment ago, so a declaration deleted between the
/// drawing and the press would otherwise make a chip that was born pointing at
/// nothing — which is not the same thing as the chip whose declaration went
/// afterwards, that one being a reference the human made while it meant
/// something.
///
/// And refused where two live declarations clash over the name, for the same
/// reason: a session would be handed neither, so the chip would be born broken.
pub(crate) async fn attach_server(state: &AppState, id: i64, name: &str) -> Result<ServerAttached> {
    match state.settings.config().declaration_of(name) {
        Declaration::One(_) => {}
        Declaration::Gone => return Ok(ServerAttached::NoSuchServer),
        Declaration::Clash => return Ok(ServerAttached::Clashes),
    }

    // Whether there was one to put on is nothing to report: a name the
    // Conversation holds already is the state the press asked for — see
    // [`store::attach_mcp_server`]. The freeze is asked under the lock the row
    // is written under, as the Brief's is.
    Ok(
        match store::attach_mcp_server_to_draft(&state.pool, id, name).await? {
            store::Edited::Saved => ServerAttached::Attached,
            store::Edited::NoSuchConversation => ServerAttached::NoSuchConversation,
            store::Edited::NotDrafting => ServerAttached::NotDrafting,
        },
    )
}

/// And take one off again, which is the × on its chip.
///
/// Nothing is asked about the declarations here, and deliberately: the chip the
/// human is most likely to be taking off is the one whose declaration has gone,
/// and a removal that needed the server to still exist would be the one press
/// that could not undo the state it is complaining about.
pub(crate) async fn detach_server(state: &AppState, id: i64, name: &str) -> Result<ServerRemoved> {
    Ok(
        match store::detach_mcp_server_from_draft(&state.pool, id, name).await? {
            store::Edited::Saved => ServerRemoved::Removed,
            store::Edited::NoSuchConversation => ServerRemoved::NoSuchConversation,
            store::Edited::NotDrafting => ServerRemoved::NotDrafting,
        },
    )
}

/// The Conversation's MCP servers, in the shape the workbench draws them: each
/// name, whether the settings still declare one by it, and whether two
/// declarations clash over it.
///
/// The settings are read here rather than sent to the page beside the record,
/// because what the page has to draw is one chip per name and the facts it needs
/// about each are these — the URL is no business of a viewer's and the headers
/// beside it are secrets.
///
/// Read rather than remembered, which is the declarations' own contract: one
/// added, corrected, deleted or replicated in takes effect on the next thing
/// that asks.
pub(crate) async fn attached_servers(state: &AppState, id: i64) -> Result<Vec<AttachedServerView>> {
    let config = state.settings.config();

    Ok(store::mcp_servers(&state.pool, id)
        .await?
        .into_iter()
        .map(|name| {
            let declaration = config.declaration_of(&name);

            AttachedServerView {
                declared: declaration != Declaration::Gone,
                clashes: declaration == Declaration::Clash,
                name,
            }
        })
        .collect())
}

/// What the live declarations name, as of this moment, a clashing name once per
/// declaration.
///
/// Read rather than remembered, which is the declarations' own contract: one
/// added, corrected, deleted or replicated in takes effect on the next thing
/// that asks. A half-written entry is no declaration and never reaches here.
pub(crate) fn declared_servers(state: &AppState) -> Vec<String> {
    state
        .settings
        .config()
        .mcp_servers()
        .iter()
        .filter_map(|server| server.name().map(str::to_owned))
        .collect()
}

/// Put an installed Skill Pack on a Conversation, for every session of it to
/// be given mounted at `/verkstead/skills/<name>/` and listed in its prompt.
///
/// [`attach_server`]'s rules for a pack: the name and nothing else, refused
/// once the round has started, and refused where no plugin loaded on this
/// device provides a pack of that name — a pack disabled between the menu's
/// drawing and the press would otherwise make a chip born gone. The built-in
/// `verkstead` is never attached: every session has it already.
pub(crate) async fn attach_pack(state: &AppState, id: i64, name: &str) -> Result<PackAttached> {
    if !offered_packs(state).iter().any(|pack| pack.name == name) {
        return Ok(PackAttached::NoSuchPack);
    }

    Ok(
        match store::attach_skill_pack_to_draft(&state.pool, id, name).await? {
            store::Edited::Saved => PackAttached::Attached,
            store::Edited::NoSuchConversation => PackAttached::NoSuchConversation,
            store::Edited::NotDrafting => PackAttached::NotDrafting,
        },
    )
}

/// And take one off again — asking nothing about the plugins, for
/// [`detach_server`]'s reason: the chip most likely to be taken off is the one
/// whose pack has gone.
pub(crate) async fn detach_pack(state: &AppState, id: i64, name: &str) -> Result<PackRemoved> {
    Ok(
        match store::detach_skill_pack_from_draft(&state.pool, id, name).await? {
            store::Edited::Saved => PackRemoved::Removed,
            store::Edited::NoSuchConversation => PackRemoved::NoSuchConversation,
            store::Edited::NotDrafting => PackRemoved::NotDrafting,
        },
    )
}

/// The Conversation's Skill Packs, in the shape the workbench draws them: each
/// name, and whether a plugin loaded on this device still provides it.
pub(crate) async fn attached_packs(state: &AppState, id: i64) -> Result<Vec<AttachedPackView>> {
    let offered = offered_packs(state);

    Ok(store::skill_packs(&state.pool, id)
        .await?
        .into_iter()
        .map(|name| AttachedPackView {
            installed: offered.iter().any(|pack| pack.name == name),
            name,
        })
        .collect())
}

/// What the Attach menu offers of the Skill Packs: every one an enabled
/// installed plugin provides that loaded on this device, as of the last load.
pub(crate) fn offered_packs(state: &AppState) -> Vec<OfferedPack> {
    state
        .plugins
        .packs()
        .into_iter()
        .map(|pack| OfferedPack {
            name: pack.name,
            plugin: pack.plugin,
            skills: pack.skills,
        })
        .collect()
}

/// Why a Conversation's files are not the human's to change, or `None` where
/// they are.
///
/// The Brief's own guard, asked of the state alone: a Conversation past drafting
/// has a frozen Brief, and what freezes with it freezes at the same moment.
/// **Only the early word** — what [`attach`] asks before it writes any bytes.
/// The answer that counts is the store's, asked under the lock the row is
/// written under, because a start pressed after this look would otherwise have
/// the file land on work already under way.
enum Frozen {
    NoSuchConversation,
    NotDrafting,
}

async fn not_drafting(pool: &SqlitePool, id: i64) -> Result<Option<Frozen>> {
    Ok(match store::state(pool, id).await? {
        None => Some(Frozen::NoSuchConversation),
        Some(store::Lifecycle::Draft) => None,
        Some(_) => Some(Frozen::NotDrafting),
    })
}

/// Name the branch the work will be done on, or hand the naming of it back to
/// Verkstead.
///
/// Whether the name is usable is git's to say, not a list of forbidden
/// characters here: the branch this names is one git will be asked to create,
/// and the only opinion that will matter then is the one being asked now.
///
/// Blank is the field cleared rather than a name git would refuse, so it is
/// never asked about: what the human means by emptying that field is *choose
/// one for me*, and what stands again is the name Verkstead prefilled the
/// record with. Which is why it is answered as a rename like any other — the
/// name has changed hands, and the card has nothing to say about it beyond the
/// placeholder coming back.
pub(crate) async fn rename_branch(
    pool: &SqlitePool,
    id: i64,
    branch: &str,
) -> Result<BranchRenamed> {
    let branch = branch.trim().to_owned();

    if !branch.is_empty()
        && !tokio::task::spawn_blocking({
            let branch = branch.clone();
            move || is_branch_name(&branch)
        })
        .await?
    {
        return Ok(BranchRenamed::NotABranchName);
    }

    let named = (!branch.is_empty()).then_some(branch.as_str());

    Ok(match store::rename_branch(pool, id, named).await? {
        store::Edited::Saved => BranchRenamed::Renamed,
        store::Edited::NoSuchConversation => BranchRenamed::NoSuchConversation,
        store::Edited::NotDrafting => BranchRenamed::NotDrafting,
    })
}

/// Record the branch the work comes off, or put the Conversation back on the
/// default-branch rule.
///
/// What is stored is the name, not the commit it stands at: the choice is one of
/// the repository's branches, and what the human means by picking one is *come
/// off whatever is on it when this starts* — so it is resolved at grill start
/// and not before. Blank counts as clearing it — a choice unmade is the human
/// taking the override away, not naming a branch called nothing.
///
/// Refused unless the repository really has a branch by that name, asked of the
/// branches themselves rather than of `rev-parse`: a sha or a tag resolves and
/// is still not something this stores, there being no way to pick one.
pub(crate) async fn set_base_branch(
    pool: &SqlitePool,
    id: i64,
    asked: Option<&str>,
) -> Result<BaseRecorded> {
    let asked = asked.map(str::trim).filter(|asked| !asked.is_empty());

    if let Some(branch) = asked {
        // The repository to ask is the Conversation's own, so the Conversation
        // has to be there before there is anywhere to ask.
        let Some(conversation) = store::load_conversation(pool, id).await? else {
            return Ok(BaseRecorded::NoSuchConversation);
        };

        // Past drafting is answered here rather than by the store below, so that
        // a Conversation whose base was frozen months ago is told *that* rather
        // than told about a branch the repository has since lost. The store
        // asks again all the same: this read and that write are not one moment.
        if conversation.state != store::Lifecycle::Draft {
            return Ok(BaseRecorded::NotDrafting);
        }

        let branch = branch.to_owned();
        let known = tokio::task::spawn_blocking(move || {
            worktrees::branches(&conversation.repo.path).contains(&branch)
        })
        .await?;

        if !known {
            return Ok(BaseRecorded::NoSuchBranch);
        }
    }

    Ok(match store::set_base_commit(pool, id, asked).await? {
        store::Edited::Saved => BaseRecorded::Recorded,
        store::Edited::NoSuchConversation => BaseRecorded::NoSuchConversation,
        store::Edited::NotDrafting => BaseRecorded::NotDrafting,
    })
}

/// Move a drafting Conversation onto another registered Repo.
///
/// Thin over the store, and for [`add_companion`]'s reason with one more behind
/// it: everything a switch decides — which repository, what its base goes back
/// to, and which companion is no longer one — is a question about the rows, and
/// nothing has been checked out to ask git about. The two refusals that matter
/// are the ones saying something *has* been settled elsewhere: a worktree, which
/// the store answers off the row it wrote, and an adoption, whose repository was
/// settled by the roadmap — or by the pull request — rather than by the human.
///
/// And one question that is not about the rows: whose the Repo switched onto
/// is. Every companion is kept but the one it becomes, so one under another
/// Author is refused by name rather than dropped — see [`other_author`].
pub(crate) async fn switch_repo(
    pool: &SqlitePool,
    config: &Config,
    id: i64,
    repo_id: i64,
) -> Result<RepoSwitched> {
    if let Some(other) = other_author_onto(pool, config, id, repo_id).await? {
        return Ok(RepoSwitched::OtherAuthor(other));
    }

    Ok(match store::switch_repo(pool, id, repo_id).await? {
        store::Switched::Switched => RepoSwitched::Switched,
        store::Switched::NoSuchConversation => RepoSwitched::NoSuchConversation,
        store::Switched::NotDrafting => RepoSwitched::NotDrafting,
        store::Switched::Adopting => RepoSwitched::Adopting,
        store::Switched::NoSuchRepo => RepoSwitched::NoSuchRepo,
    })
}

/// The companion a move onto `repo_id` would leave under another Author than
/// that Repo's, where there is one: every companion is kept but the one the
/// Repo becomes. See [`other_author`].
async fn other_author_onto(
    pool: &SqlitePool,
    config: &Config,
    id: i64,
    repo_id: i64,
) -> Result<Option<OtherAuthor>> {
    let (Some(conversation), Some(onto)) = (
        store::load_conversation(pool, id).await?,
        store::registered_repo(pool, repo_id).await?,
    ) else {
        return Ok(None);
    };

    let kept = conversation
        .companions
        .iter()
        .map(|companion| &companion.repo)
        .filter(|companion| companion.id != onto.id);

    Ok(other_author(config, &onto, kept))
}

/// The Processes a Conversation can actually be started on: the ones whose
/// stage has landed.
///
/// **The server's list, and the viewer keeps the other** — the rows the picker
/// draws, in `web/src/workbench/processes.ts`. Two places rather than one
/// because they are two different statements: this is what the record will
/// accept, and that is what the human is offered. A stage that brings a Process
/// to life adds to both, and each of them is written knowing the other is there.
///
/// All five, the last of them landing with Fix Merge Issues: the record reads
/// and writes exactly this set — see [`store::Process`] — so nothing is held
/// back here today. The list stays all the same, because it is the mechanism
/// rather than the tally: a Process is spelled in [`store::Process`] before
/// there is a stage that can run it, and this is where it waits.
const LANDED: &[Process] = &[
    Process::Develop,
    Process::Tinker,
    Process::Investigate,
    Process::Review,
    Process::FixMergeIssues,
    Process::Provided,
];

/// The Process a new Draft is prefilled with where Develop is not offered:
/// the first one that is, in the order [`LANDED`] is written and the picker
/// draws its rows — Verkstead's own five, then each plugin's in the order they
/// were installed.
///
/// **Nothing is written while Develop is offered**, which is almost always:
/// a Draft with no row of its own reads as Develop, and that reading is the
/// whole of how a Conversation from before there were Processes is covered —
/// see [`store::process`]. Prefilling it would be writing a row into every new
/// Draft to say what the record already says.
///
/// `None` where nothing at all is offered: every tick off and no plugin
/// providing one. The Draft is left reading Develop and Start says it is not
/// offered, which is the truth, rather than this putting the Conversation on
/// something nobody offered either.
async fn default_process(state: &AppState) -> Option<store::Process> {
    for landed in LANDED {
        let choice = verkstead_render::ProcessChoice {
            process: *landed,
            provided: None,
        };

        let Some(process) = crate::ui::picked_process(choice) else {
            continue;
        };

        if crate::processes::offered(state, &process).await {
            return Some(process);
        }
    }

    crate::processes::listed(state)
        .await
        .into_iter()
        .find(|loaded| loaded.offered)
        .map(|loaded| store::Process::Provided {
            plugin: loaded.plugin,
            id: loaded.process.id,
        })
}

/// Say what kind of work a drafting Conversation is for.
///
/// Thin over the store with one question of its own in front of it, which is
/// the one the store deliberately does not ask: whether that Process has a stage
/// behind it yet. The record holds all five and only the landed ones can be
/// picked on, so the rest are refused here by a name that says why —
/// rather than under [`ProcessPicked::NotDrafting`], which is about this
/// Conversation and is something the human could have done differently.
///
/// Asked first, and before the Conversation is so much as looked up: a Process
/// with no stage behind it is refused for a Conversation that does not exist as
/// readily as for one that does, because what is wrong with the ask is the ask.
///
/// **A plugin's Process is picked only where it is offered**: provided by a
/// plugin that loaded here, switched on and in no trouble — the rows the
/// picker draws, which the server sends (ADR-0030, *Process*). One that is
/// not is refused as [`ProcessPicked::NotOffered`].
pub(crate) async fn pick_process(
    state: &AppState,
    id: i64,
    choice: verkstead_render::ProcessChoice,
) -> Result<ProcessPicked> {
    let pool = &state.pool;

    if !LANDED.contains(&choice.process) {
        return Ok(ProcessPicked::NotLanded);
    }

    let Some(process) = crate::ui::picked_process(choice) else {
        return Ok(ProcessPicked::NotOffered);
    };

    if !crate::processes::offered(state, &process).await {
        return Ok(ProcessPicked::NotOffered);
    }

    Ok(match store::set_process(pool, id, process).await? {
        store::Edited::Saved => ProcessPicked::Picked,
        store::Edited::NoSuchConversation => ProcessPicked::NoSuchConversation,
        store::Edited::NotDrafting => ProcessPicked::NotDrafting,
    })
}

/// Which of the host's drivers a Start hands a Process's first state to,
/// where it is one of Verkstead's own written as data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FirstRuns {
    /// The Interview, as a Develop's: [`crate::activities::interview::run`].
    Interview,
    /// Follow-up rounds, as a Tinker's: [`crate::activities::follow_up_rounds::run`].
    FollowUp,
    /// Follow-up rounds under the investigating skill, as an Investigate's:
    /// [`crate::activities::follow_up_rounds::investigating`].
    Investigation,
}

/// Add a registered Repo for the work to run alongside.
///
/// Thin over the store, and deliberately so: what a companion may be is decided
/// where the rows are — its own Repo and one already added are questions about
/// the table rather than about git — and nothing is made on disk until grilling
/// starts.
pub(crate) async fn add_companion(
    pool: &SqlitePool,
    config: &Config,
    id: i64,
    repo_id: i64,
) -> Result<CompanionAdded> {
    // Whose it is, which is a question about `config.yaml` rather than the
    // table, and so asked here: the store's refusals first where they apply —
    // its own Repo and one gone from the registry say more than an Author
    // would — and this beside them.
    if let (Some(conversation), Some(added)) = (
        store::load_conversation(pool, id).await?,
        store::registered_repo(pool, repo_id).await?,
    ) && added.id != conversation.repo.id
        && let Some(other) = other_author(config, &conversation.repo, [&added])
    {
        return Ok(CompanionAdded::OtherAuthor(other));
    }

    Ok(match store::add_companion(pool, id, repo_id).await? {
        store::Adding::Added => CompanionAdded::Added,
        store::Adding::NoSuchConversation => CompanionAdded::NoSuchConversation,
        store::Adding::NotDrafting => CompanionAdded::NotDrafting,
        store::Adding::NoSuchRepo => CompanionAdded::NoSuchRepo,
        store::Adding::OwnRepo => CompanionAdded::OwnRepo,
        store::Adding::AlreadyAdded => CompanionAdded::AlreadyAdded,
    })
}

/// The first of `companions` under another Author than `repo`, as
/// [`Config::author_of`] resolves both, named with the two of them — or `None`
/// where every one is the Repo's own Author's.
///
/// Only two Authors that are both there differ. A side with nobody resolved is
/// a Repo whose Author is gone or unpicked, which the start refuses by name of
/// its own (see [`Config::author_missing`]), or an installation with no Author
/// at all, where nothing is anybody's.
///
/// One sandbox is one environment — one `GH_TOKEN`, one git author — so this
/// is asked at every door that composes one: the add, the switch, and every cut
/// that takes companions, a stage's carry-on included (ADR-0025).
pub(crate) fn other_author<'a>(
    config: &Config,
    repo: &store::Repo,
    companions: impl IntoIterator<Item = &'a store::Repo>,
) -> Option<OtherAuthor> {
    let author = config.author_of(repo.author.as_deref())?;

    companions.into_iter().find_map(|companion| {
        let theirs = config.author_of(companion.author.as_deref())?;

        (theirs.id() != author.id()).then(|| OtherAuthor {
            companion: companion.name.clone(),
            companion_author: theirs.called().to_owned(),
            author: author.called().to_owned(),
        })
    })
}

/// And take one away again, for as long as the Conversation is still drafting.
pub(crate) async fn remove_companion(
    pool: &SqlitePool,
    id: i64,
    repo_id: i64,
) -> Result<CompanionRemoved> {
    Ok(match store::remove_companion(pool, id, repo_id).await? {
        store::Removing::Removed => CompanionRemoved::Removed,
        store::Removing::NoSuchConversation => CompanionRemoved::NoSuchConversation,
        store::Removing::NotDrafting => CompanionRemoved::NotDrafting,
    })
}

/// Say how far into a companion the work may reach.
///
/// Thin over the store for [`add_companion`]'s reason: what the switch decides
/// is what the sandbox binds and whether a branch is cut, and neither of those
/// happens until grilling starts.
pub(crate) async fn set_companion_mode(
    pool: &SqlitePool,
    id: i64,
    repo_id: i64,
    mode: CompanionMode,
) -> Result<CompanionModeChosen> {
    let mode = match mode {
        CompanionMode::ReadOnly => store::CompanionMode::ReadOnly,
        CompanionMode::ReadWrite => store::CompanionMode::ReadWrite,
    };

    Ok(
        match store::configure_companion(pool, id, repo_id, store::Change::Mode(mode)).await? {
            store::Configured::Saved => CompanionModeChosen::Chosen,
            store::Configured::NoSuchConversation => CompanionModeChosen::NoSuchConversation,
            store::Configured::NotDrafting => CompanionModeChosen::NotDrafting,
            store::Configured::NoSuchCompanion => CompanionModeChosen::NoSuchCompanion,
        },
    )
}

/// Record the branch a companion's checkout comes off, or put it back on the
/// default-branch rule.
///
/// The same shape as [`set_base_branch`] and for the same reasons — a name
/// rather than a commit, resolved at grill start, and refused unless the
/// repository really has a branch by it. The repository asked is the
/// *companion's* own: two Conversations against one companion are looking at
/// the same list, and neither is looking at the Conversation's.
pub(crate) async fn set_companion_base(
    pool: &SqlitePool,
    id: i64,
    repo_id: i64,
    asked: Option<&str>,
) -> Result<CompanionBaseRecorded> {
    let asked = asked.map(str::trim).filter(|asked| !asked.is_empty());

    if let Some(branch) = asked {
        // Where the Conversation has got to before the branches, so that a
        // Conversation frozen months ago is told *that* rather than told about
        // a branch the companion's repository has since lost. The store asks
        // again, this read and that write not being one moment.
        let Some(conversation) = store::load_conversation(pool, id).await? else {
            return Ok(CompanionBaseRecorded::NoSuchConversation);
        };

        if conversation.state != store::Lifecycle::Draft {
            return Ok(CompanionBaseRecorded::NotDrafting);
        }

        let Some(companion) = conversation
            .companions
            .into_iter()
            .find(|companion| companion.repo.id == repo_id)
        else {
            return Ok(CompanionBaseRecorded::NoSuchCompanion);
        };

        let branch = branch.to_owned();
        let known = tokio::task::spawn_blocking(move || {
            worktrees::branches(&companion.repo.path).contains(&branch)
        })
        .await?;

        if !known {
            return Ok(CompanionBaseRecorded::NoSuchBranch);
        }
    }

    Ok(
        match store::configure_companion(pool, id, repo_id, store::Change::Base(asked)).await? {
            store::Configured::Saved => CompanionBaseRecorded::Recorded,
            store::Configured::NoSuchConversation => CompanionBaseRecorded::NoSuchConversation,
            store::Configured::NotDrafting => CompanionBaseRecorded::NotDrafting,
            store::Configured::NoSuchCompanion => CompanionBaseRecorded::NoSuchCompanion,
        },
    )
}

/// Name the branch a read-write companion's work will be done on, or empty to
/// put it back on mirroring the Conversation's own.
///
/// Whether the name is usable is git's to say, as it is for the Conversation's
/// own branch — and the empty name is never asked about, because it is not a
/// name: it is the record holding none, which is what mirroring is.
pub(crate) async fn rename_companion_branch(
    pool: &SqlitePool,
    id: i64,
    repo_id: i64,
    branch: &str,
) -> Result<CompanionBranchRenamed> {
    let branch = branch.trim().to_owned();

    if !branch.is_empty()
        && !tokio::task::spawn_blocking({
            let branch = branch.clone();
            move || is_branch_name(&branch)
        })
        .await?
    {
        return Ok(CompanionBranchRenamed::NotABranchName);
    }

    Ok(
        match store::configure_companion(pool, id, repo_id, store::Change::Branch(&branch)).await? {
            store::Configured::Saved => CompanionBranchRenamed::Renamed,
            store::Configured::NoSuchConversation => CompanionBranchRenamed::NoSuchConversation,
            store::Configured::NotDrafting => CompanionBranchRenamed::NotDrafting,
            store::Configured::NoSuchCompanion => CompanionBranchRenamed::NoSuchCompanion,
        },
    )
}

/// A start refused because the Repo called `repo` has no Author of its own to
/// commit as — see [`crate::settings::Config::author_missing`].
fn unauthored_start(why: Unauthored, repo: &str) -> GrillingStarted {
    let repo = repo.to_owned();

    match why {
        Unauthored::Gone => GrillingStarted::RepoAuthorGone { repo },
        Unauthored::Unpicked => GrillingStarted::RepoAuthorUnpicked { repo },
        Unauthored::TokenAwaited => GrillingStarted::RepoAuthorTokenAwaited { repo },
    }
}

/// Why a take-up of `conversation` has nobody to commit and push as, in the
/// order [`start_grilling`] asks: the Repo's own record first, then a companion
/// under another Author, then an Author with no git name or email.
fn unauthored_take_up(config: &Config, conversation: &store::Conversation) -> Option<TakenUp> {
    let repo = || conversation.repo.name.clone();

    match config.author_missing(conversation.repo.author.as_deref()) {
        Some(Unauthored::Gone) => return Some(TakenUp::RepoAuthorGone { repo: repo() }),
        Some(Unauthored::Unpicked) => return Some(TakenUp::RepoAuthorUnpicked { repo: repo() }),
        Some(Unauthored::TokenAwaited) => {
            return Some(TakenUp::RepoAuthorTokenAwaited { repo: repo() });
        }
        None => {}
    }

    if let Some(other) = other_author(
        config,
        &conversation.repo,
        conversation
            .companions
            .iter()
            .map(|companion| &companion.repo),
    ) {
        return Some(TakenUp::OtherAuthor(other));
    }

    config
        .author_of(conversation.repo.author.as_deref())
        .and_then(Author::configured)
        .is_none()
        .then_some(TakenUp::NoGitAuthor)
}

/// Give a drafting Conversation somewhere to work: a branch off its base commit
/// and a worktree of its Repo, and the move onto the Timeline that says so.
///
/// **Three landings, and the Conversation's Process is what says which.** A
/// **Develop** one is grilled, and the session that starts is the interview
/// through which what the work becomes is settled. A **Tinker** lands in
/// Follow-up instead, and the session that starts is the follow-up's own, primed
/// with the Brief as the thing to follow up on. An **Investigate** lands in
/// Investigating, and the session that starts is the investigating one, primed
/// with the Brief as the question to find out about. Everything between the press
/// and those three lines is the same work — the fetch, the base, the branch, the
/// checkouts, the freeze and the memory — which is why it is one function rather
/// than three beside each other.
///
/// Which roles it waits on is the Process's too: Develop wants all three; a
/// Tinker is never interviewed, so it wants the two a wrap-up wants and the
/// Grilling picker is drawn for it nowhere; and an Investigate builds nothing to
/// review, so it wants the Implementation role alone.
///
/// Everything that has to be true is checked here, each refused by its own name,
/// because each is something different for the human to go and do. They are
/// checked in the order they can be: the record first, then the Profiles, then
/// the Brief, then the repository — so the answers that cost a git call are
/// asked only once the cheap ones have passed.
///
/// The order of the doing is the other way round from the recording. Git makes
/// the branch and the worktree, and only then does the store hear about it: a
/// row saying a Conversation is grilling when nothing was ever checked out would
/// be a Conversation nothing could start and nothing would clean up. The reverse
/// — a worktree on disk that the store does not know about — is a directory to
/// tidy, which is the lesser of the two.
///
/// The session comes last, for the same reason and read the same way: a
/// Conversation that is grilling with nothing grilling it is a thing to look at
/// and start again, and one that had launched an agent nothing had recorded
/// would be an agent nobody could see or stop. It is also the one part of this
/// that failing does not refuse — the branch is made, the Brief is frozen, and a
/// session that would not start is logged, leaving a Conversation that is
/// grilling with a Timeline that says so and no session on it. Not a stop
/// either: the human is at the button they have just pressed, and what a stop is
/// for is telling them about a run that stopped while nobody was watching. The
/// sweep is what finds this one, a minute later — see [`crate::stalls`].
///
/// **The fetch comes before the resolving**, whether the human picked a base or
/// left it to the rule: a remote-tracking branch is only ever as fresh as the
/// last fetch, and an unpicked base means origin's default branch rather than
/// this checkout's copy of it — so the work comes off what the remote is
/// holding now rather than off wherever the local branch was last left. A
/// repository with no remote has nothing to fetch and nothing to be stale
/// against, and is never refused for it.
///
/// **A Conversation that already has a worktree makes neither.** Its branch has
/// been worked and the directory is where that work was done, so what this does
/// for one is resolve the commit it branched from and start the session: a start
/// that made a branch would start the work over. Nothing the pipeline does
/// reaches this any more — a second round opens where it is steered, past
/// drafting already — so it is asked of the record rather than assumed away.
///
/// **And the branch name is settled here, not when the Conversation was
/// started.** A name Verkstead invented is a prefill: it is drawn nowhere, the
/// human never saw it, and by the time the branch is cut the repository may
/// well have one by that name already — an earlier Conversation's, since a
/// branch outlives the worktree it was worked in. So a taken prefill is
/// replaced with another free name rather than refused — free in every
/// repository it is about to be cut in at once, and free of what their remotes
/// hold as well as their own branches — and the record follows what was cut.
/// What *is* refused is a name the human typed on a branch that is already
/// there: that one they chose and meant, and it is theirs to think again about.
///
/// **Every companion repo is checked out here too**, and every one of them is
/// asked the same four questions in the same order and refused by the same
/// names — with the repository said, because *which one* is the whole of what
/// the human needs. A read-write companion is cut a branch of its own from its
/// base, exactly as the Conversation's repository is; a read-only one is checked
/// out detached at the commit its base resolved to, having nothing to commit.
///
/// **Every question is asked before any of them is answered.** The fetches, the
/// resolutions and the branch checks for the Conversation's repository and for
/// every companion come first, and only then is anything made — which is the
/// cheapest way to hold that a refused start leaves nothing behind. What is left
/// to unwind past that point is a `worktree add` that failed partway, and it is
/// unwound directory and branch together: a branch cut moments ago by a start
/// that then refused holds nothing worth keeping.
///
/// The whole state rather than the four pieces of it this needs: what starting a
/// grilling reaches is most of what the server holds — the store, the data
/// directory, the sessions and whoever is watching them — and a parameter list
/// of that length says less than the one name does.
pub(crate) async fn start_grilling(state: &AppState, id: i64) -> Result<GrillingStarted> {
    let pool = &state.pool;

    let Some(conversation) = store::load_conversation(pool, id).await? else {
        return Ok(GrillingStarted::NoSuchConversation);
    };

    if conversation.state != store::Lifecycle::Draft {
        return Ok(GrillingStarted::NotDrafting);
    }

    // Whether each Claude account it would run under is logged in, asked
    // before the Profiles are read so that one with no login reads as broken
    // below and is refused by name — see [`crate::logins::asked`].
    crate::logins::asked(state, chosen(&conversation)).await;

    // And which release the harness each would run is, asked in the same
    // place and for the same reason: an opencode 1.x reads as broken below and
    // the press is refused by name, rather than a session coming up on a line
    // that backend has never heard of — see [`crate::releases::asked`].
    crate::releases::asked(state, chosen(&conversation)).await;

    // Read as rows rather than judged off the ids, which is the same reading the
    // pane gets — a Profile whose pair has gone is not one to launch a session
    // under, and the id alone cannot say so.
    let grilling = crate::profiles::pairing(state, conversation.grilling_pairing.clone()).await?;
    let implementation =
        crate::profiles::pairing(state, conversation.implementation_pairing.clone()).await?;
    let review = crate::profiles::picked(state, conversation.review_pairing.clone()).await?;

    // What kind of work this is, which decides three things below: which roles
    // the press waits on, where it lands the Conversation, and which session it
    // starts in the Worktree.
    let process = conversation.process;

    // A Tinker asks exactly what a take-up asks — the Profile the work runs
    // under and the Profile the review reads under — because it is never
    // interviewed and no Grilling picker is drawn for one to have been chosen
    // on. Reused rather than written again beside it: it is the same question,
    // so it is the same answer.
    let unready = match process {
        store::Process::Tinker => unready_to_wrap(implementation.as_ref(), &review),
        // A plugin's Process runs its sessions as the implementation until its
        // roles are put behind the Agent control.
        store::Process::Investigate | store::Process::Provided { .. } => {
            unready_to_investigate(implementation.as_ref())
        }
        _ => unready(grilling.as_ref(), implementation.as_ref(), &review),
    };

    if let Some(refusal) = unready {
        return Ok(refusal.grilling());
    }

    // Kept rather than only judged: it is what the session about to start is
    // primed with, and it is frozen from the moment the Conversation moves.
    let brief = brief(pool, id).await?;

    if brief.trim().is_empty() {
        return Ok(GrillingStarted::EmptyBrief);
    }

    // A plugin's Process starts in the first state its manifest declares, and
    // only while it is offered: a plugin switched off or in trouble since the
    // pick is one nothing new starts on.
    //
    // And so does each of Verkstead's own, all five of them data — Develop,
    // Tinker and Investigate here, Review and Fix Merge Issues at the take-up
    // — while its tick stands: its first state is the word it lands in, and
    // that state's Activity is what is started.
    let manifest = crate::processes::of(state, &process);
    let provided = matches!(process, store::Process::Provided { .. });

    if (provided || manifest.is_some()) && !crate::processes::offered(state, &process).await {
        return Ok(GrillingStarted::ProcessNotOffered);
    }

    let first = manifest.and_then(|loaded| loaded.process.states.first().cloned());

    if provided && first.is_none() {
        return Ok(GrillingStarted::ProcessNotOffered);
    }

    let declared = first
        .as_ref()
        .filter(|_| provided)
        .map(|first| first.id.clone());

    // Which of the host's drivers the first state's Activity is run by, for
    // one of Verkstead's own: the Interview as a Develop's, Follow-up rounds
    // as an investigation where the state names the investigating skill, and
    // as a follow-up otherwise. `None` is a Process whose manifest this build
    // cannot read, which starts the grilling a Start always started.
    let runs = first.as_ref().and_then(|first| match &first.activity {
        crate::plugins::manifest::process::Runs::Activity(id) if id == "interview" => {
            Some(FirstRuns::Interview)
        }
        crate::plugins::manifest::process::Runs::Activity(id) if id == "follow-up-rounds" => {
            let investigating = first
                .options
                .iter()
                .any(|(key, value)| key == "skill" && value == "verkstead/investigating");

            Some(match investigating {
                true => FirstRuns::Investigation,
                false => FirstRuns::FollowUp,
            })
        }
        _ => None,
    });

    // And whoever the commit Verkstead makes on a fresh branch is by: the
    // clearing of whatever task list the base was carrying — see
    // [`crate::tasks::clear`]. Read here, with the other answers that cost
    // nothing, and *refused* below rather than here: only a press that cuts a
    // branch commits anything, and a Conversation that already has a Worktree is
    // one working where it has always worked. Whether there turns out to be a
    // list makes no difference to the refusal, because a workbench with no
    // author configured is a misconfiguration to name rather than a case to work
    // around.
    //
    // The Repo's Author, which is who everything on its branches is by — and,
    // where it has none, whether that is its own record's doing, which is
    // refused by name in the same place. As is a companion under another
    // Author, which only a hand edit or a repoint since its add can have made.
    let config = state.settings.config();
    let author = config
        .author_of(conversation.repo.author.as_deref())
        .and_then(Author::configured);
    let unauthored = config
        .author_missing(conversation.repo.author.as_deref())
        .map(|why| unauthored_start(why, &conversation.repo.name))
        .or_else(|| {
            other_author(
                &config,
                &conversation.repo,
                conversation
                    .companions
                    .iter()
                    .map(|companion| &companion.repo),
            )
            .map(GrillingStarted::OtherAuthor)
        });

    // What the work branches from, resolved here and nowhere earlier: what the
    // human picked is a branch, and what they meant by picking it is wherever it
    // stands at this moment. Without one it is the default branch, which is the
    // same rule by another name — read off origin, once the fetch below has
    // made origin's copy of it current.
    let picked = conversation.base_commit.clone();
    let default = conversation.repo.default_branch.clone();

    let repo = conversation.repo.path.clone();
    let repo_name = conversation.repo.name.clone();
    let branch = conversation.branch.clone();

    // Whether that name is one somebody chose, which is what decides whether a
    // repository already holding it is a refusal or a reason to pick again —
    // see the choosing below.
    let settled = conversation.branch_named;
    let companions = conversation.companions.clone();
    let data_dir = state.data_dir.clone();

    // Where the work goes on. A Conversation that already has one works where it
    // has always worked and there is nothing here to make; one that has none is
    // given a directory named for its branch, chosen below rather than here
    // because the branch itself is not settled until the repository has been
    // asked about the name.
    let worked_in = conversation.worktree.clone();

    // The filesystem and git halves together, off the runtime: a worktree of a
    // large repository is not a quick call, and every part of this blocks.
    let made = tokio::task::spawn_blocking({
        let gh = state.github.clone();
        let own = state.github.as_author(conversation.repo.author.as_deref());
        let branch = branch.clone();
        let checkouts = state.checkouts.clone();
        move || {
            // A Conversation that has a worktree resolves the commit its branch
            // was cut from and stops there: the branch is taken because this
            // Conversation took it, the checkout is already where the work will
            // happen, and a base that was frozen when the work started is not
            // something a fetch could freshen. Its companions were checked out
            // with it and are where they were left.
            if let Some(path) = worked_in {
                let named = picked.unwrap_or(default);

                // And nothing is cleared: what `.tasks/` holds there is this
                // Conversation's own work rather than anything it inherited.
                return worktrees::resolve(&repo, &named)
                    .map(|commit| {
                        (
                            commit,
                            named,
                            path,
                            branch,
                            Vec::new(),
                            Clearing::Nothing,
                            None,
                        )
                    })
                    .ok_or(GrillingStarted::NoBaseCommit);
            }

            // From here a branch is cut, and the first thing committed on it is
            // the clearing of whatever list the base was carrying — so from here
            // an author is wanted. Before the fetch, which is the first thing
            // that costs anything, and before the name is chosen: nothing has
            // been made yet, so the refusal leaves nothing behind.
            if let Some(refusal) = unauthored {
                return Err(refusal);
            }

            let Some(author) = author else {
                return Err(GrillingStarted::NoGitAuthor);
            };

            // Before anything resolves, because a remote-tracking ref is only as
            // fresh as the last fetch — and a branch made off a stale one is
            // work starting from wherever this checkout happened to be left.
            // Refused rather than carried on with: the human is at the button,
            // and offline or an authentication that has gone is theirs to fix.
            if let worktrees::Fetched::Failed(said) = worktrees::fetch(&repo, &own.credential()) {
                tracing::error!(
                    said,
                    repo = %repo.display(),
                    "fetching a Repo's remotes failed, so its grilling is not being started",
                );

                return Err(GrillingStarted::FetchFailed);
            }

            // A picked base resolves exactly as picked; the fetch only means a
            // picked remote-tracking branch stands where it now stands. An
            // unpicked one is the default branch as origin holds it.
            let named = match picked {
                Some(picked) => picked,
                None => worktrees::default_ref(&repo, &default),
            };

            let Some(commit) = worktrees::resolve(&repo, &named) else {
                return Err(GrillingStarted::NoBaseCommit);
            };

            // And the name the work is cut on. A name Verkstead invented is
            // nobody's — a prefill drawn nowhere, which the human never saw and
            // could not have meant — so a repository that already has a branch
            // by it is a reason to invent another rather than a reason to stop
            // the work. Asked after the fetch, so that what the remotes hold is
            // as fresh as the remotes are.
            let branch = match settled {
                true => branch,
                false => name_to_cut(id, branch, &cut_in(&repo, &companions)),
            };

            // Which leaves the refusal to the case it was written for: a name
            // somebody typed, on a branch somebody's work is already on. That
            // one is theirs to think again about, and taking it over would be
            // Verkstead writing into work it did not start.
            //
            // [`worktrees::branch_taken`] rather than `branch_exists`, which is
            // the reading [`crate::steering`] has always taken of the same
            // question: git keeps a branch as a file under `refs/heads/`, so a
            // name with refs beneath it is a name it will not give anybody —
            // `roadmaps` is not free in a Repo holding `roadmaps/mvp/01-x`, and
            // `show-ref --verify` on the name alone says it is. Asked the narrow
            // way, the start goes on to a `git worktree add` git refuses, and
            // all the human is told is that the worktree could not be made. See
            // [`crate::stages::Stage::branch`], which is why every roadmap's
            // stages now go under one such path.
            if worktrees::branch_taken(&repo, &branch) {
                return Err(GrillingStarted::BranchExists);
            }

            let path = worktrees::worktree_path(&data_dir, id, &repo_name, &branch);

            // The Conversation's own checkout is the first of the list, and
            // every companion asks its way on to the end of it. Nothing is made
            // until the whole list is there.
            let mut planned = vec![Checkout {
                companion: None,
                repo,
                path: path.clone(),
                holds: Holds::Cut(branch.clone()),
                commit: commit.clone(),
            }];

            for companion in companions {
                let beside = plan(&data_dir, &gh, id, &branch, companion, &planned)
                    .map_err(Unmade::grilling)?;

                planned.push(beside);
            }

            // And only now, held from the first directory this makes to the
            // record naming it: a sweep of orphaned worktrees reading in
            // between would find live checkouts no record names. See
            // [`crate::AppState::checkouts`].
            //
            // Here rather than around the whole of this, which is where it
            // would read as belonging: everything above only asks questions,
            // and the fetch among them has no deadline to answer within — so a
            // remote dropping packets would hold this lock indefinitely, and
            // every close in the workbench behind it, a close being the one
            // thing that must never be held. Taken inside the blocking half and
            // handed back out of it, because the record it has to reach is on
            // the other side.
            let making = checkouts.blocking_lock_owned();

            make(&planned).map_err(Unmade::grilling)?;

            // And the list the base was carrying goes, as a commit of its own on
            // the branch just cut — the step between the cut and the record
            // moving, so that the session about to run is the first thing to see
            // this worktree and sees no plan in it.
            let cleared = clearing(&planned, &named, &author).map_err(Unmade::grilling)?;

            Ok((
                commit,
                named,
                path,
                branch,
                recorded(&planned),
                cleared,
                Some(making),
            ))
        }
    })
    .await?;

    // `named` comes back out rather than being worked out again up here: what an
    // unpicked base resolved through is decided inside, after the fetch, and the
    // record is owed the branch the work actually came off.
    let (commit, named, path, cut, checkouts, cleared, making) = match made {
        Ok(made) => made,
        Err(refusal) => return Ok(refusal),
    };

    // The record catches up with the name the branch was actually cut on, which
    // is the name it was carrying wherever that one was free — which is almost
    // always, and always for a name the human typed.
    if cut != branch {
        store::reinvent_branch(pool, id, &cut).await?;
    }

    // The commit and the branch it resolved through both: a sha cannot say what
    // branch it came off, and the sweep that leaves the base branch's own
    // commits off the Timeline needs the name to leave them off by. See
    // [`store::Conversation::base_ref`].
    let base = store::Base {
        commit: &commit,
        named: Some(&named),
    };

    // And where the press lands it, which is the one thing about the record
    // that the Process decides: the same transaction either way, with the state
    // it comes out in as the word that differs.
    //
    // The first state's word, for a Process that is data: a declared one for a
    // plugin's, and the one of Verkstead's it names for Verkstead's own — so a
    // Tinker lands in Follow-up because its manifest's first state is
    // `follow-up`.
    let landing = match (&declared, &first) {
        (Some(declared), _) => Some(store::Destination::Declared(declared)),
        (None, Some(first)) => store::Lifecycle::named(&first.id).map(store::Destination::Built),
        (None, None) => None,
    };

    let moved = match landing {
        Some(landing) => store::start_in(pool, id, landing, base, &path, &checkouts).await?,
        None => store::start_grilling(pool, id, base, &path, &checkouts).await?,
    };

    match moved {
        store::Grilling::NoSuchConversation => return Ok(GrillingStarted::NoSuchConversation),
        store::Grilling::NotDrafting => return Ok(GrillingStarted::NotDrafting),
        store::Grilling::Started => {}
    }

    // The record names them now, so the sweep would keep them: released here
    // rather than at the end, because what follows is a launch and holding a
    // lock across one would hold every other start behind it. Nothing to
    // release where the Conversation already had its checkouts — that made no
    // directory, so there was no window to hold.
    drop(making);

    // And what the base was carrying and no longer is, said on the Timeline —
    // every time it happens, because a branch quietly starting a file short is
    // the one thing this clearing must never look like. Logged rather than
    // raised: by here the branch is cut and the Conversation has moved, and
    // answering the button with a failure would say that none of it happened.
    if let Some(notice) = cleared.notice(&named)
        && let Err(error) = store::note(pool, id, &notice).await
    {
        tracing::error!(
            error = ?error,
            conversation_id = id,
            "recording what the cleared task list was failed",
        );
    }

    // From here the Conversation says it is being worked on, and the thing that
    // will say so is a session that does not exist yet. So a registration stands
    // in for it across the launch, which is the slowest part of this: a sweep
    // that looked in between would find a Conversation being worked with nothing
    // working on it, and stop the run under a press the human is still standing
    // at. Handed on to whatever drives the Conversation from here — the
    // interview, or a Tinker's or an Investigate's rounds — which holds it for
    // as long as it is driving. See [`crate::drivers`] and [`crate::stalls`].
    let driving = state.drivers.driving(id);

    // A Tinker's own session, which is the follow-up's: the same skill, the same
    // rounds and the same ending, opened on the Brief as the thing to follow up
    // on. Spawned rather than awaited, exactly as a steer into Follow-up spawns
    // it — what drives the Conversation from here is that run, and the human is
    // standing at the button this is answering. See
    // [`crate::activities::follow_up_rounds::run`].
    // And a plugin's Process, whose first state's Activity is what drives it
    // from here — see [`crate::processes`].
    if declared.is_some() {
        tokio::spawn(crate::processes::run(state.clone(), id, driving));

        return Ok(GrillingStarted::Started);
    }

    if runs == Some(FirstRuns::FollowUp) {
        tokio::spawn(crate::activities::follow_up_rounds::run(
            state.clone(),
            id,
            driving,
        ));

        return Ok(GrillingStarted::Started);
    }

    // And an Investigate's own session, which is the one session an
    // investigation has: the investigating skill, opened on the Brief as the
    // question to find out about, in rounds of Question Sets that commit
    // nothing. Spawned rather than awaited for the Tinker's reason, and handed
    // the registration for the same one — see
    // [`crate::activities::follow_up_rounds::investigating`].
    if runs == Some(FirstRuns::Investigation) {
        tokio::spawn(crate::activities::follow_up_rounds::investigating(
            state.clone(),
            id,
            crate::investigations::Investigation::opening(brief),
            driving,
        ));

        return Ok(GrillingStarted::Started);
    }

    // Read back rather than assembled from what was just recorded: what the
    // session runs against is the Conversation as it now stands, worktree and
    // all, and the one thing that must not be guessed at is where an agent is
    // about to be let loose. The host reads it back again as it launches.
    if store::load_conversation(pool, id).await?.is_none() {
        return Ok(GrillingStarted::NoSuchConversation);
    }

    // And a grilling's own session, under the **Interview** Activity, which
    // the registration is handed to for the Tinker's reason: what drives a
    // grilling from here is the interview, from its launch through to wherever
    // the Direction picked carries the Conversation. See
    // [`crate::activities::interview::run`].
    //
    // Where a Develop lands: its manifest's first state runs the Interview, so
    // `runs` is [`FirstRuns::Interview`] and neither of the two above took it.
    // A Process whose manifest this build cannot read lands here too, which is
    // the grilling a Start always started.
    //
    // The grilling Profile is what the session runs under. The implementation
    // one is fixed before starting because the grilling ends by handing over to
    // it — that hand-over is a later stage's, and this session is not run under
    // it.
    //
    // What it is started on is the Brief under the line that sends it into the
    // bundled grilling skill: nothing in a sandbox says what a session is for —
    // a global instructions file there holds the human's own text and never
    // Verkstead's — so the prompt is where it is said — see [`crate::skills`].
    //
    // Taking no Turn — nothing else is driving a Conversation that has only
    // just started. A grilling may not retire a Memo, so it is not told how.
    // And waited on until the launch is over, so the press answers with the
    // session there, as it always has.
    //
    // Logged rather than raised where this server has no skills to send it
    // into: by here the branch is made and the Brief is frozen, and answering
    // the button with a failure would say that none of it happened. What it
    // leaves behind is a stall for the next sweep to find.
    match state.sessions.skills() {
        Some(skills) => {
            let (launched, launching) = tokio::sync::oneshot::channel();

            tokio::spawn(crate::activities::interview::run(
                state.clone(),
                id,
                driving,
                skills::grilling(skills, &brief),
                crate::lending::Lent::new(state, id)
                    .turn_held()
                    .telling(launched),
            ));

            // Over either way, and nothing to say about which: see
            // [`crate::lending::Lent::telling`].
            let _ = launching.await;
        }
        None => tracing::error!(
            conversation_id = id,
            "this server has no grilling skill to send a session into, so none was started"
        ),
    }

    Ok(GrillingStarted::Started)
}

/// One checkout a grill start is about to make: which repository, where it goes,
/// what it holds and what it came off.
///
/// The Conversation's own and each of its companions, in the one shape, because
/// from the moment they are planned they are the same thing — a worktree of a
/// registered repository. What differs between them is two fields, and both of
/// them read as what they are: a companion is named, and a checkout that holds
/// no branch is detached.
struct Checkout {
    /// The companion Repo this is a checkout of — its id and what it is called —
    /// or `None` for the Conversation's own.
    ///
    /// The id is what the record is written against, and the name is what a
    /// refusal says. Together they are the whole of what a companion's checkout
    /// needs that the Conversation's does not.
    companion: Option<(i64, String)>,

    /// The repository the worktree is made from.
    repo: PathBuf,

    /// Where the checkout goes, under the Data Directory.
    path: PathBuf,

    /// What the checkout holds: a branch to cut, one that is already there, or
    /// no branch at all.
    holds: Holds,

    /// The commit its base resolved to.
    commit: String,
}

/// What one checkout holds, which is the one thing the three ways of making one
/// differ over.
///
/// Four cases rather than an `Option` and a flag beside it, because they are
/// four different git calls and two different answers to *what does unwinding
/// this take away* — see [`Self::cut`], which is the whole reason a branch that
/// was already there is a case of its own.
enum Holds {
    /// A branch to cut, off the commit beside it. Every checkout a start makes
    /// for work of its own.
    Cut(String),

    /// A branch to cut off origin's copy of it, named rather than resolved so
    /// that git sets the new branch's upstream — see [`worktrees::add`]. What a
    /// take-up cuts where the pull request's head branch is not local yet.
    Track {
        branch: String,

        /// Origin's copy of it, by name.
        upstream: String,
    },

    /// A branch that is already there, checked out where it stands and pointed
    /// at origin's copy of it. The one kind an unwinding leaves behind: it was
    /// somebody's branch before this press, with a pull request open on it.
    ///
    /// The upstream is set rather than inherited, which is the whole of what
    /// separates this from [`Self::Track`] above. A branch git cuts off a
    /// remote-tracking one is given its upstream as it is cut; a branch that
    /// was already local has whatever whoever made it left it — often none, a
    /// `git branch` off a commit setting none — and a worktree on one of those
    /// is a worktree every wrap-up session's `git push` is refused in. See
    /// [`worktrees::track`].
    Standing {
        branch: String,

        /// Origin's copy of it, by name.
        upstream: String,
    },

    /// No branch at all — git's detached checkout, which is what a read-only
    /// companion gets, having nothing to commit and no business taking a name
    /// in somebody else's repository.
    Detached,
}

impl Holds {
    /// The branch an unwinding takes away with the directory, which is only
    /// ever one this press cut: a branch that was already there holds work
    /// somebody did, and a start that refused is no reason to delete it.
    fn cut(&self) -> Option<&str> {
        match self {
            Holds::Cut(branch) | Holds::Track { branch, .. } => Some(branch),
            Holds::Standing { .. } | Holds::Detached => None,
        }
    }
}

impl Checkout {
    /// How git refusing to make this checkout is refused back: the
    /// Conversation's own repository says only that git would not, and a
    /// companion says which repository it was.
    fn refused(&self) -> Unmade {
        match &self.companion {
            Some((_, repo)) => Unmade::Companion {
                repo: repo.clone(),
                why: CompanionRefusal::WorktreeRefused,
            },
            None => Unmade::Own,
        }
    }
}

/// Why a start's checkouts could not be made, before it is put in the words of
/// whichever press asked.
///
/// [`Unready`]'s shape and for its reason: two presses take a Draft past
/// drafting — starting a grilling and adopting a stage — and each of them makes
/// the Conversation's own checkout and one per companion by the same rules. What
/// differs is only what the answer is called, so the reading is made once here
/// and spelled twice below.
enum Unmade {
    /// The Conversation's own checkout: git would not make the worktree.
    ///
    /// One case rather than four, because it is the only one of the four that
    /// reaches here. What the branch comes off and whether the name is free are
    /// asked of the Conversation's own repository before the list is built, and
    /// each press has its own words for those already.
    Own,

    /// One of its companions, named — because *which one* is the whole of what
    /// the human needs.
    Companion { repo: String, why: CompanionRefusal },
}

impl Unmade {
    /// Said to the press that starts a grilling.
    fn grilling(self) -> GrillingStarted {
        match self {
            Unmade::Own => GrillingStarted::WorktreeRefused,
            Unmade::Companion { repo, why } => GrillingStarted::Companion { repo, why },
        }
    }

    /// And to the press that adopts a stage.
    fn adopting(self) -> Adopted {
        match self {
            Unmade::Own => Adopted::WorktreeRefused,
            Unmade::Companion { repo, why } => Adopted::Companion { repo, why },
        }
    }

    /// And to the press that takes a pull request up, which makes its checkouts
    /// by the same rules and is refused for them in the same words.
    fn taking_up(self) -> TakenUp {
        match self {
            Unmade::Own => TakenUp::WorktreeRefused,
            Unmade::Companion { repo, why } => TakenUp::Companion { repo, why },
        }
    }

    /// And said on a Timeline, which is where the halt goes for a stage started
    /// *beside* a press rather than by one: the press has already succeeded, so
    /// there is nothing left to refuse and the human is owed a sentence instead.
    ///
    /// The repository named for a companion, for the reason the two answers above
    /// name it: which of several repositories it was is the whole of what makes it
    /// a different thing to go and look at.
    fn said(&self) -> String {
        match self {
            Unmade::Own => "git wouldn't make its worktree".to_owned(),
            Unmade::Companion { repo, why } => format!(
                "it works alongside `{repo}`, the companion repo it inherits from this \
                 conversation, and {}",
                refusal(why),
            ),
        }
    }
}

/// The clause that goes after a companion repository's name on a Timeline.
///
/// The same sentences `continuing`'s own halt says, the two refusals being the same
/// five questions asked of the same repositories — what differs is only which
/// press was standing behind them. Said rather than left to the server log for
/// its reason too: a branch in the way is named, because which branch it is is
/// the whole of what there is to go and move.
fn refusal(why: &CompanionRefusal) -> String {
    match why {
        CompanionRefusal::FetchFailed => {
            "git wouldn't fetch from that repo's remote, so what its checkout would come off \
             can't be trusted to be what origin is holding. The server log says why the fetch \
             failed"
                .to_owned()
        }
        CompanionRefusal::NoBaseCommit => {
            "what its checkout comes off resolves to no commit there".to_owned()
        }
        CompanionRefusal::BranchExists => {
            "the branch this stage would cut in it is already a branch of that repo".to_owned()
        }
        CompanionRefusal::BranchInTheWay { by } => format!(
            "`{by}` is already a branch of that repo, which stands in the way of the branch \
             this stage would cut in it"
        ),
        CompanionRefusal::WorktreeRefused => "git wouldn't make its checkout".to_owned(),
    }
}

/// Ask git everything one companion's checkout turns on, and come back with what
/// it will be.
///
/// Fetch, then resolve, then check the branch — the Conversation's own
/// repository's order, for the Conversation's own repository's reasons, and each
/// failure refused by the same name with the repository said. A companion whose
/// repository has no remote has nothing to fetch and is never refused for it.
///
/// Nothing is made here. What comes back is a plan, and the making waits until
/// every companion has one: that is what lets a start that cannot deliver one
/// companion refuse without having made another.
///
/// `planned` is what the start has claimed so far, which is what stops two
/// companions being handed one directory — see [`worktrees::unclaimed_path`].
fn plan(
    data: &Path,
    gh: &Gh,
    id: i64,
    branch: &str,
    companion: store::Companion,
    planned: &[Checkout],
) -> Result<Checkout, Unmade> {
    let repo = companion.repo.path.clone();
    let refused = |why| Unmade::Companion {
        repo: companion.repo.name.clone(),
        why,
    };

    // As the companion's own Author, whose token reaches it.
    let credential = gh.as_author(companion.repo.author.as_deref()).credential();

    if let worktrees::Fetched::Failed(said) = worktrees::fetch(&repo, &credential) {
        tracing::error!(
            said,
            repo = %repo.display(),
            "fetching a companion Repo's remotes failed, so the start is not being made",
        );

        return Err(refused(CompanionRefusal::FetchFailed));
    }

    // The branch of that repository's own the human picked, or its default
    // branch as origin holds it — the rule the Conversation's base follows,
    // asked of the companion's repository.
    let named = match companion.base_ref.clone() {
        Some(picked) => picked,
        None => worktrees::default_ref(&repo, &companion.repo.default_branch),
    };

    let Some(commit) = worktrees::resolve(&repo, &named) else {
        return Err(refused(CompanionRefusal::NoBaseCommit));
    };

    // A read-write companion is cut a branch of its own: the one that was typed,
    // or the Conversation's where nothing was, which is what mirroring is. A
    // read-only one takes no name at all.
    let cut = companion.branch_for(branch);

    if let Some(cut) = &cut
        && worktrees::branch_exists(&repo, cut)
    {
        return Err(refused(CompanionRefusal::BranchExists));
    }

    // And nothing of that repository's standing where a component of that name's
    // own path goes, which is a branch git will not make rather than one
    // somebody is already on — see [`crate::stages::in_the_way`]. Asked of a
    // companion because a stage's branch is mirrored into one whole, `roadmaps/`
    // and all, so the collision the stage scheme leaves behind is the
    // companion's to have too.
    if let Some(cut) = &cut
        && let Some(by) = crate::stages::in_the_way(&repo, cut)
    {
        return Err(refused(CompanionRefusal::BranchInTheWay { by }));
    }

    // Named for the Repo and what the checkout holds, as the Conversation's own
    // is: the branch where there is one, and otherwise the base it stands at —
    // a read-only companion holds no branch to be named for.
    let holding = cut.clone().unwrap_or_else(|| named.clone());
    let claimed: Vec<PathBuf> = planned
        .iter()
        .map(|checkout| checkout.path.clone())
        .collect();
    let path = worktrees::unclaimed_path(data, id, &companion.repo.name, &holding, &claimed);

    Ok(Checkout {
        companion: Some((companion.repo.id, companion.repo.name)),
        repo,
        path,
        holds: match cut {
            Some(branch) => Holds::Cut(branch),
            None => Holds::Detached,
        },
        commit,
    })
}

/// Make every checkout of a start, or unmake the ones already made and say which
/// one would not be.
///
/// The one place either press creates anything, which is what makes *leaves
/// nothing behind* something to hold rather than something to hope for. What is
/// unwound is directory and branch together — see [`worktrees::unmake`] —
/// because a branch cut moments ago by a start that then refused holds nothing
/// worth keeping.
fn make(planned: &[Checkout]) -> Result<(), Unmade> {
    for (nth, checkout) in planned.iter().enumerate() {
        let made = match &checkout.holds {
            Holds::Cut(branch) => {
                worktrees::add(&checkout.repo, &checkout.path, branch, &checkout.commit)
            }
            Holds::Track { branch, upstream } => {
                worktrees::add(&checkout.repo, &checkout.path, branch, upstream)
            }
            // Two git calls and one act: a worktree on somebody's branch that
            // cannot push is one the wrap-up has no use for, so a tracking git
            // would not set is this checkout failing — unwound the way any
            // other refused one is, and the branch left where it was.
            Holds::Standing { branch, upstream } => {
                worktrees::check_out(&checkout.repo, &checkout.path, branch)
                    && worktrees::track(&checkout.repo, branch, upstream)
            }
            Holds::Detached => {
                worktrees::add_detached(&checkout.repo, &checkout.path, &checkout.commit)
            }
        };

        if made {
            continue;
        }

        // This one included, and first: an `add` that fell over may have made
        // the directory, or the branch, or neither, and what is being unwound is
        // whatever it did get as far as.
        unmake(&planned[..=nth]);

        return Err(checkout.refused());
    }

    Ok(())
}

/// Take back every checkout of `made`, directory and branch together.
///
/// Newest first, which is the order they were made in reversed — nothing turns
/// on it, no two of these being in one repository, but a list is undone
/// backwards.
fn unmake(made: &[Checkout]) {
    for done in made.iter().rev() {
        worktrees::unmake(&done.repo, &done.path, done.holds.cut());
    }
}

/// Clear the task list the Conversation's own checkout inherited from `base`,
/// or take the whole start back.
///
/// The step between the cut and the record moving, and the one the two presses
/// that cut a branch for new work share — see [`crate::tasks::clear`] for what
/// an inherited list does to the session that is about to run in here. The
/// Conversation's own checkout alone: nothing reads `.tasks/` off a companion.
///
/// A git that would not be rid of the list refuses the whole start, unwinding
/// every checkout exactly as a `worktree add` git refused does. Said to the
/// human in those words too — [`Unmade::Own`] — because it is the same thing
/// from where they are standing: a press that made nothing, with the reason in
/// the server's log.
fn clearing(planned: &[Checkout], base: &str, author: &Signature) -> Result<Clearing, Unmade> {
    // The Conversation's own is the first of the list, every list being built
    // that way. A list with nothing in it is no start at all, and there is
    // nothing to clear in one.
    let Some(own) = planned.first() else {
        return Ok(Clearing::Nothing);
    };

    match tasks::clear(&own.path, base, author) {
        Clearing::Refused => {
            unmake(planned);

            Err(Unmade::Own)
        }
        cleared => Ok(cleared),
    }
}

/// Where each companion of a start was checked out and what it was cut from,
/// for the record that follows the work.
///
/// The commit as well as the directory, because a companion's base is a *name*
/// on its row and a name moves: a read-only companion is detached at whatever
/// that name came to at this moment, and this is the only thing that will ever
/// know which commit that was.
///
/// The Conversation's own is not among them: it goes on the row the store has
/// always kept for it, one per Conversation.
fn recorded(planned: &[Checkout]) -> Vec<store::CompanionWorktree> {
    planned
        .iter()
        .filter_map(|checkout| {
            let (repo_id, _) = checkout.companion.as_ref()?;

            Some(store::CompanionWorktree {
                repo_id: *repo_id,
                path: checkout.path.clone(),
                base_commit: Some(checkout.commit.clone()),
            })
        })
        .collect()
}

/// Take a roadmap Verkstead did not write and start every stage of it that may
/// start now: one press, and a drafting Conversation becomes the lowest of them,
/// on that stage's own branch, with a planning session running in it — and each
/// of the rest starts beside it as a Conversation of its own.
///
/// **Every** rather than the lowest, up to as many of one roadmap at a time as
/// the `at_once` section allows — which is one where its stages run in sequence,
/// the number it holds where they run side by side, and
/// [`crate::stages::RoadmapPlaces`] either way: the press stands in for whatever
/// would otherwise have started them, so what it starts is what a settle would
/// have, and on a roadmap run one stage at a time that is one stage.
/// Which stages those are is [`crate::stages::startable`]'s answer, and it is the
/// same answer the notice and the page were drawn by — so what the human was
/// offered is what pressing does. The rest are [`alongside`]'s, each given the
/// same Pairings, the same companions and the same base commit the human settled
/// here, because the press is the one act that settles all of that.
///
/// The human's press stands in for the settling predecessor that starts every
/// other stage — see [`crate::continuing`], which does the same job at the other
/// end of a roadmap. So what this does is [`crate::continuing::start`]'s
/// sequence with the two differences adoption has: there is no predecessor
/// Conversation, so nothing stacks and the branch comes off the base commit; and
/// there is a human at the workbench, so what stops it is answered to the button
/// by name rather than said as a notice to nobody.
///
/// **Every refusal is named, and they are checked cheap-first**, which is
/// [`start_grilling`]'s order and for its reason: each of them is something
/// different for the human to go and do, and the record's own state and its
/// Profiles are answered before anything that costs a git call. Nothing is
/// created and nothing is checked out for any of them.
///
/// **The fetch comes before the resolving**, as it does at a grill start: an
/// unpicked base means the default branch as origin holds it rather than this
/// checkout's copy of it, so what is adopted is judged against origin's tip. A
/// fetch git would not make refuses the press by name; a repository with no
/// remote has nothing to be stale against and is never refused for it.
///
/// **The stage is read again, here, at whatever the base resolves to.** What the
/// page showed is a reading of a moment ago, and a roadmap is a document in a
/// repository that anybody may have moved since — ticked the last box, taken the
/// branch, started the stage by hand. Which is why *the roadmap has finished* is
/// among the refusals at all.
///
/// **Then git, and then the store**, which is the order [`start_grilling`] does
/// the same job in and for the same reason: a row saying a stage is under way
/// with nothing checked out is a Conversation nothing can run and nothing will
/// clean up, where a directory the store does not know about is a directory to
/// tidy.
///
/// **And the companions are checked out with it**, by the same [`plan`],
/// [`make`] and [`recorded`] a grill start uses. An adopting Conversation
/// drafts like any other and its setup card configures companions like any
/// other's, and this is the other press that takes a Draft past drafting — so a
/// stage adopted without them would be a session quietly missing a repository
/// the human put there. Refused by name where one cannot be delivered, and
/// nothing left behind: the branch and every directory are unmade together.
///
/// The Timeline gets both records — the stage brief as the Brief, and what was
/// adopted from where — and the planning session comes last, exactly as it does
/// for a stage a predecessor started. From the plan commit onwards there is
/// nothing new: that commit touches the roadmap, so the stage after this one is
/// carried on by the path that was already there.
pub(crate) async fn adopt(state: &AppState, id: i64) -> Result<Adopted> {
    let pool = &state.pool;

    let Some(conversation) = store::load_conversation(pool, id).await? else {
        return Ok(Adopted::NoSuchConversation);
    };

    if conversation.state != store::Lifecycle::Draft {
        return Ok(Adopted::NotDrafting);
    }

    // Adopting is how a stage's work *started*, so it is not a thing to do twice
    // — and what says it has happened is the worktree, adoption being what made
    // one.
    if conversation.worktree.is_some() {
        return Ok(Adopted::NotDrafting);
    }

    // The one thing about the roadmap that is Verkstead's, and the whole of what
    // makes this Conversation an adopting one. Everything else about it is read
    // back out of the repository.
    let Some(roadmap) = conversation.adopting.clone() else {
        return Ok(Adopted::NotAdopting);
    };

    // Every Profile, before anything that costs a git call — the cheap answers
    // first, which is the order [`start_grilling`] checks the same set in. Read
    // as rows rather than judged off the ids, because a Profile whose pair has
    // gone is not one to run a session under and the id alone cannot say so.
    //
    // All of them, rather than only the one the work runs under: a stage
    // inherits every one from its predecessor, so what this one is adopted with
    // is what every stage after it starts with.
    //
    // And whether each Claude account among them is logged in, asked first so
    // that one with no login reads as broken — see [`crate::logins::asked`].
    crate::logins::asked(state, chosen(&conversation)).await;

    // And which release the harness each would run is, asked in the same
    // place and for the same reason: an opencode 1.x reads as broken below and
    // the press is refused by name, rather than a session coming up on a line
    // that backend has never heard of — see [`crate::releases::asked`].
    crate::releases::asked(state, chosen(&conversation)).await;

    let grilling = crate::profiles::pairing(state, conversation.grilling_pairing.clone()).await?;
    let implementation =
        crate::profiles::pairing(state, conversation.implementation_pairing.clone()).await?;
    let review = crate::profiles::picked(state, conversation.review_pairing.clone()).await?;

    if let Some(refusal) = unready(grilling.as_ref(), implementation.as_ref(), &review) {
        return Ok(refusal.adopting());
    }

    // And whoever the commit on the stage's fresh branch is by — the clearing of
    // whatever task list the base was carrying. Asked here for the reason
    // [`start_grilling`] asks it here: after the record and the Profiles, and
    // before anything that costs a git call.
    let config = state.settings.config();

    // Named first where the reason is the Repo's own record, for the reason
    // [`start_grilling`] names it first.
    let repo = || conversation.repo.name.clone();

    match config.author_missing(conversation.repo.author.as_deref()) {
        Some(Unauthored::Gone) => return Ok(Adopted::RepoAuthorGone { repo: repo() }),
        Some(Unauthored::Unpicked) => return Ok(Adopted::RepoAuthorUnpicked { repo: repo() }),
        Some(Unauthored::TokenAwaited) => {
            return Ok(Adopted::RepoAuthorTokenAwaited { repo: repo() });
        }
        None => {}
    }

    // And a companion under another Author, which only a hand edit or a
    // repoint since it was added can have made — see [`other_author`].
    if let Some(other) = other_author(
        &config,
        &conversation.repo,
        conversation
            .companions
            .iter()
            .map(|companion| &companion.repo),
    ) {
        return Ok(Adopted::OtherAuthor(other));
    }

    let Some(author) = config
        .author_of(conversation.repo.author.as_deref())
        .and_then(Author::configured)
    else {
        return Ok(Adopted::NoGitAuthor);
    };

    // And what places a roadmap of this machine has, off the same file and at the
    // same moment: whether its stages run side by side at all, and how many of
    // them where they do — see [`crate::stages::RoadmapPlaces`]. The press starts
    // every ready stage there is a place for, so a tick or a number changed from a
    // phone is in force at this press, and a roadmap in sequence has the press
    // start one stage. The same section the carry-on reads at every settle — see
    // [`crate::settings::AtOnce`] — and the same one the notice and the page were
    // drawn by, so what was offered is what this starts.
    let roadmap_places = crate::stages::RoadmapPlaces::now(config.at_once());

    // Where the stage branches from. The override where the human fixed one —
    // which is how an unmerged predecessor is stacked on, that being their move
    // rather than Verkstead's — and the default branch as origin holds it where
    // they did not; which of the two it is, is settled inside the read below,
    // because the fetch that makes origin's copy current happens there.
    let picked = conversation.base_commit.clone();
    let default = conversation.repo.default_branch.clone();

    let repo = conversation.repo.path.clone();

    // And what Verkstead's record says about this Repo's stages, which is half of
    // what says a stage is done — the boxes being the other half, and the two
    // together being what the notice and the page were drawn by. Read out here
    // because the reading below asks nothing of the database.
    let record = store::stage_standings(pool, conversation.repo.id).await?;

    // The reading, off the runtime's threads: fetching, resolving a commit and
    // reading a roadmap out of a git directory are all blocking calls.
    let read = tokio::task::spawn_blocking({
        let own = state.github.as_author(conversation.repo.author.as_deref());
        let repo = repo.clone();

        move || {
            // Before anything resolves. The human is at this button, so a fetch
            // git would not make refuses the press by name rather than adopting
            // a stage judged against refs that may be a week old — being offline
            // or having lost an authentication is theirs to go and fix. A
            // repository with no remote has nothing to fetch and is never
            // refused for it.
            if let worktrees::Fetched::Failed(said) = worktrees::fetch(&repo, &own.credential()) {
                tracing::error!(
                    said,
                    repo = %repo.display(),
                    "fetching a Repo's remotes failed, so its roadmap is not being adopted",
                );

                return Err(Adopted::FetchFailed);
            }

            // Both, because the stacking question below is *is this the default
            // branch or something else*, and the default's own name is half of
            // that. Resolved after the fetch, like everything else here.
            let default = worktrees::default_ref(&repo, &default);

            let named = picked.unwrap_or_else(|| default.clone());

            let Some(commit) = worktrees::resolve(&repo, &named) else {
                return Err(Adopted::NoBaseCommit);
            };

            // The same rule the notice was drawn by and the page was drawn by,
            // asked here at the base commit — and asked again, rather than
            // taken from either, because a roadmap is a document anybody may
            // have moved since. Which clause refused it is the answer to the
            // button: each of them is a different thing to go and do about it.
            match crate::stages::startable(&repo, &commit, &roadmap, &record, roadmap_places) {
                Startable::Stage(abandoned) => {
                    let stacks_on = predecessor(&repo, &commit, &named, &default);

                    Ok((commit, named, abandoned.stage, abandoned.beside, stacks_on))
                }
                Startable::NoRoadmap => Err(Adopted::NoRoadmap),
                Startable::Misdeclared { why } => Err(Adopted::Misdeclared { why }),
                Startable::Complete => Err(Adopted::RoadmapComplete),
                Startable::InFlight => Err(Adopted::StageInFlight),
                Startable::NoBrief => Err(Adopted::NoBrief),
                Startable::BranchTaken => Err(Adopted::BranchExists),
                Startable::BranchInTheWay { by } => Err(Adopted::BranchInTheWay { by }),
            }
        }
    })
    .await?;

    // `named` comes back out rather than being worked out again up here: what an
    // unpicked base resolved through is decided inside, after the fetch, and the
    // Timeline is owed the name the branch actually came off.
    let (commit, named, stage, beside, stacks_on) = match read {
        Ok(read) => read,
        Err(refusal) => return Ok(refusal),
    };

    // The stage's own name, as the unattended start names one — its brief's
    // filename under the roadmap it belongs to. The name the Conversation was
    // started under was the server's invention for a row in the sidebar, and it
    // is discarded here: a stage is worked on the branch its roadmap will
    // annotate it with.
    let branch = stage.branch();
    let path = worktrees::worktree_path(&state.data_dir, id, &conversation.repo.name, &branch);

    // Every checkout the stage needs, planned before any of it is made: the
    // branch off the commit above, and one per companion the human configured
    // while this was drafting. An adopting Conversation is a Draft like any
    // other, so its setup card put those rows there like any other's — and
    // adoption is the other press that takes a Draft past drafting, so it is the
    // other press that owes them a directory. Without this the stage would run
    // with companions the sandbox skips in silence.
    //
    // The same [`plan`], [`make`] and [`recorded`] a grill start uses, at the
    // stage's own branch: a read-write companion mirrors that where its row
    // names nothing, so the branch cut beside the stage is the stage's own.

    let made = tokio::task::spawn_blocking({
        let gh = state.github.clone();
        let path = path.clone();
        let branch = branch.clone();
        let commit = commit.clone();
        let named = named.clone();
        let data_dir = state.data_dir.clone();
        let companions = conversation.companions.clone();
        let checkouts = state.checkouts.clone();
        // Cloned rather than moved: the stages started beside this one clear the
        // list their own branches inherit as the same person.
        let author = author.clone();

        move || {
            let mut planned = vec![Checkout {
                companion: None,
                repo,
                path,
                holds: Holds::Cut(branch.clone()),
                commit,
            }];

            for companion in companions {
                let beside = plan(&data_dir, &gh, id, &branch, companion, &planned)
                    .map_err(Unmade::adopting)?;

                planned.push(beside);
            }

            // And only now, held from the first directory this makes to the
            // record naming it, as a grill start holds it and for its reason: a
            // directory made and not yet recorded is one a sweep would read as
            // nobody's. Here rather than around the whole of this, because
            // [`plan`] fetches once per companion and a fetch has no deadline
            // to answer within. See [`crate::AppState::checkouts`].
            let making = checkouts.blocking_lock_owned();

            make(&planned).map_err(Unmade::adopting)?;

            // And the list the base was carrying goes with the same step a grill
            // start takes: a stage whose branch arrives holding somebody else's
            // plan is a planning session ended before it has asked anything.
            let cleared = clearing(&planned, &named, &author).map_err(Unmade::adopting)?;

            Ok((recorded(&planned), cleared, making))
        }
    })
    .await?;

    let (checkouts, cleared, making) = match made {
        Ok(made) => made,
        Err(refusal) => return Ok(refusal),
    };

    // And now the store, in the order the record is read in: the branch it is on,
    // the Brief it works from, and then the move that freezes both.
    store::rename_branch(pool, id, Some(branch.as_str())).await?;
    store::save_brief(pool, id, &stage.brief).await?;

    // The companion checkouts with it, in the transaction that makes it a stage
    // — the reason [`crate::continuing`] writes its own there: a Conversation
    // that said it was implementing without saying where its companions went
    // would be one nothing could bind into a sandbox and nothing would come back
    // and remove.
    let base = store::Base {
        commit: &commit,
        named: Some(&named),
    };

    // The roadmap goes in with it, and which stage of it this is, which is what
    // makes this adoption stick: the human picked it here, and every wrap-up from
    // here reads those rather than working anything out from the branch.
    match store::start_stage(
        pool,
        id,
        base,
        &path,
        stacks_on.as_deref(),
        store::RoadmapStage {
            roadmap: &stage.roadmap,
            label: &stage.label,
        },
        &checkouts,
    )
    .await?
    {
        store::Staged::Started => {}
        store::Staged::NoSuchConversation => return Ok(Adopted::NoSuchConversation),
        store::Staged::NotDrafting => return Ok(Adopted::NotDrafting),
    }

    // Recorded, so the sweep would keep them. What follows is a Timeline and a
    // launch, and neither makes a directory.
    drop(making);

    // What the base was carrying and no longer is, said before what was adopted:
    // the clearing happened first, and a Timeline reads in the order things
    // happened. Logged rather than raised, as everything from here is — the
    // stage has started, and a notice that would not be written does not undo
    // that.
    if let Some(notice) = cleared.notice(&named)
        && let Err(error) = store::note(pool, id, &notice).await
    {
        tracing::error!(
            error = ?error,
            conversation_id = id,
            "recording what the cleared task list was failed",
        );
    }

    // What was adopted, from where, and where its branch came off — on the
    // Conversation's own Timeline, because that is the only Timeline there is:
    // adoption has no predecessor Conversation for the human to have been
    // watching.
    if let Err(error) = store::note(
        pool,
        id,
        &adopted(&stage, &branch, stacks_on.as_deref(), &named),
    )
    .await
    {
        tracing::error!(error = ?error, conversation_id = id, "recording what was adopted failed");
    }

    tracing::info!(
        conversation_id = id,
        branch,
        label = stage.label,
        roadmap = stage.roadmap,
        "a roadmap stage was adopted and has started",
    );

    // A Conversation moved and the sidebar's notice has one roadmap fewer in it,
    // and an open page should say so without being reloaded. Two things moved
    // and they are said as two: the notice is drawn off the Repos, which is not
    // where this Conversation is drawn from.
    state
        .nudges
        .announce(Nudge::Conversation { conversation: id });
    state.nudges.announce(Nudge::Repos);

    // And every stage the press starts beside this one, each as a Conversation of
    // its own and each its own act: one that halts says so on this Timeline and
    // the next is attempted anyway, which is the carry-on's rule and for the
    // carry-on's reason. This one has started, and nothing here can undo that.
    //
    // After it rather than beside it, so that the Conversation the human composed
    // is the one recorded first whatever the others come to — and so that each
    // of these inherits a Conversation that is already a stage.
    for stage in beside {
        alongside(
            state,
            &conversation,
            id,
            stage,
            &commit,
            &named,
            stacks_on.as_deref(),
            &author,
        )
        .await;
    }

    // And where it runs, its line declaring a platform: placed exactly as a
    // settle's start places a stage, before its planning starts. After the
    // stages beside it rather than before them, because each of those says on
    // this Timeline that it started and where it went, and this one may be about
    // to move: what they said would land on a tombstone nobody opens. Its own
    // Notices are above, and cross with it where it moves; the placing says on
    // it where it went.
    let placed = crate::continuing::placed(state, id, &stage).await;

    // Moving, the far end's arrival plans it; asked about, the human's answer
    // does. Neither is this device's to launch.
    if placed.here() {
        // Taken here rather than by the planning, which is started from more
        // than one place and takes the registration from all of them — see
        // [`crate::runner::backlog_runner`].
        let driving = state.drivers.driving(id);

        tokio::spawn(crate::runner::backlog_runner(state.clone(), id, driving));
    }

    Ok(Adopted::Adopted)
}

/// Start one more ready stage of the adopted roadmap, as a Conversation of its
/// own against the same Repo.
///
/// The other half of *Continue a roadmap starts every ready stage*: the press
/// settles the Pairings, the companions and the base for all of them at once, so
/// a stage started beside the first gets exactly what the first got — the same
/// Pairings, the same companion rows, the same base commit and the same
/// predecessor to stack on. It has no draft moment of its own, which is the one
/// thing it shares with a stage an unattended settle starts.
///
/// [`crate::continuing::start`]'s order, for its reasons: the record, then git,
/// then the store. What differs is where the branch comes from — that is settled
/// by the press rather than worked out from a chain — and where a halt is said:
/// there is a human at this button, but it is the press that has already
/// succeeded, so what stops one of these is a notice on the Timeline of the
/// Conversation they pressed it on rather than an answer to the press.
///
/// **Nothing left behind, and nothing left unsaid.** A halt at any point closes
/// the half-made Conversation and unmakes whatever checkouts it got as far as,
/// exactly as a refused press does — see [`make`], which unwinds its own, and
/// [`unwind`], which is what takes them back once it has not. And every one of
/// those halts says so on the pressed Timeline, through [`halted`]: a stage the
/// pane named a moment ago is not something to let vanish into the server log.
///
/// The one halt that cannot promise the first half is the blocking task coming
/// apart, there being no plan back out here to unwind — which says so in as many
/// words rather than claiming otherwise.
#[allow(clippy::too_many_arguments)]
async fn alongside(
    state: &AppState,
    adopting: &store::Conversation,
    pressed: i64,
    stage: crate::stages::Stage,
    commit: &str,
    named: &str,
    stacks_on: Option<&str>,
    author: &Signature,
) {
    let branch = stage.branch();

    // The row first, because everything after it is written against the id — and
    // a Repo taken off the registry between the press and here is the one thing
    // that refuses it.
    let top = merging::top(state).await;
    let started = store::start_conversation(
        &state.pool,
        adopting.repo.id,
        &branch,
        &state.device,
        top.as_deref(),
    )
    .await;

    let id = match started {
        Ok(Some(id)) => id,
        Ok(None) => {
            tracing::error!(
                pressed,
                "the Repo the stage would be against has gone, so nothing was started"
            );

            return halted(
                state,
                pressed,
                &stage,
                "the Repo it would be against has been taken off the registry since the press",
            )
            .await;
        }
        Err(error) => {
            tracing::error!(error = ?error, pressed, "starting a stage beside the adopted one failed");

            return halted(
                state,
                pressed,
                &stage,
                &format!("its own Conversation could not be started: {error}"),
            )
            .await;
        }
    };

    // Everything the human settled on the composer, on the new row: the Pairings,
    // the stage brief as its Brief, and the companions. The one inheritance
    // funnel, shared with the stage an unattended settle starts — see
    // [`crate::continuing::settle`].
    if let Err(error) = crate::continuing::settle(state, id, adopting, &stage).await {
        tracing::error!(error = ?error, pressed, stage = id, "preparing a stage beside the adopted one failed");

        crate::continuing::gave_up(state, id).await;

        return halted(
            state,
            pressed,
            &stage,
            &format!("it couldn't be given everything it inherits from this conversation: {error}"),
        )
        .await;
    }

    // And the rows that inheritance wrote, read back rather than the ones they
    // were copied from: what a stage works alongside is a companion **mirroring**
    // its own branch, and a name the human typed on the composer is the first
    // stage's alone — see [`crate::continuing::settle`], which is where the typed
    // name is dropped. Planning off the draft's rows would cut one companion
    // branch for every stage this press starts, which is two review units on one
    // branch and git refusing the second of them.
    let inherited = match store::load_conversation(&state.pool, id).await {
        Ok(Some(inherited)) => inherited.companions,
        Ok(None) => {
            tracing::error!(
                pressed,
                stage = id,
                "a stage started beside the adopted one has gone"
            );

            return halted(
                state,
                pressed,
                &stage,
                "the Conversation it had just been given has gone from the record",
            )
            .await;
        }
        Err(error) => {
            tracing::error!(error = ?error, pressed, stage = id, "reading back what a stage beside the adopted one inherited failed");

            crate::continuing::gave_up(state, id).await;

            return halted(
                state,
                pressed,
                &stage,
                &format!("what it inherits could not be read back: {error}"),
            )
            .await;
        }
    };

    let path = worktrees::worktree_path(&state.data_dir, id, &adopting.repo.name, &branch);

    // Every checkout it needs, planned before any of it is made and made under
    // the same lock the press held for its own — see [`crate::AppState::checkouts`].
    // Off the same base commit: what the human settled on the composer is the
    // base of every stage this press starts.
    let made = tokio::task::spawn_blocking({
        let gh = state.github.clone();
        let repo = adopting.repo.path.clone();
        let path = path.clone();
        let branch = branch.clone();
        let commit = commit.to_owned();
        let named = named.to_owned();
        let data_dir = state.data_dir.clone();
        let companions = inherited;
        let checkouts = state.checkouts.clone();
        let author = author.clone();

        move || {
            let mut planned = vec![Checkout {
                companion: None,
                repo,
                path,
                holds: Holds::Cut(branch.clone()),
                commit,
            }];

            for companion in companions {
                let beside = plan(&data_dir, &gh, id, &branch, companion, &planned)?;

                planned.push(beside);
            }

            let making = checkouts.blocking_lock_owned();

            make(&planned)?;

            let cleared = clearing(&planned, &named, &author)?;

            // The plan itself comes back out, which is what lets a halt below
            // this take the checkouts back: everything above unwinds its own, and
            // from here on they are made and nothing else knows what they are.
            Ok::<_, Unmade>((planned, cleared, making))
        }
    })
    .await;

    let (planned, cleared, making) = match made {
        Ok(Ok(made)) => made,
        Ok(Err(unmade)) => {
            crate::continuing::gave_up(state, id).await;

            return halted(state, pressed, &stage, &unmade.said()).await;
        }

        // The one halt here that cannot promise nothing was left behind: a task
        // that came apart got as far as whatever it got as far as, and there is no
        // plan back out here to unwind. The Conversation is closed all the same,
        // which is what leaves the directories to the sweep of orphaned worktrees.
        Err(error) => {
            tracing::error!(error = ?error, pressed, stage = id, "making a stage's worktrees beside the adopted one failed");

            crate::continuing::say(
                state,
                pressed,
                &format!(
                    "Stage {} of the `{}` roadmap, *{}*, was ready to start beside this one, \
                     but making its checkouts failed outright. Nothing was started for it, and \
                     the server log says what happened. The sweep of orphaned worktrees takes \
                     any directory it got as far as making.",
                    stage.label, stage.roadmap, stage.title,
                ),
            )
            .await;

            return crate::continuing::gave_up(state, id).await;
        }
    };

    let checkouts = recorded(&planned);

    let base = store::Base {
        commit,
        named: Some(named),
    };

    let staged = store::start_stage(
        &state.pool,
        id,
        base,
        &path,
        stacks_on,
        store::RoadmapStage {
            roadmap: &stage.roadmap,
            label: &stage.label,
        },
        &checkouts,
    )
    .await;

    // And the last halt there is, which is the one the checkouts are already made
    // for: taken back here rather than left standing, because a stage that never
    // got set working is a Drafting row nothing would ever pick up and a pair of
    // directories nothing would ever open. Still under `making`, so the sweep never
    // sees them half-taken.
    match staged {
        Ok(store::Staged::Started) => {}
        Ok(refused) => {
            tracing::error!(
                pressed,
                stage = id,
                refused = ?refused,
                "a stage started beside the adopted one could not be set working",
            );

            unwind(state, id, planned).await;

            return halted(
                state,
                pressed,
                &stage,
                "its Conversation could not be set working, the record having moved under the \
                 press",
            )
            .await;
        }
        Err(error) => {
            tracing::error!(error = ?error, pressed, stage = id, "recording a stage beside the adopted one failed");

            unwind(state, id, planned).await;

            return halted(
                state,
                pressed,
                &stage,
                &format!("it could not be recorded as under way: {error}"),
            )
            .await;
        }
    }

    // Recorded, so the sweep would keep them. What follows says so on two
    // Timelines and launches a session, and none of it makes a directory.
    drop(making);

    if let Some(notice) = cleared.notice(named) {
        crate::continuing::say(state, id, &notice).await;
    }

    // Both Timelines: its own, because the branch it is on was nobody's choice
    // but this; and the pressed one, because that is where the human was standing
    // when it happened.
    crate::continuing::say(state, id, &adopted(&stage, &branch, stacks_on, named)).await;

    // And where it runs, placed as the pressed stage was — between its own
    // Notices and the pressed Timeline's, so that what the human is told names
    // where it went.
    let placed = crate::continuing::placed(state, id, &stage).await;

    crate::continuing::say(
        state,
        pressed,
        &format!(
            "Stage {} of the `{}` roadmap, *{}*, started beside it as a conversation of its \
             own on `{branch}`.{}",
            stage.label,
            stage.roadmap,
            stage.title,
            crate::continuing::where_it_runs(&stage, &placed),
        ),
    )
    .await;

    tracing::info!(
        pressed,
        stage = id,
        branch,
        label = stage.label,
        roadmap = stage.roadmap,
        "a stage of the roadmap started beside the adopted one",
    );

    state.nudges.announce(Nudge::Conversations);

    if !placed.here() {
        return;
    }

    let driving = state.drivers.driving(id);

    tokio::spawn(crate::runner::backlog_runner(state.clone(), id, driving));
}

/// Take a made stage back: its checkouts, and the half-made Conversation with
/// them.
///
/// The unwind for a halt **after** [`make`] has succeeded, which is the one place
/// nothing else does it — everything above that point unwinds its own, and from
/// there the directories and their branches exist and only the plan knows where.
/// Directory and branch together, for [`unmake`]'s reason: a branch cut moments
/// ago by a start that then refused holds nothing worth keeping.
///
/// Off the runtime's threads, the way the making was — a `git worktree remove`
/// and a branch delete apiece — and the Conversation closed after them, so that
/// what the sweep of orphaned worktrees might read as nobody's is gone before the
/// row that claimed it is.
async fn unwind(state: &AppState, id: i64, planned: Vec<Checkout>) {
    if let Err(error) = tokio::task::spawn_blocking(move || unmake(&planned)).await {
        tracing::error!(error = ?error, stage = id, "taking a half-made stage's worktrees back failed");
    }

    crate::continuing::gave_up(state, id).await;
}

/// Say on the pressed Conversation's Timeline that a stage which would have
/// started beside it did not, and why.
///
/// Where a halt goes for these: the press itself has already succeeded, so there
/// is no answer left to refuse — and the Conversation the human pressed it on is
/// the one they are looking at. The stage that would have carried it has been
/// closed by the time this is said, so there is no Timeline of its own worth
/// saying it on.
///
/// **Every path out of [`alongside`] that is not a start says this**, which is
/// what the press owes a human who was shown *and beside it* a moment ago: a
/// stage that simply never appeared, with the reason in the server log alone, is
/// the one thing an offer that names its stages must never come to.
async fn halted(state: &AppState, pressed: i64, stage: &crate::stages::Stage, why: &str) {
    crate::continuing::say(
        state,
        pressed,
        &format!(
            "Stage {} of the `{}` roadmap, *{}*, was ready to start beside this one, but {why}. \
             Nothing was started for it, and nothing was left behind.",
            stage.label, stage.roadmap, stage.title,
        ),
    )
    .await;
}

/// What an adopting Conversation's Timeline is told: which stage of which
/// roadmap was adopted, and where its branch came off.
///
/// [`crate::continuing::begun`]'s wording, with the two things adoption changes
/// taken out of it. *With nobody asked* goes, because somebody did: a human
/// pressed this. What stays is both halves: an adopted stage is cut from the
/// base the human fixed it to, wherever that base is a predecessor there is
/// anything left to stand on, and the half it did not take is as much worth
/// saying as the half it did.
///
/// **Cut from** rather than *stacks on*, for [`crate::continuing::begun`]'s
/// reason: where the stage ends up in its roadmap's chain is settled at its
/// finish, when it joins — see [`crate::joins`].
fn adopted(
    stage: &crate::stages::Stage,
    branch: &str,
    stacks_on: Option<&str>,
    from: &str,
) -> String {
    // The brief named rather than linked, as the unattended start names it: it
    // is a path in a Worktree the workbench has no route to, and a link that
    // went nowhere would be worse than the path itself.
    let started = format!(
        "Stage {} of the `{}` roadmap, *{}*, was adopted from `{}`.",
        stage.label, stage.roadmap, stage.title, stage.brief_path,
    );

    match stacks_on {
        Some(predecessor) => format!(
            "{started} Its branch `{branch}` was cut from `{predecessor}`, the base this \
             conversation was fixed to. It joins its roadmap's chain at its finish, as this \
             repository's `{}` records.",
            crate::stages::GIT_WORKFLOW,
        ),
        None => format!(
            "{started} Its branch `{branch}` came off `{from}` and was cut from nothing else. \
             The base is the default branch or work already in it, or this repository's `{}` \
             records no way to stack a roadmap stage on the one before it.",
            crate::stages::GIT_WORKFLOW,
        ),
    }
}

/// The branch an adopted stage stacks on, where there is one to stack on.
///
/// Stacking is what a stage does when the work it builds on is finished and not
/// yet merged, and for an adopted stage that work is whatever the human fixed
/// the base to — there being no predecessor Conversation here to take it from,
/// which is the one thing adoption does differently. Four things have to hold,
/// and each of them is a way of there being nothing to stack on rather than a
/// failure:
///
/// - **The base is not the default branch.** A stage off the default branch is
///   the ordinary unstacked case: there is no predecessor, which is what
///   picking no base means.
/// - **It names a local branch.** A stack holds branches, so a base given as a
///   raw commit or as a remote-tracking ref is not one a stack could be told
///   about. Asked as [`worktrees::branch_exists`] rather than the fail-safe
///   reading, because a git that would not answer is a reason to leave the
///   bookkeeping alone rather than to invent some.
/// - **It is not already in the default branch.** A merged predecessor is work
///   that has landed, and its pull request is closed: there is nothing left for
///   a stack to hold it in.
/// - **The repository records a stacking mechanism**, at the base commit, which
///   is [`crate::stages::stacks_at`]'s question and the same one the unattended
///   path asks of a Worktree. Verkstead carries no mechanism of its own.
fn predecessor(repo: &Path, commit: &str, named: &str, default: &str) -> Option<String> {
    if named == default || !worktrees::branch_exists(repo, named) {
        return None;
    }

    if worktrees::merged(repo, commit, default) != Some(false) {
        return None;
    }

    crate::stages::stacks_at(repo, commit).then(|| named.to_owned())
}

/// Take up work Verkstead did not open: one press, and a drafting Conversation
/// becomes the pull request's or the branch's, on that branch, with the ordinary
/// wrap-up running over it.
///
/// **Which is what Start does on a Review and on a Fix Merge Issues**, there
/// being one press on a composer. The button reads *Start work* like every other
/// Process's, and what it reaches is this — so every refusal below keeps the
/// name and the sentence it already had, whichever of the two pressed it. What
/// decides that it is this press rather than a grill start is
/// [`takes_a_target`]: whether the Process is pointed at work that is already
/// somewhere else, rather than whether it is a Review.
///
/// **And the target is the Target field's.** A Review is pointed at its work
/// there — typed in, or filled out of the Brief when it was saved — and the
/// press reads that field and decides which of the two it is; see [`resolve`],
/// which is that whole half. One place to look, so the field the human is
/// reading and the name the press acts on cannot come apart — including for a
/// Draft from before there were Processes, which was started holding a pull
/// request off the retired *Wrap up a pull request* level: that one's field reads
/// as the URL of what it was made for, so it comes down this road like every
/// other Review. See [`store::target`].
///
/// **A branch is the same take-up with nothing at the end of it.** The work is
/// built and pushed and nobody opened a pull request, so the fetch, the
/// settling, the companions and the checkout are all as they are over a pull
/// request, and what differs is what is *recorded*: no pull request, the base
/// picker's branch as the name beside the base commit, and the move into
/// Wrapping made by the take-up itself rather than by a record arriving. Then one
/// `submitting` session is sent for the pull request the work is owed — see
/// [`crate::activities::wrap_up::run`].
///
/// [`adopt`]'s sibling over the other kind of thing a Draft holds, and the same
/// shape underneath — the roles checked, origin fetched, git asked everything
/// the press turns on, the checkouts made and only then the record. What differs
/// is where it lands and what the branch is: an adoption cuts a name out of a
/// roadmap and starts a session on it, and this one takes a branch that is
/// already somebody's, with a review already on it, and starts no session at
/// all. The wrap-up's watchers are what run from here, exactly as they do when a
/// finish step opens the pull request itself.
///
/// **Every refusal is named, and they are checked cheap-first**, which is
/// [`adopt`]'s order and for its reason: each of them is something different for
/// the human to go and do, and the record's own state and its Profiles are
/// answered before anything that costs a call to GitHub or to git. Then GitHub,
/// which answers what the Target names — a number's pull request, or whichever
/// one is open on a branch — and with that in hand the record says whether
/// somebody is already on it. Then git.
///
/// **One *open* Conversation per pull request**, open being neither Done nor
/// Closed — see ADR-0020. So a pull request another Conversation has on its
/// record is two different things: a Conversation still at work on it refuses
/// this start and the refusal leads there, and a Conversation that has finished
/// with it is closed to make way, by the ordinary [`close`], and the take-up
/// carries on over the top of it. Either way, however the Target named the work.
/// See [`making_way`] — and [`refused_having_made_way`] for what a refusal
/// reached over a close that has already happened says.
///
/// **And a stack's neighbours make way by the same rule.** Where the Process
/// walks a chain, what a conflict in it dispatches is one session told to run
/// `gh stack sync`, which rebases and force-pushes every branch of the chain —
/// and git will not move a branch that is checked out elsewhere. So whoever is
/// standing on a link is asked to give it up: the Conversation the pull request
/// is on, and whoever has that branch checked out, which is what git will
/// actually refuse over. All or nothing — one link still at work refuses the
/// whole start with every Done Conversation left Done — and the chain is read
/// before anything is closed for that reason. See [`crate::stacks::walk`] and
/// [`standing_on`].
///
/// **And a close discards what was uncommitted, so that is asked about first and
/// nothing else is.** A press over a holder with changes in a checkout it may
/// write in comes back as [`TakenUp::WouldDiscard`] naming it, having closed
/// nothing and made nothing; the press after it carries those Conversations in
/// `discarding`, which is the human saying to go ahead. Read at the press rather
/// than taken from the one before — see [`to_lose`]. One list for the whole
/// stack, so a chain of five is asked about once.
///
/// **Two roles rather than three, and one where the Process never reviews.** The
/// work on a pull request is built, so there is no round for a grilling to open
/// and no grilling picker on the page — see [`unready_to_wrap`]. A **Fix Merge
/// Issues** takes the review out as well, nothing about it reading the branch,
/// and waits on the Implementation Pairing alone — see
/// [`unready_to_investigate`].
///
/// **The branch is settled against origin, and origin is fetched first.**
/// The work lives on the remote — that is what makes it something to wrap up —
/// so what the branch *is* is what origin
/// holds: with no local branch one is cut off origin's, tracking it; with a
/// local one standing behind origin's, that branch is moved on to it; and one
/// that is *ahead* is refused rather than moved — those commits are somebody's,
/// nothing newer replaces them, and the way on is a push.
///
/// **And a local branch that has gone its own way is given up, once they have
/// said to.** Origin is the authority over all of the above and this
/// repository's copy of the branch is a copy, so the way on is the copy going —
/// but it can hold commits written here and never pushed, and nothing here can
/// tell those from a stale copy of a rebase. So a press over one stops as
/// [`TakenUp::WouldMove`], naming the branch, the commit it stands at and how
/// many commits of its own would go, and having switched, closed and made
/// nothing. The press after it carries that in `confirming.moving`, and the
/// branch is moved on to origin's tip as a compare-and-set — so a branch that
/// moved between the two presses refuses the write and stops the press all over
/// again. Read before anything is closed rather than left to [`settled`], which
/// is the whole of why it is read twice: a close is never undone, so divergence
/// found there could only be refused having made way. See [`diverging`], and
/// [`TakenUp::BranchDiverged`], which is that refusal and is the backstop now.
/// The Timeline says what went, and `git reflog` finds it — the move is a ref
/// write. Asked after the switch below, the stops being one per thing.
///
/// **And a branch the human is standing on is theirs to give up, once they have
/// said to.** Git holds one checkout per branch, so the head branch — or a link of
/// the stack around it — checked out somewhere that is no Conversation's, the
/// human's own checkout of the Repo or a worktree they made by hand, stops the
/// press as [`TakenUp::WouldSwitch`], naming every such checkout at once and
/// having switched, closed and made nothing. The press after it carries them in
/// `confirming.switching`, and each is moved onto the Repo's default branch with
/// a plain `git switch` — or detached at its tip, where the default branch is
/// checked out already, see [`planned`] — before anything is closed — so a switch git refuses, over
/// the human's own uncommitted files, refuses the whole start with nothing
/// closed, in git's own words. Read again on that press, as the discard is; and
/// left where it is when the Conversation closes, the Timeline having said how to
/// go back. See [`to_switch`] and [`worktrees::switch`].
///
/// **The base recorded is the head at take-up, with the branch it goes into
/// beside it.** Which is not the pair any other start writes, and deliberately:
/// what a base is *for* here is drawing the line between what was already on the
/// branch and what Verkstead adds, so the commit is the branch's own tip and
/// the Timeline starts empty. The name beside it is the branch the pull request
/// merges into, which is what a conflict is measured against — GitHub's answer
/// where there is a pull request to answer, and the base the picker holds where
/// there is not, that being the branch the pull request will be opened against.
///
/// **Then git, and then the store**, which is [`adopt`]'s order for [`adopt`]'s
/// reason. Nothing made before a refusal outlives it — a worktree made is
/// unmade, with the branch it cut; a branch *given up* goes back where it stood,
/// by [`put_back`], because the human agreed to that for this take-up and not
/// for a refusal — with the one exception a branch merely **caught up** is: one
/// moved on to origin's own copy of it has lost nothing, so there is nothing
/// there to undo. The one give-up that cannot go back is a name git would not
/// resolve, there being no commit to put back; the stop said the name would go.
///
/// **And the pull request is recorded last, because recording it is the move.**
/// [`store::record_pull_request`] writes the row, the Event and the state in one
/// transaction, which is how every wrapping Conversation gets there; a take-up
/// is that ending reached by the other door. A branch has no such record to make,
/// so [`store::take_up`] makes the move itself — see [`store::Landing`].
pub(crate) async fn take_up(state: &AppState, id: i64, confirming: &Confirming) -> Result<TakenUp> {
    let pool = &state.pool;

    let Some(conversation) = store::load_conversation(pool, id).await? else {
        return Ok(TakenUp::NoSuchConversation);
    };

    if conversation.state != store::Lifecycle::Draft {
        return Ok(TakenUp::NotDrafting);
    }

    // Taking one up is how the wrap-up *started*, so it is not a thing to do
    // twice — and what says it has happened is the worktree, the take-up being
    // what made one.
    if conversation.worktree.is_some() {
        return Ok(TakenUp::NotDrafting);
    }

    // Whether this press is a take-up at all, which is the Process and nothing
    // else — and the question is whether it is pointed at work that is already
    // somewhere else rather than whether it is a Review, there being two of
    // those now. A Draft from before there were Processes that was started
    // holding a pull request reads as a **Review** for that very reason — see
    // [`store::process`] — so it reaches this by the one road every other
    // targeted Process does, and anything pointed at nothing has nothing to
    // wrap up.
    if !takes_a_target(state, &conversation.process) {
        return Ok(TakenUp::NotHoldingOne);
    }

    // And only while its Process is offered: an unticked one is one nothing
    // new starts on — see [`crate::processes::offered`].
    if !crate::processes::offered(state, &conversation.process).await {
        return Ok(TakenUp::ProcessNotOffered);
    }

    // Who the sessions it sends commit and push as, refused for everything a
    // grill start refuses over it — see [`start_grilling`]. Asked of the files
    // alone, so before anything that costs a call.
    if let Some(refusal) = unauthored_take_up(&state.settings.config(), &conversation) {
        return Ok(refusal);
    }

    // Whether each Claude account it would run under is logged in, asked
    // first for the reason a grill start asks — see [`crate::logins::asked`].
    crate::logins::asked(state, chosen(&conversation)).await;

    // And which release the harness each would run is, asked in the same
    // place and for the same reason: an opencode 1.x reads as broken below and
    // the press is refused by name, rather than a session coming up on a line
    // that backend has never heard of — see [`crate::releases::asked`].
    crate::releases::asked(state, chosen(&conversation)).await;

    // Read as rows rather than judged off the ids, exactly as a grill start
    // reads them: a Profile whose pair has gone is not one to run a session
    // under, and the id alone cannot say so.
    let implementation =
        crate::profiles::pairing(state, conversation.implementation_pairing.clone()).await?;
    let review = crate::profiles::picked(state, conversation.review_pairing.clone()).await?;

    // And how many of them this Process waits on, which is the one thing about
    // the press its own row decides: a **Review** reads the branch under the
    // Review Pairing and waits on it, and a **Fix Merge Issues** never reviews
    // anything, so it waits on the Implementation Pairing alone — exactly as an
    // Investigate does, and reusing that reading rather than writing it out
    // again beside this one.
    let unready = match &conversation.process {
        store::Process::FixMergeIssues => unready_to_investigate(implementation.as_ref()),
        _ => unready_to_wrap(implementation.as_ref(), &review),
    };

    if let Some(refusal) = unready {
        return Ok(refusal.taking_up());
    }

    // And what is being taken up: the Target field read, and GitHub asked about
    // it where it names a pull request. Everything above this line costs
    // nothing, which is why it is above it — the record's own state and the pair
    // of accounts it would run under are answered before a call goes out to
    // GitHub.
    let taking = match resolve(state, &conversation).await? {
        Ok(resolved) => resolved,
        Err(refusal) => return Ok(refusal),
    };

    // And which pull request this is, whichever way it was named. A pull request
    // named outright is its own number; a branch's is whatever GitHub has open on
    // it, which is a question a branch has to be asked as squarely as a number
    // does — see [`opened_on`]. Neither is a number this Conversation may take up
    // until the record has been asked about it.
    let number = match &taking {
        Target::PullRequest(held) => Some(held.number),
        Target::Branch(branch) => match opened_on(state, &conversation, branch).await? {
            Ok(number) => number,
            Err(refusal) => return Ok(refusal),
        },
    };

    // And whether somebody is already on it. There is one *open* Conversation per
    // pull request, so a pull request another Conversation has on its record is a
    // refusal where that Conversation is still at work, and a Conversation to
    // close where it has finished — see [`making_way`], which is where the whole
    // of that reading is. Asked of the record rather than of git, and asked before
    // the fetch: it is a row, and it is the last thing that costs nothing.
    //
    // **Asked of a branch too, and that is the whole of why the question above it
    // is asked.** A branch is the other name for the same piece of work — the
    // `submitting` session a branch take-up sends is told by its own skill that a
    // pull request already on the branch *is the job done* — so a branch would
    // otherwise be the way round both readings rather than a case neither covers.
    //
    // **And it is the last thing before git for a second reason now.** A Done
    // holder keeps its Worktree, and git holds one checkout per branch: leaving it
    // standing would refuse this take-up all over again as
    // [`TakenUp::CheckedOutElsewhere`], so the close has to be finished before
    // [`settled`] is asked anything. Which is why everything above this line is
    // above it — nothing is closed for a start that was going to be refused
    // anyway, for its Profiles, its Target, a fork or a pull request GitHub has
    // nothing open under.
    //
    // **And the chain around it is read before any of that**, where this Process
    // walks one. A conflict low in a stack is fixed by a sync that rebases and
    // force-pushes every branch of the chain, and git will not move a branch that
    // is checked out somewhere — so who is standing on the *neighbours* is as much
    // a part of whether this start can happen as who is standing on the one named.
    // Recording the chain stays where it was, after the take-up's own pull request
    // is on the record; what moves ahead is knowing the links. See
    // [`crate::stacks::walk`].
    let walked = match number {
        Some(number) if walks_the_stack(&conversation.process) => {
            crate::stacks::walk(state, &conversation.repo, number).await
        }
        _ => crate::stacks::Walked::Nothing,
    };

    let mut giving_way = Vec::new();
    let mut named_holder = None;

    // The branch the work is on: a pull request's head, or the name the field
    // held. Which is what everything below this turns on — who is standing on
    // it, the checkout, the record and the branch the Conversation is named for.
    let head = taking.head().to_owned();

    // And whether the human is standing on it, which git answers rather than the
    // record. A checkout that is no Conversation's is theirs, and the way past it
    // is to move it off the branch with their say-so — gathered here with the
    // stack's below, so that one stop names all of them. One that *is* a
    // Conversation's is the holder above, or [`settled`]'s refusal as it always
    // was. See [`elsewhere`].
    let mut switching = Vec::new();

    if let Some(standing) = elsewhere(state, &conversation.repo, &head).await? {
        switching.push(standing);
    }

    if let Some(number) = number
        && let Some(other) =
            store::conversation_on_pull_request(pool, conversation.repo.id, number).await?
        && other != id
    {
        match making_way(state, other).await? {
            MadeWay::ToClose(holder) => {
                named_holder = Some(holder.id);
                giving_way.push(holder);
            }
            MadeWay::NothingToGiveUp => {}
            MadeWay::StillAtWork => {
                return Ok(TakenUp::AlreadyHeld {
                    conversation: other,
                });
            }
        }
    }

    // And the neighbours by the same rule, all or nothing: one link still at work
    // refuses the whole start with every Done Conversation left Done, because
    // closing four of five would be four Conversations given up for a sync that
    // still cannot run. See [`standing_on`].
    if let Some(number) = number {
        let neighbours = walked.neighbours(number);

        if !neighbours.is_empty() {
            let standing =
                standing_on(state, id, &conversation.repo, &neighbours, &giving_way).await?;

            match standing.refused {
                Some(WillNotMakeWay::StillAtWork { conversation }) => {
                    return Ok(TakenUp::AlreadyHeld { conversation });
                }
                None => {
                    giving_way.extend(standing.giving_way);
                    switching.extend(standing.elsewhere);
                }
            }
        }
    }

    // And the one thing a close cannot give back: a Worktree goes by force, so
    // whatever was left uncommitted in it goes with it. The human is asked about
    // that and about nothing else — see ADR-0020 — so a holder whose checkouts
    // are clean is closed without a word, and one that is holding something stops
    // the press until a press that names it says to go ahead.
    //
    // Read here rather than trusted from the press that stopped: the confirmation
    // says which Conversations *may* lose something, and what they are holding by
    // now is this moment's question. Which is also why it is read after everything
    // that could refuse the start — nothing is asked about a press that was never
    // going to go through.
    let holding = to_lose(&giving_way, &confirming.discarding).await;

    if !holding.is_empty() {
        return Ok(TakenUp::WouldDiscard {
            uncommitted: holding,
        });
    }

    // And the human's own checkouts, asked about by the same rule: every one of
    // them confirmed, or the press stops naming all of them. After the discard
    // rather than beside it, so that a start that needs both is two presses —
    // which takes a stack with a link held dirty by a Done Conversation and
    // another checked out by hand.
    let default = conversation.repo.default_branch.clone();

    let switching = planned(&conversation.repo.path, &default, switching).await?;

    let unconfirmed = to_switch(&switching, &confirming.switching);

    if !unconfirmed.is_empty() {
        return Ok(TakenUp::WouldSwitch {
            checkouts: unconfirmed,
            to: default,
        });
    }

    // And the last thing there is to ask about: a local branch of that name that
    // has gone its own way. Origin is the authority over everything the take-up
    // settles and this repository's copy of the branch is a copy, so the way on
    // is the copy going — but it can hold commits somebody wrote here and never
    // pushed, and nothing here can tell those from a stale copy of a rebase. So
    // the press stops, naming the branch, the tip it stands at and what would go,
    // and the press after it is the human saying to. See [`diverging`].
    //
    // **Read here rather than left to [`settled`]**, which is the whole point of
    // it being read twice: by the time [`settled`] runs, the Conversations that
    // were standing on the branch have been closed and a close is never undone,
    // so what it finds can only be refused having made way. A stop is a press
    // that changed nothing.
    //
    // **And origin is fetched in front of it**, which is where the fetch used to
    // sit inside the run below: a remote-tracking ref is only ever as fresh as
    // the last fetch, and a stop naming a tip off week-old refs would be naming
    // the wrong commit. One fetch rather than two — nothing between here and
    // [`settled`] touches a remote — and off the runtime's threads, a fetch being
    // a process. The human is at this button, so being offline is theirs to go
    // and fix.
    //
    // After the switch for the reason the switch is after the discard: one stop
    // per thing, so a start that needs all three is three presses.
    //
    // **And every checkout this press frees goes with it**, because a stop is only
    // worth drawing over a press that could go through. Git holds one checkout per
    // branch, so a branch standing in one that nothing here frees is
    // [`settled`]'s [`TakenUp::CheckedOutElsewhere`] whatever the human says about
    // giving it up — and asking them to give commits up for a press that was
    // always going to be refused is the one question worse than not asking. The
    // two that are freed are the switches gathered above and the Worktrees of the
    // holders about to be closed; what is left is the two [`elsewhere`] hands to
    // [`settled`] on purpose — a branch that *is* the default branch, and one
    // another Conversation is standing on that no close here makes way for.
    let freeing: Vec<std::path::PathBuf> = switching
        .iter()
        .map(|one| std::path::PathBuf::from(&one.at))
        .chain(
            giving_way
                .iter()
                .filter_map(|holder| holder.worktree.clone()),
        )
        .collect();

    let read = tokio::task::spawn_blocking({
        let own = state.github.as_author(conversation.repo.author.as_deref());
        let repo = conversation.repo.path.clone();
        let head = head.clone();
        let moving = confirming.moving.clone();

        move || {
            if let worktrees::Fetched::Failed(said) = worktrees::fetch(&repo, &own.credential()) {
                tracing::error!(
                    said,
                    repo = %repo.display(),
                    "fetching a Repo's remotes failed, so nothing of it is being taken up",
                );

                return Some(TakenUp::FetchFailed);
            }

            diverging(&repo, &head, moving.as_ref(), &freeing)
        }
    })
    .await?;

    if let Some(stopped) = read {
        return Ok(stopped);
    }

    // Confirmed, so each is switched — before anything is closed, so that a
    // switch git refuses over the human's own files refuses the whole start with
    // every Done Conversation left Done. All or nothing, as the closes are: the
    // ones already switched when one is refused are switched back.
    if let Err(refusal) = switch_all(&switching, &default).await? {
        return Ok(refusal);
    }

    // Nothing left to ask about, so the way is made: each holder closed by the
    // ordinary Close, and its branch kept for the Timeline of the Conversation
    // taking over.
    //
    // Two lists rather than one, because the Timeline says them in two places: the
    // Conversation that had the pull request this start names goes in the sentence
    // about the take-up itself, and the ones that were standing on the rest of the
    // chain go in the note that already says what the stack is and whose each link
    // was — see [`taken`] and [`crate::stacks::record`].
    let mut made_way = None;
    let mut closed = Vec::new();
    let mut branches = Vec::new();

    for holder in giving_way {
        let holder_id = holder.id;

        if let Some(branch) = close_to_make_way(state, holder).await? {
            if named_holder == Some(holder_id) {
                made_way = Some(branch.clone());
            }

            closed.push(holder_id);
            branches.push(branch);
        }
    }

    // And from here on a refusal is one reached over a close that has already
    // happened, which is a thing to say rather than a thing to undo — see
    // [`refused_having_made_way`]. Every branch that was closed, rather than the
    // named pull request's holder alone: a stack's neighbours are closed here too,
    // and a refusal after that moved as many Conversations as it closed.
    let refused = |refusal: TakenUp| refused_having_made_way(refusal, id, &branches);

    let path = worktrees::worktree_path(&state.data_dir, id, &conversation.repo.name, &head);

    // Everything else git has to be asked, off the runtime's threads: resolving,
    // moving a ref and making a worktree all block. The fetch is above, where the
    // stop that reads origin needed it.
    let made = tokio::task::spawn_blocking({
        let gh = state.github.clone();
        let repo = conversation.repo.path.clone();
        let path = path.clone();
        let head = head.clone();
        let data_dir = state.data_dir.clone();
        let companions = conversation.companions.clone();
        let checkouts = state.checkouts.clone();
        let moving = confirming.moving.clone();

        move || {
            // Settled against origin as the read above fetched it, and against
            // what this press says may be given up — which is read again here
            // rather than trusted from the stop that asked: a branch no longer
            // diverged is taken up by the ordinary rules, and one standing
            // somewhere else by now stops the press all over again.
            let (holds, commit, discarded) = settled(&repo, &head, moving.as_ref())?;

            // And everything after it is a refusal that has to put the branch
            // back, which is why the rest is a closure rather than more `?` here.
            // The human agreed to give those commits up *for this take-up*, so a
            // take-up that does not happen is not a thing to have given them up
            // for — and nothing below this reaches the Timeline, which is the one
            // place a give-up would otherwise have been said. See [`put_back`].
            let planning = {
                let repo = repo.clone();
                let commit = commit.clone();
                let head = head.clone();

                move || -> Result<_, TakenUp> {
                    let mut planned = vec![Checkout {
                        companion: None,
                        repo,
                        path,
                        holds,
                        commit: commit.clone(),
                    }];

                    // And the companions beside it, by the same [`plan`] both
                    // other presses use: a Conversation taking something up
                    // drafts like any other, so its setup card put those rows
                    // there like any other's.
                    for companion in companions {
                        let beside = plan(&data_dir, &gh, id, &head, companion, &planned)
                            .map_err(Unmade::taking_up)?;

                        planned.push(beside);
                    }

                    // Held from the first directory this makes to the record
                    // naming it, as both other presses hold it and for their
                    // reason — see [`crate::AppState::checkouts`].
                    let making = checkouts.blocking_lock_owned();

                    make(&planned).map_err(Unmade::taking_up)?;

                    Ok((recorded(&planned), making))
                }
            };

            match planning() {
                Ok((checkouts, making)) => Ok((commit, discarded, checkouts, making)),
                Err(refusal) => {
                    if let Some(discarded) = &discarded {
                        put_back(&repo, &head, &commit, discarded);
                    }

                    Err(refusal)
                }
            }
        }
    })
    .await?;

    let (commit, discarded, checkouts, making) = match made {
        Ok(made) => made,
        Err(refusal) => {
            // Nothing was taken up, so the human's checkouts go back on the
            // branches they were on: a switch made for a start that did not
            // happen is a switch nobody asked for. Closes stay closed, a close
            // being the one thing here that is never undone.
            switch_back(&switching).await;

            return Ok(refused(refusal));
        }
    };

    // And now the store, in the order the record is read in: the branch it is
    // on, where its work is, and what it came off — and then the move.
    //
    // The name beside the base commit is the branch this goes into. GitHub says
    // it where there is a pull request to ask about; where there is not, it is
    // the base the picker holds, or the default branch that picker's first entry
    // stands for — which is the branch the `submitting` session below opens the
    // pull request against.
    let named = match &taking {
        Target::PullRequest(held) => held.base.clone(),
        Target::Branch(_) => conversation
            .base_commit
            .clone()
            .unwrap_or_else(|| conversation.repo.default_branch.clone()),
    };

    let base = store::Base {
        commit: &commit,
        named: Some(&named),
    };

    // And where it lands, which is the one thing about the record a branch
    // changes: a pull request is recorded a moment from now and that record is
    // the move, and a branch has no such record coming — see [`store::Landing`].
    let landing = match &taking {
        Target::PullRequest(_) => store::Landing::Drafting,
        Target::Branch(_) => store::Landing::Wrapping,
    };

    // And what the wrap-up it is entering has settled before it looks, which is
    // nothing at all for a **Review** and the review and the comments for a **Fix
    // Merge Issues**: that one is narrowed to what GitHub refuses a merge for, so
    // the comments watcher has nothing to dispatch and the review watcher nothing
    // to start, and the rule that ends the whole thing is left waiting on
    // Mergeable and the checks. Written in the transaction below rather than after
    // it, for the reason [`store::take_up`] gives.
    //
    // The comments are settled against the pull request the take-up holds — the
    // Conversation's own Repo and the number GitHub gave it there, that being what
    // a settlement names now that a repository can hold a whole stack of them.
    //
    // Which is why a bare branch settles only the review here: there is no pull
    // request yet to name, `submitting` opening one into the same repository a
    // moment from now, and a number invented for it would be a settlement about
    // nothing. The comments watcher writes its own the moment there is one to
    // watch.
    //
    // This door's own writing of them, and neither watcher's licence to skip its
    // own: each of them reads the Process a moment from now and writes its settle
    // back whatever it finds — see [`narrows_the_wrap_up`]. What writing them here
    // buys is that there is no instant in which a wrapping Conversation on a pull
    // request is not narrowed, which is what a sweep or a restart between the move
    // and the first poll would otherwise find.
    let narrowed = narrows_the_wrap_up(state, &conversation.process);

    let mut settled = Vec::new();

    if narrowed {
        settled.push(store::WaitingOn::Review);

        if let Target::PullRequest(held) = &taking {
            settled.push(store::WaitingOn::Comments {
                repo_id: conversation.repo.id,
                number: held.number,
            });
        }
    }

    let entering = store::Entering {
        landing,
        settled: &settled,
    };

    match store::take_up(pool, id, &head, base, &path, &checkouts, entering).await? {
        store::Taking::Recorded => {}
        store::Taking::NoSuchConversation => return Ok(refused(TakenUp::NoSuchConversation)),
        store::Taking::NotDrafting => return Ok(refused(TakenUp::NotDrafting)),
    }

    if let Target::PullRequest(held) = &taking {
        // What was taken up, written down where the retired menu used to write
        // it: out of what `gh` answered rather than out of a row that was
        // pressed. It is not only the record of what this Conversation was
        // started as — see [`store::process`], which reads it back for the whole
        // of its life — it is the one thing that lets a Draft through the door
        // below.
        store::hold_pull_request(pool, id, held).await?;

        // Which is what moves it: the row, the Event and the state in one
        // transaction, the same one a finish step's pull request comes through.
        let pull_request = store::PullRequest {
            number: held.number,
            title: held.title.clone(),
            url: held.url.clone(),
            // The branch the take-up has just put the Worktree on, which GitHub
            // named when the Target was resolved — see [`store::PullRequest::head`]
            // for what is afterwards held against it.
            head: Some(held.head.clone()),
            // And the branch it goes into, which GitHub named beside it: what
            // says where this pull request sits in a chain, and so which of a
            // stack is under which — see [`store::stack`].
            base: Some(held.base.clone()),
            repo: None,
        };

        match store::record_pull_request(pool, id, conversation.repo.id, &pull_request).await? {
            store::Wrapping::Started => {}
            store::Wrapping::NoSuchConversation => return Ok(refused(TakenUp::NoSuchConversation)),
            store::Wrapping::NothingToWrap => return Ok(refused(TakenUp::NotDrafting)),
        }
    }

    // Recorded, so the sweep would keep them. What follows is a Timeline and
    // some watchers, and none of them makes a directory.
    drop(making);

    // And the rest of the stack, where this Process is one that walks: the chain
    // read at the press, every link of it now recorded beside the one taken up —
    // see [`crate::stacks`]. Here rather than after the note, because what it
    // found is part of what the note says; and here rather than where it was
    // read, because a link recorded before this Conversation had a pull request
    // of its own would be the pull request its work is on.
    let stack = match number {
        Some(number) => {
            crate::stacks::record(state, id, &conversation.repo, number, &walked, &closed).await
        }
        None => None,
    };

    // The branch given up, with the pull request it was given up over beside it:
    // a holder is only ever found through a number, so where there is one there is
    // the other — and a branch take-up needs the number said, its own sentence
    // having recorded no pull request of its own.
    let note = taken(
        &taking,
        &named,
        made_way.as_deref().zip(number),
        (&switching, &default),
        discarded.as_ref(),
        narrowed,
        stack,
    );

    if let Err(error) = store::note(pool, id, &note).await {
        tracing::error!(error = ?error, conversation_id = id, "recording what was taken up failed");
    }

    tracing::info!(
        conversation_id = id,
        branch = head,
        "work was taken up, so the Conversation is wrapping it up",
    );

    // A Conversation moved, so every page drawing it says so without being
    // reloaded: its own, and the row it has in the sidebar. Nothing else draws
    // what was taken up — there is no list of open pull requests any more, and a
    // compose page holds a Target somebody typed rather than a row off one.
    state
        .nudges
        .announce(Nudge::Conversation { conversation: id });

    // A branch has no pull request for the wrap-up to watch, so the wrap-up
    // opens the one thing owed first, with the base the picker holds carried
    // into it, and watches what is opened. Spawned rather than awaited, and
    // registered as driving before it is: the human is standing at the button
    // this is answering, and what drives the Conversation from here is that run.
    // See [`crate::activities::wrap_up::run`].
    if let Target::Branch(_) = &taking {
        crate::wrapping::wrap_up(state, id, Some(named));

        return Ok(TakenUp::TakenUp);
    }

    // And the wrap-up itself, exactly as the finish step starts it: nobody has
    // read this branch, whatever has been said on the pull request is waiting to
    // be read, and the checks are whatever GitHub last ran.
    crate::wrapping::watching(state, id);

    Ok(TakenUp::TakenUp)
}

/// What became of asking the Conversation that has this pull request to make way.
///
/// One open Conversation per pull request, open being neither Done nor Closed —
/// see ADR-0020. So the holder's state is the whole of what a press over somebody
/// else's pull request turns on, and these are the three answers it can give.
///
/// **Both doors ask it.** A take-up is pointed at a pull request that is already
/// somebody's, and a Steer takes a Conversation back onto the pull request it is
/// on and finds somebody else there — see [`crate::steering::submit`]. The rule
/// is the same rule read in either direction, so this is one reading rather than
/// two.
pub(crate) enum MadeWay {
    /// It had finished with it, so it is a Conversation to close and the press
    /// carries on over the top of it.
    ///
    /// The record rather than the id, because what happens to it next is two
    /// readings of it: what it is holding uncommitted — see [`to_lose`], which
    /// wants its Worktree and its companions' — and the branch it goes under,
    /// which is what the Timeline of the Conversation taking over names it by.
    ///
    /// Read rather than closed, because a close is the one thing here that cannot
    /// be taken back: nothing is closed until everything that would be lost by
    /// closing has been asked about.
    ToClose(Box<store::Conversation>),

    /// It was Closed already — or Archived, which is a Closed Conversation off
    /// the sidebar rather than a state of its own. Nothing to give up and nothing
    /// to do: the press carries on and the holder is left exactly as it was.
    NothingToGiveUp,

    /// It is still at work on it, which is the refusal: two live wrap-ups pushing
    /// to one branch is what the rule is for, so the way on is that Conversation
    /// rather than a second one over the same branch.
    StillAtWork,
}

/// Read the Conversation that has this pull request, and say whether it can make
/// way.
///
/// **A holder the record has lost makes way by not being there.** Nothing is
/// standing on the branch and nothing is offering presses over the pull request,
/// which is the whole of what the close was for.
///
/// **And a holder whose state word will not parse is read as still at work**,
/// which is [`store::Lifecycle`]'s own reading of a word this Verkstead does not
/// know: it is not Done, so it is not a Conversation to close. Which is the safe
/// way round of it — the refusal leads the human to the Conversation, where the
/// pane's own escape hatch can end it, and closing a record nothing can read on
/// the strength of a press somewhere else would be Verkstead guessing.
///
/// Nothing is closed here. What closing costs is read first — see [`to_lose`] —
/// and the close itself is [`close_to_make_way`].
pub(crate) async fn making_way(state: &AppState, other: i64) -> Result<MadeWay> {
    let holder = match store::load_conversation(&state.pool, other).await {
        Ok(Some(holder)) => holder,
        Ok(None) => return Ok(MadeWay::NothingToGiveUp),
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id = other,
                "the Conversation holding a pull request could not be read, so it is taken as \
                 still at work on it and the press is refused",
            );

            return Ok(MadeWay::StillAtWork);
        }
    };

    match holder.state {
        store::Lifecycle::Closed => Ok(MadeWay::NothingToGiveUp),
        store::Lifecycle::Done => Ok(MadeWay::ToClose(Box::new(holder))),
        _ => Ok(MadeWay::StillAtWork),
    }
}

/// Every Conversation about to be closed that is holding something a close would
/// throw away — or none at all, where this press has said each of them may lose
/// it.
///
/// **The reading is `verkstead done`'s**, which is the reading of a Worktree
/// Verkstead already has: modified, staged, or untracked and not ignored, in the
/// Conversation's own checkout and in each companion it may write in — see
/// [`crate::diffs::writable`] and [`crate::diffs::changed`]. What a session may
/// write in is what is asked about, here as there.
///
/// **A checkout that has gone holds nothing, and one git merely will not answer
/// about holds something.** Those are two different things and the difference is
/// the directory: a Worktree that is not there any more is a Conversation with
/// nothing left to lose, and one that is there while `git status` fails — an
/// `index.lock` something else is holding, a registration pruned out from under
/// it — is a directory with work in it that nobody can read. The close takes it
/// by force either way, so the unreadable one is named and asked about rather
/// than passed over. Which is the way round `verkstead done` reads it too, and
/// the safe way round here: reading a checkout as holding something costs one
/// more press, and reading it as clean costs the work.
///
/// **And the same where the reading itself could not be run**, which is a worker
/// that went down under it: nothing was read, so nothing can be said to be clean,
/// and every Conversation about to be closed is named.
///
/// **`discarding` says which Conversations may lose something rather than which
/// do.** The press that was stopped named them, the press that confirms sends
/// them back, and this reads the checkouts again either way: a Conversation that
/// has been written in since is not on that list and stops the press again.
///
/// Blocking, all of it — `git status` per checkout — so it goes to a worker of
/// its own, the way the Diff's own reading does.
pub(crate) async fn to_lose(
    giving_way: &[Box<store::Conversation>],
    discarding: &[i64],
) -> Vec<Uncommitted> {
    let asking = giving_way
        .iter()
        .map(|holder| {
            (
                holder.id,
                holder.branch.clone(),
                crate::diffs::writable(holder),
            )
        })
        .collect::<Vec<_>>();

    // Whatever the reading turns out to be, this is the list to fall back to: a
    // worker that went down read nothing, and nothing read is nothing anybody may
    // say is clean.
    let every = || {
        giving_way
            .iter()
            .map(|holder| Uncommitted {
                conversation: holder.id,
                branch: holder.branch.clone(),
            })
            .collect::<Vec<_>>()
    };

    let holding = tokio::task::spawn_blocking(move || {
        asking
            .into_iter()
            .filter(|(_, _, readings)| readings.iter().any(|reading| holds(&reading.worktree)))
            .map(|(conversation, branch, _)| Uncommitted {
                conversation,
                branch,
            })
            .collect::<Vec<_>>()
    })
    .await;

    let holding = match holding {
        Ok(holding) => holding,
        Err(error) => {
            tracing::error!(
                error = ?error,
                "reading what a close would discard failed, so every Conversation about to be \
                 closed is named as holding something",
            );

            every()
        }
    };

    // Every one of them where any of them is unconfirmed, rather than the
    // unconfirmed ones alone: what the press sends back is the list it was shown,
    // so a list that named only what was new would never be the list the next
    // press confirms.
    if holding
        .iter()
        .all(|held| discarding.contains(&held.conversation))
    {
        return Vec::new();
    }

    holding
}

/// Whether closing a Conversation would throw away what is in this checkout.
///
/// Three answers from git, and two of them are yes. Something changed is
/// obviously something to lose; nothing changed is nothing to lose; and *git
/// would not say* is something to lose, because the close removes the directory
/// by force and a directory nobody could read is not a directory anybody has
/// established is empty. The one no in that last case is the directory being gone
/// — the Worktree a human deleted by hand, which really does hold nothing.
///
/// [`crate::done`] takes the same reading of the same worktrees before it accepts
/// a signal, and refuses over the one it cannot read for the same reason.
///
/// Blocking, so it is called from the worker [`to_lose`] spawns.
fn holds(worktree: &std::path::Path) -> bool {
    match crate::diffs::changed(worktree) {
        Some(changes) => !changes.is_empty(),
        // `exists` rather than a second question of git: what is being told apart
        // here is a directory that has gone from one git will not answer about,
        // and git answers neither.
        None => worktree.exists(),
    }
}

/// Where `branch` is checked out somewhere that is no Conversation's, and so the
/// human's to give up — or `None` where nothing holds it, or a Conversation does.
///
/// The test is [`standing_on`]'s: git says where the branch is checked out, and
/// [`store::conversation_at_worktree`] finding nobody there makes it the human's
/// own checkout of the Repo or a worktree they made by hand. A Conversation's own
/// Worktree is never switched; it is closed to make way, or refused over, as it
/// always was.
///
/// **Nor is a checkout on the default branch**, which is the one branch switching
/// to the default branch cannot free: that is left to [`settled`] to refuse by
/// name, as [`TakenUp::CheckedOutElsewhere`].
async fn elsewhere(
    state: &AppState,
    repo: &store::Repo,
    branch: &str,
) -> Result<Option<CheckedOut>> {
    if branch == repo.default_branch {
        return Ok(None);
    }

    let at = tokio::task::spawn_blocking({
        let repo = repo.path.clone();
        let branch = branch.to_owned();

        move || worktrees::checked_out_at(&repo, &branch)
    })
    .await?;

    let Some(at) = at else {
        return Ok(None);
    };

    if store::conversation_at_worktree(&state.pool, &at)
        .await?
        .is_some()
    {
        return Ok(None);
    }

    Ok(Some(CheckedOut {
        at: at.display().to_string(),
        branch: branch.to_owned(),
        detaching: false,
    }))
}

/// Which of `switching` go onto the default branch and which are detached at its
/// tip.
///
/// Git holds one checkout per branch for the default branch as much as for any
/// other, so only one checkout can be on it: where it is checked out already —
/// the human's own checkout of the Repo, nearly always, beside a worktree they
/// made by hand — every one of these is detached at its tip, and where it is not,
/// the first is switched onto it and the rest are detached. The human's answer to
/// a hand-made worktree a plain switch would only ever be refused for.
///
/// Read on the press that switches as on the one that stops, so what the stop
/// said is what the switch does unless the repository has moved in between.
async fn planned(
    repo: &std::path::Path,
    default: &str,
    switching: Vec<CheckedOut>,
) -> Result<Vec<CheckedOut>> {
    if switching.is_empty() {
        return Ok(switching);
    }

    let held = tokio::task::spawn_blocking({
        let repo = repo.to_owned();
        let default = default.to_owned();

        move || worktrees::checked_out_at(&repo, &default).is_some()
    })
    .await?;

    let mut taken = held;

    Ok(switching
        .into_iter()
        .map(|checkout| {
            let detaching = taken;
            taken = true;

            CheckedOut {
                detaching,
                ..checkout
            }
        })
        .collect())
}

/// Every checkout to switch that this press has not confirmed — or none at all,
/// where it has confirmed each of them.
///
/// [`to_lose`]'s rule over the human's checkouts rather than over Conversations:
/// `switching` is where the checkouts the stopped press named are, sent back by
/// the press that confirms them, and what is standing on the branches is read
/// again regardless. A checkout that has moved off the branch since is not in
/// `found` and needs nothing; one in `found` that the press did not name stops it
/// all over again, naming every one, because what the next press sends back is
/// the list it was shown.
fn to_switch(found: &[CheckedOut], switching: &[String]) -> Vec<CheckedOut> {
    if found
        .iter()
        .all(|checkout| switching.contains(&checkout.at))
    {
        return Vec::new();
    }

    found.to_vec()
}

/// Switch each of the human's checkouts to `default`, or refuse in git's words
/// over the first git will not.
///
/// **All or nothing.** A start needs every one of these branches free — a sync
/// that cannot move one branch of a stack moves none — so one switch refused
/// means none is wanted, and the ones already made are switched back to the
/// branch each was on. That way back is the same plain switch, which carries back
/// whatever it carried over; one that fails is logged, there being nothing
/// further to do about the human's checkout from here.
///
/// Blocking, all of it, so it goes to a worker of its own.
async fn switch_all(switching: &[CheckedOut], default: &str) -> Result<Result<(), TakenUp>> {
    if switching.is_empty() {
        return Ok(Ok(()));
    }

    let switching = switching.to_vec();
    let default = default.to_owned();

    let switched = tokio::task::spawn_blocking(move || {
        for (done, checkout) in switching.iter().enumerate() {
            let at = std::path::Path::new(&checkout.at);

            if let Err(said) = worktrees::switch(at, &default, checkout.detaching) {
                tracing::info!(
                    at = checkout.at,
                    branch = checkout.branch,
                    said,
                    "git would not switch a checkout off a branch a take-up needs, so nothing \
                     is being taken up",
                );

                switching_back(&switching[..done]);

                return Err(TakenUp::SwitchRefused {
                    at: checkout.at.clone(),
                    said,
                });
            }

            tracing::info!(
                at = checkout.at,
                from = checkout.branch,
                to = default,
                "a checkout that is no Conversation's was switched off a branch a take-up needs",
            );
        }

        Ok(())
    })
    .await?;

    Ok(switched)
}

/// Put the human's checkouts back on the branches they were on, after a take-up
/// that switched them was refused further on.
async fn switch_back(switched: &[CheckedOut]) {
    if switched.is_empty() {
        return;
    }

    let switched = switched.to_vec();

    if let Err(error) = tokio::task::spawn_blocking(move || switching_back(&switched)).await {
        tracing::error!(error = ?error, "switching checkouts back after a refused take-up failed");
    }
}

/// [`switch_back`]'s body, for a caller already on a worker.
fn switching_back(switched: &[CheckedOut]) {
    for checkout in switched.iter().rev() {
        if let Err(said) =
            worktrees::switch(std::path::Path::new(&checkout.at), &checkout.branch, false)
        {
            tracing::error!(
                at = checkout.at,
                branch = checkout.branch,
                said,
                "a checkout switched for a take-up that was refused could not be switched back",
            );
        }
    }
}

/// Close a Conversation that has finished with a pull request, to make way for a
/// take-up of it — or for a Steer back onto it.
///
/// **By the ordinary Close**, which is [`close`] and nothing written beside it:
/// the sessions and the terminals ended, the Worktree and the companions' given
/// back, the record moved, the Sets it left open shut. A second way of closing a
/// Conversation would be a second thing to keep in step with the first.
///
/// **And the Worktree is why the close cannot wait.** A Done Conversation keeps
/// its checkout — a Follow-up steer picks the work up there — and git holds one
/// checkout per branch, so a press over a branch somebody is still standing on
/// is refused all over again as [`TakenUp::CheckedOutElsewhere`], or as the steer's
/// own *git would not make the worktree*. Lifting the first refusal without the
/// close would have moved the refusal rather than removed it.
///
/// Hands back the branch it went under, for the Timeline of the Conversation that
/// took over: a Conversation is called by its branch once anybody has named one,
/// and that is the name it will be found under in the sidebar. `None` where the
/// record lost it between the read and the close, which is a holder that has made
/// way by not being there.
pub(crate) async fn close_to_make_way(
    state: &AppState,
    holder: Box<store::Conversation>,
) -> Result<Option<String>> {
    match close(state, holder.id).await? {
        ConversationClosed::Closed | ConversationClosed::AlreadyClosed => {}
        ConversationClosed::NoSuchConversation => return Ok(None),
    }

    tracing::info!(
        conversation_id = holder.id,
        branch = holder.branch,
        "a Conversation that had finished with a pull request was closed to make way for \
         somebody else on it",
    );

    Ok(Some(holder.branch))
}

/// Who is standing on the neighbours of a chain, and what it would take for them
/// to make way.
///
/// [`making_way`]'s answer for a whole stack rather than for one pull request.
/// Nothing is closed here either: what this hands back is every Conversation a
/// take-up would close, and the first reason it cannot, where there is one.
struct Standing {
    /// The Conversations to close, in the order the chain was walked in — from
    /// the bottom.
    ///
    /// Boxed apiece, because that is how [`MadeWay::ToClose`] hands each of them
    /// over and a record is a large thing to copy out of its box and back in: the
    /// caller's own list is the same shape, and [`to_lose`] reads both as one
    /// slice.
    #[allow(clippy::vec_box)]
    giving_way: Vec<Box<store::Conversation>>,

    /// The first link somebody will not give up, where there is one. Which stops
    /// the whole start: see [`WillNotMakeWay`].
    refused: Option<WillNotMakeWay>,

    /// The links checked out somewhere that is no Conversation's — the human's
    /// own checkout, or a worktree made by hand — from the bottom. Nothing here
    /// may close those: at a press they are the human's to switch off the branch
    /// once asked, and with nobody at a press they stop the run.
    elsewhere: Vec<CheckedOut>,
}

/// Why a link of the chain cannot be made way on.
///
/// **All or nothing**, which is why this stops a start rather than narrowing it.
/// A conflict low in a stack is fixed by one `gh stack sync`, which rebases and
/// force-pushes every branch of the chain: a sync that cannot move one of them
/// moves none of them, so closing the Conversations standing on the others would
/// be four Conversations given up for a run that was never going to work.
enum WillNotMakeWay {
    /// A Conversation still at work on one of the links, which is the refusal the
    /// named pull request's own holder gets: the way on is that Conversation
    /// rather than a second one over the same branch.
    StillAtWork {
        /// The Conversation, for the way there.
        conversation: i64,
    },
}

/// Read who is standing on each of `links`, and say whether they can make way.
///
/// **Two questions per link, because git and the record answer different
/// things.** The record says which Conversation the pull request is on, which is
/// the lookup [`making_way`] reads a state off. Git says where the link's branch
/// is checked out, which is what a sync will actually be refused over: a Done
/// Conversation keeps its Worktree, and a checkout that belongs to nobody here is
/// one Verkstead cannot give back.
///
/// `already` is the Conversations the caller has gathered already — the holder of
/// the pull request this start names — so that one standing on two links of the
/// chain is closed once rather than twice.
///
/// Nothing is closed and nothing is refused for. The first link that will not
/// make way stops the walk, because the start is refused whole either way. A link
/// checked out somewhere that is no Conversation's is no refusal here: it is
/// gathered into [`Standing::elsewhere`], for the caller to ask about or refuse
/// over.
async fn standing_on(
    state: &AppState,
    taking_up: i64,
    repo: &store::Repo,
    links: &[&crate::github::Numbered],
    already: &[Box<store::Conversation>],
) -> Result<Standing> {
    let pool = &state.pool;

    let mut gathered: Vec<i64> = already.iter().map(|holder| holder.id).collect();
    let mut giving_way = Vec::new();
    let mut elsewhere = Vec::new();

    for link in links {
        // Whose the pull request is, which is the record's answer.
        if let Some(other) = store::conversation_on_pull_request(pool, repo.id, link.number).await?
            && other != taking_up
            && !gathered.contains(&other)
        {
            match making_way(state, other).await? {
                MadeWay::ToClose(holder) => {
                    gathered.push(other);
                    giving_way.push(holder);
                }
                MadeWay::NothingToGiveUp => gathered.push(other),
                MadeWay::StillAtWork => {
                    return Ok(Standing {
                        giving_way,
                        refused: Some(WillNotMakeWay::StillAtWork {
                            conversation: other,
                        }),
                        elsewhere,
                    });
                }
            }
        }

        // And who is standing on its branch, which is git's — and the one a sync
        // is refused over. Off the runtime's threads, `git worktree list` being a
        // process like any other.
        let at = tokio::task::spawn_blocking({
            let repo = repo.path.clone();
            let head = link.head.clone();

            move || worktrees::checked_out_at(&repo, &head)
        })
        .await?;

        let Some(at) = at else {
            continue;
        };

        match store::conversation_at_worktree(pool, &at).await? {
            Some(other) if other == taking_up || gathered.contains(&other) => {}
            Some(other) => match making_way(state, other).await? {
                MadeWay::ToClose(holder) => {
                    gathered.push(other);
                    giving_way.push(holder);
                }
                MadeWay::NothingToGiveUp => gathered.push(other),
                MadeWay::StillAtWork => {
                    return Ok(Standing {
                        giving_way,
                        refused: Some(WillNotMakeWay::StillAtWork {
                            conversation: other,
                        }),
                        elsewhere,
                    });
                }
            },
            None => elsewhere.push(CheckedOut {
                at: at.display().to_string(),
                branch: link.head.clone(),
                detaching: false,
            }),
        }
    }

    Ok(Standing {
        giving_way,
        refused: None,
        elsewhere,
    })
}

/// Make a chain's neighbours give way where there is nobody to ask about it, and
/// say in words why they could not where they could not.
///
/// **The second door**, which is a take-up over a bare branch: nothing was
/// recorded at the press, the `submitting` session it sent has just opened a pull
/// request, and only now is there a chain to walk — see [`crate::wrapping::record`].
/// The human pressed Start minutes ago and is not standing here, so nothing can be
/// asked of them: a neighbour holding uncommitted changes stops the run exactly as
/// one still at work does, rather than being closed over their head.
///
/// `Ok` is every Conversation that was closed, by id, for the note that says what
/// the stack is. `Err` is the sentence the run is stopped with — which is a stop
/// rather than a silence because what would follow it is a session told to run
/// `gh stack sync`, and a sync cannot move a branch somebody is standing on.
pub(crate) async fn neighbours_give_way(
    state: &AppState,
    id: i64,
    repo: &store::Repo,
    links: &[&crate::github::Numbered],
) -> std::result::Result<Vec<i64>, String> {
    let standing = match standing_on(state, id, repo, links, &[]).await {
        Ok(standing) => standing,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading who is standing on this stack failed");

            return Err(
                "Verkstead couldn't read which conversations are standing on the rest of this \
                 stack, so it hasn't closed any of them. A sync rebases every branch of the \
                 chain, and git won't move one that's checked out elsewhere."
                    .to_owned(),
            );
        }
    };

    match standing.refused {
        Some(WillNotMakeWay::StillAtWork { conversation }) => {
            return Err(format!(
                "{whose} is still at work on one of the pull requests of this stack, so nothing \
                 here may take it over. There's one open conversation per pull request. Nothing \
                 was closed and no sync was dispatched, because a sync rebases every branch of \
                 the chain and git won't move one that's checked out elsewhere.",
                whose = by_branch(state, conversation).await,
            ));
        }
        None => {}
    }

    // A checkout that is no Conversation's is the human's to move, and at the
    // press they are asked to. Here nobody is, and switching their checkout
    // unasked was rejected, so it stops the run as it always has.
    if let Some(CheckedOut { at, .. }) = standing.elsewhere.first() {
        return Err(format!(
            "A branch of this stack is checked out at {at}, which is no conversation's, so \
             Verkstead can't give it back. Nothing was closed and no sync was dispatched, \
             because a sync rebases every branch of the chain and git won't move one that's \
             checked out elsewhere.",
        ));
    }

    // And the one thing a close cannot give back. At the press the human is asked
    // about this; here there is nobody to ask, so it stops the run the same way a
    // Conversation still at work does.
    let holding = to_lose(&standing.giving_way, &[]).await;

    if !holding.is_empty() {
        let named: Vec<String> = holding
            .iter()
            .map(|held| format!("`{}`", held.branch))
            .collect();

        return Err(format!(
            "The conversation on {named} is standing on a pull request of this stack and has \
             uncommitted changes, so closing it would throw them away and nobody is here to be \
             asked. Nothing was closed and no sync was dispatched.",
            named = named.join(", the conversation on "),
        ));
    }

    let mut closed = Vec::new();

    for holder in standing.giving_way {
        let holder_id = holder.id;

        match close_to_make_way(state, holder).await {
            Ok(Some(_)) => closed.push(holder_id),
            Ok(None) => {}
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, closing = holder_id, "closing a Conversation standing on this stack failed");

                return Err(format!(
                    "{whose} had finished with a pull request of this stack and couldn't be \
                     closed to make way, so no sync was dispatched.",
                    whose = by_branch(state, holder_id).await,
                ));
            }
        }
    }

    Ok(closed)
}

/// A Conversation as a Notice names it: *the Conversation on `branch`*, which is
/// what it is called once anybody has named one.
///
/// By its id where the record will not say — a Notice that named a number would
/// still be a Notice the human could act on, and one that said nothing at all
/// would not.
async fn by_branch(state: &AppState, conversation: i64) -> String {
    match store::load_conversation(&state.pool, conversation).await {
        Ok(Some(held)) => format!("The conversation on `{}`", held.branch),
        _ => format!("Conversation {conversation}"),
    }
}

/// Say on the log that a take-up was refused after it had already closed the
/// Conversations that were standing on its pull request and on the rest of its
/// chain, and hand the refusal back.
///
/// Nothing is undone. A close is sessions ended and directories given back, so
/// there is nothing to put back, and the way back into a Closed Conversation
/// exists already: a Steer brings one into whichever state the work is in — see
/// ADR-0020. What is owed is the *saying*, because the human pressed Start on one
/// Conversation and several others moved.
///
/// Only where something was closed. Every other refusal is what it has always
/// been, and a log line about a close that never happened would be a log line
/// about nothing.
///
/// `made_way` is every branch given up, by the name its Conversation goes under:
/// a stack's neighbours are closed here alongside the holder of the pull request
/// that was named, and a line naming one of four would be a line that hid three.
fn refused_having_made_way(refusal: TakenUp, id: i64, made_way: &[String]) -> TakenUp {
    if !made_way.is_empty() {
        tracing::warn!(
            conversation_id = id,
            closed = made_way.join(", "),
            refusal = ?refusal,
            "a take-up was refused after the Conversations standing on its pull request had been \
             closed to make way for it, so they stay Closed — a Steer is the way back into one",
        );
    }

    refusal
}

/// What a **Review**'s Target turned out to name.
///
/// Decided at the press and nowhere earlier — see [`resolve`]. Which of the two
/// it is decides three things and nothing else: whether GitHub is asked anything,
/// what name goes beside the base commit, and whether the take-up moves the
/// Conversation itself or leaves that to a pull request being recorded.
enum Target {
    /// A pull request, as `gh` answered about it: its number, its title, where it
    /// is, the branch the work is on and the branch it merges into.
    PullRequest(store::AdoptedPullRequest),

    /// A branch, which is whatever the field holds that is not a pull request.
    /// Whether origin has anything under the name is [`settled`]'s to say.
    Branch(String),
}

impl Target {
    /// The branch the work is on, which is the whole of what the checkout and the
    /// record turn on: a pull request's head, or the name itself.
    fn head(&self) -> &str {
        match self {
            Target::PullRequest(held) => &held.head,
            Target::Branch(branch) => branch,
        }
    }
}

/// What a **Review** is to take up, resolved at the press: the **Target** field
/// read, and GitHub asked about it where it names a pull request.
///
/// **Server-side, and not a session.** The refusals below and the ones after
/// them are careful and already written, and a session doing the resolving
/// would move them into a prompt.
///
/// **Which of the two it is, is decided here and only here.** A
/// `github.com/<owner>/<repo>/pull/<n>` URL or a bare `#<n>` is a pull request,
/// and *anything else in the field is a branch* — see
/// [`crate::targets::pull_request_named`], which asks what the whole of the field
/// is rather than scanning it for a number. So prose somebody left in there is a
/// branch nobody has, which [`settled`] refuses by name; nothing is guessed at
/// here and nothing is asked of GitHub about it.
///
/// **An empty field is the one refusal this makes of its own.** Start is inert on
/// the page while the field is empty, so [`TakenUp::NoTarget`] is what a page
/// whose copy of the world went stale gets back.
///
/// **A pull request's own name is a number, and `gh` answers for it.** One place
/// to look: the Brief fills that field while it is empty — see [`save_brief`] —
/// so by the time the press happens what the human is looking at is what is read.
/// What is in the field is a number, with a repository beside it where the name
/// came as a URL. What comes back from `gh` is
/// everything git cannot say: what the pull request is called, where it is, the
/// branch the work is on, the branch it merges into, and whether its head is in
/// a fork.
///
/// **A URL naming another repository is refused by name.** `gh` answers for the
/// Conversation's Repo and its origin, so a URL whose owner and repository are
/// not the ones it answered about is a pull request this Conversation cannot
/// take up — the number would be asked of the wrong GitHub, and the branch would
/// be somebody else's. Checked against the URL `gh` handed back rather than
/// against anything configured: that URL is GitHub's own statement of which
/// repository it answered about.
///
/// **And a fork is refused here**, where the rest of the branch refusals are
/// [`settled`]'s: a fork's head branch is in another repository, so nothing a
/// wrap-up did could be pushed to it and a fix would have nowhere to go.
///
/// The outer `Result` is the machinery failing; the inner one is the human
/// having something to go and do about it, which is every value this hands back
/// either way.
async fn resolve(
    state: &AppState,
    conversation: &store::Conversation,
) -> Result<std::result::Result<Target, TakenUp>> {
    // The field, whatever put it there, and read once. Empty is nothing to take
    // up at all, and the store keeps no row for an emptied field — see
    // [`store::set_target`].
    let Some(target) = conversation.target.as_deref().map(str::trim) else {
        return Ok(Err(TakenUp::NoTarget));
    };

    if target.is_empty() {
        return Ok(Err(TakenUp::NoTarget));
    }

    // And a target that is not a pull request is a branch, which is the whole of
    // the reading: origin is what says whether there is anything under the name,
    // and that is asked with the rest of git below.
    let Some(named) = crate::targets::pull_request_named(target) else {
        return Ok(Ok(Target::Branch(target.to_owned())));
    };

    // Off the runtime's threads: `gh` is a process, and running one blocks.
    let asked = tokio::task::spawn_blocking({
        let gh = state.github.as_author(conversation.repo.author.as_deref());
        let repo = conversation.repo.path.clone();

        move || crate::github::pull_request_numbered(&gh, &repo, named.number)
    })
    .await?;

    let found = match asked {
        Ok(found) => found,

        // `gh`'s own way of saying there is nothing under that number, and its
        // own way of saying it could not be asked at all. The first is the
        // human's number to correct and the second is their machine's to fix,
        // which is why they are told apart rather than both read as *no such
        // pull request*.
        Err(crate::github::Trouble::NoPullRequest) => {
            return Ok(Err(TakenUp::NoSuchPullRequest {
                number: named.number,
            }));
        }
        Err(trouble) => {
            tracing::debug!(
                conversation_id = conversation.id,
                number = named.number,
                why = trouble.why(),
                "a Review's pull request could not be read through the host gh",
            );

            return Ok(Err(TakenUp::GitHubRefused { why: trouble.why() }));
        }
    };

    // Which repository `gh` answered about, as its own answer says. Compared
    // case-insensitively, GitHub's owners and repositories being spelled
    // whichever way whoever typed the URL spelled them.
    if let Some(wanted) = named.repository
        && !crate::targets::repository_in(&found.url)
            .is_some_and(|answered| answered.eq_ignore_ascii_case(&wanted))
    {
        return Ok(Err(TakenUp::AnotherRepository { named: wanted }));
    }

    if !found.open {
        return Ok(Err(TakenUp::NoSuchPullRequest {
            number: found.number,
        }));
    }

    if found.fork {
        return Ok(Err(TakenUp::Fork));
    }

    Ok(Ok(Target::PullRequest(store::AdoptedPullRequest {
        number: found.number,
        title: found.title,
        url: found.url,
        head: found.head,
        base: found.base,
    })))
}

/// And which pull request GitHub has open on `branch`, where it has one.
///
/// [`resolve`]'s other half, over the other way a Review names its work. A
/// number names a pull request and this asks what a *branch* names — because to
/// the one-Conversation-per-piece-of-work rule they are the same question, and a
/// branch that went unasked would be the way round a refusal rather than a case
/// it did not cover: the `submitting` session a branch take-up sends is told by
/// its own skill that a pull request already on the branch is the job done, so it
/// would quietly make this Conversation the second wrap-up on somebody else's.
///
/// **`None` is a branch with nothing open on it**, which is the ordinary case and
/// the one the whole bare-branch ending is for: there is nothing to check against
/// the record, and nothing is owed but the pull request the take-up sends for.
/// One that is closed or merged reads the same way, and rightly — what a branch
/// like that is owed is a pull request of its own, which is what will be opened.
///
/// **A GitHub that cannot be asked refuses**, as it does over a number: it is not
/// GitHub saying the branch is free, and this Conversation is being set going
/// towards a `gh pr create` it would walk into the same wall with. The same
/// reading [`settled`] takes of a git that will not answer, one door along.
async fn opened_on(
    state: &AppState,
    conversation: &store::Conversation,
    branch: &str,
) -> Result<std::result::Result<Option<i64>, TakenUp>> {
    // Off the runtime's threads, as [`resolve`]'s own call is: `gh` is a process.
    let asked = tokio::task::spawn_blocking({
        let gh = state.github.as_author(conversation.repo.author.as_deref());
        let repo = conversation.repo.path.clone();
        let branch = branch.to_owned();

        move || crate::github::pull_request(&gh, &repo, &branch)
    })
    .await?;

    Ok(match asked {
        Ok(opened) => Ok(Some(opened.number)),
        Err(crate::github::Trouble::NoPullRequest) => Ok(None),
        Err(trouble) => {
            tracing::debug!(
                conversation_id = conversation.id,
                branch,
                why = trouble.why(),
                "a Review's branch could not be asked about through the host gh",
            );

            Err(TakenUp::GitHubRefused { why: trouble.why() })
        }
    })
}

/// What the branch being taken up is here, and what its tip comes to.
///
/// The rules the grilling settled, in one place because they are one question:
/// *what does this checkout hold, and what does it hold now*. Origin is the
/// authority throughout — what is being taken up lives on the remote, whether it
/// is a pull request's head or a branch somebody pushed and opened nothing on,
/// and this repository's copy of it is a copy.
///
/// **Which is what refuses a Target naming no branch**: a name origin has nothing
/// under is [`TakenUp::NoHeadBranch`], and that covers prose left in the field as
/// squarely as it covers a head branch deleted since the pull request was opened.
/// There is nowhere for a review to happen on a branch that is not on origin, so
/// there is nothing there to wrap up.
///
/// - **No local branch**: one is cut off origin's, by name rather than by
///   commit, so that git sets its upstream — see [`worktrees::add`].
/// - **A local branch behind origin's**: moved on to origin's tip and then
///   checked out where it stands. Safe because nothing has it checked out —
///   that is the question just above this one — and written as a compare-and-set
///   so that anything which touched it in between refuses the write.
/// - **Level with origin's**: checked out where it stands, nothing moved.
/// - **Ahead**: refused. Those commits are somebody's, nothing newer replaces
///   them, and the way on is pushing, which is theirs.
/// - **Gone its own way**: moved on to origin's tip where `moving` says the human
///   has agreed to give the local branch up, and refused where it does not. Each
///   of the two holds commits the other has not, so origin being the authority
///   makes the copy the one to go — and it can hold work written here and never
///   pushed, which is why it is asked about rather than moved. [`diverging`] is
///   what asks, before anything is closed; what reaches here unconfirmed is
///   divergence that stop never saw, and it is refused as it always was.
///
/// Of the four that a local branch can be, *checked out somewhere* is asked
/// first, because it holds whatever that branch stands at: git allows one
/// checkout per branch, so a branch somebody is standing on is not one to move
/// *or* to check out, and the refusal names where they are standing.
///
/// **Hands back what was given up, where something was.** The Timeline says what
/// went — see [`taken`] — and that is the whole of what [`Discarded`] is for.
fn settled(
    repo: &Path,
    head: &str,
    moving: Option<&Moving>,
) -> Result<(Holds, String, Option<Discarded>), TakenUp> {
    let upstream = format!("origin/{head}");

    let Some(origin) = worktrees::resolve(repo, &upstream) else {
        return Err(TakenUp::NoHeadBranch);
    };

    // Asked with the fail-safe reading, for the reason a grill start asks the
    // same question with it: a git that would not answer is not a git saying
    // the name is free, and cutting a second branch over somebody's would be
    // the one mistake here that pressing the button again cannot undo.
    if !worktrees::branch_taken(repo, head) {
        return Ok((
            Holds::Track {
                branch: head.to_owned(),
                upstream,
            },
            origin,
            None,
        ));
    }

    if let Some(at) = worktrees::checked_out_at(repo, head) {
        return Err(TakenUp::CheckedOutElsewhere {
            at: at.display().to_string(),
        });
    }

    let Some(local) = worktrees::resolve(repo, head) else {
        // A branch `for-each-ref` listed and `rev-parse` will not resolve is a
        // repository answering two ways about the same name. There is no commit
        // to compare and none to move on to origin's, so the only way past it is
        // the name going — which is the human's to say, and is said by a press
        // carrying no tip, there being none to name. See [`Moving::tip`].
        if !confirmed(moving, head, None) {
            return Err(TakenUp::BranchDiverged);
        }

        if !worktrees::delete_branch(repo, head) {
            tracing::error!(
                repo = %repo.display(),
                head,
                "deleting a local branch git lists and will not resolve failed, so nothing of \
                 that repository is being taken up",
            );

            return Err(TakenUp::BranchDiverged);
        }

        tracing::info!(
            repo = %repo.display(),
            head,
            "a local branch git listed and would not resolve was deleted with the human's \
             say-so, so the branch is being cut off origin's instead",
        );

        return Ok((
            Holds::Track {
                branch: head.to_owned(),
                upstream,
            },
            origin,
            Some(Discarded {
                tip: None,
                commits: None,
            }),
        ));
    };

    if local == origin {
        return Ok((standing(head, upstream), origin, None));
    }

    // And what the move about to happen means, which is the whole of what decides
    // whether it may happen at all. See [`Against`], which is the one reading of
    // this that [`diverging`] shares.
    let discarded = match against(repo, (&local, &upstream), (&origin, head)) {
        // Behind, so moving it on is the catching up it always was: nothing is
        // lost and nobody is asked.
        Against::Behind => None,

        // Ahead, and the way on is a push rather than anything Verkstead does.
        Against::Ahead => return Err(TakenUp::BranchAhead),

        // Gone its own way, or a git that would not say how the two stand — which
        // the human is asked about alike, and this press is the answer where it
        // carries one about this branch at this tip.
        stands => {
            if !confirmed(moving, head, Some(&local)) {
                return Err(TakenUp::BranchDiverged);
            }

            Some(Discarded {
                tip: Some(local.clone()),
                commits: (stands == Against::Diverged)
                    .then(|| worktrees::ahead_of(repo, &upstream, head))
                    .flatten(),
            })
        }
    };

    if !worktrees::move_onto(repo, head, &local, &origin) {
        tracing::error!(
            repo = %repo.display(),
            head,
            from = local,
            to = origin,
            "moving a pull request's head branch on to origin's failed",
        );

        // A write the compare-and-set refused is a branch that moved between the
        // reading and here, and the two callers answer that differently: catching
        // a branch up says git would not in its own words, and giving one up goes
        // back to being asked about, the tip the human agreed to no longer being
        // the one the branch stands at.
        return Err(match discarded {
            Some(_) => TakenUp::BranchDiverged,
            None => TakenUp::FastForwardFailed,
        });
    }

    // Written down the moment it happens rather than left to the Timeline, which
    // is only reached by a press that goes all the way through: a take-up refused
    // further along puts the branch back — see [`put_back`] — and the log is where
    // the two halves of that read against each other. It is in the branch's
    // reflog from here on either way, which is what makes it findable.
    if let Some(Discarded { tip: Some(tip), .. }) = &discarded {
        tracing::info!(
            repo = %repo.display(),
            head,
            discarded = tip,
            onto = origin,
            "a local branch that had gone its own way was given up with the human's say-so, so \
             it stands where origin's does — its own tip is in the branch's reflog",
        );
    }

    Ok((standing(head, upstream), origin, discarded))
}

/// Put a branch that was given up back where it stood, a take-up refused after
/// the move having asked for nothing.
///
/// [`take_up`]'s own rule, which this is what makes true of a give-up: *nothing
/// made before a refusal outlives it*. [`switch_all`]'s checkouts go back by
/// [`switch_back`] on exactly the same path, and for exactly the same reason —
/// the human agreed to all of it *for this take-up*, and a take-up that did not
/// happen is not a thing to have agreed to. Which matters more here than it does
/// for a switch: nothing below the move reaches [`taken`], so a give-up left
/// standing would be commits gone with no Timeline note ever saying so.
///
/// `from` is origin's tip, which is where the move left the branch, so this is
/// [`worktrees::move_onto`] run the other way and compare-and-set the same way:
/// a branch something else has touched since is left alone rather than written
/// over. Nothing is lost either way — the tip the move left is origin's own, and
/// the tip this writes is in the reflog twice over.
///
/// **A branch that had no tip cannot be put back**, and is the one thing here
/// that outlives a refusal: [`settled`] deleted a name git would not resolve,
/// there was no commit to record, and nothing can invent one. That the name
/// would go is what the stop said in so many words, so it is a thing to log
/// rather than a thing to mend. [`Discarded::tip`] is where the two part.
fn put_back(repo: &Path, head: &str, from: &str, discarded: &Discarded) {
    let Some(tip) = &discarded.tip else {
        tracing::warn!(
            repo = %repo.display(),
            head,
            "a take-up was refused after a local branch git would not resolve had been deleted \
             with the human's say-so, and there is no commit to put back — the branch stands \
             where origin's does, or is gone with the worktree that cut it",
        );

        return;
    };

    if worktrees::move_onto(repo, head, from, tip) {
        tracing::info!(
            repo = %repo.display(),
            head,
            back_to = tip,
            "a take-up was refused after the local branch had been given up, so the branch is \
             back where it stood and nothing was given up for it",
        );

        return;
    }

    tracing::error!(
        repo = %repo.display(),
        head,
        back_to = tip,
        from,
        "a take-up was refused after the local branch had been given up, and putting the branch \
         back failed — it stands where origin's does, and `git reflog` finds the tip it had",
    );
}

/// How a local branch stands against origin's copy of it, where both resolve and
/// the two are not the same commit.
///
/// One reading in one place because it is one question asked twice: [`diverging`]
/// asks it before anything is closed, to know whether there is something to stop
/// the press over, and [`settled`] asks it again when it is time to act. Read two
/// ways they would be a press stopped over one thing and refused over another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Against {
    /// Origin's tip holds the local branch's own in its history, so the local
    /// branch is older and nothing on it is its alone.
    Behind,

    /// The local branch holds origin's, so it is origin that is older: those
    /// commits are somebody's and nothing newer replaces them.
    Ahead,

    /// Each holds commits the other has not.
    Diverged,

    /// Git would not say. Read as divergence wherever anything turns on it, that
    /// being the reading which never takes a branch it should not — and told
    /// apart from it here for one reason: what can be *said* differs, a count of
    /// what would go not being one of the things to be had.
    Unsaid,
}

/// Which of the four `local` is, given origin's tip beside it.
///
/// Each side is asked as a commit against the other's name, which is how the
/// question has always been asked here: whether origin's tip has this branch's
/// own in its history is the whole of *behind*, and which of the other three a
/// no is comes from asking the same question the other way round.
fn against(repo: &Path, (local, upstream): (&str, &str), (origin, head): (&str, &str)) -> Against {
    match worktrees::merged(repo, local, upstream) {
        Some(true) => Against::Behind,
        Some(false) => match worktrees::merged(repo, origin, head) {
            Some(true) => Against::Ahead,
            Some(false) => Against::Diverged,
            None => Against::Unsaid,
        },
        None => Against::Unsaid,
    }
}

/// Whether the head branch's local copy has gone its own way, read before
/// anything is closed, switched or made.
///
/// [`settled`] asks the same question when it is time to act, and this asks it
/// early for one reason: giving a branch up is the human's to say, and a press
/// that stops to ask has to have changed nothing. Everything [`settled`] can say
/// is said after the Conversations standing on the branch have been closed — a
/// close is never undone — so divergence found there is divergence refused having
/// made way. See [`TakenUp::WouldMove`], which is this stop, and
/// [`TakenUp::BranchDiverged`], which is that refusal and is the backstop now.
///
/// **Read against origin as it stands this moment**, which is why the fetch moved
/// in front of it: a stop names the tip the human is agreeing to give up, and
/// naming one off remote-tracking refs a week old would be naming the wrong
/// commit.
///
/// `None` is every other reading — no local branch, level, behind, ahead, no
/// branch on origin at all — each of which is [`settled`]'s to answer as it
/// always was.
///
/// **And `None` for a press that says to go ahead with what it found**, which is
/// what `moving` is read for: this stop would otherwise ask the same question
/// over again for ever, a confirming press being one that reads exactly what the
/// press before it did. Answered against the branch *and* the tip — see
/// [`confirmed`] — so a branch that moved between the two presses is a stop all
/// over again, naming where it stands now rather than quietly giving up commits
/// the human never saw.
///
/// **And who is standing on the branch is asked only for what it decides**,
/// which is whether this press could go through at all. Whatever a checkout
/// holds, the branch holds the same commits, so a checkout `freeing` names — one
/// of the switches above, or the Worktree of a holder about to be closed — is no
/// reason to leave the divergence to [`settled`]: that is exactly the refusal
/// this exists to stop, since by then the close has happened and cannot be
/// undone.
///
/// One it does *not* name is the other way about. Git holds one checkout per
/// branch, so that branch is [`settled`]'s [`TakenUp::CheckedOutElsewhere`]
/// however the human answers, and a stop there would be asking them to give
/// commits up for a press that was always going to be refused. [`elsewhere`]
/// hands two such checkouts to [`settled`] on purpose — a branch that *is* the
/// default branch, and one another Conversation is standing on — and `None` here
/// is what lets that refusal arrive as it always did.
fn diverging(
    repo: &Path,
    head: &str,
    moving: Option<&Moving>,
    freeing: &[std::path::PathBuf],
) -> Option<TakenUp> {
    let upstream = format!("origin/{head}");
    let origin = worktrees::resolve(repo, &upstream)?;

    if !worktrees::branch_taken(repo, head) {
        return None;
    }

    // Asked in [`settled`]'s own order, and answered the other way: there it is
    // the refusal, here it is the one reading that means *not mine to ask about*.
    if let Some(at) = worktrees::checked_out_at(repo, head)
        && !freeing.iter().any(|freed| freed == &at)
    {
        return None;
    }

    let stop = |tip: Option<String>, commits| {
        (!confirmed(moving, head, tip.as_deref())).then(|| TakenUp::WouldMove {
            branch: head.to_owned(),
            tip,
            commits,
        })
    };

    // A name `for-each-ref` lists and `rev-parse` will not resolve: there is no
    // tip to name, so what the press is asking about is the name itself.
    let Some(local) = worktrees::resolve(repo, head) else {
        return stop(None, None);
    };

    if local == origin {
        return None;
    }

    match against(repo, (&local, &upstream), (&origin, head)) {
        Against::Behind | Against::Ahead => None,
        Against::Diverged => stop(Some(local), worktrees::ahead_of(repo, &upstream, head)),
        Against::Unsaid => stop(Some(local), None),
    }
}

/// Whether this press says to give the local branch up, as the stop that asked
/// named it.
///
/// Both halves of [`Moving`] matter. The branch, because a press carries whatever
/// each press before it was stopped over and a confirmation is an answer to one
/// question; and the tip, because of [`Confirming`]'s own doctrine — *what may be
/// lost rather than what will be*. A branch standing somewhere else by now is
/// holding something the human was never shown, so the press stops again naming
/// where it stands now. `None` against `None` is the branch git would not
/// resolve, where there is nothing to compare and the answer is about the name.
fn confirmed(moving: Option<&Moving>, head: &str, tip: Option<&str>) -> bool {
    moving.is_some_and(|moving| moving.branch == head && moving.tip.as_deref() == tip)
}

/// What a take-up gave up to put the branch where origin has it: the commit the
/// local branch stood at, and how many commits of its own went with it.
///
/// What [`settled`] hands back where it moved a branch that had gone its own way,
/// and what [`taken`] says on the Timeline. `None` from [`settled`] is every other
/// way it arrives at a branch — one cut off origin's, one level with it, one
/// merely behind — none of which gave anything up.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Discarded {
    /// Where it stood, which is what makes it findable afterwards: the move is a
    /// ref write, so this commit is in the branch's reflog. `None` where there
    /// was no tip to name — see [`Moving::tip`].
    tip: Option<String>,

    /// How many commits of its own went, or `None` where git would not say how
    /// the two stood.
    commits: Option<u32>,
}

/// The local head branch checked out where it stands, with origin's copy of it
/// to be pointed at.
///
/// Both ways [`settled`] arrives at a branch that was already here — level with
/// origin, and moved on to it — and the upstream rides along either way. What a
/// local branch was left tracking is whoever made it's business and is often
/// nothing at all, and the wrap-up sessions push with a bare `git push`: it is
/// the implementing session's `push -u` that gives an ordinary Conversation its
/// upstream, and a take-up never runs one of those.
fn standing(head: &str, upstream: String) -> Holds {
    Holds::Standing {
        branch: head.to_owned(),
        upstream,
    }
}

/// What a taken-up Conversation's Timeline is told: what was taken up, and what
/// the wrap-up is reading it against.
///
/// [`adopted`]'s job at the other door, and shorter for the reason the page is:
/// a pull request is pinned on this Timeline already, as its own card with its
/// number and its title on it, so what is worth saying here is the thing the
/// card cannot — that everything on the branch already is the work's own and the
/// record starts from here.
///
/// **A branch has no card**, so this is the whole of what the Timeline says about
/// it: the name, where the record starts, and that a pull request is being opened
/// against `named`. Which is the one thing about a branch that is not obvious from
/// the panel — the base picker's choice becomes the pull request's base at this
/// moment and never again.
///
/// **And the wrap-up that is about to run, where it is a narrowed one.** `narrowed`
/// is [`narrows_the_wrap_up`]'s answer about the Process, and a **Fix Merge
/// Issues** is the one it is true of: the review and the comments are settled as
/// this lands, so nothing will read the branch and nothing said on the pull
/// request will be answered. Which is worth a sentence precisely because it is an
/// absence — a wrap-up nothing reviews looks from the Timeline like one whose
/// review has not started yet, and the human picked the Process minutes ago.
/// Nothing is said for any other Process, there being nothing to say: the
/// ordinary wrap-up is what a taken-up Conversation has always run.
///
/// **And the stack, where the take-up walked one.** `stack` is
/// [`crate::stacks::record`]'s own account of the chain — what it is, from the
/// bottom, which of it belongs to another Conversation, and which of those were
/// closed to make way for this one — and it goes in
/// ahead of the narrowing for the reason it is said at all: the pull requests
/// above and below arrived on this record without anybody pressing anything, and
/// a wrap-up that quietly waits on two more than the human named is a wrap-up
/// they cannot read. Or its account of a chain it could not read, which is said
/// for the same reason turned around — a wrap-up over one pull request of a
/// stack nobody knows the size of is as unreadable as the other way. `None` is a
/// lone pull request, which is every take-up there was before there were stacks.
///
/// **And what this take-up closed to get here, where it closed something.**
/// `made_way` is the branch of the Conversation that had this pull request and had
/// finished with it, paired with the number of the pull request it had — see
/// [`making_way`] — and it is named by its branch for the
/// reason the stack note names a neighbour's holder by one: that is what a
/// Conversation is called once anybody has named one. The pull request that was
/// *named* and nothing else: the Conversations that were standing on the rest of
/// the chain are the stack note's to list, which is where the links they were
/// standing on are already written out. Worth saying because the
/// human pressed Start on this Conversation and a different one moved, and this
/// Timeline is the one they are looking at when it did. `None` is every take-up
/// over a pull request nobody had, which is most of them.
///
/// **And the human's own checkouts this take-up moved, where it moved any.**
/// `switched` is every checkout that was no Conversation's and stood on a branch
/// this start needed, each switched to `to`, the Repo's default branch — see
/// [`switch_all`]. Said here rather than at the close, because nothing switches
/// them back then and the close may come hours later, somewhere the human is not
/// looking: what is worth knowing is that it was done and the one command that
/// undoes it.
///
/// **And the local branch this take-up gave up, where it gave one up.**
/// `discarded` is [`settled`]'s account of a branch that had gone its own way and
/// was moved on to origin's with the human's say-so — the commit it stood at and
/// how many commits of its own went — and `None` is every take-up that moved
/// nothing, which is nearly all of them. Said for the reason the switch is said:
/// the human pressed one button and something of theirs moved, and the Timeline
/// is where they read what. With the one command that finds the commits again,
/// because the move is a ref write and nothing is gone: `git reflog <branch>`
/// still holds the tip.
///
/// **And it claims no more than the stop did.** Where git would not say how the
/// two stood, the stop said so in those words and the human decided off that, so
/// the note says it too rather than asserting a divergence nothing could tell —
/// and where there was no tip to name at all it says what was done about the
/// name instead. The honest reading is part of what the human is being told, and
/// a note that read differently from the stop it answers would be the one place
/// they could not check the two against each other.
fn taken(
    taking: &Target,
    named: &str,
    made_way: Option<(&str, i64)>,
    (switched, to): (&[CheckedOut], &str),
    discarded: Option<&Discarded>,
    narrowed: bool,
    stack: Option<String>,
) -> String {
    let taken = match taking {
        Target::PullRequest(held) => format!(
            "Pull request #{}, *{}*, was taken up for wrapping. The work carries on `{}` into \
             `{named}`, and this timeline starts at that branch's head.",
            held.number, held.title, held.head,
        ),
        Target::Branch(branch) => format!(
            "The branch `{branch}` was taken up for wrapping. It's on no pull request, so one is \
             being opened against `{named}` first, and this timeline starts at its head.",
        ),
    };

    // Named by its number where the Target was a branch, rather than as *this
    // pull request*. A branch take-up records none of its own, so the sentence
    // above has just said so — and it is still asked which one GitHub has open on
    // the branch, that being how a holder is found there at all, so the pull
    // request the holder gave up is one this note has not named yet. See
    // [`opened_on`].
    let taken = match made_way {
        Some((branch, number)) => {
            let which = match taking {
                Target::PullRequest(_) => "this pull request".to_owned(),
                Target::Branch(_) => format!("pull request #{number} on that branch"),
            };

            format!(
                "{taken} The conversation on `{branch}` had finished with {which}, so it was \
                 closed to make way. There's one open conversation per pull request, and a \
                 steer is the way back into it.",
            )
        }
        None => taken,
    };

    // Where each one went, which is the default branch itself or its tip with no
    // branch, that one being checked out already — see [`planned`].
    let moved = |one: &CheckedOut| {
        if one.detaching {
            format!("detached at `{to}`")
        } else {
            format!("switched to `{to}`")
        }
    };

    let taken = match switched {
        [] => taken,
        [one] => format!(
            "{taken} Your checkout at `{at}` was on `{branch}`, so it was {moved} to free the \
             branch. Once this conversation closes, `git switch {branch}` there takes it back.",
            at = one.at,
            branch = one.branch,
            moved = moved(one),
        ),
        several => {
            let which: Vec<String> = several
                .iter()
                .map(|one| {
                    format!(
                        "`{}` was on `{}` and was {}",
                        one.at,
                        one.branch,
                        moved(one)
                    )
                })
                .collect();

            format!(
                "{taken} Your checkouts were moved off the branches this needed: {which}. Once \
                 this conversation closes, `git switch <branch>` in each takes it back.",
                which = which.join("; "),
            )
        }
    };

    // What went, where something did, and the one command that finds it again.
    // Named by the branch rather than as *the branch*, because the sentence this
    // follows may have been about a pull request's head.
    let taken = match discarded {
        // Two readings rather than one with a clause swapped in, because what is
        // being *claimed* differs. A count is a branch known to have gone its own
        // way; no count is a git that would not say how the two stood, and saying
        // it had gone its own way there would assert the one thing that could not
        // be told — which is not what the stop said, and the human decided off
        // the stop. See [`TakenUp::WouldMove::commits`].
        Some(Discarded {
            tip: Some(tip),
            commits: Some(commits),
        }) => format!(
            "{taken} The local branch here had gone its own way, so it was moved on to \
             origin's. It stood at `{tip}` and held {held}. `git reflog {branch}` in the repo \
             finds what went.",
            branch = taking.head(),
            tip = short(tip),
            held = match commits {
                1 => "1 commit origin's hasn't".to_owned(),
                commits => format!("{commits} commits origin's hasn't"),
            },
        ),
        Some(Discarded {
            tip: Some(tip),
            commits: None,
        }) => format!(
            "{taken} Verkstead couldn't tell how the local branch here stood against origin's, \
             so it was moved on to origin's with your say-so. It stood at `{tip}`. `git reflog \
             {branch}` in the repo finds what went.",
            branch = taking.head(),
            tip = short(tip),
        ),
        Some(Discarded { tip: None, .. }) => format!(
            "{taken} Git listed a local branch `{branch}` and wouldn't resolve it, so it was \
             deleted and the branch was cut off origin's instead. Nothing can be said about \
             what it held.",
            branch = taking.head(),
        ),
        None => taken,
    };

    let taken = match stack {
        Some(stack) => format!("{taken} {stack}"),
        None => taken,
    };

    if !narrowed {
        return taken;
    }

    format!(
        "{taken} The wrap-up waits only on the checks and on the pull request merging. No \
         review is read, and nothing said on the pull request is answered."
    )
}

/// A commit as a human reads one: the first eight characters of it.
///
/// Long enough to be the one commit in any repository a Conversation is on, and
/// short enough to read on a phone, which is where the Timeline is read. The
/// whole of it is in the log beside this — see [`settled`] — and `git reflog` is
/// the route back either way, so nothing turns on the eight.
fn short(commit: &str) -> &str {
    let most = commit
        .char_indices()
        .nth(8)
        .map_or(commit.len(), |(at, _)| at);

    &commit[..most]
}

/// Stop a Conversation wherever it has got to: its session ended, its worktree
/// removed, its branch left where it is.
///
/// The session goes first and is waited on, because what follows it is the
/// removal of the directory it is working in: an agent still writing files into
/// a worktree git is taking away is the one way this could leave a mess neither
/// end knows about.
///
/// The worktree then goes before the record does, for the reason the branch is
/// made before one: what is recorded is what happened. A Conversation that said
/// it had stopped while its directory was still on disk would be one nothing
/// would ever come back and remove.
///
/// **Every companion's worktree goes the same way, and every companion's branch
/// stays.** A companion is somewhere a Conversation was given to work and the
/// Conversation has stopped, so the directory is given back; what a read-write
/// companion committed is on its branch, which is a name and a commit and may
/// hold work worth reading.
///
/// But a worktree that will not go does not hold the close up — a companion's no
/// more than the Conversation's own. Git refuses to remove a directory it no
/// longer reads as a worktree — one hollowed out, one whose `.git` file has gone,
/// one whose repository has moved out from under it — and that is precisely the
/// state a human is trying to get out of when they press Close. Refusing them
/// would leave a Conversation nothing can ever end, which is worse than the
/// directory it was protecting. So the removal is attempted, a failure is logged
/// with the path in it, and the close is recorded regardless.
///
/// **And then the sweep this ends with takes the directory anyway.** What git's
/// polite removal could not have is exactly what [`worktrees::sweep`] is for:
/// nothing under the Data Directory outlives the record that named it, so a
/// directory the log has just been written about is one the close reclaims
/// before it returns, along with whatever earlier closes and crashes left
/// behind.
///
/// And what it was still drawing the human with goes last of all — the questions
/// it left open, in [`asked`], and the news mark it was carrying, in [`read`].
/// The record says Closed by then, which is the order the rest of this is in:
/// what has happened is written down, and then whatever outlived it is shut.
///
/// A steer somebody had started and not decided is shut the same way and for
/// the same reason — a form asking where the work goes next is about work that
/// is over — but it goes inside [`store::close_conversation`] rather than
/// after it: the row is the record's, and the close is the act that decides it.
///
/// **And the open pages are told**, which they were not: the row that closes and
/// archives announced the list and this one announced nothing, so a second
/// device went on drawing an open Conversation until something else happened to
/// send a Nudge. One [`Nudge::Conversation`], which is both things that moved —
/// the Conversation and its sidebar row — and it is the read the browser that
/// pressed is waiting on as well: a close is drawn there at the press and held
/// until a read of the server has landed since.
///
/// **The Conversation is read through [`store::closable`] rather than the whole
/// of it**, which is a decision about what this may be stopped by rather than
/// about how much is fetched. The full read parses the state word, the
/// direction and each companion's mode, and a stored word this Verkstead does
/// not know refuses all three — so a Conversation whose record has gone strange
/// used to be one nothing could ever end, which is the opposite of what Close
/// is for. This read parses nothing: it wants a repository path and a worktree
/// path per checkout, and the only thing it can be refused for is a
/// Conversation that is not there.
///
/// **On a task of its own, which this still waits for.** Everything below takes
/// seconds — a session to end and the task it was on to finish, a worktree per
/// repository to give back, a directory to sweep — and the browser now draws
/// the close at the press rather than watching a disabled row for the whole of
/// it (see the viewer's `eager.ts`). So the page has stopped saying *not yet*,
/// and a human who presses Close and archive because they are finished with
/// something and then closes the tab is doing what the page invites. A
/// connection going away drops the request, and a request is what a handler's
/// future is polled by: run here it would be dropped part-way through, and the
/// worktrees are given back *before* the record is written — so a close
/// cancelled between the two leaves a Conversation whose checkouts have gone
/// and whose record still says it is open, which is nowhere to work and what
/// Resume then refuses with `NowhereToWork`. Nothing cancels a task, so what
/// the human was told had happened happens.
///
/// It is not a fast answer: the outcome is still this close's own and still
/// waited for, so a browser that stayed hears exactly what it heard before.
/// What changes is only that a browser which left has stopped being the thing
/// the work depends on.
pub(crate) async fn close(state: &AppState, id: i64) -> Result<ConversationClosed> {
    let running = state.clone();

    tokio::spawn(async move { ending(&running, id).await }).await?
}

/// The close itself, as the task above runs it.
async fn ending(state: &AppState, id: i64) -> Result<ConversationClosed> {
    let pool = &state.pool;

    let Some(conversation) = store::closable(pool, id).await? else {
        return Ok(ConversationClosed::NoSuchConversation);
    };

    state.sessions.end(id).await;

    // And the Conversation's own terminals beside it, for the same reason and in
    // the same place: a human's shell standing in the Worktree git is about to
    // take away is the session's mess by the other hand. Each is hung up and
    // then killed where it lingers, and this waits for the last of them — see
    // [`crate::terminals`].
    state.terminals.end_every(id).await;

    if let Some(path) = conversation.worktree.clone() {
        let repo = conversation.repo.clone();
        let left = path.clone();

        let removed = tokio::task::spawn_blocking(move || worktrees::remove(&repo, &path)).await?;

        if !removed {
            tracing::warn!(
                conversation_id = id,
                worktree = %left.display(),
                "a Conversation's worktree could not be removed, so it was closed around it"
            );
        }
    }

    for companion in conversation.companions.clone() {
        let Some(path) = companion.worktree else {
            continue;
        };

        let repo = companion.repo.clone();
        let left = path.clone();

        let removed = tokio::task::spawn_blocking(move || worktrees::remove(&repo, &path)).await?;

        if !removed {
            tracing::warn!(
                conversation_id = id,
                repo = companion.name,
                worktree = %left.display(),
                "a companion repo's worktree could not be removed, so it was closed around it"
            );
        }
    }

    // And the directory beside it, with whatever the sessions put there. It is
    // given back for the reason the worktree is: it is somewhere a Conversation
    // was given to work, and the Conversation has stopped. Whatever it held that
    // was worth keeping is on the Timeline already.
    let handoffs = Handoffs::under(&state.data_dir);
    tokio::task::spawn_blocking(move || handoffs.remove(id)).await?;

    // And the boundary those sessions ran behind, on the platform where a
    // boundary is an identity and what it has been granted rather than a
    // wrapper around a process: every access-control entry written for this
    // Conversation on the human's own directories. Here rather than a step
    // later because it goes with the Worktree — the reach it granted is a reach
    // into directories that have just been given back. Nothing at all on the
    // two platforms with a wrapper. See [`crate::boundaries`].
    boundaries::closing(state, id).await;

    let closing = store::close_conversation(pool, id).await?;

    if closing == store::Closing::Closed {
        asked(state, id).await;
        read(state, id).await;

        // A place has come free, and what reads the roadmaps for a stage that
        // waited for one is the look — woken by this driver letting go rather
        // than called from here. See [`crate::places`], which is where every
        // way a place comes free comes to.
        //
        // And what closing it leaves with nothing to start it: a roadmap whose
        // waiting stages a look would have started from this Conversation, and
        // now never will. A task of its own, because it waits on whatever start
        // is under way — see [`crate::continuing::closed`].
        tokio::spawn(crate::continuing::closed(state.clone(), id));
    }

    // And then the backstop under all of it: every directory under the worktrees
    // directory that no Conversation names any more. The targeted removals above
    // are still what ordinarily gives this Conversation its checkouts back —
    // this is what reclaims the ones git refused, which are exactly the ones the
    // warnings above have just been written about, along with whatever earlier
    // closes and crashes left behind. See [`worktrees::sweep`].
    //
    // After the record rather than before it: the rows this close deletes are
    // what makes its own directories orphans, and a sweep that ran first would
    // read them as live and leave them.
    worktrees::sweep(state).await;

    // And the open pages hear that it happened. Only where this close is what
    // did it: a Conversation that was already closed has not moved, and a
    // Conversation that is not there never was.
    //
    // One Nudge for the two things that moved, because [`Nudge::Conversation`]
    // is both — the Conversation everywhere it is drawn, its sidebar row
    // included. Which is what the browser that pressed needs as much as the
    // other devices: a close is drawn there the moment it is pressed and let go
    // of when the read behind it agrees, and this is what makes the pressing
    // tab's own read arrive rather than waiting on a session relay happening to
    // end. The row that puts the Conversation away announces the list on top of
    // this, that being a different fact about a different thing.
    if closing == store::Closing::Closed {
        state
            .nudges
            .announce(Nudge::Conversation { conversation: id });
    }

    Ok(match closing {
        store::Closing::Closed => ConversationClosed::Closed,
        store::Closing::AlreadyClosed => ConversationClosed::AlreadyClosed,
        store::Closing::NoSuchConversation => ConversationClosed::NoSuchConversation,
    })
}

/// Lock whatever the Conversation was still asking, now that it has closed.
///
/// Closing takes away every session there will ever be, so an open Set is a
/// question with no reader and no reader coming: what the human wrote into one
/// would go nowhere, and the marks over it would go on saying somebody was
/// waiting. Locking unanswered is what that Set has always meant — see
/// [`crate::sets::lock`], which a relaunched grilling reaches for over the same
/// facts.
///
/// **Every open Set, Deferred Asks included**, which is the wider of the two
/// readings [`crate::sets::Open`] holds. A relaunch leaves a Deferred Ask
/// standing because the session after it will fold the answer in; here there is
/// no session after it, so the question is over with the Conversation.
///
/// The stop the Conversation carries is left exactly as it was. That is history
/// rather than something outstanding, and what stops it reading as *waiting on
/// you* is the Closed state itself — see [`crate::ui`], where the header's mark
/// is decided, and the sidebar's own `waiting` in the store.
///
/// Nothing is refused for, and nothing is read back: a Conversation is closed
/// whether or not the questions it left could be shut.
async fn asked(state: &AppState, id: i64) {
    let timeline = match store::timeline(&state.pool, id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what a closed Conversation was asking failed");
            return;
        }
    };

    crate::sets::lock(
        state,
        id,
        &crate::sets::open(&timeline, crate::sets::Open::Either),
        "the Conversation that asked it is closed",
    )
    .await;
}

/// Take away the news mark, now that the Conversation has closed.
///
/// The other half of what [`asked`] does, over the other thing a closed
/// Conversation could still be drawing the human with. The mark means *there is
/// news here to read*, and closing is them saying the work is over wherever it
/// had got to — so there is nothing left to go and read, and a disc on the
/// Conversation they have just put away is the one that teaches them to stop
/// reading the discs.
///
/// Which is what the sidebar's own `waiting` says of a closed row already — see
/// the store's `conversations` — and the mark beside it is the same disc drawn
/// for the other reason, so the two say it together or the row goes on glowing
/// over nothing.
///
/// Cleared rather than hidden. The row is the whole of the mark, and a
/// Conversation steered back into life is not one the human has news about: what
/// they missed was the wrap-up they closed it in front of.
///
/// Nothing is refused for, and no Nudge is sent: the close announces the list
/// has moved on its own account, and every open page reads the row again on the
/// strength of that.
async fn read(state: &AppState, id: i64) {
    if let Err(error) = store::see_conversation(&state.pool, id).await {
        tracing::error!(error = ?error, conversation_id = id, "clearing the news mark on a closed Conversation failed");
    }
}

/// Why these Pairings are not something to run the work under, or `None`
/// where they are.
///
/// The same rule [`crate::profiles::ready_to_grill`] answers for the pane, said
/// the other way round: that one says whether to offer the button, this one says
/// what was wrong when it was pressed. Each is named separately, because
/// choosing a Pairing and mending a broken Profile are different jobs.
///
/// A Profile chosen with no model beside it is unpaired and reads here as
/// nothing chosen, which is what it is: the pick to make again is the whole
/// Pairing, Profile and model together.
///
/// The rule rather than either button's answer, because both buttons ask it:
/// starting the work and adopting a stage each want every role settled before
/// they will do anything, and each says so in its own words — see
/// [`Unready::grilling`] and [`Unready::adopting`].
fn unready(
    grilling: Option<&PairingView>,
    implementation: Option<&PairingView>,
    review: &PickedView,
) -> Option<Unready> {
    // An account or nothing, this role having no row to be picked away with:
    // a Pairing is what answers it, and anything else is a picker to go back to.
    let Some(grilling) = grilling.filter(|pairing| pairing.model.is_some()) else {
        return Some(Unready::NoGrillingProfile);
    };

    let Some(implementation) = implementation.filter(|pairing| pairing.model.is_some()) else {
        return Some(Unready::NoImplementationProfile);
    };

    let review = match review {
        PickedView::Skipped => None,
        PickedView::Under(pairing) if pairing.model.is_some() => Some(pairing),
        _ => return Some(Unready::NoReviewProfile),
    };

    [Some(grilling), Some(implementation), review]
        .into_iter()
        .flatten()
        .find_map(|pairing| trouble(&pairing.profile))
        .map(Unready::ProfileBroken)
}

/// Every Profile a Conversation has chosen for a role, for a press to ask
/// about before it reads them — see [`crate::logins::asked`].
fn chosen(conversation: &store::Conversation) -> impl Iterator<Item = &store::Profile> {
    let review = match &conversation.review_pairing {
        store::Picked::Under(pairing) => Some(pairing),
        store::Picked::Nothing | store::Picked::Skipped => None,
    };

    [
        conversation.grilling_pairing.as_ref(),
        conversation.implementation_pairing.as_ref(),
        review,
    ]
    .into_iter()
    .flatten()
    .map(|pairing| &pairing.profile)
}

/// What is wrong with one chosen Profile, in the three facts the row's own
/// sentence about it is composed out of — or nothing, where it is a row to run
/// under.
///
/// **The same sentence, said at the press.** Every one of the readings is drawn
/// on the Profile's row before anybody presses anything, and a refusal that
/// said only *a chosen profile is broken* would be a second, vaguer account of
/// it — so what goes back is what the row carries, and the viewer composes the
/// one sentence for both.
///
/// No device is named: the row names none, a Profile having no home to mark.
fn trouble(profile: &ProfileEntry) -> Option<ProfileTrouble> {
    Some(ProfileTrouble {
        broken: profile.broken?,
        agent_type: profile.account.agent_type(),
    })
}

/// What is wrong with a Conversation's pair of Profiles, before it is put in
/// the words of whichever press asked.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Unready {
    NoGrillingProfile,
    NoImplementationProfile,
    NoReviewProfile,
    ProfileBroken(ProfileTrouble),
}

impl Unready {
    /// Said to the press that starts a grilling.
    fn grilling(self) -> GrillingStarted {
        match self {
            Unready::NoGrillingProfile => GrillingStarted::NoGrillingProfile,
            Unready::NoImplementationProfile => GrillingStarted::NoImplementationProfile,
            Unready::NoReviewProfile => GrillingStarted::NoReviewProfile,
            Unready::ProfileBroken(trouble) => GrillingStarted::ProfileBroken(trouble),
        }
    }

    /// And to the press that adopts a stage.
    fn adopting(self) -> Adopted {
        match self {
            Unready::NoGrillingProfile => Adopted::NoGrillingProfile,
            Unready::NoImplementationProfile => Adopted::NoImplementationProfile,
            Unready::NoReviewProfile => Adopted::NoReviewProfile,
            Unready::ProfileBroken(trouble) => Adopted::ProfileBroken(trouble),
        }
    }

    /// And to the press that takes a pull request up, which has no word for a
    /// grilling because it never asks about one — see [`unready_to_wrap`] and
    /// [`unready_to_investigate`], the two readings that make one of these for
    /// it, neither of which looks at a grilling.
    fn taking_up(self) -> TakenUp {
        match self {
            Unready::NoImplementationProfile | Unready::NoGrillingProfile => {
                TakenUp::NoImplementationProfile
            }
            Unready::NoReviewProfile => TakenUp::NoReviewProfile,
            Unready::ProfileBroken(trouble) => TakenUp::ProfileBroken(trouble),
        }
    }
}

/// What is wrong with the two Profiles a wrap-up runs under, or nothing at all.
///
/// [`unready`]'s reading with the grilling taken out of it, which is the whole
/// of the difference between a take-up and every other press: the work on a pull
/// request is built, there is no round for a grilling to open, and the picker is
/// drawn nowhere for one to have been chosen on. What is left is the Profile the
/// fixes run under and the Profile the review reads under, judged exactly as
/// they are beside a grilling.
fn unready_to_wrap(implementation: Option<&PairingView>, review: &PickedView) -> Option<Unready> {
    let Some(implementation) = implementation.filter(|pairing| pairing.model.is_some()) else {
        return Some(Unready::NoImplementationProfile);
    };

    let review = match review {
        PickedView::Skipped => None,
        PickedView::Under(pairing) if pairing.model.is_some() => Some(pairing),
        _ => return Some(Unready::NoReviewProfile),
    };

    [Some(implementation), review]
        .into_iter()
        .flatten()
        .find_map(|pairing| trouble(&pairing.profile))
        .map(Unready::ProfileBroken)
}

/// And what is wrong with the one Profile an investigation runs under, or
/// nothing at all.
///
/// [`unready_to_wrap`]'s reading with the review taken out of it as well, which
/// is the whole of an **Investigate**: nothing is built, so there is nothing to
/// review, and the composer draws the one **Agent** dropdown over the
/// Implementation picker and nothing else. What is left is the Profile the
/// session runs under, judged exactly as it is beside a grilling.
///
/// **And the whole of a Fix Merge Issues too**, which is why a take-up asks it —
/// see [`take_up`]. That Process is a wrap-up whose review is settled before it
/// looks, so no session ever reads the branch under a Review Pairing and there
/// is no picker drawn for one: the same one role, judged the same way.
fn unready_to_investigate(implementation: Option<&PairingView>) -> Option<Unready> {
    let Some(implementation) = implementation.filter(|pairing| pairing.model.is_some()) else {
        return Some(Unready::NoImplementationProfile);
    };

    trouble(&implementation.profile).map(Unready::ProfileBroken)
}

/// The Brief the round a Conversation is in started from.
///
/// The *last* Brief rather than the first, and searched for rather than taken
/// from either end: a Conversation gets one Brief per round — a steered one
/// adds a second rather than editing the first — and the round about to be
/// grilled is the one at the bottom of the Timeline.
///
/// Asked by the two ways into a grilling, so that both are refused on an empty
/// one: [`start_grilling`] above, and the `steering` module's own refusals for
/// a steer that opens a round without writing a brief for it.
pub(crate) async fn brief(pool: &SqlitePool, id: i64) -> Result<String> {
    Ok(store::timeline(pool, id)
        .await?
        .into_iter()
        .rev()
        .find_map(|event| match event.event {
            store::Event::Brief(markdown) => Some(markdown),
            _ => None,
        })
        .unwrap_or_default())
}

/// The two documents a session that builds the work is primed with: the Brief,
/// and the handoff where a grilling wrote one.
///
/// One name and one read of the Timeline for the pair, because they are always
/// wanted together — an inline session, a breakdown and every task session take
/// exactly these two.
///
/// Both are the *last* of their kind rather than the first, and for one reason:
/// a Conversation gets a Brief and a handoff per round — a steered one adds a
/// second Brief rather than editing the first — and what a session about to build
/// is primed with is the round it is building.
pub(crate) async fn documents(pool: &SqlitePool, id: i64) -> Result<(String, Option<String>)> {
    let timeline = store::timeline(pool, id).await?;

    let brief = timeline
        .iter()
        .rev()
        .find_map(|event| match &event.event {
            store::Event::Brief(markdown) => Some(markdown.clone()),
            _ => None,
        })
        .unwrap_or_default();

    let handoff = timeline.iter().rev().find_map(|event| match &event.event {
        store::Event::Handoff(markdown) => Some(markdown.clone()),
        _ => None,
    });

    Ok((brief, handoff))
}

/// A Conversation's worktree as the viewer receives it: where it is, and whether
/// it is still there.
///
/// The look at the filesystem happens here rather than in the store, because
/// whether a directory exists is not something a database knows — and it is
/// worth knowing: a worktree deleted by hand should read as a Conversation with
/// a problem rather than as an obscure failure from whatever next works in it.
pub(crate) async fn worktree(path: Option<PathBuf>) -> Result<Option<Worktree>> {
    let Some(path) = path else {
        return Ok(None);
    };

    let missing = tokio::task::spawn_blocking({
        let path = path.clone();
        move || !path.is_dir()
    })
    .await?;

    Ok(Some(Worktree {
        // Stored as UTF-8 in the first place — a path that is not cannot be
        // recorded — so nothing is lost putting it back on the wire.
        path: path.to_string_lossy().into_owned(),
        missing,
    }))
}

/// Whether everything needed before the work starts is settled, as the pane
/// reads it: the roles the Process uses, a Brief with something in it, and a
/// target where the Process takes one.
///
/// Answered against what the endpoint has already read rather than by loading
/// the Conversation again — and it deliberately says nothing about the branch or
/// the base commit, which are decided against git when the button is pressed.
///
/// **The same reading the press takes**, one Process at a time: a **Tinker** is
/// never interviewed, so the Grilling picker is drawn for it nowhere and the
/// button waits on the two roles a wrap-up waits on; a **Review** is the wrap-up
/// itself and waits on exactly those two, and on something in the Target field
/// besides; an **Investigate** is run under the Implementation role alone, so it
/// waits on that one; and a **Fix Merge Issues** waits on that one role and on
/// the Target field, being a wrap-up nothing reviews. The press asks exactly this
/// again when it is pressed — see [`start_grilling`] and [`take_up`], where the
/// readings stand beside their refusals.
///
/// **A target and not a *good* target.** Whether what is in the field is a pull
/// request GitHub has, or a branch origin has, is decided at the press, where
/// there is somewhere to ask; an empty field is the one thing a page can see for
/// itself, and it is the one thing this waits on.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ready_to_grill(
    state: store::Lifecycle,
    process: &store::Process,
    grilling: Option<&PairingView>,
    implementation: Option<&PairingView>,
    review: &PickedView,
    brief: &str,
    target: Option<&str>,
    targeted: bool,
) -> bool {
    let roles = match process {
        store::Process::Review | store::Process::Tinker => {
            crate::profiles::ready_to_wrap(implementation, review)
        }
        // A plugin's Process runs its sessions as the implementation for now:
        // its roles go behind the Agent control with the stage's sixth task.
        store::Process::Investigate
        | store::Process::FixMergeIssues
        | store::Process::Provided { .. } => crate::profiles::ready_to_investigate(implementation),
        _ => crate::profiles::ready_to_grill(grilling, implementation, review),
    };

    let pointed = !targeted || target.is_some_and(|target| !target.trim().is_empty());

    state == store::Lifecycle::Draft && !brief.trim().is_empty() && roles && pointed
}

/// Which Processes are pointed at work that is already somewhere else, and so
/// take a **Target**.
///
/// The server's half of a fact the viewer keeps too — `TARGETED` in
/// `processes.ts`, beside the role table — for the reason the landed list is
/// kept in both: one says what the record waits on, the other says what the
/// panel draws, and a stage that gives a Process a target adds to both.
///
/// **Read off the Process's manifest**, its `target` (ADR-0030, *Process*):
/// Review and Fix Merge Issues say so, each being a wrap-up over a pull request
/// or a branch somebody built without Verkstead, and the field is where it is
/// named. Develop's manifest writes no `target`, so it takes none.
///
/// Which is the question the take-up asks of a press as well — see [`take_up`],
/// whose door this is: *is this Process pointed at work that is already
/// somewhere else* rather than *is this a Review*.
pub(crate) fn takes_a_target(state: &AppState, process: &store::Process) -> bool {
    crate::processes::takes_a_target(state, process)
}

/// And which of them wrap up narrowed to what GitHub refuses a merge for: the
/// review and the comments settled as the Conversation lands, so the wrap-up
/// waits on **Mergeable** and the checks alone.
///
/// **Fix Merge Issues**, and nothing else — and said by its manifest's
/// wrapping state alone, whose options turn the Wrap-up's review and comments
/// off: see [`crate::processes::narrows_the_wrap_up`]. Every other Process
/// reads the branch and answers what is said on the pull request; this one is
/// pointed at a pull request that has been reviewed and talked about already,
/// and what is left of wrapping it up is the two things GitHub itself refuses a
/// merge for.
///
/// Asked in three places and by each of them for itself, which is the pattern the
/// rest of the wrap-up follows: the take-up writes both settles as it enters — see
/// [`take_up`] — and the review watcher and the comments watcher each read this a
/// moment later and write their own back, see [`crate::review`] and
/// [`crate::comments`].
///
/// Settling at the door alone would not hold, because a door is not the only way
/// a settle goes: a steer into Wrapping takes the review's with it, a steer into
/// Grilling forgets every settle the round made, a comment landing unsettles the
/// comments, and a companion's pull request recorded mid-wrap-up is a repository
/// the door had nothing to say about. Read this way every door into Wrapping
/// behaves alike, with no bookkeeping per door — and a wrap-up that lost a settle
/// by some road nobody thought of gets it back on the next poll rather than
/// waiting for ever on it.
pub(crate) fn narrows_the_wrap_up(state: &AppState, process: &store::Process) -> bool {
    crate::processes::narrows_the_wrap_up(state, process)
}

/// And which of them are pointed at a link of a chain rather than at one pull
/// request: the **stack** walked on GitHub where the pull request is recorded,
/// and every one of it recorded beside it.
///
/// **Fix Merge Issues**, and nothing else — the same one Process, asked as its
/// own question because it is its own fact. What this one is about is what the
/// wrap-up is *over*: a conflict low in a stack moves every branch above it, so
/// a Conversation pointed at any link of one is a Conversation over all of them.
/// Every other Process is pointed at work Verkstead built, on the one branch it
/// cut, and there is no chain around it to find.
///
/// Asked at both doors a pull request is recorded through, for the reason the
/// narrowing is asked at each of its own: a take-up over a pull request walks at
/// the press, and a take-up over a bare branch has nothing to walk from until
/// its `submitting` session has opened one — see [`crate::stacks`].
pub(crate) fn walks_the_stack(process: &store::Process) -> bool {
    matches!(process, store::Process::FixMergeIssues)
}

/// Whether git would take this as a branch name.
///
/// Asked as the full ref the branch would become rather than through
/// `--branch`: that form is judged by the rules alone, with no repository to
/// judge it in and nothing resolved on the way — `--branch` would read `@{-1}`
/// as whichever branch was checked out where the server happens to be running,
/// and hand back a name nobody typed.
///
/// The leading dash is the one rule added here, because it is not one of git's:
/// `refs/heads/-x` is a perfectly well-formed ref, and a branch called `-x` is
/// one every git command line would read as an option.
///
/// The directory is the server's own and means nothing — this asks about the
/// spelling of a name, and there is no repository involved in the answer.
fn is_branch_name(branch: &str) -> bool {
    !branch.is_empty()
        && !branch.starts_with('-')
        && git(
            Path::new("."),
            &["check-ref-format", &format!("refs/heads/{branch}")],
        )
        .is_some()
}

/// Colours, weather and temper — words that pair with anything below and carry
/// no meaning about the work, so a name that is left as it is never says
/// something untrue about the branch.
const QUALITIES: [&str; 32] = [
    "amber", "ashen", "autumn", "brisk", "cobalt", "copper", "crisp", "dusky", "eager", "ember",
    "flint", "frosted", "gilded", "hushed", "indigo", "ivory", "lucid", "mellow", "misty",
    "nimble", "ochre", "opal", "quiet", "rustic", "sable", "scarlet", "slate", "sunlit", "teal",
    "umber", "verdant", "wistful",
];

/// Birds, weather and landscape, for the same reason.
const THINGS: [&str; 32] = [
    "anchor", "beacon", "bramble", "cedar", "cinder", "coppice", "curlew", "delta", "eddy",
    "fathom", "gable", "harbour", "heron", "kestrel", "lantern", "meadow", "orchard", "otter",
    "pennant", "quarry", "ridge", "rookery", "sable", "shale", "sparrow", "thicket", "thistle",
    "tundra", "vale", "willow", "wren", "zephyr",
];

/// How many names the two lists spell between them, which is how far
/// [`free_branch_name`] walks before it gives up on a plain pair.
const PAIRS: u64 = QUALITIES.len() as u64 * THINGS.len() as u64;

/// The pair of words at `nth`, counted through every combination the two lists
/// hold and wrapping round at the end of them.
///
/// One number rather than two, so that a walk from anywhere reaches all of them:
/// the qualities turn over first and the things once per lap, and `PAIRS` steps
/// from any starting point is every name there is.
fn pair(nth: u64) -> String {
    let quality = QUALITIES[(nth % QUALITIES.len() as u64) as usize];
    let thing = THINGS[((nth / QUALITIES.len() as u64) % THINGS.len() as u64) as usize];

    format!("{quality}-{thing}")
}

/// A branch name to start a Conversation under, until the human names it
/// themselves.
///
/// Two words rather than a hash: it is a branch name, so it is going to be typed
/// and read aloud, and the whole point of prefilling one is that the human need
/// not stop and think of anything before they start writing the brief.
///
/// Nothing is asked of any repository here. A Draft's branch is a prefill that
/// is drawn nowhere and cut nowhere, so the moment the name has to be free is
/// the moment the branch is made, and that moment is [`free_branch_name`]'s.
fn branch_name() -> String {
    // A generator that could not answer is not a reason to refuse to start a
    // Conversation: the name is a prefill the human is free to replace, so an
    // unlucky machine gets the first pair rather than an error.
    pair(getrandom::u64().unwrap_or(0))
}

/// Every repository a Conversation's own branch name is about to be cut in: its
/// Repo, and each companion mirroring that name.
///
/// A companion with a name of its own is not one of them — that name is the
/// human's and does not move with this one, so a repository holding it is a
/// refusal about that companion rather than a reason to pick another name here.
pub(crate) fn cut_in(repo: &Path, companions: &[store::Companion]) -> Vec<PathBuf> {
    std::iter::once(repo.to_path_buf())
        .chain(
            companions
                .iter()
                .filter(|companion| companion.mirrors())
                .map(|companion| companion.repo.path.clone()),
        )
        .collect()
}

/// The name to cut a Conversation's branch under, where the name it is carrying
/// is one Verkstead invented.
///
/// `branch` itself wherever nothing in `repos` answers to it, which is almost
/// always, and another invented name where something does — see
/// [`free_branch_name`]. What each repository answers to is read once and whole:
/// its own branches and its remotes' both — see [`worktrees::cut_names`].
///
/// Both starts that cut a branch on an invented name come through here, and only
/// those: a name the human typed is refused on a repository that already has it
/// rather than picked around, that name being theirs and chosen.
pub(crate) fn name_to_cut(id: i64, branch: String, repos: &[PathBuf]) -> String {
    let taken: std::collections::HashSet<String> = repos
        .iter()
        .flat_map(|repo| worktrees::cut_names(repo))
        .collect();

    match taken.contains(&branch) {
        false => branch,
        true => free_branch_name(id, |name| !taken.contains(name)),
    }
}
/// A name for the branch a start is about to cut, where the one the Conversation
/// has been carrying is taken.
///
/// `free` is asked of every candidate, and it answers for every repository the
/// name is about to be cut in — the Conversation's own and each companion
/// mirroring it. A name free in one of them and taken in another is not a name
/// this start can use.
///
/// Every pair is tried, from a random one round to itself, so this reaches the
/// end empty-handed only where those repositories hold all thousand of them
/// between them. What stands behind that is the Conversation's id, which nothing
/// outside this Conversation collides with — and then a count, for the reason
/// [`worktrees::unclaimed_path`] carries one.
fn free_branch_name(id: i64, free: impl Fn(&str) -> bool) -> String {
    let picked = getrandom::u64().unwrap_or(0);

    let paired = (0..PAIRS)
        .map(|nth| pair(picked.wrapping_add(nth)))
        .find(|name| free(name));

    if let Some(name) = paired {
        return name;
    }

    let stem = pair(picked);

    std::iter::once(format!("{stem}-{id}"))
        .chain((2..).map(|nth| format!("{stem}-{id}-{nth}")))
        .find(|name| free(name))
        .expect("the count is unbounded, so some name is free")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A prefilled name has to be one git would take, or the human is handed a
    /// branch that cannot be created and no reason why.
    #[test]
    fn every_prefilled_branch_name_is_one_git_would_take() {
        for _ in 0..64 {
            let name = branch_name();
            assert!(is_branch_name(&name), "git refused {name:?}");
        }
    }

    #[test]
    fn a_prefilled_name_is_two_words_a_human_can_say() {
        let name = branch_name();
        let (quality, thing) = name.split_once('-').expect("two words and a hyphen");

        assert!(!quality.is_empty() && !thing.is_empty());
        assert!(name.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }

    /// The property the whole of this turns on: the pairs are names, not
    /// samples of one. A word repeated in a list would quietly shrink the space
    /// a start picks from, and the smaller that space is the more often two
    /// Conversations of one Repo are handed the same branch.
    #[test]
    fn the_pairs_are_a_thousand_names_and_no_two_the_same() {
        let names: std::collections::HashSet<String> = (0..PAIRS).map(pair).collect();

        assert_eq!(names.len() as u64, PAIRS);
    }

    /// A name for a repository that already holds the one the Conversation was
    /// carrying: another pair, and one that repository does not have.
    #[test]
    fn a_taken_name_is_replaced_with_one_that_is_free() {
        let taken: std::collections::HashSet<String> = (0..PAIRS / 2).map(pair).collect();

        for _ in 0..16 {
            let name = free_branch_name(7, |name| !taken.contains(name));

            assert!(!taken.contains(&name), "{name:?} is taken");
            assert!(is_branch_name(&name), "git refused {name:?}");
        }
    }

    /// And it walks the whole list to find it, from wherever it starts: one free
    /// name among a thousand taken ones is still the one that comes back.
    #[test]
    fn the_one_free_name_is_the_one_that_comes_back() {
        let only = pair(11);

        assert_eq!(free_branch_name(7, |name| name == only), only);
    }

    /// A repository holding every pair there is falls back to the Conversation's
    /// id, which nothing outside that Conversation collides with.
    #[test]
    fn a_repository_holding_every_pair_falls_back_to_the_conversation() {
        let name = free_branch_name(7, |name| name.ends_with("-7"));

        assert!(name.ends_with("-7"), "{name:?} should carry the id");
        assert!(is_branch_name(&name), "git refused {name:?}");
    }
    #[test]
    fn the_names_git_refuses_are_refused_here() {
        for refused in [
            "",
            " ",
            "has space",
            "two..dots",
            "ends/",
            "-dash",
            "with~tilde",
            "@{-1}",
        ] {
            assert!(!is_branch_name(refused), "{refused:?} should be refused");
        }
    }

    #[test]
    fn an_ordinary_branch_name_is_taken() {
        for taken in ["main", "rate-limiting", "feature/rate-limiting", "v2"] {
            assert!(is_branch_name(taken), "{taken:?} should be taken");
        }
    }

    /// The whole of what an adopted stage stacks on: a base that is a local
    /// branch, is not the default branch, has not been merged into it, in a
    /// repository that records a mechanism.
    #[test]
    fn an_adopted_stage_stacks_on_the_unmerged_branch_it_was_based_on() {
        let repo = stacking();
        let tip = worktrees::resolve(&repo, "predecessor").expect("the branch resolves");

        assert_eq!(
            predecessor(&repo, &tip, "predecessor", "main"),
            Some("predecessor".to_owned()),
        );
    }

    /// Each of the four ways there is nothing to stack on, which are ways of
    /// this being an ordinary unstacked stage rather than ways of failing.
    #[test]
    fn a_base_with_nothing_left_to_stack_on_stacks_on_nothing() {
        let repo = stacking();
        let tip = worktrees::resolve(&repo, "predecessor").expect("the branch resolves");
        let main = worktrees::resolve(&repo, "main").expect("main resolves");

        assert_eq!(
            predecessor(&repo, &main, "main", "main"),
            None,
            "the default branch is what an unstacked stage comes off",
        );

        assert_eq!(
            predecessor(&repo, &tip, &tip, "main"),
            None,
            "a raw commit is not a branch a stack could be told about",
        );

        assert_eq!(
            predecessor(&repo, &tip, "nothing-by-that-name", "main"),
            None,
            "and neither is a name with no local branch behind it",
        );

        run(
            &repo,
            &["merge", "-q", "--no-ff", "-m", "merge it", "predecessor"],
        );

        assert_eq!(
            predecessor(&repo, &tip, "predecessor", "main"),
            None,
            "and a predecessor already in the default branch is finished work",
        );
    }

    /// The mechanism is the repository's, so a repository that records none has
    /// nothing to follow and the stage comes off its base unstacked.
    #[test]
    fn a_repository_recording_no_mechanism_stacks_nothing() {
        let repo = stacking();

        std::fs::write(
            repo.join(crate::stages::GIT_WORKFLOW),
            "# Git workflow\n\n## Review process\n\n### Finish sequence\n\nPush it.\n",
        )
        .unwrap();

        run(&repo, &["add", "-A"]);
        run(&repo, &["commit", "-m", "docs: no stacking here"]);
        run(&repo, &["checkout", "-q", "-B", "predecessor"]);
        run(&repo, &["checkout", "-q", "main"]);

        let tip = worktrees::resolve(&repo, "predecessor").expect("the branch resolves");

        assert_eq!(predecessor(&repo, &tip, "predecessor", "main"), None);
    }

    /// A repository that records a stacking mechanism, with one unmerged branch
    /// off its default branch to stand a stage on.
    fn stacking() -> PathBuf {
        // Leaked rather than returned beside the path: these tests are a handful
        // of git calls each, and a temporary directory that outlives the test
        // binary is the tidier of the two shapes to read.
        let dir = Box::leak(Box::new(tempfile::tempdir().unwrap()));
        let repo = dir.path().to_path_buf();

        run(&repo, &["init", "--initial-branch", "main"]);
        run(&repo, &["config", "user.email", "test@verkstead.invalid"]);
        run(&repo, &["config", "user.name", "Verkstead Test"]);

        let workflow = repo.join(crate::stages::GIT_WORKFLOW);
        std::fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        std::fs::write(
            &workflow,
            "# Git workflow\n\n## Review process\n\n\
             ### Finish sequence\n\nPush it.\n\n\
             ### Stacking roadmap stages\n\n`gh stack init <predecessor> <new>`\n",
        )
        .unwrap();

        run(&repo, &["add", "-A"]);
        run(
            &repo,
            &["commit", "-m", "chore: how this repository reviews"],
        );

        run(&repo, &["checkout", "-q", "-b", "predecessor"]);
        std::fs::write(repo.join("predecessor.md"), "# the stage before\n").unwrap();
        run(&repo, &["add", "-A"]);
        run(&repo, &["commit", "-m", "feat: the stage before this one"]);
        run(&repo, &["checkout", "-q", "main"]);

        repo
    }

    fn run(dir: &Path, args: &[&str]) {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .expect("git should be on the PATH for these tests");

        assert!(output.status.success(), "git {args:?} failed");
    }
}

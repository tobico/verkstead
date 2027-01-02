//! Start driving a Conversation again: one press, and what it recomputes.
//!
//! **One standing way in.** Not something answered on the Event that stopped
//! the run, and not a step run again: Resume asks what *ought* to be running now,
//! from the lifecycle the Conversation is in and what the branch has written,
//! and starts that. Which is why it is offered on a Conversation that is merely
//! undriven as much as on one that has stopped — a run with nothing behind it is
//! the same condition however it got there, and a restarted server has a page
//! full of them.
//!
//! Read now rather than off whatever stopped. A stop may be answered the next
//! morning, and a Conversation moves on in the meantime — the human works the
//! Worktree by hand, a session they steered lands a commit, the backlog it
//! stopped in the middle of is finished with. The step that failed is not the
//! question; what there is left to do is.
//!
//! **It is never silent.** Either something starts — which needs no
//! announcement, the session showing up on the Timeline — or it refuses by
//! name, and the page says which. The recompute's own bails become those
//! refusals: what used to be a line in the log about a backlog that had gone is
//! now a sentence in front of the human who pressed the button. A press that
//! decided there was nothing to do and said nothing is the whole of what this
//! replaces.
//!
//! **And it is the opposite decision to Steer.** A press that starts something
//! takes the pending steer beside the Conversation with it, because the form
//! was written against a run that had stopped and this is the run starting
//! again — see [`starting`]. A press that refuses leaves it exactly where it
//! stands.
//!
//! **The checks happen here and the work happens after.** Everything that can
//! refuse is asked before anything is spawned, because a refusal is the press's
//! answer and the browser is holding the request open for it. What follows the
//! spawn reads the record again for itself — where an agent is about to be let
//! loose is the one thing that must not be guessed at, and a spawn is a moment
//! later.
//!
//! One of them goes to the network, and it is the press that waits for it: a
//! backlog with nothing left in it refuses only where GitHub confirms the branch
//! is on no pull request. That is a `gh` the browser is held open across, which
//! is worth it for what the alternative was — the button turning down the one
//! Conversation that most needed pressing, because its ending failed *after* the
//! pull request was opened and the empty backlog is all that failure leaves
//! behind. Nothing else is asked over a network, and this one is asked only
//! where the local answer would otherwise be a refusal.
//!
//! **And a restart presses it for itself.** No driver survives the process, so a
//! server coming up holds a page full of Conversations nothing is driving, and
//! every one of them wants exactly what the button does. So it does it unasked,
//! on each in turn — see [`at_startup`]. What it leaves alone is a stop somebody
//! decided on, that being the one kind waiting for a press rather than for a
//! server.
//!
//! **And so does an ending that puts a Conversation back somewhere.** An
//! investigation goes back to the state it was steered out of, which may be a
//! wrap-up or a run — and what a Conversation in one of those needs is the same
//! whoever put it there, so the ending asks for the recompute rather than working
//! out a second answer of its own. See [`landed`], which is the recompute over a
//! registration handed in rather than taken, and nothing about the press itself.
//!
//! **And so does a Conversation that has just been moved here** (ADR-0020,
//! *Transfer*). A device that has taken work in is holding a Conversation nothing
//! on it is driving, in a state something ought to be driving — a restart's
//! condition reached another way — so it presses this for itself, and leaves the
//! same stops alone for the same reason. See [`on_arrival`].

use std::future::Future;
use std::path::Path;
use std::pin::Pin;

use tokio::sync::watch;
use verkstead_render::Resumed;
use verkstead_schema::{Direction, Nudge};

use crate::AppState;
use crate::drivers::Driving;
use crate::store::{self, State};

/// Who asked for the run to start again.
///
/// Two things turn on it and nothing else does, the recompute itself being the
/// same for all five — which is the whole point of there being one.
///
/// **The fix attempts a wrapping Conversation's checks have already spent.** A
/// human who has read what stopped and pressed Resume is asking for another go,
/// so the counters are forgotten; a server coming back up has read nothing and
/// asked for nothing, and an attempt spent before the restart is one it must not
/// spend again — see [`crate::checks`]. Work that has just arrived from another
/// machine is the same case: a move is not a fresh go at the checks, it is the
/// same go somewhere else. An ending that landed the Conversation here is the
/// press's case rather than the restart's: what arrives is a wrap-up that has
/// been away and come back, exactly as a follow-up's ending brings one back, and
/// a count left standing would be a watcher that stopped again on its first poll
/// without dispatching anything.
///
/// **And what the press decides about the press**: the stop it clears and the
/// half-written steer it abandons — see [`starting`]. A restart clears the stop
/// and leaves the steer where it stands; an ending touches neither, nobody having
/// pressed anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Resuming {
    /// The human pressed the button.
    Pressed,

    /// A server came up over a Conversation the last one was driving.
    Restarted,

    /// Or nobody asked at all: an ending landed the Conversation in a state
    /// something has to be driving, and this is that something being started.
    ///
    /// Which is an investigation going back where it came from — see
    /// [`landed`]. The recompute is the press's, because what a Conversation in
    /// Wrapping or Implementing needs is the same whoever put it there; what is
    /// not the press's is everything the press decides *about the press* — the
    /// stop it clears and the half-written steer it abandons. Nothing was
    /// pressed here, so neither is touched.
    Landed,

    /// And a Conversation that has just been moved onto this device (ADR-0020,
    /// *Transfer*): the same question, asked on a machine that has never run a
    /// session for this work.
    ///
    /// A restart in every respect that decides anything. Nobody pressed
    /// anything here, and the fix attempts that arrived with the record are
    /// attempts the run really has spent — a move is not a fresh go at the
    /// checks, it is the same go on another machine.
    Arrived,

    /// Or an answer to a Question Set that added to the sandbox, whose waiting
    /// session was ended to be carried on in a wider one (ADR-0028).
    ///
    /// An ending's landing in what it touches, which is nothing: nobody pressed
    /// anything, so a stop somebody asked for while the agent waited is still
    /// theirs and a steer half-written is still theirs to submit. And a restart
    /// in what it counts: the run goes on rather than having another go.
    Widened,

    /// Or the kernel killed the session for passing its **Memory Ceiling**, and
    /// the server is driving the Conversation on by itself (ADR-0032).
    ///
    /// A restart in what it counts and an ending's landing in what it touches,
    /// for the same reasons as each: nobody pressed anything, so a half-written
    /// steer is still the human's and a fix attempt spent before the kill is one
    /// the run really has spent. And nothing of a stop, because there is none —
    /// what a memory kill writes is a **Notice** saying the Conversation is
    /// being carried on, the thing worth waking somebody for being the
    /// Conversation that keeps doing it rather than the one that did it once.
    RanOutOfMemory,

    /// Or a login on the Profile whose account had signed out (ADR-0022): the
    /// stop it unblocks is taken away and the work started again.
    ///
    /// A restart in every respect that decides anything. Nobody pressed
    /// Resume: the login was the account's business, a steer half-written
    /// against the stopped run is still the human's, and an attempt at the
    /// checks spent before the sign-out is one the run really has spent.
    LoggedIn,
}

/// Press Resume: recompute what should be driving this Conversation, clear the
/// stop, and start it.
///
/// `resuming` is who pressed it — the human, or a server coming up over a
/// Conversation the last one was driving. The recompute is the same for both, and
/// [`Resuming`] says what the one difference is.
///
/// The registration is taken here rather than by whatever is spawned, and that
/// is the whole reason the two are separate: the launch is the slow part, and
/// every moment of it is a Conversation being driven with nothing on the
/// register — which the stall sweep would read as a Conversation standing still
/// and stop all over again. So it is held across the decision and handed on
/// whole. See [`crate::drivers`].
///
/// Clearing the stop goes last of the things done before the spawn, and it has
/// to: the run does not advance past one — see [`crate::stopping::stopped`] — so a
/// driver launched over one would find the Conversation stopped and launch
/// nothing.
pub(crate) async fn resume(
    state: &AppState,
    conversation_id: i64,
    resuming: Resuming,
) -> anyhow::Result<Resumed> {
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id).await? else {
        return Ok(Resumed::NoSuchConversation);
    };

    // Nothing drives a Conversation that is drafting, done or closed, so there
    // is nothing to start driving again. The button is not drawn on one — this
    // is the same rule asked again on arrival, the way every named refusal here
    // is.
    if !driven(&conversation.state) {
        return Ok(Resumed::NotDriven);
    }

    // Whether the run has already stopped, which is the record's answer to the
    // same question the register answers — and the one that wins where they
    // disagree. A stop is Verkstead saying *nothing is driving this any more*,
    // written as the run stopped; what may still be registered behind one is a
    // watcher winding down or a poll loop with nothing left to do, and a
    // Conversation the human is told to press Resume on must not refuse the
    // press on account of one.
    let stopped = store::stopped(&state.pool, conversation_id)
        .await?
        .is_some();

    // A session running in the Worktree is the one thing nothing may be started
    // over, stop or no stop: two agents in one Worktree is the failure every
    // launch here is arranged to make impossible. So nothing is launched here —
    // and the stop is left exactly where it stands.
    //
    // **Left rather than taken away**, which is what this did until a wrap-up
    // showed what that costs. The stop is the only thing holding a wrap-up's
    // watchers off: each of them ends on the poll that reads one — *driving has
    // stopped* — and until then it is registered as a driver. So a stop taken
    // away with nothing started leaves them polling, dispatching and registered
    // over a Conversation the human has been told stopped, and the guard below
    // refuses every press after it on that registration, with nothing running
    // in the Worktree at all. The stall sweep reads the same register and says
    // nothing either. What frees one is another stop written over it, which a
    // wrap-up with nothing left to dispatch never writes.
    //
    // And the press that lands here is an ordinary one rather than a corner: a
    // session leaves this register before the stop over it is written — the
    // relay forgets it and then tells whoever is driving, and the driver is
    // what writes the stop — so the checks watcher's poll inside that gap
    // dispatches the fix session its red check is owed and the stop lands on
    // top of that session. The human reads the Notice and presses.
    //
    // So a press either starts the work or changes nothing, and this one
    // changes nothing: the badge stays, and the press after it does the lot.
    if state.sessions.working().contains(&conversation_id) {
        return Ok(Resumed::AlreadyDriven);
    }

    // Otherwise it is the register that says it, because that is where the
    // answer is: a Conversation is driven by tasks and sessions, and neither
    // leaves a row behind. The second press of the button lands here — the first
    // took the stop away and started something.
    if !stopped
        && state.drivers.driven(
            &state.sessions.working(),
            conversation_id,
            &conversation.state,
            crate::processes::runs(
                state,
                &conversation.process,
                conversation.state.stored(),
                crate::processes::INTERVIEW,
            ),
        )
    {
        return Ok(Resumed::AlreadyDriven);
    }

    // A session that asked to move the work, the human still being asked about
    // it, has had its turn: the open Set is the wait, and its answer is what
    // starts anything — a restart reaching it holds the place again. See
    // [`crate::placing::called`].
    if let Some(set_id) = crate::placing::called_open(state, conversation_id).await {
        crate::own_sets::wait(state, conversation_id, set_id).await;
        return Ok(Resumed::AlreadyDriven);
    }

    // Taken before the reading that follows it and before the spawn, for the
    // reason above. Dropped on every path out that refuses — which is what
    // leaving it to the `?` and the early returns does.
    let driving = state.drivers.driving(conversation_id);

    recompute(state, &conversation, driving, resuming).await
}

/// Start driving a Conversation that has landed in a state something has to be
/// driving, because an ending put it there.
///
/// **The press's recompute over an ending's landing.** What a Conversation in
/// Wrapping or Implementing needs is the same whoever put it there — which is
/// already written and already exhaustive over the states — so this is
/// [`resume`]'s own reading rather than a second one beside it, and the one
/// difference is [`Resuming::Landed`]. An investigation going back where it came
/// from is the only caller: see [`crate::runner`], where the landing is decided
/// and the state Done is the one that wants none of this.
///
/// **The registration is handed in rather than taken here**, which is what parts
/// this from the press: the ending holds one from before the move was written and
/// hands it on whole, so there is no moment where the Conversation reads as
/// undriven — and asking [`crate::drivers::Drivers::driven`] over the top of it
/// would read the ending's own registration and answer that something was driving
/// it already.
///
/// Which is why nothing here is about a stop either. The press is offered on a
/// Conversation that has stopped and clears what it finds; a Conversation whose
/// investigating session has just ended on the human's own mark has stopped over
/// nothing, and a landing that cleared a stop somebody decided on would be an
/// ending overruling them.
///
/// A refusal is handed back rather than written down. There is nobody in front of
/// this to answer, and the Conversation it leaves is one in a driven state with
/// nothing driving it — which is exactly what the stall sweep says out loud a
/// minute later, in words that name the state. See [`crate::stalls::sweeping`].
///
/// **Boxed, which is a fact about the compiler rather than about the work.** The
/// recompute spawns the drivers, and one of them is the very investigating session
/// this is reached from — so `recompute` → `investigating` → `found_out` →
/// `landed` → `recompute` is a cycle of `async fn`s. Whether a future is `Send` is
/// worked out from what it awaits, and a cycle of anonymous types gives that no
/// place to start, so one edge of it is given a name instead: `dyn Future + Send`
/// is the name and the box is what it takes to hold one.
pub(crate) fn landed(
    state: &AppState,
    conversation_id: i64,
    driving: Driving,
) -> Pin<Box<dyn Future<Output = anyhow::Result<Resumed>> + Send + '_>> {
    Box::pin(async move {
        let Some(conversation) = store::load_conversation(&state.pool, conversation_id).await?
        else {
            return Ok(Resumed::NoSuchConversation);
        };

        // Nothing drives a Conversation that is drafting, done or closed, so
        // there is nothing for a landing in one to start. Answered here as well
        // as by the caller, which does not dispatch for a landing in Done at all:
        // this is the rule said where it is asked, exactly as the press says it
        // twice.
        if !driven(&conversation.state) {
            return Ok(Resumed::NotDriven);
        }

        recompute(state, &conversation, driving, Resuming::Landed).await
    })
}

/// Which of Verkstead's own drivers a Conversation's standing state wants,
/// read off the Activity its Process's manifest says that state runs.
///
/// **The Activity rather than the state** (ADR-0030, *Process*): what a press
/// starts again is whatever the state declares, so a Process that calls its
/// wrap-up something else is driven by the same watchers all the same. And a
/// Conversation on a plugin's Process goes to the engine, which runs any
/// Activity there is — see [`crate::processes::run`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dispatch {
    /// The Interview: a fresh grilling on the Brief and the digest.
    Interview,

    /// One of the three that build, each reading the branch for itself.
    Building,

    /// The Wrap-up's watchers.
    WrapUp,

    /// Follow-up rounds, over work that is already on a pull request.
    FollowingUp,

    /// The same Activity told to keep nothing, which is an investigation.
    Investigating,

    /// The Process engine.
    Engine,

    /// None of them: one of the three states Verkstead words itself, which
    /// nothing was ever driving.
    Nothing,
}

/// What the two of them do, which is the same recompute from the same reading.
///
/// Everything past the questions [`resume`] asks about the press itself: the
/// Worktree the work needs, the branch it may have been renamed to, and the
/// state's own answer to what ought to be running. `driving` is the registration
/// it is handed, held across the launch and passed on to whatever it starts.
async fn recompute(
    state: &AppState,
    conversation: &store::Conversation,
    driving: Driving,
    resuming: Resuming,
) -> anyhow::Result<Resumed> {
    let conversation_id = conversation.id;

    // Every state past drafting has a Worktree, so one missing from the record
    // is a record that cannot be true. There is nowhere for a session to run and
    // nothing to make a worktree from either — the path is Verkstead's own to
    // have chosen, and nothing here knows which one it chose.
    let Some(worktree) = conversation.worktree.clone() else {
        return Ok(Resumed::NowhereToWork);
    };

    // What the record names, though, may be nowhere: a directory deleted,
    // hollowed out, or dropped from the repository's list of worktrees. Which is
    // a Conversation stuck for good under a button whose whole job is to unstick
    // one, so Resume makes it again from the branch rather than refusing on it —
    // the branch followed through a rename first, a rename nothing saw being a
    // checkout read as broken. Nothing is lost by that — a worktree is derived
    // state — and nothing healthy is touched, uncommitted changes and all. See
    // [`crate::worktrees::standing`].
    //
    // Under the registration taken above, because a Conversation being rebuilt
    // is a Conversation being driven — a sweep that found it undriven meanwhile
    // would stop it all over again.
    let standing = crate::worktrees::standing(
        &state.pool,
        conversation,
        &worktree,
        crate::worktrees::Wanting::OnItsBranch,
    )
    .await?;

    if standing == crate::worktrees::Standing::Gone {
        return Ok(Resumed::WorktreeRefused);
    }

    // **What runs is the standing state's Activity, off the manifest**
    // (ADR-0030, *Process*): the restart rule is the Activity's, so what a press
    // starts again is whatever the state it stands in declares — and a
    // Conversation on a plugin's own Process goes to the engine, which runs any
    // Activity there is. The five Verkstead ships are driven by the host's own
    // tasks, which is what the branches below are.
    let standing = crate::processes::standing_in(conversation).to_owned();
    let activities = crate::processes::activities(state, &conversation.process, &standing);
    let runs = |activity: &str| activities.iter().any(|id| id == activity);

    let dispatch = match conversation.state.declared().is_some() {
        false => Dispatch::Nothing,
        true if !conversation.process.built_in() => Dispatch::Engine,
        true if runs(crate::processes::INTERVIEW) => Dispatch::Interview,
        true if crate::processes::BUILDERS.iter().any(|id| runs(id)) => Dispatch::Building,
        true if runs(crate::processes::WRAP_UP) => Dispatch::WrapUp,
        true if runs(crate::processes::FOLLOW_UP_ROUNDS) => {
            match crate::processes::ending(state, conversation_id).await {
                Some(verkstead_render::Ending::Investigation) => Dispatch::Investigating,
                _ => Dispatch::FollowingUp,
            }
        }
        // A state the manifest says nothing of, or one running an Activity no
        // host driver here knows: the engine takes it, which stops it with the
        // Process's own trouble where that is what is wrong.
        true => Dispatch::Engine,
    };

    match dispatch {
        // A fresh grilling on the Brief and the digest of what has already been
        // asked and answered — or, where the grilling that ran here was cut off
        // part way through, that very session carried on. The interview itself
        // went with the process it ran in, so a fresh one is the fallback rather
        // than the aim. See [`crate::grillings::again`], and [`cut_off`].
        Dispatch::Interview => {
            if conversation
                .pairings
                .under(&store::Role::grilling())
                .is_none()
            {
                return Ok(Resumed::NoGrillingPairing);
            }

            // Before the spawn, because the relaunch reads it: a conversation
            // standing to be carried on is what holds the Question Sets the gone
            // session was idling on open rather than locking them.
            //
            // **A grilling's cut-off is unconditional**, which is why it is the
            // state this reading starts on: a grilling is over when it has picked
            // a direction, and picking one moves the Conversation out of Grilling.
            // So a Conversation still grilling with a session behind it is one
            // whose interview stopped part way through, however it stopped.
            cut_off(state, conversation_id, MidTurn::PartWayThrough).await;

            starting(state, conversation_id, resuming).await?;

            tokio::spawn(crate::grillings::again(
                state.clone(),
                conversation_id,
                driving,
                // Everything the human has already answered, always: this press
                // is a relaunch of the interview that died, and one that opened
                // by asking again what they had already decided would cost them
                // the interview twice. A steer is where that becomes a choice —
                // see [`crate::steering`].
                crate::grillings::Digest::Prime,
            ));
        }

        // The next step read off the branch, which is the direction's to say —
        // or, where the step that was running never finished, the session that
        // was running it carried on. Which of the two is the backlog's own
        // answer rather than an unconditional one: see [`mid_turn`].
        Dispatch::Building => {
            // A Conversation implements because a direction was picked, so a
            // missing one is another record that cannot be true — and the one
            // thing that says which run it is that stopped.
            let Some(direction) = conversation.direction else {
                return Ok(Resumed::NoDirection);
            };

            // What every session of the work itself runs under. Checked here
            // rather than left to the launch, which would log it and start
            // nothing — see [`crate::runner`].
            if conversation
                .pairings
                .under(&store::Role::implementation())
                .is_none()
            {
                return Ok(Resumed::NoImplementationPairing);
            }

            // And the backlog's own answer to what is next, asked of `.tasks/`
            // exactly as every other turn of the run asks it. Nothing left in it
            // is a stage that was never planned, a breakdown that never landed,
            // or a feature that is finished with — three situations rather than
            // one, which is what the questions after it are for.
            //
            // A feature that is finished with has had its finish step, and a
            // finish step commits the list away, pushes, and opens a pull
            // request. So an empty backlog is the very case in which the branch
            // is most likely to be on one that nothing recorded — the finish ran
            // and what failed was afterwards — and the very case in which the
            // finish stopped between its commit and its push, which is a branch
            // with the whole of the work on it and one `gh pr create` to go.
            // Refusing on the backlog alone would be Resume turning down the one
            // Conversation that most needs it — see
            // [`crate::runner::implementing_again`], which is what the spawn below
            // does about both.
            //
            // So the branch is the tiebreak, and `gh` is the tiebreak after it.
            // A branch that has written a backlog since it came off its base has
            // been worked and finished with, so there is work built on it and a
            // press has somewhere to go whatever GitHub says. A branch that has
            // written none never had a breakdown land: there is nothing built to
            // push, and only then does the plain *no pull request* refuse. A
            // `gh` that cannot answer at all does not refuse either: the run is
            // stopped either way, and a stop that names the trouble on the
            // Timeline is worth more than a button saying the backlog is empty —
            // which would be true and beside the point.
            if direction == Direction::TaskList && !crate::runner::anything_to_work(&worktree).await
            {
                // Except where it is a roadmap stage whose backlog was never
                // planned, which is the third thing an empty one can be and the
                // one this refusal would be most wrong about: its first step has
                // not run, and the session that runs it is launched once and by
                // nobody the human can press. Asked before GitHub is — a stage
                // that has planned nothing has pushed nothing to have a pull
                // request on — and asked here for the reason every other refusal
                // is asked here, so that the press either starts something or
                // says why not. See [`crate::runner::stage_to_plan`], which is
                // the same reading [`crate::runner::implementing_again`] makes a
                // moment later to decide what to launch.
                let planned = !crate::runner::stage_to_plan(
                    state,
                    conversation_id,
                    &worktree,
                    conversation.base_commit.as_deref(),
                )
                .await;

                // And what the branch has written since it was made, which is
                // the same reading again asked for the other thing it decides:
                // a backlog written and worked to empty is a run that got as
                // far as its push, and what is left of it is one session's
                // worth of asking. See [`crate::runner::nothing_left`].
                let built =
                    crate::runner::wrote_a_backlog(&worktree, conversation.base_commit.as_deref())
                        .await;

                if planned && !built {
                    let asked = crate::wrapping::asked(state, conversation_id).await;

                    if matches!(
                        asked,
                        None | Some((
                            _,
                            _,
                            Err(crate::forges::Trouble::NoPullRequest
                                | crate::forges::Trouble::NoForge(_))
                        ))
                    ) {
                        return Ok(Resumed::NothingToWork);
                    }
                }
            }

            // And whether the session that stopped here was cut off part way
            // through its step, which a run answers from its own state rather
            // than unconditionally: a run stops between tasks as routinely as
            // mid-task, and only one of the two has a conversation worth
            // carrying on. See [`mid_turn`], and [`cut_off`].
            //
            // Two of the three directions answer it where their session is
            // launched instead, there being no backlog to read it off and a
            // reading in front of them that may launch nothing at all — see
            // [`MidTurn::AtTheLaunch`], and [`cut_off_at_the_launch`]. Which is
            // what the spawn below is told it is: a way back in rather than a
            // steer.
            //
            // After every refusal above and before the spawn, which is where a
            // grilling's is for the same two reasons: nothing may be written
            // down as standing to be carried on where the press is about to
            // refuse and launch nothing at all, and a conversation standing to
            // be carried on is what holds the Question Sets the gone session was
            // idling on open rather than locking them.
            cut_off(
                state,
                conversation_id,
                mid_turn(
                    state,
                    conversation_id,
                    direction,
                    &worktree,
                    conversation.base_commit.as_deref(),
                )
                .await,
            )
            .await;

            starting(state, conversation_id, resuming).await?;

            tokio::spawn(crate::runner::implementing_again(
                state.clone(),
                conversation_id,
                driving,
                crate::runner::Again::AWayBackIn,
            ));
        }

        // **A wrap-up still owed its own pull request**, which is a **Review**
        // taken up over a bare branch whose `submitting` session left none — see
        // [`crate::conversations::take_up`]. That one is moved into Wrapping by
        // the take-up rather than by a pull request being recorded, so it is the
        // one wrap-up that can stand here with nothing of its own on the record,
        // and the watchers below over the top of it would read the branch, watch
        // no checks and never open the one thing missing. So the press asks for
        // that instead, which is the promise the run makes about a finish that
        // stopped short of its push, kept for the other ending that sends for one
        // — see [`crate::activities::wrap_up::run`].
        //
        // Asked of the record and nothing else: every other way into Wrapping
        // comes through the pull request being recorded, so a Conversation's own
        // Repo having no row is the whole of the reading.
        Dispatch::WrapUp
            if store::pull_request(&state.pool, conversation_id, conversation.repo.id)
                .await?
                .is_none() =>
        {
            starting(state, conversation_id, resuming).await?;

            // The base the take-up recorded, which is the branch the picker held
            // and what the pull request is to be opened against. Where the record
            // has none — a Conversation from before the name was kept — the
            // repository's own rule stands, as it does everywhere else that reads
            // this column.
            let against = conversation
                .base_ref
                .clone()
                .unwrap_or_else(|| conversation.repo.default_branch.clone());

            // The wrap-up opens it before it watches anything, taking a
            // registration of its own as it is spawned — the handover this one
            // is held across.
            crate::wrapping::wrap_up(state, conversation_id, Some(against));
            drop(driving);
        }

        // The wrap-up's watchers over the top of nothing, which is what a
        // restarting server does with a Conversation it left wrapping up. Each
        // of the five decides for itself whether there is anything left to do,
        // so there is nothing here that can come to nothing.
        //
        // The fix attempts are forgotten first: the human has read what stopped
        // and asked for another go, and a count left standing would be a watcher
        // that stopped again on its next poll without dispatching anything. See
        // [`crate::wrapping::afresh`].
        Dispatch::WrapUp => {
            starting(state, conversation_id, resuming).await?;

            match resuming {
                // And an ending's landing with it, for the reason a press
                // forgets them: what arrives is a wrap-up that has been away and
                // come back, so a count spent before it went would be a watcher
                // that stopped again on its first poll. See [`Resuming`].
                Resuming::Pressed | Resuming::Landed => {
                    let state = state.clone();

                    tokio::spawn(async move {
                        // Held until the five watchers have registrations of
                        // their own, which is what
                        // [`crate::wrapping::watching`] takes as it spawns them:
                        // dropping first would leave a moment where a sweep
                        // could find the Conversation undriven all over again.
                        let _driving = driving;

                        crate::wrapping::afresh(state, conversation_id).await;
                    });
                }
                // The same five watchers with the counters left standing — see
                // [`Resuming`]. Registered before this one is let go, each of
                // the five taking a registration of its own as it is spawned,
                // which is the handover the press makes by holding its across
                // the spawn.
                //
                // **The review's cut-off is read here as everywhere else**, and
                // these four are the ways in nobody pressed: a review the
                // process took away, one whose account signed out, one left
                // mid-flight on the device the work came from, and one the
                // kernel killed for memory. Each of them is that session
                // carried on rather than a stop over it as if nobody were
                // coming back — the reading being the watchers' own, which is
                // why nothing here says anything about it. See
                // [`crate::review::picked_up`], and ADR-0030.
                Resuming::Restarted
                | Resuming::Arrived
                | Resuming::LoggedIn
                | Resuming::Widened
                | Resuming::RanOutOfMemory => {
                    crate::wrapping::watching(state, conversation_id);
                    drop(driving);
                }
            }
        }

        // The **Follow-up rounds** Activity started again, on the Timeline as
        // it now stands: a fresh session on the brief the follow-up was opened
        // with and the rounds it has already been through — which is the
        // grilling's shape, and for the grilling's reason: a follow-up is a
        // conversation, so nothing of it is written on the branch and what
        // outlives the session having it is the Timeline. See
        // [`crate::follow_ups`].
        //
        // **Unless the follow-up is over and its pull request is what is
        // missing**, which is a Tinker whose ending sent for one and got
        // nowhere — the state stays Follow-up until that pull request is
        // recorded, so a press or a restart landing in that window has an
        // ending to finish rather than a round to start. The component reads
        // that off its start, as it reads its own ending: see
        // [`crate::activities::follow_up_rounds::again`].
        //
        // The brief is read for either way. It costs one read of the Timeline,
        // and a Conversation in this state with nothing to pick up is one the
        // press should say so about by name rather than one it acts on halfway.
        //
        // **Or the round that was being had carried on**, where the session
        // having it was taken away mid-sentence — which is the occasion this
        // state is the whole reason for: a follow-up cut off between the human's
        // answer and the agent reading it is what the carrying-on was written
        // for. See [`mid_round`], and [`cut_off`].
        Dispatch::FollowingUp => {
            if conversation
                .pairings
                .under(&store::Role::implementation())
                .is_none()
            {
                return Ok(Resumed::NoImplementationPairing);
            }

            if crate::follow_ups::settled(state, conversation_id, &conversation.state)
                .await?
                .is_none()
            {
                return Ok(Resumed::NoFollowUpBrief);
            }

            // After every refusal and before the spawn, where the other two
            // states' readings are and for their two reasons — and before the
            // spawn in the stronger sense here: what the launch below decides
            // about the job turns on a conversation standing to be carried on,
            // so the row has to be there by the time it looks. See
            // [`crate::runner::follow_up_again`].
            cut_off(
                state,
                conversation_id,
                mid_round(state, conversation_id).await,
            )
            .await;

            starting(state, conversation_id, resuming).await?;

            tokio::spawn(crate::activities::follow_up_rounds::again(
                state.clone(),
                conversation_id,
                driving,
            ));
        }

        // And a fresh session on the investigating skill, on the question this
        // Investigating was opened with and the rounds it has already been
        // through — or, where the session having the round was taken away
        // mid-sentence, that session carried on. The follow-up's shape, and for
        // the follow-up's reason: an investigation is a conversation, so nothing
        // of it is written on the branch and what outlives the session having it
        // is the Timeline. See [`crate::investigations`], and [`mid_round`].
        //
        // There is no ending left half-made to look for here, the way a
        // follow-up's owed pull request is: an investigation never ends on one.
        // Which is also why nothing here has a job to re-derive and so nothing
        // has to be told not to: an investigation has the one job it was opened
        // with, whoever launches it.
        Dispatch::Investigating => {
            if conversation
                .pairings
                .under(&store::Role::implementation())
                .is_none()
            {
                return Ok(Resumed::NoImplementationPairing);
            }

            let Some(investigation) =
                crate::investigations::opened(state, conversation_id, &conversation.state).await?
            else {
                return Ok(Resumed::NoInvestigation);
            };

            // After every refusal and before the spawn, where the other three
            // states' readings are and for their two reasons — see [`cut_off`].
            // Read the follow-up's way because a round is the same thing here: a
            // conversation with nothing of it on the branch, so what tells one
            // cut off mid-sentence from one that finished the turn it was having
            // is how its session ended.
            cut_off(
                state,
                conversation_id,
                mid_round(state, conversation_id).await,
            )
            .await;

            starting(state, conversation_id, resuming).await?;

            tokio::spawn(crate::activities::follow_up_rounds::investigating(
                state.clone(),
                conversation_id,
                investigation,
                driving,
            ));
        }

        // Refused above, where the refusal belongs: before the stop is read and
        // before a registration is taken. Answered again here because the match
        // has to be whole, and answered the same way.
        // A state a plugin's Process declares: its Activity entered again,
        // which works out where it was from its facts — the restart rule
        // (ADR-0030, *Activity*). A Process in trouble stops it where it
        // stands, saying which dependency is wanted. See [`crate::processes`].
        Dispatch::Engine => {
            starting(state, conversation_id, resuming).await?;

            tokio::spawn(crate::processes::run(
                state.clone(),
                conversation_id,
                driving,
            ));
        }

        Dispatch::Nothing => {
            return Ok(Resumed::NotDriven);
        }
    }

    tracing::info!(
        conversation_id,
        state = standing,
        ?resuming,
        "the Conversation is being driven again"
    );

    Ok(Resumed::Resumed)
}

/// Whether the session that stopped here was **cut off**: stopped part way
/// through its step rather than finishing it.
///
/// The one thing the states that reach [`cut_off`] answer differently, which is
/// why it is read where the state is known and handed in rather than worked out
/// down there. A **grilling's** is unconditional — a grilling is over when it has
/// picked a direction, and picking one moves the Conversation out of Grilling. A
/// **run's** is the state of what it was building, because a run stops between
/// tasks as routinely as mid-task: see [`mid_turn`]. And a **follow-up's** and an
/// **investigation's** are how the session ended, a round being a conversation
/// with nothing of it on the branch to read: see [`mid_round`].
///
/// And two of the three directions a run can be following answer it **where the
/// session is launched** rather than here: see [`MidTurn::AtTheLaunch`], and
/// [`cut_off_at_the_launch`], which is this writing made from there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MidTurn {
    /// It was: the step the session was running did not finish, so there is a
    /// conversation with the whole of that step in it to carry on.
    PartWayThrough,

    /// It was not: the step finished and the run stopped between two of them,
    /// where what is next is a fresh session whatever anybody decides. Nothing
    /// was cut off, so Verkstead's own Resume is simply what it always was and
    /// there is nothing to tell anybody about.
    BetweenSteps,

    /// And not this reading's to make at all: the direction being followed
    /// answers it where its session is launched, so nothing is written here and
    /// nothing is said.
    ///
    /// **An inline implementation and a roadmap's own writing**, the two
    /// directions with no backlog to have been part way through. What each of
    /// them is in the middle of is read by the driver that takes it up — the
    /// pull request an inline run ends on, the document a roadmap's writing ends
    /// on — and those readings may come out as a wrap-up or a stop with no
    /// session in them at all. A row written in front of one would be a row
    /// nothing spends, which the next session of the work would take up and be
    /// told to resume a conversation that had nothing to do with it. So the row
    /// goes in where the session goes in: see
    /// [`crate::runner::inline_again`] and [`crate::runner::roadmap_again`].
    AtTheLaunch,
}

/// How a run reads whether the session that stopped was cut off part way through
/// its step: the backlog's own answer, where the direction being followed has
/// one.
///
/// Asked of `.tasks/` and the branch by the same reading the launch itself makes
/// of the two — see [`crate::runner::mid_step`], which is where it is written up.
/// Folded in here rather than asked as a second question, because what differs
/// between the states that have a cut-off is how *mid-turn* is read and nothing
/// else about the occasion.
///
/// **An inline implementation and a roadmap's own writing are read where their
/// session is launched** rather than here. Neither has a backlog to have been
/// part way through, and what each of them is in the middle of is read by the
/// driver that takes it up — a reading that may come out as a wrap-up or a stop
/// with no session in it at all, which is no place for a row that only a launch
/// spends. See [`MidTurn::AtTheLaunch`], and [`cut_off_at_the_launch`], which is
/// where the two of them write it.
///
/// **And a roadmap stage whose backlog was never planned was part way through
/// its planning**, which is the one step of a task list `.tasks/` cannot be read
/// for: it is the step that writes `.tasks/`, so before it lands there is nothing
/// there to read, and [`crate::runner::mid_step`] answers *between steps* over
/// it. That answer would be wrong here. The planning's landing is its plan
/// commit and nothing else, so a stage whose branch has written no backlog is a
/// planning that has not finished, whatever stopped the session running it. A
/// planning session regularly puts a Question Set to the human and idles on it
/// for hours, and the conversation it was having when it was cut off is the one
/// that reads the Answers. Read by [`crate::runner::stage_to_plan`], which is the
/// same reading the launch makes a moment later to decide that it is the
/// planning that runs. And where no session ever ran, so nothing was cut off,
/// [`cut_off`] says nothing.
///
/// **And a session the kernel killed for its memory was part way through its
/// step, whatever the Worktree holds** (ADR-0032). A clean Worktree is the
/// backlog's evidence that the step landed, and a memory kill is the one ending
/// where it is no evidence at all: what takes the box is a build or a test suite
/// run to *find something out*, and a session measuring before it writes a line
/// is killed with nothing standing. Read as between steps, that kill launched a
/// fresh session primed for the step from the top, which never heard about the
/// ceiling, ran the same suite and was killed again, until the brake stopped it
/// three sessions later with nothing learned. So where the newest session's
/// ending names a ceiling and there is a backlog to have been in the middle of,
/// it is the cut-off it is, and the carry-on names the ceiling to the session it
/// resumes. The driver that hands a kill on has already asked whether the step
/// landed: see [`crate::runner`], which hands it to [`crate::memory_kills`] only
/// over a step that did not.
///
/// **And the one kill this reading gets wrong is the one that landed its step
/// on the way out.** A session that got its commit in and was killed as it
/// exited leaves a clean Worktree, a backlog with the next box still open, and
/// a ceiling on its newest ending row — which is what the paragraph above
/// reads as part way through. The driver never does that to itself, asking
/// whether the step landed before it hands a kill on and moving to the next
/// step over one that did, so what it takes is the server going down in the
/// window between that kill and the next step's launch. The agent is then
/// resumed and told to carry on with a step it has already committed while the
/// driver waits for the next one's landing, and the run stops saying the
/// session did not finish it — a press away rather than anything lost. Telling
/// the two apart wants a fact nothing writes down: whether the killed session's
/// step had landed, which is a column on the ending row rather than a question
/// to ask here.
async fn mid_turn(
    state: &AppState,
    conversation_id: i64,
    direction: Direction,
    worktree: &Path,
    base: Option<&str>,
) -> MidTurn {
    match direction {
        Direction::TaskList => {
            if crate::runner::mid_step(worktree).await {
                return MidTurn::PartWayThrough;
            }

            if crate::runner::stage_to_plan(state, conversation_id, worktree, base).await {
                return MidTurn::PartWayThrough;
            }

            // A backlog to have been part way through, for the reason
            // [`crate::runner::mid_step`] asks it first: without one the reading
            // that follows may launch nothing, and a row nothing spends is spent
            // by whatever runs next.
            if crate::runner::anything_to_work(worktree).await
                && memory_killed(state, conversation_id).await.is_some()
            {
                return MidTurn::PartWayThrough;
            }

            MidTurn::BetweenSteps
        }

        Direction::Inline | Direction::Roadmap => MidTurn::AtTheLaunch,
    }
}

/// And how a **follow-up** and an **investigation** read the same thing: how the
/// session that stopped here ended.
///
/// A round of either is a conversation rather than a step with a commit at
/// the end of it, so there is nothing in the Worktree to read — and the state
/// alone cannot say either, a Conversation sitting in Follow-up through every
/// round it has and going on sitting there where an ending that sent for a pull
/// request got nowhere. What tells the two apart is the session: one taken away
/// while it was running was mid-sentence, as was one that fell over where it
/// stood, and one that exited cleanly had finished the turn it was having.
///
/// **Which is the absence of a row.** How a session ended is written down for one
/// that ended on its own account and never for one Verkstead ended itself, so
/// nothing written down over a session that is no longer running is Verkstead
/// having ended it — a force stop, a sign-out, an account out of window — which
/// is the live kill this is looking for. See [`store::the_last_ending`], where
/// that reading is written up.
///
/// **And it is wider than the kills by two**, which is worth knowing before
/// reading an absence as one: a session that had said it was done and gone quiet
/// since leaves no row either, nor does one that had asked for the work to be
/// moved — see [`crate::sessions::Ended::on_purpose`]. The move never reaches
/// here, the Transfer having written its own row for the session that crossed
/// and the guard below finding it. The done one is a round that was over, and
/// the state it was over *in* is left behind as its ending lands — so what is
/// left is the gap between a round's session being ended and its ending's own
/// next launch, where this reads a cut-off over a conversation that had nothing
/// left to say. One session, and the round it starts says it is done again. Told
/// apart properly it wants a row written for the ending that landed, which is a
/// change to what that table records rather than to this reading.
///
/// **And a harness that fell over mid-round is the other half of it**, read off
/// the row rather than off its absence: a session that exited of its own account
/// had the turn it was having unless it fell over in the middle of one, which is
/// the same cut-off by another route. So the one ending that leaves a
/// conversation nobody is mid-sentence in is the clean exit — see
/// [`store::Ended::fell_over`], which is where the three are told apart.
///
/// Which is why a crash costs the run nothing here however it was found: the
/// stall sweep that noticed it, the stop a driver wrote over it, and a restart
/// coming up to a Conversation nothing has driven since all read the same row and
/// all carry the same conversation on.
///
/// **And what the session was sent for is not part of it**, because nothing
/// writes that down: a Tinker whose rounds are over sits in Follow-up while the
/// `submitting` session its ending sent for runs, and one of those taken away
/// while it was running reads as a cut-off here like any other. Which is the
/// right half of the answer — that conversation is one somebody is mid-sentence
/// in, and carrying it on is what this is for — with the role it is picked up in
/// the follow-up's rather than its own. The alternative is worse and is certain
/// rather than possible: a session killed mid-push is one whose turn would
/// otherwise be thrown away every time.
async fn mid_round(state: &AppState, conversation_id: i64) -> MidTurn {
    match store::the_last_ending(&state.pool, conversation_id).await {
        // Nothing was written down about how it ended, so it was taken away
        // while it was running.
        Ok(None) => MidTurn::PartWayThrough,

        // It ended on its own account and fell over doing it, which is a turn
        // that stopped in the middle rather than one that was over.
        Ok(Some(ended)) if ended.fell_over() => MidTurn::PartWayThrough,

        // And it ended on its own account and cleanly, which is a turn that was
        // over.
        Ok(Some(_)) => MidTurn::BetweenSteps,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading how the session of a round that stopped ended failed, so the session started for it is Verkstead's own resume");
            MidTurn::BetweenSteps
        }
    }
}

/// Write down that the launch about to happen carries on the session that was
/// **cut off** here — stopped part way through its step rather than finishing it
/// — so that what starts is that session resumed rather than a fresh one primed
/// from the record.
///
/// `mid_turn` is the state's own answer to whether it was cut off at all, read
/// where the state is known — see [`MidTurn`]. `BetweenSteps` writes nothing and
/// says nothing: a run that stopped with its step done is a run whose next step
/// is a fresh session anyway, so there is no conversation anybody is losing.
///
/// **Read at the launch rather than written at the stop**, which is the one thing
/// that parts this occasion from the other three. An arrival, an answer that
/// widened a sandbox and a *Keep it here* are each somebody's act, with something
/// running to write the row as it goes; a session cut off is nobody's answer, and
/// the ways it is cut off include the two that leave nothing running at all — a
/// crash, and a server being killed. So the question is asked here, where every
/// way back in passes: the human's press, a login's carry-on, a restart's
/// `at_startup`, and an arrival. See [`store::carrying_a_conversation`].
///
/// **Guarded on there being no row yet**, which is what keeps it clear of those
/// three: each of them pre-writes its own row and then reaches the recompute, and
/// a second write over the top would lose the Set the Notice is to name. The peek
/// reads without spending, the spending being the launch's — see
/// [`store::take_up_the_conversation`].
///
/// **And on a session having run at all.** A grilling whose first launch never
/// got as far as a process has nothing to carry on and nothing was cut off, so
/// there is nothing to say: what the Notice below is for is the other case, a
/// session that really ran under a harness whose id Verkstead never wrote down.
/// [`store::newest_agent`] is what tells the two apart — one row per session, from
/// inside the transaction that opens its Capture.
///
/// Nothing here refuses and nothing waits on it. A read that fails, a write that
/// fails and a session Verkstead cannot name all leave the launch as Verkstead's
/// own Resume, which is a complete way to take the work up — and the one that can
/// be said in advance says so on the Timeline, the human pressing one thing and
/// seeing two outcomes from it.
async fn cut_off(state: &AppState, conversation_id: i64, mid_turn: MidTurn) {
    // Nothing was cut off, or nothing here is the one to say so: either way
    // there is nothing to write and nothing to tell anybody. Asked before any of
    // the reads below, this being the one answer already in hand.
    if mid_turn != MidTurn::PartWayThrough {
        return;
    }

    match store::carrying_a_conversation(&state.pool, conversation_id).await {
        // Nothing has been written, so this reading is the one that decides.
        Ok(false) => {}

        // An arrival's, an answer's or a *Keep it here*'s, already written with
        // the occasion it is to be said under.
        Ok(true) => return,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a conversation was already standing to be carried on failed, so the session started for this one is Verkstead's own resume");
            return;
        }
    }

    match store::newest_agent(&state.pool, conversation_id).await {
        // A session ran here, which is what makes this a cut-off at all.
        Ok(Some(_)) => {}

        // Nothing ever ran, so nothing was cut off: this is a first launch that
        // never reached a process, and Verkstead's own Resume is simply what it
        // always was. Nothing to tell anybody about.
        Ok(None) => return,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a session had run for a Conversation being started again failed, so the session started for it is Verkstead's own resume");
            return;
        }
    }

    // And whether the kernel is what cut it off, which is the one of these
    // occasions that carries anything besides the flag: the **Memory Ceiling**
    // the session passed, so that the note the launch primes it with can name it
    // (ADR-0032). See [`memory_killed`], and [`crate::memory_kills`], which is
    // what drives the launch this writes for.
    let memory_killed = memory_killed(state, conversation_id).await;

    // And the clause the Timeline says this under, which is that figure's other
    // reader: a kill where the kernel is what cut the session off, and the
    // ordinary cut-off where it is not. Read through
    // [`crate::carrying::Occasion::cut_off`] rather than decided here, so that
    // the row written below and the sentence written instead of it cannot
    // disagree about what happened.
    let occasion = crate::carrying::Occasion::cut_off(memory_killed);

    let continued = match store::the_last_session(&state.pool, conversation_id).await {
        Ok(Some(continued)) => store::Continued {
            cut_off: true,
            memory_killed,
            ..continued
        },

        // A session ran and Verkstead cannot name it — a backend that names none
        // and whose own id was never written down. Said on the Timeline, because
        // it is the reason the session in front of the human is not the one that
        // was mid-sentence.
        Ok(None) => {
            crate::carrying::instead(
                &state.pool,
                &state.nudges,
                conversation_id,
                occasion,
                &crate::carrying::Instead::NoSession,
            )
            .await;

            return;
        }

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the session a cut-off Conversation would be carried on from failed, so the session started for it is Verkstead's own resume");
            return;
        }
    };

    match store::continue_on_arrival(&state.pool, conversation_id, &continued).await {
        Ok(()) => tracing::info!(
            conversation_id,
            session = %continued.session_id,
            "the session that stopped here was cut off part way through its step, so the \
             launch starting now carries its conversation on",
        ),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "recording the conversation a cut-off session is carried on from failed, so the session started for it will be re-primed instead");
        }
    }
}

/// The **Memory Ceiling** the session that stopped here was killed for passing,
/// where the kernel is what cut it off (ADR-0032).
///
/// **Read in the recompute rather than at the launch**, which is the whole
/// reason the figure travels on the row at all: by the time a launch reads what
/// it is carrying on, the newest session of this Conversation is the carried one
/// and its own ending is unwritten. Here the killed session is still the newest,
/// and the row the reap wrote is already there — the same reading a follow-up's
/// cut-off makes of the same table, one column along. See
/// [`store::the_last_ending`].
///
/// **And read whoever is starting the work again**, rather than only where
/// [`crate::memory_kills`] drove the launch. A kill that happened is a fact about
/// the session being carried on, so a press the next morning carries it on with
/// the same sentence — the agent is picking up the same turn either way.
///
/// `None` is every other ending and every device with no ceiling, and a read
/// that fails is one too: the figure is a sentence in the note rather than the
/// carry-on itself, and a cut-off that could not name it is still a cut-off.
async fn memory_killed(state: &AppState, conversation_id: i64) -> Option<u64> {
    match store::the_last_ending(&state.pool, conversation_id).await {
        Ok(ending) => ending.and_then(|ended| ended.memory_killed),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether the session being carried on was killed for passing its memory ceiling failed, so the note it is carried on with says nothing about one");
            None
        }
    }
}

/// The same writing, where the reading was the **launch's** own to make.
///
/// [`cut_off`] with the answer already in hand, for the two directions whose
/// mid-turn is read where their session is launched rather than in the
/// recompute: an inline implementation, which is one session's worth of work
/// ending on a pull request, and a roadmap's own writing, which is one session's
/// worth ending on the document. Neither has a backlog to have been part way
/// through, and the driver that takes either of them up asks what the work is
/// already on before it decides there is a session to launch at all — so this is
/// called from the one arm of each that launches one, which is the arm where the
/// work is not finished. See [`MidTurn::AtTheLaunch`] for why it cannot be
/// written any earlier, and [`crate::runner::inline_again`] and
/// [`crate::runner::roadmap_again`] for the two readings themselves.
///
/// **And nothing is written for a Steer**, which is the one press that reaches
/// those two drivers meaning something else. A way back in picks the session
/// that stopped up where it left off; a steer is the human saying what is to
/// happen *instead*, which replaces that session (ADR-0020). The steer has
/// already spent whatever row was standing as it cleared the stop — see
/// [`crate::steering`] — so all there is to do here is not write a fresh one.
/// Asked once, here, rather than at each launch: the two directions are one
/// rule, and a guard at one of them would be a trap at the other.
///
/// Everything else is [`cut_off`]'s: the guard on a row already standing, the
/// silence where no session ever ran, the Notice naming why not where one ran
/// that Verkstead cannot name, and the launch left as Verkstead's own Resume
/// wherever any of it fails.
pub(crate) async fn cut_off_at_the_launch(
    state: &AppState,
    conversation_id: i64,
    again: crate::runner::Again,
) {
    if again == crate::runner::Again::ASteer {
        return;
    }

    cut_off(state, conversation_id, MidTurn::PartWayThrough).await
}

/// Start driving again everything a restart left, which is what a server does as
/// it comes up.
///
/// The whole of what a restart is: no driver survives the process, so every
/// Conversation the last server was driving is one nothing is driving now — a
/// grilling whose session was killed, a backlog between tasks, a wrap-up whose
/// watchers went with the process, a follow-up the human was mid-round of. Each
/// of them gets the recompute the button
/// gives, and starts driving again with nobody asked. There is nothing for a
/// human to press here: a restart is not a decision anybody took, and a
/// Conversation left standing still because Verkstead was upgraded is one that
/// would wait for however long it took somebody to notice.
///
/// **And a session cut off by the restart is carried on**, which costs this
/// nothing: the recompute reads the cut-off for itself, so a Conversation whose
/// session was mid-turn when the process went gets the harness's own resume and
/// one left cleanly between two steps gets Verkstead's — see [`cut_off`]. Which
/// is the whole reason that reading is made at the launch rather than written at
/// the stop. A restart, a kill and a crash each leave nothing running to write a
/// row with, and a shutdown is the same thing again: there is no graceful path
/// out of this process, so a server stopping is a server whose sessions stop
/// where they stand.
///
/// **Except where somebody decided to stop.** A stop [`store::Decision::decided`]
/// answers for is Verkstead or the human pulling the brake — the checks that
/// would not go green, a finish step with no pull request, a Stop pressed from
/// the menu, an account out of window — and a server coming back up is no reason
/// to think differently about any of them. Those wait for the press, whether or
/// not they are marked as waiting on anybody. A [`store::Decision::Circumstance`] is
/// the other half of the same record: nobody chose it, so it is taken up here.
/// And a stop left alone is a cut-off left alone with it: nothing is read and
/// nothing is written down, so the press it is waiting for finds the session
/// that stopped exactly as it stood.
///
/// A refusal is written down rather than logged, because a Conversation that
/// cannot be started is exactly the one somebody has to look at: it stops, with
/// the refusal as its Notice — see [`refused`].
///
/// **And never, on a server that runs no sessions**, which is the stand-down the
/// sweep makes for the same reason: nothing there can be started for any
/// Conversation, so every take-up would refuse and every refusal would stop a
/// Conversation to say the server has no agents. See [`crate::stalls::sweeping`].
///
/// The task is handed back rather than let go, because two sweeps wait for it —
/// see [`taken_up`], which is the one waiter both of them hear.
#[must_use = "the sweeps wait for what a restart takes up before they judge \
              whether anything is driving it"]
pub(crate) fn at_startup(state: &AppState) -> tokio::task::JoinHandle<()> {
    // Nothing to take up on a server that runs no sessions — see
    // [`crate::sessions::Sessions::runs_sessions`], which is the same stand-down
    // [`crate::stalls::sweeping`] makes right after this one and for the same
    // reason. Such a server can start nothing for any Conversation, ever: every
    // take-up below would refuse, and what the refusals leave is a stop on each
    // mid-run Conversation saying so — a report of the server rather than of the
    // work.
    //
    // Only the tests' routers are ever built that way, and what it costs them is
    // what it would cost a server: `router()` over a store the test then fills is
    // exactly how the viewer's fixtures are written, and a take-up landing
    // mid-write stops the Conversation being serialised.
    //
    // The handle is still handed back, because the sweep waits on it whatever it
    // did — and it is a task that has nothing to do rather than no task at all,
    // so the two stand down together rather than one waiting on the other.
    if !state.sessions.runs_sessions() {
        return tokio::spawn(std::future::ready(()));
    }

    let state = state.clone();

    tokio::spawn(async move {
        // Archived Conversations and all, whatever the switch stands at: what is
        // being looked for is work with nothing driving it, and an archived
        // Conversation is a Closed one — a state this sweep passes over below
        // rather than one the list should be deciding for it.
        let conversations = match store::conversations(&state.pool, true).await {
            Ok(conversations) => conversations,
            Err(error) => {
                tracing::error!(error = ?error, "listing the Conversations a restart left failed");
                return;
            }
        };

        for conversation in conversations {
            if !driven(&conversation.state) {
                continue;
            }

            match waiting_for_a_press(&state, conversation.id).await {
                Ok(true) => continue,
                Ok(false) => {}
                Err(error) => {
                    tracing::error!(error = ?error, conversation_id = conversation.id, "reading whether a Conversation was waiting on the human failed");
                    continue;
                }
            }

            tracing::info!(
                conversation_id = conversation.id,
                state = conversation.state.stored(),
                "a restart left a Conversation with nothing driving it, so it is being driven again",
            );

            match resume(&state, conversation.id, Resuming::Restarted).await {
                Ok(Resumed::Resumed) => {}
                Ok(refusal) => {
                    refused(
                        &state,
                        conversation.id,
                        &conversation.state,
                        refusal,
                        "as the server came back up",
                    )
                    .await;
                }
                Err(error) => {
                    tracing::error!(error = ?error, conversation_id = conversation.id, "starting to drive a Conversation a restart left failed");
                }
            }
        }
    })
}

/// Turn what the restart is taking up into a signal anything can wait on: `true`
/// once [`at_startup`] is over, whichever way it went.
///
/// A [`watch`] rather than the task itself, because there are two waiters and a
/// `JoinHandle` has one. Both of them ask the same question from the same end —
/// *is what the last server was running being driven again yet* — and both would
/// be wrong to ask it before: [`crate::stalls::sweeping`] would call every
/// resumed Conversation stalled, and [`crate::places::looking`] would count the
/// places they have not taken back yet and start over the top of them.
pub(crate) fn taken_up(resuming: tokio::task::JoinHandle<()>) -> watch::Receiver<bool> {
    let (told, resumed) = watch::channel(false);

    tokio::spawn(async move {
        if let Err(error) = resuming.await {
            tracing::error!(error = ?error, "taking up what was left running failed, so the sweeps judge what they find");
        }

        // Sent whether the take-up finished or fell over, because what waits on
        // it is waiting for the *attempt* to be over rather than for it to have
        // worked: a sweep held back for ever by a panicked resume would be a
        // server that never noticed anything again.
        let _ = told.send(true);
    });

    resumed
}

/// Whether this Conversation is stopped in a way only the human can undo, which
/// is the one thing a restart leaves alone.
///
/// [`store::Decision::decided`] is what says it: somebody decided, so nothing here
/// decides otherwise. Which of them decided is not this question — the human's
/// own press is left alone exactly as Verkstead's brake is, and what the two
/// differ about is the marks rather than the press they wait for. See
/// [`crate::stopping::stopped`], which asks the same question in front of a
/// launch.
async fn waiting_for_a_press(state: &AppState, conversation_id: i64) -> anyhow::Result<bool> {
    Ok(store::stopped(&state.pool, conversation_id)
        .await?
        .is_some_and(|stopped| stopped.decision.decided()))
}

/// Press Resume on a Conversation that has just been moved onto this device
/// (ADR-0020, *Transfer*).
///
/// **Resume is the standing way in, and this is the question it answers.** A
/// Conversation that has arrived is a Conversation nothing on this machine is
/// driving, in a state something ought to be driving — which is exactly the
/// condition a restart leaves behind and exactly the one the button is drawn on.
/// So the recompute is asked of the record as it now stands here: the lifecycle
/// that crossed, and the branch in the Worktree this device has just cut.
///
/// **What the session it starts *is*, is not this decision.** Where the harness
/// has a resume of its own and the log the memory sync carried over is really
/// here, the launch continues the conversation the agent was having on the other
/// machine rather than opening one — see [`crate::sessions`], which decides that
/// where the log is, and [`crate::peer::transfers`], which writes down what there
/// is to carry on from. Where it cannot, what this gives is what it has always
/// given: a fresh session re-primed from the record.
///
/// `from` is the machine the work came off, by the name this device knows it by:
/// it goes into the Notice a refusal writes, a Conversation that arrived and
/// could not be started being one whose human has to be told which of the two
/// things happened.
///
/// **A stop somebody decided on is left exactly where it stands**, which is the
/// rule a restart keeps and the same reasoning: a Conversation stopped by a press
/// or by Verkstead pulling the brake is waiting for a human, and moving it onto
/// another machine is not somebody deciding differently about it. The stop crossed
/// with the record, so the copy here reads as it read there and the press that
/// clears it is the human's. See [`waiting_for_a_press`].
///
/// Nothing is announced on the way out: either something starts, which shows up
/// on the Timeline as the session it is, or the refusal stops the Conversation
/// with a Notice saying so.
pub(crate) async fn on_arrival(state: &AppState, conversation_id: i64, from: &str) {
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id)
        .await
        .ok()
        .flatten()
    else {
        tracing::error!(
            conversation_id,
            "a Conversation that arrived here could not be read, so nothing was started for it",
        );
        return;
    };

    // Drafting, Done and Closed are states nothing was ever driving, so there is
    // nothing for an arrival to take up: a Draft does not move at all, and a Done
    // or Closed Conversation arrives as the record of work that has finished. The
    // same rule the button is drawn by — see [`driven`].
    if !driven(&conversation.state) {
        tracing::info!(
            conversation_id,
            state = conversation.state.stored(),
            "a Conversation arrived here in a state nothing drives, so nothing was started for it",
        );
        return;
    }

    match waiting_for_a_press(state, conversation_id).await {
        Ok(true) => {
            tracing::info!(
                conversation_id,
                from,
                "a Conversation arrived here stopped by a decision, so it waits for a press \
                 rather than being started",
            );
            return;
        }
        Ok(false) => {}
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a Conversation that arrived was waiting on the human failed");
            return;
        }
    }

    tracing::info!(
        conversation_id,
        from,
        state = conversation.state.stored(),
        "a Conversation was moved onto this device, so what ought to be running is being started",
    );

    match resume(state, conversation_id, Resuming::Arrived).await {
        Ok(Resumed::Resumed) => {}
        Ok(refusal) => {
            refused(
                state,
                conversation_id,
                &conversation.state,
                refusal,
                &format!("when the work arrived from {from}"),
            )
            .await;
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "starting the work a Conversation arrived with failed");
        }
    }
}

/// Start the work again for a session an answer ended to widen its sandbox
/// (ADR-0028, *The carrying-on is the Carried Conversation's, on this device*),
/// or kept here after it asked to move the work (ADR-0029: *Keep it here*, see
/// [`crate::placing`]).
///
/// **An arrival's recompute on the machine the work never left.** What the
/// session started is was written down before the old one was ended — see
/// `answer_additions`, which ended it — so the launch this makes is the harness's
/// own resume where it can be and Verkstead's own Resume where it cannot, exactly
/// as for a Conversation that has just landed. The registration is handed in, so
/// the Conversation never reads as undriven in between.
///
/// A refusal stops the Conversation with a Notice, the way an arrival's does:
/// nobody is holding a request open for it, and the session that was waiting has
/// gone.
pub(crate) async fn widened(state: AppState, conversation_id: i64, set_id: i64, driving: Driving) {
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id)
        .await
        .ok()
        .flatten()
    else {
        tracing::error!(
            conversation_id,
            "a Conversation whose sandbox an answer widened could not be read, so nothing was \
             started for it",
        );
        return;
    };

    let resumed = match driven(&conversation.state) {
        true => recompute(&state, &conversation, driving, Resuming::Widened).await,
        false => Ok(Resumed::NotDriven),
    };

    match resumed {
        Ok(Resumed::Resumed) => {}
        Ok(refusal) => {
            refused(
                &state,
                conversation_id,
                &conversation.state,
                refusal,
                &format!("when the session was carried on for question set {set_id}"),
            )
            .await;
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "carrying on a session an answer ended failed");
        }
    }
}

/// And carry the work on where the kernel killed the session for passing its
/// **Memory Ceiling** (ADR-0032).
///
/// **The one way back in that nobody asked for.** A kill is not a restart, not a
/// press and not an answer: the server read the fact off the cgroup as it reaped
/// the session, wrote the **Notice** saying so, and drives the next launch
/// itself — see [`crate::memory_kills`], which is the one caller and where the
/// decision is made. What a memory kill must not become is a **Stopped**
/// Conversation waiting for a press, a session that has just been told it took
/// 46 GB having somewhere obvious to go next.
///
/// [`widened`]'s shape, and for its reasons. The recompute is the press's, a
/// Conversation in Implementing needing the same thing whoever put it there; a
/// refusal is written down rather than handed back, because there is nobody
/// holding a request open for this and the Conversation it leaves is one nothing
/// is driving.
///
/// **The registration is taken here rather than handed in**, which is the one
/// place this parts from [`widened`] and from [`landed`]. The driver whose
/// session was killed is still holding its own across this call and lets go as
/// it returns — the register counts rather than flags, so a second one over the
/// top of it is the handover without a gap in it, and asking
/// [`crate::drivers::Drivers::driven`] would only read the driver that is on its
/// way out.
///
/// **And what the launch turns out to be is not this decision.** A session cut
/// off part way through its step is carried on by the harness's own resume, and
/// the reading that says so is [`cut_off`]'s, which this recompute passes
/// through like every other way back in — with the ceiling it passed written on
/// the row for the note to name. Where the kill landed between two steps there
/// is no conversation anybody is losing, and what starts is Verkstead's own
/// Resume, exactly as it would be for any other session that went wrong.
///
/// **Boxed, which is a fact about the compiler rather than about the work**, and
/// [`landed`]'s reason exactly: the recompute spawns the drivers, and a driver
/// whose session was killed reaches back here — `recompute` → a driver →
/// [`crate::memory_kills::carried_on`] → this → `recompute` is a cycle of `async
/// fn`s, and whether a future is `Send` is worked out from what it awaits. A
/// cycle of anonymous types gives that no place to start, so one edge of it is
/// given a name instead.
pub(crate) fn ran_out_of_memory(
    state: &AppState,
    conversation_id: i64,
) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
    Box::pin(async move {
        let Some(conversation) = store::load_conversation(&state.pool, conversation_id)
            .await
            .ok()
            .flatten()
        else {
            tracing::error!(
                conversation_id,
                "a Conversation whose session ran out of memory could not be read, so nothing \
                 was started for it",
            );
            return;
        };

        let resumed = match driven(&conversation.state) {
            true => {
                recompute(
                    state,
                    &conversation,
                    state.drivers.driving(conversation_id),
                    Resuming::RanOutOfMemory,
                )
                .await
            }
            false => Ok(Resumed::NotDriven),
        };

        match resumed {
            Ok(Resumed::Resumed) => {}
            Ok(refusal) => {
                refused(
                    state,
                    conversation_id,
                    &conversation.state,
                    refusal,
                    "when the session that ran out of memory was carried on",
                )
                .await;
            }
            Err(error) => {
                tracing::error!(error = ?error, conversation_id, "carrying a Conversation on after its session ran out of memory failed");
            }
        }
    })
}

/// Stop a Conversation nothing could be started for, with the refusal as its
/// Notice.
///
/// `occasion` is the clause the sentence opens on — *as the server came back up*,
/// or *when the work arrived from the-laptop* — because those are the two
/// presses nobody made and the human reading the Notice has to know which of
/// them this was. The words after it are the button's own: see [`why`].
///
/// A refusal nobody pressed for has nobody in front of it: the press answers the
/// browser that is holding a request open, and this answers nothing at all. So it
/// goes where the human will find it — the Timeline, in the words the button
/// would have used — and the Conversation stops rather than being swept a minute
/// later under *nothing is driving it*, which is the same Conversation described
/// by something that knows less.
///
/// [`store::Decision::Verkstead`], which is what it is: Verkstead looked at this
/// Conversation and decided nothing could be started for it. Nothing but the
/// human can change that, so the next restart leaves it alone rather than
/// refusing all over again — and it reaches a phone, a Conversation nothing will
/// ever pick up unasked being exactly the kind worth being told about.
///
/// A Conversation already stopped keeps the stop it has: there is one per
/// Conversation, and the first Notice is the one that explains it.
async fn refused(
    state: &AppState,
    conversation_id: i64,
    standing: &State,
    refusal: Resumed,
    occasion: &str,
) {
    let Some(why) = why(refusal) else {
        tracing::info!(
            conversation_id,
            ?refusal,
            occasion,
            "a Conversation moved on before it could be taken up, so nothing was written",
        );
        return;
    };

    let stopped = crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        crate::stopping::Decided::Verkstead,
        crate::stalls::driving(standing),
        &format!("Nothing could be started for it {occasion}. {why}"),
        crate::stalls::said_last(state, conversation_id).await,
    )
    .await;

    if let Err(error) = stopped {
        tracing::error!(
            error = ?error,
            conversation_id,
            ?refusal,
            "nothing could be started for a Conversation and the stop saying so could not be recorded"
        );
    }
}

/// Each refusal in the words the Notice says it in, or `None` where there is
/// nothing to write down.
///
/// The three that answer `None` are not refusals about the work at all: the
/// Conversation went, or moved out of a driven state, or something took it up
/// between the listing and the resuming. Whatever did that has already said so,
/// and a stop about it would be a stop nobody could act on.
///
/// The rest are the words the row's own refusals use, said as the reason half
/// of a Notice — see the viewer's `RESUME_REFUSAL` for the same list put to
/// somebody who is looking at the page.
fn why(refusal: Resumed) -> Option<&'static str> {
    Some(match refusal {
        Resumed::Resumed => return None,
        Resumed::NoSuchConversation | Resumed::NotDriven | Resumed::AlreadyDriven => return None,
        // A sentence of its own, as every one of these is: what it is read
        // after is "Nothing could be started for it as the server came back
        // up."
        Resumed::NowhereToWork => "There's no worktree on the record to work in.",
        Resumed::WorktreeRefused => {
            "Its worktree is gone, and git wouldn't make it again from the branch."
        }
        Resumed::NoDirection => "Nothing on the record says how the work is being built.",
        Resumed::NothingToWork => {
            "There's nothing left in `.tasks/` to work, and nothing on this branch ever \
             wrote a backlog, so nothing built here can be carried anywhere."
        }
        Resumed::NoGrillingPairing => "The grilling profile and model it runs under are gone.",
        Resumed::NoImplementationPairing => {
            "The implementation profile and model the work runs under are gone."
        }
        Resumed::NoFollowUpBrief => {
            "Nothing on the record says what the follow-up was opened about."
        }
        Resumed::NoInvestigation => {
            "Nothing on the record says what the investigation was opened about."
        }
    })
}

/// Take the stop away, and tell the open pages the badge has gone.
///
/// The Notice stays where it is: it is a record of a stop that really happened.
/// What goes is the state — the badge, the reset words beside the button, and
/// the guard that stops anything being launched behind it.
///
/// And a Stop asked for that has not landed goes with it, for the same reason:
/// what is being started here is the very thing it asked to come before, so a
/// request left behind would stop the run again at its next step. See
/// [`crate::stops`].
///
/// Nothing to clear is the ordinary case rather than a mistake: Resume is
/// offered on a Conversation that is merely undriven as much as on one that
/// stopped, and a restarted server's are all of the first kind.
async fn clear(state: &AppState, conversation_id: i64) -> anyhow::Result<()> {
    store::clear_stop(&state.pool, conversation_id).await?;
    store::forget_stop(&state.pool, conversation_id).await?;

    state.nudges.announce(Nudge::Conversation {
        conversation: conversation_id,
    });

    Ok(())
}

/// The same, plus the pending steer — what a press that is about to start
/// something does before it starts it.
///
/// **Resume is the opposite decision to Steer**, said out loud. Steer stops the
/// drive so the human can compose against a world that will not move under
/// them; Resume says carry on with what was already there. A form left standing
/// under a run that has started again is a form written against a world that
/// went — and the item drawn for it would go on saying the run had stopped
/// while a session worked in the Worktree. So the press that starts something
/// is the press that abandons it, and the human who wants both cancels the
/// steer rather than being given a stale one back.
///
/// **Only where the press started something.** Every refusal leaves the row
/// exactly where it stands, and leaves the stop standing with it: a press that
/// started nothing has decided nothing, about a half-written form or about a run
/// — see [`resume`], where a refusal over a session already working used to take
/// the stop away and no longer does.
///
/// **And only where a human pressed.** A server coming back up has read nothing
/// and decided nothing — see [`Resuming`] — and a restart that threw away an
/// afternoon's writing would be Verkstead deciding a steer on somebody's
/// behalf. It ordinarily never meets one anyway: the press that opens a pending
/// steer stops the Conversation as the human's own, and a restart leaves every
/// stop somebody decided on alone.
///
/// Before [`clear`] rather than after it, so that the one Nudge it announces
/// carries both: the badge going and the item going are one change to the page.
///
/// **An ending's landing does neither**, which is the whole of what
/// [`Resuming::Landed`] means here. Nobody pressed anything: the human ticked
/// **Nothing else** on a round and the investigation went back where it came
/// from, so a stop standing over the Conversation is one somebody decided on and
/// a steer half-written against it is still theirs to submit. What the landing
/// starts is a driver, and a driver is all it starts.
async fn starting(
    state: &AppState,
    conversation_id: i64,
    resuming: Resuming,
) -> anyhow::Result<()> {
    match resuming {
        // And a memory kill does neither: nobody pressed anything, and there is
        // no stop over the Conversation to take away — the kill wrote a Notice
        // and carried on. A stop standing over one is somebody's decision, so
        // clearing it here would be Verkstead overruling them.
        Resuming::Landed | Resuming::Widened | Resuming::RanOutOfMemory => Ok(()),
        Resuming::Restarted | Resuming::Arrived | Resuming::LoggedIn => {
            clear(state, conversation_id).await
        }
        Resuming::Pressed => {
            store::discard_pending_steer(&state.pool, conversation_id).await?;

            clear(state, conversation_id).await
        }
    }
}

/// Whether Resume is worth offering: the Conversation is in a state something
/// ought to be driving, and nothing is.
///
/// The rule the button is drawn by, said once here so that the page and the
/// press cannot come to different answers about it. It is deliberately the
/// smaller half of what [`resume`] asks — everything else is a refusal the human
/// gets to read, and a button that hid itself rather than saying *the backlog
/// has gone* would leave them exactly as stuck as the run stopping did.
pub(crate) fn ready(
    state: &AppState,
    conversation_id: i64,
    process: &store::Process,
    standing: &State,
    stopped: bool,
) -> bool {
    let by_its_session = crate::processes::runs(
        state,
        process,
        standing.stored(),
        crate::processes::INTERVIEW,
    );

    driven(standing)
        && (stopped
            || !state.drivers.driven(
                &state.sessions.working(),
                conversation_id,
                standing,
                by_its_session,
            ))
}

/// Whether this is a state something ought to be driving, which is the whole of
/// what Resume is offered on.
///
/// **Every state a Process declares**: each of them runs an Activity, and an
/// Activity running is something driving. The three that are left — drafting,
/// done and closed — are Verkstead's own and were never being driven by
/// anything, so a press on one is not a Conversation that stood still.
///
/// Said once here because three places ask it and none of them may answer it
/// differently: the button the page draws, the press that arrives, and the
/// restart that presses it for every Conversation the last server was driving.
fn driven(standing: &State) -> bool {
    standing.declared().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The device every Conversation started here is ranked by, named the way a
    /// cluster names one (ADR-0020, *Ranks*).
    const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

    /// A server that runs no sessions takes nothing up, so a Conversation
    /// mid-run is left exactly as it was found.
    ///
    /// The take-up would refuse — there is no agent to start anything with —
    /// and a refusal stops the Conversation with a Notice on its Timeline. That
    /// is a report of the server rather than of the work, and it lands
    /// asynchronously: [`crate::router`] over a store a test is still writing
    /// into is how the viewer's fixtures are written, and a stop arriving
    /// mid-write is a fixture nobody asked for. The stall sweep stands down for
    /// the same reason — see [`crate::stalls::sweeping`].
    #[tokio::test]
    async fn a_server_with_no_agents_leaves_a_conversation_mid_run_alone() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let repo = store::register_repo(&pool, dir.path(), "verkstead", "main")
            .await
            .unwrap()
            .expect("nothing is registered at that path yet");

        let conversation =
            store::start_conversation(&pool, repo.id, "outbound-retries", THIS_DEVICE, None)
                .await
                .unwrap()
                .expect("the Repo was just registered");

        // Grilling before the router exists, which is the shape that makes the
        // take-up certain rather than a race: what a restart looks at is
        // whatever the store already holds.
        store::start_in(
            &pool,
            conversation,
            &store::State::named("grilling"),
            "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7",
            std::path::Path::new("/var/lib/verkstead/worktrees/verkstead-outbound-retries"),
            &[],
        )
        .await
        .unwrap();

        let _app = crate::router(pool.clone());

        // Long enough for a take-up to have listed the Conversations and
        // written its refusal down. Nothing is being waited *for* here — the
        // assertion is that nothing happened — so a generous wait only makes it
        // a firmer answer.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        assert!(
            store::stopped(&pool, conversation).await.unwrap().is_none(),
            "a server with no agents has nothing to say about a Conversation it \
             was never going to drive",
        );
    }
}

//! The wrap-up self-review: the one session that reads the branch whole, and
//! what becomes of what it finds.
//!
//! There are no per-commit review states anywhere in Verkstead. Commits are
//! events to read, and this is where problems get raised instead — once, about a
//! branch, by a session with fresh context. The sessions that wrote the work each
//! saw one task and none of them saw the pull request; this one sees nothing else.
//!
//! **It proposes, and then it fixes what was agreed to.** What it produces first
//! is one Question Set on the Timeline, a Question per finding, offering each
//! credible way of fixing that finding as an Option of its own with leaving it
//! alone always among them — which is what puts the human in the loop without
//! putting them at a terminal. Then it stays where it is: the ask blocks until
//! they answer, and when the answers come back the same session fixes each
//! finding they accepted, the way they chose, commits, pushes and ends. A
//! finding they declined is never raised again.
//!
//! One session for the lot of it, because a handful of fixes is not a handful of
//! pieces of work. The session that raised them is the one that read the branch,
//! and the one whose findings the human answered with words beside them; a fresh
//! session per finding would throw all of that away and re-read the diff to get
//! half of it back.
//!
//! **One review however many pull requests the work is on**, for the same reason
//! one is one review of one branch. A Conversation that committed in a companion
//! ends on a pull request there too, and the change in the companion and the
//! change here that needed it are one thing to judge: two sessions each seeing
//! half would each be stuck inside the very frame this phase exists to escape. So
//! the session is told where every one of them is — the repository, the number,
//! the URL and the worktree to read it in, [`across`] — and it settles once,
//! having read the lot. A Conversation whose work touched nothing else is told
//! what it has always been told.
//!
//! **What is already on the pull request is part of what it reads.** A human who
//! commented before the review started has said something about this branch, and
//! this is the session that reads the branch — so those comments go into its
//! prompt whole and what they ask for is proposed in the same Set, beside the
//! findings it made itself. Which is what stops them being acted on ungated: they
//! are recorded as addressed as this session is dispatched, so no batch session is
//! later sent to do what nobody agreed to. The Wrap-up Activity reads them.
//!
//! **A Conversation may be wrapped up with no review at all.** *No review* is a
//! row of the Review picker on the setup card, and a Conversation whose human
//! picked it settles this the moment its wrap-up looks — no session, no
//! Worktree wanted, nothing on the Timeline. Everything else the wrap-up does
//! is untouched: the checks are watched and fixed on their two attempts apiece,
//! what is said on the pull requests is answered in batches, and the whole
//! thing goes Done when the suites are green. See [`skipped`].
//!
//! **And a Conversation whose Process never reads a branch is the same thing
//! reached the other way.** A **Fix Merge Issues** wraps up narrowed to what
//! GitHub refuses a merge for, so this settles the moment its wrap-up looks,
//! exactly as *No review* does — and it is read off the Process rather than off
//! the Review Pairing that Process never waits on. See [`skipping`], and
//! [`crate::conversations::narrows_the_wrap_up`].
//!
//! The settle is what carries that, rather than a rule somewhere reading the
//! pick: what the rest of a wrap-up waits on is *the review is over*, and a
//! review that was never to happen is over. Which is also why nothing further
//! down the ladder has to know — a batch session is dispatched once the review
//! has settled, and that is as true of one settled without a session as of one
//! settled by a session that found nothing.
//!
//! A review that finds nothing and was given nothing asks nothing. It says so as
//! the last thing it prints — which is what the Timeline shows of a session — and
//! ends. A Set with no findings in it would be a row for the human to dismiss,
//! and the point of the phase is to spend their attention only where there is a
//! decision. Comments asking for work are that decision's other source: a review
//! with nothing of its own to raise still proposes about them.
//!
//! **The review settles when its session ends cleanly**, which is the one moment
//! everything it was sent to do is certainly over: the branch read, the findings
//! put, whatever the human picked carried out. Answering the Set settles nothing
//! — the Response is what the session acts on, and it is still acting when it
//! arrives.
//!
//! Nothing is asked of the record about what it did with the answers. The
//! session is the one thing that read what the human picked and the one thing
//! that carried it out, so *it ended cleanly* is the whole of the report: a
//! Verkstead that read the picks back and audited the branch against them would
//! be second-guessing the only participant that was there.
//!
//! **A finding too big for the sitting can be split out instead.** Where the
//! review judges one more work than it can do between the answers and its push,
//! it offers that as an Option of its own — and where the human picks it, what
//! the session writes for that finding is a `.tasks/` backlog rather than a fix.
//!
//! **The backlog on the branch is what says so**, and it is the only thing that
//! does. A review session that ends cleanly having committed a fresh `.tasks/`
//! list is a Conversation with work to build: it goes back down the ladder,
//! Wrapping to Implementing, the list worked a session at a time as any other
//! is, and the finish that follows the last task wraps it up again on the pull
//! request it already had, reviewed afresh. See
//! [`crate::runner::build_the_split_out`].
//!
//! Read off the Worktree rather than off what was picked, because the Worktree
//! is where the picking landed: the session was answered, wrote what it was
//! answered into writing and committed it, and a list sitting on the branch is
//! that having happened. An Option nothing was ever written for is a session
//! that changed its mind between the ask and the doing, which is its to change.
//!
//! **A review whose session is gone is one to carry on** (ADR-0030). Two things
//! arrive there — a session that fell over, and a server that came back up over
//! a wrap-up whose review was still running — and both are the same fact,
//! because a session lives and dies with the process that started it. But the
//! one session that could have finished this review is the one that read the
//! branch and made the findings, so what the review gets is that session
//! resumed rather than a stranger sent to finish somebody else's work: it comes
//! back to its own ask with the whole of its reading behind it. See
//! [`picked_up`].
//!
//! **And the fresh reading is the fallback under it.** Where there is nothing to
//! carry on — a branch nobody has read, a harness that refuses, a record that is
//! not where it looks — a session as new as the first reads the branch as it now
//! stands, anything the gone session did land included, so whatever is still
//! worth raising is raised again and whatever was already put right is not.
//!
//! **So nothing the human was asked goes off at the stop.** The propose-then-fix
//! shape has one session hold the whole of a review, its ask included, so the
//! Set a session goes in the middle of is one its own reader is coming back for:
//! it stays open across the stop, answerable from a phone while the run waits,
//! and the stop's words say so. What closes it is the launch that finds the
//! resume cannot be made after all — see [`closed`] — which is the same moment
//! the branch is read afresh instead, a Set left standing in front of that
//! reading being a second review nothing would recognise.
//!
//! So the review is asked about every time anything starts a wrap-up's watchers,
//! rather than only where nobody has read the branch — and every one of them
//! means the same thing by the review it finds asking: the human's Resume, a
//! login's own carry-on after a sign-out, a restart's startup pass and an
//! arrival alike. The stop over a gone review session is written where that
//! session *ends* — see [`over`] — rather than by the watchers that come back to
//! it.
//!
//! **One agent in one Worktree**, which is what the turns are for. The checks are
//! being watched at the same time as this runs, and a fix session dispatched
//! mid-review would end the review where it stood — starting a session for a
//! Conversation ends the one it already has. So the review waits for the
//! Worktree and holds it until its session is done, the wait on the human
//! included, and the checks watcher tries for it and comes back later.
//!
//! Which leaves a check that goes red mid-wait with nobody to fix it, so **the
//! woken session fixes it too**: the reviewing skill has it read the pull
//! request's own check state once the answers arrive and put right whatever is
//! failing, beside the findings they accepted and before its push. Queueing it
//! instead would be a fix session dispatched hours later about a suite nobody had
//! looked at since. It costs the check none of its two attempts — those are spent
//! where a session is dispatched, and the watcher never dispatched this one — so
//! anything still red once the Worktree is free meets the watcher's ordinary
//! flow, whole. See [`crate::checks`].
//!
//! **And the Turn is not the whole of that**, because this runs before it takes
//! one: a suite already red when the pull request opened is a poll that can take
//! the free Worktree in front of the reading, and a check's goes spent there end
//! in a stop this wakes into and answers [`Wanted::Nothing`] to. So the watcher
//! holds off while the branch is unread as well as while it is held — see
//! [`unread`], which is the reading it asks for, and which stops being true the
//! moment a branch has been read once.

use verkstead_schema::Nudge;

use crate::AppState;
use crate::store;

/// Whether the **Wrap-up** Activity is to launch the review now — see
/// `plugins/activities/wrap-up`, which asks whenever it has nothing running and
/// the review is not settled.
///
/// *No review running* is two different situations, and **ADR-0030 makes one
/// answer of them**. One is a branch nobody has read. The other is a review
/// whose session is no longer there to finish it, which no amount of waiting
/// resolves by itself — and which is *carried on* rather than started over or
/// stopped over, from whichever way back in finds it. So both are `true`, and
/// what the launch then makes of the Set that session was idling on is
/// [`picked_up`]'s: held for the session about to resume it rather than locked.
///
/// **Which is why `afresh` decides nothing here any more.** It used to part the
/// press from every other way in — the press reading past a review found asking
/// and the rest stopping over it a second time — and there is nothing left for
/// them to differ over: the carry-on is the answer whoever is looking, the
/// resolve press included. It stays in the interface because the component's
/// world says it; see [`crate::wrapping::watching`], which starts them all.
///
/// A review there is to be none of is settled here and is `false`, as are a
/// review already settled, a Conversation that has stopped wrapping up, and
/// driving that has stopped. None of those is a failure: most of the time
/// something else has already seen to it.
///
/// **Asked with the Worktree in hand**, tried rather than waited for: a live
/// review holds it for as long as its session lives, the wait on the human
/// included, so anything that gets it is looking at a Worktree with no agent in
/// it — which is what tells a review whose session is gone from one sitting on
/// its ask. A Worktree that is busy is `false`, and the next round asks again.
pub(crate) async fn wanted_now(state: &AppState, conversation_id: i64, _afresh: bool) -> bool {
    match wanted(state, conversation_id).await {
        Wanted::Nothing => return false,
        // Nothing is launched and no Worktree is wanted, so this settles where
        // it stands rather than waiting on whatever is working — see
        // [`skipped`].
        Wanted::Skipped => {
            skipped(state, conversation_id).await;
            return false;
        }
        _ => {}
    }

    let Some(_turn) = state.sessions.try_turn(conversation_id) else {
        tracing::debug!(
            conversation_id,
            "something is working in the Worktree, so the review is looked at later",
        );
        return false;
    };

    // Asked again with the Worktree in hand, because everything it asked about
    // moves while something else holds it.
    match wanted(state, conversation_id).await {
        Wanted::Nothing => false,
        Wanted::Skipped => {
            skipped(state, conversation_id).await;
            false
        }
        Wanted::Review => true,

        // A review whose session is gone is carried on rather than stopped over
        // — ADR-0030 — so this launches too, and what it was idling on is held
        // for it by [`standing_for_a_launch`] as the prompt is built.
        Wanted::Unattended(_) => true,
    }
}

/// Settle the review of a Conversation there is to be none of: one whose human
/// picked *no review*, or one whose Process never reads a branch.
///
/// The one wrap-up step that runs no session. What the settle is for is the
/// same either way — it is what the rest of the wrap-up reads to know the
/// branch has been seen to, and what lets a batch session be dispatched about
/// what is on the pull request — so the wrap-up from here on is exactly the one
/// a review that found nothing leaves behind: the checks with their two fix
/// attempts apiece, the comments answered in batches, and Done once the suites
/// are green. On a narrowed one there are no batches either: its wrap-up is
/// started with the comments watcher off — see
/// [`crate::conversations::narrows_the_wrap_up`].
///
/// Nothing is written to the Timeline for it. What the human picked is on the
/// setup card and read on the details pane ever after, the Process is on the
/// pane beside it and said in the note the take-up wrote, and a Notice saying the
/// review that was never going to happen did not happen would be a row to
/// dismiss.
async fn skipped(state: &AppState, conversation_id: i64) {
    settle(state, conversation_id).await;

    tracing::info!(
        conversation_id,
        "this Conversation is not to be reviewed, so the wrap-up carries on without one"
    );
}

/// What the one review session a wrap-up gets is told: the documents, every pull
/// request the work ended up on where there are several — see [`across`] — and
/// `said`, what was standing on them as it starts, which the Activity read and
/// is about to mark addressed.
pub(crate) async fn prompt(
    state: &AppState,
    conversation_id: i64,
    said: Option<String>,
) -> Result<String, String> {
    let Some(documents) = crate::runner::documents(state, conversation_id).await else {
        return Err("The documents the work is written down in couldn't be read.".to_owned());
    };

    tracing::info!(
        conversation_id,
        "the pull request the work is on wants reading, so a review session is starting"
    );

    // Every pull request the work ended up on, because one review reads the whole
    // of it and the whole of it may be several branches. Read here rather than
    // passed in for the reason everything in this module reads the record: what
    // started this may have been a finish, a restart or a press, and none of them
    // knows what the companions were covered with.
    let on = across(state, conversation_id).await;

    Ok(crate::skills::reviewing(
        documents.skills,
        &documents.brief,
        documents.handoff(),
        on.as_deref(),
        said.as_deref(),
    ))
}

/// Write down that the review session a way back in found gone is carried on,
/// and hold the Question Set it was idling on for it.
///
/// **The Set standing is the reading.** A review settles only when its session
/// ends cleanly, or when that session sends the Conversation back to build what
/// it split out, so the settle is the review's one turn boundary: an unsettled
/// review with a proposal standing and no agent in the Worktree is one whose
/// session went part way through its step, however it went. A session that
/// exited cleanly on its own ask went part way through too, the wait being what
/// it was in the middle of, and one that went after the answers came back was
/// part way through the fixing. It is also the only evidence there is that a
/// review session ran here at all — nothing marks a Set as the review's and
/// nothing records what any session was sent for, see [`store::last_proposal`] —
/// so a review that went before it had asked anything is read as a branch nobody
/// has read, and the fresh reading is what it gets.
///
/// **And the session that asked it has to still be the newest on the record**,
/// which is the other half of the same reading and not a second question: the
/// proposal says a review session ran, and this says the conversation the record
/// would carry on is that session's rather than somebody else's. Nothing records
/// a session's role, so the two have to be asked together — see
/// [`standing_to_be_carried_on`], which is where the whole of it is written up.
///
/// **Written in front of the launch, because the launch is what spends it.** The
/// wrap-up's watchers may launch nothing whatever — a review already settled, a
/// Conversation that has stopped wrapping up — and a row nothing spends is one
/// the next session of the work takes up and is told to resume a conversation
/// that had nothing to do with it. Which is why an inline implementation and a
/// roadmap's own writing write theirs at their launches as well. See
/// [`crate::resume::cut_off_at_the_launch`].
///
/// **And every way back in reaches here**, because every one of them starts the
/// wrap-up's watchers and they all ask the record the same question: the human's
/// Resume, a login's own carry-on after a sign-out, a restart's startup pass, an
/// arrival, and an answer that widened the sandbox. A restart has nobody to ask
/// and takes a circumstance stop up unasked, so what it finds of a review the
/// process took away is carried on with nothing pressed — see
/// [`crate::resume::at_startup`], and [`crate::signouts::logged_in`].
///
/// **And a Steer never arrives here**, which is the one press that would mean
/// something else by this reading: it writes a move into Wrapping of its own as
/// it goes and this wrap's proposals are read from the newest such move on, so
/// what a steer into Wrapping finds is a branch nobody has read — which is the
/// human saying read it again. It has spent whatever row was standing into the
/// bargain, as it cleared the stop. See [`crate::steering`].
///
/// What comes back is what the launch is handed to make good — see
/// [`PickedUp`]: the Set **held** open for the session coming back to it, or,
/// where the human has answered it already, the same Set to **say went nowhere**
/// if that resume cannot be made. The launch settles both on every way its own
/// resume comes out *no*, and says on the Timeline which way that was. See
/// [`crate::sessions::Held`], and [`crate::carrying`].
pub(crate) async fn picked_up(state: &AppState, conversation_id: i64, set_id: i64) -> PickedUp {
    // Whether the Set is still the human's to answer, which is what parts a
    // review cut off on its own ask from one cut off while it was acting on the
    // answers. Only the first has anything to hold: an answered Set has nobody
    // waiting on it, and the session carried on over one has its Answers.
    let standing = unanswered(state, set_id).await;

    if !standing_to_be_carried_on(state, conversation_id, set_id).await {
        match standing {
            true => closed(state, conversation_id, set_id).await,

            // And where they had already answered, what the fresh reading about
            // to start costs them is said rather than locked: the session that
            // held their picks is the one not being carried on, so nothing is
            // going to read what they decided. Said here because the reading
            // starts a moment later — the launch's own fallback says it from
            // there, where the resume is what fails. See
            // [`crate::carrying::stranded`].
            false => {
                crate::carrying::stranded(&state.pool, &state.nudges, conversation_id, set_id)
                    .await;
            }
        }

        return PickedUp::default();
    }

    tracing::info!(
        conversation_id,
        set_id,
        standing,
        "the review session that put this wrap's findings up went part way through its \
         step, so the session starting now carries its conversation on",
    );

    match standing {
        true => PickedUp {
            held: vec![set_id],
            stranded: None,
        },
        false => PickedUp {
            held: Vec::new(),
            stranded: Some(set_id),
        },
    }
}

/// What a way back in found of this wrap's review, handed on to the launch that
/// is about to try the resume.
///
/// **Two promises rather than one, because the Set is in one of two states and
/// each costs something different if the resume cannot be made.** Still the
/// human's to answer, and what the fallback costs is a question standing in front
/// of nobody, so it is held and locked. Already answered, and it costs the
/// Answers reaching no session at all, so there is nothing to lock and something
/// to say. Never both: one Set, one state.
///
/// Empty from the fresh reading, which is a launch that promises nothing and
/// settles nothing.
#[derive(Debug, Default, Clone)]
pub(crate) struct PickedUp {
    /// The Set left open rather than locked, for the session coming back to it.
    pub(crate) held: Vec<i64>,

    /// And the Set already answered whose Answers nothing will read where the
    /// resume comes out *no* — see [`crate::carrying::stranded`].
    pub(crate) stranded: Option<i64>,
}

/// Whether there is a conversation standing to be carried on here **and it is
/// this review's**, which is the whole of what [`picked_up`] has to be sure of
/// before it hands the launch a resume to make.
///
/// **A row already standing is one of the other three occasions'** — an arrival,
/// an answer that widened the sandbox, a *Keep it here* — written with the
/// session that was really mid-turn and the occasion to say it under. It is not
/// this reading's to second-guess, and walking away from one would be worse than
/// second-guessing it: a row nothing spends is one the next session of the work
/// takes up and is told to resume a conversation that had nothing to do with it.
/// So it stands, and what follows is asked only where this reading is the one
/// that would write the row.
///
/// **And what it asks is whether the newest session is the one that asked.** The
/// row a cut-off writes names the Conversation's newest session, whatever it was
/// sent for, nothing recording a session's role — see
/// [`store::the_last_session`]. This reading has waited on the Turn to get here,
/// and the Worktree stands free between a way back in and that wait landing: a
/// fix session dispatched at a red check inside that window is the newest session
/// with no part in this review at all, [`crate::checks`] taking the Turn with a
/// try rather than queueing for it. Carried on as the review, such a session is
/// handed a note naming questions it never asked, and its own clean end settles a
/// review of a branch nobody read. So the row goes in only where nothing has run
/// since the findings went up, and where something has, the fresh reading this
/// sits in front of is what the review falls back to — the Set closed with it, as
/// on every other way the resume cannot be made. See
/// [`store::the_last_session_asked`].
async fn standing_to_be_carried_on(state: &AppState, conversation_id: i64, set_id: i64) -> bool {
    if crate::runner::carrying_on(state, conversation_id).await {
        return true;
    }

    if !asked_by_the_last_session(state, conversation_id, set_id).await {
        tracing::info!(
            conversation_id,
            set_id,
            "a session has run since this wrap's findings went up, so the newest conversation \
             on the record is not the review's to carry on and the branch is read afresh",
        );

        return false;
    }

    crate::resume::cut_off_at_the_launch(state, conversation_id, crate::runner::Again::AWayBackIn)
        .await;

    crate::runner::carrying_on(state, conversation_id).await
}

/// Whether the newest session on the record is the one that put `set_id` up.
///
/// A read that fails reads as *no*, which sends the review to its fresh reading:
/// what a *yes* allows is a conversation carried on as this review, and a store
/// that will not say whose conversation it is is no grounds for carrying one on.
/// The same way round the rest of this module reads one that will not answer.
pub(crate) async fn asked_by_the_last_session(
    state: &AppState,
    conversation_id: i64,
    set_id: i64,
) -> bool {
    match store::the_last_session_asked(&state.pool, conversation_id, set_id).await {
        Ok(asked) => asked,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, set_id, "reading whether the newest session is the one that put this wrap's findings up failed, so the branch is read afresh");
            false
        }
    }
}

/// What a way back in found of this wrap's review, for the launch that is about
/// to try the resume — see [`picked_up`], whose promise this is what keeps.
///
/// Asked inside the review's own launch, once the Turn is in hand and before
/// the session is started — see [`crate::lending::Lent::launch`], which sets
/// what this answers on that launch so that a Set held is left open across it
/// and a Set stranded is said.
///
/// **Behind the Turn rather than where the component asked for its prompt**,
/// because the reading turns on which session is the Conversation's newest: the
/// Worktree stands free between the prompt and the launch, and a fix session
/// dispatched at a red check in that window would be the newest session with no
/// part in this review — see [`standing_to_be_carried_on`]. A launch that never
/// got the Turn reads nothing here and so spends nothing.
pub(crate) async fn standing_for_a_launch(state: &AppState, conversation_id: i64) -> PickedUp {
    match wanted(state, conversation_id).await {
        Wanted::Unattended(set_id) => picked_up(state, conversation_id, set_id).await,
        _ => PickedUp::default(),
    }
}

/// The skill the review session runs inside, which the Wrap-up Activity asks
/// for by name — see `REVIEWING` in the component. Named here because a launch
/// of it that cannot be made is the one launch the host stops the run over.
pub(crate) const REVIEWING: &str = "verkstead/reviewing";

/// Stop the run: no session could be started to read the branch, so nothing has
/// reviewed it and nothing is going to.
///
/// **The floor under the hold-off** the checks watcher keeps while a branch is
/// unread — see [`unread`]. Every other way a reading ends leaves the wrap-up
/// something to move on from: a settle, a stop, or a carry-on that starts the
/// watchers again. A launch that never happened leaves none of the three, and
/// [`wanted`] would go on answering [`Wanted::Review`] for as long as the server
/// is up — the checks held off poll after poll, Done waiting on a settle nothing
/// will write, and the stall sweep passing over a Conversation whose watcher is
/// still registered as its driver. A wrap-up standing still in silence, which is
/// the one thing a stop exists to not be.
///
/// Reachable wherever a session cannot be launched: the Pairing the review runs
/// under removed, a server with no agent or no image of its own, a sandbox that
/// will not build, a Profile whose account is on another device and could not be
/// fetched. See [`crate::runner::Reviewed::NotStarted`], which is where they all
/// come to one answer.
///
/// [`store::Decision::Verkstead`] and no evidence, for [`stopped`]'s reasons and
/// one of its own: a wrap-up that carried on without its review would reach Done
/// over a branch nobody read, and there is no session here whose tail could say
/// why — a launch that failed before the Timeline Event is one of the ways in.
/// What the launch did have to say is in the log, and on the Timeline where it
/// got far enough to open an Event to say it in.
pub(crate) async fn never_started(state: &AppState, conversation_id: i64) {
    tracing::error!(
        conversation_id,
        "no session could be started to read the branch, so the run stops rather than hold \
         this wrap-up's checks off for a review that is never going to happen",
    );

    if let Err(error) = crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        crate::stopping::Decided::Verkstead,
        "reviewing the branch the pull request is on",
        "No session could be started to read the branch, so nothing has reviewed it. \
         Resuming reads it afresh.",
        None,
    )
    .await
    {
        tracing::error!(
            error = ?error,
            conversation_id,
            "no session could be started to read the branch and the stop saying so could \
             not be recorded"
        );
    }
}

/// Every pull request this Conversation's work ended up on, written out for the
/// session that is about to read the whole of it.
///
/// One review across all of them — the work was conceived as one Conversation
/// and reads best whole, a change in a companion and the change here that needed
/// it being one thing to judge — so what the session is told is where the whole
/// of the work is: the repository each pull request was opened in, its number,
/// its URL, and the worktree that repository's branch is checked out in. A
/// session starts in the Conversation's own worktree and both `git` and `gh` read
/// their repository from wherever they are run, so one left where it landed would
/// read the same diff twice and the companion's never.
///
/// `None` where there is one, which is the ordinary Conversation and is told what
/// it has always been told: the branch this worktree is on is the whole of the
/// work, and a list naming the one pull request it is already reading would be a
/// heading over something the prompt says twice.
///
/// A pull request whose Repo or checkout is gone is left out rather than named
/// without one — there is nowhere to send anybody to read it — and a Conversation
/// or a store that will not answer is the same as one pull request: the review
/// reads the branch it is standing in, which is what it does today.
pub(crate) async fn across(state: &AppState, conversation_id: i64) -> Option<String> {
    let conversation = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return None,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the Conversation whose pull requests to review failed");
            return None;
        }
    };

    let opened = match store::pull_requests(&state.pool, conversation_id).await {
        Ok(opened) => opened,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading which pull requests the review reads failed");
            return None;
        }
    };

    let listed: Vec<String> = opened
        .iter()
        .filter_map(|(repo, pull_request)| {
            let watched = crate::wrapping::watched(&conversation, repo.id, pull_request)?;

            // The branch it goes into beside where it is, because a reading
            // session holds the branch against its base with git now rather
            // than asking a forge's own tool for a diff — see
            // [`crate::skills::forged`], which says the same of the
            // Conversation's own. A row written before Verkstead wrote the
            // base down says nothing about it rather than guessing.
            let into = match pull_request.base.as_deref() {
                Some(base) => format!(", which goes into `{base}`"),
                None => String::new(),
            };

            Some(format!(
                "- {}, at {}{into} — its worktree is at `{}`.",
                crate::wrapping::named(&watched),
                pull_request.url,
                watched.worktree.display(),
            ))
        })
        .collect();

    if listed.len() < 2 {
        return None;
    }

    tracing::info!(
        conversation_id,
        pull_requests = listed.len(),
        "the work is on more than one pull request, so the review is told where each is",
    );

    Some(listed.join("\n"))
}

/// The review session is over: settle the review, send the work back to be
/// built, or stop the run.
///
/// Nothing is asked of the record about what it did. The session is the one
/// thing that read the human's picks and the one thing that carried them out, so
/// how it ended is the whole of its report — and what it left on the branch is
/// the rest of it.
///
/// `ended_badly` is how it ended where it did not end well, and the Timeline
/// Event it was printing into. A session that ended badly is a review that did
/// not finish, whatever it had got to by then, and that stops the run.
///
/// **This is the one place a gone review stops the run.** The watchers that come
/// back to one carry it on instead — see [`picked_up`] — so what is left here is
/// the stop itself: the session has gone, and until somebody or something starts
/// the run again there is nobody to read what the human answers.
///
/// Nothing at all where the run was stopped from outside while it ran, or the
/// Conversation is not wrapping up any more: the human closed or force-stopped
/// it out from under the wrap-up, or the account ran out of window, and either
/// way what happened is on the record already. See
/// [`crate::sessions::Ended::on_purpose`].
pub(crate) async fn over(
    state: &AppState,
    conversation_id: i64,
    ended_badly: Option<(String, i64)>,
) {
    if !crate::wrapping::still_going(state, conversation_id).await
        || crate::stopping::stopped(state, conversation_id).await
    {
        tracing::info!(
            conversation_id,
            "the review session was stopped from outside, so nothing is asked about it"
        );

        return;
    }

    // A session that put its findings up and then went — cleanly or otherwise —
    // leaves a Set with nobody behind it for as long as the run is stopped, so
    // the run stops rather than waiting on an answer nothing here would act on.
    // The questions stay open across it, the reader being the one a way back in
    // brings back — see [`abandoned`].
    if let Some(set_id) = asked(state, conversation_id).await
        && unanswered(state, set_id).await
    {
        return abandoned(state, conversation_id, set_id, ended_badly).await;
    }

    if let Some((how, writing)) = ended_badly {
        return stopped(state, conversation_id, &how, writing).await;
    }

    // Everything it was sent to do is done: the branch read, whatever it found
    // put to the human, and whatever they picked carried out.
    carried_out(state, conversation_id).await
}

/// What a review that did everything it was sent to do leaves behind: a wrap-up
/// with one less thing to wait on, or a Conversation on its way back to being
/// built.
///
/// Which of the two is a fact about the branch. A session answered into writing
/// a `.tasks/` backlog rather than fixing something where it stood has committed
/// one, and a wrap-up that settled over the top of it would reach Done with
/// agreed work nobody had worked. Anything else is the ordinary end: whatever
/// was accepted is pushed and the review is over.
///
/// The list is the whole signal, and it is asked of the Worktree rather than of
/// any record of what was picked. A wrap-up reaches here having had its backlog
/// taken away by the finish step that opened the pull request, so a `.tasks/`
/// list on the branch is one this review's own session wrote.
async fn carried_out(state: &AppState, conversation_id: i64) {
    if backlog(state, conversation_id).await {
        return built_instead(state, conversation_id).await;
    }

    settle(state, conversation_id).await;

    tracing::info!(
        conversation_id,
        "the review is over, so the wrap-up carries on"
    );
}

/// Send the Conversation back down the ladder to build what the review split
/// out.
///
/// The one move out of Wrapping there is, and the review's settle goes with it —
/// see [`store::implement_again`], which does both in one transaction. So there
/// is nothing to settle here and nothing to unsettle: this review is over
/// without ever having been settled, and the one the second wrap runs is a fresh
/// reading of a branch that has since been built on.
///
/// The backlog is then worked exactly as any other is, in a task of its own —
/// spawned rather than awaited, because the Turn this Conversation's Worktree is
/// under is still held by the review that is calling this, and the first session
/// of the backlog needs it.
///
/// Anything but a move that was made leaves it where it is, with the reason in
/// the log: a Conversation closed out from under the session that wrote the
/// backlog is not one to start building.
async fn built_instead(state: &AppState, conversation_id: i64) {
    // Out of the state it is wrapping up in and into the one its manifest maps
    // the task-list Direction to, which is where a backlog is built: a review
    // answered into splitting work out has made the work a backlog, so the
    // Process's own answer to *where a backlog is built* is where it goes.
    let Some(conversation) = store::load_conversation(&state.pool, conversation_id)
        .await
        .ok()
        .flatten()
    else {
        return tracing::error!(
            conversation_id,
            "there is no Conversation left to build the backlog its review wrote"
        );
    };

    let standing = store::State::named(crate::processes::standing_in(&conversation));

    let Some(building) = crate::processes::directed(
        state,
        &conversation.process,
        verkstead_schema::Direction::TaskList,
    ) else {
        return tracing::error!(
            conversation_id,
            "the Process of a review that split work out maps no state to build a backlog in, \
             so the backlog was not started"
        );
    };

    match store::implement_again(&state.pool, conversation_id, &standing, &building).await {
        Ok(store::Rebuilding::Started) => {}
        Ok(store::Rebuilding::NotWrapping) => {
            return tracing::info!(
                conversation_id,
                "the Conversation stopped wrapping up, so the backlog its review wrote \
                 was not started"
            );
        }
        Ok(store::Rebuilding::NoSuchConversation) => {
            return tracing::error!(
                conversation_id,
                "there is no Conversation left to build the backlog its review wrote"
            );
        }
        Err(error) => {
            return tracing::error!(
                error = ?error,
                conversation_id,
                "sending a Conversation back to build what its review split out failed"
            );
        }
    }

    tracing::info!(
        conversation_id,
        "the review split findings out into a backlog, so the Conversation goes back to \
         build it"
    );

    // The Timeline has a move on it and a task list pinned above it, and an open
    // page should say so without being reloaded.
    state.nudges.announce(Nudge::Conversation {
        conversation: conversation_id,
    });

    crate::runner::build_the_split_out(state, conversation_id);
}

/// Whether a `.tasks/` backlog is on the branch, committed as it stands.
///
/// What says a review was answered into splitting work out rather than fixing it
/// where it stood, asked by exactly the rule a breakdown's own step is judged by
/// — the list being there and git having nothing pending for it. A `TODO.md`
/// written and not committed is a session still mid-write, and a wrap-up that
/// read that as done would send the Conversation back to build a backlog that is
/// about to be swept away.
///
/// A Conversation with no Worktree left has nowhere for one to be, and a store
/// that will not answer has said nothing about whether it is there. Both read as
/// *no backlog*, which settles the review rather than sending a Conversation
/// back down the ladder to build a list nothing can find.
async fn backlog(state: &AppState, conversation_id: i64) -> bool {
    let worktree = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation.worktree,
        Ok(None) => {
            tracing::error!(
                conversation_id,
                "there is no Conversation left to look for a backlog in"
            );
            return false;
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the Conversation to look for a backlog in failed");
            return false;
        }
    };

    match worktree {
        Some(worktree) => crate::runner::backlog_landed(&worktree).await,
        None => false,
    }
}

/// What [`wanted_now`] has to do about this Conversation's review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// Nothing at all, which is the ordinary answer and never a failure: the
    /// Conversation has stopped wrapping up, the review has already settled, or
    /// driving has stopped — the same rule the runner and the checks watcher
    /// keep, that nothing is launched behind a stop.
    Nothing,

    /// There is to be no review, so this settles without a session — see
    /// [`skipped`].
    ///
    /// Two ways of there being none and the answer is the same: the human picked
    /// *No review* on the setup card, or the Conversation's Process is one whose
    /// wrap-up is narrowed to what GitHub refuses a merge for and never reads a
    /// branch at all. See [`skipping`].
    Skipped,

    /// Nobody has read the branch, so a review session reads it.
    Review,

    /// The review put its findings up on this Set and nothing is running for it,
    /// which is the session that asked to carry on, whatever the human answered
    /// — see [`picked_up`]. The stop over that session going is written where it
    /// ended, by [`over`], rather than here.
    Unattended(i64),
}

/// Whether this Conversation's branch is still waiting to be read for the first
/// time, which is the one state nothing else may work in.
///
/// The review is the first thing to see a branch, and the wrap-up starts it
/// beside its watchers — so the Worktree stands free for as long as the review
/// takes to get to the queue, and a suite already red when the pull request
/// opened is a poll that can get in there first. What a fix session dispatched
/// in that window costs is not its own go but the reading: the goes run out, the
/// poll after the last of them stops the run over the red check, and the review
/// wakes into that stop and answers [`Wanted::Nothing`] — which is a wrap-up
/// with no reading at all and nothing left to settle it. So the checks watcher
/// asks this before it dispatches anything; see [`crate::checks::fix`].
///
/// **Only until it has been read once.** A review whose session is gone has read
/// it, and the window before the next launch is a fix session's to take — that
/// being the whole of what the carry-on reading is about. A Conversation that is
/// not to be reviewed has no reading to wait for either, its settle standing in
/// for one. So this is [`Wanted::Review`] and nothing else: the one answer that
/// means *a branch nobody has read*.
///
/// **And the waiting has a floor.** Holding the checks off until the branch has
/// been read makes a reading that can never happen a wrap-up that waits for
/// ever, so the one case where that is possible stops the run instead: a review
/// session that could not be launched at all — see [`never_started`]. Everything
/// else this holds off for ends in a settle, a stop or another reading, each of
/// which is an answer other than [`Wanted::Review`] by the next poll.
pub(crate) async fn unread(state: &AppState, conversation_id: i64) -> bool {
    matches!(wanted(state, conversation_id).await, Wanted::Review)
}

/// Which of the four there is, asked of the record.
///
/// The order matters and is the order the questions rule each other out in: a
/// Conversation that is not wrapping up has no wrap-up to see to, a review that
/// has settled is over whatever Sets are on the Timeline, and a stop holds off
/// everything below it. Only then is the Set worth looking
/// for, because only then does its being there mean anything.
///
/// A store that will not answer reads as *nothing*, which is the right way round
/// for the one thing this decides: on the other side of it is an agent being let
/// loose in a Worktree.
async fn wanted(state: &AppState, conversation_id: i64) -> Wanted {
    if !crate::wrapping::still_going(state, conversation_id).await {
        return Wanted::Nothing;
    }

    match store::wrap_up_settled(&state.pool, conversation_id).await {
        Ok(settled) if settled.contains(&store::WaitingOn::Review) => {
            tracing::debug!(
                conversation_id,
                "this Conversation has been reviewed already"
            );
            return Wanted::Nothing;
        }
        Ok(_) => {}
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a wrap-up had settled failed");
            return Wanted::Nothing;
        }
    }

    if crate::stopping::stopped(state, conversation_id).await {
        return Wanted::Nothing;
    }

    // Asked after the stop and before the Set, because it rules out everything
    // below it: a Conversation that is not to be reviewed has no review session
    // to have left a Set standing, and one that did leave a Set is one whose
    // human picked *no review* after it was already asking, which is not
    // reachable — the pick freezes at grill start, and so does the Process.
    if skipping(state, conversation_id).await {
        return Wanted::Skipped;
    }

    match asked(state, conversation_id).await {
        Some(set_id) => Wanted::Unattended(set_id),
        None => Wanted::Review,
    }
}

/// Whether this Conversation is to be reviewed at all, which is two questions of
/// one record.
///
/// **The row the human picked**, which is *No review* on the setup card: a
/// Conversation whose branch they said they did not want read.
///
/// **And the Process**, which is a wrap-up narrowed to what GitHub refuses a
/// merge for — see [`crate::conversations::narrows_the_wrap_up`]. A **Fix Merge
/// Issues** enters Wrapping with the review already settled, so most looks never
/// get this far; what this catches is the looks that do. A steer into Wrapping
/// takes the review's settle with it, deliberately, because a steer is the human
/// saying *read this again* — and on a Process that reads nothing there is
/// nothing to read again. So the settle is written back here rather than at the
/// steer, and a Resume, a restart and the resolve press all come past the same
/// reading. Which is what makes every door into Wrapping behave alike with no
/// bookkeeping per door.
///
/// Read off the Process rather than off the Review Pairing that Process never
/// waits on: a Fix has one role and no Review picker, so the pick beside it is
/// whatever the composer last remembered and says nothing about this wrap-up.
///
/// A store that will not answer reads as *it is to be reviewed*, which is the
/// safe way round: what hangs on this is a wrap-up settling a review nobody
/// read, and a database that will not say is not grounds for it.
async fn skipping(state: &AppState, conversation_id: i64) -> bool {
    match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => {
            conversation.pairings.of(&store::Role::review()).skipped()
                || crate::conversations::narrows_the_wrap_up(state, &conversation.process)
        }
        Ok(None) => false,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a Conversation is to be reviewed failed");
            false
        }
    }
}

/// Which Set this Conversation's wrap-up has last put to the human, where it has
/// asked anything at all.
///
/// The newest of this wrap's asks rather than its first, because a wrap can read
/// its branch more than once: a review whose carry-on could not be made is read
/// afresh — see [`picked_up`] — and the Set that reading puts up is the one there
/// is anybody behind. An unsettled wrap's asks are the review's own, because it is
/// the session a wrap-up starts with and the batch sessions that propose the same
/// way about what was said on the pull request are none of them dispatched until
/// it is over. See [`crate::comments::once`].
///
/// Nothing marks a Set as the review's — see [`store::last_proposal`] — so a Set
/// some other session of this wrap left standing is read as one of these too.
/// Which is the safe way round: what is on the other side of it is a question
/// nobody is coming back to answer, and that is worth stopping over whoever asked
/// it.
///
/// A Deferred Ask is none of them, for the reason no session was ever held open
/// by one: it idles nobody, its Answers reach a later session by design, and a
/// wrap-up that stopped over one would be stopping over a question that is
/// working exactly as it was meant to.
///
/// A store that will not answer reads as *it never asked*, which is the same way
/// round the rest of this module reads one: everything on the other side of a
/// `None` here waits on the Worktree and asks the record again.
async fn asked(state: &AppState, conversation_id: i64) -> Option<i64> {
    match store::last_proposal(&state.pool, conversation_id).await {
        Ok(asked) => asked,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether the review had asked failed");
            None
        }
    }
}

/// Whether a Set is still waiting on the human — neither answered nor closed.
///
/// A store that will not answer reads as *unanswered*, which is the right way
/// round for what hangs on it: an unanswered Set stops the run and an answered
/// one lets a wrap-up settle, and a database that will not say which is not
/// grounds for the second.
///
/// Shared with the batch half, which asks it of its own proposals — see
/// [`crate::responding`].
pub(crate) async fn unanswered(state: &AppState, set_id: i64) -> bool {
    match store::settlement(&state.pool, set_id).await {
        Ok(settled) => settled.is_none(),
        Err(error) => {
            tracing::error!(error = ?error, set_id, "reading whether a Set had been answered failed");
            true
        }
    }
}

/// Stop the run: the review's findings are up and the session that would have
/// acted on them is gone.
///
/// **The Set is left open across the stop**, which is the deliberate half of it,
/// and it is the reader coming back that makes it so: whatever starts the run
/// again picks that very session up, so the question it asked is one somebody is
/// still going to read — see [`picked_up`], and ADR-0030. Which is also what
/// makes a way back in mean something, the Set standing being the whole of what
/// says this wrap's review is unfinished rather than unstarted. So the human can
/// answer it from their phone while the run waits, and the answers are there to
/// be read by the session that asked. Closing it as the stop is raised —
/// Verkstead reaching for the lock because it knows the reader has gone, as a
/// relaunched grilling does — is what this used to do, and what the launch still
/// does on every way the resume cannot be made.
///
/// `ended_badly` is how the session went where it did not end well, with the
/// Timeline Event it was printing into — which is where a review that fell over
/// mid-ask says why. Absent where the session exited cleanly on its own ask,
/// which is a review part way through the wait rather than part way through a
/// sentence.
///
/// [`store::Decision::Verkstead`]: what to do about it is Resume, which carries
/// that session on, or taking the branch over, or closing the Conversation with
/// the branch exactly as it stands.
async fn abandoned(
    state: &AppState,
    conversation_id: i64,
    set_id: i64,
    ended_badly: Option<(String, i64)>,
) {
    tracing::info!(
        conversation_id,
        set_id,
        "the review put its findings up and the session that was to act on them is gone, \
         so the run stops with its questions still open",
    );

    let left = "The review put its findings to you, and the session that was to act on \
                them is gone. Its questions are still yours to answer, and resuming \
                carries that session on to read them.";

    let (how, writing) = match ended_badly {
        Some((how, writing)) => (
            format!("{} {left}", crate::stopping::sentence(&how)),
            Some(writing),
        ),
        None => (left.to_owned(), None),
    };

    if let Err(error) = crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        crate::stopping::Decided::Verkstead,
        "acting on the answers to what the review found",
        &how,
        writing,
    )
    .await
    {
        tracing::error!(
            error = ?error,
            conversation_id,
            "a review's findings were left with nobody to act on them and the stop \
             saying so could not be recorded"
        );
    }
}

/// Close a proposal nobody is left to act on, so that nothing waits on it and
/// nothing counts it.
///
/// Shared with the batch half, which closes its own the same way and for the same
/// reason — see [`crate::responding`].
pub(crate) async fn closed(state: &AppState, conversation_id: i64, set_id: i64) {
    match store::lock_set(&state.pool, &state.settlements, set_id).await {
        Ok(store::Locking::Locked(_)) => tracing::info!(
            conversation_id,
            set_id,
            "the session that asked is gone, so its questions are closed unanswered"
        ),
        Ok(other) => tracing::info!(
            conversation_id,
            set_id,
            outcome = ?other,
            "a proposal nobody was left to act on was not closed"
        ),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, set_id, "closing a proposal nobody was left to act on failed");
        }
    }
}

/// Record that the review is over, so wrap-up has one less thing to wait on —
/// and every pull request's checks one more.
///
/// Once its session has ended cleanly and never before: what wrap-up is waiting
/// on is the whole of the review — the branch read, the findings put, the ones
/// the human accepted landed — and the session ending well is the one thing that
/// says all of it happened. Answering the Set says only that the decisions are
/// made.
///
/// The checks go back to waiting in the same breath, because a review that ran
/// pushed whatever it landed: the suites GitHub had green are green about the
/// commit before that push, and one kept would carry the Conversation to Done
/// over work nothing has ever checked. See [`store::review_over`], which is
/// where the two are one act, and [`crate::checks`], whose next poll settles
/// them again against the run the push started.
///
/// Which is also what a review that pushed nothing goes through — one that found
/// nothing worth raising, and the one [`skipped`] settles for a human who turned
/// reviewing off. It costs them a poll of the checks and nothing else: nothing
/// could have finished in the meantime, the review being what the wrap-up was
/// waiting on.
async fn settle(state: &AppState, conversation_id: i64) {
    if let Err(error) = store::review_over(&state.pool, conversation_id).await {
        tracing::error!(error = ?error, conversation_id, "recording that the review was over failed");
    }
}

/// Stop the run: the review did not finish, and what to do about it is the
/// human's.
///
/// The evidence is the tail of what the session said, which is where a review
/// that fell over says why — and what to do about it is Resume, which carries
/// that session on where its conversation is there to be carried on and reads
/// the branch afresh where it is not, or reading the branch themselves, or
/// closing the Conversation. See [`picked_up`].
///
/// Reached where the session fell over with its Set already answered, or with no
/// Set at all: one that fell over on its own ask is [`abandoned`]'s, the
/// questions standing being what that stop has to say something about.
///
/// [`store::Decision::Verkstead`], because a wrap-up that goes on without its
/// review is a branch nobody read: Verkstead stops rather than pass a session
/// that crashed off as a clean bill of health, and going again is the human's
/// press.
async fn stopped(state: &AppState, conversation_id: i64, how: &str, writing: i64) {
    if let Err(error) = crate::stopping::stop(
        &state.pool,
        &state.nudges,
        conversation_id,
        crate::stopping::Decided::Verkstead,
        "reviewing the branch the pull request is on",
        &crate::stopping::sentence(how),
        Some(writing),
    )
    .await
    {
        tracing::error!(
            error = ?error,
            conversation_id,
            "a review did not finish and the stop saying so could not be recorded"
        );
    }
}

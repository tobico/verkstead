//! Starting the stages of a roadmap that may start now, with nobody asked.
//!
//! This is the piece that makes the whole pipeline unattended rather than merely
//! gateless. A wrap-up settles — see [`crate::settling`] — and every stage of its
//! roadmap whose dependencies have settled starts: each a Conversation of its
//! own, on a branch of its own, in a session inside the bundled fork of
//! next-stage. That fork writes `.tasks/`, at which point the runner takes over
//! and works the backlog to empty, which finishes and opens a pull request, which
//! wraps up, which starts whatever stood on it. Nothing in the loop asks for
//! permission.
//!
//! **The lowest ready stage alone where nobody has said otherwise, and every
//! ready stage where they have.** Running a roadmap's stages side by side is a
//! choice and it is off until somebody makes it — ADR-0031, *Stages run side by
//! side only where asked* — so an unconfigured Verkstead drives every roadmap one
//! stage at a time, and the tick turned on gives it as many of one roadmap at a
//! time as the settings say, three where nobody has said a number, which is
//! [`stages::AT_ONCE`]. The ready set is the same one either way: a stage is
//! ready when every stage it stands on has settled, and what the switch decides
//! is how many of the ready ones may be under way together.
//!
//! A place is held by every stage the record has in flight, whatever that stage
//! is doing. The switch and the number are read out of `config.yaml` here, at
//! every settle, the way the git author and the build cache are — see
//! [`stages::RoadmapPlaces`], which is the two of them read together: a tick or a
//! limit changed on the settings page is in force at the next start without a
//! restart, and nothing already running is stopped by it.
//!
//! **And up to as many Conversations across the whole server**, whatever roadmap
//! or Process they belong to — a setting as well, four where nobody has said,
//! which is [`stages::CONVERSATIONS_AT_ONCE`]. Both numbers come off the one read
//! of `config.yaml` below, for the reason either of them is read here at all. A
//! place on the server is held by every Conversation with a session running or a
//! driver registered, so a grilling somebody else started, a Review and another
//! roadmap's stage are all standing in front of this one. The two limits are both
//! in force and a stage that starts spends one of each; the counting is done here,
//! off the two registers as they stand at the settle — see
//! [`stages::next_stage`], which is handed what is left of them.
//!
//! **And a settle is not the only thing that brings this reading about.** A
//! place on the server comes free when a Conversation of any kind finishes or
//! stops, and none of those is a settle — so a stage held for a place is picked
//! up by a look of the server's own, made as a place comes free, which runs this
//! same reading against the foot of each roadmap's chain. See [`crate::places`],
//! and [`Brought`], which is
//! the whole of what the two readings differ by: a look discounts no Conversation
//! from the places, and says nothing at all unless it starts something.
//!
//! **One start, however two arrivals overlap.** Both take [`AppState::starting`]
//! and hold it to the end, so the second reads a record the first has already
//! written its stage into — and a stage in flight is not one [`stages::ready`]
//! offers. The branch refusal each start ends on is the backstop under that
//! rather than the plan.
//!
//! The one place that is *not* held back is a press. *Continue a roadmap*, Start
//! and Resume read their own way in and start what they were going to start, over
//! the limit, and what they made is counted from then on: the limit is there for
//! work nobody asked for, and a human at the workbench has asked.
//!
//! **Only home drives a roadmap** (ADR-0029, *Home drives a roadmap across
//! devices*). A stage worked on a device other than the one it was born on
//! settles there and starts nothing there: its home hears it in the stage's
//! report and carries the roadmap on — see [`reported`] — and the look here
//! counts no roadmap it holds only copies of — see [`store::driven_roadmaps`].
//!
//! A roadmap that declares nothing has one ready stage at most, each of its stages
//! standing on the one before it, so such a roadmap runs exactly as it always
//! did: there is one scheduler rather than two.
//!
//! **A stage that stands on no other stage stands on the roadmap's own
//! Conversation**, and is not ready until that Conversation's wrap-up has
//! settled — so a look made while the roadmap is still being reviewed starts
//! nothing of it, and the roadmap's own settle is what starts its first stages.
//! The rule is [`stages::ready`]'s, the one every reading goes through; a press
//! is not held on it either, and reads [`stages::ready_when_asked`].
//!
//! **Each start is its own act.** A branch already taken, a branch standing in the
//! way, no git author configured, a fetch git would not make, a companion that
//! cannot be delivered: each of them halts the one stage, says so on the settled
//! Conversation's Timeline, and the rest of the ready stages are started anyway.
//! Which is where the carry-on stopped reading *branch already taken* as *nothing
//! was started* — a stage's own trouble is no longer the roadmap's.
//!
//! **And a ready stage that waited for a place is told so**, on the same Timeline
//! and in the same breath, because a roadmap that has gone quiet with work left in
//! it is one nobody can tell from a roadmap the scheduler forgot.
//!
//! **One thing stops a stage**, and it stops it naturally: the fork's breakdown
//! quiz is a blocking ask, so the stage waits there and its Conversation carries
//! *blocked on you* until the human answers from wherever they are. It holds its
//! place while it waits, and holds up whatever stands on it and nothing else.
//!
//! **A stage is a Conversation of its own** rather than the old one carrying on.
//! A Conversation is one Repo, one branch and one Worktree, and a stage is one
//! branch and one review unit — so it cannot be anything else. It is created
//! against the same Repo, under the same Profiles, primed with the stage brief as
//! its Brief, and it goes straight to Implementing: the grilling that would have
//! settled the work already happened, and the brief is what it settled.
//!
//! **Which roadmap is read comes off the record**, written once when the stage
//! started and never worked out from the branch again — see
//! [`store::stage_roadmap`] and ADR-0017. A Conversation with no roadmap
//! recorded against it carries nothing on, whatever its branch wrote to
//! `docs/roadmaps/`: touching a roadmap is not what makes a Conversation a stage
//! of it, and it used to be.
//!
//! **What that roadmap has ready comes from its declarations, the record and the
//! boxes together** — see [`crate::stages::ready`], which is the whole of that
//! rule. Whether each stage of it is done is the record's answer wherever it has a
//! row for the stage, because a stage that settled ticked its own box on its own
//! branch and this one may never have seen it; and what each of them stands on is
//! its own line's to declare, an undeclared roadmap being read as each stage
//! standing on the one before it. The pinned block draws every roadmap the branch
//! touched, which is the wider question and stays that way: one of those cards is
//! this Conversation's own effort and the rest are roadmaps it edited in passing.
//!
//! **And the declarations are read afresh at every start, off the top of the
//! roadmap's chain** — see [`declaring`], which is the whole of that rule, and
//! [`crate::stages::next_stage`], which reads the index, the lines and the stage's
//! brief together at that one commit out of the Repo's own git directory. Not off
//! the settling stage's Worktree: with stages worked side by side each Worktree
//! holds a `ROADMAP.md` of its own, and this one's was very likely cut before a
//! dependency was edited or a stage added. So a hand edit committed to a running
//! roadmap is what decides what starts next.
//!
//! **What is decided is where the branch goes**, and only that — see
//! [`cut_from`] and [`Stands`], which are the whole of the rule. A stage is cut
//! from the **highest settled branch of its roadmap's chain**, so that it
//! builds on everything the roadmap has finished rather than on its own
//! predecessor alone; it stands on that branch wherever the default branch does
//! not already hold it, and comes off the default branch where there is nothing
//! left to stand on. Whether the repository records a stacking mechanism decides
//! what the *session* does about the pull request rather than where the branch
//! starts: Verkstead carries no mechanism of its own, and where the block is
//! missing the pull request carries the branch below it until that one merges.
//! The Timeline says which of the three happened.
//!
//! **What it ends up stacked on is not decided here.** A stage joins the chain
//! at its finish, on top of whatever is there by then — see [`crate::joins`].
//! A base and a place in the chain were one fact while a roadmap ran its stages
//! one at a time, and they part company the moment two can run side by side.
//!
//! **And the companions come across with it.** A stage is given everything a
//! human would have settled before pressing anything, and the parent
//! Conversation's companion repos belong in that list for the same reason the
//! Pairings do: a stage has no draft moment of its own, so there is nowhere else
//! the set could come from. Read-only ones come across as they are and are
//! checked out detached at whatever their base resolves to now; read-write ones
//! cut a branch of their own per stage, named after the stage's branch, and cut
//! from the companion branch of whatever the stage's own branch was cut from,
//! wherever that was a branch at all. Every one of them is checked out in the
//! same act as the stage's own worktree and recorded with it — and a companion
//! that cannot be delivered starts nothing, the way everything else that stops a
//! stage stops it.
//!
//! **And the branch is cleared of the task list it inherited** before the record
//! moves, which is the one thing here that writes into a worktree rather than
//! reading one — see [`crate::tasks::clear`]. What says a branch has planned is
//! its tree rather than its history: `.tasks/TODO.md` at the tip and committed
//! is the whole of the reading, so a stage cut off a branch that was still
//! carrying a backlog is a stage whose planning session is ended the moment it
//! starts. With nobody watching, what that leaves is a stage sitting at *blocked
//! on you* having asked nothing, or one working a backlog that was never its
//! own. The removal is a commit of its own on the stage's fresh branch, by the
//! configured git author, and the stage's Timeline says what went and how far
//! through it was.
//!
//! **Which is the one thing a stage is halted for before anything is made.** No
//! git author configured is no author to commit that as, so the stage is stopped
//! where it costs nothing — no Conversation, no branch, no worktree and no
//! companions — with the notice on the settled Conversation's Timeline and the
//! devices told, exactly as a stage that started tells them. Halted whether or
//! not the branch it would stand on turns out to carry a list: onboarding
//! collects an author, and a roadmap that stopped for a field in Settings is
//! worth saying plainly.
//!
//! Nothing here is refused for and nothing is returned. It runs at the end of an
//! unattended run with nobody watching, and what it has to say it says on the
//! Timeline as a notice — which is what a decision taken while nobody was looking
//! is owed. Where the roadmap itself moved on — a stage started, or the last one
//! finished — the devices are told as well, because a notice on a Timeline
//! nobody has open reaches nobody at all.

use std::path::{Path, PathBuf};

use verkstead_schema::{Direction, Nudge};

use crate::AppState;
use crate::github::{Credential, Gh};
use crate::merging;
use crate::settings::{Author, Config, Signature, Unauthored};
use crate::stages::{self, Next, Stage};
use crate::store;
use crate::tasks::{self, Clearing};
use crate::worktrees;

/// What brought a reading of a roadmap about, which decides two things and
/// nothing else: whether the Conversation it is read from is discounted from the
/// places, and whether *nothing was started* is said out loud.
///
/// The two readings are otherwise the same reading, deliberately: what a roadmap
/// has ready is read afresh from the declarations, the record and the boxes
/// either way, so the two can never come to disagree about what may start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Brought {
    /// A wrap-up **settled**, and this is the Conversation that settled — see
    /// [`crate::settling`].
    Settle,

    /// A **look** found a place free on the server, and this is the foot of the
    /// roadmap's chain rather than anything that settled — see
    /// [`crate::places`].
    Look,

    /// A stage worked on another device **reported** settling to this one, its
    /// home, and this is its tombstone — see [`crate::peer::reports`]. A settle
    /// in every way but where it is said: nobody opens a tombstone, so what a
    /// settle would say on its Timeline is collected instead, and handed back for
    /// the live copy to say on its own — see [`reported`].
    Report,

    /// The human **pressed** for it, and an Activity is starting what the press
    /// asked for — see [`begin`]. Said as a settle says it, and held to no
    /// limit, as a press never was.
    Press,
}

tokio::task_local! {
    /// What a reading brought about by a report would have said on the tombstone,
    /// in the order it said it — see [`reported`].
    static HEARD: std::cell::RefCell<Vec<String>>;
}

/// Carry the roadmap on from a tombstone whose live copy has just reported
/// settling, exactly as a settle here would, and hand back what it would have
/// said on the tombstone's Timeline (ADR-0029, *Home drives a roadmap across
/// devices*).
pub(crate) async fn reported(state: AppState, tombstone: i64) -> Vec<String> {
    HEARD
        .scope(std::cell::RefCell::new(Vec::new()), async move {
            reading(state, tombstone, Brought::Report).await;

            HEARD.with(std::cell::RefCell::take)
        })
        .await
}

/// Keep `markdown` for the copy to say, which is where a report's sentences go.
fn heard(markdown: &str) {
    let kept = HEARD.try_with(|heard| heard.borrow_mut().push(markdown.to_owned()));

    if kept.is_err() {
        tracing::error!(
            said = markdown,
            "a reading brought about by a report said something outside the report",
        );
    }
}

impl Brought {
    /// Say on `conversation_id`'s Timeline that nothing was started, or, for a
    /// look, say it in the log alone.
    ///
    /// **A look is silent unless it starts something.** It runs every time a
    /// place on the server comes free — see [`crate::places`] — and reads every
    /// roadmap being driven, so a sentence said here is a sentence said again the
    /// next time anything at all finishes, and for ever: a roadmap with nothing
    /// ready would bury its own Timeline, and a stage halted for a branch
    /// somebody has taken would bury it faster. The settle is where each of these
    /// is said, and it is said there once.
    ///
    /// Which leaves nothing unreported: the look says nothing the settle before
    /// it has not already said, and what it does say is that a stage started —
    /// beside the one sentence it says about a stage that did not, which is
    /// [`Brought::held`]'s.
    ///
    /// In the log at **debug** for the same reason it is off the Timeline: a line
    /// per driven roadmap per look, for the years a server is up, is not
    /// something to write at a level anybody leaves on.
    async fn not_started(self, state: &AppState, conversation_id: i64, markdown: &str) {
        match self {
            Self::Settle | Self::Press => say(state, conversation_id, markdown).await,
            Self::Report => heard(markdown),
            Self::Look => tracing::debug!(
                conversation_id,
                said = markdown,
                "a look for a free place started nothing, and says so in the log alone",
            ),
        }
    }

    /// Say on `conversation_id`'s Timeline that a stage has started, which a
    /// settle and a look both say — it happened, and it happens once — and a
    /// report hands back for the live copy to say instead.
    async fn started(self, state: &AppState, conversation_id: i64, markdown: &str) {
        match self {
            Self::Settle | Self::Look | Self::Press => say(state, conversation_id, markdown).await,
            Self::Report => heard(markdown),
        }
    }

    /// And one ready stage that did not start, which is the one thing a look is
    /// not silent about: **a stage waiting for a place on the server**.
    ///
    /// The exception the rule above was always written around — a look is silent
    /// unless it starts something, and a stage held for want of a place on the
    /// server is a stage the look has just watched somebody else take the place
    /// of. The places run out mid-list: with one free and three roadmaps wanting
    /// it, the oldest starts a stage and the other two are told they are still
    /// waiting, in the same breath and each on its own roadmap's Timeline. A
    /// roadmap passed over in silence reads as a roadmap forgotten.
    ///
    /// **And it cannot repeat for nothing**, which is what `full` is for: the
    /// places counted afresh against the limit *after* the starts, and the
    /// sentence said only where they really are all taken — see [`places_full`].
    ///
    /// Asked again rather than read off the reading, because the reading counts a
    /// place as spent by every stage it puts up to start and a start can still
    /// refuse after that: a branch somebody has taken, a git author nobody has
    /// set. Such a stage spends a place on paper, holds the stage behind it, and
    /// registers nothing — so the next look finds the places exactly as they were
    /// and would say it all over again at every place that ever changed hands on
    /// the machine, for as long as the server is up. The one Timeline a look
    /// writes to would be the one a human most needs to read.
    ///
    /// What the check leaves said is the case this is here for. The places run out
    /// mid-list: with one free and three roadmaps wanting it, the oldest starts a
    /// stage — which takes that place, so the places are full — and the other two
    /// are told they are still waiting, in the same breath and each on its own
    /// roadmap's Timeline. A roadmap passed over in silence reads as a roadmap
    /// forgotten.
    ///
    /// The other two waits stay off a Timeline. A stage held by its **own**
    /// roadmap's limit waits on that roadmap settling, which is the settle that
    /// will say so; and a stage halted for a brief nobody wrote waits on the
    /// human, who was told at the settle and would be told again at every look
    /// until they got to it. See [`stages::Held`], where the three part company.
    async fn held(self, state: &AppState, conversation_id: i64, held: &stages::Held, full: bool) {
        match (self, held) {
            (Self::Settle | Self::Press, _) => say(state, conversation_id, held.said()).await,
            (Self::Report, _) => heard(held.said()),
            (Self::Look, stages::Held::Server(_)) if full => {
                say(state, conversation_id, held.said()).await;
            }
            (Self::Look, stages::Held::Server(_)) => tracing::debug!(
                conversation_id,
                said = held.said(),
                "a look held a stage back for a place that a start then did not take after \
                 all, so the places are not full and it says nothing rather than saying this \
                 again at every look from here on",
            ),
            (Self::Look, _) => tracing::debug!(
                conversation_id,
                said = held.said(),
                "a look held a stage back for something no place coming free would fix, and \
                 says so in the log alone",
            ),
        }
    }
}

/// Whether every place on the server is taken **this moment**.
///
/// The same count a start is weighed against — see [`crate::stages::CONVERSATIONS_AT_ONCE`] —
/// asked again after the starts rather than carried down from before them, which
/// is [`Brought::held`]'s reason and the one caller. Both halves read afresh: the
/// two registers, and how many places there are off `config.yaml`.
fn places_full(state: &AppState) -> bool {
    state.drivers.taking(&state.sessions.working()).len()
        >= state.settings.config().at_once().conversations()
}

/// Start every stage of `conversation_id`'s roadmap that may start now.
///
/// **Every one there is a place for** rather than the one after it, which is one
/// stage where the roadmap's stages run in sequence and as many as
/// `at_once.roadmap_stages` says where they run side by side — see
/// [`stages::RoadmapPlaces`] for the two read together, and
/// [`stages::next_stage`], which is where that arithmetic is and where a stage
/// that waited for a place gets its sentence. Each start is taken in turn and
/// each is its own act: one that halts says so and the next is attempted anyway.
///
/// Called when a wrap-up settles, on every Conversation rather than on the ones
/// somebody thought were roadmap stages. Which roadmap this one is a stage of is
/// **read out of the record** rather than off the branch — see
/// [`store::stage_roadmap`] — so a Conversation that has none is one Verkstead
/// never started a stage for, and nothing is carried on.
///
/// That is the whole of the change this module was rewritten for. The roadmap
/// used to be worked out from git at every settle, and a branch that had touched
/// two of them was walked in name order: a stage whose own roadmap ran out
/// started a stage of somebody else's effort, which nobody had asked for.
/// Adopting another roadmap is the human's act, from *Continue a roadmap*.
pub(crate) async fn carry_on(state: AppState, conversation_id: i64) {
    reading(state, conversation_id, Brought::Settle).await;
}

/// The same reading, brought about by a settle or by a look — see [`Brought`].
///
/// **One start, however two arrivals overlap.** A settle and a look can land on
/// one roadmap at the same moment, and the two would read the same record, find
/// the same stage ready and start it twice. So every reading takes
/// [`AppState::starting`] and holds it to the end: the second of them reads a
/// record in which the first stage is already in flight, which is a stage
/// [`stages::ready`] no longer offers. The branch refusal each start ends on is
/// the backstop under that rather than the plan — it would leave a
/// half-made Conversation closed and a notice about a branch nobody took.
///
/// Held across the starts themselves rather than around the reading alone,
/// because the record is what the next reading sees and a stage is not in it
/// until [`store::start_stage`] has run.
pub(crate) async fn reading(state: AppState, conversation_id: i64, brought: Brought) {
    let _starting = state.starting.clone().lock_owned().await;

    let Some(conversation) = load(&state, conversation_id).await else {
        return;
    };

    let Some(worktree) = conversation.worktree.clone() else {
        // A closed Conversation, with nothing left to read a roadmap off even
        // where there is one recorded.
        return;
    };

    let recorded = match store::stage_roadmap(&state.pool, conversation_id).await {
        Ok(recorded) => recorded,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading which roadmap this is a stage of failed");
            return;
        }
    };

    // Which stage of it comes back beside the name, and this reading does not need
    // it: what the stages of this roadmap have got to is read for the whole Repo
    // below, and this Conversation's own row is one of those. See
    // [`store::StageOf`].
    let Some(store::StageOf { roadmap, .. }) = recorded else {
        return unrecorded(&state, &conversation, conversation_id, brought).await;
    };

    // A stage away from home drives nothing here, and says nothing about its
    // roadmap either (ADR-0029, *Home drives a roadmap across devices*). Its
    // roadmap row crossed with it, so what this device would read is one stage
    // recorded and the rest as unticked boxes — siblings home may already have
    // started. Home is what carries the roadmap on, on hearing this settle in
    // the stage's report — see [`crate::reporting`].
    match store::away_from_home(&state.pool, conversation_id, &state.device).await {
        Ok(None) => {}
        Ok(Some(away)) => {
            tracing::debug!(
                conversation_id,
                home = away.home,
                "a stage away from home settled, and its home carries the roadmap on",
            );
            return;
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a stage is away from home failed");
            return;
        }
    }

    // The Conversation whose settle brought this reading about is holding one of
    // the registrations the server's places are counted off — the watcher running this very call — and it is Done.
    // The place it is holding is the place this settle freed, so counting it here
    // would be the roadmap waiting for a place it already has.
    //
    // A **look** discounts nothing. The Conversation it reads from is the foot of
    // the roadmap's chain rather than anything that has just finished, and
    // whatever it is holding it is holding for its own reasons — a stage that
    // settled long ago holds nothing at all, and one the human has steered back
    // into Implementing is genuinely running.
    let freed = (brought == Brought::Settle).then_some(conversation_id);

    // The roadmap's name kept back for the log below, the reading itself taking
    // the string.
    let named = roadmap.clone();

    let Some(Found { base, next, .. }) = find(
        &state,
        conversation_id,
        &conversation,
        roadmap,
        Places::Counted { freed },
    )
    .await
    else {
        return;
    };

    // And whether this repository stacks a stage on its unmerged predecessor,
    // which is a file in the worktree and so off the runtime's threads too.
    let stacks = match tokio::task::spawn_blocking(move || stages::stacks(&worktree)).await {
        Ok(stacks) => stacks,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether this repository stacks its stages failed");
            return;
        }
    };

    let (starting, held) = match next {
        Next::Stages { starting, held, .. } => (starting, held),
        Next::Complete { roadmap } => {
            tracing::info!(
                conversation_id,
                roadmap,
                "every stage of the roadmap is done, so nothing was started",
            );

            brought
                .not_started(
                    &state,
                    conversation_id,
                    &format!(
                        "Every stage of the `{roadmap}` roadmap is done, so there's no stage to \
                         start. The roadmap is complete."
                    ),
                )
                .await;

            // A stage completing is a milestone, and this is the last one
            // completing: there is no stage after it to be announced by, so the
            // roadmap running out is what the devices are told instead.
            //
            // At the settle that completed it and nowhere else. A roadmap
            // completes once, and every look for the rest of the server's life
            // finds it complete again — a device told each time would be told
            // about a milestone that happened weeks ago, every time anything on
            // the machine finished.
            if brought != Brought::Look {
                crate::push::told(
                    &state.pool,
                    conversation_id,
                    crate::push::News::RoadmapComplete { roadmap },
                );
            }

            return;
        }
        Next::InFlight { roadmap } => {
            tracing::info!(
                conversation_id,
                roadmap,
                "nothing of the roadmap is ready to start, and it has not finished either",
            );

            // No news for the devices: the roadmap has not finished and nothing
            // started, so there is no milestone here — what there is is a roadmap
            // that will start something the moment one of the stages somebody is on
            // settles, which is the settle that will say so.
            return brought
                .not_started(
                    &state,
                    conversation_id,
                    &format!(
                        "No stage of the `{roadmap}` roadmap can start yet. Every stage it has \
                         left is in flight or stands on one that is."
                    ),
                )
                .await;
        }
        Next::Unstartable { why } => {
            tracing::warn!(
                conversation_id,
                why,
                "no stage of the roadmap could be started"
            );

            return brought
                .not_started(
                    &state,
                    conversation_id,
                    &format!(
                        "No stage of the roadmap could be started. {}",
                        crate::stopping::sentence(&why)
                    ),
                )
                .await;
        }
    };

    tracing::info!(
        conversation_id,
        roadmap = named,
        starting = starting.len(),
        held = held.len(),
        "the stages of the roadmap that may start now",
    );

    // Each of them its own act, one after another: a start that halts says so on
    // this Conversation's Timeline and the next one is attempted anyway. Nothing
    // here runs them side by side — the checkout lock inside each would serialise
    // the making regardless, and a start is a handful of git reads and a row.
    for stage in starting {
        start(
            &state,
            &conversation,
            conversation_id,
            stage,
            stacks,
            base.clone(),
            brought,
        )
        .await;
    }

    // And what was ready and did not start, said after the ones that did: a
    // Timeline reads in the order things happened, and a stage waits for a place
    // because the stages above it took theirs.
    //
    // Whether the server's places really are all taken, which is the one of these
    // a **look** says out loud and only where they are — see [`Brought::held`],
    // where that is decided and why. Counted once for the whole list rather than
    // per notice, and only where a look has a sentence of that kind to say: it is
    // a file read and two locks, and a settle needs neither.
    let full = brought == Brought::Look
        && held
            .iter()
            .any(|held| matches!(held, stages::Held::Server(_)))
        && places_full(&state);

    for notice in held {
        brought.held(&state, conversation_id, &notice, full).await;
    }
}

/// Say what closing `conversation_id` leaves with nothing to start it, where it
/// leaves anything.
///
/// A stage held for a place on the server is started by a **look** — see
/// [`crate::places`] — and a look reads each roadmap from the foot of its chain,
/// stopping at a foot with no worktree left. Which a closed Conversation is. So
/// a close is where a roadmap stops being carried on by itself, and the stage
/// the settle said would start *when a place comes free* would sit waiting for
/// ever, with that sentence the last word on it.
///
/// Said here, once, on the Conversation being closed: that is the Timeline the
/// waiting was said on, and the one a look would have said a start on. Nothing is
/// stored for it — a close happens once, and a Conversation steered back out of
/// Closed is a foot a look reads again.
///
/// **Only where nothing else will carry the roadmap on.** A stage of it in
/// flight settles in time, and its settle reads the roadmap off its own
/// Conversation and starts what the places then hold; telling the human a stage
/// won't start by itself there would be untrue. And a foot that is some other
/// Conversation with its worktree still there is a foot a look goes on reading,
/// whatever this close took away.
///
/// **And only where this close is what took the last of it away**: the foot, or
/// the last stage in flight. Which the foot alone is not — a stage closed
/// part-way through never settled, so it was never the foot, and the close of
/// the last of those is exactly the close that strands the rest. Nor is every
/// close on such a roadmap one that took anything from it: a stage that settled
/// long ago carried nothing, and neither did the roadmap's planning Conversation
/// once a stage of it had settled. See [`strands`], which is that question.
///
/// What would start is read as though every place were free — see
/// [`Places::Free`] — because the question is what this close has stranded, not
/// what the machine has room for this moment. Which also covers the stage no
/// settle ever said was waiting: a Conversation closed from its wrap-up counts
/// as settled, so the close itself is what makes the stage after it ready.
///
/// Under [`AppState::starting`], as every reading is, so that a look part-way
/// through a start off this Conversation — one that read it before the close took
/// its worktree away — has recorded that stage before this reads the record. Run
/// as a task of its own for the same reason: a start can take a while, and the
/// close is not what waits for it.
pub(crate) async fn closed(state: AppState, conversation_id: i64) {
    let _starting = state.starting.clone().lock_owned().await;

    let Some(conversation) = load(&state, conversation_id).await else {
        return;
    };

    // And which stage of the roadmap it is, read here beside the name: what the
    // record holds that stage under is half of what says this close took the
    // roadmap's last carrier away — see [`strands`].
    let (roadmap, stage) = match store::stage_roadmap(&state.pool, conversation_id).await {
        Ok(Some(store::StageOf { roadmap, stage })) => (roadmap, stage),
        Ok(None) => return,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading which roadmap a closed Conversation is a stage of failed");
            return;
        }
    };

    let driven = store::Driven {
        repo_id: conversation.repo.id,
        roadmap,
    };

    // A roadmap a look reads at all: one in a Repo still registered, and driven
    // from this device rather than from the home of a stage moved here. See
    // [`store::driven_roadmaps`], which is exactly the list a look walks.
    match store::driven_roadmaps(&state.pool, &state.device).await {
        Ok(driving) if driving.contains(&driven) => {}
        Ok(_) => return,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "listing the roadmaps a look reads failed");
            return;
        }
    }

    // The Conversation a look reads this roadmap at, and whether this close
    // leaves it anything to read. A foot with no worktree is one [`reading`]
    // stops at, so a foot that is this Conversation is a look with nowhere to
    // start from — and so is a foot the human closed before this one, which is
    // what makes the close of the last stage in flight the close that strands a
    // roadmap whose foot had already gone.
    //
    // Any other foot and the roadmap is carried on without this Conversation,
    // whatever this close took: the look reads it there as a place comes free.
    let foot = crate::places::foot(&state, &driven).await;

    if let Some(other) = foot.filter(|foot| *foot != conversation_id) {
        if load(&state, other)
            .await
            .is_some_and(|foot| foot.worktree.is_some())
        {
            return;
        }
    }

    let Some(Found { next, record, .. }) = find(
        &state,
        conversation_id,
        &conversation,
        driven.roadmap.clone(),
        Places::Free,
    )
    .await
    else {
        return;
    };

    let Next::Stages {
        starting,
        in_flight: 0,
        ..
    } = next
    else {
        return;
    };

    if starting.is_empty() {
        return;
    }

    if !strands(
        &driven.roadmap,
        &record,
        conversation_id,
        stage.as_deref(),
        foot,
    ) {
        return;
    }

    tracing::info!(
        conversation_id,
        roadmap = driven.roadmap,
        stranded = starting.len(),
        "a closed Conversation was the last thing its roadmap's waiting stages would have started from",
    );

    say(
        &state,
        conversation_id,
        &stranded(&driven.roadmap, &starting),
    )
    .await;
}

/// What [`closed`] says: the stages that won't start by themselves, and the
/// press that starts them.
fn stranded(roadmap: &str, stages: &[Stage]) -> String {
    match stages {
        [stage] => format!(
            "Stage {} of the `{roadmap}` roadmap, *{}*, won't start by itself now that this \
             conversation is closed. Start it with **Continue a roadmap** under **Other \
             actions**.",
            stage.label, stage.title,
        ),
        _ => format!(
            "Stages {} of the `{roadmap}` roadmap won't start by themselves now that this \
             conversation is closed. Start each one with **Continue a roadmap** under **Other \
             actions**.",
            crate::settling::listed(stages.iter().map(|stage| stage.label.clone())),
        ),
    }
}

/// Whether closing `conversation_id` is what left `roadmap` with nothing to
/// carry it on, which is what [`closed`] says its sentence on the strength of.
///
/// Two things carry a roadmap on with nobody asked: the **foot** of its chain,
/// which a look reads it from, and a **stage in flight**, whose settle reads it
/// off its own Conversation. So a close strands the roadmap where what it closed
/// was one of those — and a stage the record now calls abandoned is a stage that
/// was in flight until this close, abandoned being what a Conversation closed
/// before it ever wrapped up comes to.
///
/// Everything else closed on such a roadmap took nothing from it. A stage that
/// settled long ago is read from only where it is the foot, and the roadmap's
/// planning Conversation stops being the foot as soon as a stage of it settles:
/// a roadmap already down to the press was down to the press before this close
/// as well, and a sentence said at every close of anything on it would be said
/// again and again.
///
/// Whether anything *else* is still carrying it on is the caller's half of the
/// question: nothing in flight, which the reading counts, and no other foot with
/// a worktree left, which is a row [`closed`] reads.
///
/// **And nothing of a roadmap the human walked away from.** A roadmap whose own
/// Conversation was closed before it ever wrapped up is one that was decided
/// against, and every root of it reads as ready for exactly that reason — see
/// [`stages::ready`], which holds a root back only while the roadmap's
/// Conversation is in flight. So the close of that Conversation is the human
/// saying they want none of it, and *stages 01 and 02 won't start by themselves
/// now* would be Verkstead offering the work back at the moment it was dropped.
/// What *Continue a roadmap* offers standing is the offer, and the notice under
/// the compose box is where it is made.
///
/// `stage` is the label the record holds this Conversation under, and `None` is
/// the roadmap's own Conversation or a stage started before the labels were
/// written down — neither of which has a stage's standing to be asked for here.
fn strands(
    roadmap: &str,
    record: &store::StageStandings,
    conversation_id: i64,
    stage: Option<&str>,
    foot: Option<i64>,
) -> bool {
    if record.planner(roadmap) == Some(store::StageStanding::Abandoned) {
        return false;
    }

    foot == Some(conversation_id)
        || stage
            .is_some_and(|stage| record.of(roadmap, stage) == Some(store::StageStanding::Abandoned))
}

/// What a reading finds of one roadmap: what it has left to start, and the
/// branch a stage of it would be cut from — see [`find`].
struct Found {
    /// The branch a stage started now is cut from — see [`cut_from`].
    base: String,

    /// And what the roadmap has left, which is [`stages::next_stage`]'s answer.
    next: Next,

    /// And what the record said each stage of it had got to, which is what the
    /// reading was made against. Handed back rather than read again, so that a
    /// caller asking anything more of the same reading asks it of the same
    /// record — see [`closed`], which asks which standing the Conversation being
    /// closed is on it under.
    record: store::StageStandings,
}

/// Which of the server's places a reading counts as taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Places {
    /// The ones the two registers hold as the reading is made, less the place
    /// `freed` is holding where a settle is what freed it — see [`reading`],
    /// which is where that discount is explained.
    Counted { freed: Option<i64> },

    /// None of them: what the roadmap would start **were every place free**,
    /// which is a question about the roadmap rather than about the machine. See
    /// [`closed`], which is the one reading that asks it and starts nothing.
    Free,
}

/// Read what `roadmap` has left, as the stage `conversation` would read it: off
/// the record, the chain and the declarations, with the server's places counted
/// as `places` says.
///
/// The whole of a reading but the starts, shared by the two that ask it — a
/// settle's or a look's in [`reading`], and a close's in [`closed`] — so that what
/// a closed Conversation says would have started is exactly what a look would
/// have started from it.
///
/// Nothing here needs `conversation`'s worktree: the record is the database's
/// and the declarations are read out of the Repo's own git directory. `None`
/// where a read failed, which is logged here.
async fn find(
    state: &AppState,
    conversation_id: i64,
    conversation: &store::Conversation,
    roadmap: String,
    places: Places,
) -> Option<Found> {
    // And what the record says each stage of that roadmap has got to, which is
    // half of what says a stage is done — see [`stages::next_stage`]. The Repo's
    // rows in one read rather than a lookup per stage, and read here rather than
    // inside the reading so that the reading stays a reading.
    let record = match store::stage_standings(&state.pool, conversation.repo.id).await {
        Ok(record) => record,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what this roadmap's stages had got to failed");
            return None;
        }
    };

    // And the chain that roadmap has built so far, which is what the new stage
    // is cut from the top of — see [`cut_from`]. A read that fails is not a
    // record saying there is a chain, and an empty one is the branch that has
    // just settled: today's answer, which is the safe one to fall back on.
    let chain = match store::stage_chain(&state.pool, conversation.repo.id, &roadmap).await {
        Ok(chain) => chain,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "reading the chain the next stage would be cut from the top of failed",
            );
            Vec::new()
        }
    };

    let base = cut_from(&chain, &record, &roadmap, &conversation.branch).to_owned();

    // And the branch the roadmap's own **declarations** are read off, which is not
    // the same question — see [`declaring`]. Where a stage is cut from is about what
    // its work stands on; what is read here is the roadmap as it is newest written,
    // and while nothing has joined that is the branch of the Conversation that
    // planned it. A read that fails leaves the chain and the settling branch to
    // answer, which is what a roadmap whose foot has merged already comes to.
    let wrote = match store::roadmap_planner(&state.pool, conversation.repo.id, &roadmap).await {
        Ok(wrote) => wrote.map(|planned| planned.branch),
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "reading the branch this roadmap was written on failed",
            );
            None
        }
    };

    let branch = conversation.branch.clone();
    let repo = conversation.repo.path.clone();

    let reading: Vec<String> = declaring(&chain, wrote.as_deref(), &conversation.branch)
        .into_iter()
        .map(str::to_owned)
        .collect();

    // And how much Verkstead runs at once, which is a setting on both counts: read
    // at the moment of the start rather than held from startup, so a limit changed
    // on the settings page is in force at the next settle and nothing already
    // running is stopped by it. The read is a file read, so it happens on the
    // blocking thread below with the git reads.
    let settings = state.settings.clone();

    // And how many of the server's places are **taken**, which is the other limit
    // in front of a start — see [`stages::CONVERSATIONS_AT_ONCE`] for how many
    // there are. Counted here rather than inside the reading, so that where a start
    // is permitted stays the one place and how many are permitted stays this
    // caller's to say.
    //
    // Two in-process registers read as they stand this moment, which is why it
    // happens on the runtime's threads rather than on the blocking one below: a
    // count taken before a handful of git reads would be a count taken a moment
    // too early, and both are locks rather than syscalls. How many places there
    // are is the file's, and that is read below beside the roadmap's own limit.
    //
    // Or none of them at all, where the question is what the roadmap would start
    // were every place free — see [`Places::Free`], and [`closed`], which asks it.
    let taken = match places {
        Places::Counted { freed } => {
            let mut taking = state.drivers.taking(&state.sessions.working());

            if let Some(freed) = freed {
                taking.remove(&freed);
            }

            Some(taking.len())
        }
        Places::Free => None,
    };

    // Off the runtime's threads: a handful of git reads against a local
    // directory, and the settings file.
    let read = tokio::task::spawn_blocking({
        move || {
            // One read of `config.yaml` for both limits: they are two answers to
            // the one question and a start weighed against a file read twice could
            // be weighed against two different files.
            let config = settings.config();
            let at_once = config.at_once();

            // The first of them git still holds, which is what makes the list an
            // order of preference rather than a guess: a branch deleted once its
            // pull request merged is no longer somewhere a roadmap can be read,
            // and the one below it in the chain is the next newest.
            let at = reading
                .into_iter()
                .find_map(|named| worktrees::resolve(&repo, &named).map(|commit| (named, commit)));

            let next = match at {
                Some((named, commit)) => stages::next_stage(
                    &repo,
                    stages::Declaring {
                        branch: &named,
                        commit: &commit,
                    },
                    &roadmap,
                    &branch,
                    &record,
                    // What places this roadmap has of its own, off the settings
                    // file as it stands this moment: one where its stages run in
                    // sequence, which is where nobody has ticked the box, and the
                    // number it holds where they run side by side — three where
                    // nobody has said that either, and never fewer than one
                    // whatever the file holds. See
                    // [`crate::stages::RoadmapPlaces`] and
                    // [`crate::settings::AtOnce`].
                    stages::RoadmapPlaces::now(at_once),
                    // And how many places the server has left over: how many it
                    // has, off the same read of the same file, less the ones its
                    // two registers were holding a moment ago. Four where nobody
                    // has said, whatever roadmap or Process is holding them.
                    taken.map_or(usize::MAX, |taken| {
                        at_once.conversations().saturating_sub(taken)
                    }),
                ),

                // Nothing left to read the roadmap at: not the top of its chain,
                // not the branch it was planned on, and not even the branch that
                // has just settled. Said rather than guessed past, for the reason
                // a roadmap that is not there at all is said.
                None => Next::Unstartable {
                    why: format!(
                        "this conversation is a stage of the `{roadmap}` roadmap, and no branch \
                         of this repository holds its declarations to read"
                    ),
                },
            };

            // The record back out with the answer: the reading is this caller's
            // to ask anything more of — see [`Found::record`].
            (next, record)
        }
    })
    .await;

    match read {
        Ok((next, record)) => Some(Found { base, next, record }),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a roadmap had left failed");
            None
        }
    }
}

/// Which branch the next stage is **cut from**: the highest stage of its
/// roadmap's chain that has settled, and the branch that has just settled where
/// the chain holds none.
///
/// The highest rather than the predecessor, so that a stage builds on
/// everything the roadmap has finished — its own dependencies among them — and
/// the rebase at its finish is small. In a roadmap run in order the two are the
/// same branch: the stage that has just settled is the top of the chain, so
/// nothing about such a roadmap's start moves. They part company where a
/// sibling above the settling stage has settled first, which is what this is
/// for.
///
/// **The fallback is the chain's foot.** A roadmap whose chain is empty is one
/// whose first stage this is, and the branch that has just settled is the
/// Conversation that *wrote* the roadmap: the chain starts there while its pull
/// request is unmerged, because the default branch does not hold the roadmap
/// the stage is started from. Which is the answer this gave before there was a
/// chain to read, and it is still the answer here.
///
/// **Only what the record calls settled.** A link still wrapping up is a branch
/// that may yet be pushed again — see [`crate::joins`], where the same rule
/// holds a finish — and a stage cut from one would be cut from a commit that is
/// about to stop existing.
///
/// Walked from the top down, which is what settles a stage attempted twice: two
/// Conversations answer to one label and the record has one standing for both,
/// so the branch this finds is the attempt that joined later — the one the
/// chain is actually stacked through.
///
/// Whether that branch is still worth standing on is a separate question and
/// git's to answer: see [`standing`], which is handed this and asks it.
fn cut_from<'a>(
    chain: &'a [store::Joined],
    record: &store::StageStandings,
    roadmap: &str,
    settled: &'a str,
) -> &'a str {
    chain
        .iter()
        .rev()
        .find(|link| record.of(roadmap, &link.stage) == Some(store::StageStanding::Settled))
        .map_or(settled, |link| link.branch.as_str())
}

/// Which branch the roadmap's **declarations** are read off, best first: the top
/// of its chain, then the branch it was planned on, then the branch that has just
/// settled.
///
/// **Declarations are read afresh at every start**, and this is where *afresh*
/// means: the newest the roadmap has ever been written down, so that a dependency
/// somebody edited by hand and committed to a running roadmap takes effect. With
/// stages worked side by side the settling stage's own Worktree is exactly the
/// wrong place to ask — its branch may well have been cut before that edit, or
/// before the stage that edit is about was added — and every stage that has
/// joined the chain since holds a newer copy.
///
/// **The top of the chain** is the branch of the last stage to have joined, which
/// is the newest `ROADMAP.md` there is: a stage joins by pushing its branch and
/// opening its pull request, and it rebased onto everything below it to get there.
/// Walked from the top down rather than taken as one name, so that a link whose
/// branch has gone gives way to the one below it instead of throwing the whole
/// chain away.
///
/// **Then the branch the roadmap was planned on** — see `store::roadmap_planner`,
/// which is the read for it. That Conversation is the **foot** of the chain while
/// its pull request is unmerged, and with no stage joined yet it is the only
/// branch the roadmap exists on at all: the default branch does not hold it, and
/// neither does anything Verkstead has cut since.
///
/// **And then the branch that has just settled**, which is today's answer and the
/// right one for a roadmap's first stage — the Conversation that wrote the
/// roadmap is the one that settled, so the two are the same branch.
///
/// An order of preference rather than one answer, because a branch is a thing git
/// may no longer hold: whoever calls in takes the first of these git still has.
/// Nothing here asks git or the database — the chain and the planning branch are
/// read by the caller, and this puts them in order.
fn declaring<'a>(
    chain: &'a [store::Joined],
    wrote: Option<&'a str>,
    settled: &'a str,
) -> Vec<&'a str> {
    chain
        .iter()
        .rev()
        .map(|link| link.branch.as_str())
        .chain(wrote)
        .chain(std::iter::once(settled))
        .collect()
}

/// What happens when a settling Conversation has no roadmap recorded against it:
/// nothing starts, and what is said about it depends on what else is stored.
///
/// Three cases, told apart by the record and never by git — which is the point
/// of the record. Reading the branch here is what used to start the wrong work.
///
/// - **A stage from before this was recorded.** It has a `stage_branches` row
///   and no roadmap, because Verkstead started it when the roadmap was still
///   worked out from git. There are few of them and they are said out loud:
///   whoever is watching can continue the roadmap from the adoption menu, which
///   is the manual act that records one.
/// - **The Conversation that wrote a roadmap**, where the branch did not create
///   exactly one. Nothing was recorded when the roadmap landed because there was
///   nothing to prefer between two, or nothing created at all — see
///   [`stages::created`] — so the Timeline says why no stage started.
/// - **An ordinary Conversation.** An inline run or a feature's backlog, which
///   may well have edited a roadmap in passing. Nothing to carry on and nothing
///   to say: there was never a roadmap of its own for the human to wonder about,
///   and a notice naming one it merely touched would invite exactly the
///   confusion this change removes.
///
/// A **look** never gets here, every Conversation it reads a roadmap from being
/// one the record named — see [`crate::places`], where the foot of the chain is
/// chosen. It is handed the reason it came all the same, so that a database
/// somebody has been in by hand cannot put a repeating notice on a Timeline.
async fn unrecorded(
    state: &AppState,
    conversation: &store::Conversation,
    id: i64,
    brought: Brought,
) {
    let staged = match store::stacks_on(&state.pool, id).await {
        Ok(staged) => staged.is_some(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether this is a stage failed");
            return;
        }
    };

    if staged {
        tracing::info!(
            conversation_id = id,
            "a stage with no roadmap recorded against it, so nothing was started",
        );

        return brought
            .not_started(
                state,
                id,
                "This stage was started before Verkstead recorded which roadmap a stage belongs \
                 to, so nothing was started. Pick the next stage up from **Continue a \
                 roadmap**.",
            )
            .await;
    }

    if conversation.direction == Some(Direction::Roadmap) {
        tracing::info!(
            conversation_id = id,
            "the roadmap Conversation created no single roadmap, so nothing was started",
        );

        return brought
            .not_started(
                state,
                id,
                "This branch didn't write exactly one roadmap, so none is recorded against it \
                 and no stage was started. Start a roadmap's first stage from **Continue a \
                 roadmap**.",
            )
            .await;
    }
}

/// What became of one stage's start.
pub(crate) enum Began {
    /// It started as Conversation `id`, on `branch`.
    Started { id: i64, branch: String },

    /// There was no place for it, for the sentence's reason — its roadmap's, or
    /// the server's — and nothing was made. Said nowhere: what waits is for
    /// whoever asked to say. See [`begin`].
    NoPlace(String),

    /// It halted, for the sentence's reason: said already, where [`start`] says
    /// its halts, or in the log alone where the sentence says so.
    Halted(String),
}

impl Began {
    /// A halt with nothing to say but that it happened, the log holding why.
    fn unsaid(stage: &Stage) -> Began {
        Began::Halted(format!(
            "Stage {} of the `{}` roadmap couldn't be started. The server log says why.",
            stage.label, stage.roadmap,
        ))
    }
}

/// Start `stage` from `settled` — the Conversation an Activity runs on — cut
/// from `base`, as [`reading`] starts each stage it finds ready: the host's half
/// of an Activity's *start a Conversation*.
///
/// **The limits are the host's.** Unless `brought` is a press, a start is
/// weighed against the roadmap's `roadmap_stages` and the server's
/// `conversations`, both off `config.yaml` as it stands, and the places taken
/// counted afresh — so a stage held for a place starts at the first ask after
/// one frees. The record's stages in flight hold the roadmap's places, and the
/// two registers the server's, less the settling Conversation's own as
/// [`reading`] discounts it.
///
/// Whoever calls holds [`AppState::starting`] where two runs could overlap, as
/// [`reading`] does: this takes nothing, so that a run asking for several
/// starts can hold it across all of them.
pub(crate) async fn begin(
    state: &AppState,
    settled: i64,
    stage: Stage,
    base: String,
    stacks: bool,
    brought: Brought,
) -> Began {
    let Some(conversation) = load(state, settled).await else {
        return Began::unsaid(&stage);
    };

    if brought != Brought::Press {
        let record = match store::stage_standings(&state.pool, conversation.repo.id).await {
            Ok(record) => record,
            Err(error) => {
                tracing::error!(error = ?error, settled, "reading what a roadmap's stages had got to failed");
                return Began::unsaid(&stage);
            }
        };

        let config = state.settings.config();
        let at_once = config.at_once();

        let in_flight = record
            .stages(&stage.roadmap)
            .into_iter()
            .filter(|(_, standing, ..)| *standing == store::StageStanding::InFlight)
            .count();

        if in_flight >= at_once.roadmap_stages() {
            return Began::NoPlace(stages::waiting_on_its_roadmap(
                &stage.roadmap,
                &stage.label,
                &stage.title,
                stages::RoadmapPlaces::now(at_once),
            ));
        }

        let mut taking = state.drivers.taking(&state.sessions.working());

        if brought == Brought::Settle {
            taking.remove(&settled);
        }

        if taking.len() >= at_once.conversations() {
            return Began::NoPlace(stages::waiting_on_the_server(
                &stage.roadmap,
                &stage.label,
                &stage.title,
            ));
        }
    }

    start(state, &conversation, settled, stage, stacks, base, brought).await
}

/// Start `stage` as a Conversation of its own against the same Repo.
///
/// The order is the order [`crate::conversations::start_grilling`] does the same
/// job in, and for the same reason: git makes the branch and the worktree, and
/// only then does the store hear about it. A row saying a stage is under way with
/// nothing checked out would be a Conversation nothing could run and nothing
/// would clean up.
///
/// Everything that stops it stops it with a notice on the Timeline of the
/// Conversation that has just settled. That is where the human is looking — the
/// stage that would have carried it on does not exist, so there is no Timeline of
/// its own to say anything on. Where a **look** brought the start about, that
/// Conversation is the foot of the roadmap's chain and the halts go to the log
/// instead — see [`Brought::not_started`], which is where that is decided and
/// why. What the stage *starting* says is said either way: it happened, and it
/// happens once.
///
/// `settled` is that Conversation whichever brought this about, its Pairings and
/// its companions being what the stage inherits — see [`settle`].
///
/// `base` is the branch the stage is cut from — see [`cut_from`], which chose
/// it, and [`standing`], which is handed it and decides whether it is still
/// worth standing on.
async fn start(
    state: &AppState,
    conversation: &store::Conversation,
    settled: i64,
    stage: Stage,
    stacks: bool,
    base: String,
    brought: Brought,
) -> Began {
    let branch = stage.branch();
    let repo = conversation.repo.path.clone();

    // Every Profile is the predecessor's: a stage is the same work by the same
    // hands, one branch further on. The implementation one is what the session
    // runs under, and without it there is nothing to run.
    if conversation.implementation_pairing.is_none() {
        return halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap was ready to start, but this conversation's \
                 implementation profile is gone, so there's no account to run it under. Nothing \
                 was started.",
                stage.label, stage.roadmap,
            ),
        )
        .await;
    }

    // And whoever the commit Verkstead makes on the stage's fresh branch is by:
    // the clearing of whatever task list the branch it stands on was carrying —
    // see [`crate::tasks::clear`]. Asked here, with the other answers that cost
    // nothing and before anything is made, because that is the whole of what a
    // halt has to promise: no branch, no worktree, no companions and no
    // Conversation row for the human to find and wonder about.
    //
    // Asked whether or not there turns out to be a list, for the reason a press
    // asks it whether or not there is one: onboarding collects an author, so a
    // start without one is a misconfiguration to name rather than a case to work
    // around — and naming it here, where nothing has been made, is cheaper for
    // the human than naming it after a stage has half started.
    let config = state.settings.config();

    let Some(author) = config
        .author_of(conversation.repo.author.as_deref())
        .filter(|_| {
            config
                .author_missing(conversation.repo.author.as_deref())
                .is_none()
        })
        .and_then(Author::configured)
    else {
        let (missing, fix) = unsigned(
            &config,
            conversation.repo.author.as_deref(),
            &conversation.repo.name,
        );

        let halted = halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap was ready to start, but {}, so Verkstead can't \
                 commit on its branch. Nothing was started. {}, then continue the roadmap.",
                stage.label, stage.roadmap, missing, fix,
            ),
        )
        .await;

        // And the devices, exactly as a stage that started tells them: the
        // roadmap has stopped moving on its own, which is the fact a human
        // watching from a phone would otherwise learn by opening the sidebar
        // some hours later and finding nothing new in it.
        //
        // At the settle and not at a look, for the reason the roadmap
        // completing is only told about once: the author is missing until
        // somebody fills it in, and a look finds it missing again every
        // [`crate::Pace::places`] until they do.
        if brought != Brought::Look {
            crate::push::told(
                &state.pool,
                settled,
                crate::push::News::StageNeedsAuthor {
                    label: stage.label.clone(),
                    roadmap: stage.roadmap.clone(),
                },
            );
        }

        return halted;
    };

    // And the companions it inherits, each still the Repo's own Author's: the
    // set was admitted once, but a hand edit of `config.yaml` or a repoint
    // since can have moved one under another — and one sandbox is one
    // `GH_TOKEN` and one git author (ADR-0025). Before anything is made, for
    // the author's reason.
    if let Some(other) = crate::conversations::other_author(
        &config,
        &conversation.repo,
        conversation
            .companions
            .iter()
            .map(|companion| &companion.repo),
    ) {
        return halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap was ready to start, but its companion repo `{}` is \
                 {}'s and its repo is {}'s, and one sandbox works as one author. Nothing was \
                 started. Pick the same author for both under Repos, then continue the roadmap.",
                stage.label, stage.roadmap, other.companion, other.companion_author, other.author,
            ),
        )
        .await;
    }

    // A branch by that name already is a stage somebody — or some earlier run —
    // has started already. Refused rather than worked around: the alternative is
    // a second Conversation quietly doing a stage that is already under way, on a
    // branch named after neither of them.
    //
    // Either name, because a stage started before the scheme changed is on the
    // former one — and the commit ticking its box rides on that branch
    // until the pull request merges, so the branch is the only thing saying the
    // stage is under way. The notice names whichever was found, that being the
    // one the human would go and look at.
    let already = match taken(&repo, &branch).await {
        true => Some(branch.clone()),
        false => {
            let former = stage.former_branch();

            taken(&repo, &former).await.then_some(former)
        }
    };

    if let Some(found) = already {
        return halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap was ready to start, but `{found}` is already a \
                 branch of this repository, so it looks started already. Nothing was started.",
                stage.label, stage.roadmap,
            ),
        )
        .await;
    }

    // And a branch standing where a component of the stage's own branch path
    // goes is one git will not make at all — see [`crate::stages::in_the_way`].
    // Named rather than left to git, whose refusal reaches the server log and
    // nobody else: this runs where nobody is watching, and a roadmap that stops
    // for a reason nobody is told is a roadmap nobody restarts.
    //
    // Here with the taken check and before the fetch, for its reason: it asks
    // nothing of any remote, and a halt that costs nothing is a halt that
    // happens before anything has been made.
    if let Some(by) = blocking(&repo, &branch).await {
        return halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap was ready to start, but `{by}` is already a branch \
                 of this repository, and it stands in the way of `{branch}`. Nothing was started, \
                 and nothing will start until that branch is renamed or gone.",
                stage.label, stage.roadmap,
            ),
        )
        .await;
    }

    // Where the branch goes, which is the whole of what Verkstead decides about
    // stacking. Off the runtime's threads: a fetch, and a handful of git reads
    // against a local directory.
    let stands = tokio::task::spawn_blocking({
        let repo = repo.clone();
        let default = conversation.repo.default_branch.clone();
        let gh = state.github.as_author(conversation.repo.author.as_deref());

        move || standing(&repo, &gh.credential(), &default, &base, stacks)
    })
    .await;

    let stands = match stands {
        Ok(Some(stands)) => stands,

        // Nobody is at a button to refuse with: this runs at the end of an
        // unattended run, so a fetch git would not make halts the stage with a
        // notice naming it. Halted rather than carried on with, because a stage
        // branched off refs nobody can vouch for is a whole stage of work
        // starting from the wrong place — and which place that should be is a
        // question this cannot answer without them either.
        Ok(None) => {
            return halting(
                state,
                brought,
                settled,
                format!(
                    "Stage {} of the `{}` roadmap was ready to start, but git wouldn't fetch \
                     from this repository's remote, so its base can't be trusted to match origin. \
                     Nothing was started. The server log says why the fetch failed.",
                    stage.label, stage.roadmap,
                ),
            )
            .await;
        }

        Err(error) => {
            tracing::error!(error = ?error, settled, "deciding where the next stage's branch goes failed");
            return Began::unsaid(&stage);
        }
    };

    let cut_from = stands.base().map(str::to_owned);
    let from = stands.from().to_owned();

    let top = merging::top(state).await;
    let started = store::start_conversation(
        &state.pool,
        conversation.repo.id,
        &branch,
        &state.device,
        top.as_deref(),
    )
    .await;

    let id = match started {
        Ok(Some(id)) => id,
        Ok(None) => {
            tracing::error!(
                settled,
                "the Repo the stage would be against has gone, so nothing was started"
            );
            return Began::unsaid(&stage);
        }
        Err(error) => {
            tracing::error!(error = ?error, settled, "starting the next stage's Conversation failed");
            return Began::unsaid(&stage);
        }
    };

    // Everything the human would have settled before pressing anything: who it
    // runs as, what it is about, and which repositories it works alongside. All
    // of it while it is still drafting, which is the only state any of them can
    // be recorded in.
    if let Err(error) = settle(state, id, conversation, &stage).await {
        tracing::error!(error = ?error, settled, stage = id, "preparing the next stage's Conversation failed");

        gave_up(state, id).await;

        return halting(
            state,
            brought,
            settled,
            format!(
                "Stage {} of the `{}` roadmap couldn't be given everything it inherits from \
                 this conversation: {error}. Nothing was started.",
                stage.label, stage.roadmap,
            ),
        )
        .await;
    }

    let path = worktrees::worktree_path(&state.data_dir, id, &conversation.repo.name, &branch);

    // Every checkout the stage needs, asked of git before any of them is made:
    // the branch off `from`, and one per companion it has just inherited. The
    // whole list is planned first for the reason a grill start plans one — that
    // is what lets a stage that cannot be given one companion start with nothing
    // left behind anywhere.

    let made = tokio::task::spawn_blocking({
        let path = path.clone();
        let branch = branch.clone();
        let from = from.clone();
        let data = state.data_dir.clone();
        let companions = conversation.companions.clone();
        let base = cut_from.clone();
        let checkouts = state.checkouts.clone();
        let gh = state.github.clone();

        move || {
            let Some(commit) = worktrees::resolve(&repo, &from) else {
                return Err(Halted::Own);
            };

            let mut planned = vec![Checkout {
                companion: None,
                repo,
                path,
                branch: Some(branch.clone()),
                commit: commit.clone(),
            }];

            for companion in companions {
                // Whatever has been planned so far: until they exist the
                // filesystem cannot tell two directories apart, so two
                // companions coming off one branch name would otherwise be
                // handed the same one. See [`worktrees::unclaimed_path`].
                let claimed: Vec<PathBuf> = planned
                    .iter()
                    .map(|checkout| checkout.path.clone())
                    .collect();

                planned.push(beside(
                    &data,
                    &gh,
                    id,
                    &branch,
                    base.as_deref(),
                    companion,
                    &claimed,
                )?);
            }

            // And only now, held from the first directory this makes to the
            // record naming it, as a grill start holds it and for its reason: a
            // directory made and not yet recorded is one the sweep of orphaned
            // worktrees would read as nobody's. Here rather than around the
            // whole of this, because [`beside`] fetches once per companion and
            // a fetch has no deadline to answer within. See
            // [`crate::AppState::checkouts`].
            let making = checkouts.blocking_lock_owned();

            make(&planned)?;

            // And the list the branch it stands on was carrying goes with the
            // same step a press that cuts a branch takes — see [`clearing`]: a
            // stage whose branch arrives holding somebody else's plan is a
            // planning session ended before it has asked anything, which is
            // what an unattended run has nobody to notice.
            let cleared = clearing(&planned, &from, &author)?;

            Ok((commit, recorded(&planned), cleared, making))
        }
    })
    .await;

    let (commit, checkouts, cleared, making) = match made {
        Ok(Ok(made)) => made,
        Ok(Err(halted)) => {
            gave_up(state, id).await;

            return halting(state, brought, settled, halted.said(&stage, &branch, &from)).await;
        }
        Err(error) => {
            tracing::error!(error = ?error, settled, stage = id, "making the next stage's worktrees failed");
            gave_up(state, id).await;

            return Began::unsaid(&stage);
        }
    };

    match store::start_stage(
        &state.pool,
        id,
        store::Base {
            commit: &commit,
            named: Some(&from),
        },
        &path,
        cut_from.as_deref(),
        store::RoadmapStage {
            roadmap: &stage.roadmap,
            label: &stage.label,
        },
        &checkouts,
    )
    .await
    {
        Ok(store::Staged::Started) => {}
        Ok(refused) => {
            tracing::error!(
                settled,
                stage = id,
                refused = ?refused,
                "the next stage's Conversation could not be set working",
            );
            return Began::unsaid(&stage);
        }
        Err(error) => {
            tracing::error!(error = ?error, settled, stage = id, "recording the next stage failed");
            return Began::unsaid(&stage);
        }
    }

    // Recorded, so the sweep would keep them. What follows says so on two
    // Timelines and launches a session, and none of it makes a directory.
    drop(making);

    // What the branch it stands on was carrying and this one no longer is, said
    // before what was decided about the branch: the clearing happened first, and
    // a Timeline reads in the order things happened. Said every time it happens
    // rather than only where the list was worth something — a branch that
    // quietly lost a file it was cut with is the one thing this must never look
    // like.
    if let Some(notice) = cleared.notice(&from) {
        say(state, id, &notice).await;
    }

    // What Verkstead decided, on both Timelines: on the stage's, because the
    // branch it is on was nobody's choice but this; and on the settled one,
    // because that is where the human was watching when it happened.
    say(state, id, &begun(&stage, &branch, &stands)).await;

    // And where it runs, its line declaring a platform: placed once, here, before
    // its planning session starts and before the roadmap is told it started, so
    // that what the roadmap is told names the device it went to (ADR-0029,
    // *Placing declared work*). After the stage's own Notices, which cross with
    // it where it moves.
    let placed = placed(state, id, &stage).await;

    brought
        .started(state, settled, &started_where(&stage, &branch, &placed))
        .await;

    tracing::info!(
        settled,
        stage = id,
        branch,
        label = stage.label,
        roadmap = stage.roadmap,
        "the next stage of the roadmap has started",
    );

    // And the devices, because a roadmap moving on is the milestone the human
    // would otherwise find out about by opening the sidebar: the stage before
    // this one is complete and this one is already running, and none of it was
    // asked for. Told about the stage that started rather than the one that
    // settled — that is where the work is now, so that is what tapping it opens.
    crate::push::told(
        &state.pool,
        id,
        crate::push::News::StageStarted {
            label: stage.label.clone(),
            roadmap: stage.roadmap.clone(),
        },
    );

    // Both Timelines were said by the notices above, each on its own. What is
    // left to say is the sidebar: there is a Conversation in the list that was
    // not there a moment ago, and an open page should show it without being
    // reloaded.
    state.nudges.announce(Nudge::Conversations);

    // Moving, the far end's arrival plans it, by the Resume it presses for
    // itself; asked about, the human's answer does. Neither is this device's to
    // launch, and nothing here is driving it.
    if placed.here() {
        // Taken here rather than by the planning, which is started from more
        // than one place and takes the registration from all of them — see
        // [`crate::runner::plan_stage`].
        let driving = state.drivers.driving(id);

        tokio::spawn(crate::runner::plan_stage(state.clone(), id, driving));
    }

    Began::Started { id, branch }
}

/// Place `stage`, just recorded at home as Conversation `id`, where its line
/// declares a platform: once, before its planning session starts — see
/// [`crate::placing::stage`]. A line declaring none plans here.
///
/// Every start of a stage goes through this, a settle's and a *Continue a
/// roadmap* press's alike: somebody may be at the workbench for the press, but
/// they pick no device for it.
pub(crate) async fn placed(state: &AppState, id: i64, stage: &Stage) -> crate::placing::Placed {
    match stage.platform {
        Some(wants) => crate::placing::stage(state, id, &stage.label, wants).await,
        None => crate::placing::Placed::Here,
    }
}

/// What the roadmap is told about `stage` starting on `branch`, and where it
/// was `placed`.
fn started_where(stage: &Stage, branch: &str, placed: &crate::placing::Placed) -> String {
    format!(
        "Stage {} of the `{}` roadmap, *{}*, has started as a conversation of its own on \
         `{branch}`.{}",
        stage.label,
        stage.roadmap,
        stage.title,
        where_it_runs(stage, placed),
    )
}

/// Where `stage` runs, having been `placed`, as the sentence that follows the
/// one saying it started: nothing for a stage declaring no platform, or one
/// that is of this device's.
pub(crate) fn where_it_runs(stage: &Stage, placed: &crate::placing::Placed) -> String {
    let wants = stage
        .platform
        .map(|wants| crate::platform::os_word(wants, None));

    match (placed, wants) {
        (crate::placing::Placed::Moving { to }, Some(wants)) => {
            format!(" It wants {wants}, so it's moving to **{to}**.")
        }
        (crate::placing::Placed::Asked, Some(wants)) => {
            format!(" It wants {wants}, and waits for you to say where it runs.")
        }
        (crate::placing::Placed::Instead { why }, Some(wants)) => {
            format!(" It wants {wants}, but {why}, so it's running here.")
        }
        _ => String::new(),
    }
}

/// Where a stage's branch starts, and why it starts there.
///
/// Handed the branch [`cut_from`] chose — the highest settled branch of the
/// roadmap's chain — and asked whether that is still somewhere to start. Two
/// questions decide it, in this order. The first is whether the repository
/// records a way to stack a stage for review, and one that does gets what it
/// records. The second is asked where it does not, and it is a fact about git
/// rather than a convention: **is the branch this one would be cut from already
/// in the default branch?**
///
/// The second question is asked because the first cannot answer it. A repository
/// that has written nothing down has said nothing about where a stage's work
/// lives — and reading only the file, its every stage came off the default
/// branch, including the ones whose predecessor was sitting unmerged on a pull
/// request: a whole stage built without the stage it builds on. Where the branch
/// starts was always Verkstead's to decide, and a base that does not hold the
/// work being built on is the wrong one whatever a repository has written down.
///
/// What the block still decides is the half that was always the repository's:
/// what the session does about the *pull request*. Where it is there the session
/// stacks the review the way the block says; where it is not the session opens
/// an ordinary pull request, which carries the branch below it until that one
/// merges — and the Timeline says so, because a decision taken while nobody was
/// looking is owed an account of itself.
///
/// **None of this says what the stage ends up stacked on.** That is settled at
/// its finish, when it joins the chain on top of whatever is there by then —
/// see [`crate::joins`]. What is decided here is the base, and the two stopped
/// being one fact when the join moved to the finish.
pub(crate) enum Stands {
    /// The repository records a way to stack a stage for review, so this one is
    /// cut from the base and the session follows the block when it opens the
    /// pull request.
    Recorded {
        /// The branch this stage is cut from.
        base: String,
    },

    /// It records none, and the default branch does not hold the base — so the
    /// branch is cut from it anyway, that being where the work this stage
    /// builds on is.
    Unrecorded {
        /// The branch this stage is cut from.
        base: String,

        /// And the default branch that does not hold it, for saying which one
        /// was asked.
        default: String,
    },

    /// It records none and there is nothing left to stand on: the base is
    /// already in the default branch, which is the ordinary unstacked start.
    Off {
        /// The default branch, as origin is holding it.
        default: String,
    },
}

impl Stands {
    /// The ref the branch is cut from.
    fn from(&self) -> &str {
        match self {
            Self::Recorded { base } | Self::Unrecorded { base, .. } => base,
            Self::Off { default } => default,
        }
    }

    /// The branch this stage was cut from, where that is a branch rather than
    /// the default branch — which is what the record keeps, what a companion's
    /// own branch mirrors, and what the planning session is told.
    ///
    /// Not what it ends up stacked on: the join at its finish decides that.
    fn base(&self) -> Option<&str> {
        match self {
            Self::Recorded { base } | Self::Unrecorded { base, .. } => Some(base),
            Self::Off { .. } => None,
        }
    }
}

/// Ask git where the stage's branch starts — or `None` where it would not
/// fetch, which is the one answer that starts nothing.
///
/// **A recorded stack asks git nothing.** It is cut from `base`, which is work
/// on this machine and nowhere else: there is no remote copy of it to be
/// behind, so there is nothing a fetch could freshen and nothing about the
/// default branch that would change the answer.
///
/// **Everything else fetches first.** What the default branch *means* is what
/// origin is holding rather than wherever this checkout's copy of it was last
/// left, and both things asked of it here turn on that — the commit an unstacked
/// stage comes off, and whether the base is in it. Without the fetch a machine
/// that has not pulled for a week would start every stage a week behind, and
/// would read a base merged a week ago as still in flight.
///
/// **And what git will not say reads as unmerged**, which is the safe way round
/// for the one thing it decides. Standing on a base that had in fact merged
/// costs a base behind the default branch, which the next merge carries
/// forward; coming off the default branch when it is unmerged costs the whole
/// of the work the stage was to build on. A base that resolves to no commit is
/// the exception, and not the same thing: there is no branch there to stand on,
/// so the default branch is all there is.
///
/// Blocking, and called on a borrowed thread: a fetch has no deadline to answer
/// within.
fn standing(
    repo: &Path,
    credential: &Credential,
    default: &str,
    base: &str,
    stacks: bool,
) -> Option<Stands> {
    if stacks {
        return Some(Stands::Recorded {
            base: base.to_owned(),
        });
    }

    if let worktrees::Fetched::Failed(said) = worktrees::fetch(repo, credential) {
        tracing::error!(
            said,
            repo = %repo.display(),
            "fetching a Repo's remotes failed, so the next stage is not being started",
        );

        return None;
    }

    let default = worktrees::default_ref(repo, default);

    let held = match worktrees::resolve(repo, base) {
        Some(tip) => worktrees::merged(repo, &tip, &default) == Some(true),
        None => true,
    };

    Some(if held {
        Stands::Off { default }
    } else {
        Stands::Unrecorded {
            base: base.to_owned(),
            default,
        }
    })
}

/// What the stage's own Timeline is told: which stage it is, and where its
/// branch came from.
///
/// All of it said plainly, including the half that is an absence — a stage cut
/// from unmerged work in a repository that records no way to stack one for
/// review is a decision, and one the human may want to do something about
/// before the pull request is opened.
///
/// **Cut from** rather than *stacks on*, because those are two facts now: this
/// is the base, and what the stage ends up stacked on is settled at its finish
/// when it joins the chain — see [`crate::joins`]. A notice promising the one
/// while saying the other is a notice the finish would contradict.
fn begun(stage: &Stage, branch: &str, stands: &Stands) -> String {
    // The brief named rather than linked: it is a path in a Worktree the
    // workbench has no route to, and a link that went nowhere would be worse
    // than the path itself.
    let started = format!(
        "Stage {} of the `{}` roadmap, *{}*, started from `{}` with nobody asked.",
        stage.label, stage.roadmap, stage.title, stage.brief_path,
    );

    match stands {
        Stands::Recorded { base } => format!(
            "{started} Its branch `{branch}` was cut from `{base}`, the highest settled branch \
             of this roadmap's chain. It joins that chain at its finish, as this repository's \
             `{}` records.",
            stages::GIT_WORKFLOW,
        ),
        Stands::Unrecorded { base, default } => format!(
            "{started} Its branch `{branch}` was cut from `{base}`, the highest settled branch \
             of this roadmap's chain, because `{default}` doesn't hold that work yet. This \
             repository's `{}` records no way to stack a stage for review, so its pull request \
             carries the branch below it until that one merges.",
            stages::GIT_WORKFLOW,
        ),
        Stands::Off { default } => format!(
            "{started} Its branch `{branch}` came off `{default}`, which already holds \
             everything this roadmap has finished.",
        ),
    }
}

/// One checkout a stage start is about to make: which repository, where it goes,
/// what it holds and what it came off.
///
/// The stage's own and each of its companions in the one shape, because from the
/// moment they are planned they are the same thing — a worktree of a registered
/// repository. What differs between them is two fields, and both of them read as
/// what they are: a companion is named, and a checkout that holds no branch is
/// detached.
struct Checkout {
    /// The companion Repo this is a checkout of — its id and what it is called —
    /// or `None` for the stage's own.
    ///
    /// The id is what the record is written against, and the name is what a
    /// notice says. Together they are the whole of what a companion's checkout
    /// needs that the stage's own does not.
    companion: Option<(i64, String)>,

    /// The repository the worktree is made from.
    repo: PathBuf,

    /// Where the checkout goes, under the Data Directory.
    path: PathBuf,

    /// The branch to cut, or `None` for a detached checkout — which is what a
    /// read-only companion gets, having nothing to commit and no business taking
    /// a name in somebody else's repository.
    branch: Option<String>,

    /// The commit it comes off.
    commit: String,
}

/// Why a stage was not started, once there was git to ask.
///
/// Every one of them halts the stage rather than carrying it on without: nobody
/// is at a button to be refused, and a stage that quietly built without a
/// repository the roadmap was grilled against is a worse outcome than a stage
/// that waited.
enum Halted {
    /// The stage's own checkout: git would not say what its branch comes off, or
    /// would not make the worktree.
    ///
    /// One case rather than two, as it always was: what the human does about
    /// either is look at the repository the branch was going into.
    Own,

    /// One of the companions it inherits, named — because *which one* is the
    /// whole of what the human needs.
    Companion { repo: String, why: Why },
}

/// What git would not do for a companion, in the order it is asked: what
/// [`beside`] asks before anything is made, and then the making itself.
enum Why {
    FetchFailed,
    NoBaseCommit,
    BranchExists,
    BranchInTheWay { by: String },
    WorktreeRefused,
}

impl Halted {
    /// The notice this goes on the settled Conversation's Timeline as.
    ///
    /// Which repository and what git would not do, and then that nothing was
    /// started and nothing was left behind — because the human reading it is
    /// deciding whether there is a half-made stage somewhere to go and tidy, and
    /// there never is.
    fn said(&self, stage: &Stage, branch: &str, from: &str) -> String {
        let start = format!("Stage {} of the `{}` roadmap", stage.label, stage.roadmap);

        match self {
            Self::Own => format!(
                "{start} couldn't be given a worktree on `{branch}` off `{from}`. Nothing was \
                 started.",
            ),
            Self::Companion { repo, why } => format!(
                "{start} works alongside `{repo}`, the companion repo it inherits from this \
                 conversation, and {}. Nothing was started, and nothing was left behind.",
                why.said(),
            ),
        }
    }
}

impl Why {
    /// The clause that goes after the repository's name.
    ///
    /// A `String` rather than a `&'static str` for the one of them that names a
    /// branch: which branch it is is the whole of what the human goes and does
    /// something about, so it is said rather than left to the server log.
    fn said(&self) -> String {
        match self {
            Self::FetchFailed => {
                "git wouldn't fetch from that repo's remote, so what its checkout would come off \
                 can't be trusted to be what origin is holding. The server log says why the \
                 fetch failed"
                    .to_owned()
            }
            Self::NoBaseCommit => {
                "what its checkout comes off resolves to no commit there".to_owned()
            }
            Self::BranchExists => {
                "the branch this stage would cut in it is already a branch of that repo".to_owned()
            }
            Self::BranchInTheWay { by } => format!(
                "`{by}` is already a branch of that repo, which stands in the way of the branch \
                 this stage would cut in it"
            ),
            Self::WorktreeRefused => "git wouldn't make its checkout".to_owned(),
        }
    }
}

/// Ask git everything one inherited companion's checkout turns on, and come back
/// with what it will be.
///
/// **A read-write companion is cut a branch named after the stage's own**,
/// whatever the row it inherited said — see [`settle`], which is where the
/// typed name is dropped. Where the stage's own branch was cut from a branch,
/// this one is cut from that branch's companion in the same repository: that is
/// where the work it builds on is, the stage it came from having committed in
/// it and its pull request there being unmerged for just as long. Which is
/// `base`'s whole job — the branch the stage's own was cut from where it was
/// cut from one, and `None` where it came off the default branch.
///
/// A branch on this machine and nowhere else has no remote copy to be behind, so
/// a stacked companion asks for no fetch, exactly as a stacked stage's own
/// branch does not.
///
/// **Everything else fetches, then resolves, then checks the branch** — the
/// grill start's order, for the grill start's reasons. An unstacked stage's
/// read-write companion comes off the base its row names, and a read-only one is
/// detached at whatever that base comes to at this moment, that being the only
/// commit anything will ever be able to name it by. A companion whose repository
/// has no remote has nothing to fetch and is never halted for it.
///
/// Nothing is made here. What comes back is a plan, and the making waits until
/// every checkout has one: that is what lets a stage that cannot be given one
/// companion start without having checked out another.
fn beside(
    data: &Path,
    gh: &Gh,
    id: i64,
    branch: &str,
    base: Option<&str>,
    companion: store::Companion,
    claimed: &[PathBuf],
) -> Result<Checkout, Halted> {
    let repo = companion.repo.path.clone();
    let halted = |why| Halted::Companion {
        repo: companion.repo.name.clone(),
        why,
    };

    // The row this stage will hold is the inherited one with the branch name
    // taken off, so what it is called resolves through the mirroring rule rather
    // than being assigned here — one place for that rule, and it is
    // [`store::Companion::branch_for`].
    let cut = store::Companion {
        branch: String::new(),
        ..companion.clone()
    }
    .branch_for(branch);

    // And that base's own name in this repository, resolved the same way
    // against the branch the stage's own was cut from. `None` on a read-only
    // companion and on an unstacked stage, both of which come off the
    // configured base instead.
    let cut_from = base.and_then(|base| companion.branch_for(base));

    let named = match &cut_from {
        Some(cut_from) => cut_from.clone(),
        None => {
            // As the companion's own Author, whose token reaches it.
            let credential = gh.as_author(companion.repo.author.as_deref()).credential();

            if let worktrees::Fetched::Failed(said) = worktrees::fetch(&repo, &credential) {
                tracing::error!(
                    said,
                    repo = %repo.display(),
                    "fetching a companion Repo's remotes failed, so the next stage is not being started",
                );

                return Err(halted(Why::FetchFailed));
            }

            // The branch of that repository's own the human picked while
            // drafting, or its default branch as origin holds it — the rule the
            // stage's own base follows, asked of the companion's repository.
            match companion.base_ref.clone() {
                Some(picked) => picked,
                None => worktrees::default_ref(&repo, &companion.repo.default_branch),
            }
        }
    };

    let Some(commit) = worktrees::resolve(&repo, &named) else {
        return Err(halted(Why::NoBaseCommit));
    };

    // A name already taken in that repository is somebody else's work — this
    // stage has never been started, so nothing of its own can be holding it.
    if let Some(cut) = &cut
        && worktrees::branch_exists(&repo, cut)
    {
        return Err(halted(Why::BranchExists));
    }

    // And nothing of that repository's standing where a component of that name's
    // own path goes, which is a branch git will not make rather than one
    // somebody is already on — see [`crate::stages::in_the_way`]. The stage's
    // branch is mirrored into a companion whole, `roadmaps/` and all, so the
    // collision this scheme leaves behind is the companion's to have too — and
    // left to git it halts the roadmap with nothing said but *git would not make
    // its checkout*, which is what naming it here is for.
    if let Some(cut) = &cut
        && let Some(by) = crate::stages::in_the_way(&repo, cut)
    {
        return Err(halted(Why::BranchInTheWay { by }));
    }

    // Named for the Repo and what the checkout holds, as the stage's own is: the
    // branch where there is one, and otherwise the base it stands at — a
    // read-only companion holds no branch to be named for.
    let holds = cut.clone().unwrap_or(named);

    Ok(Checkout {
        companion: Some((companion.repo.id, companion.repo.name.clone())),
        path: worktrees::unclaimed_path(data, id, &companion.repo.name, &holds, claimed),
        repo,
        branch: cut,
        commit,
    })
}

/// Make every checkout of a start, or unmake the ones already made and say which
/// one would not be.
///
/// The one place a stage start creates anything, which is what makes *nothing
/// left behind* something to hold rather than something to hope for. What is
/// unwound is directory and branch together — see [`worktrees::unmake`] —
/// because a branch cut moments ago by a start that then halted holds nothing
/// worth keeping.
fn make(planned: &[Checkout]) -> Result<(), Halted> {
    for (nth, checkout) in planned.iter().enumerate() {
        let made = match &checkout.branch {
            Some(branch) => {
                worktrees::add(&checkout.repo, &checkout.path, branch, &checkout.commit)
            }
            None => worktrees::add_detached(&checkout.repo, &checkout.path, &checkout.commit),
        };

        if made {
            continue;
        }

        // This one included, and first: an `add` that fell over may have made
        // the directory, or the branch, or neither, and what is being unwound is
        // whatever it did get as far as. The rest newest first, which is the
        // order they were made in reversed.
        for done in planned[..=nth].iter().rev() {
            worktrees::unmake(&done.repo, &done.path, done.branch.as_deref());
        }

        return Err(match &checkout.companion {
            Some((_, repo)) => Halted::Companion {
                repo: repo.clone(),
                why: Why::WorktreeRefused,
            },
            None => Halted::Own,
        });
    }

    Ok(())
}

/// Clear the task list the stage's own checkout inherited from `from`, or take
/// the whole start back.
///
/// The step between the cut and the record moving, and the same one the presses
/// that cut a branch for new work take — see [`crate::tasks::clear`] for what an
/// inherited list does to the planning session that is about to run in here. A
/// stage is the case it was written for: nobody is watching, so a planning
/// session ended the moment it starts is a stage that sits at *blocked on you*
/// having asked nothing, or works a backlog that was never its own.
///
/// The stage's own checkout alone, which is the first of the list: nothing reads
/// `.tasks/` off a companion.
///
/// A git that would not be rid of the list halts the stage, unwinding every
/// checkout exactly as a `worktree add` git refused unwinds them — and said to
/// the human as [`Halted::Own`], because it is the same thing from where they
/// are standing: a stage that made nothing, with the reason in the server's log.
fn clearing(planned: &[Checkout], from: &str, author: &Signature) -> Result<Clearing, Halted> {
    let Some(own) = planned.first() else {
        return Ok(Clearing::Nothing);
    };

    match tasks::clear(&own.path, from, author) {
        Clearing::Refused => {
            // Newest first, which is the order they were made in reversed —
            // [`make`]'s own order when it unwinds what it got as far as.
            for done in planned.iter().rev() {
                worktrees::unmake(&done.repo, &done.path, done.branch.as_deref());
            }

            Err(Halted::Own)
        }
        cleared => Ok(cleared),
    }
}

/// Where each companion of a start was checked out and what it came off, for the
/// record that follows the work.
///
/// The commit as well as the directory, because a companion's base is a *name*
/// on its row and a name moves: a read-only companion is detached at whatever
/// that name came to at this moment, and this is the only thing that will ever
/// know which commit that was.
///
/// The stage's own is not among them: it goes on the row the store has always
/// kept for it, one per Conversation.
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

/// Give the new Conversation everything a human would have settled before
/// pressing anything: the Pairings, the stage brief as its Brief, and the
/// companion repos the work goes on alongside.
///
/// The one inheritance funnel, which is why the companions are here rather than
/// beside it: a stage has no draft moment of its own, so everything it would
/// have been set up with has to arrive in the one act, and a set copied
/// somewhere else would be a second place for it to be forgotten.
///
/// The Pairings are the predecessor's, every one of them. The implementation one
/// is what the work runs under, the review one is what looks at what it built,
/// and the grilling one is carried across because a stage
/// steered into a second round later is grilled by whatever the roadmap's work
/// has been grilled by all along.
///
/// Carried whole, model and all — and a predecessor whose Profile was chosen
/// before pairings existed carries no model, which leaves this stage running on
/// the same Profile's own model, exactly as its predecessor did.
///
/// **The *May be transferred to* ticks come across too** (ADR-0029, *Placing
/// declared work*): a stage may go everywhere its roadmap may, which is what
/// lets a stage declared `on windows` be moved to the Windows device the human
/// ticked at the roadmap's closing Set.
///
/// **The companions come across in the mode they were in**, off the same three
/// presses the setup card makes, this Conversation being a Draft with no branch
/// made — which is the only state any of them is allowed in. Every one of the
/// predecessor's, because a stage of a roadmap grilled against a repository is
/// the work that roadmap settled and needs what it was settled against.
///
/// **What does not come across is a typed branch name.** A companion branch
/// somebody named while drafting is the roadmap Conversation's own, and two
/// stages sharing one companion branch would be two review units on one branch
/// with two pull requests fighting over it. So the row is left mirroring, and
/// the stage's own branch is what its companion branches are called.
pub(crate) async fn settle(
    state: &AppState,
    id: i64,
    conversation: &store::Conversation,
    stage: &Stage,
) -> anyhow::Result<()> {
    // Whichever of the three the predecessor picked, the row that runs no
    // session included: a stage inherits what its roadmap was settled with, and
    // *not reviewed* is as much a settled choice as an account. Nothing is
    // inherited for the grilling role where the predecessor has no Pairing on it
    // — a roadmap Conversation started before *No grilling* retired can be
    // carrying a skip, and a stage of it is grilled by an account or by nobody
    // it could have inherited.
    if let Some(grilling) = &conversation.grilling_pairing {
        store::set_grilling_pairing(
            &state.pool,
            id,
            &grilling.profile.id,
            grilling.model.as_deref(),
        )
        .await?;
    }

    if let Some(implementation) = &conversation.implementation_pairing {
        store::set_implementation_pairing(
            &state.pool,
            id,
            &implementation.profile.id,
            implementation.model.as_deref(),
        )
        .await?;
    }

    match &conversation.review_pairing {
        store::Picked::Nothing => {}
        store::Picked::Skipped => {
            store::skip_review(&state.pool, id).await?;
        }
        store::Picked::Under(review) => {
            store::set_review_pairing(&state.pool, id, &review.profile.id, review.model.as_deref())
                .await?;
        }
    }

    store::save_brief(&state.pool, id, &stage.brief).await?;

    // Everywhere the roadmap may be moved to, the stage may be too: its ticks,
    // and the device it was drafted on where that is not this one — permitted
    // there by its birth key rather than a tick, which the stage's own key (this
    // device's) would otherwise lose it. Home is never a tick, being the stage's
    // own birth key.
    let drafted = store::birth(&state.pool, conversation.id).await?;

    for device in conversation
        .permitted
        .iter()
        .chain(drafted.as_ref().map(|born| &born.device))
        .filter(|device| **device != state.device)
    {
        store::permit_device(&state.pool, id, device).await?;
    }

    for companion in &conversation.companions {
        let named = &companion.repo.name;

        // Added the way the card adds one — read-only, on the default-branch
        // rule and mirroring — and then moved to what the predecessor's row
        // says. A Repo that has left the registry between the predecessor being
        // read and this write is the one thing that can refuse it, and it is
        // said with the repository named: a stage quietly built without a
        // repository the roadmap was grilled against is the worse outcome.
        let added = store::add_companion(&state.pool, id, companion.repo.id).await?;

        if added != store::Adding::Added {
            anyhow::bail!("`{named}` could not be put on it ({added:?})");
        }

        if companion.mode == store::CompanionMode::ReadWrite {
            configured(
                store::configure_companion(
                    &state.pool,
                    id,
                    companion.repo.id,
                    store::Change::Mode(store::CompanionMode::ReadWrite),
                )
                .await?,
                named,
            )?;
        }

        // The base as the human picked it, which is what an unstacked stage's
        // checkout comes off and what a read-only one is detached at. `None` is
        // the default-branch rule, which is what a fresh row already holds.
        if let Some(base) = companion.base_ref.as_deref() {
            configured(
                store::configure_companion(
                    &state.pool,
                    id,
                    companion.repo.id,
                    store::Change::Base(Some(base)),
                )
                .await?,
                named,
            )?;
        }
    }

    Ok(())
}

/// What a press on an inherited companion's row came to, with the repository
/// named where it came to nothing.
///
/// Only ever a race — the stage is drafting and the row was written a moment
/// ago — but a refusal swallowed here would leave a stage running against a
/// companion in the wrong mode, which is a session writing where it was never
/// given leave to.
fn configured(configured: store::Configured, repo: &str) -> anyhow::Result<()> {
    match configured {
        store::Configured::Saved => Ok(()),
        refused => anyhow::bail!("`{repo}` could not be set up on it ({refused:?})"),
    }
}

/// Stop the half-made Conversation, where a stage got as far as a record and no
/// further.
///
/// Closed rather than left drafting, because drafting is a Conversation waiting
/// for a human to write a Brief and press a button — and this one is a stage
/// nobody is going to start by hand. Closing is the work stopping wherever it
/// was, which is exactly what happened.
///
/// Nothing is left checked out by the time this can run, so there is nothing to
/// clean up but the row: the stage's worktree and its companions' are made in
/// one act that unmakes whatever it managed before it halted — see [`make`], and
/// `crate::conversations::unwind` for the one caller that halts after that act
/// has succeeded and takes them back itself before calling in here.
///
/// **Before the notice, every time.** Each of these halts ends by saying on the
/// settled Conversation's Timeline that nothing was started and nothing was left
/// behind, and that notice is what anybody watching sees first — the workbench,
/// a device, a test. Closing after it would leave a window in which the promise
/// is on the Timeline and the half-made record is still drafting.
pub(crate) async fn gave_up(state: &AppState, id: i64) {
    if let Err(error) = store::close_conversation(&state.pool, id).await {
        tracing::error!(error = ?error, conversation_id = id, "stopping a half-made stage failed");
    }
}

/// Which branch of `repo` stands in the way of one called `branch`, where any
/// does — [`crate::stages::in_the_way`], off the runtime's threads.
///
/// A git read that failed has already read as *something is there* inside, for
/// the reason [`taken`] reads one that way. A *join* that failed is the other
/// thing, and it comes back as nothing in the way — unlike [`taken`], and
/// deliberately: the only thing this decides is whether a halt says a name or
/// says nothing, and the name is the whole of its value. Nothing is taken over
/// by being wrong here, because git refuses the worktree at the branch that is
/// really in the way and the stage halts there instead, with the vaguer notice
/// this one exists to improve on. Naming a branch that was never in the way
/// would send the human to rename something that is not the problem.
async fn blocking(repo: &Path, branch: &str) -> Option<String> {
    let repo = repo.to_owned();
    let named = branch.to_owned();

    tokio::task::spawn_blocking(move || crate::stages::in_the_way(&repo, &named))
        .await
        .unwrap_or_else(|error| {
            tracing::error!(error = ?error, "asking what stood in a stage branch's way failed");

            None
        })
}

/// Whether `repo` already has a branch by that name.
async fn taken(repo: &Path, branch: &str) -> bool {
    let repo = repo.to_owned();
    let branch = branch.to_owned();

    tokio::task::spawn_blocking(move || worktrees::branch_exists(&repo, &branch))
        .await
        .unwrap_or_else(|error| {
            tracing::error!(error = ?error, "asking whether a branch was taken failed");
            // Reads as taken, which is the right way round for the one thing it
            // decides: what is on the other side of it is making a branch and
            // letting an agent loose on it.
            true
        })
}

/// Say that one stage did not start, wherever a start halts.
///
/// [`Brought::not_started`] with the sentence already built, which is what every
/// halt in [`start`] hands it: each of them is a `format!` of its own, and
/// spelling the call out at every one of them would bury what each is about.
///
/// Whether it reaches the Timeline is the reason the start was attempted — a
/// settle says it, a look logs it. See [`Brought::not_started`], which is where
/// that is decided and why.
async fn halting(state: &AppState, brought: Brought, settled: i64, markdown: String) -> Began {
    brought.not_started(state, settled, &markdown).await;

    Began::Halted(markdown)
}

/// Put a notice on a Timeline.
///
/// Nothing is refused for: by the time anything here has something to say, what
/// it is saying has already happened. A notice that could not be written is a
/// line in the log and no more.
pub(crate) async fn say(state: &AppState, conversation_id: i64, markdown: &str) {
    match store::note(&state.pool, conversation_id, markdown).await {
        Ok(true) => state.nudges.announce(Nudge::Conversation {
            conversation: conversation_id,
        }),
        Ok(false) => tracing::error!(
            conversation_id,
            "there is no Conversation left to say anything on"
        ),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "putting a notice on a Timeline failed")
        }
    }
}

/// The Conversation whose wrap-up has settled, or `None` where there is nothing
/// left to read.
async fn load(state: &AppState, conversation_id: i64) -> Option<store::Conversation> {
    match store::load_conversation(&state.pool, conversation_id).await {
        Ok(conversation) => conversation,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the Conversation that settled failed");
            None
        }
    }
}

/// What is missing that a stage cannot commit as, in the halt's words, and
/// what to do about it: the Repo called `repo` named, and sent to the Repos
/// pane, where its own record is why — an Author no longer in the one list, or
/// none picked among several — or told its token is on another device and
/// still to arrive from one; then the Repo's Author
/// named where there is more than one it could have been, and the sentence a
/// missing git author always had where there is not.
fn unsigned(config: &Config, recorded: Option<&str>, repo: &str) -> (String, String) {
    match config.author_missing(recorded) {
        Some(Unauthored::Gone) => {
            return (
                format!("the `{repo}` repo's author isn't configured any more"),
                "Pick another under Repos in settings".to_owned(),
            );
        }
        Some(Unauthored::Unpicked) => {
            return (
                format!("the `{repo}` repo has no author picked"),
                "Pick one under Repos in settings".to_owned(),
            );
        }
        Some(Unauthored::TokenAwaited) => {
            return (
                format!(
                    "the `{repo}` repo's author has a token on another device and it hasn't \
                     reached this one yet"
                ),
                "Once a device holding it is reachable again".to_owned(),
            );
        }
        None => {}
    }

    let named = config
        .author_of(recorded)
        .filter(|_| config.authors().len() > 1)
        .and_then(|author| Some((author.display_name().or(author.name())?, author)));

    match named {
        Some((called, author)) => (
            format!(
                "its repo's author, {called}, has no {} set",
                match author.name() {
                    None => "git name",
                    Some(_) => "email",
                },
            ),
            "Set it in settings".to_owned(),
        ),
        None => (
            "no git author is set".to_owned(),
            "Set one in settings".to_owned(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    /// The halt names the Repo's Author and what it lacks only where there is
    /// another Author it could have been taken for; with one, it says what a
    /// missing git author always said.
    #[test]
    fn a_halt_over_the_author_names_it_only_among_several() {
        let one = Config::read("authors:\n  - id: work\n    name: Tobias Cohen\n").unwrap();
        assert_eq!(
            unsigned(&one, Some("work"), "verkstead").0,
            "no git author is set"
        );
        assert_eq!(
            unsigned(&Config::default(), None, "verkstead").0,
            "no git author is set"
        );

        let two = Config::read(concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Tobias Cohen\n",
            "  - id: home\n",
            "    display_name: Home\n",
            "    email: tobi@example.com\n",
        ))
        .unwrap();
        assert_eq!(
            unsigned(&two, Some("work"), "verkstead"),
            (
                "its repo's author, Tobias Cohen, has no email set".to_owned(),
                "Set it in settings".to_owned()
            )
        );
        assert_eq!(
            unsigned(&two, Some("home"), "verkstead").0,
            "its repo's author, Home, has no git name set"
        );
        assert_eq!(
            unsigned(&two, None, "verkstead"),
            (
                "the `verkstead` repo has no author picked".to_owned(),
                "Pick one under Repos in settings".to_owned()
            )
        );
        assert_eq!(
            unsigned(&two, Some("gone"), "verkstead"),
            (
                "the `verkstead` repo's author isn't configured any more".to_owned(),
                "Pick another under Repos in settings".to_owned()
            )
        );
    }

    /// A halt over a Repo pointed at an Author whose token's copy has not
    /// arrived says so, and sends the human to a device holding it rather than
    /// to settings.
    #[test]
    fn a_halt_over_an_author_awaiting_its_token_says_it_is_on_its_way() {
        use crate::settings::{Recorded, Settings};

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings.holding_authors(vec![Recorded::of(
            Author::of(
                "away".to_owned(),
                None,
                Some("Ada Lovelace".to_owned()),
                Some("ada@away.example".to_owned()),
            ),
            true,
        )]);

        assert_eq!(
            unsigned(&settings.config(), Some("away"), "verkstead"),
            (
                "the `verkstead` repo's author has a token on another device and it hasn't \
                 reached this one yet"
                    .to_owned(),
                "Once a device holding it is reachable again".to_owned(),
            )
        );
    }

    /// A repository with a default branch and a branch off it to be cut from —
    /// which is the shape every stage start reads, whatever it decides.
    struct Repo {
        dir: tempfile::TempDir,
    }

    impl Repo {
        /// One commit on `main`, and a `roadmap/01-first` branch holding one
        /// commit more: a stage that has finished and whose work `main` has not
        /// taken.
        fn new() -> Repo {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path();

            run(path, &["init", "--initial-branch", "main"]);
            run(path, &["config", "user.email", "test@verkstead.invalid"]);
            run(path, &["config", "user.name", "Verkstead Test"]);

            write(path, "README.md", "# a repository\n");
            run(path, &["add", "-A"]);
            run(path, &["commit", "-m", "chore: what was here already"]);

            let repo = Repo { dir };

            run(repo.path(), &["checkout", "-q", "-b", "roadmap/01-first"]);
            write(repo.path(), "01.md", "# the stage before this one\n");
            run(repo.path(), &["add", "-A"]);
            run(repo.path(), &["commit", "-m", "feat: the stage before"]);
            run(repo.path(), &["checkout", "-q", "main"]);

            repo
        }

        fn path(&self) -> &Path {
            self.dir.path()
        }

        /// Take that branch into the default branch, which is the human merging
        /// its pull request.
        fn merge(&self) {
            run(
                self.path(),
                &[
                    "merge",
                    "-q",
                    "--no-ff",
                    "-m",
                    "merge it",
                    "roadmap/01-first",
                ],
            );
        }

        /// Where the stage's branch starts, as [`start`] asks it.
        fn stands(&self, stacks: bool) -> Stands {
            standing(
                self.path(),
                &Credential::host(),
                "main",
                "roadmap/01-first",
                stacks,
            )
            .expect("a repository with no remote has nothing to fail to fetch")
        }
    }

    /// An origin holding everything `repo` holds and one commit more, which
    /// `repo` has heard nothing about — the state a machine that has not pulled
    /// is in.
    ///
    /// A working clone rather than a bare one so that the extra commit can be
    /// made straight on its default branch, and made there rather than pushed
    /// from `repo`, being out of date about origin being the whole point.
    ///
    /// The caller keeps the directory alive: the fetch this sets up is against a
    /// path, and a tempdir that had gone would look exactly like being offline.
    fn behind_an_origin(repo: &Path, upstream: &Path) {
        run(
            upstream.parent().unwrap(),
            &[
                "clone",
                "--quiet",
                &repo.to_string_lossy(),
                &upstream.to_string_lossy(),
            ],
        );
        run(
            upstream,
            &["config", "user.email", "test@verkstead.invalid"],
        );
        run(upstream, &["config", "user.name", "Verkstead Test"]);

        run(
            repo,
            &["remote", "add", "origin", &upstream.to_string_lossy()],
        );
        run(repo, &["fetch", "--quiet", "origin"]);

        write(upstream, "ahead.md", "# origin moved on\n");
        run(upstream, &["add", "-A"]);
        run(upstream, &["commit", "-m", "docs: origin moves on"]);
    }

    fn write(dir: &Path, name: &str, contents: &str) {
        std::fs::write(dir.join(name), contents).unwrap();
    }

    fn run(dir: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .expect("git should be on the PATH for these tests");

        assert!(output.status.success(), "git {args:?} failed");

        String::from_utf8(output.stdout).unwrap()
    }

    /// A repository that records a stacking mechanism gets what it records, and
    /// git is asked nothing about it: the base is where the work is whether or
    /// not the default branch has taken it.
    #[test]
    fn a_recorded_stack_stands_on_the_base() {
        let repo = Repo::new();

        assert!(matches!(
            repo.stands(true),
            Stands::Recorded { base } if base == "roadmap/01-first",
        ));

        repo.merge();

        assert!(
            matches!(repo.stands(true), Stands::Recorded { .. }),
            "and it is what the repository records rather than what git says",
        );
    }

    /// The case this rule was written for: nothing recorded, and a base the
    /// default branch does not hold. The branch is cut from it anyway, because
    /// the alternative is a whole stage built without the work it builds on.
    #[test]
    fn an_unrecorded_stack_is_cut_from_an_unmerged_base() {
        let repo = Repo::new();

        let Stands::Unrecorded { base, default } = repo.stands(false) else {
            panic!("a base `main` does not hold is one to stand on");
        };

        assert_eq!(base, "roadmap/01-first");
        assert_eq!(
            default, "main",
            "and which branch was asked, for the notice"
        );
    }

    /// And once the human has merged it there is nothing left to stand on, so
    /// the branch comes off the default branch — the ordinary unstacked start,
    /// which is what this always was for a roadmap whose stages land as they go.
    #[test]
    fn a_merged_base_leaves_nothing_to_stand_on() {
        let repo = Repo::new();
        repo.merge();

        assert!(matches!(
            repo.stands(false),
            Stands::Off { default } if default == "main",
        ));
    }

    /// What the default branch *is* is what origin is holding, so the refs are
    /// made current before either question is asked of them. A base merged on
    /// origin and not yet here reads as merged, and the branch that comes off
    /// origin's tip has the work origin has.
    #[test]
    fn origin_is_fetched_before_the_default_branch_is_read() {
        let repo = Repo::new();
        let elsewhere = tempfile::tempdir().unwrap();
        let upstream = elsewhere.path().join("upstream");

        behind_an_origin(repo.path(), &upstream);

        // Merged over there and nowhere else, which is the state a human who
        // pressed the button on GitHub leaves.
        run(
            &upstream,
            &["fetch", "--quiet", "origin", "roadmap/01-first"],
        );
        run(
            &upstream,
            &["merge", "-q", "--no-ff", "-m", "merge it", "FETCH_HEAD"],
        );

        assert!(
            matches!(
                repo.stands(false),
                Stands::Off { ref default } if default == "origin/main",
            ),
            "a fetch is what tells this the base has landed: {:?}",
            run(repo.path(), &["log", "--oneline", "-1", "main"]),
        );
    }

    /// A repository git will not fetch from starts nothing. Where the branch
    /// goes turns on refs nobody can vouch for, and a stage started off those is
    /// a whole stage of work starting from the wrong place.
    #[test]
    fn a_fetch_git_will_not_make_starts_nothing() {
        let repo = Repo::new();

        run(
            repo.path(),
            &["remote", "add", "origin", "/verkstead/no/such/repository"],
        );

        assert!(
            standing(
                repo.path(),
                &Credential::host(),
                "main",
                "roadmap/01-first",
                false
            )
            .is_none()
        );

        assert!(
            standing(
                repo.path(),
                &Credential::host(),
                "main",
                "roadmap/01-first",
                true
            )
            .is_some(),
            "and a recorded stack is never refused for it, having asked for no fetch",
        );
    }

    /// A base branch that resolves to nothing is not a branch: there is
    /// nothing to stand on, so the default branch is all there is.
    #[test]
    fn a_base_that_resolves_to_nothing_is_not_stood_on() {
        let repo = Repo::new();

        assert!(matches!(
            standing(
                repo.path(),
                &Credential::host(),
                "main",
                "roadmap/no-such-branch",
                false
            ),
            Some(Stands::Off { .. }),
        ));
    }

    /// One link of a chain, as [`store::stage_chain`] reads it back.
    fn link(conversation_id: i64, stage: &str) -> store::Joined {
        store::Joined {
            conversation_id,
            stage: stage.to_owned(),
            branch: format!("roadmaps/rate-limiting/{stage}"),
        }
    }

    /// And what the record says each of them got to, in the shape both
    /// readings of a roadmap take one.
    ///
    /// None of them stopped, and none of them names a Conversation: whether a
    /// stage halted and which Conversation it is are both nothing this reading asks
    /// — see `store::StageStandings::stopped` and
    /// `store::StageStandings::conversation`, which the card is drawn from. So
    /// every row says `0`, which is nobody's.
    fn standings(rows: &[(&'static str, store::StageStanding)]) -> store::StageStandings {
        store::StageStandings::from_rows(
            rows.iter()
                .map(|(label, standing)| ("rate-limiting", *label, *standing, false, 0)),
        )
    }

    /// [`cut_from`] at the one roadmap every one of these is about.
    fn base<'a>(
        chain: &'a [store::Joined],
        record: &store::StageStandings,
        settled: &'a str,
    ) -> &'a str {
        cut_from(chain, record, "rate-limiting", settled)
    }

    /// A roadmap run in order gives the branch that has just settled, because
    /// that branch is the top of the chain. Which is every roadmap so far, and
    /// the whole of what must not move: nothing about such a start changes.
    #[test]
    fn a_roadmap_run_in_order_is_cut_from_the_stage_that_settled() {
        let chain = [link(7, "01"), link(9, "02")];
        let record = standings(&[
            ("01", store::StageStanding::Settled),
            ("02", store::StageStanding::Settled),
        ]);

        assert_eq!(
            base(&chain, &record, "roadmaps/rate-limiting/02"),
            "roadmaps/rate-limiting/02",
        );
    }

    /// A sibling that joined above the stage that settled, and settled itself,
    /// is what the next stage is cut from: it is higher in the chain, so its
    /// branch holds everything below it as well as its own work.
    #[test]
    fn a_settled_sibling_above_the_stage_that_settled_is_the_base() {
        let chain = [link(7, "01"), link(9, "02")];
        let record = standings(&[
            ("01", store::StageStanding::Settled),
            ("02", store::StageStanding::Settled),
        ]);

        assert_eq!(
            base(&chain, &record, "roadmaps/rate-limiting/01"),
            "roadmaps/rate-limiting/02",
            "stage 01 settled last, and stage 02 is above it in the chain",
        );
    }

    /// A link that has joined and not settled is a branch still moving, so the
    /// highest one that *has* settled is what is cut from — which may be the
    /// branch that just settled, under a sibling still wrapping up.
    #[test]
    fn an_unsettled_link_above_is_not_cut_from() {
        let chain = [link(7, "01"), link(9, "02")];
        let record = standings(&[
            ("01", store::StageStanding::Settled),
            ("02", store::StageStanding::InFlight),
        ]);

        assert_eq!(
            base(&chain, &record, "roadmaps/rate-limiting/01"),
            "roadmaps/rate-limiting/01",
        );
    }

    /// Stage 01 of a roadmap: nothing has joined, so the chain is its foot
    /// alone — the branch the roadmap itself was written on, which is the
    /// branch that has just settled. As it comes off today, and for the reason
    /// it has to keep coming off it.
    #[test]
    fn an_empty_chain_is_cut_from_the_branch_that_settled() {
        assert_eq!(
            base(&[], &standings(&[]), "roadmap/rate-limiting"),
            "roadmap/rate-limiting",
        );
    }

    /// And a chain whose every link is still moving comes to the same thing:
    /// the branch that settled is what there is.
    #[test]
    fn a_chain_with_nothing_settled_in_it_is_cut_from_the_branch_that_settled() {
        let chain = [link(9, "02")];
        let record = standings(&[("02", store::StageStanding::InFlight)]);

        assert_eq!(
            base(&chain, &record, "roadmap/rate-limiting"),
            "roadmap/rate-limiting",
        );
    }

    /// A stage attempted twice is two branches in the chain under one label,
    /// and the record has one standing for both. Walked from the top down, so
    /// what is found is the attempt that joined later — the one the chain is
    /// actually stacked through.
    #[test]
    fn a_stage_attempted_twice_is_cut_from_the_attempt_that_joined_later() {
        let chain = [
            store::Joined {
                conversation_id: 7,
                stage: "01".to_owned(),
                branch: "roadmaps/rate-limiting/01-abandoned".to_owned(),
            },
            link(9, "01"),
        ];
        let record = standings(&[("01", store::StageStanding::Settled)]);

        assert_eq!(
            base(&chain, &record, "roadmap/rate-limiting"),
            "roadmaps/rate-limiting/01",
        );
    }

    /// The top of the chain is where a running roadmap's declarations are read,
    /// and the whole chain is offered from the top down: a link whose branch git
    /// no longer holds gives way to the one below it rather than to the foot.
    #[test]
    fn a_running_roadmaps_declarations_are_read_at_the_top_of_its_chain() {
        let chain = [link(7, "01"), link(9, "02")];

        assert_eq!(
            declaring(&chain, Some("rate-limiting"), "roadmaps/rate-limiting/01"),
            [
                "roadmaps/rate-limiting/02",
                "roadmaps/rate-limiting/01",
                "rate-limiting",
                "roadmaps/rate-limiting/01",
            ],
        );
    }

    /// A roadmap no stage has joined yet is read off the branch it was planned
    /// on, which is the foot of its chain while that pull request is unmerged —
    /// and the only branch the roadmap is written on at all.
    #[test]
    fn a_roadmap_nothing_has_joined_is_read_off_the_branch_it_was_planned_on() {
        assert_eq!(
            declaring(&[], Some("rate-limiting"), "roadmaps/rate-limiting/01"),
            ["rate-limiting", "roadmaps/rate-limiting/01"],
            "the planning branch first, and the stage that settled behind it",
        );
    }

    /// And one with neither falls back to the branch that settled, which is
    /// today's answer: a roadmap's own first stage settles on the branch that
    /// wrote the roadmap, so the two are one branch.
    #[test]
    fn a_roadmap_with_neither_is_read_off_the_branch_that_settled() {
        assert_eq!(declaring(&[], None, "rate-limiting"), ["rate-limiting"]);
    }

    /// [`strands`] at that same roadmap, as the close of Conversation 9 asks it:
    /// what the record says, which stage of the roadmap 9 is, and which
    /// Conversation the foot of its chain is now.
    fn strands_at(record: &store::StageStandings, stage: Option<&str>, foot: Option<i64>) -> bool {
        strands("rate-limiting", record, 9, stage, foot)
    }

    /// The foot of the chain closed, which is where a look reads the roadmap
    /// and nowhere else: this close is what took that away.
    #[test]
    fn closing_the_foot_a_look_reads_the_roadmap_at_strands_it() {
        let record = standings(&[("01", store::StageStanding::Settled)])
            .with_planner("rate-limiting", store::StageStanding::Settled);

        assert!(strands_at(&record, Some("01"), Some(9)));
    }

    /// And so does closing the last stage in flight under a foot that went
    /// first: the stage never settled, so it was never the foot, and its settle
    /// was the whole of what was left to carry the roadmap on.
    #[test]
    fn closing_a_stage_that_was_in_flight_strands_the_roadmap() {
        let record = standings(&[
            ("01", store::StageStanding::Settled),
            ("02", store::StageStanding::Abandoned),
        ])
        .with_planner("rate-limiting", store::StageStanding::Settled);

        assert!(
            strands_at(&record, Some("02"), Some(7)),
            "stage 02 is the Conversation being closed, and 7 is the foot it left behind",
        );
    }

    /// A stage that settled long ago took nothing with it: a look reads the
    /// roadmap at the foot, and this is not it. Such a roadmap was the press's
    /// before this close as well, so there is nothing here to say.
    #[test]
    fn closing_a_stage_that_settled_long_ago_strands_nothing() {
        let record = standings(&[
            ("01", store::StageStanding::Settled),
            ("02", store::StageStanding::Settled),
        ])
        .with_planner("rate-limiting", store::StageStanding::Settled);

        assert!(!strands_at(&record, Some("01"), Some(7)));
    }

    /// And nothing is said of a roadmap whose own Conversation never wrapped up,
    /// though that Conversation is the foot and closing it is what freed every
    /// root of it: a roadmap the human decided against is not work to offer back
    /// at the moment it was dropped.
    #[test]
    fn closing_a_roadmap_that_never_wrapped_up_strands_nothing() {
        let record = standings(&[]).with_planner("rate-limiting", store::StageStanding::Abandoned);

        assert!(!strands_at(&record, None, Some(9)));
    }
}

//! The roadmaps Verkstead reads: a Conversation's Worktree, drawn as stage-list
//! Events, and a registered Repo's, read at a commit — for the roadmaps nothing
//! is driving, and for what a roadmap being driven has left to start.
//!
//! What a roadmap *says* is not stored, for the reason nothing about a backlog
//! is — see [`crate::tasks`], which is also where the one row that *is* stored
//! is explained. `docs/roadmaps/` is the repository's: written by the roadmap
//! direction's session, and rewritten by every stage that ticks itself off as it
//! finishes. So the Event is a reading of the Worktree as it stands and cannot
//! disagree with the branch it is read off.
//!
//! **Where** each stage of it is — *done*, *in progress*, *waiting to join*,
//! *halted*, *waiting on* a named stage, *waiting for a place* or *to do* — is
//! [`states`], which is what the card's rows and the pane's headings say. The
//! same rule as [`done`] below and one word further: what a scheduler asks is
//! whether a stage is done, so that it knows what may start, and what a human
//! reading the roadmap asks is where each of its stages has got to. So the
//! states that are not done are told apart there and are all one *not done*
//! here.
//!
//! What says a stage is done is **Verkstead's own record where it has a row for
//! that stage, and the checkbox in `ROADMAP.md` where it has none** — see
//! [`done`], which is the whole of that rule, and
//! [ADR-0021](../../../../docs/adr/0021-parallel-stages.md). A stage settled is a
//! stage done however its box reads on the branch being read, because with
//! branches side by side each Worktree holds a `ROADMAP.md` of its own and the
//! boxes stop being one fact; a stage with no row is one worked by hand or by the
//! old tools, and its box is all there is to go on. Nothing looks for a file
//! going away, either way: a stage's brief stays where it is for ever, being the
//! record of what the stage was for. See [`crate::tasks`], which is the same
//! answer a backlog gives and for the same reason — a backlog has no record
//! beside it.
//!
//! *Which* roadmap is the one thing this does differently, and the one thing
//! here that is **stored**. A Worktree has one `.tasks/` and may hold any number
//! of roadmaps — a repository keeps the finished ones, which is what they are
//! for — so which of them a Conversation is a stage of has to come from
//! somewhere. It comes from the record: written once, when the stage starts or
//! when the branch that wrote a roadmap is seen to have written it, and read
//! back by name from then on. See `store::stage_roadmap`, and ADR-0017 for why
//! this one fact is stored when nothing else about a roadmap is: it is
//! Verkstead's own decision rather than the repository's, taken once, on the
//! same grounds `stage_branches` already gives for which branch a stage stacks
//! on. What the roadmap *says* — its boxes, its briefs — is still read off the
//! Worktree and cannot come to disagree with the branch.
//!
//! It used to be asked of git at every wrap-up, and that is the bug this
//! replaces: a branch that had touched two roadmaps was walked in name order,
//! so a stage whose own roadmap ran out carried on into somebody else's effort.
//! Adopting another roadmap is the human's act, from *Continue a roadmap*, and
//! nothing here does it for them.
//!
//! Those same files are what the details pane is built from, one level deeper:
//! the index says what the roadmap is made of, and each `NN-<slug>.md` beside it
//! is the brief that stage is worked from — see [`documents`], which reads them
//! whole rather than counting their boxes.
//!
//! ## The other reading
//!
//! [`abandoned`] and what hangs off it read a **Repo** instead, at a commit,
//! with no Worktree anywhere in it. That is what adoption needs: a roadmap the
//! old tools or a human wrote is committed on the default branch and was touched
//! by no branch Verkstead knows, so the reading above sees nothing of it.
//!
//! What a roadmap being driven starts next is not read here at all: that is the
//! **Stage runner**, a component of the built-in Activities plugin, which reads
//! the index and the declarations through the host itself and asks the host to
//! start each stage — see [`crate::continuing`]. It keeps its own copy of
//! [`ready`]'s rule, in the same words, and the two are kept in step by the
//! same cases, run against each — see that component's tests.
//! The entries, the stage and the branch-naming rule are the same ones; only the
//! way the bytes are fetched differs — `ls-tree` and `show` against the Repo's own
//! git directory rather than files off a checkout.
//!
//! And the record is the same record: what is done there is [`done`] too, one
//! Repo's rows read once and handed to a reading that never asks the database.
//! Which is what stops the two disagreeing — a stage settled on a branch nobody
//! has merged is unticked at the default branch's tip, and what the boxes alone
//! say there is *start stage 01 again*.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use sqlx::SqlitePool;
use verkstead_render::{
    AbandonedRepo, AbandonedRoadmap, AdoptedStage, AdoptionView, RoadmapPane, StageEntry,
    StageListEvent, StageSource, StageState,
};

use crate::checklist;
use crate::declarations;
use crate::github::Credential;
use crate::repos::git;
use crate::{store, worktrees};

/// Where a repository's roadmaps live inside its Worktree, as `/to-roadmap`
/// writes them and `/next-stage` reads them.
pub(crate) const ROADMAPS: &str = "docs/roadmaps";

/// The index of one roadmap, inside its own directory under that.
pub(crate) const INDEX: &str = "ROADMAP.md";

/// What every stage's branch is named under — see [`Stage::branch`], which is
/// the only thing that spells it.
///
/// The roadmaps' own directory name, one level up from where they live, so that
/// a stage branch reads as the roadmap's work at a glance.
pub(crate) const STAGES: &str = "roadmaps";

/// How many stages of **one roadmap** Verkstead runs at once where its stages
/// run side by side and nobody has said how many.
///
/// Three, which is the number
/// [ADR-0021](../../../../docs/adr/0021-parallel-stages.md) settled: enough that
/// a roadmap shaped like a fan gets on with its fan, few enough that the human is
/// never handed more breakdown Sets at once than they can read.
///
/// **It is not what a roadmap runs where nobody has said anything at all.**
/// Running stages side by side is a choice and is off until somebody makes it —
/// ADR-0031, *Stages run side by side only where asked* — so a Verkstead nobody
/// has been to the Scheduling pane of runs every roadmap one stage at a time and
/// never reads this number. See [`RoadmapPlaces`], which is the switch and this
/// number read together, and which is what the readings here are handed.
///
/// **A place is taken by every stage of the roadmap the record has in flight**,
/// whatever that stage is doing — see [`Ready::Stages`], which is where they are
/// counted. A stage blocked on a Question Set and a stage waiting to join the
/// chain are both holding one, which is the human's choice rather than an
/// oversight: what the limit is for is how much of one roadmap is open at once,
/// and work somebody has been asked a question about is open.
///
/// The default rather than the rule: what it is on this machine is
/// `at_once.roadmap_stages` in `config.yaml`, read afresh at every start — see
/// [`crate::settings::AtOnce`], which falls back to this, and
/// [`crate::continuing::begin`], which holds every start the **Stage runner**
/// asks for to it — passing in the roadmap's places, [`RoadmapPlaces`]. Passed
/// in rather than read here so that where a start is permitted stays the one
/// place, and how many are permitted is the caller's to say.
pub(crate) const AT_ONCE: usize = 3;

/// How many Conversations Verkstead runs at once **across the whole server**,
/// whatever roadmap or Process they belong to, where nobody has said otherwise.
///
/// Four, which is the other number
/// [ADR-0021](../../../../docs/adr/0021-parallel-stages.md) settled, and it sits
/// beside [`AT_ONCE`]'s three so that one roadmap cannot take the whole server by
/// default. The two limit different things and both are in force: the roadmap's
/// is about how much of one effort is open at once, and this one is there for the
/// machine — a stage may be a heavy build and a test run, and the hardware is
/// shared by everything the server runs.
///
/// **A place is taken by a Conversation with a session running or a driver
/// registered**, of any kind: a grilling, a Review, a Tinker, another roadmap's
/// stage. Both registers rather than the sessions one alone, because a stage
/// waiting to join the chain has no session at all and a Conversation between two
/// task sessions has none for a moment either — see
/// [`crate::drivers::Drivers::taking`], which is where the two are counted
/// together. A Conversation that is Done, Draft or stopped holds none, a stop
/// being raised as the driver lets go.
///
/// Which leaves the two limits deliberately asymmetric, and it is worth knowing
/// which way: a **halted** stage keeps its place under its own roadmap's limit,
/// the record having it in flight, and takes none here, nothing being run or
/// driven. A server of halted stages goes on starting other roadmaps' stages
/// while each halted stage's own roadmap stands still.
///
/// **It holds back only what Verkstead starts by itself** — a stage started by a
/// settle. A press goes ahead over the limit and is counted from then on, which
/// is why nothing on the adoption's side of this module has heard of the number:
/// see [`startable`], which is what a press is offered and reads [`AT_ONCE`]
/// alone.
///
/// The default rather than the rule, the way [`AT_ONCE`] is: what it is on this
/// machine is `at_once.conversations` in `config.yaml`, read afresh at every
/// start and at every look — see [`crate::settings::AtOnce::conversations`],
/// which falls back to this.
///
/// Passed in rather than read here, for the reason [`AT_ONCE`] is: where a start
/// is permitted stays the one place, and how many are permitted is the caller's
/// to say. What counts the places is the start the **Stage runner** asks for —
/// see [`crate::continuing::begin`] — and the look that spends the ones that come
/// free, [`crate::places`].
pub(crate) const CONVERSATIONS_AT_ONCE: usize = 4;

/// A roadmap's **own** places: whether its stages may run side by side at all,
/// and how many of them where they may.
///
/// Two answers rather than one number, because *one place* and *in sequence* are
/// two different things to be and a stage held back by each of them is waiting
/// for a different reason — ADR-0031, *Stages run side by side only where
/// asked*. A roadmap set to one place is a roadmap somebody put a limit on; a
/// roadmap in sequence is every roadmap on a Verkstead nobody has been to the
/// settings page of, and the sentence it holds a stage back with says so instead
/// of naming a limit nobody set.
///
/// What it is **not** is a second scheduler. The declarations are still the
/// roadmap's own and are read exactly as they always were — a stage is ready when
/// every stage it stands on has settled — and this says only how many of the
/// ready ones may be under way together. So the roadmap file keeps the true
/// dependency record whichever way the switch is set, and flipping it back fans
/// a roadmap out again from the next start, in-flight roadmaps included.
///
/// Handed in as a value for the reason the server's places are: where a start is
/// permitted stays the one place, and how many are permitted is the caller's to
/// say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RoadmapPlaces {
    /// **One stage at a time**, whatever number is stored beside the switch: the
    /// roadmap's branches then form one chain, every stage cut from the top of
    /// it, and every join rebase moves nothing. Where nobody has said otherwise.
    InSequence,

    /// **Side by side**, with as many places as Settings holds — [`AT_ONCE`]
    /// where nobody has said a number either.
    SideBySide(usize),
}

impl RoadmapPlaces {
    /// What Settings says, the switch and the number read together.
    ///
    /// The switch is what decides which of the two this is; the number is only
    /// ever read where it is on, so a stored limit keeps its value and its
    /// meaning for when somebody ticks the box again.
    ///
    /// Read at the point of use rather than held, the way both numbers in that
    /// section are: a tick flipped from a phone decides what the next start does,
    /// and nothing already running is stopped by it.
    pub(crate) fn now(at_once: &crate::settings::AtOnce) -> RoadmapPlaces {
        if at_once.stages_side_by_side() {
            RoadmapPlaces::SideBySide(at_once.roadmap_stages())
        } else {
            RoadmapPlaces::InSequence
        }
    }

    /// How many stages of the roadmap may be under way together: one in
    /// sequence, and the stored limit side by side.
    ///
    /// What the two have in common, and all that the counting needs — which is
    /// why a stage held back still reads *waiting for a place* either way. What
    /// they do not have in common is what to tell it, and that is read off the
    /// two arms themselves rather than off this number.
    pub(crate) fn places(self) -> usize {
        match self {
            RoadmapPlaces::InSequence => 1,
            RoadmapPlaces::SideBySide(at_once) => at_once,
        }
    }
}

/// How many places there are for a stage to run in, at the moment a page is
/// drawn — which is the other half of what says a ready stage is **waiting for a
/// place** rather than merely not started.
///
/// The two limits the scheduler starts stages under and nothing else: [`AT_ONCE`]
/// for one roadmap's own, [`CONVERSATIONS_AT_ONCE`] for the whole server's, and
/// how many of the server's are taken this moment. What each of them counts, and
/// what it is for, is written down at those two.
///
/// **Read at the moment the page is drawn rather than stored**, exactly as the
/// look that spends freed places reads them — see [`crate::places::look`]. Both
/// limits come off Settings as they stand, so a machine that has raised one shows
/// fewer stages waiting at the next draw and nothing else changes; the count off
/// the registers is a fact about this process, so a server that has just come
/// back has every place free until its resume takes its runs back up.
///
/// Handed in as a value for the reason the record and the joins register are: a
/// card that counted the places for itself could disagree with the pane beside
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Places {
    /// How many stages of **one roadmap** run at once, and whether side by side
    /// at all — see [`RoadmapPlaces`].
    roadmap: RoadmapPlaces,

    /// How many Conversations the **whole server** runs at once.
    server: usize,

    /// And how many of the server's are taken, by Conversations of every kind.
    taken: usize,
}

impl Places {
    /// Both limits off Settings and the count off the two registers, as they
    /// stand.
    pub(crate) fn now(state: &crate::AppState) -> Places {
        let config = state.settings.config();
        let at_once = config.at_once();

        Places {
            roadmap: RoadmapPlaces::now(at_once),
            server: at_once.conversations(),
            taken: state.drivers.taking(&state.sessions.working()).len(),
        }
    }

    /// How many places the server has **left over**, which is what a stage of any
    /// roadmap would take one of.
    ///
    /// Saturating for the reason the roadmap's own subtraction is: the registers
    /// can hold more than a limit allows — it was lowered in Settings, or a press
    /// went ahead over it — and a full server has none free rather than fewer than
    /// none.
    fn free(self) -> usize {
        self.server.saturating_sub(self.taken)
    }
}

/// The stage lists a Conversation's Timeline draws: the roadmaps its branch has
/// written to, where there are any.
///
/// Empty where a Conversation has no Worktree, where its branch has touched no
/// roadmap, or where what it touched is not a roadmap this can read. All three
/// are the same thing to draw: no card, in either of the two places one goes.
///
/// One reading behind both of them, for the reason [`crate::tasks::showing`] is
/// one reading: the pinned block and the row on the record where the roadmap
/// landed draw the same cards.
///
/// `record` is what Verkstead's own record says about this Repo's stages, which is
/// where each stage's state comes from — see [`states`]. Read by the handler above
/// this, which holds the pool, and handed in as a value, so that this stays a
/// reading: the card and the pane are one Conversation's two views of one
/// roadmap, and a card that asked the database for itself could disagree with the
/// pane beside it.
///
/// `held` is the other half of that, and the register rather than the record:
/// which Conversations are stages this server is holding before their finish — see
/// [`crate::joins`]. Read by the same handler at the same moment, for the reason
/// the sidebar's own label is read there: the hold is a task of this process, and
/// the label and the card's word are the one register read the one way.
///
/// `places` is the third of them, and the one that is neither the record nor a
/// register: how many places a stage of this roadmap would have to run in — see
/// [`Places`], which is both limits and the count, read at this same moment for
/// the same reason.
///
/// Blocking work, so it happens off the runtime's threads — this is a git read
/// and a file read per Conversation the human opens.
pub(crate) async fn showing(
    worktree: Option<PathBuf>,
    base: Option<String>,
    record: store::StageStandings,
    held: HashSet<i64>,
    places: Places,
) -> Vec<StageListEvent> {
    let (Some(worktree), Some(base)) = (worktree, base) else {
        return Vec::new();
    };

    match tokio::task::spawn_blocking(move || roadmaps(&worktree, &base, &record, &held, places))
        .await
    {
        Ok(pinned) => pinned,
        Err(error) => {
            tracing::error!(error = ?error, "reading a Worktree's roadmaps failed");
            Vec::new()
        }
    }
}

/// The roadmaps this branch has written to, in the order their directories are
/// named.
///
/// Ordinarily one, which is what a Conversation is: a roadmap Conversation
/// writes one and a stage of it ticks one. More than one is nothing to refuse —
/// a branch that touched two roadmaps has two worth showing — and sorted rather
/// than taken as the filesystem hands them over, so a page that drew them twice
/// cannot draw them in two orders.
fn roadmaps(
    worktree: &Path,
    base: &str,
    record: &store::StageStandings,
    held: &HashSet<i64>,
    places: Places,
) -> Vec<StageListEvent> {
    touched(worktree, base)
        .iter()
        .filter_map(|name| roadmap(&worktree.join(ROADMAPS).join(name), record, held, places))
        .collect()
}

/// Which roadmaps this branch has written to since `base`, by directory name.
///
/// Two questions, because git answers them separately and a roadmap is often
/// both: what has changed against the base commit — committed or not, since the
/// comparison is with the working tree — and what is there that git is not
/// tracking yet. A roadmap the session has written but not committed is in the
/// second until the commit lands, and in the first afterwards.
///
/// A repository that will not answer says none, which is the right way round:
/// what this decides is whether to draw something, and a git that was briefly
/// busy is no reason to draw a roadmap nobody asked for.
pub(crate) fn touched(worktree: &Path, base: &str) -> BTreeSet<String> {
    // `--` rather than `--end-of-options`: what follows is a pathspec, which is
    // git's own name for a path, and the base is a commit Verkstead resolved
    // itself rather than anything a human typed here.
    let changed = git(worktree, &["diff", "--name-only", base, "--", ROADMAPS]);

    let untracked = git(
        worktree,
        &["ls-files", "--others", "--exclude-standard", "--", ROADMAPS],
    );

    [changed, untracked]
        .into_iter()
        .flatten()
        .flat_map(|said| {
            said.lines()
                .filter_map(named)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Which roadmaps this branch *created* since `base`, by directory name.
///
/// [`touched`] asked the narrower way, and the difference is the whole of what
/// it is for: writing a roadmap is choosing it, and amending one somebody else
/// planned is not. A stage session that retires a deferral in another effort's
/// brief has touched that roadmap and created none.
///
/// Created means new against the base commit, judged by the index: the
/// `ROADMAP.md` is untracked, or git says it was added. A roadmap whose
/// directory was there already is not created however much of it this branch
/// rewrote — the index is what says a roadmap exists, so the index appearing is
/// what says one was written here.
///
/// A repository that will not answer says none, which is the right way round
/// for [`touched`]'s reason and one more: what this decides is whether a
/// Conversation gets a roadmap recorded against it, and a git that was briefly
/// busy is no reason to record the wrong one.
pub(crate) fn created(worktree: &Path, base: &str) -> BTreeSet<String> {
    let added = git(
        worktree,
        &[
            "diff",
            "--name-only",
            "--diff-filter=A",
            base,
            "--",
            ROADMAPS,
        ],
    );

    let untracked = git(
        worktree,
        &["ls-files", "--others", "--exclude-standard", "--", ROADMAPS],
    );

    [added, untracked]
        .into_iter()
        .flatten()
        .flat_map(|said| {
            said.lines()
                .filter_map(indexed)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Where a repository records how work of its own goes for review — the file
/// the finish sequence is read out of, and the stacking mechanism with it.
pub(crate) const GIT_WORKFLOW: &str = "docs/agents/git-workflow.md";

/// The section that file keeps its review process under.
const REVIEW_PROCESS: &str = "## Review process";

/// And the block inside it that says how a stage stacks on the stage before it.
const STACKING: &str = "### Stacking roadmap stages";

/// The same question asked of a Repo at a commit, with no Worktree anywhere in
/// it — [`abandoned`]'s way of reading, for [`abandoned`]'s reason.
///
/// What adoption needs. A stage adopted off an unmerged predecessor stacks on
/// it exactly as an unattended one does, and the file that says whether this
/// repository stacks at all is a file in the repository — read here at the
/// commit the stage branches from, which is the commit whose contents the stage
/// will be working against.
pub(crate) fn stacks_at(repo: &Path, commit: &str) -> bool {
    at(repo, commit, GIT_WORKFLOW).is_some_and(|workflow| stacking(&workflow))
}

/// Whether a `git-workflow.md`'s text records a stacking mechanism.
///
/// The bytes are the caller's to fetch — off a checkout or out of a git
/// directory — and what counts as recording one is the same either way.
fn stacking(workflow: &str) -> bool {
    workflow
        .lines()
        .map(str::trim_end)
        .skip_while(|line| *line != REVIEW_PROCESS)
        .skip(1)
        // As far as the section goes: the next `## ` heading is another section,
        // and what it holds is not the review process.
        .take_while(|line| !line.starts_with("## "))
        .any(|line| line == STACKING)
}

/// One stage of a roadmap, as the Conversation that runs it is started from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stage {
    /// The roadmap's directory name under `docs/roadmaps/` — `mvp`.
    pub(crate) roadmap: String,

    /// The stage's number as the roadmap writes it — `05`. Zero-padding is the
    /// roadmap's own.
    pub(crate) label: String,

    /// What the stage is called.
    pub(crate) title: String,

    /// Where its brief is, relative to the Worktree — for saying which document
    /// the work came from.
    pub(crate) brief_path: String,

    /// And the brief itself, which is what the stage's Conversation starts from.
    pub(crate) brief: String,

    /// The platform its line declares — `on windows` — which is where the stage
    /// is placed as it starts (ADR-0029, *Placing declared work*), or `None`
    /// where it declares none — and on every stage of a roadmap that declares
    /// nothing, whatever its prose says: see [`declared_platforms`]. Read in the
    /// same reading as the rest of it, off the top of the chain, and never
    /// kept: the stage is placed once.
    pub(crate) platform: Option<crate::platform::Platform>,
}

impl Stage {
    /// What to call the branch this stage is worked on: [`STAGES`], then the
    /// roadmap it belongs to, then its brief's name as the brief is named —
    /// `docs/roadmaps/mvp/04-wrap-up.md` becomes `roadmaps/mvp/04-wrap-up`.
    ///
    /// Under the roadmap's own name rather than the bare slug, because the bare
    /// slug is a name the repository may already be using for something that has
    /// nothing to do with any roadmap. A stage whose branch name is taken is one
    /// Verkstead will not start — and that refusal happens at the end of an
    /// unattended run, where a roadmap that stops advancing is a roadmap nobody
    /// is told about until they come and look. Qualified this way the only thing
    /// it can collide with is another attempt at the same stage of the same
    /// roadmap, which is exactly the collision the refusal is for.
    ///
    /// And under [`STAGES`] rather than straight under the roadmap — which is
    /// what [`former_branch`](Self::former_branch) still is — because git keeps
    /// a branch as a file under `refs/heads/`. `refs/heads/mvp` being a file is
    /// `refs/heads/mvp/` never being a directory, so a roadmap whose own
    /// Conversation branch is named for the roadmap, which is what a roadmap
    /// Conversation is usually called, blocks every stage that roadmap plans —
    /// and closing the Conversation keeps the branch, so it blocks them for
    /// good. A fixed component in front puts the whole scheme out from under
    /// every name a roadmap can have. See [`in_the_way`], which is what says so
    /// where even that is standing on something.
    ///
    /// The number kept in front of the slug for the same reason it is in the
    /// brief's name: it is what puts the stages of one roadmap in their order,
    /// wherever they are listed — and `git branch` lists them together, the
    /// roadmap being a path component of each.
    ///
    /// The brief's name rather than the title, because it is already a slug
    /// somebody chose and it is what the roadmap's own annotation will name.
    /// A brief with nothing usable in its name falls back to the number alone,
    /// which is the one thing every entry has.
    pub(crate) fn branch(&self) -> String {
        format!("{STAGES}/{}/{}", self.roadmap, self.named())
    }

    /// What this same stage was called before [`STAGES`] went in front of it.
    ///
    /// Asked wherever a stage is looked at for having been started already, and
    /// asked for good rather than for a while. A stage started under the former
    /// scheme is on a branch of that shape for as long as the branch is there,
    /// and the commit ticking its box rides on that branch until its pull
    /// request merges — so the branch is the only thing saying the stage is
    /// under way, and a reading that did not ask would offer the stage a second
    /// time. One ref lookup, and it never lies.
    pub(crate) fn former_branch(&self) -> String {
        format!("{}/{}", self.roadmap, self.named())
    }

    /// The part both shapes share: the stage's number, and its brief's slug
    /// where the brief's name has one to give.
    fn named(&self) -> String {
        let stem = self
            .brief_path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .trim_end_matches(".md");

        let slug = stem
            .strip_prefix(&self.label)
            .unwrap_or(stem)
            .trim_start_matches(['-', '_']);

        match slug.is_empty() {
            true => self.label.clone(),
            false => format!("{}-{slug}", self.label),
        }
    }
}

/// The branch of `repo` standing where a component of `branch`'s own path would
/// go, where there is one.
///
/// Git keeps a branch as a file under `refs/heads/`, so a branch whose name is a
/// prefix of another's path is a file where that other one needs a directory:
/// `roadmaps` and `roadmaps/mvp/01-packaging` cannot both exist, and git refuses
/// to make the second while the first is there. What it refuses with goes to the
/// server log, and what the human is left with is a stage that did not start.
///
/// So every proper prefix is asked about before the branch is cut — `roadmaps`
/// and `roadmaps/mvp`, for `roadmaps/mvp/01-packaging` — and the one that is
/// there is named in the refusal. Rare, now that [`STAGES`] is in front of every
/// stage: it takes somebody having a branch called `roadmaps`, or one named for
/// a roadmap underneath it. But the moment it happens the roadmap stalls, and a
/// stall nobody is told the reason for is one nobody fixes.
///
/// [`worktrees::branch_at`] rather than [`worktrees::branch_exists`], because a
/// read git would not make is answered as *there is something there*: what this
/// stands in front of is making a branch and letting an agent loose on it.
///
/// And rather than [`worktrees::branch_taken`], which is the wrong question by
/// one word. That one is *is this name free*, and a name with `roadmaps/mvp/01`
/// under it is not free — which is right where it is asked and wrong here, a
/// roadmap with a stage branch already cut being what every working roadmap
/// looks like. What is in the way is a branch *at* the prefix, and nothing else.
pub(crate) fn in_the_way(repo: &Path, branch: &str) -> Option<String> {
    branch
        .match_indices('/')
        .map(|(end, _)| &branch[..end])
        .find(|prefix| worktrees::branch_at(repo, prefix))
        .map(str::to_owned)
}

/// What a stage ready and **held by its own roadmap's limit** says, when the
/// host refuses the **Stage runner**'s start of it as *no place* — see
/// [`crate::continuing::begin`].
pub(crate) fn waiting_on_its_roadmap(
    roadmap: &str,
    label: &str,
    title: &str,
    roadmap_places: RoadmapPlaces,
) -> String {
    // And which of the two the roadmap is running says which sentence it gets.
    // A roadmap in sequence is not a roadmap whose one place is taken: nobody
    // set a limit of one, so naming one would send the human to a settings
    // field to raise a number that is not what is holding the stage.
    //
    // *A stage of it is already under way*, naming neither which stage holds
    // the place nor a single settle that frees it, because in sequence neither
    // is reliably one thing. A roadmap can be over its one place — the tick
    // turned off while three of its stages were running, which is a flip
    // ADR-0031 allows at any moment — and then the stage that waited is not
    // freed by the next settle but by the last of them. Nor is the stage
    // holding the place always the one above it in the list: a line may declare
    // a lower-numbered stage onto a higher-numbered one, `after 03` on stage
    // 02, so *the stage ahead* would be pointing the human at the wrong row.
    match roadmap_places {
        RoadmapPlaces::InSequence => format!(
            "Stage {label} of the `{roadmap}` roadmap, *{title}*, is ready and waiting for a \
             place. This roadmap runs its stages in sequence, and a stage of it is already \
             under way. It starts when the stages under way have settled.",
        ),
        RoadmapPlaces::SideBySide(at_once) => format!(
            "Stage {label} of the `{roadmap}` roadmap, *{title}*, is ready and waiting for a \
             place. This roadmap runs {} at a time, and its places are taken. It starts when \
             one of them settles.",
            how_many_places(at_once),
        ),
    }
}

/// And one **held by the server's**.
pub(crate) fn waiting_on_the_server(roadmap: &str, label: &str, title: &str) -> String {
    format!(
        "Stage {label} of the `{roadmap}` roadmap, *{title}*, is ready and waiting for a place on \
         the server. The conversations Verkstead is running have taken them all, whatever \
         roadmap or process they belong to. It starts when one of them comes free."
    )
}

/// How many places a roadmap has, said in a sentence.
///
/// The number is a setting now — see [`crate::settings::AtOnce`] — so *at most 1
/// stages* is a thing a Timeline can be asked to say, and a roadmap somebody set
/// to one is the roadmap most likely to be waiting for a place at all.
fn how_many_places(at_once: usize) -> String {
    match at_once {
        1 => "one stage".to_owned(),
        many => format!("at most {many} stages"),
    }
}

/// What one roadmap may start now: the stages that are ready, or which of the
/// ways it has none.
///
/// Three answers beside the stages, and the third of them is the one that used to
/// be missing — see [`Ready::InFlight`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ready<'a> {
    /// The stages that may start now, lowest number first, beside the count of
    /// places the roadmap has already given away.
    ///
    /// Split into the lowest and the rest because the answer is never *no
    /// stages* — that is one of the three below — and because the adoption's
    /// reading still takes the lowest and leaves the rest where they are.
    Stages {
        /// The lowest-numbered of them.
        lowest: checklist::Entry<'a>,

        /// And the rest behind it, in the roadmap's own order.
        rest: Vec<checklist::Entry<'a>>,

        /// How many stages of this roadmap the record has **in flight**, each of
        /// them holding one of its places — see [`AT_ONCE`], which is how many
        /// there are where Settings has not said.
        ///
        /// Counted here rather than by the caller because this is where the
        /// record and the boxes have already been read against each other: a
        /// stage settled is not in flight whatever its row says, and a stage
        /// whose box is ticked on the branch being read may still be somebody's.
        in_flight: usize,
    },

    /// Every stage of it is done: the roadmap finished.
    Complete,

    /// Nothing may start and the roadmap has not finished. What is left of it is
    /// in flight, or stands on something that is.
    ///
    /// **A third answer rather than the roadmap complete**, which is what it used
    /// to be folded into. A roadmap whose only unfinished stages are stages
    /// somebody is on has nothing to start *now* and will have something to start
    /// the moment one of them settles, and the two readings say so in their own
    /// words.
    ///
    /// Nothing ready and something left over is always this: the stages that are
    /// left either are in flight or stand on one that is not done, and walking
    /// down what is not done through a graph with no cycle in it — a cycle being
    /// refused — reaches a stage whose every dependency is done. That stage would
    /// be ready were somebody not on it.
    InFlight,

    /// The roadmap declares badly, so nothing of it may start anywhere — with the
    /// fault in the words [`declarations::judge`] refuses it in.
    ///
    /// Refused rather than repaired, and never run in order instead: falling back
    /// to running in order runs a roadmap in a way nobody wrote down.
    Misdeclared(String),
}

/// Which stages of `roadmap` may **start now**, lowest number first.
///
/// The adoption's reading, which answers the roadmap notice, the compose page and
/// the press, and the card's — and the rule the **Stage runner** keeps its own
/// copy of, for the starts it asks for when a stage settles. Three things go into it and all three were already there: what
/// each stage's line declares it stands on, Verkstead's own record of what each
/// stage of this roadmap has got to, and the boxes the roadmap keeps.
///
/// A stage is **ready** when every stage it stands on has **settled** and it is
/// itself neither done nor in flight. Settled is [`done`]'s question, which is the
/// rule that joins the record to the boxes — and settled rather than merged: a
/// stage whose pull request is open and whose wrap-up reached Done is a stage the
/// ones above it stand on, which is the whole of how a roadmap runs.
///
/// **A stage that stands on no other stage stands on the roadmap's own
/// Conversation**, wherever the record has one: it is not ready until that
/// Conversation's wrap-up has settled, so nothing of a roadmap starts unasked
/// before the roadmap itself has been reviewed — see [`held_on_the_roadmap`].
/// Here rather than in the look alone, so that the look, the settle, the card and
/// the pane cannot disagree about whether a first stage is ready. A press is the
/// one start not held on it, and reads [`ready_when_asked`].
///
/// **An undeclared roadmap is read as each stage standing on the one before it**,
/// as the roadmap lists them. That is what *in order* means to the scheduler, and
/// it is what keeps this one reading rather than two: every roadmap written before
/// any of this runs exactly as it did, and a stage in flight now holds up what
/// stands on it rather than being stepped over.
///
/// **Nothing ready does not mean the roadmap is complete** — see
/// [`Ready::InFlight`], which is that third answer.
///
/// `branch` is the Conversation whose settling brought the reading about, and it
/// is empty where none did: the adoption reads a roadmap that belongs to nobody
/// yet. A stage the roadmap's annotation says is on that branch counts as
/// settled, and that is the fallback in front of all of it — the Conversation
/// whose settling brought the reading about has a row of its own saying so, but
/// every stage started between ADR-0017 landing and the label being written down
/// has a row holding a roadmap and no label, and for one of those the annotation
/// naming its branch is the only thing that keeps it from being offered its own
/// stage back.
///
/// A reading: the record comes in as a value and nothing here asks the database or
/// git. Which is what lets one function answer for a Worktree as it stands and for
/// a Repo at a commit alike — the bytes are the caller's to fetch.
pub(crate) fn ready<'a>(
    roadmap: &str,
    list: &'a str,
    record: &store::StageStandings,
    branch: &str,
) -> Ready<'a> {
    readiness(
        roadmap,
        list,
        record,
        branch,
        held_on_the_roadmap(roadmap, record),
    )
}

/// [`ready`] for a start somebody **asked for**: the same rule, without the hold
/// on the roadmap's own Conversation.
///
/// That hold is there for the starts nobody asked for — a settle's, a look's —
/// and a press is the one start that is not held back: a human at the workbench
/// pressing *Continue a roadmap* while the roadmap is still being reviewed has
/// decided not to wait for the review. So [`startable`] reads this, and the
/// notice and the page it draws offer what the press would start.
pub(crate) fn ready_when_asked<'a>(
    roadmap: &str,
    list: &'a str,
    record: &store::StageStandings,
    branch: &str,
) -> Ready<'a> {
    readiness(roadmap, list, record, branch, false)
}

/// The whole of [`ready`]'s rule, with whether a root is `held` on the roadmap's
/// own Conversation decided by the caller — see [`ready_when_asked`].
fn readiness<'a>(
    roadmap: &str,
    list: &'a str,
    record: &store::StageStandings,
    branch: &str,
    held: bool,
) -> Ready<'a> {
    let entries: Vec<checklist::Entry<'a>> = list.lines().filter_map(checklist::entry).collect();

    let stands_on = match standing_on(roadmap, list, &entries) {
        Ok(stands_on) => stands_on,
        Err(why) => return Ready::Misdeclared(why),
    };

    // And what the record and the boxes say about each of them, once each: whether
    // it is done, and whether somebody is on it. The annotation comes first, so a
    // stage the record holds no label for is the settling Conversation's own rather
    // than a stage nothing stands on.
    let settled: Vec<bool> = entries
        .iter()
        .map(|entry| ours(entry.after, branch) || done(entry, record.of(roadmap, entry.label)))
        .collect();

    let on_it: Vec<bool> = entries
        .iter()
        .zip(&settled)
        .map(|(entry, settled)| {
            !settled && record.of(roadmap, entry.label) == Some(store::StageStanding::InFlight)
        })
        .collect();

    let mut ready: Vec<checklist::Entry<'a>> = entries
        .iter()
        .enumerate()
        .filter(|(at, _)| !settled[*at] && !on_it[*at])
        .filter(|(at, _)| stands_on[*at].iter().all(|stood| settled[*stood]))
        // And a root stands on the roadmap's own Conversation, which may not
        // have settled yet — see [`held_on_the_roadmap`].
        .filter(|(at, _)| !(held && stands_on[*at].is_empty()))
        .map(|(_, entry)| *entry)
        .collect();

    // The roadmap's order is still the roadmap's own, and lowest first is what
    // decides which of them start where there are more than places for. A stable
    // sort, so a roadmap that numbers two lines alike keeps them as it wrote them.
    ready.sort_by_key(|entry| entry.number);

    // And what the roadmap has already given away, which is the other half of
    // what the scheduler needs: a place per stage somebody is on, whatever that
    // stage is doing. See [`AT_ONCE`], where the rest of that rule is.
    let in_flight = on_it.iter().filter(|on_it| **on_it).count();

    let mut ready = ready.into_iter();

    match ready.next() {
        Some(lowest) => Ready::Stages {
            lowest,
            rest: ready.collect(),
            in_flight,
        },
        None => match settled.iter().all(|settled| *settled) {
            true => Ready::Complete,
            false => Ready::InFlight,
        },
    }
}

/// What each stage of a roadmap **stands on**, by where in `entries` that stage
/// is — or the fault a roadmap that declares badly is refused in.
///
/// The labels are the roadmap's and the indices are ours: a declaration names
/// stages of its own roadmap, which the judging has already checked, so every
/// label here is one of these entries. An undeclared roadmap is each stage
/// standing on the one before it — see [`ready`], where that reading of silence
/// is written down.
///
/// An empty list is a **root**: a stage that stands on no other stage, and so on
/// the roadmap's own Conversation — see [`held_on_the_roadmap`].
fn standing_on(
    roadmap: &str,
    list: &str,
    entries: &[checklist::Entry<'_>],
) -> Result<Vec<Vec<usize>>, String> {
    Ok(match declarations::judge(roadmap, list) {
        declarations::Judgement::Refused(why) => return Err(why),

        // Each stage standing on the one before it, which is what *in order* means
        // — and the first stage of one standing on nothing at all.
        declarations::Judgement::Undeclared => (0..entries.len())
            .map(|at| match at.checked_sub(1) {
                Some(before) => vec![before],
                None => Vec::new(),
            })
            .collect(),

        declarations::Judgement::Declared(declared) => entries
            .iter()
            .map(|entry| {
                declared
                    .iter()
                    .find(|one| one.label == entry.label)
                    .map(|one| {
                        one.stands_on
                            .iter()
                            .filter_map(|label| entries.iter().position(|one| one.label == *label))
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .collect(),
    })
}

/// Whether a root of `roadmap` — a stage standing on no other stage — is held
/// because **the roadmap's own Conversation** has not settled.
///
/// A root stands on that Conversation's wrap-up: its pull request opened, the
/// review session run and acted on, the checks green. Until then nothing of the
/// roadmap starts, however many looks run — a roadmap is reviewed before any of
/// its stages is built on it. Settled is the same reading a stage gets, so a
/// roadmap Conversation steered to Done by hand is settled too, and the next look
/// starts its stages.
///
/// Held on **in flight** alone. A roadmap with no such Conversation on the
/// record — one adopted stage by stage — holds nothing, exactly as before; and
/// one whose Conversation was closed before it ever wrapped up holds nothing here
/// either, because nothing *starts* a closed Conversation's roadmap unasked — the
/// look's reading needs the foot's Worktree — so the press is already the only
/// way in, and a pane saying its roots wait on a review would be waiting on one
/// that is never coming.
///
/// No reading here looks at a closed Conversation's roadmap to say what the
/// close stranded — main says that sentence at the close and this architecture
/// has nowhere to say it. Were one added, it would have to say nothing of a
/// roadmap whose own Conversation never wrapped up: the roots it would name
/// read as ready only because the hold here has gone, and the human closing a
/// roadmap they decided against is not asking for it back.
///
/// And held for the starts nobody asked for alone: a press reads
/// [`ready_when_asked`], which holds nothing here.
fn held_on_the_roadmap(roadmap: &str, record: &store::StageStandings) -> bool {
    record.planner(roadmap) == Some(store::StageStanding::InFlight)
}

/// Whether one stage of a roadmap is **done**: the rule that joins Verkstead's
/// record to the boxes the repository keeps.
///
/// **The record decides where it says something about the stage, and the box
/// decides where it does not** — see
/// [ADR-0021](../../../../docs/adr/0021-parallel-stages.md), which is where that
/// was settled, and `store::stage_standings`, which is where the record is read.
///
/// One rule in one function, spent by [`ready`] on every stage of a roadmap: what
/// is done is what the stages above it stand on, and what is not done is what may
/// yet start. A stage standing on no other stage stands on the roadmap's own
/// Conversation instead, whose standing is read the same way and is
/// [`held_on_the_roadmap`]'s to ask. Every reading of a roadmap goes through that one reading — the
/// card's, off a Worktree as it stands, and the adoption's, off a Repo at a
/// commit, with the **Stage runner** keeping a copy of the rule — because a stage that is done to one of them and open to the other is a
/// notice offering work somebody has finished, or a roadmap that stops advancing.
///
/// - **Settled** is done, whatever the box on the branch being read says. This is
///   the whole point of the record: with stages worked side by side each Worktree
///   holds a `ROADMAP.md` of its own, so the boxes stop being one fact — the stage
///   that settled ticked its own box in its own finish commit, on its own branch,
///   and the branch being read here may well never have seen it.
/// - **In flight** is not done. Newly load-bearing, and load-bearing in the other
///   direction from the box: a stage ticks its own box at its finish, before its
///   pull request has even opened, so a ticked box already means *its tasks are
///   done* rather than *it settled*.
/// - **Abandoned**, and **no row at all**, leave the box to speak. Nothing starts
///   an abandoned stage again on the strength of the record: what it left behind
///   is a branch, and a branch by the stage's name is what refuses it wherever a
///   stage is started from. A stage with no row is one worked by hand or by the
///   old tools, and its box is all there is to go on.
fn done(entry: &checklist::Entry<'_>, standing: Option<store::StageStanding>) -> bool {
    match standing {
        Some(store::StageStanding::Settled) => true,
        Some(store::StageStanding::InFlight) => false,
        Some(store::StageStanding::Abandoned) | None => entry.checked,
    }
}

/// **Where** every stage of a roadmap is, in the order `list` has them — which is
/// what the card's rows, the pane's headings and the pane's contents lines say.
///
/// [`done`] widened from a box into a word, and the same rule under it: the record
/// decides wherever it says anything about the stage, and the box decides wherever
/// it does not. What the two readings are *for* is what parts them — the
/// schedulers ask whether a stage is done, so that they know what may start, and
/// a human reading the roadmap asks where each of its stages has got to. So the
/// states that are not done are told apart here and are all one *not done* there.
///
/// - **Settled** is [`StageState::Done`], whatever the box on the branch being
///   drawn says, for [`done`]'s reason: each branch carries a `ROADMAP.md` of its
///   own and the boxes stop being one fact, while the record is one.
/// - **In flight** is [`StageState::InProgress`], unless the Conversation has
///   stopped — which is [`StageState::Halted`], along with **abandoned**. One word
///   for the two, because what a reader does about either is go and look at that
///   Conversation; and where it parts company with [`done`], which leaves an
///   abandoned stage's box to speak. Nothing is *started* on the strength of this
///   reading, so nothing here has to be careful the way that one does: what the
///   box says about a stage somebody walked away from is worth less to a reader
///   than the walking away.
/// - **In flight and held** before its finish is
///   [`StageState::WaitingToJoin`]: every task of it is done and the join waits on
///   the chain below it settling — see [`crate::joins`]. It beats *in progress*,
///   the hold being the more particular thing to say about a stage the record has
///   in flight, and loses to *halted*, a stopped Conversation being held by
///   nothing.
/// - **No row at all** leaves the box to speak. A ticked box is
///   [`StageState::Done`]; an unticked one is [`StageState::WaitingOn`] the
///   stages its own line stands on that have not settled, or — where there are
///   none of those and there is nowhere to run it —
///   [`StageState::WaitingForAPlace`], or [`StageState::ToDo`] where neither is
///   true. A stage standing on no other stage, while the roadmap's own
///   Conversation has not settled, is [`StageState::WaitingOnTheRoadmap`] — any
///   roadmap's, declaring or not, because that hold is the scheduler's rule
///   rather than a declaration — see [`held_on_the_roadmap`]. The two waits cannot both be a stage's: what is ready waits on no
///   stage, and what waits on a stage is not ready. See [`waiting_for_a_place`].
///
/// **The whole list rather than a stage at a time**, which is the one thing this
/// does that [`done`] does not have to: what a stage is waiting on is a fact about
/// its neighbours, so the declarations and each stage's settling are read once
/// over the file and the answers come back in its own order.
///
/// **Only a declaring roadmap waits on anything.** A roadmap that declares on no
/// line is scheduled as each stage standing on the one before it — see [`ready`],
/// where that reading of silence lives — but the silence is the scheduler's
/// reading rather than something the roadmap says, and *waiting on 03* about a
/// line that declares nothing would be this putting a declaration in the human's
/// mouth. So an undeclared roadmap's unstarted stages read [`StageState::ToDo`],
/// exactly as they always have.
///
/// A roadmap that declares **badly** says what its lines say all the same, the way
/// the pane draws them: nothing of it will start until the human fixes it, and the
/// lines are what they have to go and look at. Which is why the file is asked
/// whether it declares rather than what it declared — see [`declarations::judge`],
/// which answers the second question for a good roadmap only.
///
/// `held` is the joins register as it stands at the moment the page is drawn —
/// which Conversations are stages this server is holding — and it is asked by the
/// Conversation the record names for the label, that being the one thing joining a
/// register keyed by Conversation to a roadmap that keeps labels. Read here rather
/// than stored, for the reason the sidebar's own label is: the hold is a task of
/// this process, so a server that has just come back is holding nothing and such a
/// stage reads *in progress* again until the resume finds it held a second time.
/// The label and this word being the one register read the one way is the point of
/// it — a stage cannot read one thing on its own row and another on the roadmap's
/// card.
///
/// `places` is how many places a stage of this roadmap would have to run in, and
/// is read at that same moment for the same reason — see [`Places`], and
/// [`waiting_for_a_place`], which is what it decides.
fn states(
    roadmap: &str,
    list: &str,
    record: &store::StageStandings,
    held: &HashSet<i64>,
    places: Places,
) -> Vec<StageState> {
    let entries: Vec<checklist::Entry<'_>> = list.lines().filter_map(checklist::entry).collect();

    // Whether this roadmap declares at all, which is a fact about the whole file
    // rather than about a line — see [`opened`], which asks it the same way for
    // the same reason.
    let declaring = !matches!(
        declarations::judge(roadmap, list),
        declarations::Judgement::Undeclared
    );

    // And whether each of them has settled, once each: the same question [`ready`]
    // asks of every stage before it decides what may start, and the answer *that*
    // reading stands what is above a stage on.
    let settled: Vec<bool> = entries
        .iter()
        .map(|entry| done(entry, record.of(roadmap, entry.label)))
        .collect();

    // And which of the stages that could start have nowhere to run, which is the
    // scheduler's own reading of the same file against the places there are.
    let placeless = waiting_for_a_place(roadmap, list, record, places);

    // And which stand on no other stage while the roadmap's own Conversation has
    // not settled — [`ready`]'s hold, asked the same way. A roadmap that declares
    // badly holds nothing here: nothing of it starts whatever this says.
    let reviewing = held_on_the_roadmap(roadmap, record);
    let roots: Vec<bool> = match standing_on(roadmap, list, &entries) {
        Ok(stands_on) => stands_on.iter().map(Vec::is_empty).collect(),
        Err(_) => vec![false; entries.len()],
    };

    entries
        .iter()
        .zip(&roots)
        .map(|(entry, root)| match record.of(roadmap, entry.label) {
            Some(store::StageStanding::Settled) => StageState::Done,
            Some(store::StageStanding::Abandoned) => StageState::Halted,
            Some(store::StageStanding::InFlight) => {
                if record.stopped(roadmap, entry.label) {
                    StageState::Halted
                } else if holding(roadmap, entry.label, record, held) {
                    StageState::WaitingToJoin
                } else {
                    StageState::InProgress
                }
            }
            None if entry.checked => StageState::Done,
            None => match waiting_on(entry, &entries, &settled, declaring) {
                stages if !stages.is_empty() => StageState::WaitingOn { stages },
                _ if *root && reviewing => StageState::WaitingOnTheRoadmap,
                // A stage waiting on a neighbour is never one of these and the
                // other way about — what is ready stands on nothing unsettled —
                // so the order these are asked in decides nothing.
                _ if placeless.contains(entry.label) => StageState::WaitingForAPlace,
                _ => StageState::ToDo,
            },
        })
        .collect()
}

/// Which stages of a roadmap are **ready and have nowhere to run**, by the labels
/// the roadmap writes them under.
///
/// A stage is ready when every stage it stands on has settled and nothing has
/// started it — [`ready`]'s own question, asked here rather than asked again, so
/// that the word a reader sees and the decision to start cannot come apart. What
/// a ready stage then needs is a place, and there are two limits on them: how
/// many stages of its own roadmap run at once, and how many Conversations the
/// whole server runs at once. Both are in force, so what is free is the smaller
/// of the two — see [`Places`], and the **Stage runner**, which spends them in
/// this same order.
///
/// A roadmap whose stages run **in sequence** has one place of its own, which is
/// where that first number comes from on a Verkstead nobody has ticked the box
/// on — see [`RoadmapPlaces`]. The word is the same either way: a stage held
/// back is *waiting for a place* whether what holds it is a limit or the mode,
/// and which of the two it is, is the Timeline's to say rather than this word's.
///
/// **The lowest-numbered take the places and the rest wait**, which is the
/// scheduler's own order: [`ready`] answers lowest first, and the stages past the
/// free places are the ones that would not be started. So a roadmap with one
/// place left and three ready stages has two of them waiting rather than three or
/// none.
///
/// Empty for every roadmap with nothing ready — one that has finished, one whose
/// every unfinished stage is in flight or behind one that is, and one that
/// declares badly, nothing of which may start anywhere. And empty while the
/// places hold what is ready, which is the ordinary answer on a quiet server: a
/// stage nothing has got round to starting yet is [`StageState::ToDo`] for the
/// moment it takes.
///
/// Read with no settling branch behind it — the empty `branch` — because this is
/// a page being drawn rather than a Conversation's own settle: what the record
/// says is the whole of it, exactly as it is for [`states`]' every other word.
fn waiting_for_a_place<'a>(
    roadmap: &str,
    list: &'a str,
    record: &store::StageStandings,
    places: Places,
) -> HashSet<&'a str> {
    let Ready::Stages {
        lowest,
        rest,
        in_flight,
    } = ready(roadmap, list, record, "")
    else {
        return HashSet::new();
    };

    // What is left of its roadmap's places once the stages of it somebody is on
    // have taken theirs, and of the server's once everything running anywhere has
    // — whichever of the two is the shorter. Saturating because the
    // record can hold more in flight than a lowered limit allows, and
    // a roadmap over its limit has no places rather than fewer than none.
    let free = places
        .roadmap
        .places()
        .saturating_sub(in_flight)
        .min(places.free());

    std::iter::once(lowest)
        .chain(rest)
        .skip(free)
        .map(|entry| entry.label)
        .collect()
}

/// What one unstarted stage is **waiting on**: the stages its own line declares
/// it stands on that have not settled, by the labels the roadmap writes them
/// under.
///
/// Empty where there are none of those, which is the three ways a stage is not
/// waiting on a stage: the roadmap declares on no line, the line is a root, or
/// everything it stands on has settled already. The last of those is a stage
/// waiting for a place or halted for itself rather than for a neighbour, and
/// saying nothing about it here is what leaves room for those.
///
/// The labels are the *entries'* rather than the declaration's, so that what is
/// drawn is what the human reads the lines by — the two are the same string for a
/// roadmap that declares well, the judging having checked every label against the
/// roadmap's own, and a label naming no stage of it is dropped the way [`ready`]
/// drops one.
fn waiting_on(
    entry: &checklist::Entry<'_>,
    entries: &[checklist::Entry<'_>],
    settled: &[bool],
    declaring: bool,
) -> Vec<String> {
    if !declaring {
        return Vec::new();
    }

    // Read off the same tail the in-flight annotation lives in, the two sharing it
    // in either order — see [`opened`], which reads it for what the pane says a
    // stage stands on.
    let Some(declarations::StandsOn::Stages(stages)) = declarations::read(entry.after).stands_on
    else {
        return Vec::new();
    };

    stages
        .iter()
        .filter_map(|named| entries.iter().position(|one| one.label == *named))
        .filter(|stood| !settled[*stood])
        .map(|stood| entries[stood].label.to_owned())
        .collect()
}

/// Whether this server is **holding** stage `label`'s Conversation before its
/// finish: every task of it is done and the join waits on the chain below it
/// settling.
///
/// The record says which Conversation the stage is and the register says which
/// Conversations are held, so the two are asked in that order. A stage the record
/// holds no row for is held by nothing — there is no Conversation to hold — which
/// is every stage worked by hand or by the old tools.
///
/// The same register the sidebar's *Waiting to join* label and the status button's
/// words are read off, read at the same moment a page is drawn — see
/// [`crate::joins`], where what that buys and what it costs are written down.
fn holding(
    roadmap: &str,
    label: &str,
    record: &store::StageStandings,
    held: &HashSet<i64>,
) -> bool {
    record
        .conversation(roadmap, label)
        .is_some_and(|conversation_id| held.contains(&conversation_id))
}

/// Whether what a roadmap wrote after a stage's link says the stage is in
/// flight on `branch`.
///
/// The branch in backticks, which is how `/next-stage` annotates one: `*(in
/// progress: `wrap-up`)*`. Matched on the branch rather than on the words
/// around it, because the words are prose a human may rewrite and the branch
/// name is the fact.
fn ours(after: &str, branch: &str) -> bool {
    !branch.is_empty() && after.contains(&format!("`{branch}`"))
}

/// The roadmap a changed path belongs to — `mvp` of
/// `docs/roadmaps/mvp/ROADMAP.md` — or `None` where it belongs to none.
///
/// A file directly under `docs/roadmaps/` is in no roadmap, and neither is a
/// path outside it that git mentioned for some reason of its own.
fn named(path: &str) -> Option<&str> {
    let inside = path.trim().strip_prefix(ROADMAPS)?.strip_prefix('/')?;

    let (name, rest) = inside.split_once('/')?;

    (!name.is_empty() && !rest.is_empty()).then_some(name)
}

/// The roadmap in `directory`, or `None` where there is none to show.
///
/// A `ROADMAP.md` with no stages in it comes back as `None` rather than as an
/// empty list, exactly as an empty backlog does: what would be pinned is a
/// heading over nothing.
fn roadmap(
    directory: &Path,
    record: &store::StageStandings,
    held: &HashSet<i64>,
    places: Places,
) -> Option<StageListEvent> {
    let index = directory.join(INDEX);

    let list = match std::fs::read_to_string(&index) {
        Ok(list) => list,
        // The ordinary case for a directory under `docs/roadmaps/` that is not
        // a roadmap at all. Nothing to say about it.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            // Worth saying: a `ROADMAP.md` that is there and will not be read
            // is a different thing from one that was never written, even though
            // the Timeline draws them the same way.
            tracing::warn!(
                error = ?error,
                index = %index.display(),
                "a Worktree's ROADMAP.md could not be read",
            );
            return None;
        }
    };

    // Which roadmap this is, which is what the record answers about a stage by:
    // a Repo may hold any number of roadmaps and a label means nothing on its own.
    let name = name(directory);

    // The record where it says anything about a stage, the box where it does not,
    // and what the line stands on where nothing has started it — see [`states`],
    // which is that rule, read over the whole file because what a stage waits on
    // is a fact about its neighbours.
    let stages: Vec<StageEntry> = list
        .lines()
        .filter_map(checklist::entry)
        .zip(states(&name, &list, record, held, places))
        .map(|(entry, state)| StageEntry {
            number: entry.label.to_owned(),
            title: entry.title.to_owned(),
            state,
            // And which Conversation it is, off the same row that state came
            // from — the row the card's own leads to. Wherever the record holds
            // one, which is every stage anything of Verkstead's ever started: a
            // settled stage keeps it, that Conversation being where its pull
            // request and its review are. `None` is a stage the record knows
            // nothing about, and is a row that leads nowhere.
            conversation: record.conversation(&name, entry.label),
        })
        .collect();

    if stages.is_empty() {
        return None;
    }

    Some(verkstead_render::stage_list(
        name,
        checklist::heading(&list),
        stages,
    ))
}

/// What the roadmap is called: its directory's name under `docs/roadmaps/`.
///
/// The directory rather than the heading, because the directory is the roadmap's
/// identity — it is what `/next-stage` is pointed at and what the briefs sit
/// beside. The heading rides along separately, being prose the roadmap wrote
/// about itself.
fn name(directory: &Path) -> String {
    directory
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The roadmap opened: every stage brief of it, rendered, in the order the index
/// has them.
///
/// `None` for everything [`showing`] draws no card for, and for the same reasons
/// — no Worktree, no base commit, or nothing under that name this branch has
/// written to and can read as a roadmap. All of them are a pane with nothing to
/// draw, which is a 404 at the route.
///
/// `name` comes off the card that was pressed, which is a directory name out of
/// this Conversation's own reading. It is checked against [`touched`] all the
/// same, before anything is joined onto a path: the roadmaps this branch wrote
/// to are the roadmaps this Conversation is about, so the check is the answer to
/// *which roadmap is this* and to *whose name is this* at once.
///
/// A brief is found by the number its file name leads with rather than by the
/// link the entry carries, for [`crate::tasks::documents`]'s reason: the number
/// is what the roadmap turns on, and a link is a string out of a file in a
/// repository.
///
/// `record`, `held` and `places` are the same record, the same register and the
/// same count of places the card was drawn against, and reach this the same way —
/// see [`showing`], which is where why is written down.
///
/// Blocking work, so it happens off the runtime's threads — this is a git read,
/// a directory read and a file read per stage.
pub(crate) async fn documents(
    worktree: Option<PathBuf>,
    base: Option<String>,
    name: String,
    record: store::StageStandings,
    held: HashSet<i64>,
    places: Places,
) -> Option<RoadmapPane> {
    let (Some(worktree), Some(base)) = (worktree, base) else {
        return None;
    };

    match tokio::task::spawn_blocking(move || {
        opened(&worktree, &base, &name, &record, &held, places)
    })
    .await
    {
        Ok(pane) => pane,
        Err(error) => {
            tracing::error!(error = ?error, "reading a Worktree's stage briefs failed");
            None
        }
    }
}

/// The briefs of `worktree`'s `name` roadmap, or `None` where there is no
/// roadmap of that name to open — which is what [`roadmaps`] would leave out,
/// said the same way.
fn opened(
    worktree: &Path,
    base: &str,
    name: &str,
    record: &store::StageStandings,
    held: &HashSet<i64>,
    places: Places,
) -> Option<RoadmapPane> {
    if !touched(worktree, base).contains(name) {
        return None;
    }

    let directory = worktree.join(ROADMAPS).join(name);

    let list = std::fs::read_to_string(directory.join(INDEX)).ok()?;

    let files = briefs(&directory);

    // Whether this roadmap declares at all, which is a fact about the whole file
    // rather than about a line — see [`declarations::judge`], which is asked here
    // for the same reason it refuses over the file at once. A roadmap written
    // before there was anything to declare has prose after its link, and a word
    // following an `on` in it is not a platform somebody typed wrong: such a
    // roadmap is drawn exactly as it always was, which is the promise every part
    // of this makes. A roadmap that declares badly still shows what its lines
    // say, that being what the human has to go and fix.
    let declaring = !matches!(
        declarations::judge(name, &list),
        declarations::Judgement::Undeclared
    );

    let stages: Vec<StageSource> = list
        .lines()
        .filter_map(checklist::entry)
        .zip(states(name, &list, record, held, places))
        .map(|(entry, state)| {
            // What its line declares, read off the same tail the in-flight
            // annotation lives in: the two share it in either order and neither
            // reading trips on the other.
            let declared = declaring.then(|| declarations::read(entry.after));

            StageSource {
                number: entry.label.to_owned(),
                title: entry.title.to_owned(),
                // The same state the card's row says, off the same reading — see
                // [`states`]. A stage's brief stays where it is for ever, so a
                // stage that is over has a document like any other and the
                // section says where it is on its heading.
                state,
                // The root comes over as the empty list, which is what the pane
                // draws it as: *stands on nothing*.
                stands_on: declared
                    .as_ref()
                    .and_then(|declared| declared.stands_on.as_ref())
                    .map(|stands_on| match stands_on {
                        declarations::StandsOn::Nothing => Vec::new(),
                        declarations::StandsOn::Stages(stages) => {
                            stages.iter().map(|named| (*named).to_owned()).collect()
                        }
                    }),
                platform: declared
                    .as_ref()
                    .and_then(|declared| declared.platform)
                    .map(str::to_owned),
                // Off the record rather than the line, and so whatever the
                // roadmap declares: a stage moved by hand is on its device all
                // the same.
                device: record.device(name, entry.label).map(str::to_owned),
                // Absent only where the roadmap names a brief nobody wrote, or
                // one that will not be read. Both are the same nothing to draw,
                // and the pane says so in words.
                markdown: files
                    .get(&entry.number)
                    .and_then(|file| std::fs::read_to_string(directory.join(file)).ok()),
            }
        })
        .collect();

    if stages.is_empty() {
        return None;
    }

    Some(verkstead_render::roadmap_pane(
        name.to_owned(),
        checklist::heading(&list),
        stages,
    ))
}

/// The stage briefs in a roadmap's directory, by the number each of them leads
/// with.
///
/// `ROADMAP.md` is not one of them, carrying no number — which is the index
/// leaving itself out for free. A directory that will not be read comes back
/// empty, and every stage is drawn as a brief that is not there to read, which
/// is what it would be.
fn briefs(directory: &Path) -> HashMap<u32, String> {
    let Ok(listed) = std::fs::read_dir(directory) else {
        return HashMap::new();
    };

    listed
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().to_string_lossy().into_owned();
            Some((crate::tasks::numbered(&name)?, name))
        })
        .collect()
}

/// Why any of `names` — roadmaps of `worktree`, by directory name — declares
/// badly, in the words [`declarations::judge`] refuses it in, or `None` where
/// every one of them is a roadmap something could run.
///
/// The roadmaps this branch has written to, as [`touched`] hands them over,
/// because that is the same reading the landing this stands beside is made of:
/// a roadmap the branch is answerable for is one the session at this terminal
/// can put right. In directory-name order, so a branch that wrote two of them
/// and got both wrong is refused over the same one every time it signals.
///
/// A directory with no readable `ROADMAP.md` is nothing to judge, exactly as it
/// is nothing to pin — see [`roadmap`]. And an undeclared roadmap is no fault at
/// all: that is every roadmap written before any of this, and it runs strictly in
/// order as it always did.
///
/// Blocking work: one file read per roadmap.
pub(crate) fn misdeclared(worktree: &Path, names: &BTreeSet<String>) -> Option<String> {
    names.iter().find_map(|name| {
        let list = std::fs::read_to_string(worktree.join(ROADMAPS).join(name).join(INDEX)).ok()?;

        match declarations::judge(name, &list) {
            declarations::Judgement::Refused(why) => Some(why),
            declarations::Judgement::Undeclared | declarations::Judgement::Declared(_) => None,
        }
    })
}

/// A roadmap in a registered Repo with a stage that could start now, and the
/// stages adopting it would start.
///
/// **Abandoned** is the workbench's word for it, and the whole of what it means
/// is *there is a stage startable right now and nothing is on that stage* — see
/// [`startable`] for the four clauses. A roadmap that has finished, one whose
/// every ready stage somebody is already working, one whose places are all taken
/// and one whose next brief is missing are all not abandoned, and none of them is
/// a state to draw: what the human can do something about is the only thing worth
/// saying.
///
/// **Not the same thing as a roadmap nothing is driving**, which is what this
/// meant while a roadmap ran its stages one at a time — there the one stage that
/// could start was the whole roadmap, so a stage in flight was a roadmap in
/// flight. A declaring roadmap has stages side by side, and one with a ready
/// stage beside the ones somebody is on is a roadmap being driven *and* one with
/// work the press can pick up. So this is drawn off what may start rather than
/// off whether anybody is anywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Abandoned {
    /// What the roadmap calls itself in its heading, or empty where it has
    /// none.
    pub(crate) title: String,

    /// The stage adopting it would start — the lowest-numbered one that may
    /// start now, its brief already read.
    pub(crate) stage: Stage,

    /// And the rest of the stages the press would start beside it, lowest
    /// number first, each with its brief read too.
    ///
    /// Empty for a roadmap with one stage ready, which is every roadmap that
    /// declares nothing — *in order* means each stage standing on the one
    /// before it, and one stage at a time is what that comes to. A declaring
    /// roadmap has as many as it has lines standing on work that has settled,
    /// and this holds as many of those as the roadmap has places left for.
    ///
    /// **Only the ones the press could actually start.** One of the rest whose
    /// brief is not there, whose branch is taken, or that somebody has
    /// annotated is left out rather than named: what is offered is what pressing
    /// does, and one line the roadmap has not finished writing is no reason to
    /// hold up the siblings beside it. The lowest is not treated that way — it
    /// is what the Conversation itself becomes, so what is wrong with it refuses
    /// the press by name.
    pub(crate) beside: Vec<Stage>,

    /// Whether the commit this was read at is **missing the work of a stage below
    /// the one offered**: a stage the record says settled whose box is still
    /// unticked here, which is its finish commit — and its work — sitting on a
    /// branch this commit does not hold.
    ///
    /// What it is for is [`waiting`], which reads one roadmap at several commits
    /// and draws each stage once: a reading that is behind offers work the base
    /// under it cannot build on, so it loses to a reading of the same stage that
    /// is not. Nothing about the stage differs between the two — it is the base
    /// that does.
    ///
    /// `false` wherever the boxes and the record agree, which is every roadmap
    /// read at a commit that holds everything settled so far, and every roadmap
    /// the record knows nothing about.
    pub(crate) behind: bool,
}

/// What a roadmap has to start at a commit: the stage, or which of the ways it
/// has none.
///
/// Drawing a notice only wants the stage — see [`Startable::stage`], which is
/// what both readings of the abandoned rule are filtered by. The answers are
/// kept apart for the human who pressed Adopt, because each of them is
/// something different for them to go and do: a roadmap that has finished, a
/// brief nobody wrote and a stage somebody else is on are three jobs and not
/// one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Startable {
    /// There is a stage to start, and nothing is on it.
    Stage(Box<Abandoned>),

    /// No roadmap by that name is readable at this commit, or what is there
    /// plans nothing — which is a directory rather than a roadmap.
    NoRoadmap,

    /// The roadmap declares badly, so nothing of it may start — with the fault
    /// in the words [`declarations::judge`] refuses it in.
    ///
    /// A clause of its own rather than folded into [`Startable::NoRoadmap`],
    /// because the roadmap is there and readable and what is wrong with it is a
    /// line the human can go and fix. The notice and the page draw nothing off
    /// it either way — both keep only [`Startable::stage`] — and it is the press
    /// this carries a sentence for: that is the one path with somebody waiting
    /// on the answer, and a roadmap written by hand or by the old tools, which
    /// is what adoption is for, is the likeliest to declare badly.
    ///
    /// The judgement's own sentence, word for word, so that a roadmap refused
    /// here and the same roadmap refused on a Timeline or at `verkstead done`
    /// read as one fault rather than three.
    Misdeclared {
        /// Why, as [`declarations::Judgement::Refused`] put it.
        why: String,
    },

    /// Every stage of it is done. The roadmap finished, and its directory stays
    /// where it is as the record of what it was.
    Complete,

    /// Somebody — or some unattended run — is on what is left of it: the record
    /// says so of every stage that could otherwise have started, or, where it says
    /// nothing about the stage this reading landed on, its annotation names a
    /// branch that is still there.
    ///
    /// **And a roadmap whose places are all taken**, which is the same answer for
    /// the same reason: every one of them is held by a stage somebody is on, so
    /// what a roadmap with lines ready and nowhere to run them is waiting for is
    /// one of those to settle. See [`AT_ONCE`], which is how many places there are.
    ///
    /// Not the roadmap complete and not a stage to offer, which is why it is an
    /// answer of its own: one of them settling is what gives this roadmap something
    /// to start again.
    InFlight,

    /// The next stage names a brief that cannot be read at this commit — or
    /// names none at all.
    NoBrief,

    /// The stage's own branch is taken in the Repo, which is a stage
    /// already under way whatever the boxes say — under the name it has now, or
    /// under the [former one](Stage::former_branch).
    BranchTaken,

    /// A branch of the Repo stands where a component of the stage's branch path
    /// would go, so git will not make that branch at all — see [`in_the_way`],
    /// which is what found it.
    ///
    /// Carries the branch that is in the way, because that is the whole of what
    /// there is to go and do about it: no other clause of this reading can tell
    /// the human which name to rename, and git's own refusal never reaches them.
    BranchInTheWay {
        /// The branch of the Repo standing in the stage's way.
        by: String,
    },
}

impl Startable {
    /// The stage where there is one, which is the whole of what a list or a
    /// page needs: what is drawn is what can be adopted, and everything else is
    /// nothing to say.
    pub(crate) fn stage(self) -> Option<Abandoned> {
        match self {
            Startable::Stage(abandoned) => Some(*abandoned),
            _ => None,
        }
    }
}

/// The registered Repos holding abandoned roadmaps, one notice each.
///
/// Nothing is stored. The list is read from the repositories every time it is
/// drawn, the way the pinned stage lists are and for the same reason: the
/// repository has already answered for its own roadmaps, and a list Verkstead
/// kept would be a second opinion about one — wrong from the moment somebody
/// ticked a box.
///
/// Off the runtime's threads, and one blocking task for all of them rather than
/// one apiece. There are as many Repos as the human registered by hand and each
/// is a handful of short git reads against a local directory, so what this costs
/// is one borrowed thread.
///
/// What Verkstead's record says about each of them is read here, in front of that
/// task: one read per Repo rather than one per roadmap inside it, and what the
/// readings take is the value — see [`done`], which is the rule they spend it on.
/// A Repo whose rows will not come back says nothing at all rather than falling
/// back to its boxes, because the boxes alone are what offer a stage that has
/// already settled.
pub(crate) async fn abandoned(
    pool: &SqlitePool,
    repos: Vec<store::Repo>,
    roadmap_places: RoadmapPlaces,
) -> Vec<AbandonedRepo> {
    let mut reading = Vec::with_capacity(repos.len());

    for repo in repos {
        let repo_id = repo.id;

        match store::stage_standings(pool, repo_id).await {
            Ok(record) => reading.push((repo, record)),
            Err(error) => tracing::error!(
                error = ?error,
                repo_id,
                "reading what a Repo's roadmap stages have got to failed",
            ),
        }
    }

    let read = tokio::task::spawn_blocking(move || {
        reading
            .iter()
            .filter_map(|(repo, record)| notice(repo, record, roadmap_places))
            .collect::<Vec<_>>()
    })
    .await;

    read.unwrap_or_else(|error| {
        tracing::error!(error = ?error, "reading the registered Repos' roadmaps failed");
        Vec::new()
    })
}

/// One Repo's notice, or `None` where it has nothing to adopt.
///
/// The reading is [`waiting`] below; what this adds is the notice's own rule,
/// which is that a Repo with nothing to adopt has no notice at all rather than
/// an empty one.
fn notice(
    repo: &store::Repo,
    record: &store::StageStandings,
    roadmap_places: RoadmapPlaces,
) -> Option<AbandonedRepo> {
    let roadmaps = waiting(repo, record, roadmap_places);

    (!roadmaps.is_empty()).then(|| AbandonedRepo {
        repo_id: repo.id,
        repo: repo.name.clone(),
        roadmaps,
    })
}

/// The roadmaps one Repo is holding with a stage that could start now, whether or
/// not there are any — see [`Abandoned`], which is what *abandoned* comes to now
/// that a roadmap can have stages worked side by side.
///
/// Read at the default branch's tip as origin holds it, which is the repository
/// as everyone working on it sees it — the same ref [`adopting`] draws the page
/// from and [`crate::conversations::adopt`] branches off, so what is offered
/// here and what happens when it is pressed are one reading. A local default
/// branch that has not been pulled for a week would offer a roadmap somebody
/// finished and hide one somebody pushed. A repository with no branch that
/// resolves has nothing to read and nothing to say — the same shrug the pinned
/// lists make.
///
/// **And at every local branch the default branch has not swallowed**, because
/// a roadmap is a document on a branch like any other and the default branch is
/// only one place it can be. A roadmap staged on a branch whose pull request is
/// still open is invisible at the default tip, and so is every stage of it — so
/// the effort that most needs carrying on is the one nothing offers. Each
/// reading names the branch it came off, which is what the press fixes the new
/// Conversation's base to: a roadmap found on a branch is a roadmap adopted
/// from that branch, and reading it anywhere else would offer a stage the base
/// cannot start.
///
/// Merged branches are skipped rather than read, and that is the whole of what
/// keeps this affordable: they hold nothing the default tip does not, so the
/// set is *what is in flight* rather than every branch the repository has ever
/// kept. In a working repository that is a handful out of a hundred.
///
/// The same reading twice over is drawn once — deduplicated on the branch the
/// stage would be worked on, which is the roadmap and the stage together. Two
/// branches offering genuinely different stages of one roadmap are two different
/// pieces of work off two different bases, and both are drawn.
///
/// **Which of two readings of one stage is kept is a question about the base**,
/// because the base is the only thing that differs between them and it is what
/// the press fixes the new Conversation to. A reading that is
/// [`behind`](Abandoned::behind) — one that had to count a settled stage as done
/// while its box was still unticked at that commit — is offering work whose
/// predecessor is not there, so it loses to a reading of the same stage that is
/// not behind. That is the case the record put back in this notice in the first
/// place: a roadmap whose stage 01 settled on an unmerged branch is offered at
/// the default tip *and* off that branch, and only one of the two holds stage
/// 01's commits. Where neither is behind, or both are, the default branch's is
/// kept: it is the base that needs no fixing.
///
/// No fetch, unlike those two. This is read for every registered Repo every
/// time the workbench reads the sidebar, and a network call per Repo per read is
/// not what a notice is worth: origin's copy as it last stood is enough to agree
/// with the page and the press, both of which freshen it themselves before they
/// act on it.
///
/// An empty list rather than the notice's "or nothing at all": the notice under
/// the new-conversation box is drawn only where there is something to say, and
/// what is waiting in a Repo is asked for whether or not there is any — empty
/// included, which is the ordinary answer.
///
/// `record` is what Verkstead knows about the stages of this Repo's roadmaps,
/// read once by whoever calls in: every roadmap here is judged against the same
/// value, which is what makes it one read per Repo rather than one per roadmap —
/// and this stays a reading, nothing in it asking the database.
///
/// Blocking, like everything else here: short git reads against a local
/// directory, and whoever calls it is on a borrowed thread already.
pub(crate) fn waiting(
    repo: &store::Repo,
    record: &store::StageStandings,
    roadmap_places: RoadmapPlaces,
) -> Vec<AbandonedRoadmap> {
    let named = worktrees::default_ref(&repo.path, &repo.default_branch);
    let Some(commit) = worktrees::resolve(&repo.path, &named) else {
        return Vec::new();
    };

    // The default branch first, so that where two readings of a stage are as good
    // as each other the one kept is the one needing no base fixed at all. Its base
    // is empty for that reason: there is nothing for the press to override.
    let bases = std::iter::once((String::new(), commit)).chain(unmerged(&repo.path, &named));

    let readings = bases
        .flat_map(|(base, commit)| {
            abandoned_at(&repo.path, &commit, record, roadmap_places)
                .into_iter()
                .map(move |abandoned| (base.clone(), abandoned))
        })
        .collect::<Vec<_>>();

    // Which reading of each stage to draw, keyed on the stage's branch rather
    // than on the roadmap: it carries the roadmap and the stage both, and two
    // bases offering the same stage are offering the one piece of work.
    //
    // Read order decides a tie, the default branch's being first, and a reading
    // that is behind gives way to one that is not — which is the whole of the
    // preference, and which base each came off never enters into it.
    let mut kept: HashMap<String, usize> = HashMap::new();

    for (at, (_, abandoned)) in readings.iter().enumerate() {
        let better = match kept.get(&abandoned.stage.branch()) {
            None => true,
            Some(&held) => readings[held].1.behind && !abandoned.behind,
        };

        if better {
            kept.insert(abandoned.stage.branch(), at);
        }
    }

    // Back in read order, so the rows come out in the order the bases were read
    // however the preference above landed.
    let drawn = kept.into_values().collect::<BTreeSet<_>>();

    readings
        .into_iter()
        .enumerate()
        .filter(|(at, _)| drawn.contains(at))
        .map(|(_, (base, abandoned))| AbandonedRoadmap {
            name: abandoned.stage.roadmap.clone(),
            title: abandoned.title,
            stage: abandoned.stage.label.clone(),
            stage_title: abandoned.stage.title.clone(),
            // And the rest the press would start with it, so the row names what
            // pressing does rather than the lowest of what it does.
            beside: abandoned.beside.iter().map(named_stage).collect(),
            base,
        })
        .collect()
}

/// One stage named for a page: what the roadmap calls it, where its brief is and
/// the branch it would be worked on.
///
/// The notice's rows and the adopting Conversation's pane both want the same four
/// facts about a stage, and both have the whole [`Stage`] in hand when they draw
/// one — so the shape is filled once here rather than spelled at each of them.
fn named_stage(stage: &Stage) -> AdoptedStage {
    AdoptedStage {
        label: stage.label.clone(),
        title: stage.title.clone(),
        brief_path: stage.brief_path.clone(),
        branch: stage.branch(),
    }
}

/// Every local branch of `repo` whose commits `default` does not already hold,
/// with the commit each is at.
///
/// The branches worth reading a roadmap off, and the reason [`waiting`] can
/// afford to read any of them: a merged branch holds nothing the default tip
/// does not, so whatever it would offer is offered there already and read more
/// cheaply. What is left is the work in flight, which in a repository people
/// use is a handful of the branches it keeps.
///
/// The commit comes back with the name rather than being resolved again per
/// branch — git has it in hand while it is listing them, and this runs on the
/// sidebar's path.
///
/// `--no-merged=` written as one argument, because git takes what follows the
/// `=` as a value whatever it looks like: the default branch's name comes from
/// the Repo's own record, and a record is not a place to be relaxed about an
/// argument that could read as an option.
///
/// A repository git will not list says it has no branches, which is the answer
/// that changes nothing: the default branch's reading stands on its own.
fn unmerged(repo: &Path, default: &str) -> Vec<(String, String)> {
    let listed = git(
        repo,
        &[
            "for-each-ref",
            "--format=%(refname:short)\t%(objectname)",
            &format!("--no-merged={default}"),
            "refs/heads",
        ],
    );

    listed
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(branch, commit)| !branch.is_empty() && !commit.is_empty())
        .map(|(branch, commit)| (branch.to_owned(), commit.to_owned()))
        .collect()
}

/// The abandoned roadmaps `repo` holds at `commit`, in the order their
/// directories are named.
///
/// The whole of the abandoned rule, applied to every roadmap there: a
/// repository keeps the finished ones and may well be mid-flight on another, so
/// most of what is here on any given day comes back as nothing.
fn abandoned_at(
    repo: &Path,
    commit: &str,
    record: &store::StageStandings,
    roadmap_places: RoadmapPlaces,
) -> Vec<Abandoned> {
    names(repo, commit)
        .into_iter()
        .filter_map(|name| startable(repo, commit, &name, record, roadmap_places).stage())
        .collect()
}

/// Which roadmaps `repo` holds at `commit`, by directory name.
///
/// The tree rather than the filesystem, which is the whole difference between
/// this reading and the Worktree one above: adoption is about a Repo nothing is
/// checked out of, so what is there is git's to say and not a directory's.
///
/// Sorted, so a list drawn twice cannot be drawn in two orders.
fn names(repo: &Path, commit: &str) -> BTreeSet<String> {
    let listed = git(
        repo,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "--end-of-options",
            commit,
            // `--` rather than `--end-of-options` again: what follows is a
            // pathspec, which is git's own name for a path.
            "--",
            ROADMAPS,
        ],
    );

    listed
        .iter()
        .flat_map(|said| said.lines())
        .filter_map(indexed)
        .map(str::to_owned)
        .collect()
}

/// The roadmap a listed path is the index of — `mvp` of
/// `docs/roadmaps/mvp/ROADMAP.md` — or `None` where it is not one.
///
/// The index directly inside the roadmap's own directory, rather than any file
/// under it: a `ROADMAP.md` further down is a document somebody filed there, and
/// the roadmap is the directory `/next-stage` is pointed at.
///
/// Shared with [`created`], which asks the same question of a Worktree: a brief
/// appearing is a stage being written down, and the index appearing is the
/// roadmap itself being written. Only the second says a branch created one.
fn indexed(path: &str) -> Option<&str> {
    let inside = path.trim().strip_prefix(ROADMAPS)?.strip_prefix('/')?;

    let (name, rest) = inside.split_once('/')?;

    (!name.is_empty() && rest == INDEX).then_some(name)
}

/// What the roadmap `name` at `commit` has to start, or which of the ways it
/// has nothing.
///
/// The four clauses of the abandoned rule, cheapest first: what the index and the
/// record say between them, then who is on it, then whether the brief is there,
/// then what git has for branches.
///
/// Asked at the default branch's tip for the notice, and at a Conversation's
/// base commit for the page that adopts and for the press itself — the same
/// rule each time, so what the human is offered is what pressing would start.
/// The notice and the page keep only the stage; the press is what says which
/// clause refused it, because the press is the one of the three with a human
/// waiting on an answer.
///
/// Which stages they are, is [`ready`]'s question: the ones whose every
/// dependency has settled and that are themselves neither done nor in flight. The
/// roadmap's order is still the roadmap's own, and an undeclared roadmap is read
/// as each stage standing on the one before it — so what this offers of one is
/// the lowest unticked box it always offered. There is no Conversation of this
/// reading's own to skip, so the branch the settling path hands [`ready`] is empty
/// here: a roadmap read here belongs to nobody yet.
///
/// **Every one of them the roadmap has a place for**, and not the lowest alone:
/// the press starts them all, so the notice and the page name them all. The
/// lowest is [`Abandoned::stage`], that being the one the Conversation doing the
/// pressing becomes, and the rest are [`Abandoned::beside`]. `roadmap_places` is
/// what the roadmap's own places are — [`RoadmapPlaces`], read off the same
/// section of Settings every start the **Stage runner** asks for is held to —
/// and every stage the record has in flight is already holding one of them, so a
/// roadmap whose places are all taken has nothing to offer however many of its
/// lines are ready.
///
/// **And in sequence that is one place**, so the press starts the one
/// lowest-numbered ready stage rather than every ready stage: the press stands
/// in for whatever would have started them, and what would have started them
/// one at a time starts one.
///
/// `record` is what Verkstead knows about the stages of this Repo's roadmaps. A
/// value rather than a lookup, so this stays a reading — the rows are read once
/// per Repo by whoever calls in, and nothing in here asks the database.
///
/// Every branch reading is the fail-safe [`worktrees::branch_taken`] rather
/// than [`worktrees::branch_exists`]: what each of them stands in front of is
/// making a branch and letting an agent loose on it, so git failing to answer
/// is answered as *taken*.
pub(crate) fn startable(
    repo: &Path,
    commit: &str,
    name: &str,
    record: &store::StageStandings,
    roadmap_places: RoadmapPlaces,
) -> Startable {
    let Some(index) = at(repo, commit, &format!("{ROADMAPS}/{name}/{INDEX}")) else {
        return Startable::NoRoadmap;
    };

    // A directory under `docs/roadmaps/` whose index plans nothing is not a
    // roadmap at all, exactly as it is not one to pin.
    if index.lines().filter_map(checklist::entry).next().is_none() {
        return Startable::NoRoadmap;
    }

    // Clause 1: a stage that may start — [`ready`]'s answer, whose rule the
    // **Stage runner** keeps a copy of, so that what is offered here and what an
    // unattended run would start are one rule. As asked for, because the press
    // is: a root waiting on the roadmap's own review is one the human may start —
    // see [`ready_when_asked`]. Every stage done is a roadmap that finished, and
    // its directory stays where it is as the record of what it was; nothing ready
    // with a stage still in flight is neither that nor a stage to offer.
    //
    // All of them, lowest first: the press starts every one there is a place for,
    // so this offers every one there is a place for.
    let (entry, rest, in_flight) = match ready_when_asked(name, &index, record, "") {
        Ready::Stages {
            lowest,
            rest,
            in_flight,
        } => (lowest, rest, in_flight),
        Ready::Complete => return Startable::Complete,
        Ready::InFlight => return Startable::InFlight,
        // Nothing of a roadmap that declares badly may start, here as anywhere.
        // Naming the fault where the press can see it is a clause of its own, and
        // the press is where it is worth wording.
        Ready::Misdeclared(why) => return Startable::Misdeclared { why },
    };

    // And how many places it has left, the stages somebody is on having taken
    // theirs — see [`AT_ONCE`], where that rule is. A roadmap with none left has
    // nothing to offer whatever is ready: what it is waiting for is one of the
    // stages holding a place to settle, which is what [`Startable::InFlight`]
    // says.
    //
    // Saturating: the record can hold more in flight
    // than the limit allows — the limit lowered in Settings, or a stage started by
    // hand — and a roadmap over its limit starts nothing rather than going
    // backwards.
    let places = roadmap_places.places().saturating_sub(in_flight);

    if places == 0 {
        return Startable::InFlight;
    }

    // What was passed over on the way is worth one bit: a stage counted as done by
    // the record while its box is still unticked *here* is a stage whose finish
    // commit has not reached this commit, so neither has its work — see
    // [`Abandoned::behind`], which is what that is for.
    let behind = index
        .lines()
        .filter_map(checklist::entry)
        .take_while(|one| one.label != entry.label)
        .any(|one| !one.checked && done(&one, record.of(name, one.label)));

    // Clauses 2 to 4, on the stage the Conversation doing the pressing would
    // become: what is wrong with that one refuses the press by name, each of them
    // being a different thing for the human to go and do.
    // Where each stage offered is placed, off the judged declaration rather
    // than the line — see [`declared_platforms`].
    let platforms = declared_platforms(name, &index);

    let stage = match offered(repo, commit, name, &entry, &platforms) {
        Ok(stage) => stage,
        Err(refusal) => return refusal,
    };

    // And the same three clauses on the rest, until there are as many as there are
    // places left over — the stage above has taken one of them. What refuses one of
    // these leaves it out rather than refusing the press: the human is being offered
    // work, and a sibling whose brief nobody has written yet is no reason to
    // withhold the stages that are ready beside it.
    //
    // Taken *after* the clauses rather than before them, as the **Stage runner**
    // takes them: a place is spent by a stage that is offered and by nothing else, so
    // one left out leaves its place to the ready stage behind it. Taking first
    // would have the press start fewer stages than the roadmap is allowed, and the
    // lazy iterator is what keeps the clauses to one reading per stage offered.
    let beside = rest
        .into_iter()
        .filter_map(|entry| offered(repo, commit, name, &entry, &platforms).ok())
        .take(places - 1)
        .collect();

    Startable::Stage(Box::new(Abandoned {
        title: checklist::heading(&index),
        stage,
        beside,
        behind,
    }))
}

/// The platform each stage of the roadmap `list` wants, by its label, as
/// [`declarations::judge`] matched it: what places a stage as it starts.
///
/// Off the judgement rather than the line, so a roadmap that declares nothing
/// places nothing — its tails are prose, and a word following an `on` in one is
/// not a platform anybody asked for — and a stage is placed by exactly the
/// platform the roadmap's pane names for it. A roadmap the judging refuses
/// starts nothing anyway.
fn declared_platforms(roadmap: &str, list: &str) -> HashMap<String, crate::platform::Platform> {
    match declarations::judge(roadmap, list) {
        declarations::Judgement::Declared(declared) => declared
            .into_iter()
            .filter_map(|one| Some((one.label, one.platform?)))
            .collect(),
        declarations::Judgement::Undeclared | declarations::Judgement::Refused(_) => HashMap::new(),
    }
}

/// One ready stage of a roadmap as something to start, or which of the three
/// ways it is nothing to offer.
///
/// The clauses after [`ready`]'s, spent once on every stage the adoption would
/// start — the one the pressing Conversation becomes and each one started beside
/// it. Kept together so that a stage offered beside another is offered on exactly
/// the terms the first was: a brief that is there, a branch nobody holds, and
/// nobody's annotation on the line.
///
/// - **Clause 3: nobody on it.** The record saying so outright is [`ready`]'s
///   business, a stage it says is in flight being no stage to start. **What is
///   left here is the annotation**, which is where an abandoned stage goes with a
///   stage the record has no row for at all: the record saying a Conversation was
///   closed part-way through says nothing about whether anybody is on the stage
///   *now*, and somebody carrying that work on by hand says so where the score is
///   kept — the one way an unwanted row is silenced in the repository, the other
///   being the box. Prose a human may have rewritten, so the branch inside the
///   backticks is the fact, and one whose branch is gone is a note about an
///   attempt that was abandoned too.
/// - **Clause 2: something to start it from.** An entry pointing at a file nobody
///   wrote is the human's to fix, and nothing is offered until they have —
///   starting the stage after it instead would be Verkstead deciding to skip work.
/// - **Clause 4: its branch is free.** Which is also what keeps a stage already in
///   flight under Verkstead out of the list — its branch is in this git directory
///   from the moment the stage started, long before the finish commit that ticks
///   its box reaches the default branch. Both names, because a stage started
///   before the scheme changed is on the former one and that branch is the only
///   thing saying so. Permanently rather than for a while: it is one more ref
///   lookup, and it never lies. And nothing standing where the path of that name
///   goes, which is a branch git would refuse to make rather than one somebody is
///   already on.
fn offered(
    repo: &Path,
    commit: &str,
    roadmap: &str,
    entry: &checklist::Entry<'_>,
    platforms: &HashMap<String, crate::platform::Platform>,
) -> Result<Stage, Startable> {
    if annotating(entry.after).is_some_and(|branch| worktrees::branch_taken(repo, branch)) {
        return Err(Startable::InFlight);
    }

    if entry.link.is_empty() {
        return Err(Startable::NoBrief);
    }

    let brief_path = format!("{ROADMAPS}/{roadmap}/{}", entry.link);

    let Some(brief) = at(repo, commit, &brief_path) else {
        return Err(Startable::NoBrief);
    };

    let stage = Stage {
        roadmap: roadmap.to_owned(),
        label: entry.label.to_owned(),
        title: entry.title.to_owned(),
        brief_path,
        brief,
        platform: platforms.get(entry.label).copied(),
    };

    let branch = stage.branch();
    let former = stage.former_branch();

    if worktrees::branch_taken(repo, &branch) || worktrees::branch_taken(repo, &former) {
        return Err(Startable::BranchTaken);
    }

    if let Some(by) = in_the_way(repo, &branch) {
        return Err(Startable::BranchInTheWay { by });
    }

    Ok(stage)
}

/// How long [`adopting`] gives its fetch before git is stopped.
///
/// Long enough for a slow remote on a slow connection, and short enough that a
/// human waiting on a page has not yet decided it is broken. The Conversation
/// pane is read behind it, so this is the longest that page can take to say
/// anything at all.
const FETCHING: std::time::Duration = std::time::Duration::from_secs(10);

/// What an adopting Conversation's page says about the roadmap it was started
/// for: the roadmap named, and the stage adopting would start.
///
/// Read at the base commit the Conversation branches from — the override where
/// the human typed one, and origin's tip of the default branch where they did
/// not, fetched for before it is read — and
/// read again every time the page is. What the notice said is not carried over:
/// a base pointing somewhere the roadmap reads differently, an unmerged
/// predecessor's tip say, is answered by the stage that is next *there*.
///
/// The same rule the notice was drawn by, so what the page names is what the
/// press would start: a stage that has since been ticked, picked up, or had its
/// branch taken leaves the roadmap named with no stage under it. Which of those
/// it was is the press's to say by name.
///
/// Blocking git reads, so they happen off the runtime's threads.
///
/// And the fetch inside is given [`FETCHING`] and no longer, because this is
/// the one read on the Conversation pane's own path that can wait on a network.
/// Everything else the pane reads is the database or the filesystem; this is a
/// `git fetch`, and a route that drops packets rather than refusing them leaves
/// one sitting there for good. A pane that never resolves is the worst of all
/// the answers — the human cannot even reach the menu to close the
/// Conversation — so past the deadline git is stopped and the page is drawn off
/// what was last fetched, exactly as it is for a fetch git itself refused.
pub(crate) async fn adopting(
    pool: &SqlitePool,
    repo: store::Repo,
    credential: Credential,
    base: Option<String>,
    roadmap: String,
    roadmap_places: RoadmapPlaces,
) -> AdoptionView {
    // The roadmap is the one thing here that was never the repository's to say,
    // so it is what the page is drawn with whatever the reading comes back as.
    let named = roadmap.clone();

    // And what Verkstead's record says about this Repo's stages, which is half of
    // what says a stage is done — see [`done`]. Read here rather than inside the
    // reading, so that the reading stays a reading; and rows that will not come
    // back leave the page naming no stage, for the reason the notice says nothing
    // for such a Repo: what the boxes alone would offer is a stage that settled.
    let record = match store::stage_standings(pool, repo.id).await {
        Ok(record) => record,
        Err(error) => {
            tracing::error!(
                error = ?error,
                repo_id = repo.id,
                "reading what a Repo's roadmap stages have got to failed",
            );

            return AdoptionView {
                roadmap: named,
                title: String::new(),
                stage: None,
                beside: Vec::new(),
            };
        }
    };

    let read = tokio::task::spawn_blocking(move || {
        let commit = match base {
            // The override resolves exactly as the human fixed it.
            Some(base) => base,

            // Without one it is the default branch as origin holds it, made
            // current first: a page drawn off a week-old copy of `main` names
            // the stage that was next a week ago. A fetch git refused is a line
            // in the log and no more — what this draws is a reading, and the
            // reading off what was last fetched says more than a blank page
            // does. The press is where a failed fetch refuses, because the press
            // is what would act on it.
            //
            // Which is why the deadline can be here and cannot be there: a
            // fetch stopped for running long is a failed fetch, and this path
            // already knows what to do with one. What it buys is that the pane
            // behind it always answers.
            None => {
                if let worktrees::Fetched::Failed(said) =
                    worktrees::fetch_within(&repo.path, &credential, FETCHING)
                {
                    tracing::warn!(
                        said,
                        repo = %repo.path.display(),
                        "fetching a Repo's remotes failed, so its adoption page is drawn off \
                         what was last fetched",
                    );
                }

                worktrees::default_ref(&repo.path, &repo.default_branch)
            }
        };

        let found = worktrees::resolve(&repo.path, &commit).and_then(|commit| {
            startable(&repo.path, &commit, &roadmap, &record, roadmap_places).stage()
        });

        let Some(abandoned) = found else {
            return AdoptionView {
                roadmap,
                title: String::new(),
                stage: None,
                beside: Vec::new(),
            };
        };

        AdoptionView {
            roadmap,
            title: abandoned.title,
            stage: Some(named_stage(&abandoned.stage)),
            // And every stage the press would start beside it, so what the pane
            // names is what pressing does.
            beside: abandoned.beside.iter().map(named_stage).collect(),
        }
    })
    .await;

    read.unwrap_or_else(|error| {
        tracing::error!(error = ?error, "reading the roadmap a Conversation is adopting failed");

        AdoptionView {
            roadmap: named,
            title: String::new(),
            stage: None,
            beside: Vec::new(),
        }
    })
}

/// What `path` holds at `commit`, or `None` where nothing is there to read.
///
/// Asked of git rather than of a directory, because there is no directory: the
/// Repo's own checkout is whatever the human left in it, which is neither the
/// default branch's tip nor any of Verkstead's business.
fn at(repo: &Path, commit: &str, path: &str) -> Option<String> {
    git(
        repo,
        &["show", "--end-of-options", &format!("{commit}:{path}")],
    )
}

/// The branch a roadmap's in-progress annotation names, where it names one.
///
/// What is inside the backticks — `*(in progress: `wrap-up`)*` — which is how
/// `/next-stage` writes one. Read off the backticks rather than off the words
/// around them, for the reason [`ours`] is: the words are prose and the branch
/// name is the fact.
fn annotating(after: &str) -> Option<&str> {
    let (_, rest) = after.split_once('`')?;
    let (branch, _) = rest.split_once('`')?;

    (!branch.is_empty()).then_some(branch)
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    /// pressing becomes, and the rest are [`Abandoned::beside`]. `roadmap_places` is
    /// what the roadmap's own places are — [`RoadmapPlaces`], read off the same
    /// section of Settings every start the **Stage runner** asks for is held to —
    /// and every stage the record has in flight is already holding one of them, so a
    /// roadmap whose places are all taken has nothing to offer however many of its
    /// lines are ready.
    ///
    /// **And in sequence that is one place**, so the press starts the one
    /// lowest-numbered ready stage rather than every ready stage: the press stands
    /// in for whatever would have started them, and what would have started them
    /// one at a time starts one.
    /// A roadmap index exactly as `/to-roadmap` writes one.
    const MVP: &str = "\
# MVP roadmap

Turns this askance clone into Verkstead.

## Stages

- [x] 01: Workbench — [brief](01-workbench.md)
- [x] 02: Grilling — [brief](02-grilling.md)
- [ ] 03: Implementation — [brief](03-implementation.md)
";

    /// A worktree with a base commit behind it, so that what the branch has
    /// written to can be asked of git the way the server asks it.
    ///
    /// `before` is what the base commit carries and `after` is what the branch
    /// has done since — written but not committed, which is the state a session
    /// part-way through its work leaves. Committing it is a test's own step,
    /// because whether that changes the answer is one of the things worth
    /// checking.
    struct Repo {
        dir: tempfile::TempDir,
        base: String,
    }

    impl Repo {
        fn with(before: &[(&str, &str)]) -> Repo {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path();

            run(path, &["init", "--initial-branch", "main"]);
            run(path, &["config", "user.email", "test@verkstead.invalid"]);
            run(path, &["config", "user.name", "Verkstead Test"]);

            // Something to branch from that is not a roadmap, so that a base
            // commit exists whether or not the repository had one.
            std::fs::write(path.join("README.md"), "# a repository\n").unwrap();

            for (name, index) in before {
                write(path, name, index);
            }

            run(path, &["add", "-A"]);
            run(path, &["commit", "-m", "chore: what was here already"]);

            let base = run(path, &["rev-parse", "HEAD"]).trim().to_owned();

            Repo { dir, base }
        }

        fn path(&self) -> &Path {
            self.dir.path()
        }

        /// Write a roadmap into the worktree, uncommitted.
        fn write(&self, name: &str, index: &str) {
            write(self.path(), name, index);
        }

        /// And one of its stage briefs beside it, which is what starting a stage
        /// reads.
        fn brief(&self, name: &str, file: &str, markdown: &str) {
            let directory = self.path().join(ROADMAPS).join(name);
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join(file), markdown).unwrap();
        }

        /// What the repository records about how its own work goes for review.
        fn workflow(&self, markdown: &str) {
            let file = self.path().join(GIT_WORKFLOW);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, markdown).unwrap();
        }

        /// And which roadmaps this branch created since the base commit, which
        /// is what says a roadmap Conversation chose one.
        fn created(&self) -> BTreeSet<String> {
            created(self.path(), &self.base)
        }

        /// And which it has written to at all, which is the wider question the
        /// pinned stage list is drawn from.
        fn touched(&self) -> BTreeSet<String> {
            touched(self.path(), &self.base)
        }

        fn commit(&self) {
            run(self.path(), &["add", "-A"]);
            run(self.path(), &["commit", "-m", "docs: the roadmap"]);
        }

        /// The default branch's tip, which is where the abandoned reading looks
        /// and the only commit it ever reads.
        fn tip(&self) -> String {
            run(self.path(), &["rev-parse", "main"]).trim().to_owned()
        }

        /// The abandoned roadmaps this repository holds there, with a record
        /// holding nothing — which is every roadmap worked before Verkstead kept
        /// one, so what these answer with is the boxes, the annotation and the
        /// branches alone.
        fn abandoned(&self) -> Vec<Abandoned> {
            self.abandoned_with(&store::StageStandings::default())
        }

        /// And the same reading with a record behind it: what Verkstead knows
        /// about the stages of this Repo's roadmaps, which is what says a stage is
        /// done wherever it says anything at all.
        fn abandoned_with(&self, record: &store::StageStandings) -> Vec<Abandoned> {
            abandoned_at(
                self.path(),
                &self.tip(),
                record,
                RoadmapPlaces::SideBySide(AT_ONCE),
            )
        }

        /// And what one roadmap of it comes back as, which is the same reading
        /// with its refusals kept: what a notice throws away, the press says
        /// out loud.
        fn startable(&self, name: &str) -> Startable {
            self.startable_with(name, &store::StageStandings::default())
        }

        /// With a record behind it, which is the half of the answer the
        /// repository does not hold.
        fn startable_with(&self, name: &str, record: &store::StageStandings) -> Startable {
            self.startable_running(name, record, AT_ONCE)
        }

        /// And with a limit of its own, which is the other half of what the
        /// adoption offers: every ready stage there is a *place* for, and the
        /// places a roadmap has are a setting.
        ///
        /// Side by side, that being what a number is about — see
        /// [`Repo::startable_in_sequence`] for the other way a roadmap runs.
        fn startable_running(
            &self,
            name: &str,
            record: &store::StageStandings,
            at_once: usize,
        ) -> Startable {
            startable(
                self.path(),
                &self.tip(),
                name,
                record,
                RoadmapPlaces::SideBySide(at_once),
            )
        }

        /// And what the press is offered of a roadmap whose stages run **in
        /// sequence**, which is one place however many of its lines are ready.
        fn startable_in_sequence(&self, name: &str, record: &store::StageStandings) -> Startable {
            startable(
                self.path(),
                &self.tip(),
                name,
                record,
                RoadmapPlaces::InSequence,
            )
        }

        /// A branch of its own and nothing on it — which is what a stage in
        /// flight leaves in the Repo's git directory, and what a stale
        /// annotation's branch is not.
        fn branch(&self, name: &str) {
            run(self.path(), &["branch", "--end-of-options", name]);
        }

        /// Commit what is written on a branch of its own, and leave the default
        /// branch where it was.
        ///
        /// A stage's own commits: the annotation its plan commit writes and the
        /// tick its finish commit writes both ride on the stage's own branch, and
        /// reach the default branch only when its pull request merges.
        fn commit_on(&self, branch: &str, message: &str) {
            run(self.path(), &["checkout", "-q", "-b", branch]);
            run(self.path(), &["add", "-A"]);
            run(self.path(), &["commit", "-m", message]);
            run(self.path(), &["checkout", "-q", "main"]);
        }

        /// Everything this Repo is holding with a stage that could start — at the
        /// default branch's tip and on every branch the default has not swallowed
        /// — with a record holding nothing, for [`Repo::abandoned`]'s reason.
        fn waiting(&self) -> Vec<AbandonedRoadmap> {
            waiting(
                &self.registered(),
                &store::StageStandings::default(),
                RoadmapPlaces::SideBySide(AT_ONCE),
            )
        }

        /// This repository as a registered Repo, which is what the adoption
        /// reading is handed: there is no Worktree anywhere in that one.
        fn registered(&self) -> store::Repo {
            store::Repo {
                id: 1,
                path: self.path().to_owned(),
                name: "verkstead".to_owned(),
                default_branch: "main".to_owned(),
                author: None,
            }
        }
        /// The stage lists this worktree comes back with, with a record holding
        /// nothing — which is a roadmap worked by hand or by the old tools, read
        /// off its boxes exactly as it always was.
        fn lists(&self) -> Vec<StageListEvent> {
            self.lists_with(&store::StageStandings::default())
        }

        /// And with a record behind them, which is where a stage's state comes
        /// from wherever it has a row — this server holding no stage, which is
        /// what a server that has just come back is.
        fn lists_with(&self, record: &store::StageStandings) -> Vec<StageListEvent> {
            self.lists_holding(record, &HashSet::new())
        }

        /// And with the joins register beside it: the Conversations this server is
        /// holding before their finish, which is where *waiting to join* comes from.
        fn lists_holding(
            &self,
            record: &store::StageStandings,
            held: &HashSet<i64>,
        ) -> Vec<StageListEvent> {
            self.lists_with_places(record, held, all_free())
        }

        /// And with the places the caller's, which is where *waiting for a place*
        /// comes from: both limits and how many of the server's are taken.
        fn lists_with_places(
            &self,
            record: &store::StageStandings,
            held: &HashSet<i64>,
            places: Places,
        ) -> Vec<StageListEvent> {
            roadmaps(self.path(), &self.base, record, held, places)
        }

        /// One of them opened, which is the same reading a level deeper: the
        /// briefs the stages name rather than the lines beside them.
        fn opened(&self, name: &str) -> Option<RoadmapPane> {
            self.opened_with(name, &store::StageStandings::default())
        }

        /// And that pane against a record, as the card above is.
        fn opened_with(&self, name: &str, record: &store::StageStandings) -> Option<RoadmapPane> {
            self.opened_holding(name, record, &HashSet::new())
        }

        /// And against the register too, which the pane reads exactly as the card
        /// does.
        fn opened_holding(
            &self,
            name: &str,
            record: &store::StageStandings,
            held: &HashSet<i64>,
        ) -> Option<RoadmapPane> {
            self.opened_with_places(name, record, held, all_free())
        }

        /// And against the places, which the pane reads exactly as the card does.
        fn opened_with_places(
            &self,
            name: &str,
            record: &store::StageStandings,
            held: &HashSet<i64>,
            places: Places,
        ) -> Option<RoadmapPane> {
            opened(self.path(), &self.base, name, record, held, places)
        }
    }

    /// Every place there is standing free: neither limit set on this machine and
    /// nothing running anywhere, which is what every reading here but the ones
    /// about the places wants.
    fn all_free() -> Places {
        Places {
            roadmap: RoadmapPlaces::SideBySide(AT_ONCE),
            server: CONVERSATIONS_AT_ONCE,
            taken: 0,
        }
    }

    /// And a server with `taken` of its `server` places given away, its roadmaps
    /// running `roadmap` stages apiece **side by side** — which is what Settings
    /// and the two registers hand the readings.
    ///
    /// Side by side because a number is what these are about: a roadmap in
    /// sequence has one place whatever is stored beside the switch, and
    /// [`in_sequence`] is the reading of one.
    fn places(roadmap: usize, server: usize, taken: usize) -> Places {
        Places {
            roadmap: RoadmapPlaces::SideBySide(roadmap),
            server,
            taken,
        }
    }

    /// And the same with the roadmap's stages running **in sequence**, which is
    /// one place of its own however many the server has free.
    fn in_sequence(server: usize, taken: usize) -> Places {
        Places {
            roadmap: RoadmapPlaces::InSequence,
            server,
            taken,
        }
    }

    fn write(worktree: &Path, name: &str, index: &str) {
        let directory = worktree.join(ROADMAPS).join(name);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(INDEX), index).unwrap();
    }

    /// One Repo's notice, with a record holding nothing — [`Repo::abandoned`]'s
    /// reason, one level up.
    fn notice_of(repo: &store::Repo) -> Option<AbandonedRepo> {
        notice(
            repo,
            &store::StageStandings::default(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
    }

    /// A store of its own, with nothing whatever in it, for the two readings that
    /// ask the record for themselves.
    ///
    /// An empty database is a Repo whose stages Verkstead has never recorded
    /// anything about, which is what a roadmap worked by hand or by the old tools
    /// answers to: the boxes, the annotation and the branches are the whole of the
    /// answer, exactly as they were.
    async fn empty_store(dir: &tempfile::TempDir) -> SqlitePool {
        store::open_database(&dir.path().join("verkstead.db"))
            .await
            .expect("a database in a fresh directory should open")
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

    #[test]
    fn the_entries_are_the_roadmaps_own_order_numbers_and_titles() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);

        let lists = repo.lists();

        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].name, "mvp");
        assert_eq!(lists[0].title, "MVP roadmap");
        assert_eq!(
            lists[0]
                .stages
                .iter()
                .map(|stage| (stage.number.as_str(), stage.title.as_str()))
                .collect::<Vec<_>>(),
            [
                ("01", "Workbench"),
                ("02", "Grilling"),
                ("03", "Implementation"),
            ]
        );
    }

    /// The one place a roadmap differs from a backlog in the reading: the box
    /// is the answer, because a stage's brief stays where it is for ever.
    #[test]
    fn a_stage_is_done_when_its_box_is_ticked() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);

        assert_eq!(
            repo.lists()[0]
                .stages
                .iter()
                .map(|stage| stage.state.clone())
                .collect::<Vec<_>>(),
            [StageState::Done, StageState::Done, StageState::ToDo],
            "the record holds nothing about this roadmap, so its boxes are the \
             whole of what says where each stage is",
        );
    }

    /// A roadmap of four, one line per state there is: the record decides wherever
    /// it says anything about a stage, and the box decides wherever it says
    /// nothing.
    ///
    /// The boxes here are deliberately the wrong way round from the record —
    /// stage 01 settled and is unticked, stage 04 is ticked and nothing has ever
    /// been started on it — because that is what a branch cut before its
    /// neighbours' finish commits actually holds, and reading it off the boxes is
    /// what the record is here to stop.
    const FOUR: &str = "\
# MVP roadmap

- [ ] 01: Workbench — [brief](01-workbench.md)
- [ ] 02: Grilling — [brief](02-grilling.md)
- [ ] 03: Implementation — [brief](03-implementation.md)
- [x] 04: Wrap-up — [brief](04-wrap-up.md)
";

    /// Where the states come from: the record where it has a row, the box where it
    /// has none.
    #[test]
    fn the_record_says_where_each_stage_is_and_the_boxes_say_where_it_has_none() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        assert_eq!(
            states(&repo.lists_with(&record([
                ("mvp", "01", store::StageStanding::Settled),
                ("mvp", "02", store::StageStanding::InFlight),
                ("mvp", "03", store::StageStanding::Abandoned),
            ]))),
            [
                StageState::Done,
                StageState::InProgress,
                StageState::Halted,
                StageState::Done,
            ],
            "01 settled however its box reads here, 02 is somebody's now, 03 was \
             walked away from, and 04 has only its ticked box to speak for it",
        );
    }

    /// And a stage in flight whose Conversation has **stopped** is halted rather
    /// than in progress: the same word an abandoned stage gets, because what a
    /// reader does about either is go and look at that Conversation.
    #[test]
    fn a_stage_whose_conversation_has_stopped_reads_halted_rather_than_in_progress() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let in_flight = [("mvp", "01", store::StageStanding::InFlight)];

        assert_eq!(
            states(&repo.lists_with(&record(in_flight)))[0],
            StageState::InProgress,
            "nothing has stopped it, so somebody is on it",
        );
        assert_eq!(
            states(&repo.lists_with(&halted(in_flight)))[0],
            StageState::Halted,
            "and a run that has stopped is not in progress, whatever else it is",
        );
    }

    /// Stages of `mvp` the record has **in flight**, as the Conversations named.
    ///
    /// Which Conversation a stage is, is what the joins register is asked by — it
    /// keeps Conversations where a roadmap keeps labels — so the tests about the
    /// hold name one where [`record`] has no need to.
    fn on_it<'a>(rows: impl IntoIterator<Item = (&'a str, i64)>) -> store::StageStandings {
        store::StageStandings::from_rows(rows.into_iter().map(|(label, conversation_id)| {
            (
                "mvp",
                label,
                store::StageStanding::InFlight,
                false,
                conversation_id,
            )
        }))
    }

    /// And the same with those Conversations **stopped**, which is the one thing a
    /// hold loses to.
    fn halted_on_it<'a>(rows: impl IntoIterator<Item = (&'a str, i64)>) -> store::StageStandings {
        store::StageStandings::from_rows(rows.into_iter().map(|(label, conversation_id)| {
            (
                "mvp",
                label,
                store::StageStanding::InFlight,
                true,
                conversation_id,
            )
        }))
    }

    /// A stage this server is **holding** before its finish reads *waiting to join*
    /// where the record alone would have said *in progress*.
    ///
    /// Every task of it is done and what waits is the join, so the record has it in
    /// flight and the hold is the more particular thing to say about it — see
    /// [`holding`], and [`crate::joins`], which is the hold itself.
    ///
    /// And only that stage: the register is asked by the Conversation the record
    /// names for the label, so a second stage in flight under a Conversation nothing
    /// is holding goes on reading *in progress*.
    #[test]
    fn a_stage_held_before_its_finish_reads_waiting_to_join() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let record = on_it([("01", 7), ("02", 9)]);

        assert_eq!(
            states(&repo.lists_holding(&record, &HashSet::from([9]))),
            [
                StageState::InProgress,
                StageState::WaitingToJoin,
                StageState::ToDo,
                StageState::Done,
            ],
            "Conversation 9 is the one being held, and stage 02 is the stage it is: the \
             stage in flight beside it is nobody's hold",
        );
    }

    /// And a server **holding nothing** reads *in progress* for the same stage, which
    /// is exactly what the sidebar's own label does.
    ///
    /// The register is a task of this process rather than anything stored, so a
    /// server that has just come back is holding nothing at all: such a stage reads
    /// *in progress* again until the resume takes it up and finds it held a second
    /// time. The two agreeing is the point of them being one register.
    #[test]
    fn a_server_holding_nothing_reads_the_same_stage_in_progress() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let record = on_it([("02", 9)]);

        assert_eq!(
            states(&repo.lists_holding(&record, &HashSet::new()))[1],
            StageState::InProgress,
            "nothing is held, so nothing is waiting to join",
        );
        assert_eq!(
            states(&repo.lists_with(&record))[1],
            StageState::InProgress,
            "which is what a reading handed no register at all says too",
        );
    }

    /// And a held stage whose Conversation has **stopped** reads *halted*: a
    /// Conversation that has stopped is being held by nothing, whatever a register
    /// this process has not swept says.
    #[test]
    fn a_held_stage_whose_conversation_has_stopped_reads_halted() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        assert_eq!(
            states(&repo.lists_holding(&halted_on_it([("02", 9)]), &HashSet::from([9])))[1],
            StageState::Halted,
            "halted wins: what a reader does about it is go and look at that \
             Conversation",
        );
    }

    /// And the pane says *waiting to join* exactly where the card does, off the one
    /// register: a pane saying a stage was in progress while the card that opened it
    /// said the stage was waiting to join would be two readings of one hold.
    #[test]
    fn the_pane_says_a_stage_is_waiting_to_join_exactly_as_the_card_does() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let record = on_it([("01", 7), ("02", 9)]);
        let held = HashSet::from([9]);

        let pane = repo
            .opened_holding("mvp", &record, &held)
            .expect("there is a roadmap to open");

        assert_eq!(
            pane.stages
                .iter()
                .map(|stage| stage.state.clone())
                .collect::<Vec<_>>(),
            states(&repo.lists_holding(&record, &held)),
        );
        assert_eq!(pane.stages[1].state, StageState::WaitingToJoin);
    }

    /// The pane says the same thing about a stage as the card does, off the same
    /// record: they are one Conversation's two views of one roadmap, and a pane
    /// that disagreed with the card that opened it would be two readings.
    #[test]
    fn the_pane_says_where_each_stage_is_exactly_as_the_card_does() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let record = record([
            ("mvp", "01", store::StageStanding::Settled),
            ("mvp", "02", store::StageStanding::InFlight),
            ("mvp", "03", store::StageStanding::Abandoned),
        ]);

        let pane = repo
            .opened_with("mvp", &record)
            .expect("there is a roadmap to open");

        assert_eq!(
            pane.stages
                .iter()
                .map(|stage| stage.state.clone())
                .collect::<Vec<_>>(),
            states(&repo.lists_with(&record)),
        );
    }

    /// And the card says the same thing about a stage on the roadmap's own
    /// Timeline as on that stage's, which is what reading the record rather than
    /// the boxes buys.
    ///
    /// Two Worktrees of one Repo, holding `ROADMAP.md` as each of them last saw
    /// it: the roadmap's own branch was cut before any stage finished and has
    /// nothing ticked, and stage 02's branch ticked itself off at its own finish.
    /// The boxes disagree; the record does not, so the cards do not either.
    #[test]
    fn the_card_says_the_same_thing_on_the_roadmaps_timeline_as_on_a_stages() {
        let planner = Repo::with(&[]);
        planner.write("mvp", FOUR);

        let stage = Repo::with(&[]);
        stage.write("mvp", &FOUR.replace("- [ ] 02", "- [x] 02"));

        let record = record([
            ("mvp", "01", store::StageStanding::Settled),
            ("mvp", "02", store::StageStanding::InFlight),
        ]);

        assert_eq!(
            states(&planner.lists_with(&record)),
            states(&stage.lists_with(&record)),
            "the tick stage 02 wrote on its own branch says its tasks are done \
             rather than that it settled, and the record is what knows the \
             difference",
        );
    }

    /// And every row of the card carries **which Conversation** the stage is,
    /// wherever the record holds one: the row leads there, and a stage the record
    /// knows nothing about leads nowhere.
    ///
    /// Every standing there is, because every one of them is a Conversation the
    /// reader can go and look at — a settled stage's is where its pull request and
    /// its review are, and an abandoned one's is what was walked away from. Only
    /// the stage with no row at all has nothing to name.
    #[test]
    fn every_row_names_the_conversation_the_record_holds_for_the_stage() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        assert_eq!(
            conversations(&repo.lists_with(&store::StageStandings::from_rows([
                ("mvp", "01", store::StageStanding::Settled, false, 7),
                ("mvp", "02", store::StageStanding::InFlight, false, 9),
                ("mvp", "03", store::StageStanding::Abandoned, false, 11),
            ]))),
            [Some(7), Some(9), Some(11), None],
            "the three the record has rows for lead to their own Conversations, \
             and stage 04 — which only a ticked box speaks for — leads nowhere",
        );
    }

    /// And where a stage was **attempted twice**, the row leads to the Conversation
    /// its state is about: the record already says which of two standings to believe
    /// for one label, and the Conversation comes off that same row.
    #[test]
    fn a_row_leads_to_the_conversation_its_state_is_about() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR);

        let twice = store::StageStandings::from_rows([
            ("mvp", "01", store::StageStanding::Abandoned, false, 5),
            ("mvp", "01", store::StageStanding::InFlight, false, 8),
        ]);

        assert_eq!(states(&repo.lists_with(&twice))[0], StageState::InProgress);
        assert_eq!(
            conversations(&repo.lists_with(&twice))[0],
            Some(8),
            "in flight beats abandoned, so the row says *in progress* and leads to \
             the Conversation that is on it rather than to the one before it",
        );
    }

    /// And the card names the same Conversations on the roadmap's own Timeline as on
    /// a stage's, the two being the one reading in two places: the record is what
    /// both are drawn from, and the boxes the branches disagree about say nothing
    /// about which Conversation a stage is.
    #[test]
    fn the_card_names_the_same_conversations_on_both_timelines() {
        let planner = Repo::with(&[]);
        planner.write("mvp", FOUR);

        let stage = Repo::with(&[]);
        stage.write("mvp", &FOUR.replace("- [ ] 02", "- [x] 02"));

        let record = store::StageStandings::from_rows([
            ("mvp", "01", store::StageStanding::Settled, false, 7),
            ("mvp", "02", store::StageStanding::InFlight, false, 9),
        ]);

        assert_eq!(
            conversations(&planner.lists_with(&record)),
            conversations(&stage.lists_with(&record)),
        );
        assert_eq!(
            conversations(&planner.lists_with(&record)),
            [Some(7), Some(9), None, None],
        );
    }

    /// The states of one reading's one roadmap, in the roadmap's own order.
    #[track_caller]
    fn states(lists: &[StageListEvent]) -> Vec<StageState> {
        only_list(lists)
            .stages
            .iter()
            .map(|stage| stage.state.clone())
            .collect()
    }

    /// And the Conversations it names, in that same order.
    #[track_caller]
    fn conversations(lists: &[StageListEvent]) -> Vec<Option<i64>> {
        only_list(lists)
            .stages
            .iter()
            .map(|stage| stage.conversation)
            .collect()
    }

    /// The one roadmap a reading about one roadmap came back with.
    #[track_caller]
    fn only_list(lists: &[StageListEvent]) -> &StageListEvent {
        let [list] = lists else {
            panic!("this reading should have come back with one roadmap: {lists:?}");
        };

        list
    }

    /// One *waiting on*, by the labels it names.
    #[track_caller]
    fn behind(stages: &[&str]) -> StageState {
        StageState::WaitingOn {
            stages: stages.iter().map(|named| (*named).to_owned()).collect(),
        }
    }

    /// A stage of a **declaring** roadmap that has not started says which stages it
    /// is standing behind, in place of the *to do* that says nothing.
    ///
    /// [`DECLARED`] with a record holding nothing, which is the roadmap as it reads
    /// the moment it lands: 01 and 02 stand on nothing and are the two that could
    /// start, 03 stands on 02, and 04 stands on 01 and 03 both — so the card says
    /// what each of the other two is behind rather than lining all four up as work
    /// to do.
    #[test]
    fn a_stage_of_a_declaring_roadmap_says_which_stages_it_is_waiting_on() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        assert_eq!(
            states(&repo.lists()),
            [
                StageState::ToDo,
                StageState::ToDo,
                behind(&["02"]),
                behind(&["01", "03"]),
            ],
            "a root has nothing to wait on, and the two that stand on stages say \
             which ones",
        );
    }

    /// A root says it is **waiting on the roadmap** while the roadmap's own
    /// Conversation has not settled — any roadmap's, declaring or not — and goes
    /// back to *to do* once it has.
    #[test]
    fn a_root_says_it_is_waiting_on_the_roadmap_while_the_roadmap_is_reviewed() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let reviewing =
            store::StageStandings::default().with_planner("mvp", store::StageStanding::InFlight);

        assert_eq!(
            states(&repo.lists_with(&reviewing)),
            [
                StageState::WaitingOnTheRoadmap,
                StageState::WaitingOnTheRoadmap,
                behind(&["02"]),
                behind(&["01", "03"]),
            ],
        );

        let settled =
            store::StageStandings::default().with_planner("mvp", store::StageStanding::Settled);

        assert_eq!(
            states(&repo.lists_with(&settled)),
            states(&repo.lists()),
            "a settled roadmap reads as one with no Conversation behind it",
        );

        repo.write("mvp", UNTICKED);

        assert_eq!(
            states(&repo.lists_with(&reviewing)),
            [
                StageState::WaitingOnTheRoadmap,
                StageState::ToDo,
                StageState::ToDo,
            ],
            "an undeclared roadmap's first stage is its root",
        );
    }

    /// And the pane says it too, off the same reading: the section's heading and the
    /// contents line beside it are the card's row one level deeper.
    #[test]
    fn the_pane_says_what_a_stage_is_waiting_on_exactly_as_the_card_does() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let pane = repo.opened("mvp").expect("there is a roadmap to open");

        assert_eq!(
            pane.stages
                .iter()
                .map(|stage| stage.state.clone())
                .collect::<Vec<_>>(),
            states(&repo.lists()),
        );
    }

    /// Only the ones that have **not settled**, which is what makes this a state
    /// rather than the declaration said again: what a stage stands on does not move
    /// as the roadmap runs, and what it is still behind does.
    ///
    /// Stage 04 stands on 01 and 03 throughout. With 01 settled it is behind 03
    /// alone; with both settled it is behind nothing and reads *to do* — which is a
    /// stage waiting for a place or halted for itself rather than for a neighbour.
    #[test]
    fn it_names_only_the_stages_that_have_not_settled_yet() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let settled = |labels: &[&str]| {
            record(
                labels
                    .iter()
                    .map(|label| ("mvp", *label, store::StageStanding::Settled))
                    .collect::<Vec<_>>(),
            )
        };

        assert_eq!(
            states(&repo.lists_with(&settled(&["01"])))[3],
            behind(&["03"]),
            "01 has settled, so what 04 is behind is 03 alone",
        );

        assert_eq!(
            states(&repo.lists_with(&settled(&["01", "02", "03"])))[3],
            StageState::ToDo,
            "and with both of them settled 04 is waiting on no stage at all",
        );
    }

    /// A stage the record has something to say about is where the record says it is,
    /// whatever its line stands on: *waiting on* replaces *to do* rather than
    /// standing in front of the states that come off the record.
    #[test]
    fn a_stage_the_record_speaks_for_is_not_waiting_on_anything() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        assert_eq!(
            states(&repo.lists_with(&record([
                ("mvp", "03", store::StageStanding::InFlight),
                ("mvp", "04", store::StageStanding::Abandoned),
            ]))),
            [
                StageState::ToDo,
                StageState::ToDo,
                StageState::InProgress,
                StageState::Halted,
            ],
            "03 stands on 02 and somebody is on it anyway, and 04 was walked away \
             from",
        );
    }

    /// And an **undeclared** roadmap's unstarted stages go on reading *to do*.
    ///
    /// Such a roadmap is scheduled as each stage standing on the one before it — see
    /// [`ready`] — but that is the scheduler's reading of silence rather than
    /// anything the roadmap says, and *waiting on 01* about a line that declares
    /// nothing would be Verkstead putting a declaration in the human's mouth.
    #[test]
    fn every_unstarted_stage_of_an_undeclared_roadmap_still_reads_to_do() {
        let repo = Repo::with(&[]);
        repo.write("mvp", UNTICKED);

        assert_eq!(
            states(&repo.lists()),
            [StageState::ToDo, StageState::ToDo, StageState::ToDo],
            "nothing here declares anything, so nothing here is waiting on \
             anything either",
        );
    }

    /// A ready stage its **own roadmap** has no place for reads *waiting for a
    /// place*.
    ///
    /// [`DECLARED`] with stage 01 in flight and a roadmap that runs one stage at a
    /// time: 02 stands on nothing and could start this moment, and what holds it
    /// is the place 01 has. The two above it are behind stages rather than behind
    /// the machine, and go on saying so.
    #[test]
    fn a_ready_stage_its_roadmaps_places_are_taken_is_waiting_for_a_place() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let record = record([("mvp", "01", store::StageStanding::InFlight)]);

        assert_eq!(
            states(&repo.lists_with_places(&record, &HashSet::new(), places(1, 4, 1))),
            [
                StageState::InProgress,
                StageState::WaitingForAPlace,
                behind(&["02"]),
                behind(&["01", "03"]),
            ],
            "02 is ready and this roadmap's one place is taken, so what it is \
             waiting for is a place rather than a stage",
        );

        assert_eq!(
            states(&repo.lists_with_places(&record, &HashSet::new(), in_sequence(4, 1))),
            [
                StageState::InProgress,
                StageState::WaitingForAPlace,
                behind(&["02"]),
                behind(&["01", "03"]),
            ],
            "and a roadmap whose stages run in sequence reads exactly the same: \
             the word is the state and which of the two holds it is the Timeline's \
             to say",
        );
    }

    /// And one the **server** has no place for reads the same word, which is the
    /// whole of *one word for both limits*: which of the two is biting is on the
    /// Timeline of the Conversation that held it, and a card's row has no room for
    /// it.
    ///
    /// Nothing of this roadmap is in flight and it may run three at once, so its
    /// own places are all free: what holds its two roots is every place on the
    /// machine being taken by Conversations of some other kind.
    #[test]
    fn a_ready_stage_the_servers_places_are_taken_is_waiting_for_a_place_too() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        assert_eq!(
            states(&repo.lists_with_places(
                &store::StageStandings::default(),
                &HashSet::new(),
                places(3, 4, 4),
            )),
            [
                StageState::WaitingForAPlace,
                StageState::WaitingForAPlace,
                behind(&["02"]),
                behind(&["01", "03"]),
            ],
            "both roots are ready and the machine is full, and the two that stand \
             on stages are waiting on work rather than on the machine",
        );
    }

    /// The two are told apart, which is the distinction that earns this its own
    /// word: a stage waiting on a dependency waits on work, and a stage waiting for
    /// a place waits on the machine.
    ///
    /// Stage 04 of [`DECLARED`] stands on 01 and 03 throughout, and the server is
    /// full throughout. With 03 unsettled it is behind a stage and never reads
    /// *waiting for a place*; with both settled it is ready and never reads
    /// *waiting on*.
    #[test]
    fn a_stage_behind_a_stage_is_never_waiting_for_a_place_and_the_other_way_about() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let full = places(3, 4, 4);

        let settled = |labels: &[&str]| {
            record(
                labels
                    .iter()
                    .map(|label| ("mvp", *label, store::StageStanding::Settled))
                    .collect::<Vec<_>>(),
            )
        };

        assert_eq!(
            states(&repo.lists_with_places(&settled(&["01", "02"]), &HashSet::new(), full))[3],
            behind(&["03"]),
            "03 has not settled, so what 04 waits on is a stage however full the \
             machine is",
        );

        assert_eq!(
            states(&repo.lists_with_places(&settled(&["01", "02", "03"]), &HashSet::new(), full))
                [3],
            StageState::WaitingForAPlace,
            "and with every stage it stands on settled it waits on the machine \
             alone",
        );
    }

    /// And **raising either limit** moves such a stage out of the state with
    /// nothing else about the reading changing, both of them being read off
    /// Settings as they stand.
    #[test]
    fn raising_either_limit_moves_a_stage_out_of_waiting_for_a_place() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let record = record([("mvp", "01", store::StageStanding::InFlight)]);

        let state =
            |places| states(&repo.lists_with_places(&record, &HashSet::new(), places))[1].clone();

        assert_eq!(
            state(places(1, 4, 1)),
            StageState::WaitingForAPlace,
            "one stage of this roadmap at a time, and 01 is it",
        );
        assert_eq!(
            state(places(2, 4, 1)),
            StageState::ToDo,
            "a roadmap raised to two has a place for 02, and nothing else moved",
        );

        assert_eq!(
            state(places(3, 4, 4)),
            StageState::WaitingForAPlace,
            "and with room on the roadmap it is the machine that is full",
        );
        assert_eq!(
            state(places(3, 5, 4)),
            StageState::ToDo,
            "a server raised to five has a place for it, and nothing else moved",
        );
    }

    /// Where more stages are ready than there are places, **the lowest-numbered
    /// take them** and the rest wait — which is the scheduler's own order, so the
    /// card says which of them will go first.
    #[test]
    fn the_lowest_numbered_ready_stages_take_the_places_and_the_rest_wait() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR_DECLARED_ROOTS);

        assert_eq!(
            states(&repo.lists_with_places(
                &store::StageStandings::default(),
                &HashSet::new(),
                places(3, 4, 3),
            )),
            [
                StageState::ToDo,
                StageState::WaitingForAPlace,
                StageState::WaitingForAPlace,
                StageState::WaitingForAPlace,
            ],
            "four roots and one place between them: 01 has it, and the three \
             behind it are waiting on the machine",
        );
    }

    /// An **undeclared** roadmap's ready stage waits for a place like any other,
    /// unlike *waiting on*, which only a declaring roadmap ever says.
    ///
    /// The silence is the scheduler's reading rather than the roadmap's, so saying
    /// *waiting on 01* would be putting a declaration in the human's mouth — but a
    /// place is the machine's fact rather than the roadmap's, and such a roadmap
    /// gone quiet is the one most likely to read as forgotten.
    #[test]
    fn an_undeclared_roadmaps_ready_stage_waits_for_a_place_too() {
        let repo = Repo::with(&[]);
        repo.write("mvp", UNTICKED);

        assert_eq!(
            states(&repo.lists_with_places(
                &store::StageStandings::default(),
                &HashSet::new(),
                places(3, 4, 4),
            )),
            [
                StageState::WaitingForAPlace,
                StageState::ToDo,
                StageState::ToDo,
            ],
            "01 is the one this roadmap would start and the machine is full; the \
             two behind it stand on stages that have not settled and say nothing \
             they were not told",
        );
    }

    /// And the pane says *waiting for a place* exactly where the card does, off the
    /// one reading and the one count of the places.
    #[test]
    fn the_pane_says_a_stage_is_waiting_for_a_place_exactly_as_the_card_does() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);

        let record = record([("mvp", "01", store::StageStanding::InFlight)]);
        let places = places(1, 4, 1);

        let pane = repo
            .opened_with_places("mvp", &record, &HashSet::new(), places)
            .expect("there is a roadmap to open");

        assert_eq!(
            pane.stages
                .iter()
                .map(|stage| stage.state.clone())
                .collect::<Vec<_>>(),
            states(&repo.lists_with_places(&record, &HashSet::new(), places)),
        );
        assert_eq!(pane.stages[1].state, StageState::WaitingForAPlace);
    }

    /// A roadmap is this Conversation's whether the session has committed it
    /// yet or not: what the branch has written to is the question, and the
    /// commit is a step of the writing rather than the whole of it.
    #[test]
    fn a_roadmap_is_the_branchs_written_or_committed() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);

        assert_eq!(repo.lists().len(), 1, "written and not yet committed");

        repo.commit();

        assert_eq!(repo.lists().len(), 1, "and committed");
    }

    /// The whole of Q2: a repository keeps its finished roadmaps, and a
    /// Conversation that never touched one is not about it.
    #[test]
    fn a_roadmap_this_branch_never_touched_is_not_pinned() {
        let repo = Repo::with(&[("public-release", "# Public release\n\n- [x] 01: Done\n")]);

        assert!(repo.lists().is_empty(), "nothing of this branch's");

        repo.write("mvp", MVP);

        assert_eq!(
            repo.lists()
                .iter()
                .map(|list| list.name.clone())
                .collect::<Vec<_>>(),
            ["mvp"],
            "and only the one it wrote",
        );
    }

    /// Including one it did not write but did change: ticking a stage off is
    /// how a roadmap moves, and the Conversation that ticked it is about it.
    #[test]
    fn a_roadmap_this_branch_only_ticked_is_pinned() {
        let repo = Repo::with(&[("mvp", MVP)]);

        assert!(repo.lists().is_empty());

        repo.write("mvp", &MVP.replace("- [ ] 03", "- [x] 03"));

        assert_eq!(repo.lists().len(), 1);
        assert_eq!(repo.lists()[0].stages[2].state, StageState::Done);
    }

    #[test]
    fn a_worktree_with_no_roadmaps_pins_no_stage_list() {
        let repo = Repo::with(&[]);

        assert!(repo.lists().is_empty());
    }

    /// A directory of briefs and no index is not a roadmap: the entries are
    /// read from `ROADMAP.md`, and there is nothing to draw without it.
    #[test]
    fn a_directory_without_an_index_is_not_a_roadmap() {
        let repo = Repo::with(&[]);
        let directory = repo.path().join(ROADMAPS).join("mvp");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("01-workbench.md"), "# a stage\n").unwrap();

        assert!(repo.lists().is_empty());
    }

    #[test]
    fn an_index_with_no_stages_in_it_is_nothing_to_pin() {
        let repo = Repo::with(&[]);
        repo.write("mvp", "# MVP roadmap\n\nNothing staged yet.\n");

        assert!(repo.lists().is_empty());
    }

    #[test]
    fn only_numbered_checkboxes_are_stages() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [ ] not a stage at all\n\
             - [ ] 01: A stage\n\
             - a plain bullet\n",
        );

        let lists = repo.lists();

        assert_eq!(lists[0].stages.len(), 1);
        assert_eq!(lists[0].stages[0].title, "A stage");
    }

    #[test]
    fn an_index_with_no_heading_is_still_a_roadmap() {
        let repo = Repo::with(&[]);
        repo.write("mvp", "- [ ] 01: A stage\n");

        let lists = repo.lists();

        assert_eq!(lists[0].name, "mvp");
        assert_eq!(lists[0].title, "");
        assert_eq!(lists[0].stages.len(), 1);
    }

    /// The card says which stages there are; the pane says what each of them is
    /// for. Both are one reading of the roadmap, so the entries line up.
    #[test]
    fn the_pane_holds_one_section_per_stage_in_the_roadmaps_own_order() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.brief("mvp", "01-workbench.md", "# 1. Workbench\n");

        let pane = repo.opened("mvp").expect("there is a roadmap to open");

        assert_eq!(pane.name, "mvp");
        assert_eq!(pane.title, "MVP roadmap");
        assert_eq!(
            pane.stages
                .iter()
                .map(|stage| (
                    stage.number.as_str(),
                    stage.title.as_str(),
                    stage.state.clone()
                ))
                .collect::<Vec<_>>(),
            [
                ("01", "Workbench", StageState::Done),
                ("02", "Grilling", StageState::Done),
                ("03", "Implementation", StageState::ToDo),
            ]
        );
    }

    /// The one place this parts company with a backlog: a stage's brief stays
    /// where it is for ever, so a done stage has a document like any other and
    /// the box beside it is the whole of what says it is finished.
    #[test]
    fn a_done_stage_carries_its_brief_all_the_same() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.brief(
            "mvp",
            "01-workbench.md",
            "# 1. Workbench\n\nThree panes, read from `docs/design/`.\n",
        );

        let pane = repo.opened("mvp").unwrap();
        let html = pane.stages[0].html.as_deref().expect("that file is there");

        assert_eq!(pane.stages[0].state, StageState::Done);
        assert!(
            html.contains("<h1>1. Workbench</h1>"),
            "rendered as markdown, like every other document on this wire: {html}",
        );
        assert!(html.contains("<code>docs/design/</code>"), "{html}");
    }

    /// A brief is found by the number its name leads with rather than by the
    /// link the entry carries — the number is what the roadmap turns on, and a
    /// link is a string out of a file in a repository.
    #[test]
    fn a_brief_is_found_by_its_number_rather_than_by_the_link() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            "# MVP roadmap\n\n- [ ] 01: Workbench — [brief](../../../escape.md)\n",
        );
        repo.brief("mvp", "01-workbench.md", "# 1. Workbench\n");

        let pane = repo.opened("mvp").unwrap();

        assert!(
            pane.stages[0]
                .html
                .as_deref()
                .unwrap()
                .contains("<h1>1. Workbench</h1>"),
            "the file beside the index, whatever the link says",
        );
    }

    /// A stage the roadmap names a brief for that nobody wrote. Nothing to draw,
    /// and the pane says so in words rather than leaving a gap.
    #[test]
    fn a_stage_whose_brief_is_not_there_has_nothing_to_draw() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.brief("mvp", "01-workbench.md", "\n   \n");

        let pane = repo.opened("mvp").unwrap();

        assert_eq!(
            pane.stages[0].html, None,
            "a file left behind with nothing in it is the same as no file",
        );
        assert_eq!(pane.stages[2].html, None, "and one that was never written");
    }

    /// What each line declares, drawn only where the roadmap declares at all.
    ///
    /// A roadmap written before there was anything to declare has prose after
    /// the link — `— landed, and replaced by 04` is in this repository — and a
    /// word following an `on` in prose is not a platform somebody typed wrong.
    /// So the file is judged before any line of it is read for a declaration,
    /// and such a roadmap is drawn exactly as it always was.
    #[test]
    fn an_undeclared_roadmaps_prose_is_not_read_as_a_declaration() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md) — waits on the API landing\n\
             - [ ] 02: Grilling — [brief](02-grilling.md)\n",
        );

        let pane = repo.opened("mvp").unwrap();

        assert!(
            pane.stages
                .iter()
                .all(|stage| stage.stands_on.is_none() && stage.platform.is_none()),
            "not one line of it declares, so none of it is read as one: {:?}",
            pane.stages,
        );

        // And a roadmap that declares badly still shows what its lines say: the
        // refusal is what names the fault, and the pane is where the human goes
        // to see the line that holds it.
        let declaring = Repo::with(&[]);
        declaring.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md) — no dependencies\n\
             - [ ] 02: Grilling — [brief](02-grilling.md) — after 01 — on freebsd\n",
        );

        let pane = declaring.opened("mvp").unwrap();

        assert_eq!(pane.stages[0].stands_on, Some(Vec::new()));
        assert_eq!(pane.stages[1].platform.as_deref(), Some("freebsd"));
    }

    /// The device a stage is on, wherever that is not here: off the record's
    /// tombstone rather than the line, so a stage moved by hand names its device
    /// as one the platform placed does, and a stage here says nothing more.
    #[test]
    fn the_pane_names_the_device_a_stage_is_on() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md) — no dependencies\n\
             - [ ] 02: Grilling — [brief](02-grilling.md) — after 01 — on windows\n\
             - [ ] 03: Implementation — [brief](03-implementation.md) — after 01\n",
        );

        let record = store::StageStandings::from_rows([
            ("mvp", "01", store::StageStanding::Settled, false, 1),
            ("mvp", "02", store::StageStanding::InFlight, false, 2),
            ("mvp", "03", store::StageStanding::InFlight, false, 3),
        ])
        .with_device(2, "nuc-win")
        .with_device(3, "studio");

        let pane = repo.opened_with("mvp", &record).unwrap();

        assert_eq!(
            pane.stages[0].device, None,
            "a stage here says nothing more"
        );
        assert_eq!(pane.stages[1].platform.as_deref(), Some("windows"));
        assert_eq!(pane.stages[1].device.as_deref(), Some("nuc-win"));
        assert_eq!(
            pane.stages[2].platform, None,
            "one with no platform, moved by hand,",
        );
        assert_eq!(pane.stages[2].device.as_deref(), Some("studio"));
    }

    /// The renderer in the page is loaded for the pane rather than for a stage,
    /// so the flag is asked of all of them at once.
    #[test]
    fn a_diagram_in_any_stage_brief_is_what_the_pane_draws_with() {
        let plain = Repo::with(&[]);
        plain.write("mvp", MVP);
        plain.brief("mvp", "01-workbench.md", "Just words.\n");

        assert!(!plain.opened("mvp").unwrap().diagrams);

        let drawn = Repo::with(&[]);
        drawn.write("mvp", MVP);
        drawn.brief(
            "mvp",
            "03-implementation.md",
            "```mermaid\nflowchart LR\n  in --> out\n```\n",
        );
        let pane = drawn.opened("mvp").unwrap();

        assert!(pane.diagrams);
        assert!(
            pane.stages[2]
                .html
                .as_deref()
                .unwrap()
                .contains("<pre class=\"mermaid\">"),
            "held for the renderer in the page rather than drawn here",
        );
    }

    /// The ways there is nothing to open, which are the ways there is nothing to
    /// draw a card for — and the name being checked against them is what keeps a
    /// path out of a URL from being joined onto anything.
    #[test]
    fn a_name_this_branch_has_not_written_to_is_nothing_to_open() {
        let repo = Repo::with(&[("mvp", MVP)]);

        assert!(
            repo.opened("mvp").is_none(),
            "a roadmap this branch never touched is not this Conversation's",
        );

        repo.write("public-release", MVP);

        assert!(repo.opened("public-release").is_some());
        assert!(repo.opened("mvp").is_none());
        assert!(repo.opened("..").is_none());
        assert!(repo.opened("../../etc").is_none());

        // And a roadmap this branch did write to whose index plans nothing,
        // which is a heading over nothing in either place it would be drawn.
        repo.write("empty", "# Nothing planned yet\n");

        assert!(repo.opened("empty").is_none());
    }

    /// The formats are the repository's rather than Verkstead's, so the proof
    /// is a roadmap nobody wrote for this test: Verkstead's own, written by
    /// `/to-roadmap` on a workstation and kept up to date by hand ever since.
    ///
    /// A roadmap written by either has to be readable by the other, which is
    /// the whole reason the staging fork writes what it writes — see
    /// [`crate::skills`].
    #[test]
    fn the_repositorys_own_roadmaps_read_back() {
        let roadmaps = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(ROADMAPS);

        for name in ["mvp", "public-release"] {
            let list = roadmap(
                &roadmaps.join(name),
                &store::StageStandings::default(),
                &HashSet::new(),
                all_free(),
            )
            .unwrap_or_else(|| panic!("{name} should read back as a stage list"));

            assert_eq!(list.name, name);
            assert!(
                list.title.to_lowercase().contains("roadmap"),
                "{name} names itself in its heading: {:?}",
                list.title,
            );
            assert!(
                list.stages.len() > 1,
                "{name} has stages in it: {:?}",
                list.stages,
            );

            for stage in &list.stages {
                assert!(
                    stage.number.chars().all(|c| c.is_ascii_digit()),
                    "a stage is numbered as the roadmap writes it: {stage:?}",
                );
                assert!(
                    !stage.title.is_empty() && !stage.title.contains("[brief]"),
                    "and titled without the link to its brief: {stage:?}",
                );
            }
        }
    }

    /// And the fallback, which is the number alone: a brief whose name is
    /// nothing but its number has no slug to put after it, and the number is the
    /// one thing every entry of every roadmap has.
    #[test]
    fn a_brief_with_no_slug_is_worked_on_its_number_alone() {
        let stage = Stage {
            roadmap: "mvp".to_owned(),
            label: "04".to_owned(),
            title: "Wrap-up".to_owned(),
            brief_path: "docs/roadmaps/mvp/04.md".to_owned(),
            brief: "# 04.\n".to_owned(),
            platform: None,
        };

        assert_eq!(stage.branch(), "roadmaps/mvp/04");
        assert_eq!(stage.former_branch(), "mvp/04");
    }

    /// Only the proper prefixes are asked about, which for a stage branch is
    /// two names and no more — and the branch itself is not one of them. Whether
    /// *it* is there is clause 4's question, and it is a different answer: a
    /// stage already under way rather than a name to go and move.
    #[test]
    fn a_branch_is_never_in_its_own_way() {
        let repo = Repo::with(&[]);

        assert_eq!(
            in_the_way(repo.path(), "roadmaps/mvp/03-implementation"),
            None,
            "a repository with no branch on that path has nothing in the way",
        );

        repo.branch("roadmaps/mvp/03-implementation");

        assert_eq!(
            in_the_way(repo.path(), "roadmaps/mvp/03-implementation"),
            None,
            "and the stage's own branch is not something standing in front of it",
        );
    }

    /// A roadmap with three stages in it and none of them ticked, which is what a
    /// branch cut before any of them finished holds: whether each of them is done
    /// is the record's to say here, and the boxes say nothing.
    const UNTICKED: &str = "\
# MVP roadmap

- [ ] 01: Workbench — [brief](01-workbench.md)
- [ ] 02: Grilling — [brief](02-grilling.md)
- [ ] 03: Implementation — [brief](03-implementation.md)
";

    /// And the same four stages declaring what they stand on, in the shape of the
    /// roadmap that built this: 01 and 02 stand on nothing and are reorderable with
    /// each other, 03 stands on 02, and 04 waits for both 01 and 03.
    ///
    /// Which is what a declaring roadmap is for: the lowest unticked box is never
    /// the answer here unless 01 is what is ready.
    const DECLARED: &str = "\
# MVP roadmap

- [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies
- [ ] 02: Grilling — [brief](02-grilling.md) — no dependencies
- [ ] 03: Implementation — [brief](03-implementation.md) — after 02
- [ ] 04: Wrap-up — [brief](04-wrap-up.md) — after 01, 03
";

    /// And four stages of it standing on nothing at all, which is a roadmap with
    /// more ready at once than any machine here has places for: what decides which
    /// of them start is the places rather than the roadmap's shape.
    const FOUR_DECLARED_ROOTS: &str = "\
# MVP roadmap

- [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies
- [ ] 02: Grilling — [brief](02-grilling.md) — no dependencies
- [ ] 03: Implementation — [brief](03-implementation.md) — no dependencies
- [ ] 04: Wrap-up — [brief](04-wrap-up.md) — no dependencies
";

    /// What Verkstead's record says about the stages of this Repo's roadmaps.
    ///
    /// Nothing stopped, which is what the readings this feeds care about: whether
    /// a stage halted is the card's question rather than theirs — see
    /// [`halted`], which is where a record with a stop in it is built.
    ///
    /// And every row says Conversation `0`, which is nobody's: what the
    /// Conversation is asked about is whether this server is holding it, and
    /// nothing is held anywhere these are used — see [`on_it`], which names them.
    fn record<'a>(
        rows: impl IntoIterator<Item = (&'a str, &'a str, store::StageStanding)>,
    ) -> store::StageStandings {
        store::StageStandings::from_rows(
            rows.into_iter()
                .map(|(roadmap, label, standing)| (roadmap, label, standing, false, 0)),
        )
    }

    /// And the same with the stage's Conversation **stopped**, which is the other
    /// half of what the card is told: a stage in flight whose run has stopped is
    /// halted rather than in progress.
    fn halted<'a>(
        rows: impl IntoIterator<Item = (&'a str, &'a str, store::StageStanding)>,
    ) -> store::StageStandings {
        store::StageStandings::from_rows(
            rows.into_iter()
                .map(|(roadmap, label, standing)| (roadmap, label, standing, true, 0)),
        )
    }

    /// Four stages standing on nothing, which is more roots than one roadmap has
    /// places: what the limit is read off.
    const FOUR_ROOTS: &str = "\
# MVP roadmap

- [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies
- [ ] 02: Grilling — [brief](02-grilling.md) — no dependencies
- [ ] 03: Implementation — [brief](03-implementation.md) — no dependencies
- [ ] 04: Wrap-up — [brief](04-wrap-up.md) — no dependencies
";

    /// The ready stages come back lowest number first, and a declaring roadmap can
    /// have several of them: 01 and 02 stand on nothing, so both may start.
    ///
    /// The order is what decides which of them start where there are more than
    /// places — see [`a_ready_stage_beyond_the_roadmaps_places_waits_and_says_so`]
    /// — so it is the reading's own and is asserted here.
    #[test]
    fn the_ready_stages_of_a_declaring_roadmap_come_back_lowest_first() {
        let Ready::Stages { lowest, rest, .. } =
            ready("mvp", DECLARED, &store::StageStandings::default(), "")
        else {
            panic!("both roots of this roadmap may start");
        };

        assert_eq!(lowest.label, "01");
        assert_eq!(
            rest.iter().map(|entry| entry.label).collect::<Vec<_>>(),
            ["02"],
            "and 03 stands on 02, which has not settled",
        );
    }

    /// A stage that stands on no other stage stands on **the roadmap's own
    /// Conversation**: while that Conversation's wrap-up is in flight — its review
    /// still going, its checks still running — no root of the roadmap is ready,
    /// declaring or not.
    #[test]
    fn no_root_is_ready_while_the_roadmaps_own_conversation_is_in_flight() {
        let reviewing =
            store::StageStandings::default().with_planner("mvp", store::StageStanding::InFlight);

        for list in [DECLARED, UNTICKED] {
            assert_eq!(
                ready("mvp", list, &reviewing, ""),
                Ready::InFlight,
                "nothing of a roadmap starts before the roadmap is reviewed",
            );
        }

        // And another roadmap's Conversation holds nothing of this one.
        let elsewhere = store::StageStandings::default()
            .with_planner("public-release", store::StageStanding::InFlight);

        assert!(matches!(
            ready("mvp", UNTICKED, &elsewhere, ""),
            Ready::Stages { lowest, .. } if lowest.label == "01",
        ));
    }

    /// And once it has settled — or where it was closed before it ever wrapped up,
    /// or where no Conversation wrote the roadmap at all — the roots are ready
    /// exactly as they were before any of this.
    #[test]
    fn the_roots_are_ready_once_the_roadmaps_own_conversation_has_settled() {
        let standings = [
            Some(store::StageStanding::Settled),
            Some(store::StageStanding::Abandoned),
            None,
        ];

        for standing in standings {
            let record = match standing {
                Some(standing) => store::StageStandings::default().with_planner("mvp", standing),
                None => store::StageStandings::default(),
            };

            let Ready::Stages { lowest, rest, .. } = ready("mvp", DECLARED, &record, "") else {
                panic!("both roots of this roadmap may start with the roadmap {standing:?}");
            };

            assert_eq!(lowest.label, "01");
            assert_eq!(
                rest.iter().map(|entry| entry.label).collect::<Vec<_>>(),
                ["02"],
            );
        }
    }

    /// The hold is on roots alone: a stage standing on a settled stage is ready
    /// whatever the roadmap's own Conversation is doing, it having been settled by
    /// the time anything settled above it.
    #[test]
    fn the_roadmaps_own_conversation_holds_only_the_stages_that_stand_on_nothing() {
        let record = store::StageStandings::from_rows([(
            "mvp",
            "02",
            store::StageStanding::Settled,
            false,
            7,
        )])
        .with_planner("mvp", store::StageStanding::InFlight);

        let Ready::Stages { lowest, rest, .. } = ready("mvp", DECLARED, &record, "") else {
            panic!("03 stands on 02, which has settled");
        };

        assert_eq!(lowest.label, "03");
        assert!(rest.is_empty(), "and 01 is a root, held on the roadmap");
    }

    /// And an undeclared roadmap has one ready stage at most, whatever the record
    /// says: each stage stands on the one before it, so the one below the lowest
    /// unticked box has to have settled before anything above it is ready.
    #[test]
    fn an_undeclared_roadmap_has_one_ready_stage_at_most() {
        let Ready::Stages { lowest, rest, .. } =
            ready("mvp", UNTICKED, &store::StageStandings::default(), "")
        else {
            panic!("the first stage of it stands on nothing");
        };

        assert_eq!(lowest.label, "01");
        assert!(
            rest.is_empty(),
            "02 stands on 01, which nothing says has settled: {:?}",
            rest.iter().map(|entry| entry.label).collect::<Vec<_>>(),
        );
    }

    /// And a roadmap that declares badly has nothing ready at all, with the fault
    /// in the words the judgement refuses it in.
    ///
    /// Refused rather than repaired, and never read in order instead: what the
    /// reading answers is what stops every start, and where that sentence is said
    /// is each of the three readings' own.
    #[test]
    fn a_roadmap_that_declares_badly_has_nothing_ready() {
        let Ready::Misdeclared(why) = ready(
            "mvp",
            "# MVP roadmap\n\n\
             - [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies\n\
             - [ ] 02: Grilling — [brief](02-grilling.md)\n",
            &store::StageStandings::default(),
            "",
        ) else {
            panic!("a declaration on one line and not the other is refused");
        };

        assert!(
            why.contains("mvp") && why.contains("02"),
            "which roadmap, and which line to go and read: {why:?}",
        );
    }

    /// What says a roadmap Conversation chose a roadmap: its branch created one.
    ///
    /// Uncommitted first, which is what a session part-way through its work
    /// leaves, and then committed, which is where it ends up. The answer is the
    /// same either way — a roadmap is created once, and committing it is not a
    /// second creation.
    #[test]
    fn a_branch_that_wrote_one_roadmap_created_one() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.brief("mvp", "03-implementation.md", "# 03.\n");

        assert_eq!(
            repo.created(),
            BTreeSet::from(["mvp".to_owned()]),
            "untracked, which is the roadmap before the commit lands",
        );

        repo.commit();

        assert_eq!(
            repo.created(),
            BTreeSet::from(["mvp".to_owned()]),
            "and added against the base commit, which is it afterwards",
        );
    }

    /// Two roadmaps written in one go are two efforts planned together, and
    /// there is nothing to prefer between them. Both come back, and the caller
    /// records neither.
    #[test]
    fn a_branch_that_wrote_two_roadmaps_created_two() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.write(
            "public-release",
            "# Public release roadmap\n\n- [ ] 01: Packaging — [brief](01-packaging.md)\n",
        );

        assert_eq!(
            repo.created(),
            BTreeSet::from(["mvp".to_owned(), "public-release".to_owned()]),
        );
    }

    /// And a roadmap this branch only amended is a roadmap somebody else
    /// planned: touched, and created by nobody here.
    ///
    /// The index was there at the base commit, so however much of it this branch
    /// rewrote — a box ticked, a stage annotated, a brief added beside it —
    /// nothing on this branch created a roadmap.
    #[test]
    fn a_branch_that_only_amended_a_roadmap_created_none() {
        let repo = Repo::with(&[("mvp", MVP)]);

        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md)\n\
             - [x] 02: Grilling — [brief](02-grilling.md)\n\
             - [x] 03: Implementation — [brief](03-implementation.md)\n",
        );
        repo.brief("mvp", "03-implementation.md", "# 03.\n");

        assert_eq!(
            repo.touched(),
            BTreeSet::from(["mvp".to_owned()]),
            "the branch wrote to it, which is what the pinned list is drawn from",
        );

        assert!(
            repo.created().is_empty(),
            "and created none of it: the index was there before this branch was",
        );
    }

    /// Which of the roadmaps this branch has written to declares badly, in the
    /// judgement's own words and naming the roadmap it is about.
    ///
    /// The undeclared one is no fault — that is every roadmap written before any
    /// of this — and a directory under `docs/roadmaps/` with no index in it is
    /// nothing to judge, exactly as it is nothing to pin.
    #[test]
    fn a_roadmap_declaring_badly_is_named_and_a_directory_is_not() {
        let repo = Repo::with(&[]);

        repo.write("mvp", MVP);
        repo.brief("notes", "01-something.md", "# not a roadmap at all\n");

        assert_eq!(
            misdeclared(repo.path(), &repo.touched()),
            None,
            "a roadmap declaring nothing runs in order, and a directory is not a roadmap",
        );

        repo.write(
            "parallel-stages",
            "# Parallel stages\n\n\
             - [ ] 01: Reading — [brief](01-reading.md) — after 02\n\
             - [ ] 02: Scheduling — [brief](02-scheduling.md) — after 01\n",
        );

        let why = misdeclared(repo.path(), &repo.touched()).expect("a cycle is refused");

        assert!(why.contains("parallel-stages roadmap"), "{why}");
        assert!(why.contains("01 stands on 02"), "{why}");
    }

    /// And the same mechanism read the way adoption has to read it: out of a git
    /// directory at a commit, there being no Worktree anywhere in that path.
    ///
    /// A file that is only in the working tree is not one a commit holds, which
    /// is the whole difference between the two readings and worth asserting: the
    /// stage adoption starts works against the commit, not against whatever the
    /// human's checkout happens to be showing.
    #[test]
    fn the_stacking_mechanism_reads_out_of_a_commit_too() {
        let repo = Repo::with(&[]);
        repo.workflow(
            "# Git workflow\n\n## Review process\n\n\
             ### Finish sequence\n\nPush it.\n\n\
             ### Stacking roadmap stages\n\n`gh stack init <predecessor> <new>`\n",
        );

        assert!(
            !stacks_at(repo.path(), &repo.tip()),
            "written and not committed is nothing the commit holds",
        );

        repo.commit();

        assert!(
            stacks_at(repo.path(), &repo.tip()),
            "and committed, it is what the commit records",
        );
    }

    /// A roadmap that already exists, with something left to do and nobody on
    /// it: the whole of what adoption is for, and the shape of the notice.
    #[test]
    fn a_roadmap_with_a_startable_next_stage_is_abandoned() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        let abandoned = repo.abandoned();

        assert_eq!(abandoned.len(), 1);
        assert_eq!(abandoned[0].title, "MVP roadmap");
        assert_eq!(abandoned[0].stage.roadmap, "mvp");
        assert_eq!(
            abandoned[0].stage.label, "03",
            "the lowest-numbered unchecked stage, which is the roadmap's own order",
        );
        assert_eq!(abandoned[0].stage.title, "Implementation");
        assert_eq!(
            abandoned[0].stage.brief_path,
            "docs/roadmaps/mvp/03-implementation.md",
        );
        assert_eq!(abandoned[0].stage.brief, "# 03. Implementation\n");
        assert_eq!(
            abandoned[0].stage.branch(),
            "roadmaps/mvp/03-implementation",
            "adopting it takes the stage's own name, as the unattended start does",
        );
    }

    /// Read at the commit and not off the checkout: a roadmap somebody is
    /// part-way through writing is not one there is anything to adopt.
    #[test]
    fn a_roadmap_that_is_only_written_is_not_abandoned() {
        let repo = Repo::with(&[]);
        repo.write("mvp", MVP);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");

        assert!(repo.abandoned().is_empty(), "nothing is committed");

        repo.commit();

        assert_eq!(repo.abandoned().len(), 1, "and now it is");
    }

    /// Clause 1. A roadmap that finished is not abandoned — it is done, and its
    /// directory stays where it is as the record of what it was.
    #[test]
    fn a_roadmap_with_every_box_ticked_is_not_abandoned() {
        let repo = Repo::with(&[(
            "mvp",
            "# MVP roadmap\n\n- [x] 01: Workbench — [brief](01-workbench.md)\n",
        )]);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();

        assert!(repo.abandoned().is_empty());
    }

    /// And neither is a directory whose index plans nothing, which is not a
    /// roadmap at all.
    #[test]
    fn an_index_with_no_stages_in_it_is_not_a_roadmap_to_adopt() {
        let repo = Repo::with(&[("mvp", "# MVP roadmap\n\nNothing staged yet.\n")]);

        assert!(repo.abandoned().is_empty());
    }

    /// Clause 2. An entry pointing at a file nobody wrote is the human's to
    /// fix. Offering it would be offering to start a Conversation with no Brief.
    #[test]
    fn a_roadmap_whose_next_brief_is_missing_is_not_abandoned() {
        let repo = Repo::with(&[("mvp", MVP)]);

        assert!(
            repo.abandoned().is_empty(),
            "there is no 03-implementation.md at that commit",
        );

        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        assert_eq!(repo.abandoned().len(), 1);
    }

    /// Clause 3. The annotation is prose a human may have rewritten, so the
    /// branch in the backticks is the fact — and the fact is whether it is
    /// there.
    #[test]
    fn an_annotation_naming_a_branch_that_still_exists_stops_adoption() {
        let repo = Repo::with(&[(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md)\n\
             - [ ] 02: Grilling — [brief](02-grilling.md) *(in progress: `someone-elses`)*\n",
        )]);
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();
        repo.branch("someone-elses");

        assert!(
            repo.abandoned().is_empty(),
            "somebody is on `someone-elses`, so stage 02 is not there to take",
        );
    }

    /// And a note left over from an attempt that was itself abandoned does not
    /// stop it: the branch is the fact, and it is not there.
    #[test]
    fn an_annotation_whose_branch_is_gone_does_not_stop_adoption() {
        let repo = Repo::with(&[(
            "mvp",
            "# MVP roadmap\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md)\n\
             - [ ] 02: Grilling — [brief](02-grilling.md) *(in progress: `long-gone`)*\n",
        )]);
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let abandoned = repo.abandoned();

        assert_eq!(abandoned.len(), 1);
        assert_eq!(abandoned[0].stage.label, "02");
    }

    /// Clause 4. A branch by the stage's own name is a stage somebody — or some
    /// earlier run — has started already, whatever the roadmap's boxes say. The
    /// same rule the unattended start refuses by, applied before anything is
    /// offered.
    #[test]
    fn a_stage_whose_own_branch_is_taken_is_not_abandoned() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        assert_eq!(repo.abandoned().len(), 1, "nothing is on it yet");

        repo.branch("roadmaps/mvp/03-implementation");

        assert!(
            repo.abandoned().is_empty(),
            "`roadmaps/mvp/03-implementation` is taken, so stage 03 is under way somewhere",
        );
    }

    /// And clause 4 under the name the scheme gave a stage before `roadmaps/`
    /// went in front of it. A stage started last week is on a branch of that
    /// shape and nothing has renamed it, so a reading that asked only about the
    /// new name would offer a stage somebody is already working — and the
    /// unattended start would start it a second time.
    #[test]
    fn a_stage_taken_under_its_former_name_is_taken_still() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        repo.branch("mvp/03-implementation");

        assert!(
            repo.abandoned().is_empty(),
            "`mvp/03-implementation` is what stage 03 was called, and it is taken",
        );
        assert_eq!(repo.startable("mvp"), Startable::BranchTaken);
    }

    /// What is left of the collision this scheme is shaped around: a branch
    /// standing where a component of the stage's own path goes. Git keeps a
    /// branch as a file under `refs/heads/`, so it will not make
    /// `roadmaps/mvp/03-implementation` while `roadmaps` is a file — and what
    /// it refuses with goes to the server log rather than to the human.
    ///
    /// So the refusal names the branch. Nothing else in the reading can: the
    /// roadmap is fine, the brief is there, and the stage's own name is free.
    #[test]
    fn a_branch_in_the_stage_branchs_way_is_refused_by_name() {
        for blocker in ["roadmaps", "roadmaps/mvp"] {
            let repo = Repo::with(&[("mvp", MVP)]);
            repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
            repo.commit();

            assert_eq!(repo.abandoned().len(), 1, "nothing is in its way yet");

            repo.branch(blocker);

            assert_eq!(
                repo.startable("mvp"),
                Startable::BranchInTheWay {
                    by: blocker.to_owned(),
                },
                "`{blocker}` is a file where git needs a directory",
            );
            assert!(
                repo.abandoned().is_empty(),
                "so there is nothing to offer either: {blocker}",
            );
        }
    }

    /// And the whole point of the scheme: the roadmap's own Conversation branch
    /// is named for the roadmap, which is what a grilling session calls it, and
    /// it stays in the repository after the Conversation closes. Under the old
    /// shape that branch blocked every stage the roadmap planned, for good.
    #[test]
    fn a_roadmaps_own_branch_does_not_block_its_stages() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        repo.branch("mvp");

        let abandoned = repo.abandoned();

        assert_eq!(abandoned.len(), 1, "`mvp` is the roadmap's own branch");
        assert_eq!(
            abandoned[0].stage.branch(),
            "roadmaps/mvp/03-implementation",
            "which git will make while `mvp` is there, the two sharing no path",
        );
    }

    /// And what the roadmap's own name is in front of it for. A repository is
    /// full of branches somebody named for whatever they were doing, and one of
    /// them reading like a stage's brief says nothing whatever about that stage.
    /// Clause 4 turning on it would take the roadmap out of the notice and the
    /// unattended start would refuse it too — leaving a roadmap that could only
    /// be got going again by renaming a branch by hand.
    #[test]
    fn a_branch_that_merely_reads_like_a_stage_is_nothing_to_do_with_it() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        repo.branch("implementation");

        assert_eq!(
            repo.abandoned().len(),
            1,
            "`implementation` is somebody's own branch, not stage 03 of the mvp roadmap",
        );
        assert!(
            matches!(repo.startable("mvp"), Startable::Stage(_)),
            "so the press has a stage to start: {:?}",
            repo.startable("mvp"),
        );
    }

    /// A press is not held on the roadmap's own review: a root waiting on it is
    /// one the human may start, so the press — and the notice and the page that
    /// offer what it would start — has it to start, where a look would not.
    #[test]
    fn a_press_may_start_a_root_while_the_roadmap_is_being_reviewed() {
        let repo = Repo::with(&[("mvp", UNTICKED)]);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();

        let reviewing =
            store::StageStandings::default().with_planner("mvp", store::StageStanding::InFlight);

        assert_eq!(
            ready("mvp", UNTICKED, &reviewing, ""),
            Ready::InFlight,
            "a look would start nothing of it",
        );

        let Startable::Stage(abandoned) = repo.startable_with("mvp", &reviewing) else {
            panic!(
                "the press has a stage to start: {:?}",
                repo.startable_with("mvp", &reviewing),
            );
        };

        assert_eq!(abandoned.stage.label, "01");
    }

    /// The same four clauses, each answered by its own name — which is what the
    /// Adopt press hands the human, one job apiece rather than one shrug.
    #[test]
    fn a_roadmap_with_nothing_to_start_says_which_clause_refused_it() {
        let repo = Repo::with(&[
            ("mvp", MVP),
            (
                "finished",
                "# Finished roadmap\n\n- [x] 01: Done — [brief](01-done.md)\n",
            ),
            ("empty", "# Empty roadmap\n\nNothing staged yet.\n"),
            (
                "in-flight",
                "# In-flight roadmap\n\n\
                 - [ ] 01: Packaging — [brief](01-packaging.md) *(in progress: `packaging`)*\n",
            ),
            ("unlinked", "# Unlinked roadmap\n\n- [ ] 01: Nowhere\n"),
        ]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.brief("finished", "01-done.md", "# 01. Done\n");
        repo.brief("in-flight", "01-packaging.md", "# 01. Packaging\n");
        repo.commit();
        repo.branch("packaging");

        let startable = repo.startable("mvp");

        assert_eq!(
            startable
                .clone()
                .stage()
                .expect("stage 03 is there")
                .stage
                .label,
            "03",
        );

        assert_eq!(
            repo.startable("public-release"),
            Startable::NoRoadmap,
            "no roadmap by that name is at this commit",
        );
        assert_eq!(
            repo.startable("empty"),
            Startable::NoRoadmap,
            "and an index that plans nothing is a directory rather than a roadmap",
        );
        assert_eq!(repo.startable("finished"), Startable::Complete);
        assert_eq!(
            repo.startable("in-flight"),
            Startable::InFlight,
            "`packaging` is there, so somebody is on stage 01",
        );
        assert_eq!(
            repo.startable("unlinked"),
            Startable::NoBrief,
            "an entry that links to nothing has nothing to start from",
        );

        // Clause 2 the other way round: an entry that links to a brief nobody
        // wrote, which is the roadmap's own to fix.
        std::fs::remove_file(repo.path().join(ROADMAPS).join("in-flight/01-packaging.md")).unwrap();
        run(repo.path(), &["branch", "-D", "packaging"]);
        repo.commit();

        assert_eq!(repo.startable("in-flight"), Startable::NoBrief);

        // And clause 4, which is the one the roadmap says nothing about at all.
        repo.branch("roadmaps/mvp/03-implementation");

        assert_eq!(repo.startable("mvp"), Startable::BranchTaken);
    }

    /// And a roadmap that declares badly is a clause of its own, carrying the
    /// judgement's own sentence for the press to say.
    ///
    /// Not [`Startable::NoRoadmap`], which is what it used to be folded into:
    /// the roadmap is there and readable, and what is wrong with it is a line the
    /// human can go and fix. The notice and the page are unmoved either way —
    /// both keep only [`Startable::stage`], and there is none — so what this
    /// clause is for is the one path with somebody waiting on the answer.
    #[test]
    fn a_roadmap_that_declares_badly_refuses_with_the_fault_named() {
        let repo = Repo::with(&[(
            "mvp",
            "# MVP roadmap\n\n\
             - [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies\n\
             - [ ] 02: Grilling — [brief](02-grilling.md)\n",
        )]);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let startable = repo.startable("mvp");

        let Startable::Misdeclared { why } = &startable else {
            panic!(
                "a declaration on one line and not the other refuses the whole roadmap: {startable:?}"
            );
        };

        assert!(
            why.contains("mvp") && why.contains("02"),
            "which roadmap, and which line to go and read: {why:?}",
        );
        assert!(
            startable.clone().stage().is_none(),
            "so the notice and the page offer nothing off it either",
        );

        // And the same roadmap with the other line declaring too is a roadmap
        // something can run: nothing here is refusing a declaration for being one.
        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             - [ ] 01: Workbench — [brief](01-workbench.md) — no dependencies\n\
             - [ ] 02: Grilling — [brief](02-grilling.md) — after 01\n",
        );
        repo.commit();

        assert_eq!(
            repo.startable("mvp")
                .stage()
                .expect("stage 01 stands on nothing, so it may start")
                .stage
                .label,
            "01",
        );
    }

    /// Which is what keeps a stage currently mid-flight under Verkstead out of
    /// the list. Everything the stage writes on its own line rides on its own
    /// branch until its pull request merges — the annotation its plan commit puts
    /// there, and the tick its finish commit puts there later — so the
    /// default-tip read sees a roadmap that still has stage 03 open, and the
    /// branch is the only thing saying otherwise.
    #[test]
    fn what_a_stage_wrote_on_its_own_branch_is_invisible_at_the_default_tip() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        // The stage starts: a branch at its own name, and a plan commit on it
        // saying whose the stage is. Its box stays unticked until its own finish
        // commit, which rides on this branch too.
        repo.write(
            "mvp",
            &MVP.replace(
                "- [ ] 03: Implementation — [brief](03-implementation.md)",
                "- [ ] 03: Implementation — [brief](03-implementation.md) \
                 *(in progress: `implementation`)*",
            ),
        );
        repo.commit_on(
            "roadmaps/mvp/03-implementation",
            "chore: plan the implementation stage",
        );

        assert_eq!(
            at(repo.path(), &repo.tip(), "docs/roadmaps/mvp/ROADMAP.md",),
            Some(MVP.to_owned()),
            "the default branch has none of what the stage wrote",
        );
        assert!(
            repo.abandoned().is_empty(),
            "and the branch is what says the stage is already under way",
        );

        // The branch goes and nothing is running it, which is exactly the state
        // adoption is for.
        run(
            repo.path(),
            &["branch", "-D", "roadmaps/mvp/03-implementation"],
        );

        assert_eq!(repo.abandoned().len(), 1);
    }

    /// The whole of what changes visibly here. Stage 01 settled and nobody has
    /// merged it, so the tick is on that branch and the default branch's tip has
    /// nothing of it — and the branch holding it is the branch stage 01 was worked
    /// on, which is still there.
    ///
    /// Off the boxes alone the reading finds stage 01 unticked, finds its branch in
    /// the Repo and refuses: the roadmap that most needs carrying on is the one
    /// that offers nothing. With the record it offers stage 02, and the notice and
    /// the press name the same one.
    ///
    /// And the notice names stage 01's branch as the base. Both bases offer stage
    /// 02 — the default tip by the record, and the branch by its own ticked box —
    /// and only the branch holds stage 01's commits, so the reading that is behind
    /// gives way to the one that is not.
    #[test]
    fn a_stage_settled_on_an_unmerged_branch_leaves_the_stage_after_it_to_adopt() {
        let repo = Repo::with(&[]);
        repo.write("mvp", UNTICKED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        // Stage 01 is worked: a branch of its own, and its finish commit ticking
        // its own box riding on that branch until the pull request merges.
        repo.write(
            "mvp",
            &UNTICKED.replace("- [ ] 01: Workbench", "- [x] 01: Workbench"),
        );
        repo.commit_on("roadmaps/mvp/01-workbench", "chore: finish the workbench");

        assert_eq!(
            repo.startable("mvp"),
            Startable::BranchTaken,
            "off the boxes alone stage 01 is open and its branch is taken, \
             so the roadmap offers nothing at all",
        );

        let record = record([("mvp", "01", store::StageStanding::Settled)]);

        assert_eq!(
            repo.startable_with("mvp", &record)
                .stage()
                .expect("stage 01 settled, so stage 02 is the one to adopt")
                .stage
                .label,
            "02",
            "which is what the press starts",
        );

        assert_eq!(
            repo.abandoned_with(&record)
                .iter()
                .map(|abandoned| (abandoned.stage.label.as_str(), abandoned.behind))
                .collect::<Vec<_>>(),
            [("02", true)],
            "and this reading is behind: stage 01 is done by the record alone here, \
             its tick and its work both being on the branch below",
        );

        assert_eq!(
            notice(
                &repo.registered(),
                &record,
                RoadmapPlaces::SideBySide(AT_ONCE)
            )
            .expect("the Repo is holding a roadmap with a stage to adopt")
            .roadmaps
            .iter()
            .map(|roadmap| (
                roadmap.name.as_str(),
                roadmap.stage.as_str(),
                roadmap.base.as_str(),
            ))
            .collect::<Vec<_>>(),
            [("mvp", "02", "roadmaps/mvp/01-workbench")],
            "so the notice draws stage 02 off the branch holding stage 01's work \
             rather than off the default tip, which does not hold it: both bases \
             offer the stage and only one of them can build on what it stands on",
        );
    }

    /// A stage the record says is in flight is refused as in flight — by the
    /// record, rather than by an annotation naming a branch that still exists.
    ///
    /// Which is the refusal that was unreachable here before: a stage Verkstead
    /// started is on a branch of its own from the moment it starts, and the
    /// annotation saying whose it is rides on that branch with it, so at the
    /// default branch's tip the only thing that knew was clause 4. The press told
    /// the human their branch was taken where what was true is that somebody is on
    /// the stage.
    #[test]
    fn a_stage_the_record_says_is_in_flight_is_refused_as_in_flight() {
        let repo = Repo::with(&[]);
        repo.write("mvp", UNTICKED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();

        let on_it = record([("mvp", "01", store::StageStanding::InFlight)]);

        assert_eq!(
            repo.startable_with("mvp", &on_it),
            Startable::InFlight,
            "somebody is on stage 01, and the press says so by name",
        );
        assert_eq!(
            notice(
                &repo.registered(),
                &on_it,
                RoadmapPlaces::SideBySide(AT_ONCE)
            ),
            None,
            "so the Repo is holding nothing to adopt",
        );

        // And the annotation is still the fallback for a stage the record says
        // nothing about, a record holding rows for other stages included: every
        // stage started between ADR-0017 and the label being written down is one of
        // those, and the annotation naming its branch is all there is to go on.
        repo.write(
            "mvp",
            &UNTICKED.replace(
                "- [ ] 02: Grilling — [brief](02-grilling.md)",
                "- [ ] 02: Grilling — [brief](02-grilling.md) *(in progress: `somebody-elses`)*",
            ),
        );
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();
        repo.branch("somebody-elses");

        assert_eq!(
            repo.startable_with(
                "mvp",
                &record([("mvp", "01", store::StageStanding::Settled)])
            ),
            Startable::InFlight,
            "stage 01 settled, and stage 02 is annotated on a branch that is there",
        );
    }

    /// And what the adoption offers of a declaring roadmap is the lowest stage that
    /// **may start**, which is not the lowest unticked box: a stage somebody is on
    /// no longer takes the whole roadmap out of the notice, because a stage standing
    /// on nothing beside it may still start.
    ///
    /// The rule the **Stage runner** keeps a copy of, which is what keeps the
    /// two saying one thing about one roadmap.
    #[test]
    fn the_adoption_offers_the_lowest_stage_of_a_declaring_roadmap_that_may_start() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let Startable::Stage(abandoned) = repo.startable_with(
            "mvp",
            &record([("mvp", "01", store::StageStanding::InFlight)]),
        ) else {
            panic!("stage 02 stands on nothing, so somebody being on 01 does not hold it up");
        };

        assert_eq!(abandoned.stage.label, "02");
        assert!(
            abandoned.beside.is_empty(),
            "and nothing beside it: 01 is somebody's, and 03 and 04 stand on what \
             has not settled",
        );

        // And with both roots taken there is nothing to offer: 03 stands on 02 and
        // 04 on 01 and 03, so nothing may start until one of the two settles —
        // which is the roadmap holding its breath rather than the roadmap complete.
        assert_eq!(
            repo.startable_with(
                "mvp",
                &record([
                    ("mvp", "01", store::StageStanding::InFlight),
                    ("mvp", "02", store::StageStanding::InFlight),
                ]),
            ),
            Startable::InFlight,
        );
    }

    /// And where a declaring roadmap has two stages ready it offers **both**: the
    /// press starts every ready stage there is a place for, so the notice and the
    /// page name every ready stage there is a place for.
    ///
    /// The lowest is the one the Conversation doing the pressing becomes, which is
    /// why it is kept apart from the rest — and the rest are in the roadmap's own
    /// order behind it.
    #[test]
    fn the_adoption_offers_every_ready_stage_of_a_declaring_roadmap() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let Startable::Stage(abandoned) = repo.startable("mvp") else {
            panic!("01 and 02 stand on nothing, so both of them may start");
        };

        assert_eq!(abandoned.stage.label, "01");
        assert_eq!(
            abandoned
                .beside
                .iter()
                .map(|stage| stage.label.as_str())
                .collect::<Vec<_>>(),
            ["02"],
            "and 02 starts beside it, 03 and 04 standing on what has not settled",
        );

        // The brief is read for each of them, the same way it is read for the
        // lowest: what starts beside the first is started from its own document.
        assert_eq!(abandoned.beside[0].brief, "# 02. Grilling\n");
        assert_eq!(
            abandoned.beside[0].brief_path,
            "docs/roadmaps/mvp/02-grilling.md",
        );

        // And the notice says so too, this being one reading behind both.
        assert_eq!(
            repo.waiting()
                .iter()
                .map(|roadmap| (
                    roadmap.stage.clone(),
                    roadmap
                        .beside
                        .iter()
                        .map(|stage| stage.label.clone())
                        .collect::<Vec<_>>(),
                ))
                .collect::<Vec<_>>(),
            [("01".to_owned(), vec!["02".to_owned()])],
        );
    }

    /// And only as many of them as the roadmap has **places**: the press starts
    /// every ready stage up to `at_once.roadmap_stages`, so the row names every
    /// ready stage up to it.
    ///
    /// A roadmap run one at a time offers its lowest and nothing beside it, which
    /// is what the setting is for — and a roadmap whose every place is held by a
    /// stage somebody is on offers nothing at all, however many of its lines are
    /// ready.
    #[test]
    fn the_adoption_offers_no_more_stages_than_the_roadmap_has_places() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let Startable::Stage(one_at_a_time) =
            repo.startable_running("mvp", &store::StageStandings::default(), 1)
        else {
            panic!("01 may start whatever the limit is");
        };

        assert_eq!(one_at_a_time.stage.label, "01");
        assert!(
            one_at_a_time.beside.is_empty(),
            "one place, and the stage the Conversation becomes has taken it",
        );

        // And a stage somebody is on is holding one of them, so a roadmap run two
        // at a time with 01 under way has one place left and offers 02 alone.
        let Startable::Stage(one_left) = repo.startable_running(
            "mvp",
            &record([("mvp", "01", store::StageStanding::InFlight)]),
            2,
        ) else {
            panic!("02 stands on nothing, so it may start beside whoever is on 01");
        };

        assert_eq!(one_left.stage.label, "02");
        assert!(one_left.beside.is_empty());

        // And with that one place taken too there is nothing to offer: what this
        // roadmap is waiting for is one of them to settle, which is the same answer
        // as a roadmap with nothing ready.
        assert_eq!(
            repo.startable_running(
                "mvp",
                &record([("mvp", "01", store::StageStanding::InFlight)]),
                1,
            ),
            Startable::InFlight,
        );
    }

    /// And *Continue a roadmap* is clamped the same way **in sequence**: the press
    /// starts the one lowest-numbered ready stage rather than every ready stage.
    ///
    /// The press stands in for whatever would otherwise have started them, so what
    /// it starts is what a settle would have — and a roadmap run one stage at a
    /// time has a settle start one. See ADR-0031.
    #[test]
    fn the_adoption_offers_one_stage_of_a_roadmap_in_sequence() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let Startable::Stage(abandoned) =
            repo.startable_in_sequence("mvp", &store::StageStandings::default())
        else {
            panic!("01 stands on nothing, so it may start whichever way the roadmap runs");
        };

        assert_eq!(abandoned.stage.label, "01");
        assert!(
            abandoned.beside.is_empty(),
            "and 02 is not offered beside it, ready though it is",
        );

        // And the one place a roadmap in sequence has is held by the stage in
        // flight the same way a limit of one is, so there is nothing to offer: what
        // it is waiting for is that stage to settle.
        assert_eq!(
            repo.startable_in_sequence(
                "mvp",
                &record([("mvp", "01", store::StageStanding::InFlight)]),
            ),
            Startable::InFlight,
        );
    }

    /// A stage of the rest that cannot be started is left out rather than refusing
    /// the press: what the row offers is what pressing does, and a sibling whose
    /// brief nobody has written yet is no reason to withhold the stage beside it.
    ///
    /// The lowest is not treated that way — it is what the Conversation itself
    /// becomes, so what is wrong with it is said by name, which is what the four
    /// clauses above are for.
    #[test]
    fn a_stage_beside_the_lowest_that_cannot_start_is_left_out_of_the_offer() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();

        let Startable::Stage(abandoned) = repo.startable("mvp") else {
            panic!("stage 01's own brief is there, so the press has something to start");
        };

        assert_eq!(abandoned.stage.label, "01");
        assert!(
            abandoned.beside.is_empty(),
            "02 is ready and names a brief nobody wrote, so it is not offered — \
             and 01 is offered all the same",
        );

        // And a branch somebody is already on takes it out of the offer the same
        // way, that being the clause the lowest is refused by name for.
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();
        repo.branch("roadmaps/mvp/02-grilling");

        let Startable::Stage(taken) = repo.startable("mvp") else {
            panic!("stage 01's own branch is free");
        };

        assert!(taken.beside.is_empty());
    }

    /// And the place a stage left out would have had goes to the ready stage
    /// behind it, which is the **Stage runner**'s rule read off the other
    /// reading.
    ///
    /// Four roots and three places, with the brief of the second one nobody wrote.
    /// Taking the places before the clauses rather than after them would offer two
    /// of the three the roadmap is allowed and leave 04 unoffered with a place
    /// standing free — so the press would start fewer stages than the settle that
    /// stands in for it would.
    #[test]
    fn a_stage_left_out_of_the_offer_leaves_its_place_to_the_next() {
        let repo = Repo::with(&[]);
        repo.write("mvp", FOUR_ROOTS);

        for (label, slug) in [
            ("01", "workbench"),
            ("03", "implementation"),
            ("04", "wrap-up"),
        ] {
            repo.brief(
                "mvp",
                &format!("{label}-{slug}.md"),
                &format!("# {label}. {slug}\n"),
            );
        }

        repo.commit();

        let Startable::Stage(abandoned) = repo.startable("mvp") else {
            panic!("stage 01's own brief is there, so the press has something to start");
        };

        assert_eq!(abandoned.stage.label, "01");
        assert_eq!(
            abandoned
                .beside
                .iter()
                .map(|stage| stage.label.as_str())
                .collect::<Vec<_>>(),
            ["03", "04"],
            "02 names a brief nobody wrote and is left out, and the place it would \
             have had goes to 04",
        );
    }

    /// A stage whose Conversation was closed before it ever wrapped up did not
    /// settle, and what it left behind is a branch: that branch is what refuses it,
    /// exactly as it did before there was a record. Reopening abandoned work is
    /// nobody's business here.
    #[test]
    fn an_abandoned_stage_is_still_refused_by_the_branch_it_left_behind() {
        let repo = Repo::with(&[]);
        repo.write("mvp", UNTICKED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();
        repo.branch("roadmaps/mvp/01-workbench");

        let record = record([("mvp", "01", store::StageStanding::Abandoned)]);

        assert_eq!(
            repo.startable_with("mvp", &record),
            Startable::BranchTaken,
            "the record says it did not settle, and its branch is still there",
        );

        // And with that branch gone there is nothing to refuse it: an abandoned
        // stage is left to whatever its box says, which is exactly how the boxes
        // alone answered for it.
        run(repo.path(), &["branch", "-D", "roadmaps/mvp/01-workbench"]);

        assert_eq!(
            repo.startable_with("mvp", &record)
                .stage()
                .expect("nothing is on stage 01 any more")
                .stage
                .label,
            "01",
        );
    }

    /// And the annotation still speaks for an abandoned stage, which is the one
    /// way an unwanted row is silenced in the repository other than the box.
    ///
    /// The record saying a Conversation was closed part-way through says nothing
    /// about whether anybody is on the stage now — so somebody carrying that work
    /// on by hand, on a branch of their own, says so where the score is kept, and
    /// it is heeded exactly as it is for a stage the record has never heard of.
    #[test]
    fn an_abandoned_stage_somebody_annotated_is_left_to_them() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            &UNTICKED.replace(
                "- [ ] 01: Workbench — [brief](01-workbench.md)",
                "- [ ] 01: Workbench — [brief](01-workbench.md) *(in progress: `tobi/workbench`)*",
            ),
        );
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();
        repo.branch("tobi/workbench");

        // The stage's own branch is gone — the attempt Verkstead abandoned left
        // nothing standing — so clause 4 has nothing to refuse it by.
        assert_eq!(
            repo.startable_with(
                "mvp",
                &record([("mvp", "01", store::StageStanding::Abandoned)])
            ),
            Startable::InFlight,
            "somebody is on it on a branch of their own, and the line says so",
        );
    }

    /// One notice per Repo, with its roadmaps inside — and none at all for a
    /// Repo with nothing to adopt.
    #[test]
    fn a_repos_notice_carries_its_roadmaps_and_nothing_else() {
        let repo = Repo::with(&[
            ("mvp", MVP),
            (
                "public-release",
                "# Public release roadmap\n\n- [ ] 01: Packaging — [brief](01-packaging.md)\n",
            ),
            (
                "finished",
                "# Finished roadmap\n\n- [x] 01: Done — [brief](01-done.md)\n",
            ),
        ]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.brief("public-release", "01-packaging.md", "# 01. Packaging\n");
        repo.brief("finished", "01-done.md", "# 01. Done\n");
        repo.commit();

        let notice = notice_of(&store::Repo {
            id: 7,
            path: repo.path().to_owned(),
            name: "verkstead".to_owned(),
            default_branch: "main".to_owned(),
            author: None,
        })
        .expect("two of its roadmaps have a stage to start");

        assert_eq!(notice.repo_id, 7);
        assert_eq!(notice.repo, "verkstead");
        assert_eq!(
            notice
                .roadmaps
                .iter()
                .map(|roadmap| (
                    roadmap.name.as_str(),
                    roadmap.title.as_str(),
                    roadmap.stage.as_str(),
                    roadmap.stage_title.as_str(),
                ))
                .collect::<Vec<_>>(),
            [
                ("mvp", "MVP roadmap", "03", "Implementation"),
                (
                    "public-release",
                    "Public release roadmap",
                    "01",
                    "Packaging",
                ),
            ],
            "the finished one is not among them",
        );
    }

    /// A roadmap staged on a branch whose pull request is still open is on that
    /// branch and nowhere else, so the default tip cannot see it — and it is
    /// exactly the effort somebody wants carried on. It comes back named with
    /// the branch it was found on, which is what the press fixes the base to.
    #[test]
    fn a_roadmap_on_an_unmerged_branch_is_waiting_too() {
        let repo = Repo::with(&[]);
        repo.write(
            "missing-roles",
            "# Missing roles roadmap\n\n\
             - [x] 01: Project config — [brief](01-project-config.md)\n\
             - [ ] 02: Grant filters — [brief](02-grant-filters.md)\n",
        );
        repo.brief("missing-roles", "02-grant-filters.md", "# 02.\n");
        repo.commit_on(
            "tobi/missing-roles",
            "docs: stage the missing-roles roadmap",
        );

        let waiting = repo.waiting();

        assert_eq!(
            waiting
                .iter()
                .map(|roadmap| (
                    roadmap.name.as_str(),
                    roadmap.stage.as_str(),
                    roadmap.base.as_str(),
                ))
                .collect::<Vec<_>>(),
            [("missing-roles", "02", "tobi/missing-roles")],
            "found on the branch that holds it, and named with it",
        );
    }

    /// And once that branch merges the default tip holds it, which is the
    /// cheaper reading and the one that needs no base fixed. The branch is not
    /// read at all then — merged is the whole of what keeps this affordable —
    /// so the row that survives is the default's.
    #[test]
    fn a_roadmap_the_default_branch_has_swallowed_needs_no_base() {
        let repo = Repo::with(&[]);
        repo.write(
            "missing-roles",
            "# Missing roles roadmap\n\n- [ ] 01: Project config — [brief](01-config.md)\n",
        );
        repo.brief("missing-roles", "01-config.md", "# 01.\n");
        repo.commit();

        // The same commits, on a branch of its own as well as on the default.
        repo.branch("tobi/missing-roles");

        let waiting = repo.waiting();

        assert_eq!(waiting.len(), 1, "one roadmap, drawn once: {waiting:?}");
        assert_eq!(waiting[0].name, "missing-roles");
        assert_eq!(
            waiting[0].base, "",
            "off the default branch, which is the base a Conversation takes anyway",
        );
    }

    /// Two branches offering the same stage of the same roadmap is one piece of
    /// work, and it is drawn once. The default branch's reading is the one kept:
    /// it is the base that needs no fixing.
    #[test]
    fn the_same_stage_offered_twice_is_drawn_once() {
        let repo = Repo::with(&[]);
        repo.write(
            "mvp",
            "# MVP roadmap\n\n- [ ] 01: Workbench — [brief](01-workbench.md)\n",
        );
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.commit();

        // A branch that has moved on from the default tip, carrying the same
        // roadmap with the same stage left to start.
        std::fs::write(repo.path().join("elsewhere.md"), "# something else\n").unwrap();
        repo.commit_on("somebody/else", "chore: something else entirely");

        let waiting = repo.waiting();

        assert_eq!(waiting.len(), 1, "one stage, one row: {waiting:?}");
        assert_eq!(
            waiting[0].base, "",
            "and the default branch's reading of it"
        );
    }

    #[test]
    fn a_repo_with_nothing_to_adopt_has_no_notice() {
        let repo = Repo::with(&[(
            "mvp",
            "# MVP roadmap\n\n- [x] 01: Workbench — [brief](01-workbench.md)\n",
        )]);

        assert_eq!(
            notice_of(&store::Repo {
                id: 1,
                path: repo.path().to_owned(),
                name: "verkstead".to_owned(),
                default_branch: "main".to_owned(),
                author: None,
            }),
            None,
        );
    }

    /// The notice reads the default branch as origin holds it, so a roadmap
    /// somebody pushed is offered on a checkout that has never pulled it.
    ///
    /// Which is what the page and the press read too — offering a roadmap here
    /// and judging it against another ref there would be a button that refused
    /// itself. No fetch of its own: this is drawn for every registered Repo on
    /// every read of the sidebar, and origin's copy as the last fetch left it is
    /// what the two of them freshen before they act.
    #[test]
    fn a_notice_reads_the_default_branch_as_origin_holds_it() {
        let repo = Repo::with(&[]);

        // The roadmap is committed on origin and nowhere else: this checkout's
        // own `main` has never held it.
        let elsewhere = tempfile::tempdir().unwrap();
        let upstream = elsewhere.path().join("upstream");

        run(
            elsewhere.path(),
            &[
                "clone",
                &repo.path().to_string_lossy(),
                &upstream.to_string_lossy(),
            ],
        );
        run(
            &upstream,
            &["config", "user.email", "test@verkstead.invalid"],
        );
        run(&upstream, &["config", "user.name", "Verkstead Test"]);

        write(&upstream, "mvp", MVP);
        std::fs::write(
            upstream.join(ROADMAPS).join("mvp/03-implementation.md"),
            "# 03. Implementation\n",
        )
        .unwrap();
        run(&upstream, &["add", "-A"]);
        run(&upstream, &["commit", "-m", "docs: the roadmap"]);

        run(
            repo.path(),
            &["remote", "add", "origin", &upstream.to_string_lossy()],
        );
        run(repo.path(), &["fetch", "--quiet", "origin"]);

        let notice = notice_of(&store::Repo {
            id: 1,
            path: repo.path().to_owned(),
            name: "verkstead".to_owned(),
            default_branch: "main".to_owned(),
            author: None,
        })
        .expect("origin holds a roadmap with a stage left to start");

        assert_eq!(
            notice
                .roadmaps
                .iter()
                .map(|roadmap| (roadmap.name.as_str(), roadmap.stage.as_str()))
                .collect::<Vec<_>>(),
            [("mvp", "03")],
        );
    }

    /// A Repo whose default branch resolves to nothing has nothing to read, and
    /// says nothing rather than failing the list.
    #[test]
    fn a_repo_with_no_such_default_branch_says_nothing() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        assert_eq!(
            notice_of(&store::Repo {
                id: 1,
                path: repo.path().to_owned(),
                name: "verkstead".to_owned(),
                default_branch: "trunk".to_owned(),
                author: None,
            }),
            None,
        );
    }

    #[test]
    fn a_listed_path_names_the_roadmap_it_indexes() {
        assert_eq!(indexed("docs/roadmaps/mvp/ROADMAP.md"), Some("mvp"));
        assert_eq!(indexed("docs/roadmaps/mvp/01-workbench.md"), None);
        assert_eq!(indexed("docs/roadmaps/mvp/old/ROADMAP.md"), None);
        assert_eq!(indexed("docs/roadmaps/ROADMAP.md"), None);
        assert_eq!(indexed("docs/design/verkstead.md"), None);
    }

    #[test]
    fn an_annotation_names_whatever_is_in_its_backticks() {
        assert_eq!(annotating("*(in progress: `wrap-up`)*"), Some("wrap-up"));
        assert_eq!(
            annotating("*(started on `feature/x` last week)*"),
            Some("feature/x")
        );
        assert_eq!(annotating(""), None);
        assert_eq!(annotating("*(in progress)*"), None);
        assert_eq!(annotating("*(in progress: `unclosed)*"), None);
        assert_eq!(annotating("*(in progress: ``)*"), None);
    }

    #[test]
    fn a_path_names_the_roadmap_its_directory_is() {
        assert_eq!(named("docs/roadmaps/mvp/ROADMAP.md"), Some("mvp"));
        assert_eq!(named("docs/roadmaps/mvp/01-workbench.md"), Some("mvp"));
        assert_eq!(named("docs/roadmaps/README.md"), None);
        assert_eq!(named("docs/roadmaps/"), None);
        assert_eq!(named("docs/design/verkstead.md"), None);
    }

    /// What an adopting Conversation's page is drawn from, with no base
    /// override: the roadmap named, and the stage that is next at the default
    /// branch's tip.
    #[tokio::test]
    async fn an_adoption_page_names_the_stage_that_is_next_at_the_default_tip() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        let store = tempfile::tempdir().unwrap();
        let pool = empty_store(&store).await;

        let view = adopting(
            &pool,
            repo.registered(),
            Credential::host(),
            None,
            "mvp".to_owned(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
        .await;

        assert_eq!(view.roadmap, "mvp");
        assert_eq!(view.title, "MVP roadmap");

        let stage = view.stage.expect("that stage is startable");
        assert_eq!(stage.label, "03");
        assert_eq!(stage.title, "Implementation");
        assert_eq!(stage.brief_path, "docs/roadmaps/mvp/03-implementation.md");
        assert_eq!(
            stage.branch, "roadmaps/mvp/03-implementation",
            "the stage's own name, as the unattended start names one",
        );
        assert!(
            view.beside.is_empty(),
            "and nothing beside it: an undeclared roadmap runs in order, \
             so it has one stage ready at a time",
        );
    }

    /// And a declaring roadmap's page names every stage the press would start,
    /// rather than the lowest of them.
    ///
    /// The page and the notice are one reading, so what the pane says the press
    /// would do is what pressing does — and the stage the pressed Conversation
    /// itself becomes is the one kept apart from the rest.
    #[tokio::test]
    async fn an_adoption_page_names_every_stage_the_press_would_start() {
        let repo = Repo::with(&[]);
        repo.write("mvp", DECLARED);
        repo.brief("mvp", "01-workbench.md", "# 01. Workbench\n");
        repo.brief("mvp", "02-grilling.md", "# 02. Grilling\n");
        repo.commit();

        let store = tempfile::tempdir().unwrap();
        let pool = empty_store(&store).await;

        let view = adopting(
            &pool,
            repo.registered(),
            Credential::host(),
            None,
            "mvp".to_owned(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
        .await;

        assert_eq!(
            view.stage.expect("stage 01 stands on nothing").label,
            "01",
            "the stage this Conversation becomes",
        );
        assert_eq!(
            view.beside
                .iter()
                .map(|stage| (stage.label.as_str(), stage.branch.as_str()))
                .collect::<Vec<_>>(),
            [("02", "roadmaps/mvp/02-grilling")],
            "and the one that starts beside it, on a branch of its own",
        );
    }

    /// The base override is where it reads, so a commit the roadmap says
    /// something else at is answered by the stage that is next *there* rather
    /// than by the one the default branch is up to.
    #[tokio::test]
    async fn an_adoption_page_reads_the_stage_at_whatever_the_base_says() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.brief("mvp", "04-wrap-up.md", "# 04. Wrap-up\n");
        repo.commit();

        // Where the roadmap stood before the implementation stage ticked itself
        // off — which is what an unmerged predecessor's tip is a case of.
        let before = repo.tip();

        repo.write(
            "mvp",
            "# MVP roadmap\n\n\
             Turns this askance clone into Verkstead.\n\n\
             ## Stages\n\n\
             - [x] 01: Workbench — [brief](01-workbench.md)\n\
             - [x] 02: Grilling — [brief](02-grilling.md)\n\
             - [x] 03: Implementation — [brief](03-implementation.md)\n\
             - [ ] 04: Wrap-up — [brief](04-wrap-up.md)\n",
        );
        repo.commit();

        let store = tempfile::tempdir().unwrap();
        let pool = empty_store(&store).await;

        let at_tip = adopting(
            &pool,
            repo.registered(),
            Credential::host(),
            None,
            "mvp".to_owned(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
        .await;
        assert_eq!(
            at_tip.stage.expect("that stage is startable").label,
            "04",
            "with no override, the default branch's tip is what is read",
        );

        let earlier = adopting(
            &pool,
            repo.registered(),
            Credential::host(),
            Some(before),
            "mvp".to_owned(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
        .await;
        assert_eq!(
            earlier.stage.expect("that stage is startable").label,
            "03",
            "read at the base the human named, where 03 is still open",
        );
    }

    /// Everything that can be wrong with a roadmap at a commit comes back the
    /// same way: the roadmap is still what is being adopted, and there is no
    /// stage under it. Which of them it was is the press's to say by name.
    #[tokio::test]
    async fn an_adoption_page_names_no_stage_where_there_is_none_to_start() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();

        let store = tempfile::tempdir().unwrap();
        let pool = empty_store(&store).await;

        for (base, why) in [
            (
                Some("no-such-thing".to_owned()),
                "the base resolves to nothing",
            ),
            (None, "the roadmap is not there under that name"),
        ] {
            let roadmap = match base {
                Some(_) => "mvp",
                None => "public-release",
            };

            let view = adopting(
                &pool,
                repo.registered(),
                Credential::host(),
                base,
                roadmap.to_owned(),
                RoadmapPlaces::SideBySide(AT_ONCE),
            )
            .await;

            assert_eq!(view.roadmap, roadmap, "{why}");
            assert_eq!(view.title, "", "{why}");
            assert_eq!(view.stage, None, "{why}");
        }
    }

    /// The same four clauses the notice was drawn by, so what the page names is
    /// what the press would start: a stage whose branch is taken is a stage
    /// somebody is already on.
    #[tokio::test]
    async fn an_adoption_page_names_no_stage_whose_branch_is_taken() {
        let repo = Repo::with(&[("mvp", MVP)]);
        repo.brief("mvp", "03-implementation.md", "# 03. Implementation\n");
        repo.commit();
        repo.branch("roadmaps/mvp/03-implementation");

        let store = tempfile::tempdir().unwrap();
        let pool = empty_store(&store).await;

        let view = adopting(
            &pool,
            repo.registered(),
            Credential::host(),
            None,
            "mvp".to_owned(),
            RoadmapPlaces::SideBySide(AT_ONCE),
        )
        .await;

        assert_eq!(view.roadmap, "mvp");
        assert_eq!(view.stage, None);
    }

    /// Whether a repository records a way to stack a stage on its unmerged
    /// predecessor is the block being there, under its review process.
    #[test]
    fn a_repository_records_its_stacking_mechanism_under_its_review_process() {
        assert!(
            !stacking("# Git workflow\n\n## Review process\n\n### Finish sequence\n\nPush it.\n"),
            "a review process that says nothing about stacking has recorded nothing",
        );

        assert!(
            stacking(
                "# Git workflow\n\n## Review process\n\n\
                 ### Finish sequence\n\nPush it.\n\n\
                 ### Stacking roadmap stages\n\n`gh stack init <predecessor> <new>`\n",
            ),
            "and this one has",
        );
    }

    /// And a block of the same name somewhere else in the file is a note about
    /// stacking rather than the mechanism.
    #[test]
    fn a_stacking_block_outside_the_review_process_is_not_the_mechanism() {
        assert!(!stacking(
            "# Git workflow\n\n## Review process\n\n### Finish sequence\n\nPush it.\n\n\
             ## Notes\n\n### Stacking roadmap stages\n\nWe gave up on these.\n",
        ));
    }
}

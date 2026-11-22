//! The workbench's own side of the wire: the Conversations in the sidebar, one
//! Conversation with its Timeline, and everything the human changes about a
//! Conversation while it is still drafting.
//!
//! The Brief arrives already rendered, as every piece of markdown crossing this
//! wire does — the parser and the sanitizer are the server's, and the viewer only
//! puts HTML in the page. Its source travels beside the HTML, because the Brief
//! is the one document on this wire the human edits: a page that had to unrender
//! it to fill the field would need a parser after all.
//!
//! The Timeline is a list of Events with a kind, not a Brief and a list. The
//! Brief was the only kind there was to begin with; agent output, Question Sets
//! and commits are variants added beside it, and a Timeline shaped around its
//! first Event would have had to be taken apart to hold the second.

use serde::{Deserialize, Serialize};
use verkstead_schema::{Direction, WantedPlatform};

#[cfg(feature = "typescript")]
use ts_rs::TS;

use crate::{DiffView, PairingView, PickedView, ProfileChoice, RepoEntry, Standing};

/// Where a Conversation has got to.
///
/// The whole ladder, though only the first two are reachable yet: the states are
/// the domain's, and the page says which one a Conversation is in rather than
/// assuming the only one it can currently be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Lifecycle {
    Draft,
    Grilling,
    Implementing,
    Wrapping,

    /// Beside the ladder rather than on it: the human following up on work that
    /// is already on a pull request, in a session they steered into being.
    /// Reachable from Done, from Wrapping and from Closed, and leading back
    /// into the wrap-up.
    FollowUp,

    /// Beside the ladder rather than on it, the way Follow-up is: a question
    /// about the code being answered in rounds, with nothing built and nothing
    /// committed. Reachable from a Start on an **Investigate** draft and from a
    /// steer out of anywhere, and leading back to wherever it was entered from.
    Investigating,

    /// One of the states a plugin's Process declares, which none of the words
    /// above names: which one is the view's `declared_state`.
    ///
    /// Every state's word is its Process's — see [`ProcessEntry::states`] —
    /// so this says only that the record's word is none of Verkstead's own,
    /// never how the state is drawn.
    Declared,

    Done,

    /// Off the ladder rather than on it: the work stopped wherever it had got
    /// to. Reachable from every other state, and leading nowhere.
    Closed,
}

/// What kind of work a Conversation is for, and so which states it runs
/// through.
///
/// [`Lifecycle`]'s pair rather than a schema type: a Process rides no Question
/// Set, so it is the viewer's half of a fact of the record's — the store's own
/// enum is in `crates/store/src/conversations.rs`, and the two vocabularies are
/// held to each other in one function on the server.
///
/// All five, and all five can start something now that Fix Merge Issues has
/// landed: which of them the picker offers is a list of its own all the same,
/// and what a stage adds is a row on that list and a start path behind it —
/// never a variant. A wire that carried only what could be started would be one
/// to widen every time one more could.
///
/// See ADR-0020.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Process {
    /// The ladder as it has always run, the interview included. Every new
    /// draft's default, and how every Conversation from before there were
    /// Processes reads.
    Develop,

    /// Questions about the code answered without changing it.
    Investigate,

    /// The wrap-up run over a pull request or a branch the Brief names — and
    /// how a Conversation that adopted a pull request reads, that being the
    /// Process its path already was.
    Review,

    /// Follow-up entered from a Draft: rounds on a fresh branch, primed with
    /// the Brief.
    Tinker,

    /// A wrap-up narrowed to what GitHub refuses a merge for.
    FixMergeIssues,

    /// One a plugin provides: which one is the view's `provided`, and what it
    /// is called is the plugin's — see [`ProcessEntry`].
    Provided,
}

/// Which of a plugin's Processes: the plugin's uuid and the id its manifest
/// gives the Process (Set 1877, Q6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProvidedProcess {
    pub plugin: String,
    pub id: String,
}

/// One Process a plugin loaded here provides, as the picker draws it and as
/// a Conversation on it is worded: read off the manifest rather than kept in
/// the viewer (ADR-0030, *Process*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProcessEntry {
    pub plugin: String,
    pub id: String,

    /// What the picker's row says, and the Configuration under a frozen Brief.
    pub name: String,

    /// The sentence under its name in the picker's dropped rows.
    pub description: String,

    /// Whether the picker offers it. A disabled plugin's Process is still
    /// listed while Conversations on it run to the end, so that they are
    /// worded; it is not offered to a new one.
    pub offered: bool,

    /// Each state it declares, in order, with the word the card draws.
    pub states: Vec<DeclaredStateEntry>,

    /// Each role it declares, in the order its manifest writes them: the order
    /// the **Agent** control draws their pickers in, and how many of them says
    /// which shape that control takes — one role a flat dropdown, more a panel
    /// (ADR-0020, *A Conversation has a Process*; Set 1765, Q26).
    pub roles: Vec<RoleEntry>,

    /// Whether it is pointed at work that is already somewhere else, and so
    /// draws the **Target** field in the Repo panel: its manifest's `target`
    /// (Set 1765, Q29). What a Start waits on reads the same fact — see
    /// `processes::takes_a_target` on the server.
    pub target: bool,

    /// And whether its wrap-up is narrowed to what GitHub refuses a merge
    /// for: its `wrapping` state turns the Wrap-up's `review` and `comments`
    /// off, so nothing reads the branch and nothing said on the pull request
    /// is answered.
    ///
    /// What the Steer form says wrapping up will do, under Verkstead's own
    /// **Wrapping** row — which is the row this is for, so it is read by that
    /// state's id and `false` for a Process that declares no such state.
    pub narrowed: bool,

    /// The record's own word for it, where it is one of Verkstead's
    /// Processes written as data: a Conversation on it carries that word, and
    /// it is what the picker's row makes its choice from.
    pub built_in: Option<Process>,
}

impl ConversationView {
    /// What the role named `role` will run its sessions under.
    ///
    /// [`PickedView::Nothing`] where its Process declares no such role, which
    /// is the same answer as a picker nobody has filled: what roles there are
    /// is the Process's to say, and a reader asking after one it does not
    /// declare is asking about a picker that is drawn nowhere.
    pub fn paired(&self, role: &str) -> PickedView {
        self.pairings
            .iter()
            .find(|settled| settled.role == role)
            .map_or(PickedView::Nothing, |settled| settled.picked.clone())
    }

    /// And its Pairing, where a Pairing is what was picked for it.
    pub fn under(&self, role: &str) -> Option<&PairingView> {
        self.pairings
            .iter()
            .find(|settled| settled.role == role)
            .and_then(|settled| match &settled.picked {
                PickedView::Under(pairing) => Some(pairing),
                PickedView::Nothing | PickedView::Skipped => None,
            })
    }
}

/// One of a Conversation's roles and what it will run under: the role as its
/// Process declares it, and the pick beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RolePairingView {
    /// What a pick is posted under and what the record stores it by.
    pub role: String,

    /// What its picker is labelled inside the panel.
    pub label: String,

    /// Whether it is the role the Done signal, memos and previews assume.
    pub building: bool,

    /// And whether its picker offers the row that runs no session at all: *No
    /// review*, and whatever a plugin's own role calls it. A role without it is
    /// answered with a Pairing or the press waits.
    pub away: bool,

    pub picked: PickedView,
}

/// One role a Process declares, as its manifest declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RoleEntry {
    /// What its Pairing is stored and picked by.
    pub role: String,

    /// What its picker is labelled inside the panel.
    pub label: String,

    /// Whether it is the role the Done signal, memos and previews assume.
    pub building: bool,

    /// And whether its picker offers the row that runs no session at all: *No
    /// review*, and whatever a plugin's own role calls it. A role without it is
    /// answered with a Pairing or the press waits.
    pub away: bool,
}

/// The role a press is waiting on a Pairing for: its name, as its Process
/// declares it, and the label its picker is drawn under.
///
/// Both, because the two are for two different things: the label is what the
/// sentence says, and the name is what the page looks the picker's own rows up
/// by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RoleWanted {
    pub role: String,
    pub label: String,

    /// And whether its picker offers the row that runs no session, which the
    /// sentence names where it does: *or No review*.
    pub away: bool,
}

/// A declared state and its word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct DeclaredStateEntry {
    /// What the `conversations.state` column holds.
    pub id: String,
    pub word: String,
}

/// One row of the conversations sidebar.
///
/// The branch is the row's name where somebody has settled on one: a
/// Conversation has no title of its own, and of what it does have the branch is
/// the short line a human chose. A draft nobody has named carries a name
/// Verkstead invented instead, and reads *Draft* — see [`Self::branch_named`].
///
/// Where it has got to is drawn rather than worded — a turning ring for a
/// session getting on with it, the same ring empty for one that has gone quiet,
/// a dot for a Conversation that wants answering or has news on it, a dotted
/// border for a draft and a dimmed card for work that has stopped. Which is why
/// the facts below are facts and not one collapsed verdict: the row says what is
/// true of the Conversation, and which mark that comes out as is the one rule
/// the viewer keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ConversationEntry {
    pub id: i64,
    pub branch: String,

    /// Whether that name is one somebody settled on, rather than the one
    /// Verkstead prefilled the record with.
    ///
    /// A name nobody chose says nothing about the work, so a draft carrying one
    /// is drawn as *Draft* and the name itself is drawn nowhere — in the title
    /// and in what is read aloud alike. Two drafts against one Repo reading the
    /// same is what two drafts are. Once the work has started the branch is a
    /// fact rather than a plan, and a fact is named wherever it is reported.
    pub branch_named: bool,

    /// And whether the name it is carrying is still the first session's to
    /// replace.
    ///
    /// The work starting is not what makes an invented name worth drawing: the
    /// first session is told to switch the branch to something the Brief is
    /// about, and until it has the name says no more than it did while this was
    /// a draft. So the row goes on reading *Draft* while this is true, and reads
    /// the branch the moment it is not — the session renamed it, or the session
    /// ended and the name it left is the one this is called by.
    ///
    /// Always `false` where the human typed a name: there was never anything to
    /// wait for.
    pub naming: bool,

    /// What the Repo this Conversation is against is called.
    pub repo: String,

    pub state: Lifecycle,

    /// Its Process and the id of the state it declares, for the row's word to
    /// be read off the Process list — see [`ProcessEntry::states`].
    ///
    /// Filled for every state but the three Verkstead words itself. A row
    /// whose Process this server holds nothing for carries the id, which the
    /// sidebar reads aloud as the word it has.
    pub declared: Option<DeclaredState>,

    /// Whether a session is running on this Conversation right now.
    ///
    /// The server's own registry of running processes and nothing else, so a
    /// server that restarted says no about work it is no longer doing.
    pub working: bool,

    /// And whether that session has stopped printing — the same quiet the
    /// agent-output row's mark is drawn from, said here so that a card and the
    /// row it opens tell the same truth about the same session.
    ///
    /// Always `false` where nothing is working, which is what keeps the two a
    /// pair rather than a contradiction: idle is a thing a *running* session
    /// is. Which mark it comes out as is the viewer's, and the rule there is
    /// unchanged — waiting still wins over both.
    pub idle: bool,

    /// Whether something about this Conversation is waiting on the human: an ask
    /// left open, or driving that has stopped.
    ///
    /// Folded from every source before it leaves, so the viewer holds no list of
    /// them. A Draft is never one of them: it is drawn as a draft, and that is
    /// the whole of what a draft has to say.
    pub waiting: bool,

    /// Whether this one is a wrap-up that has narrowed to its checks: the review
    /// and the comments settled, the checks not, and nothing running on it.
    ///
    /// A derived condition of Wrapping rather than a state, which is why it sits
    /// beside `state` the way *blocked on you* does rather than in it. Nothing
    /// is stored for it: it is the wrap-up's own settle facts read a particular
    /// way, folded here so the row does not have to.
    ///
    /// The row draws no state in words, so what this comes out as is the label
    /// read aloud — *Waiting on checks* where the plain state word would be.
    pub waiting_on_checks: bool,

    /// Whether this one is a roadmap stage whose tasks are all done and whose
    /// finish is held until the chain below it settles.
    ///
    /// The same kind of thing `waiting_on_checks` above is, one state earlier: a
    /// condition of Implementing rather than a state, nothing stored for it, and
    /// read off the server's own register of the stages it is holding at the
    /// moment the list is drawn. Which stage it is waiting on is on its Timeline
    /// rather than here — the label says that something is being waited on, and
    /// the line says what.
    ///
    /// So what this comes out as is the label read aloud, exactly as the one
    /// above is: *Waiting to join* where the plain state word would be.
    pub waiting_to_join: bool,

    /// Whether something other than its shell is running in one of this
    /// Conversation's terminals — a build, a server, an editor — as the card's
    /// code icon draws it (ADR-0025).
    ///
    /// The busy reading a tab's × asks, taken on a turn every two seconds while
    /// any terminal is live and held until two turns running agree before it
    /// is `true`, so a shell still coming up does not light it; `false` on the
    /// first turn that reads it quiet. Always `false` where there is no
    /// terminal, and so where there is no Worktree. On Windows, which cannot
    /// read a foreground, every live terminal reads as running.
    ///
    /// The other half of what lights the icon — a file open in Code with text
    /// nobody has saved — is the browser's own and is not on this row.
    ///
    /// Defaulted where it is missing, which is a member running a release from
    /// before there was one: its rows still merge, and say nothing is running.
    #[serde(default)]
    pub terminal_busy: bool,

    /// The session on this row having gone quiet without asking — see
    /// [`Parked`] — or `null` where it has not.
    ///
    /// A second condition beside the one above and the same kind of thing: a
    /// fact read off a running session at the moment the list is drawn, said in
    /// numbers here and in words by the viewer.
    ///
    /// Always `null` where nothing is working, which keeps it a pair with
    /// `idle` for the reason `idle` is a pair with `working`: only a running
    /// session can be sitting there.
    pub parked: Option<Parked>,

    /// Whether Verkstead has told the human something about this Conversation
    /// that they have not looked at yet.
    ///
    /// One thing writes it: the wrap-up that carries a Conversation to Done and
    /// pushes the news to the devices, in the same breath as the push. A
    /// milestone nobody was watching happen is what a mark saying *look here*
    /// is for, and a Done the human steered to themselves is what it is not.
    ///
    /// Beside `waiting` rather than folded into it, because the row draws one
    /// disc for the two and says which of them it is in the label read aloud:
    /// *something wants you* against *there is news here*. Cleared by opening
    /// the Conversation, which the browser says in a call of its own.
    pub unseen: bool,

    /// Where this row sits: its **Rank**, which is the whole of what the list
    /// is ordered by (ADR-0020, *Ranks*).
    ///
    /// **It rides out on the row because the merge cannot be made without
    /// it.** The device the browser opened holds each member's list and merges
    /// it with its own, and what it merges by is this string — every rank
    /// carries the device that issued it, so the keys are distinct
    /// cluster-wide and the merged order is total with no tiebreaker of its
    /// own. A hub holding the rows and not the keys could not put them in an
    /// order at all.
    ///
    /// **And it is what one merged row is told apart from another by**, which
    /// is the other thing it is read for: ids are each device's own and
    /// collide by construction, and this is the one field on a merged list
    /// that is nobody else's.
    ///
    /// Empty where the row has none, which is a database written before there
    /// were ranks and not yet rewritten — it sorts first, exactly where the
    /// list a device draws of its own rows puts it. No served answer carries
    /// one: a serve ranks every Conversation before it answers anything.
    pub rank: String,

    /// The device this row belongs to, or `null` where it is this device's own
    /// — which is every row where there is no cluster.
    ///
    /// **The server's call rather than the page's**, the membership being what
    /// decides it: a member's row says whose it is, and this device's own rows
    /// say nothing, because what is the same as the machine the browser opened
    /// is not worth saying (ADR-0020, *Ranks*).
    pub device: Option<RowDevice>,

    /// The key this Conversation was born under, as one string: the device it
    /// was drafted on and the id it was given there (ADR-0020, *Transfer*).
    ///
    /// **What one row of a merged list is told apart from another by.** A piece
    /// of work that has been transferred has a row in more than one database, and
    /// every copy of it carries this same string — so the merge draws the work
    /// once however many machines hold a copy of it. The rank tells one *row*
    /// from another and this tells one piece of *work* from another, which is why
    /// there are two: two copies of one Conversation carry two ranks and one
    /// birth key.
    ///
    /// Opaque to everything that reads it: it is compared for equality and never
    /// taken apart, exactly as a rank is. Empty where the row has none, which is
    /// a database the backfill has not reached — and one that is empty stands on
    /// its own rather than merging with every other empty one. No served answer
    /// carries one: a serve stamps every Conversation before it answers
    /// anything.
    pub born: String,

    /// Whether this row is a copy that has been transferred away, its live
    /// record being on another device.
    ///
    /// **Which is the row the merged list drops.** A device that has handed its
    /// Conversation on keeps the copy as a tombstone — it holds the id so that
    /// old links still lead to the work — and what a tombstone is not is a
    /// second row of the sidebar beside the copy doing the work.
    ///
    /// It rides out here because the dropping is the hub's: a member answers its
    /// own rows and has no idea that the device asking is merging them with
    /// anything. See the server's `merging`.
    pub transferred: bool,
}

/// Which device a sidebar row belongs to, as the row itself says it.
///
/// **The name and the OS word are the hub's own**, answered on every row
/// rather than left to be joined against another reading: the hub holds them
/// for each member and reads its own machine for itself, so nothing in the
/// viewer needs the Devices section in hand to draw a row — including whether
/// the OS is worth drawing at all (see [`RowDevice::os`]).
///
/// The sidebar's rows carry one only for another device's work. A Profile
/// card's line per device carries one too, this device's own among them, and
/// always in full — see [`crate::ProfileDevice`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RowDevice {
    /// The **Device Id**, or `null` for *this device*: the shape the viewer
    /// keys its queries and composes its paths by, so a local URL keeps the
    /// shape it has always had. A sidebar row of this device's own carries no
    /// `RowDevice` at all; a Profile card's line for this device carries one
    /// with no id.
    pub id: Option<String>,

    /// What it is shown as: the hostname of the machine, as that machine last
    /// said it.
    pub name: String,

    /// And the word for its operating system, which is what draws the mark
    /// beside the name — or `null` where there is no mark worth drawing.
    ///
    /// **`null` on a sidebar row whose device wears the same mark as the
    /// machine the browser opened**: one macOS seen from another is a name and
    /// no mark, a mark that matches the one the reader is already on saying
    /// nothing. A WSL seen from a Linux is not one of those — it has a mark of
    /// its own, which is what an **Annex** on its Keeper's hostname is told
    /// from its Keeper by. The hub decides it, by the server's
    /// `platform::same_mark` — the viewer's `osIcon` rule said a second time.
    ///
    /// **Never `null` on a Profile card's line per device**, which draws the
    /// device's full badge whatever the hub is.
    pub os: Option<String>,

    /// And whether the device is answering. `false` is the row drawn dimmed,
    /// from the last list this device held of that member.
    pub reachable: bool,
}

/// A running session that has gone quiet without asking: how long it has been
/// sitting there, and how many times the Rescue has spoken to it.
///
/// The rescue's own reading of a session, which nothing else here has. The mark
/// beside `idle` is the backend's short judgement of a session mid-turn; this is
/// the long one the rescue arms on — idle past the runner's grace, with nothing
/// open on the Conversation, nothing to show for itself, and **the Rescue
/// having already spoken to it at least once**. A session wearing it is one
/// nobody can move and nothing was saying anything about, which is what a first
/// Windows run left somebody watching for ten minutes.
///
/// The count is what says the rescue's own hold-off is over rather than a
/// number beside the span: an idle clock alone counts the human's wait on a Set
/// as the session's silence, so a condition drawn off one would open with *idle
/// 12 min* the moment they answered. See the server's `Running::parked`.
///
/// A condition rather than a state, for the reason *Waiting on checks* is one:
/// the lifecycle is untouched, nothing is written down, and both halves are read
/// off the register at the moment the page is drawn — the idle clock the session
/// already carries, and the count the rescue keeps beside it.
///
/// Numbers rather than words, because the words are the viewer's and are said
/// once there: the same condition is drawn on the card the human opens and on
/// the row they find it by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Parked {
    /// How long it has been idle, in whole seconds and by its backend's own
    /// judgement of idle — see the server's `Idle`.
    pub idle_seconds: u64,

    /// And how many times the Rescue has typed its line into it: once or twice,
    /// which is as many times as a session is ever spoken to before it is
    /// stopped where it stands.
    ///
    /// Never none. A session nothing has said anything to yet wears no
    /// condition at all, so the count is what the condition is drawn on rather
    /// than a number it carries.
    pub spoken_to: u32,
}

/// One Repo's notice under the new-conversation box: the roadmaps in it with a
/// stage that could be started now.
///
/// Not the roadmaps nothing is driving, which is what this was while a roadmap ran
/// its stages one at a time — a declaring roadmap with a ready stage beside the
/// ones somebody is on is being driven and has work the press can pick up, and
/// both of those are true at once. See the abandoned rule in the server's
/// `stages` module.
///
/// One notice per Repo with its roadmaps inside, rather than one per roadmap —
/// what the human reads first is which repository has work left lying about,
/// and a repository with three of them is one thing to look at rather than
/// three.
///
/// Nothing here is stored. Every field is read off the repository at the moment
/// the list is drawn, which is why a roadmap somebody has since picked up
/// simply stops appearing rather than having to be taken off anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AbandonedRepo {
    /// Which Repo, by the id a Conversation is started against.
    pub repo_id: i64,

    /// And what it is called, which is what the notice says.
    pub repo: String,

    /// The roadmaps in it with a stage that could be started now. Never empty:
    /// a Repo with nothing to adopt has no notice at all.
    pub roadmaps: Vec<AbandonedRoadmap>,
}

/// One abandoned roadmap, named with the stages that would be adopted.
///
/// The stage is the lowest-numbered one that may **start now**, which is the
/// roadmap's own order rather than anybody's choice — see the abandoned rule in
/// the server's `stages` module — and [`beside`](Self::beside) is the rest of
/// what the press would start with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AbandonedRoadmap {
    /// Its directory name under `docs/roadmaps/` — `mvp`. The roadmap's
    /// identity, here as everywhere else.
    pub name: String,

    /// What the roadmap calls itself in its heading, or empty where it has
    /// none. Prose about itself, riding along beside the name.
    pub title: String,

    /// The next stage's number as the roadmap writes it — `04`.
    pub stage: String,

    /// And what that stage is called.
    pub stage_title: String,

    /// The rest of the stages the press would start beside that one, in the
    /// roadmap's own order and empty where there is only the one.
    ///
    /// A declaring roadmap has as many stages ready as it has lines standing on
    /// work that has settled, and the press starts every one of them there is a
    /// place for — so the row names them all. The first is the one the
    /// Conversation being composed becomes; these are the ones started beside
    /// it, each as a Conversation of its own.
    pub beside: Vec<AdoptedStage>,

    /// The branch this reading came off, or empty where it came off the default
    /// branch.
    ///
    /// A roadmap is a document on a branch, and one staged on a branch that has
    /// not merged yet is only there. So the branch travels with the reading and
    /// becomes the new Conversation's base: adopting reads the roadmap again at
    /// whatever base it is fixed to, and a stage found here and looked for
    /// somewhere else is a stage that is not there.
    ///
    /// Empty for the default branch, which is the base a Conversation takes
    /// when nobody fixes one — nothing to override, and nothing for the row to
    /// say about where it was found.
    pub base: String,
}

/// What a Conversation is adopting, as its own page draws it: the roadmap it
/// was started for, and the stage adopting would start.
///
/// Read off the repository at the Conversation's base commit every time the
/// page is, rather than kept: the roadmap is the repository's document, and
/// only the name of it is Verkstead's. So a base commit the human overrides is
/// answered by the stage that is next *there*, which is the whole reason the
/// stage is not carried over from the notice that was clicked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AdoptionView {
    /// Its directory name under `docs/roadmaps/` — `mvp`. The one thing about
    /// the roadmap that is stored, and the one thing that is true whatever the
    /// base commit says.
    pub roadmap: String,

    /// What the roadmap calls itself in its heading at that commit, or empty
    /// where it has none — and where the roadmap is not there to read.
    pub title: String,

    /// The stage adopting would start: the lowest-numbered one that may start
    /// now, read at the base commit.
    ///
    /// `null` where there is none to start there — the roadmap is finished, or
    /// gone, or its next stage is somebody else's already. The press says which
    /// of those it is; this is only what the page can name.
    pub stage: Option<AdoptedStage>,

    /// And the rest of the stages the press would start beside it, in the
    /// roadmap's own order.
    ///
    /// Empty where the roadmap has one stage ready, which is every roadmap that
    /// declares nothing — and empty where it has none at all, there being no
    /// press to name anything for. Each of these becomes a Conversation of its
    /// own at the press, with this one's Pairings, its companions and its base:
    /// the press is the one act that settles all of that, and a stage started
    /// beside the first has no draft moment of its own either.
    pub beside: Vec<AdoptedStage>,
}

/// The stage an adoption would start, named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AdoptedStage {
    /// Its number as the roadmap writes it — `04`.
    pub label: String,

    /// And what the roadmap calls it.
    pub title: String,

    /// Where its brief is in the repository, which is the document the work
    /// starts from.
    pub brief_path: String,

    /// The branch the stage would be worked on: its own slug, as the unattended
    /// path names one. The Conversation's server-invented name is discarded at
    /// the press, so this is the name to say rather than that one.
    pub branch: String,
}

/// One Conversation, whole: what it is attached to, what the human has settled
/// about it, and everything that has happened to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ConversationView {
    pub id: i64,

    /// The Repo, in the shape the Repo list already sends one — the workbench
    /// shows the same three facts about it, and a second shape for the same
    /// thing would be a second opinion about what a Repo is.
    pub repo: RepoEntry,

    /// What kind of work it is: the Process, picked on the composer between the
    /// Repo and the Pairings and frozen when the work starts — see [`Process`].
    ///
    /// Never `null`. Every Conversation has one, including every one started
    /// before there were any: where the record holds no pick the reading stands,
    /// and the reading is the store's.
    ///
    /// Beside the Repo rather than beside the Pairings, which is where the pane
    /// draws it: the Pairings are in the half of the Configuration that is about
    /// the machine the work was done on, and a Process is a fact about the work.
    /// So it is one of the facts a published share says.
    pub process: Process,

    /// Which plugin's Process, where `process` is [`Process::Provided`].
    pub provided: Option<ProvidedProcess>,

    pub branch: String,

    /// Whether that name is one somebody settled on, rather than the one
    /// Verkstead prefilled the record with — see
    /// [`ConversationEntry::branch_named`], which is the same fact drawn as a
    /// title.
    ///
    /// What the pane does about a draft that says no: the header reads *Draft*,
    /// and the setup card's branch field stands empty under the placeholder
    /// saying what leaving it empty means. The name itself is drawn nowhere.
    pub branch_named: bool,

    /// And whether the name it is carrying is still the first session's to
    /// replace — see [`ConversationEntry::naming`], which is the same fact drawn
    /// as a title.
    ///
    /// The header keeps reading *Draft* through it, the setup card having gone
    /// by then. What the card would have shown is settled: the branch is cut and
    /// the field is frozen, whatever the name on it turns out to be.
    pub naming: bool,

    /// The commit the work will branch from, where the human overrode the rule.
    /// `null` is the rule itself: the default branch's tip, as it stands when
    /// grilling starts — which is why there is no value here to show instead.
    pub base_commit: Option<String>,

    /// The other registered Repos this Conversation works alongside, by name.
    ///
    /// Empty is the ordinary Conversation. Beside the branch and the base
    /// because it is the same kind of fact — what the work is configured with —
    /// and settled in the same place and at the same moment: the setup card
    /// while the Brief drafts, frozen when grilling starts.
    pub companions: Vec<CompanionView>,

    pub state: Lifecycle,

    /// The id of the state its Process declares, which is what the card's
    /// word is read off — see [`ProcessEntry::states`].
    ///
    /// Filled for every state but the three Verkstead words itself: Draft,
    /// Done and Closed. All five of Verkstead's own Processes are plugins
    /// whose states are named with the words the record holds, so a Grilling
    /// carries `grilling` here and reads *Grilling* off Develop's manifest.
    pub declared_state: Option<String>,

    /// What each role its Process declares will run its sessions under, in the
    /// order the **Agent** control draws them — whole rather than by id: the
    /// pane says what the Profile and model are, and whether the Profile is
    /// still runnable.
    ///
    /// One entry per role rather than three fields, a Conversation's roles
    /// being its Process's (ADR-0030, *Process*). Each says which of three the
    /// human picked rather than whether they picked at all — a Pairing, the row
    /// that runs no session, or nothing yet; a picker that offers no such row
    /// simply never reads it back.
    pub pairings: Vec<RolePairingView>,

    /// Whether everything needed before the work will start is settled: every
    /// role picked — a Pairing complete and no Profile broken, or the row that
    /// runs no session — a Brief with something in it, and a Conversation still
    /// drafting.
    ///
    /// The server's rule rather than something the page works out from the
    /// fields around it. Every one of the refusals is checked again when the
    /// button is pressed — this is what decides whether to offer the button, and
    /// what it says is true only as of the moment it was read.
    pub ready_to_grill: bool,

    /// Whether to warn, where the work is started from, that what this
    /// repository compiles will not be cached.
    ///
    /// True on three things at once: a switched-on language that compiles
    /// through sccache detects the Repo — Rust by a `Cargo.toml` at its root,
    /// C/C++ by a `CMakeLists.txt` at its root or under `native/` or `cpp/` —
    /// the platform compiles through one, and the server found no sccache.
    /// Then every session compiles from scratch, which is a slow build rather
    /// than a broken one — so it is a note above the button, not a refusal on
    /// it.
    ///
    /// **Which is always something the human can go and do.** It was not
    /// always: a Windows session compiled through no sccache whatever the
    /// machine had, and a note telling somebody to install one would have been
    /// wrong there. Sessions on every platform reach the one Compile Server
    /// this machine runs now — see `build_cache::compiles_through_an_sccache`
    /// on the server — so the note above the button is an instruction again
    /// wherever it is drawn at all.
    ///
    /// The server's rule rather than three fields for the page to combine, for
    /// the reason [`ConversationView::ready_to_grill`] is one: two of the three
    /// are facts about the server that nothing else on this payload carries.
    pub compiles_uncached: bool,

    /// Whether there is driving to start again: the Conversation is in a state
    /// something ought to be driving, and nothing is.
    ///
    /// What decides whether Resume is offered, and the server's rule rather
    /// than something the page works out from the fields around it — *driven*
    /// is a register of tasks that are running, and a page cannot see one.
    /// Every refusal is checked again when the button is pressed; this says
    /// only that it was worth offering as of the moment it was read.
    ///
    /// A question about a process as much as about the record, so a restarted
    /// server reads every Conversation it left mid-run as one to resume —
    /// which each of them is.
    pub ready_to_resume: bool,

    /// And whether there is driving to stop: the Conversation is in a state
    /// something ought to be driving, and it has not stopped.
    ///
    /// What decides whether Stop and Force stop are offered. Not the mirror of
    /// [`ready_to_resume`]: a Conversation between one step and the next has
    /// both, because nothing is running now and the run is going to launch
    /// something the moment it can. A quiet Conversation is one to stop as much
    /// as a busy one.
    ///
    /// Force stop is offered where this and [`working`] are both true — the
    /// stop that ends a session is worth offering only where there is one.
    ///
    /// [`ready_to_resume`]: ConversationView::ready_to_resume
    /// [`working`]: ConversationView::working
    pub ready_to_stop: bool,

    /// And whether a stop has already been asked for and is waiting for the step
    /// the run is on to finish.
    ///
    /// What takes **Stop** off the menu, the press having been made: it is
    /// recorded, the run halts the moment the step lands, and a row still
    /// offering it would be Verkstead asking for a decision it already has.
    /// Force stop is left where it is — it is the escalation from here, and the
    /// one thing a human who has changed their mind about waiting can still
    /// press.
    ///
    /// Beside [`ready_to_stop`] rather than folded into it, because the two say
    /// different things: that one is *there is a run to stop*, which is what
    /// draws Force stop, and this is *and you have already said so*.
    ///
    /// [`ready_to_stop`]: ConversationView::ready_to_stop
    pub stop_asked: bool,

    /// And whether a steer into Implementing has anything to carry on: the
    /// branch holds a backlog with work left in it, or a roadmap it has
    /// written.
    ///
    /// What decides whether the steer form offers *carrying on* — the target
    /// itself is offered on every Conversation there is, because an instruction
    /// can always be written. Where this is false the instruction is the whole
    /// of what that target can be, so the form requires one.
    ///
    /// The server’s rule rather than something the page works out from the
    /// fields around it: what stands is a reading of the Worktree as it is now,
    /// which a page cannot make. Read the same way everything else pinned to
    /// the Timeline is.
    ///
    /// **A Worktree that has gone is not a branch holding nothing**, and this is
    /// true there. There is no directory to read, and the steer checks one out
    /// of the branch before anything runs in it — so a Conversation stuck behind
    /// a deleted directory is offered the carrying on its branch may well hold,
    /// and what decides it in the end is the relaunch that reads the directory
    /// the steer has just made.
    ///
    /// Checked again when the form is submitted, as every refusal here is;
    /// this says only that it was worth offering as of the moment it was read.
    pub ready_to_continue: bool,

    /// What this Conversation is adopting, where it is adopting anything.
    ///
    /// `null` is the ordinary Conversation, which begins with a Brief and a
    /// grilling. Anything else is one started from the abandoned-roadmaps
    /// notice, and it is what puts the page on the adoption shape: the roadmap
    /// and its stage named, both Profiles and the base commit to fix, and one
    /// Adopt press — no Brief to write and no grilling to start.
    pub adopting: Option<AdoptionView>,

    /// And what the work is pointed at, where the human or the Brief has named
    /// anything: the **Target** field, as it stands.
    ///
    /// `null` is the field empty, which is every Conversation but a **Review**
    /// somebody has named a target on. What is in it is a pull request URL, a
    /// `#number` or a branch, kept as it was typed — which of the three it is
    /// is decided at Start and not before, so there is nothing here saying
    /// which the page is looking at.
    ///
    /// Drawn in the Repo panel under the Branch field, for the Processes whose
    /// manifest says they take a target and no others — see
    /// [`ProcessEntry::target`], which is where the page asks.
    pub target: Option<String>,

    /// The worktree the grilling was given to work in, once there is one.
    ///
    /// `null` both before grilling starts and after closing — the two ways a
    /// Conversation has none, which are the same fact about it.
    pub worktree: Option<Worktree>,

    /// The latest pick: how the human most recently said the work should be
    /// built, on a proposal Set of this Conversation's.
    ///
    /// `null` until a proposal has been put to them and picked on. What the page
    /// *draws* of the choice is the answered Set on the Timeline, which is where
    /// it was made; this is the fact about the Conversation itself.
    pub direction: Option<Direction>,

    /// Which Event the Conversation is blocked on, or `null` where nothing is
    /// holding it up.
    ///
    /// The Event id and not a flag, so that the Notice can be marked where it
    /// stands on the record — a Timeline is long by the time a run gets far
    /// enough to stop, and the status button at the head of it saying the work
    /// has stopped is half an answer without somewhere to read why.
    ///
    /// Being blocked is a condition of an active state and never a state of its
    /// own, which is why this sits beside `state` rather than in it.
    ///
    /// **Set for every stop, however it stopped** — the Notice is the same
    /// Notice either way, a stop the human has to find being no different on the
    /// record from a stop they made themselves.
    ///
    /// **And for a session escalated over, where nothing has stopped**: one gone
    /// idle that the Rescue spoke to three times without an answer, told to the
    /// human and left running with its worktree. Not a stop — nothing stopped,
    /// nothing is offered to resume — but the one thing on the record they are
    /// waiting on the session over, so the mark points at it. A stop wins where
    /// there is one, there being only one mark.
    ///
    /// Which word the status button says over it is `stopped_by_hand` below.
    pub blocked_on: Option<i64>,

    /// Whether that stop is the human's own press, or a row from before the
    /// two were told apart and read as one.
    ///
    /// Which word the status button says over the stop, decided here rather
    /// than in the browser: `false` is the accented one — Verkstead pulled the
    /// brake, or a crash took the driver away, so the Conversation is *Waiting
    /// on you*, or *Blocked* where somehow it is not — and `true` is the quiet
    /// *Stopped*, which says nothing about anybody waiting. The sidebar's disc
    /// follows the same rule from its own end of the wire, where the row's
    /// `waiting` has already folded it in.
    ///
    /// `false` where nothing has stopped, which is the ordinary Conversation and
    /// also a session escalated over: neither is a stop, so there is no word to
    /// choose between — and the second is *Waiting on you* by `waiting` below,
    /// which the status button reads first.
    pub stopped_by_hand: bool,

    /// Whether something about this Conversation is waiting on the human: an ask
    /// left open, or driving that has stopped without them.
    ///
    /// The same fact the sidebar row carries — see [`ConversationEntry::waiting`]
    /// — folded by the same rule in the same place, so the row and the page it
    /// opens can never come to disagree about the one Conversation. What the
    /// page does with it is its own: the row draws a disc, and the head of the
    /// Timeline draws the status word in the accent colour.
    ///
    /// A Draft is never one of them, and neither is a Closed Conversation: the
    /// first is drawn as a draft and the second has nothing left to want.
    pub waiting: bool,

    /// Whether the wrap-up has narrowed to its checks: the review answered, the
    /// comments dealt with, the checks alone outstanding, and nothing running in
    /// the Worktree.
    ///
    /// What the *Waiting on checks* label is drawn from, and a condition of
    /// Wrapping rather than a state of its own — the precedent is `blocked_on`
    /// above, and this sits beside `state` for the same reason. Nothing is
    /// stored for it: it is the settle facts and the register read together, at
    /// the moment the page was read.
    ///
    /// A flag rather than an Event id, because unlike a stop there is nothing to
    /// go and look at and nothing to do about it — the Notice saying so is on
    /// the record where it happened, and the label is a label.
    ///
    /// `false` in every state but Wrapping, which is where the condition is
    /// derived from and the only place it can hold.
    pub waiting_on_checks: bool,

    /// Whether this is a roadmap stage with every task done, held before its
    /// finish until every stage already in its roadmap's chain has settled.
    ///
    /// What the *Waiting to join* label is drawn from, and a condition of
    /// Implementing rather than a state of its own — `waiting_on_checks` above
    /// is the precedent, and this sits beside `state` for the same reason.
    /// Nothing is stored for it either: it is the server's register of the
    /// stages it is holding, read at the moment the page was.
    ///
    /// A flag rather than the stages it is waiting on, because those are on the
    /// Timeline where the hold wrote them: the label says that the finish is
    /// waiting, and the line beneath it says which stage of the roadmap it is
    /// waiting on.
    ///
    /// `false` in every state but Implementing, which is where a backlog is
    /// worked and the only place the condition can hold.
    pub waiting_to_join: bool,

    /// The session running on this Conversation having gone quiet without
    /// asking — see [`Parked`] — or `null` where none is or none has.
    ///
    /// The same condition the sidebar row carries, read off the same register
    /// in the same breath, so the card and the row it opens cannot come to
    /// disagree about the one session.
    pub parked: Option<Parked>,

    /// What the stop shows about the account that ran out coming back, and
    /// `null` on every stop that is not a usage window's — which is nearly all
    /// of them, and every Conversation that has not stopped.
    ///
    /// Words for the Resume row of the actions menu — the press they are about
    /// — rather than a moment anything acts on: no stop resumes itself, so what
    /// a stopped run waits for is a press whatever stopped it. The one thing
    /// that tells a run stopped by an exhausted window from a run stopped by
    /// anything else, which is why the row that leads with them is where they
    /// go: same card, same status word, same row to press.
    ///
    /// As the session printed it, because the wording is the backend's: `3pm`
    /// stays `3pm`, which is what somebody looks at their own clock for.
    pub resets: Option<String>,

    /// Whether a session is registered for this Conversation as of this read.
    ///
    /// The same fact the sidebar draws its working indicator from, said here
    /// because the Timeline has its own use for it: Force stop is offered
    /// exactly where something is running, and the states it is offered in are
    /// the ones a session may or may not be running in.
    ///
    /// A question about a process rather than about the record, so it is true
    /// only as of the moment it was read — and a restarted server has no
    /// sessions at all, so every Conversation then reads as not working, which
    /// is what each of them is.
    pub working: bool,

    /// And whether any driver of Verkstead's own is registered for it as of
    /// this read: the runner working a backlog, the driver following an inline
    /// run or a roadmap, one of the watchers a wrap-up has going — see the
    /// server's own drivers register.
    ///
    /// The same register [`ready_to_resume`] is decided against, reported raw
    /// rather than judged: this says what *is* driving and that one says what
    /// ought to be. So it is a plain `false` wherever nothing holds a
    /// registration, including the states nothing is supposed to be driving —
    /// a Closed Conversation is not one being driven, whatever the resume rule
    /// makes of it.
    ///
    /// Read for the reason [`working`] is, one register along, and true only as
    /// of the moment it was read. The pair is what says a Conversation has gone
    /// quiet all the way through: no session running *and* nothing left holding
    /// it. Which is a stronger thing than the first alone, because a driver
    /// lets go only once its task has ended — so a watcher that is off here has
    /// finished its last call to the outside world rather than merely started
    /// it.
    ///
    /// [`ready_to_resume`]: ConversationView::ready_to_resume
    /// [`working`]: ConversationView::working
    pub driven: bool,

    /// Oldest first, which is reading order and puts the Brief at the top.
    pub timeline: Vec<TimelineEvent>,

    /// Whether the human has put this Conversation away — see
    /// [`ConversationArchived`].
    ///
    /// What the actions menu offers Unarchive by, in the place Archive stands
    /// in on a Closed Conversation that is still on the list. Nothing else on
    /// the page turns on it: an archived Conversation is drawn exactly as it
    /// was, because being off the sidebar is the whole of what archiving does.
    pub archived: bool,

    /// Whether the Cleanup has taken the bulk out of it — see the store's
    /// `cleanup` module, and **Trimmed** in the glossary.
    ///
    /// Two things on the page turn on it, and each of them is the loss
    /// explaining itself rather than a warning of one to come: the record names
    /// itself Trimmed where it says how the work ended, and a session's card —
    /// drawn from the summary that survived — says the detail was trimmed
    /// instead of opening on an empty pane.
    ///
    /// The mark rather than the clock. It stays true through an unarchiving and
    /// through a fresh archiving after one, because what was taken is gone
    /// whatever the Conversation does next, and a card whose drill-down is
    /// missing needs its explanation for as long as it is on the Timeline.
    pub trimmed: bool,

    /// The Events that stay in view rather than scrolling past with the record.
    ///
    /// Apart from the Timeline rather than in it, because that is what pinning
    /// *is*: the list is a record of moments, and each of these is the current
    /// state of something the work is against. Empty is the ordinary case — a
    /// Conversation with no backlog has nothing to pin.
    pub pinned: Vec<PinnedEvent>,

    /// Where the latest share of this Conversation was published, and when.
    ///
    /// `null` on every Conversation nobody has published one of, which is most
    /// of them: downloading a share leaves no trace, and this is only about the
    /// one that was put somewhere a link can reach.
    ///
    /// Replaced rather than added to. Publishing again is a fresh snapshot of a
    /// Conversation that has moved on, so what the workbench draws is where to
    /// send somebody *now* — see the store's `shares`, which says what becomes
    /// of the link it replaced.
    pub shared: Option<ShareView>,

    /// The files the human put on this Conversation for its sessions to read,
    /// oldest first — which is the order they were attached in, and the order
    /// the pills are drawn in.
    ///
    /// Empty is the ordinary Conversation. Beside the companions because it is
    /// the same kind of fact — what the work is being handed — and settled in
    /// the same place and at the same moment: the composer while the Brief
    /// drafts, frozen when the work starts.
    ///
    /// Names and sizes and never the bytes, so a share carries the list of what
    /// was handed over and none of the files themselves — see
    /// [`AttachmentView`].
    pub attachments: Vec<AttachmentView>,

    /// And the MCP servers it has attached, in the order they were attached in
    /// — the order the chips are drawn in, beside those pills.
    ///
    /// Empty is the ordinary Conversation, which is nearly all of them. Beside
    /// the files because it is the same act at the same control, and settled in
    /// the same place and at the same moment: the composer while the Brief
    /// drafts, frozen when the work starts.
    ///
    /// **Names rather than declarations**, and never a URL or a header — see
    /// [`AttachedServerView`]. Which is what lets a share carry the chips: what
    /// travels is what the work was given a server *called*, and everything
    /// about reaching it stays in this installation's settings.
    pub mcp_servers: Vec<AttachedServerView>,

    /// And the Skill Packs it has attached, in the order they were attached in
    /// — chips beside the servers', settled at the same control and frozen at
    /// the same moment. Names, read beside whether this device has each pack
    /// loaded — see [`AttachedPackView`].
    pub skill_packs: Vec<AttachedPackView>,

    /// The steer somebody has started on this Conversation and not yet decided,
    /// where there is one.
    ///
    /// `null` is the ordinary Conversation, which is nearly all of them. A
    /// pending steer is written by the press on **Steer** and goes at the
    /// submit or the cancel, so what it says while it stands is that there is a
    /// form to be finished: the workbench draws it as the last item on the
    /// Timeline and the form is that item's details pane.
    ///
    /// **Not a Timeline Event, which is why it is here rather than in the
    /// list.** It is the one thing on the pane that has not happened yet, so it
    /// has no place in the record and is drawn after everything that does — and
    /// a Share, which is the record, carries no trace of it.
    pub pending_steer: Option<PendingSteerView>,

    /// The rows the Steer form draws, in the order it draws them: each state
    /// the Conversation's Process marks as taking a steer, then Close, which
    /// is Verkstead's and on every form (ADR-0030, *Process*).
    pub steer_rows: Vec<SteerRow>,

    /// The Previews standing on this Conversation, oldest first: what a
    /// building session suggested for trying its work by hand (ADR-0024).
    ///
    /// Empty is every Conversation until a session suggests one. **Not a
    /// Timeline Event**, for the pending steer's reason the other way round: a
    /// Preview is a press in the Code pane rather than a reading of the record,
    /// so it is here, where the header's Code icon can read it without the pane
    /// open, and a Share carries none.
    pub previews: Vec<PreviewView>,

    /// Where the live record of this Conversation is, where this copy is not it
    /// (ADR-0020, *Transfer*).
    ///
    /// `null` on every ordinary Conversation, which is nearly all of them: this
    /// device's row *is* the record. Anything else is a tombstone — a copy this
    /// device transferred away and keeps so that old links still lead to the
    /// work — and what the page does about one is leave: the URL naming it
    /// redirects to the device and the id inside, the way the Terminal pane's
    /// old path redirects to Code.
    ///
    /// **And it redirects whether or not that device is answering.** The
    /// redirect is about which copy is the record rather than about who can be
    /// reached, and a tombstone drawn because the far end was asleep would be a
    /// read-only copy of the work presented as the work.
    pub transferred: Option<TransferredTo>,

    /// And the machine it is on its way to, where a press has asked for it to be
    /// moved and the move has not run yet (ADR-0020, *Transfer*).
    ///
    /// **The name the human gave that machine**, rather than the Device Id
    /// beside it in [`Self::transferred`]: this one is drawn in a sentence at the
    /// head of the Timeline — *Transferring to the-laptop* — where that one is
    /// the address a redirect is built out of.
    ///
    /// `null` is every Conversation staying where it is. It is the state between
    /// the press and the move: the session running now runs to its own end,
    /// nothing is started after it, and then the work goes.
    pub transferring: Option<String>,

    /// The device this Conversation was drafted on — the device in its birth
    /// key — which is always permitted as somewhere its agent may move the work
    /// to, so a session that has moved can go home (ADR-0020, *The agent's
    /// call*).
    ///
    /// `null` where the record has no birth key yet, which is a database the
    /// start-up backfill has not reached.
    pub drafted_on: Option<String>,

    /// And the other devices the human has ticked under *May be transferred
    /// to*, by Device Id, in the order they were ticked.
    ///
    /// Never the drafting device, which is implicit. Empty is the ordinary
    /// Conversation, whose agent may go nowhere but home.
    pub permitted: Vec<String>,
}

/// Which copy of a transferred Conversation is the live one: the device holding
/// it, and the id it goes by there.
///
/// **The Device Id rather than `null` for this device**, unlike the block a
/// sidebar row carries. A record is read through whichever device the browser
/// opened — this one's own, or a member's over the Relay — so the answer is that
/// machine's account of where the work went, and a `null` in it would mean
/// *whoever answered* rather than *here*. What turns it back into a path is the
/// page, which knows which device it is reading and what this one's id is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TransferredTo {
    /// The **Device Id** of the machine holding the live record.
    pub device: String,

    /// And the id that machine numbered its copy, which is the other half of
    /// where the redirect goes.
    pub id: i64,
}

/// One Preview as the page receives it: the title its row is drawn with, the
/// command a press types into a terminal, and the description its card shows
/// above the command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PreviewView {
    /// What it goes by, which is what its row says.
    pub title: String,

    /// The one line typed into the terminal.
    pub command: String,

    /// What it is for, rendered and sanitized by the server on the way out as
    /// every piece of agent markdown on this wire is. Absent where the session
    /// that suggested it wrote none, and the card holds the command alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub description: Option<String>,
}

impl PreviewView {
    /// The Preview as it stands, its description rendered.
    pub fn new(title: String, command: String, description: Option<&str>) -> Self {
        PreviewView {
            title,
            command,
            description: description.map(crate::markdown::to_html),
        }
    }
}

/// A pending steer as the page receives it: when the press was made, and the
/// form as the last save left it.
///
/// The Timeline's own item is drawn from the target inside it — it reads
/// *Steer* until the form has saved once and *Steering into X* after — and the
/// pane that item opens fills every one of its fields from the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PendingSteerView {
    /// When Steer was pressed, RFC 3339.
    pub at: String,

    /// And the form, which is what the pane is prefilled from and what it saves
    /// as it is typed.
    ///
    /// Empty on a form nobody has written in yet, which is what every press
    /// opens: no target picked, nothing written and nothing ticked.
    pub form: SteerForm,
}

/// The Steer form in the shape it is saved and read back in: every field the
/// pane draws, with empty meaning what empty means on the pane.
///
/// **One value rather than a field at a time, and it travels both ways.** The
/// pane is prefilled from it on the way in and saves the whole of it on the way
/// out, so the row is never the target of one keystroke beside the instruction
/// of another — a form that was never on anybody's screen.
///
/// **Not a [`SteerSubmission`]**, though it says nearly the same things. What a
/// submit carries is what the form *decided*: one target, and only the payload
/// that target takes. This is what the form holds while it is being written —
/// a target nobody has picked yet, a brief kept across a change of mind about
/// where the work goes, an instruction that is not being sent anywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerForm {
    /// Where the work goes: the target the pane's picker is on, as the last
    /// save left it.
    ///
    /// What the picker *shows* rather than only what was pressed, because that
    /// is what a submit would send — the pane opens on the first target it
    /// offers, a form the human has to answer twice being worse than one that
    /// starts somewhere, and a radio that opens already checked is never
    /// pressed. The same rule [`Self::pairing`] is kept under.
    ///
    /// `null` is a form nothing has been saved on yet, which is every one of
    /// them between the press and the first thing typed or ticked — and what
    /// the Timeline's item reads *Steer* for.
    #[serde(default)]
    pub target: Option<SteerTarget>,

    /// And the declared state's id, where the picker is on one.
    #[serde(default)]
    pub state: Option<String>,

    /// The new round's Brief, for a steer into Grilling.
    #[serde(default)]
    pub brief: Option<String>,

    /// And whether the round it opens is primed with everything already
    /// answered.
    #[serde(default)]
    pub digest: bool,

    /// The hand-written work, for a steer into Implementing.
    #[serde(default)]
    pub instruction: Option<String>,

    /// And the brief, for a steer into Follow-up.
    #[serde(default)]
    pub follow_up: Option<String>,

    /// And the question, for a steer into Investigating.
    ///
    /// A slot of its own rather than the follow-up's read twice, which is the
    /// rule every payload here is kept under: the form holds what was written
    /// under each target, so a human who moves the picker across and back reads
    /// their own sentence back where they wrote it.
    #[serde(default)]
    pub investigation: Option<String>,

    /// What the work would run under from here, which is what the submit would
    /// send — the Conversation's own prefill included, rather than only a pick
    /// made by hand.
    ///
    /// One rather than one per role, because a submit carries one: which role
    /// it answers for is what [`Self::target`] says, and a form whose target
    /// moves to a role of the other kind saves that role's instead.
    #[serde(default)]
    pub pairing: Option<ProfileChoice>,

    /// And whether the session running now is to be ended where it stands.
    #[serde(default)]
    pub interrupt: bool,

    /// The Repos the steer would put into the sandbox, one entry per row
    /// ticked.
    #[serde(default)]
    pub added: Vec<CompanionAddition>,

    /// And the companions already there it would open up, one per row ticked
    /// up.
    #[serde(default)]
    pub upgraded: Vec<CompanionUpgrade>,
}

/// What became of saving one.
///
/// Both refusals are permanent, which is what the pane does with them: a field
/// told there is nothing left to save into stops saving and says so, rather
/// than asking again on every pause for as long as the human goes on writing.
/// The commonest by far is a submit or a cancel from another device landing
/// mid-edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerSaved {
    Saved,
    NoSuchConversation,

    /// There is no pending steer beside that Conversation any more: it was
    /// submitted or cancelled from somewhere else.
    NoPendingSteer,
}

/// One published share, as the workbench draws it: the link, the gist behind it,
/// and the moment the snapshot was taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ShareView {
    /// The page to send somebody to: the gist's id in the share viewer's
    /// fragment, which is what draws the share as the conversation rather than
    /// as source.
    ///
    /// Composed by the server on the way out rather than read off the record —
    /// what the record holds is the gist as GitHub gave it, and which viewer a
    /// reader goes through is a fact about the settings at the moment the page
    /// is drawn. See `link` in `crates/server/src/sharing.rs`.
    pub url: String,

    /// And the gist itself, as GitHub gave it, which is what the record holds and
    /// what [`Self::url`] is composed from.
    ///
    /// Beside the viewer's link rather than instead of it, the two being for
    /// different things: the viewer's is what a reader is sent, and this is where
    /// the file actually is. A share is deleted at GitHub and nowhere else, so a
    /// human who wants one gone has to be able to reach it.
    pub gist: String,

    /// When it was published, RFC 3339 — drawn beside the link, because a link
    /// with no date says nothing about how far the work has moved since.
    pub at: String,
}

/// One file the human attached to a Conversation, as the composer draws it: the
/// name it is under, how large it is, and what it was attached to.
///
/// The id is what a removal names it by, rather than the name: two files on one
/// Conversation may share one — the renaming makes that hard rather than
/// impossible — and neither the name nor the size is a key.
///
/// Never the bytes. What is on the wire here is a record of a file, and the
/// file itself is in the Conversation's own directory where its sessions read
/// it — which is also what lets a share carry every one of these and none of
/// what they are about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AttachmentView {
    pub id: i64,

    /// The file's name as it stands on disk, which is what an agent will find
    /// listed in its prompt — the name the browser sent, or what the renaming
    /// of a name already taken made of it.
    pub name: String,

    /// How large it is, in bytes.
    ///
    /// Left off the composer's pill, which says which files are there and
    /// nothing else while the human is still choosing them, and said on the row
    /// the frozen Brief pane draws: that one is the whole account of what the
    /// sessions were handed, and how large a thing is is part of an account.
    /// The listing at the end of a session's prompt says it in the same words —
    /// see `sized` in `crates/server/src/skills.rs` and its half in
    /// `web/src/Attaching.tsx`.
    ///
    /// Which is also what a share is carrying: these rows travel into the file
    /// and the bytes they measure never do, so the number is the only thing its
    /// reader will ever know about how big the file was.
    pub bytes: i64,

    /// What it was attached to — see [`AttachmentOrigin`].
    pub origin: AttachmentOrigin,

    /// The label of the Question this file was put under, on a file put on an
    /// Answer — `Q7` for a Question, `Q7a` for a Sub-question — and `null` on
    /// every one of the Brief's and on one put at a Set's comment box.
    ///
    /// Beside the origin rather than inside it, because that is how the record
    /// holds it: the origin is a word, and this is what the word is read with.
    /// It is what the sheet groups a Set's files by, there being one list of
    /// them for a page that draws pills under every Question.
    ///
    /// Which Set it was put on is not here at all: the only page that draws
    /// these is that Set's own, and a Conversation's own row of pills is the
    /// Brief's.
    pub label: Option<String>,
}

/// What a file was attached to.
///
/// The pills under a Brief are the Brief's own files and the pills under a
/// Question are that Answer's, and a page can only know which it is holding by
/// being told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AttachmentOrigin {
    /// Put on the composer, beside the Brief being written.
    Brief,

    /// Put on the answer sheet, under one Question of one Question Set —
    /// [`AttachmentView::label`] says which.
    Answer,

    /// Put at the answer sheet's comment box: on the Set as a whole, under no
    /// Question and with no label, and an Answer to nothing (ADR-0028).
    Set,
}

/// One Skill Pack a Conversation has attached, as the composer draws it: the
/// name it was attached under, and whether a plugin loaded on this device
/// still provides it.
///
/// [`AttachedServerView`]'s shape for its reasons: a pack whose plugin was
/// disabled or removed since — or a local plugin's, on a device without its
/// directory after a Transfer — keeps its chip, drawn saying it is gone, and is
/// neither mounted nor listed to a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AttachedPackView {
    /// What it is called, which is the directory its skills are under:
    /// `/verkstead/skills/<name>/`.
    pub name: String,

    /// Whether a plugin loaded on this device provides it, read at the moment
    /// the Conversation is.
    pub installed: bool,
}

/// One Skill Pack the Attach menu offers: an enabled installed plugin's, loaded
/// on this device. The built-in `verkstead` is never one — every session has
/// it already.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct OfferedPack {
    /// The pack's name, which is what a pick attaches.
    pub name: String,

    /// The plugin providing it, by its manifest's name.
    pub plugin: String,

    /// Its skills, by name, in the order the pack lists them.
    pub skills: Vec<String>,
}

/// One MCP server a Conversation has attached, as the composer draws it: the
/// name it was attached under, and whether anything is still declared by it.
///
/// **The name is the whole of what the Conversation holds** — a reference to a
/// declaration on the settings page, looked up afresh wherever it is needed —
/// so this is that name with one fact read beside it rather than a copy of the
/// declaration. The URL is not here and never will be: the page has no use for
/// it, and the headers beside it are secrets.
///
/// [`Self::declared`] is what tells a working chip from one whose declaration
/// has been deleted. A chip pointing at nothing is drawn saying so rather than
/// quietly disappearing: the human attached it on purpose, and a row that went
/// missing on its own would be the one thing about the Conversation nobody was
/// told had changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AttachedServerView {
    /// What it is called, which is what it is: lowercase letters, digits and
    /// hyphens — see `McpServer` in `crate::settings`, where one is declared.
    pub name: String,

    /// Whether the settings still declare a server of that name.
    ///
    /// Read at the moment the Conversation is, as everything about a
    /// declaration is: a server deleted from the settings turns this false on
    /// every Conversation that attached it, and declaring one of that name
    /// again turns it back. True where two or more do — see [`Self::clashes`].
    pub declared: bool,

    /// Whether two or more live declarations share the name, which only
    /// replication brings about: two devices that each declared it while
    /// apart. A session is handed neither, and the chip says the two clash
    /// until one is removed on the settings page.
    pub clashes: bool,
}

/// One companion repo of a Conversation: which Repo, how far into it a session
/// may reach, and what its checkout comes off.
///
/// The Repo in the shape the Repo list sends one, for [`ConversationView`]'s
/// reason: the card names it and links nowhere else, and a second shape for a
/// Repo would be a second opinion about what one is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CompanionView {
    pub repo: RepoEntry,

    pub mode: CompanionMode,

    /// The branch this companion's checkout comes off, where the human named
    /// one. `null` is the same rule the Conversation's own base follows: that
    /// repository's default branch, as it stands when grilling starts.
    pub base_ref: Option<String>,

    /// What a read-write companion's branch will be called, or empty for
    /// *mirroring* — the Conversation's own branch name, followed as it is
    /// renamed. Empty on a read-only companion as well, there being no branch
    /// to name: its checkout is detached at the commit the base resolved to.
    pub branch: String,

    /// Where this companion was checked out, once grilling has made its
    /// worktree.
    ///
    /// `null` while the Conversation drafts and again once it is closed, which
    /// is the Conversation's own worktree's rule: a companion has a directory
    /// for exactly as long as the work does.
    pub worktree: Option<Worktree>,

    /// The commit its base resolved to when that checkout was made.
    ///
    /// What a read-only companion is detached at, and what a read-write one's
    /// branch was cut from. Kept beside [`Self::base_ref`] rather than instead
    /// of it, because the two say different things: the ref is the *name* the
    /// human picked and what a rename or a steer would follow, and this is where
    /// that name stood at the one moment it mattered.
    ///
    /// `null` wherever [`Self::worktree`] is, and on a checkout made before
    /// Verkstead kept the commit.
    pub base_commit: Option<String>,
}

/// How far into a companion a session may reach.
///
/// Two, and no third: a repository is there to be read, or it is there to be
/// worked in. What the word decides is the sandbox's binds and whether a branch
/// is cut for it, and neither of those has a halfway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionMode {
    ReadOnly,
    ReadWrite,
}

/// The grilling's closing proposal as the Set it rides draws it: which direction
/// was recommended, and why.
///
/// The rationale arrives as HTML like every other piece of agent markdown on this
/// wire — the parser and the sanitizer are the server's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProposalView {
    /// The direction the agent recommends, which the chooser marks.
    pub direction: Direction,

    /// Why, rendered and sanitized by the server on the way out.
    pub rationale_html: String,

    /// The platforms the work wants, each with its reason, in the order the
    /// agent wrote them. Empty where it wants none, and the chooser then draws
    /// nothing for them.
    pub wants: Vec<WantView>,

    /// The Directions the chooser draws, in the design's order — all three
    /// unless the interview offered fewer, and one alone drawn as accepting
    /// the proposal or not rather than as a choice.
    pub offers: Vec<Direction>,
}

/// One platform the proposal wants, and why, as the chooser draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct WantView {
    pub platform: WantedPlatform,

    /// The reason, rendered and sanitized as the rationale is — inline, because
    /// it finishes a sentence the chooser starts.
    pub for_html: String,
}

/// A Conversation's worktree: where it is, and whether it is still there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Worktree {
    pub path: String,

    /// Whether the directory has gone from under Verkstead.
    ///
    /// A thing to say rather than a thing to fail on later. A worktree is an
    /// ordinary directory on a machine the human also uses, and one that has
    /// been deleted by hand should read as a Conversation with a problem — not
    /// as an obscure failure from whatever next tries to work in it.
    pub missing: bool,
}

/// One entry in a Timeline.
///
/// A tagged kind rather than a struct with a nullable field per kind: what the
/// details pane draws is decided by which kind an Event is, and the stages after
/// this one add their kinds here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TimelineEvent {
    /// The Brief, rendered inline in the Timeline — the design's table gives it
    /// no details pane, because there is nothing of it the Timeline does not
    /// already show.
    Brief(BriefEvent),

    /// The Conversation moved, and this is the state it moved to. Starting to
    /// grill and closing are both this Event, because both are the work
    /// changing hands and the state is the only thing that differs.
    Moved(MovedEvent),

    /// What a session printed, summarised. The whole of it is fetched
    /// separately, by the details pane and only when one is opened — see
    /// [`Capture`].
    AgentOutput(AgentOutputEvent),

    /// A Question Set the session put to the human, summarised as the table of
    /// what was asked against what was decided. The whole document is fetched
    /// separately, by the details pane, from the same endpoint the standalone
    /// Set page reads.
    QuestionSet(QuestionSetEvent),

    /// A Question Set whose stored body this build cannot read, drawn as itself.
    ///
    /// Its own kind rather than a flag on the one above, because there is no
    /// table to draw and nothing to answer: the row says it cannot be read, and
    /// what it opens is the stored body rather than a document. The Set is on
    /// the record and stays on it — an omission would be this build quietly
    /// deciding a decision never happened.
    UnreadableSet(UnreadableSetEvent),

    /// The handoff the grilling wrote on its way out, rendered inline like the
    /// Brief — and for the same reason: it is a document to read, and there is
    /// nothing of it a details pane would show that the Timeline does not.
    Handoff(HandoffEvent),

    /// A Memo a building session left for the sessions after it, drawn as the
    /// handoff is — clamped on the Timeline, whole in the details pane — and
    /// for the handoff's reason: it is one agent's document for another.
    Memo(MemoEvent),

    /// A commit a session landed on the Conversation's branch, summarised as
    /// what it changed. Its diff is fetched separately, by the details pane —
    /// the same arrangement a Capture and a Question Set have, and for the
    /// same reason.
    Commit(CommitEvent),

    /// Something Verkstead did on its own account, rendered inline like the
    /// Brief — and for the same reason: it is a sentence to read, and there is
    /// nothing of it a details pane would show.
    ///
    /// The one Event with nothing to do about it and nobody behind it: no agent
    /// wrote it and no human pressed anything for it. It is how an unattended run
    /// says what it decided while nobody was watching.
    ///
    /// What a Verkstead of before wrote as a Pause arrives here too — see
    /// [`notice_event`]: a wait that happened is a sentence to read like any
    /// other, and what a stopped run waits on is the one Resume.
    Notice(NoticeEvent),

    /// A Manual Task a Verkstead of before set going by hand, rendered inline
    /// like the Notice above it — and for its reason: it is a thing that was
    /// asked for once, with nothing of it a details pane would add and nothing
    /// on it to press.
    ///
    /// Nothing writes another. A steer into Implementing carries the human's
    /// instruction now, and drives the Conversation with it rather than leaving
    /// the work standing beside its own session — so what is here is the record
    /// of something that happened, kept and read rather than rewritten.
    ManualTask(ManualTaskEvent),

    /// A Steer the human pressed: which state they moved the Conversation into.
    ///
    /// Drawn beside the Moved line the same move wrote rather than instead of
    /// it. The move says where the work got to and this says who put it there,
    /// and a record with only the first could never be read back for the
    /// difference between the pipeline arriving somewhere and a human deciding
    /// it should be there.
    Steer(SteerEvent),

    /// The human pressing **Resolve conflicts** on a finished Conversation's
    /// pull request.
    ///
    /// Drawn beside the Moved line the same press wrote, exactly as a Steer is
    /// and for a Steer's reason — and its own kind rather than a Steer into
    /// Wrapping because the two are different acts. A steer opens the branch to
    /// be read again; this leaves the review that carried the work to Done
    /// standing, and asks only that the conflict be resolved. A record that drew
    /// them the same line could never be read back for which of them happened.
    ResolveConflicts(ResolveConflictsEvent),

    /// The pull request the finish step opened, at the moment it reached the
    /// Timeline.
    ///
    /// The one Event that is a [`PinnedEvent`] as well, and it is one card drawn
    /// twice rather than two cards: the sticky block keeps the pull request in
    /// view for as long as the work is on it, and this is where it happened. A
    /// record that folded it out would be a record missing the moment the work
    /// went up for review.
    PullRequest(PullRequestEvent),

    /// The backlog, at the moment it landed on the branch.
    ///
    /// A [`PinnedEvent`] as well, as the pull request above is, and drawn twice
    /// for the same reason: the sticky block keeps the list in view wherever the
    /// record is being read, and this is where the work stopped being a plan.
    ///
    /// What differs from the pull request is where the content comes from. A PR
    /// is three facts on the record; a backlog is `.tasks/` in the Worktree, read
    /// live — so this row carries the reading of the moment somebody looked, and
    /// carries none where there is no Worktree left to read.
    TaskList(TaskListReached),

    /// And the roadmap, at the moment it landed. The same arrangement one level
    /// up, read live off `docs/roadmaps/`.
    StageList(StageListReached),
}

/// The backlog on the record: where it landed, and what it says now.
///
/// The two halves come from different places on purpose. `id` and `at` are the
/// row's, stamped once when the branch first carried a backlog; `list` is the
/// Worktree's, read afresh every time the Conversation is — so the card ticks
/// along with the work while the row it sits at stays where it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TaskListReached {
    pub id: i64,

    /// When the backlog landed, RFC 3339.
    pub at: String,

    /// The backlog as it stands, or nothing where there is none to read: a
    /// Worktree that has been taken away, or a `.tasks/` the branch has since
    /// finished with. The row stays either way — it is the record of a moment,
    /// and the moment happened.
    pub list: Option<TaskListEvent>,
}

/// The roadmap on the record: where it landed, and what it says now.
///
/// The stage lists rather than one, because a branch may have written to more
/// than one roadmap and the pinned block draws each of them. Empty where there
/// is nothing left to read, exactly as the backlog's is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StageListReached {
    pub id: i64,

    /// When the roadmap landed, RFC 3339.
    pub at: String,

    pub roadmaps: Vec<StageListEvent>,
}

/// An Event the Timeline keeps in view rather than letting scroll past.
///
/// A fixed set — a running session, a task list, a stage list and a PR — and no
/// manual pin or unpin: what is pinned is decided by what kind of thing it is,
/// so there is no state here to flip and no route to flip it with. A tagged kind
/// for the reason [`TimelineEvent`] is one: what gets drawn turns on which kind
/// it is.
///
/// All four are on the record as well, each at the moment it arrived there, and
/// each is one card drawn twice rather than two cards.
///
/// The list they arrive in is ordered, and the viewer draws it in that order:
/// the running session first, then a pull request, then a task list, then a
/// roadmap. The ordering is done where the list is built rather than here — see
/// the pinned block in `crates/server/src/ui.rs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PinnedEvent {
    /// The session running in the Worktree now, where there is one.
    ///
    /// The one of the four that comes and goes with the work rather than
    /// arriving and staying: it is pinned while a session is being written to,
    /// idle included, and nothing is pinned here the rest of the time. A
    /// Conversation Verkstead has finished with would otherwise carry the last
    /// run it ever made at the head of its pane for good, which is a card
    /// saying something that stopped being true.
    ///
    /// At most one, a Conversation running one session at a time — see
    /// `writing` in the pinned block in `crates/server/src/ui.rs`, which is
    /// what decides it.
    AgentOutput(AgentOutputEvent),

    /// The backlog the Conversation's Worktree holds, and how far through it the
    /// work has got.
    TaskList(TaskListEvent),

    /// The roadmap the Conversation's Worktree holds, and how far through its
    /// stages the effort has got.
    StageList(StageListEvent),

    /// The pull request the finish step opened, which is what the work is being
    /// wrapped up on.
    PullRequest(PullRequestEvent),
}

/// The backlog as the Timeline shows it: what the work is called, and every
/// task against whether it is done.
///
/// No id and no stamp of its own. It is read out of `.tasks/` each time the
/// Conversation is — the repository owns the files, and Verkstead never does —
/// so what it says is what the Worktree holds now rather than what it held at
/// any one moment.
///
/// Which does not keep it off the record. The moment a backlog *landed* is worth
/// stamping and is stamped — see [`TaskListReached`], which carries this reading
/// at that row — so the identity is on the row and the content is here, and the
/// card is the same card in both places.
///
/// It opens all the same, in both of the places it is drawn: what a details
/// pane shows of it is not the list again but the documents the entries name —
/// see [`BacklogPane`], which is its own request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TaskListEvent {
    /// What the backlog is called: `TODO.md`'s heading, which is the feature
    /// name the breaking-down session picked. Empty where it wrote none.
    pub feature: String,

    /// In the order the list has them, which is the order they get worked in.
    pub tasks: Vec<TaskEntry>,
}

/// One task of a backlog: the number it answers to, what it is called, and
/// whether it is done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TaskEntry {
    /// As the list writes it, zero-padding and all — `01`. A Timeline that
    /// renumbered the backlog would be showing its own list rather than the
    /// repository's.
    pub number: String,

    pub title: String,

    /// Whether the task is finished, which is the entry's own checkbox. That is
    /// the done-signal the task runner turns on, and it is the list saying so
    /// rather than anything the directory beside it happens to hold — a task
    /// whose document has not been written yet is a task nobody has done.
    pub done: bool,
}

/// The backlog opened: every task document of it, rendered.
///
/// What the card cannot show. A task list's card is the entries — a number, a
/// title and a box — and each entry details a document in `.tasks/` that says
/// what the task is and what *done* means for it. That is what this is: the
/// documents themselves, in the order the backlog works them.
///
/// Its own request rather than a field on the Conversation, for the reason a
/// commit's diff is one: a Timeline is read every time an open page hears the
/// world moved, and a backlog is read whole when somebody opens it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BacklogPane {
    /// What the backlog is called: `TODO.md`'s heading, which is what the card
    /// says too. Empty where the list wrote none.
    pub feature: String,

    /// In the order the list has them, which is the order they get worked in.
    pub tasks: Vec<TaskDocument>,

    /// Whether any of these documents came out holding a Diagram, and so
    /// whether the pane carries the client-side renderer at all.
    ///
    /// Asked once of all of them, off the HTML above, exactly as a Set's own
    /// flag is — see [`crate::SetView::diagrams`]. mermaid is megabytes, and the
    /// pane that asks for the bundle is the one with something to draw with it.
    pub diagrams: bool,
}

/// One task's document as the pane draws it: the entry it belongs to, and the
/// markdown of its file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TaskDocument {
    /// As the list writes it, zero-padding and all — `01`, the same string the
    /// card's entry carries.
    pub number: String,

    pub title: String,

    /// Whether the task is finished, which is the entry's checkbox — see
    /// [`TaskEntry::done`]. Carried on the document because a finished task
    /// still has one: its file stays in `.tasks/` until the feature is over, so
    /// the done state is something the section says about itself rather than the
    /// reason it is empty. The same way round as a stage's — see
    /// [`StageDocument::state`].
    pub done: bool,

    /// The document rendered and sanitized, or `null` where there is nothing to
    /// render. Not the ordinary end of a task's life but the list pointing at a
    /// file nobody wrote, which the pane says in words rather than drawing a
    /// gap.
    pub html: Option<String>,
}

/// What the caller of [`backlog_pane`] hands over for one entry: what the list
/// says about it, and its document as the file still holds it.
///
/// Its own type rather than the server's, because this crate reads no
/// filesystem — and rather than three parameters, two of which are strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSource {
    pub number: String,
    pub title: String,
    pub done: bool,

    /// The markdown, or `None` where the file the entry names is not there to
    /// read.
    pub markdown: Option<String>,
}

/// The roadmap opened: every stage brief of it, rendered.
///
/// What the card cannot show, one level up from [`BacklogPane`] and built the
/// same way. A stage list's card is the entries — a number, a title and a box —
/// and each entry names a brief beside `ROADMAP.md` that says what the stage is
/// for. That is what this is: the briefs themselves, in the roadmap's own order.
///
/// Its own request rather than a field on the Conversation, for the reason the
/// backlog's is one: a Timeline is read every time an open page hears the world
/// moved, and a roadmap is read whole when somebody opens it.
///
/// Named by the roadmap rather than by the Conversation, which is the one place
/// this parts company with the backlog: a Worktree has one `.tasks/` and may
/// hold any number of roadmaps, so the card says which of them it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RoadmapPane {
    /// The roadmap's directory under `docs/roadmaps/` — `mvp` — which is its
    /// identity, and what the card named to open this.
    pub name: String,

    /// `ROADMAP.md`'s own heading. Empty where it wrote none, which is when the
    /// pane falls back to the name, exactly as the card does.
    pub title: String,

    /// In the order the roadmap has them, which is the order they get worked in.
    pub stages: Vec<StageDocument>,

    /// Whether any of these briefs came out holding a Diagram, and so whether
    /// the pane carries the client-side renderer at all — asked once of all of
    /// them, as [`BacklogPane::diagrams`] is.
    pub diagrams: bool,
}

/// One stage's brief as the pane draws it: the entry it belongs to, and the
/// markdown of its file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StageDocument {
    /// As the roadmap writes it, zero-padding and all — `01`.
    pub number: String,

    pub title: String,

    /// Where the stage is — see [`StageEntry::state`], which is the same reading
    /// said the same way. Carried on the document because a stage that is over
    /// still has one: a brief stays where it is for ever, so the state is
    /// something the section says about itself rather than the reason it is
    /// empty.
    pub state: StageState,

    /// What the stage stands on, by the labels its line names — `["01", "03"]`
    /// of `after 01, 03` — or `null` where nothing was declared, which is every
    /// line of every roadmap written before any of this.
    ///
    /// Null on every line of a roadmap that declares on none of them, whatever
    /// prose its tails hold: what a line says is only a declaration where the
    /// whole file declares, so an old roadmap is drawn exactly as it always was.
    ///
    /// Empty is the root: `no dependencies`, the human's own wording. An `after`
    /// naming nobody is the same empty list, and is a roadmap the judging
    /// refuses rather than a shape the pane has to draw differently.
    pub stands_on: Option<Vec<String>>,

    /// The platform its line names, as the line names it — `windows` of `on
    /// windows` — or `null` where it names none, and null throughout a roadmap
    /// that declares on no line at all, for the reason above.
    ///
    /// Shown beside what the stage stands on, and what places the stage on a
    /// device of that platform when it starts. Independent of the line above
    /// it — a line of a declaring roadmap whose whole tail is a platform is
    /// undeclared with a platform, because a forgotten declaration hiding
    /// behind one is what the all-or-nothing rule is for.
    pub platform: Option<String>,

    /// The device the stage is on, by the name its member goes by, wherever
    /// that is not this one — `nuc-win` — or `null` for a stage here. Read off
    /// this device's tombstone of the stage, whoever moved it there, so a stage
    /// moved by hand names its device too, platform or none.
    pub device: Option<String>,

    /// The brief rendered and sanitized, or `null` where there is nothing to
    /// render. Unlike a task's, that is not the ordinary end of a stage's life
    /// but a roadmap pointing at a file nobody wrote — which the pane says in
    /// words rather than drawing a gap.
    pub html: Option<String>,
}

/// What the caller of [`roadmap_pane`] hands over for one entry: what the
/// roadmap says about it, and its brief as the file holds it.
///
/// Its own type rather than the server's for [`TaskSource`]'s reason: this crate
/// reads no filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageSource {
    pub number: String,
    pub title: String,

    /// Where the stage is, worked out by the caller: this crate has no record to
    /// read it out of, any more than it has a filesystem.
    pub state: StageState,

    /// What its line declares it stands on, and the platform it names — read
    /// the same way round as [`StageDocument::stands_on`] and
    /// [`StageDocument::platform`], which is where what either of them means is
    /// written down.
    pub stands_on: Option<Vec<String>>,
    pub platform: Option<String>,

    /// The device it is on where that is not here — see
    /// [`StageDocument::device`].
    pub device: Option<String>,

    /// The markdown, or `None` where the brief the entry names is not there to
    /// read.
    pub markdown: Option<String>,
}

/// The roadmap as the Timeline shows it: what it is called, and every stage
/// against whether it is checked.
///
/// No id and no stamp of its own, for the reason the task list beside it has
/// none: it is read out of `docs/roadmaps/` each time the Conversation is, so
/// what it says is what the Worktree holds now. The moment the roadmap landed is
/// stamped all the same — see [`StageListReached`]. It opens, in both of the
/// places it is drawn, and what a details pane shows of it is not the list again
/// but the briefs its entries name — see [`RoadmapPane`], which is its own
/// request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StageListEvent {
    /// The roadmap's directory under `docs/roadmaps/` — `mvp` — which is its
    /// identity: what a stage's brief sits beside, and what whoever starts the
    /// next stage is pointed at.
    pub name: String,

    /// `ROADMAP.md`'s own heading, which is prose the roadmap wrote about
    /// itself. Empty where it wrote none.
    pub title: String,

    /// In the order the roadmap has them, which is the order they get worked in.
    pub stages: Vec<StageEntry>,
}

/// One stage of a roadmap: the number it answers to, what it is called, where it
/// is, and the Conversation working it where there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StageEntry {
    /// As the roadmap writes it, zero-padding and all — `01`.
    pub number: String,

    pub title: String,

    /// Where the stage is: the word the card's row says in place of the *done*
    /// and *to do* it used to work out from the box.
    ///
    /// The server's answer rather than the viewer's — see [`StageState`] and the
    /// server's `stages` module, which is where the record and the boxes are put
    /// together. A task's box is still a box, there being no record beside a
    /// backlog to say anything else about it: see [`TaskEntry::done`].
    pub state: StageState,

    /// **Which Conversation** the stage is, where Verkstead's record holds one —
    /// which is what the card's row leads to, that Conversation being where the
    /// stage is being worked and where its pull request and its review end up.
    ///
    /// Off the same row the state came from, so a row cannot lead to one
    /// Conversation while saying where another had got to: where a stage was
    /// attempted twice, this is the attempt whose standing is the one believed —
    /// see the store's `StageStandings`, which answers both off the one row.
    ///
    /// `null` where the record holds no row for the stage, which is a row that
    /// leads nowhere and reads as every row did before this. Two kinds of stage:
    /// one nothing has started — every state but [`Done`](StageState::Done),
    /// [`InProgress`](StageState::InProgress), [`WaitingToJoin`](StageState::WaitingToJoin)
    /// and [`Halted`](StageState::Halted) — and one worked by hand or by the old
    /// tools, whose box is the whole of what says it is over.
    pub conversation: Option<i64>,
}

/// Where one stage of a roadmap is, as the card's row and the pane's heading say
/// it.
///
/// The server's own reading, which is the whole point of it being a word on the
/// wire rather than a box: with stages worked side by side, each branch carries a
/// `ROADMAP.md` of its own and the boxes stop being one fact, while Verkstead's
/// record of the stage Conversations is one — so the viewer is told where a stage
/// is and never works it out. Two of these come off the running server rather
/// than off the record alone — what it is holding before a finish, and how many
/// places it has left — so each of them is what it was at the moment the page was
/// drawn. See the server's `stages` module for the rule, and
/// [ADR-0021](../../../docs/adr/0021-parallel-stages.md).
///
/// A roadmap the record holds no rows for — one worked by hand or by the old
/// tools — comes out [`Done`](StageState::Done) or [`ToDo`](StageState::ToDo)
/// throughout, off its boxes alone, which is exactly how it has always read.
///
/// Flat on the wire — `{"state": "WaitingOn", "stages": ["02"]}` — the way
/// [`DependencyState`](crate::DependencyState) is, so the viewer
/// narrows on a field rather than unwrapping a variant name. One of these states
/// carries something beside its word, and a state said one way here and another
/// way there would be two states to the person reading them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state")]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum StageState {
    /// Its work is finished: the record says the stage settled, or it holds no
    /// row for the stage and the box is ticked.
    Done,

    /// The record has it in flight and nothing else is true of it: somebody — or
    /// some unattended run — is on it now.
    InProgress,

    /// Every task of it is done, and its finish is held until the stages already
    /// in its roadmap's chain have settled — see the server's `joins` module, which
    /// is the hold, and ADR-0021's *The chain*.
    ///
    /// The record has such a stage in flight, and this is the more particular thing
    /// to say about it, so it wins over [`InProgress`](StageState::InProgress). It
    /// loses to [`Halted`](StageState::Halted): a Conversation that has stopped is
    /// being held by nothing.
    ///
    /// **Which stage it is waiting on is not said here.** The word says that the
    /// finish is waiting; the Notice on that stage's own Timeline says which stage
    /// of the roadmap it is behind and why, and a card's row has no room for the
    /// second.
    ///
    /// Read off the running server's own register rather than off anything stored,
    /// exactly as the sidebar's *Waiting to join* label is — see
    /// [`ConversationEntry::waiting_to_join`] — so the two cannot disagree about one
    /// stage. Which means a server that has just come back is holding nothing, and
    /// such a stage reads *in progress* again until the resume takes it up and finds
    /// it held a second time.
    WaitingToJoin,

    /// Its Conversation has stopped, or the record says it was abandoned: closed
    /// without ever having wrapped up.
    ///
    /// One word for both, because what a reader does about either is the same —
    /// go and look at that Conversation — and it is *not* in progress, which is
    /// the distinction worth drawing. A halted stage holds up only the stages
    /// that stand on it.
    Halted,

    /// Nothing has started it, and its own line says what it is standing behind:
    /// the stages it declared it stands on that have not settled yet.
    ///
    /// A **declaring** roadmap's state and only one of those. A roadmap that
    /// declares on no line is scheduled as each stage standing on the one before
    /// it, but that is the scheduler's reading of silence rather than anything the
    /// roadmap says, so saying this about a line that declares nothing would be
    /// the viewer inventing a declaration. Such a stage reads
    /// [`ToDo`](StageState::ToDo), exactly as it always has.
    WaitingOn {
        /// The ones that have not settled, by the labels the roadmap's own lines
        /// carry — `["02"]` — zero-padding and all, because those are what the
        /// human reads the lines by. Never empty: a stage whose every dependency
        /// has settled is not waiting on any of them.
        ///
        /// A part of what the line declared rather than the whole of it — the
        /// whole is [`StageDocument::stands_on`], which the pane says beside this
        /// and which does not move as the roadmap runs.
        stages: Vec<String>,
    },

    /// Nothing has started it, it stands on no other stage, and the roadmap's own
    /// Conversation — the one that wrote it — has not settled: its wrap-up, the
    /// review among it, is still going on.
    ///
    /// Beside [`WaitingOn`](StageState::WaitingOn) rather than inside it, because
    /// what it waits on is not a stage and that variant's `stages` is never
    /// empty. Any roadmap's, declaring or not: a stage that stands on nothing
    /// stands on the roadmap being reviewed, and that is the scheduler's rule
    /// rather than a reading of what the lines declare.
    WaitingOnTheRoadmap,

    /// Nothing has started it and nothing about the roadmap is what holds it: it
    /// is **ready** — every stage it stands on has settled — and there is nowhere
    /// to run it.
    ///
    /// One word for the two limits there are: how many stages of its own roadmap
    /// run at once, and how many Conversations the whole server runs at once. The
    /// reader's next move differs between them — the first is waited out by a
    /// stage of that roadmap settling and the second by anything anywhere coming
    /// free — but a card's row has no room to say which, and the Timeline of the
    /// Conversation that held it already does.
    ///
    /// Told apart from [`WaitingOn`](StageState::WaitingOn), which is the
    /// distinction that earns this its own word: a stage waiting on a dependency
    /// waits on work, and this one waits on the machine. A roadmap gone quiet with
    /// ready work in it would otherwise read as a roadmap the scheduler forgot.
    ///
    /// Worked out afresh from the declarations, the record, the boxes and the two
    /// limits every time it is asked, the way the look that spends freed places
    /// works it out — so it is what it was at the moment the page was drawn, and
    /// nothing about the waiting is stored.
    WaitingForAPlace,

    /// Everything else: nothing has started it and nothing says why.
    ToDo,
}

/// The pull request as the Timeline shows it: what it is called and what number
/// it answers to, with a way out to GitHub itself.
///
/// An id and a stamp of its own, unlike the task list beside it, because a pull
/// request is the whole of what it says: the finish step opened one at a moment
/// worth keeping, and the Conversation moved into Wrapping on the strength of
/// it. What is not on the record is what the PR holds — see
/// [`PullRequestDetails`], which the details pane fetches when somebody opens
/// this.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PullRequestEvent {
    pub id: i64,

    /// When it reached the Timeline, RFC 3339 — which is when Verkstead found
    /// it rather than when GitHub opened it, the two being a finish step apart.
    pub at: String,

    /// The number GitHub gave it, which is what everybody calls it by.
    pub number: i64,

    /// Its title, which is the feature name the finish step gave it.
    pub title: String,

    /// The whole URL, because merging is the human's act and this is the way to
    /// where they do it.
    pub url: String,

    /// Which repository it was opened in, where that is not the Conversation's
    /// own.
    ///
    /// `None` is the work's own repository and draws nothing, by the rule a
    /// commit's label follows: an unlabeled card means the repo the Conversation
    /// is in, and the label earns its place when the pinned block holds a
    /// companion's pull request as well.
    pub repo: Option<String>,

    /// How the checks on it were getting on the last time anything asked, or
    /// nothing where nothing has — a pull request in a repository with no CI,
    /// and one opened before Verkstead started writing this down.
    ///
    /// The aggregate rather than the checks, because what the card has room for
    /// is one icon: which of the three a suite is, and not what each of them is
    /// called.
    ///
    /// It can be stale, and on a Conversation nothing is watching any more it
    /// will be: what keeps it fresh is the checks watcher, and that stops when
    /// the wrap-up is over.
    pub checks: Option<CheckRollup>,

    /// And whether it merges into its base, as the last look at GitHub found it
    /// — or nothing where nothing has looked.
    ///
    /// Beside the rollup because it is the same kind of fact: a reading of
    /// GitHub written down when something asked, drawn as a mark on the card,
    /// and stale on a Conversation nothing is watching. What keeps this one
    /// fresh outlives the wrap-up, though — a sweep asks about a Done
    /// Conversation's pull requests every quarter of an hour until each is
    /// merged or closed.
    ///
    /// Unlike the rollup, a companion's card carries its own: whether a branch
    /// conflicts with its base is a fact about that branch, and it is written
    /// down per pull request rather than per Conversation.
    pub merging: Option<Merging>,
}

/// How a pull request's checks are getting on, taken all together.
///
/// The store's own word, carried across the wire — see the reading behind it
/// there. Three states and no fourth: *nobody has asked* is the absence of one
/// rather than a variant, which is a card with no icon on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CheckRollup {
    Passed,
    Running,
    Failed,
}

/// And whether it merges into its base.
///
/// The store's own word again, and two rather than GitHub's three for the reason
/// it keeps two: a GitHub that has not worked the answer out yet is *not known*,
/// and not knowing is the absence of this rather than a word in it — the same
/// card with no mark on it that a pull request nothing has asked about draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Merging {
    /// GitHub says it merges, which is a card with nothing to draw about it:
    /// merging cleanly is what a pull request is expected to do.
    Cleanly,

    /// GitHub says it does not, and nothing lands until somebody resolves it.
    /// The one of the two the card has a mark for.
    Conflicting,
}

/// What is on a pull request now: the commits it carries, what GitHub is running
/// against it, and what has been said about it.
///
/// Its own request rather than a field on the Conversation, for the reason a
/// commit's diff is one — and for a further reason of its own: reading this is
/// asking GitHub, over the network, through the host's `gh`. A Timeline that
/// carried it would make an API call every time an open page heard the world
/// moved.
///
/// Fetched rather than remembered, in the same spirit the task list is read off
/// the Worktree: a PR is being worked on while the human is looking at it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PullRequestDetails {
    /// Oldest first, as GitHub lists them, which is the order they landed.
    pub commits: Vec<PullRequestCommit>,

    pub comments: Vec<PullRequestComment>,

    /// Every check GitHub is running against it, in the order GitHub lists
    /// them. Empty where there are none, which is a repository with no CI.
    ///
    /// Each of them rather than the one word the card draws — see
    /// [`CheckRollup`]. What the card has room for is which of the three a
    /// suite is; this is the pane somebody opens to find out *which* check is
    /// red and where its run is.
    pub checks: Vec<PullRequestCheck>,
}

/// One commit of a pull request: what it is, and what it was called.
///
/// Not a [`CommitEvent`]: that is a commit Verkstead watched land on the branch
/// and put on the Timeline, with counts of what it moved and a diff behind it.
/// This is a line of a list GitHub keeps, and the two can differ — a branch that
/// was rebased after the PR opened has commits on the PR that are on no
/// Timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PullRequestCommit {
    /// The full hash, as everything on this wire carries one: the page shortens
    /// it for reading.
    pub sha: String,

    /// The first line of the commit message.
    pub subject: String,
}

/// One comment on a pull request: who said it, when, and what they said.
///
/// The body arrives rendered, like everything else an outsider wrote — a comment
/// is markdown, and it is markdown from the public internet, so it is sanitized
/// on this side of the wire rather than put in a page raw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PullRequestComment {
    /// The login of whoever left it. Empty where the account has gone, which is
    /// a comment to draw rather than a reason to refuse the pane.
    pub author: String,

    /// When it was made, RFC 3339, as GitHub stamped it.
    pub at: String,

    pub html: String,
}

/// One check GitHub is running against a pull request, as the details pane
/// receives it: what it is called, how it is getting on, and where its run is.
///
/// A line of a list GitHub keeps, in the spirit [`PullRequestCommit`] is one:
/// read at the moment the pane is opened rather than written down, because a
/// suite is still running while the human is looking at it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PullRequestCheck {
    /// What GitHub calls it, which is what the human calls it by.
    pub name: String,

    pub how: Checked,

    /// Where its run is, as GitHub gave it — the one thing a red check cannot
    /// be read without. Empty where GitHub gave none, which is a check drawn as
    /// its name and nothing to follow.
    pub link: String,
}

/// How one check is getting on.
///
/// The same three words as [`CheckRollup`] and not the same thing: this is one
/// check and that is a whole suite taken together. Three rather than GitHub's
/// dozen, because three is what anybody does anything about — a red one is the
/// thing to go and look at, one still running is nothing to do yet, and the
/// rest are green.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Checked {
    Passed,
    Running,
    Failed,
}

/// A commit as the Timeline shows it: what it was called, and how much of the
/// repository it moved.
///
/// The line and not what is behind it. A commit's summary and its diff are what
/// the details pane fetches — see [`CommitPane`] — and the Timeline is re-read
/// every time an open page hears the world moved.
///
/// There is no state here and no action on it. Commits are viewable and nothing
/// else: the design gives them no per-commit review, because feedback about the
/// work consolidates in the wrap-up phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CommitEvent {
    pub id: i64,

    /// When it reached the Timeline, RFC 3339. Which is when Verkstead noticed
    /// it rather than when it was committed — the two are a poll apart, and the
    /// Timeline is a record of what Verkstead saw happen.
    pub at: String,

    /// The full hash. Full, because what it takes for a short one to be
    /// unambiguous grows with the repository — the page shortens it for
    /// reading, which is a different thing from recording one shortened.
    pub sha: String,

    /// The first line of the commit message.
    ///
    /// It comes from the Event because it cannot come from the diff: the diff
    /// arrives headerless, which is what lets it be rendered by the same
    /// renderer an attached Diff is.
    pub subject: String,

    pub files: i64,
    pub insertions: i64,
    pub deletions: i64,

    /// Which repository it landed in, where that is not the Conversation's own.
    ///
    /// `None` is the work's own repository and draws nothing: an unlabeled card
    /// means the repo the Conversation is in, and the label earns its place when
    /// a Timeline carries more than one repository's commits.
    pub repo: Option<String>,

    /// Whether it is a merge: the commit a resolution session left behind where
    /// it brought the base branch in and settled the conflicts.
    ///
    /// What it carries is the hunks the agent resolved, so its counts and its
    /// diff are an ordinary small commit's and it would read as one. The card
    /// labels it instead, beside the hash and in the register the Repo label
    /// above is drawn in — a quiet word saying which of two things this row is,
    /// rather than anything waiting on the human.
    ///
    /// `false` is the ordinary commit, and also every commit recorded before
    /// this was kept: those draw the card they have always drawn.
    pub merge: bool,
}

/// One commit, as the details pane receives it: what it said about itself, and
/// what it changed.
///
/// Its own request rather than a field on the Conversation, for the reason a
/// Capture is: a Timeline is read every time an open page hears the world
/// moved, and a commit is read whole when somebody opens the one Event it
/// belongs to.
///
/// The diff is rendered with the folds and the highlighting an attached Diff
/// already gets, because it is the same renderer on the same kind of input — see
/// [`crate::diff`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CommitPane {
    /// The Commit Summary, rendered and sanitized like every other document an
    /// agent wrote — `null` where the commit carried none, which is every
    /// bookkeeping commit and every commit recorded before summaries were kept.
    pub summary: Option<String>,

    /// Whether that summary came out holding a Diagram, and so whether the pane
    /// carries the client-side renderer at all.
    ///
    /// Answered here, off the HTML above, exactly as a Set's own flag is — see
    /// [`crate::SetView::diagrams`]. It travels with the pane because it is a
    /// fact about this commit's own account of itself, and because mermaid is
    /// megabytes: the pane that asks for the bundle is the one with something to
    /// draw with it. `false` where there is no summary, there being nothing
    /// there to hold a Diagram.
    pub diagrams: bool,

    /// `null` where the commit changed nothing a diff can show, which is an
    /// empty commit or a merge that resolved nothing — one whose parents agreed,
    /// its combined diff being the hunks it settled and there being none. A
    /// commit the repository no longer has is not this: it is a 404, because
    /// there is nothing there to draw a pane about.
    pub diff: Option<DiffView>,
}

/// The handoff document as the page receives it.
///
/// HTML alone, unlike the Brief, which travels as its source as well: the Brief
/// is the one document on this wire the human edits, and this one nobody does.
/// It is the agent's account of what was settled, fixed at the moment the
/// grilling ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct HandoffEvent {
    pub id: i64,

    /// When it reached the Timeline, RFC 3339.
    pub at: String,

    /// Rendered and sanitized by the server on the way out, as every piece of
    /// agent markdown on this wire is.
    pub html: String,
}

/// A Memo as the page receives it: what the session named it and wrote, who it
/// was, and whether it has been taken back since.
///
/// HTML alone, like the handoff and for its reason: nobody edits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct MemoEvent {
    pub id: i64,

    /// When it was left, RFC 3339.
    pub at: String,

    /// What the session named it, on one line. `None` for a Memo left before
    /// there were titles, whose card shows the body's first line instead.
    pub title: Option<String>,

    /// Rendered and sanitized by the server on the way out, as every piece of
    /// agent markdown on this wire is.
    pub html: String,

    /// The words the card is stamped with — *the session that worked task 03*.
    pub left_by: String,

    /// The Event of the session's own output it was left out of, on the same
    /// Timeline, so the pane can open that session.
    pub left_in: i64,

    /// `None` while it still stands, and is still in every later prompt.
    pub retired: Option<MemoRetirement>,
}

/// A Memo taken back: by whom, why, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct MemoRetirement {
    /// Words on the pattern of [`MemoEvent::left_by`], or *you* for the human.
    pub by: String,

    /// Why, where whoever retired it said. Text rather than HTML: it is one
    /// line, set under the card's head.
    pub reason: Option<String>,

    /// RFC 3339.
    pub at: String,
}

/// What a Retire or a Restore pressed on a Memo's card answers with: the card
/// as it now stands, for the page to redraw from.
///
/// The Memo whatever the press found, rather than a word for each way it could
/// have gone: a Retire on one another device already retired and a Restore on
/// one already standing both leave it the way the human asked, and the card is
/// what says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum MemoPressed {
    Memo(MemoEvent),

    /// No Memo of this Conversation's has that id.
    NoSuchMemo,
}

/// A notice as the page receives it: what Verkstead did, and when.
///
/// HTML alone, like the handoff and unlike the Brief: nobody edits it. Rendered
/// on the way out all the same, because a notice says which stage it started and
/// what the branch is called, and those are worth setting in a code span rather
/// than running into the prose around them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NoticeEvent {
    pub id: i64,

    /// When it was said, RFC 3339.
    pub at: String,

    /// Rendered and sanitized by the server on the way out, as every piece of
    /// markdown on this wire is.
    pub html: String,

    /// The login this Notice offers, where it is the stop of a run whose account
    /// signed out and the Profile is bound on this device (ADR-0022). `None`
    /// everywhere else — the Notice of a Profile not bound here names the device to
    /// log in on instead, and a stop that has been resumed offers nothing.
    pub log_in: Option<NoticeLogIn>,
}

/// The Log in press on a signed-out stop's Notice: which Profile it logs in,
/// and what the modal calls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NoticeLogIn {
    /// The Profile, by its uuid. Always a Claude or an Antigravity CLI one:
    /// those are the harnesses Verkstead runs a login for.
    pub profile: String,

    /// What it runs, which the modal names.
    pub agent_type: crate::AgentType,

    /// What the human called it, where they called it anything — which the
    /// modal reads beside the harness, the way the Profile's card does.
    pub name: Option<String>,
}

/// A Manual Task as the page receives it: what was asked for, and when.
///
/// HTML alone, like the Notice beside it and unlike the Brief: it is a moment on
/// the record rather than a document anybody goes back and edits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ManualTaskEvent {
    pub id: i64,

    /// When it was asked for, RFC 3339.
    pub at: String,

    /// Rendered and sanitized by the server on the way out, as every piece of
    /// markdown on this wire is.
    pub html: String,
}

/// A steer as the page receives it: when, where the human sent it, and what
/// they wrote to send it there with.
///
/// The one Event that is sometimes a move and sometimes a document. A steer
/// into Wrapping or Done says nothing but the state, like the move it stands
/// above; a steer into Implementing carries the instruction the session was set
/// going on, and one into Follow-up the brief it was, which is the whole of what
/// that session was asked to do. A steer into Grilling carries a document too,
/// and that one arrives as a Brief Event of its own — it opens a round, and a
/// round starts from a Brief.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerEvent {
    pub id: i64,

    /// When it was steered, RFC 3339.
    pub at: String,

    /// The state the human moved it into.
    pub target: Lifecycle,

    /// The id of the state its Process declares, which is what the card's
    /// word is read off — see [`ProcessEntry::states`].
    ///
    /// Every target but Done, whose word is Verkstead's: the five written as
    /// data name their states with the words the record holds, so a steer
    /// into Verkstead's own Wrapping carries `wrapping` here exactly as a
    /// plugin's Process carries whatever it called its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub declared: Option<String>,

    /// The instruction they steered it with, rendered and sanitized on the way
    /// out as every piece of markdown on this wire is — and `None` for every
    /// steer that carried nothing written.
    pub html: Option<String>,

    /// And the rest of the form that press filled: the ticks, the Pairing and
    /// the companion rows it asked for.
    ///
    /// `null` is a steer recorded before any of this was written down, which
    /// the pane draws with the fields it has — the target and the body — rather
    /// than as a form whose every box was left empty. See
    /// [`SteerRecordView`].
    pub record: Option<SteerRecordView>,
}

/// Everything a steer settled that its own body cannot hold, as the pane draws
/// it back.
///
/// The form frozen: what the human ticked, what they picked to run the work,
/// and which repositories they asked for beside it. Read-only from the moment
/// it lands — the press is over, and what this is, is the record of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerRecordView {
    /// Whether the round a steer into Grilling opened was primed with
    /// everything already answered.
    pub digest: bool,

    /// And whether the session running at the submit was ended where it stood.
    pub interrupt: bool,

    /// What the picker was on, which the steer settled as the Conversation's
    /// own.
    pub pairing: SteerPairingView,

    /// The Repos the steer put into the sandbox, one entry per row ticked.
    pub added: Vec<SteerAdditionView>,

    /// And the companions already there it opened up, one per row ticked up.
    pub upgraded: Vec<SteerUpgradeView>,
}

/// The Pairing a steer recorded, as it reads now.
///
/// Three states rather than a nullable Pairing, because the middle one is a
/// fact about the record rather than an absence: a steer into Done picked
/// nothing, and a steer whose account has been removed since picked something
/// that is gone. A pane that drew them the same would say *nothing picked* over
/// a choice the human made.
///
/// The size lint is left alone here for [`crate::PickedView`]'s reason, which is
/// the same shape and the same Profile inside it.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerPairingView {
    /// Nothing was picked: a steer into Done, where nothing runs and so nothing
    /// is picked to run it.
    Nothing,

    /// One was picked and the Profile it named has been removed since, so there
    /// is no account left to name it by.
    Removed,

    /// The Profile as it stands and the model picked beside it, which the page
    /// reads the way its picker reads a row.
    Under(PairingView),
}

/// One Repo a steer put into the sandbox, as the record keeps it.
///
/// [`CompanionAddition`] said the other way round: that is what a submit asks
/// for, by the id the page picked it by, and this is what it came to, by the
/// name a reader wants. A share carries these, so the path is not among them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerAdditionView {
    /// What the Repo is called.
    pub repo: String,

    pub mode: CompanionMode,

    /// The branch of that repository's own its checkout came off, or `null` for
    /// the rule: that repository's default branch as origin held it.
    pub base_ref: Option<String>,

    /// What a read-write one's branch was called, or empty for *mirroring* —
    /// the Conversation's own branch name.
    pub branch: String,
}

/// And one companion the steer opened up, which carries the one field an
/// upgrade settles — see [`CompanionUpgrade`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerUpgradeView {
    pub repo: String,

    /// What the branch cut in it was called, or empty for *mirroring*.
    pub branch: String,
}

/// The **Resolve conflicts** press as the page receives it: when, and nothing
/// else.
///
/// Nothing else because there is nothing else. Where it sends the work is always
/// Wrapping, which the move under it says; what it was about is the pull
/// requests the record says conflict, which the cards above it draw. The row is
/// the deciding, and the deciding is the whole of what it holds.
///
/// So the words are the viewer's, as a move's are — see [`SteerEvent`], whose
/// sentence this one stands beside and must not be mistaken for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ResolveConflictsEvent {
    pub id: i64,

    /// When it was pressed, RFC 3339.
    pub at: String,
}

/// A move as the page receives it: when, and to what.
///
/// No rendered body, unlike the Brief — there is no markdown in a move. What the
/// Timeline draws is a sentence of the viewer's own making from the one state,
/// because the wording belongs to whoever is reading it rather than to the
/// record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct MovedEvent {
    pub id: i64,

    /// When it moved, RFC 3339.
    pub at: String,

    pub state: Lifecycle,

    /// The id of the state its Process declares, which is what the line's
    /// word is read off — see [`ProcessEntry::states`].
    ///
    /// Every move but the three Verkstead words itself: Draft, Done and
    /// Closed. The five written as data name their states with the words the
    /// record holds, so a move into Verkstead's own Wrapping carries
    /// `wrapping` here exactly as a plugin's Process carries its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub declared: Option<String>,
}

/// A Conversation's declared state, named by its Process and its id there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct DeclaredState {
    pub process: ProvidedProcess,
    pub state: String,
}

/// The Brief as the page receives it: rendered for reading, and as it was
/// written for editing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BriefEvent {
    pub id: i64,

    /// When it was written, RFC 3339.
    pub at: String,

    /// The markdown the human last wrote, for the field they write it in.
    pub markdown: String,

    /// The same, as HTML — rendered and sanitized by the server on the way out.
    pub html: String,

    /// Whether this Brief is done being written: the round it belongs to has
    /// been grilled, so it is the record of what that round was built from
    /// rather than a document to edit.
    ///
    /// The server's rule rather than something the page works out from the
    /// Conversation around it, as `ready_to_grill` is — and it is a fact about
    /// one Brief rather than about the Conversation, because a Conversation gets
    /// one Brief per round and what is true of them differs: an adopting
    /// Conversation's first Brief is frozen from the start — it is the stage
    /// brief, and nobody here writes it.
    pub frozen: bool,
}

/// A session's output as the Timeline carries it: how far its conversation has
/// got, the last thing that was said, what it was run under, and whether more
/// is coming.
///
/// The summary and not the Capture. A grilling session prints megabytes over
/// an hour, and the Timeline is re-read every time an open page hears the world
/// moved — so what a Conversation carries is this handful of facts, and the
/// Capture is fetched by the pane that shows it.
///
/// Carries rather than shows, because the card draws some of it: the turns, the
/// liveness, and the reading of the Pairing it ran under. What it printed is not
/// drawn anywhere — see [`latest`](AgentOutputEvent::latest).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AgentOutputEvent {
    pub id: i64,

    /// When the session started, RFC 3339.
    pub at: String,

    /// How many lines it has printed.
    pub lines: i64,

    /// How many turns its conversation has taken, as the Transcript pane draws
    /// them — which is the metric the row and the pane show.
    ///
    /// `null` where the session keeps no log, and the two places that show this
    /// show nothing at all rather than a zero: a session with no Transcript has
    /// no turns to be wrong about. Not the same as a count of none, which is a
    /// session that has a log and has not said anything into it yet.
    pub turns: Option<i64>,

    /// The last thing the agent said, off its own log — or, where it kept none,
    /// the last line it printed with the terminal's control sequences taken
    /// out. Empty where it has said nothing yet.
    ///
    /// **No card draws this**, and one did: it was the line a session's card
    /// ended on until the card gave the room to what the run was launched
    /// under, reading output being the details pane's job. It stays because it
    /// is the summarising itself — that the line quoted is what the *agent*
    /// said and not what a tool or the backend did — and this payload is the
    /// only place that reading can be seen from outside, which is what the
    /// sessions suite reads it as.
    pub latest: String,

    /// Whether the session writing this is still running.
    ///
    /// Not something the record holds: a running session is a process, and what
    /// knows about one is the server that started it. A Verkstead that has been
    /// restarted has no sessions, which is why this is read off what is running
    /// rather than off what was written.
    pub running: bool,

    /// And whether that session has stopped printing — quiet long enough for
    /// the mark to say it is sitting there rather than working.
    ///
    /// Beside `running` rather than instead of it, because the two are
    /// different questions and a page draws three answers from them: no mark,
    /// a turning ring, and a still one. Always `false` where nothing is
    /// running, which is what makes those three the only ones there are.
    ///
    /// Computed on every read, off the same clock that ends a session that has
    /// gone quiet — so a page opened onto a session that has been idle for an
    /// hour says so at once rather than waiting to be told.
    pub idle: bool,

    /// The name of the Agent Profile this session was launched from.
    ///
    /// Off the record rather than off what is running: it is written down as
    /// the session starts and stays true afterwards, so a Profile renamed or
    /// deleted since — and a Verkstead restarted since — leaves this saying
    /// what actually ran.
    ///
    /// `null` twice over: a session started before Verkstead wrote it down, and
    /// one launched under a Profile nobody named. Neither is a name to show, so
    /// both draw as the harness and the model alone.
    pub profile: Option<String>,

    /// And the model it was launched on, as the raw id: `claude-opus-5` rather
    /// than "Opus 5". Prettifying is the viewer's, so a model nothing here has
    /// heard of still reaches the human as its id.
    ///
    /// `null` beside a `profile` that is there is a Pairing that named no model
    /// at all; `null` beside a `profile` that is not is a session from before
    /// either was recorded.
    pub model: Option<String>,

    /// And which agent ran it, which is what says whose mark goes beside the
    /// reading — the id a Profile names its harness by.
    ///
    /// Off the record beside the other two and for their reason. `null` for a
    /// session started before this was written down, which the reading draws
    /// without a mark rather than guessing one.
    pub agent_type: Option<crate::AgentType>,

    /// And which release of that harness ran it: `2.3.0` for an OpenCode
    /// session launched on opencode 2.3.0.
    ///
    /// **What makes a behaviour read off a transcript attributable.** An
    /// escape sequence, a store schema, the shape of a tool call: each was
    /// measured against some release, and a record that said only *OpenCode*
    /// would leave a run from before an upgrade and one from after it reading
    /// alike. Off the record beside the three above and for their reason.
    ///
    /// `null` wherever there is nothing true to say: a harness whose release
    /// Verkstead does not read — which is every one but OpenCode — one that
    /// was not on this machine when the session started, and a session from
    /// before any of this was written down. The reading says nothing rather
    /// than guessing.
    pub release: Option<String>,
}

/// A Question Set as the Timeline shows it: what it was called, the table of
/// what was asked against what was decided, and where it stands.
///
/// The table and not the Set. The design gives a Question Set a summary of
/// number, question and answer in the Timeline and the whole document in the
/// details pane, and the two are different sizes: a Set carries a Preface, every
/// Option of every Question and the whole uncommitted Diff of the repository it
/// was asked from, and the Timeline is re-read every time an open page hears the
/// world moved.
///
/// `set_id` is what the details pane fetches the document by, through
/// `/api/ui/sets/{id}` — the Set's own id rather than this Event's, because a
/// Set answered anywhere is the same Set here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct QuestionSetEvent {
    pub id: i64,

    /// When the Set was put, RFC 3339.
    pub at: String,

    pub set_id: i64,

    pub title: String,

    /// One row per Question and Sub-question, in the order the agent asked
    /// them.
    pub rows: Vec<SetRow>,

    /// Whether it is still waiting on the human, and what became of it if not.
    /// The same verdict the Set's own sheet carries, from the same registry of
    /// held waits — this is a Timeline the human answers from.
    pub standing: Standing,

    /// What answering it put on the Conversation, in the order it was picked:
    /// the line under the Set's Event that says so, in the shape a steer's line
    /// takes (ADR-0028). Empty for nearly every Set, and for any that has not
    /// been answered.
    pub added: Vec<Added>,

    /// Whether answering it ended the session waiting on it and carried it on in
    /// a sandbox with what was added — said at the end of the same line.
    #[serde(default)]
    pub carried_on: bool,

    /// Whether Verkstead asked it rather than an agent, which the card says
    /// (ADR-0029, *Verkstead asks with a Question Set of its own*).
    #[serde(default)]
    pub by_verkstead: bool,

    /// What its lock says, where it was locked with a line: drawn in place of
    /// *closed unanswered*, which is a human's lock and not this one. Only
    /// Verkstead locks with one — its own Set, settled by the device it was
    /// waiting on answering. Or the line beside its answer, where Verkstead
    /// acted on it and the device it named was asleep.
    #[serde(default)]
    pub lock_line: Option<String>,
}

/// A Question Set the Timeline cannot draw a table for, because this build
/// cannot read the body it was stored as.
///
/// What it carries is the reason and no more. There is no title — that is in the
/// body with everything else — and no standing, because a Set nobody here can
/// read is not one anybody is going to answer. The stored body itself is what
/// the details pane fetches, through the same `/api/ui/sets/{id}` a readable Set
/// is opened by: it is the same Set reached the same way, and what comes back
/// says which of the two it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct UnreadableSetEvent {
    pub id: i64,

    /// When the Set was put, RFC 3339.
    pub at: String,

    pub set_id: i64,

    /// What deserializing the stored body said. On the row rather than behind
    /// the fetch, because it is one line and it is the whole of what happened:
    /// a reader who has to open the Event to find out why a row says nothing has
    /// been told nothing by the row.
    pub why: String,
}

/// One row of a Question Set's Timeline table: the number it answers to, what
/// was asked, and what was decided.
///
/// Plain words in both columns rather than the rendered HTML the Set page draws.
/// A row is one line in a list of Events — the markup would have to come back
/// out to fit, which means a parser on the browser's side of the wire, the one
/// thing rendering on the server is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SetRow {
    /// `Q7` for a Question, `Q7a` for a Sub-question.
    pub name: String,

    /// Whether this row is a Sub-question, so the table can indent it under the
    /// Question it belongs to.
    pub nested: bool,

    /// What was asked, as plain words.
    pub question: String,

    /// What was decided, as plain words: the Option that was chosen, whatever
    /// was written, or both. Empty where nothing was — a Question left open, a
    /// Heading that asked nothing, or a Set still waiting on the human. Which of
    /// those it is, the Set's `standing` says.
    pub answer: String,
}

/// One session's Capture, whole, as the details pane receives it.
///
/// Byte for byte, control sequences and all: what a terminal was sent is what a
/// session said, and a Capture that had been tidied up would be a record of
/// something else.
///
/// Not quite all of it is the agent's own word. What bwrap says when it will
/// not start is said on the terminal Verkstead began it on, so it arrives here
/// too, where it happened and in among whatever else was printed. On a session
/// that never started it is the only account of why — which makes the Capture
/// the place for it, being where somebody looking at a session that said
/// nothing is already looking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Capture {
    pub text: String,
}

/// One session's Screen: the grid its Capture leaves on a terminal.
///
/// Not the bytes and not a picture of them — the escape sequences that would
/// paint the grid as it stands, which is what the terminal in the details pane
/// is fed. The server holds the terminal that decided them and hands over the
/// repaint; the browser's copy is a window onto that one rather than a second
/// opinion about it (ADR 0007).
///
/// The size comes with it because a repaint means nothing without one: the same
/// sequences put a session's display in different places on a grid of a
/// different width.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Screen {
    pub repaint: String,
    pub columns: u16,
    pub rows: u16,
}

/// What the server says down a live Screen's socket.
///
/// Watching a running session is the one place the viewer is sent something
/// rather than fetching it, so the two things it can be sent say which they are
/// rather than being told apart by shape. A repaint arrives first and whenever
/// the grid has been resized under everybody; what the session printed arrives
/// as it prints it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Shown {
    /// The whole grid as it stands — see [`Screen`]. The first thing a watcher
    /// is sent, so that one attaching halfway through a session sees the
    /// session rather than the rest of it.
    Painted(Screen),

    /// What the session has printed since the last thing said here, to be
    /// written on the terminal the repaint painted.
    Printed(String),
}

/// And what a watcher says back up it.
///
/// Two kinds of thing, each saying which it is: the socket is a conversation in
/// both directions, and what a watcher does to a Screen is look at it a
/// different size, or put something into it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Watching {
    /// How big this watcher's window is. The latest one wins for everybody —
    /// there is one Screen however many devices are watching it — and it
    /// reaches the session's own terminal, so its interface redraws to fit.
    Resized(Size),

    /// What the watcher put in, on its way to the session's own terminal.
    ///
    /// Keystrokes and mouse reports alike: a session whose interface tracks the
    /// mouse is sent a report of every move, click and scroll over its Screen,
    /// down the path a keystroke takes, and neither commits Verkstead to
    /// anything. Whatever the terminal makes of what arrives comes back the
    /// ordinary way, in among what the session printed, because that is the one
    /// account of what happened.
    ///
    /// Text rather than a key: what a terminal takes is bytes, and the browser's
    /// own terminal has already turned a keypress into the ones a session
    /// expects.
    PutIn(String),
}

/// How big a Screen is, in characters.
///
/// Named for the Screen rather than for the window it was measured in, because
/// that is what it becomes: a watcher reports the size of the pane it drew, and
/// the latest one is the size the Screen and the session's own terminal are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

/// The terminals a Conversation has running, as the pane that draws them reads
/// them back.
///
/// Oldest first, which is the order they were opened in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TerminalsView {
    pub live: Vec<TerminalView>,
}

/// One of them: which of the Conversation's it is, whether somebody is
/// working in it, and — where it was opened for a Preview — which, and what
/// its tab is called.
///
/// Nearly nothing, and that is the shape of the thing. A terminal is a shell in
/// a Sandbox and nothing else — no record, no Event, nothing in a Share
/// (ADR 0013) — so what is *on* one arrives down a socket of its own, and what
/// is here is the number the socket is found by and what only the server can
/// say about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TerminalView {
    /// The number this server issued it, which is what its socket and its close
    /// are addressed by and what a tab comes back to after a reload.
    pub number: i64,

    /// Whether something other than the shell is in the foreground of it: a
    /// build, an editor, anything somebody would rather not have killed under
    /// them (ADR 0019, *Tabs and groups*).
    ///
    /// The server's own judgement, read off the pseudo-terminal it holds rather
    /// than asked of the shell — and read by *name*, the shell's own pid never
    /// reaching this side. A platform that cannot tell says busy, so that the
    /// one it cannot tell on confirms every close rather than ending a shell
    /// somebody was in.
    pub busy: bool,

    /// The title of the Preview it was opened for, and `None` for one opened
    /// by **New terminal** (ADR-0024) — and for one whose Preview has been
    /// retired since, which is an ordinary tab from then on.
    pub preview: Option<String>,

    /// What its tab is called, where the server holds a name for it — the
    /// Preview's title, while its run stands — ahead of anything the shell's
    /// own title escape sets. Held here rather than by the page so that a
    /// reattach after a reload brings the name back with the tab, a repaint
    /// carrying the grid and not the title. `None` is a tab called as any tab
    /// is, which is what one is once its run has ended.
    pub title: Option<String>,

    /// What is in front of it, as the server last read it, where it was opened
    /// for a Preview — `None` for every other terminal, nothing being read of
    /// one. See [`InFront`].
    pub in_front: Option<InFront>,
}

/// What is in front of a terminal opened for a Preview: the server's reading of
/// the pseudo-terminal's foreground, taken on a turn while a Code pane is
/// attached and again at every press on the Preview (ADR-0024).
///
/// What the row's icon and the tab's title follow, and what a press is decided
/// by — see [`TerminalOpened`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum InFront {
    /// The run: any process group in front since the command was typed and
    /// before the shell held the front again — each step of a chain is its
    /// own — or the command typed and not yet started, the shell having a
    /// moment to read the line.
    Run,

    /// The shell, at its prompt: the run has ended, or was never seen start.
    Shell,

    /// Something that is neither: a command the human started of their own.
    Other,

    /// Nothing can be said — the platform reads no foreground, which is
    /// Windows. A press there refocuses the terminal and never types into it.
    Unknown,
}

/// What the terminals on a Conversation offered to one device are listening on
/// — the reading a device takes over the link, of the member running them.
///
/// **Only the caller's own.** A terminal is offered to every device that has
/// attached it, from that first attach until the terminal ends, and listed to
/// no other: a device that never attached one reads an empty list, and a device
/// never reads the ports of a terminal only another one attached.
///
/// Oldest terminal first, and each one's ports lowest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PortsView {
    pub terminals: Vec<TerminalPorts>,
}

/// And the same of every Conversation at once: what a member offers the device
/// asking, read over the link whenever that device's knowledge of it may be
/// stale — its Nudge stream to the member taken up, or the member answering
/// again. A Conversation is listed where at least one of its terminals is
/// offered to the caller, lowest id first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct OfferedView {
    pub conversations: Vec<ConversationPorts>,
}

/// One Conversation of that reading: its id, and its [`PortsView`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ConversationPorts {
    pub conversation: i64,
    pub terminals: Vec<TerminalPorts>,
}

/// One of them: which terminal, and the TCP ports something inside it is
/// listening on — any address, either family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TerminalPorts {
    /// The number this server issued it — see [`TerminalView::number`].
    pub number: i64,

    pub ports: Vec<u16>,
}

/// What a press asking for another terminal says: nothing, for one of
/// **New terminal**'s, and the title of the Preview it is opened for, for a
/// press on a row of the Previews box (ADR-0024).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct OpenTerminal {
    #[serde(default)]
    pub preview: Option<String>,
}

/// And what became of asking for another one.
///
/// Named refusals like every other press in the workbench, because each of them
/// is a different sentence to put in front of the human — and because a terminal
/// that could not be opened is one the pane has to say something about rather
/// than one that quietly never appears.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TerminalOpened {
    /// A shell is running in the Conversation's Sandbox, and this is the number
    /// it answers to for as long as the server holds it.
    ///
    /// For a press on a Preview, a new terminal: none of the Preview's was
    /// live, or something else was in front of the newest of them, which is
    /// left alone.
    Opened {
        number: i64,
    },

    /// A press on a Preview whose newest terminal has its run in front, or one
    /// nothing can be said about: that terminal is to be shown, and nothing was
    /// typed into it.
    Refocused {
        number: i64,
    },

    /// A press on a Preview whose newest terminal has its shell in front: that
    /// terminal is to be shown, and the command was typed into it again, which
    /// is a new run.
    Retyped {
        number: i64,
    },

    NoSuchConversation,

    /// There is no Worktree to open one in, which is a Draft and a Conversation
    /// that has been closed. The button is drawn disabled on both; this is that
    /// same rule asked again on arrival, the way every named refusal here is.
    NoWorktree,

    /// No Agent Profile is settled for the work, so there is no account to run
    /// the shell under — a terminal has no role of its own and runs under the
    /// implementation Profile's, or the grilling one's where the implementation
    /// role has none.
    NoProfile,

    /// The Worktree the record names has gone from disk, and could not be made
    /// again from the branch — the branch gone with it, or git refusing. A
    /// Worktree that has merely gone is made again on the press rather than
    /// refused over, so this is the case nothing here could put right.
    WorktreeGone,

    /// It would not start: no Sandbox could be built for the Conversation, or
    /// the shell inside it would not run. The reason is in the server's log —
    /// this is the one refusal with nothing for the human to correct.
    Refused,

    /// It was asked for a Preview, and none stands under that title: retired
    /// since the page read the Conversation, which the next read will show.
    NoSuchPreview,
}

/// And what became of closing one.
///
/// Two answers rather than a status, because one of them is a question put
/// back to the human: a × on a tab whose shell has something running in it is
/// answered with *it is busy* and nothing done, and the press that comes back
/// after they have said yes carries the word that says so (ADR 0019, *Tabs and
/// groups*).
///
/// The reading is the server's own and is taken at the moment of the press,
/// which is what the second half of a two-part close buys: the list a pane
/// loaded with says what was running when it loaded, and a shell somebody
/// started a build in since is busy all the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TerminalClosed {
    /// The shell has been ended and the terminal is off the register — which is
    /// also the answer to closing one that had already ended, a second press
    /// being a close that has already happened rather than news.
    Closed,

    /// Something other than the shell is in the foreground of it, so nothing
    /// was done. Ask, and press again saying it was asked.
    Busy,
}

/// A move as an Event. Nothing to render — see [`MovedEvent`] — but built here
/// beside the Brief so that one place knows how a Timeline is made.
///
/// `declared` is the state's id in the Process, which is what the line's word
/// is read off: the five Processes Verkstead ships name their states with the
/// words the record holds, so a move into Grilling carries `grilling`. The
/// three Verkstead words itself carry none.
pub fn moved_event(id: i64, at: String, state: Lifecycle, declared: String) -> TimelineEvent {
    TimelineEvent::Moved(MovedEvent {
        id,
        at,
        state,
        declared: match state {
            Lifecycle::Draft | Lifecycle::Done | Lifecycle::Closed => None,
            _ => Some(declared),
        },
    })
}

/// And a move into a state a plugin's Process declares, `state` its id there.
pub fn entered_event(id: i64, at: String, state: String) -> TimelineEvent {
    TimelineEvent::Moved(MovedEvent {
        id,
        at,
        state: Lifecycle::Declared,
        declared: Some(state),
    })
}

/// The grilling's proposal as the Set carrying it needs it, with the rationale
/// rendered on the way.
///
/// Here rather than in the server for the reason the Brief's rendering is: this
/// is the crate with the markdown parser in it.
pub fn proposal_view(proposal: &verkstead_schema::Proposal) -> ProposalView {
    ProposalView {
        direction: proposal.direction,
        rationale_html: crate::markdown::to_html(&proposal.rationale),
        wants: proposal
            .wants
            .iter()
            .map(|want| WantView {
                platform: want.platform,
                for_html: crate::markdown::to_inline_html(&want.reason),
            })
            .collect(),
        offers: proposal.offered(),
    }
}

/// A session's output as an Event on the record. Nothing to render either — the
/// summary was worked out as the output arrived — and here for the same reason
/// as the move.
pub fn agent_output_event(session: AgentSession) -> TimelineEvent {
    TimelineEvent::AgentOutput(agent_output(session))
}

/// And the same session as the Event that gets pinned, which is what a session
/// still being written to is.
///
/// Made by the same call as the one on the record, because the two are one card
/// in two places — the arrangement the pull request beside it already has, and
/// for the same reason: a Timeline that built them separately could come to hand
/// over two accounts of one run.
pub fn agent_output_pinned(session: AgentSession) -> PinnedEvent {
    PinnedEvent::AgentOutput(agent_output(session))
}

/// The session itself, which each of the two above wraps in its own kind.
fn agent_output(session: AgentSession) -> AgentOutputEvent {
    AgentOutputEvent {
        id: session.id,
        at: session.at,
        lines: session.lines,
        turns: session.turns,
        latest: session.latest,
        running: session.running,
        profile: session.profile,
        model: session.model,
        agent_type: session.agent_type,
        release: session.release,
        // Idle is a thing a running session is, and the caller reads the two
        // off different places — so the pair is made consistent here rather
        // than at each of them.
        idle: session.running && session.idle,
    }
}

/// What the callers of [`agent_output_event`] and [`agent_output_pinned`] hand
/// over: one session as the store holds it, plus the two facts about it that are
/// the running server's rather than the record's.
///
/// A struct rather than ten arguments, which is why it exists: two call sites
/// build the one card now, and a positional list of that length — five of them
/// nullable, three of them the same shape — is a list a call could get out of
/// order and still compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSession {
    pub id: i64,
    pub at: String,
    pub lines: i64,
    pub turns: Option<i64>,
    pub latest: String,

    /// Whether anything is writing into this Event now, which is the register's
    /// answer rather than the record's.
    pub running: bool,

    /// And whether it has stopped printing, which is only ever true of one that
    /// is running — see [`agent_output`], which is where the pair is made
    /// consistent.
    pub idle: bool,

    pub profile: Option<String>,
    pub model: Option<String>,
    pub agent_type: Option<crate::AgentType>,

    /// And which release of it, which is the record's too — see
    /// [`AgentOutputEvent::release`].
    pub release: Option<String>,
}

/// A Question Set as an Event, summarised on the way.
///
/// The Answers come out of `standing` rather than beside it: a Set that has not
/// settled has none, one that was locked unanswered never will have, and one
/// that was answered carries them — so the one field decides both what the table
/// says and how it reads.
#[allow(clippy::too_many_arguments)]
pub fn question_set_event(
    id: i64,
    at: String,
    set_id: i64,
    set: &verkstead_schema::QuestionSet,
    standing: Standing,
    added: Vec<Added>,
    carried_on: bool,
    by_verkstead: bool,
    lock_line: Option<String>,
) -> TimelineEvent {
    let response = match &standing {
        Standing::Answered(answered) => Some(&answered.response),
        Standing::Waiting(_) | Standing::LockedUnanswered(_) => None,
    };

    TimelineEvent::QuestionSet(QuestionSetEvent {
        id,
        at,
        set_id,
        title: set.title.clone(),
        rows: asked(set, response),
        standing,
        added,
        carried_on,
        by_verkstead,
        lock_line,
    })
}

/// A Question Set whose stored body this build cannot read, as an Event.
///
/// Nothing is summarised because nothing could be: what the row has to say is
/// that the record is there and this build cannot render it, which is the reason
/// and the id it is stored under.
pub fn unreadable_set_event(id: i64, at: String, set_id: i64, why: String) -> TimelineEvent {
    TimelineEvent::UnreadableSet(UnreadableSetEvent {
        id,
        at,
        set_id,
        why,
    })
}

/// The Set's Questions and Sub-questions as the Timeline's table, in the order
/// the agent asked them, each against whatever became of it.
fn asked(
    set: &verkstead_schema::QuestionSet,
    response: Option<&verkstead_schema::Response>,
) -> Vec<SetRow> {
    let mut rows = Vec::new();

    for question in &set.questions {
        rows.push(SetRow {
            name: question.name().to_owned(),
            nested: false,
            question: crate::markdown::to_plain(&question.text),
            // A Heading has no Answer and never will: it heads its
            // Sub-questions rather than asking anything. Nothing is done about
            // that here — there is no entry to find, so the column comes out
            // empty on its own.
            answer: decided(response, question.name(), &question.options),
        });

        for subquestion in &question.subquestions {
            let name = subquestion.name(question);

            rows.push(SetRow {
                answer: decided(response, &name, &subquestion.options),
                name,
                nested: true,
                question: crate::markdown::to_plain(&subquestion.text),
            });
        }
    }

    rows
}

/// What became of one question, as the one line the table gives it: the Option
/// that was chosen, whatever was written, or both.
///
/// Empty where nothing was decided, which the row is drawn from rather than
/// worded here — a question left open on an answered Set and one on a Set nobody
/// has reached yet are the same emptiness, and the Set's standing is what tells
/// them apart.
fn decided(
    response: Option<&verkstead_schema::Response>,
    name: &str,
    options: &[verkstead_schema::QuestionOption],
) -> String {
    let Some(answer) = response.and_then(|response| {
        response
            .answers
            .iter()
            .find(|answer| answer.label.trim() == name)
    }) else {
        return String::new();
    };

    let chosen = answer
        .selected
        .and_then(|n| options.iter().find(|option| option.n == n))
        .map(|option| crate::markdown::to_plain(&option.text));

    let said = answer
        .free_text
        .as_deref()
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .map(crate::markdown::to_plain);

    // Both where the human picked an Option and said why, which is the ordinary
    // shape of an Answer that carries a qualification.
    match (chosen, said) {
        (Some(chosen), Some(said)) => format!("{chosen} · {said}"),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => String::new(),
    }
}

/// The Brief as an Event, rendered on the way.
///
/// Here rather than in the server for the reason the Set's rendering is: this is
/// the crate with the markdown parser in it, and whatever serves the viewer, the
/// rendering happens in one place.
pub fn brief_event(id: i64, at: String, markdown: String, frozen: bool) -> TimelineEvent {
    TimelineEvent::Brief(BriefEvent {
        id,
        at,
        html: crate::markdown::to_html(&markdown),
        markdown,
        frozen,
    })
}

/// A commit as an Event: the subject and what git counted of it.
///
/// Here beside the move for the reason that one is: one place knows how a
/// Timeline is made. Nothing to render, as a move has nothing: what the commit
/// said about itself is the details pane's, drawn whole there, and the card is
/// the line and the counts.
pub fn commit_event(id: i64, at: String, commit: CommitRecord) -> TimelineEvent {
    TimelineEvent::Commit(CommitEvent {
        id,
        at,
        sha: commit.sha,
        subject: commit.subject,
        files: commit.files,
        insertions: commit.insertions,
        deletions: commit.deletions,
        repo: commit.repo,
        merge: commit.merge,
    })
}

/// What the caller of [`commit_event`] hands over: the commit as the store
/// holds it.
///
/// Its own type rather than the store's, because this crate does not depend on
/// the store — and rather than seven parameters, because five of them are
/// numbers and a subject, and a call with those in the wrong order would
/// compile.
///
/// The Commit Summary is not among them. It was, and came out as the snippet the
/// card clamped; the card says the subject and the counts now, and the whole
/// summary is the details pane's — which reads it off the store itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRecord {
    pub sha: String,
    pub subject: String,
    pub files: i64,
    pub insertions: i64,
    pub deletions: i64,

    /// What the repository it landed in is called, where that is not the
    /// Conversation's own — see [`CommitEvent::repo`].
    pub repo: Option<String>,

    /// Whether it is a merge — see [`CommitEvent::merge`].
    pub merge: bool,
}

/// One commit as the details pane receives it, rendered on the way.
///
/// Here rather than in the server for the reason the Brief's rendering is: this
/// is the crate with the markdown, the diff parser and the highlighter in it. A
/// patch with nothing in it comes back as nothing to show, exactly as an empty
/// attached Diff does — and so does a summary of nothing but whitespace, which
/// the pane would otherwise draw as a gap above the diff.
///
/// `repo` is the name of the repository the commit is in, which is what a
/// picture in its diff is fetched back out of; with none, a picture draws as
/// code — see [`crate::diff::block`]. `read` fills those pictures in, for a
/// pane that travels in a share.
pub fn commit_pane(
    summary: Option<&str>,
    patch: &str,
    repo: Option<&str>,
    read: Option<&dyn crate::diff::PictureReader>,
) -> CommitPane {
    let summary = summary
        .map(crate::markdown::to_html)
        .filter(|html| !html.trim().is_empty());

    CommitPane {
        // Asked of the rendered summary rather than of the message it came from,
        // for the reason a Set's own flag is: the rendering is where a fence
        // either became a Diagram or did not, and the renderer in the page reads
        // that same answer out of that same markup.
        diagrams: summary
            .as_deref()
            .is_some_and(crate::markdown::holds_diagram),
        summary,
        diff: crate::diff::block(patch, 1, repo, read),
    }
}

/// A backlog as the Timeline shows it. Nothing to render — a task is a number, a
/// title and whether its file is still there — and here beside the rest for the
/// reason a move is: one place knows how a Timeline is made.
///
/// The card itself rather than either placement of it, because there are two:
/// [`task_list_event`] pins it above the record and [`task_list_reached`] puts
/// it on the record where it landed, and both are handed this one reading.
pub fn task_list(feature: String, tasks: Vec<TaskEntry>) -> TaskListEvent {
    TaskListEvent { feature, tasks }
}

/// That backlog opened, rendered on the way.
///
/// Here rather than in the server for the reason the commit pane's rendering is:
/// this is the crate with the markdown parser and the sanitizer in it. A task
/// whose document is not there to read comes back with nothing to draw, and the
/// pane says so in words — the list pointing at a file nobody wrote is a thing
/// to say rather than a gap to leave, exactly as a roadmap's is.
///
/// Whether the task is done is the entry's own checkbox and travels beside the
/// document, because a done task still has one: nothing deletes a task file
/// until the feature is finished with.
///
/// A document of nothing but whitespace is the same as no document at all, which
/// is what an empty file left behind would otherwise draw: a box with a gap in
/// it.
pub fn backlog_pane(feature: String, read: Vec<TaskSource>) -> BacklogPane {
    let tasks: Vec<TaskDocument> = read
        .into_iter()
        .map(|task| TaskDocument {
            number: task.number,
            title: task.title,
            done: task.done,
            html: task
                .markdown
                .as_deref()
                .map(crate::markdown::to_html)
                .filter(|html| !html.trim().is_empty()),
        })
        .collect();

    BacklogPane {
        // Asked of the rendered documents rather than of the markdown they came
        // from, for the reason a Set's own flag is: the rendering is where a
        // fence either became a Diagram or did not, and the renderer in the page
        // reads that same answer out of that same markup.
        diagrams: tasks
            .iter()
            .filter_map(|task| task.html.as_deref())
            .any(crate::markdown::holds_diagram),
        feature,
        tasks,
    }
}

/// That backlog as the Event that gets pinned, which is where it is held in
/// view for as long as there is one.
pub fn task_list_event(list: TaskListEvent) -> PinnedEvent {
    PinnedEvent::TaskList(list)
}

/// And as the Event on the record, which is where it landed.
///
/// The stamp is the row's and the content is the Worktree's, which is the whole
/// arrangement: the row says when the branch stopped being a plan, and what is
/// drawn at it is `.tasks/` as it stands when somebody looks.
pub fn task_list_reached(id: i64, at: String, list: Option<TaskListEvent>) -> TimelineEvent {
    TimelineEvent::TaskList(TaskListReached { id, at, list })
}

/// A roadmap as the Timeline shows it. Nothing to render either — a stage is a
/// number, a title and a ticked box — and one reading behind two placements,
/// exactly as the backlog above is.
pub fn stage_list(name: String, title: String, stages: Vec<StageEntry>) -> StageListEvent {
    StageListEvent {
        name,
        title,
        stages,
    }
}

/// That roadmap opened, rendered on the way.
///
/// Here rather than in the server for [`backlog_pane`]'s reason: this is the
/// crate with the markdown parser and the sanitizer in it. A stage whose brief
/// is not there to read comes back with nothing to draw, and the pane says so
/// in words — a roadmap pointing at a file nobody wrote is a thing to say
/// rather than a gap to leave, the same way `/next-stage` refuses to guess past
/// one.
///
/// A brief of nothing but whitespace is the same as no brief at all, which is
/// what an empty file would otherwise draw: a box with a gap in it.
pub fn roadmap_pane(name: String, title: String, read: Vec<StageSource>) -> RoadmapPane {
    let stages: Vec<StageDocument> = read
        .into_iter()
        .map(|stage| StageDocument {
            number: stage.number,
            title: stage.title,
            state: stage.state,
            stands_on: stage.stands_on,
            platform: stage.platform,
            device: stage.device,
            html: stage
                .markdown
                .as_deref()
                .map(crate::markdown::to_html)
                .filter(|html| !html.trim().is_empty()),
        })
        .collect();

    RoadmapPane {
        // Asked of the rendered briefs rather than of the markdown they came
        // from, for the reason the backlog's flag is.
        diagrams: stages
            .iter()
            .filter_map(|stage| stage.html.as_deref())
            .any(crate::markdown::holds_diagram),
        name,
        title,
        stages,
    }
}

/// That roadmap as the Event that gets pinned.
pub fn stage_list_event(list: StageListEvent) -> PinnedEvent {
    PinnedEvent::StageList(list)
}

/// And as the Event on the record, which is where the roadmap landed.
///
/// Every roadmap this branch has written to rather than one, because the pinned
/// block holds every one of them too: a branch that touched two has two cards,
/// and the record row is the same cards in their place.
pub fn stage_list_reached(id: i64, at: String, roadmaps: Vec<StageListEvent>) -> TimelineEvent {
    TimelineEvent::StageList(StageListReached { id, at, roadmaps })
}

/// A pull request as the Event that gets pinned. Nothing to render — a PR is a
/// number, a title and a URL — and here beside the rest for the reason a move
/// is: one place knows how a Timeline is made.
pub fn pull_request_event(id: i64, at: String, opened: PullRequestSummary) -> PinnedEvent {
    PinnedEvent::PullRequest(pull_request(id, at, opened))
}

/// The same pull request as the Event on the record, which is where it happened.
///
/// Made by the same call as the pinned one above, because the two are one card
/// in two places: a Timeline that built them separately could come to hand over
/// two pull requests that disagreed.
pub fn pull_request_reached(id: i64, at: String, opened: PullRequestSummary) -> TimelineEvent {
    TimelineEvent::PullRequest(pull_request(id, at, opened))
}

/// The pull request itself, which each of the two above wraps in its own kind.
fn pull_request(id: i64, at: String, opened: PullRequestSummary) -> PullRequestEvent {
    PullRequestEvent {
        id,
        at,
        number: opened.number,
        title: opened.title,
        url: opened.url,
        repo: opened.repo,

        checks: opened.checks,
        merging: opened.merging,
    }
}

/// What the caller of [`pull_request_event`] hands over: the pull request as the
/// store holds it.
///
/// Its own type rather than the store's, because this crate does not depend on
/// the store — and rather than four parameters, three of which are strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestSummary {
    pub number: i64,
    pub title: String,
    pub url: String,

    /// What the Repo it was opened in is called, where that is not the
    /// Conversation's own — see [`PullRequestEvent::repo`].
    pub repo: Option<String>,

    /// How its checks were, as the store last wrote it down.
    pub checks: Option<CheckRollup>,

    /// And whether it merged, the same way — see [`PullRequestEvent::merging`].
    pub merging: Option<Merging>,
}

/// What a pull request holds, as the details pane receives it: the commit list
/// and the check list as they stand, and every comment rendered from the
/// markdown it was written in.
///
/// The comments are the only part with anything to render, and they are the part
/// that most needs it: a PR comment is markdown written by whoever can reach the
/// repository, so it is sanitized here rather than in a browser. A commit's
/// subject and a check's name are text and are put in the page as text.
pub fn pull_request_details(
    commits: Vec<PullRequestCommit>,
    comments: Vec<Comment>,
    checks: Vec<PullRequestCheck>,
) -> PullRequestDetails {
    PullRequestDetails {
        commits,
        checks,
        comments: comments
            .into_iter()
            .map(|comment| PullRequestComment {
                author: comment.author,
                at: comment.at,
                html: crate::markdown::to_html(&comment.markdown),
            })
            .collect(),
    }
}

/// What the caller of [`pull_request_details`] hands over for each comment: what
/// GitHub said about it, with the body still as its author wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub author: String,
    pub at: String,
    pub markdown: String,
}

/// The handoff as an Event, rendered on the way — the same rendering the Brief
/// gets, because it is the same kind of thing: markdown somebody wrote for
/// somebody else to read.
pub fn handoff_event(id: i64, at: String, markdown: &str) -> TimelineEvent {
    TimelineEvent::Handoff(HandoffEvent {
        id,
        at,
        html: crate::markdown::to_html(markdown),
    })
}

/// A Memo as an Event, rendered the way the handoff is and for the handoff's
/// reason.
pub fn memo_event(
    id: i64,
    at: String,
    title: Option<String>,
    markdown: &str,
    left_by: String,
    left_in: i64,
    retired: Option<MemoRetirement>,
) -> TimelineEvent {
    TimelineEvent::Memo(memo_card(
        id, at, title, markdown, left_by, left_in, retired,
    ))
}

/// The same Memo as the card alone, for a press on one that answers with what
/// it changed.
pub fn memo_card(
    id: i64,
    at: String,
    title: Option<String>,
    markdown: &str,
    left_by: String,
    left_in: i64,
    retired: Option<MemoRetirement>,
) -> MemoEvent {
    MemoEvent {
        id,
        at,
        title,
        html: crate::markdown::to_html(markdown),
        left_by,
        left_in,
        retired,
    }
}

/// A notice as an Event, rendered the same way and for the same reason: it is a
/// sentence somebody has to be able to read.
///
/// `log_in` is the press it carries, where it carries one — see
/// [`NoticeEvent::log_in`].
pub fn notice_event(
    id: i64,
    at: String,
    markdown: &str,
    log_in: Option<NoticeLogIn>,
) -> TimelineEvent {
    TimelineEvent::Notice(NoticeEvent {
        id,
        at,
        html: crate::markdown::to_html(markdown),
        log_in,
    })
}

/// A Manual Task as an Event, rendered the same way and for the same reason: it
/// is what was asked for once, written for somebody to read back.
pub fn manual_task_event(id: i64, at: String, instruction: &str) -> TimelineEvent {
    TimelineEvent::ManualTask(ManualTaskEvent {
        id,
        at,
        html: crate::markdown::to_html(instruction),
    })
}

/// A Steer as an Event: the state the human sent the Conversation into — by its
/// id in the Process, which is what the card's word is read off — and the
/// instruction they sent it with where they wrote one.
///
/// Rendered the way the Brief is, and for the same reason: it is what the human
/// asked for, written for somebody to read back.
/// And the rest of the form beside it, where the record has it: what the pane
/// this Event opens is drawn from, so a steer recorded before any of it was
/// kept opens on the target and the body alone.
pub fn steer_event(
    id: i64,
    at: String,
    target: Lifecycle,
    declared: Option<String>,
    instruction: Option<&str>,
    record: Option<SteerRecordView>,
) -> TimelineEvent {
    TimelineEvent::Steer(SteerEvent {
        id,
        at,
        target,
        declared,
        html: instruction.map(crate::markdown::to_html),
        record,
    })
}

/// The **Resolve conflicts** press as an Event: when it was pressed, and nothing
/// else.
///
/// Nothing rendered, unlike the steer above it — there is no markdown here, and
/// no state either. Where it sends the work is always Wrapping, and the words
/// are the viewer's, exactly as a move's are.
pub fn resolve_conflicts_event(id: i64, at: String) -> TimelineEvent {
    TimelineEvent::ResolveConflicts(ResolveConflictsEvent { id, at })
}

/// Starting a Conversation: the Repo it is against, and nothing else.
///
/// The branch name is not the browser's to send. It is prefilled randomly, and a
/// prefill the page invented would be one the server never saw — the record is
/// the server's from the moment it exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NewConversation {
    pub repo_id: i64,
}

/// Starting one to adopt a roadmap with: which Repo, and which of its roadmaps.
///
/// What the notice sends when a roadmap in it is clicked. The roadmap is named
/// by its directory under `docs/roadmaps/`, which is its identity here as
/// everywhere else — the stage is not sent, because which stage is next is the
/// roadmap's own answer at whatever commit the Conversation ends up branching
/// from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NewAdoption {
    pub repo_id: i64,
    pub roadmap: String,

    /// The branch the roadmap was found on, where it was found on one — the
    /// [`AbandonedRoadmap::base`] of the row that was clicked, carried back so
    /// the Conversation starts fixed to it.
    ///
    /// Absent where the row came off the default branch, which is what a
    /// Conversation with no base fixed already reads.
    #[serde(default)]
    pub base: Option<String>,
}

/// One row of the merged sidebar, as a caller names one: the device it lives on
/// and the id that device numbered it.
///
/// **An id alone is not a row on a merged list.** Every Verkstead issues a
/// Conversation 1, so the pair is the whole of what names one (ADR-0020, *The
/// opened device relays*) — the same pair the viewer keys every row by. `null`
/// is the device the browser opened, which is the one device a page never has an
/// id for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct MergedRow {
    pub device: Option<String>,
    pub id: i64,
}

/// Where the human has just dropped one row of the merged sidebar: which row
/// moved, and the row it now sits directly under — nothing at all being the top
/// of the list.
///
/// One row rather than the whole list, because one row is what moved. The device
/// the browser opened mints the key between that neighbour and whatever is next
/// below it, out of the merged list it holds, so the arithmetic exists once, in
/// one language, and the viewer never learns what a rank looks like (ADR-0020,
/// *Ranks*).
///
/// **Both rows are named by device and id**, because either of them may belong
/// to any device in the cluster: the hub has every rank in hand — its own in its
/// store and each member's in the list it holds — so it mints the key itself and
/// never asks a member what its neighbours are. What the owning device is told
/// afterwards is the rank, which is [`NewRank`].
///
/// A neighbour that has gone since the list was drawn is not a refusal — see
/// `server::ranking`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct DroppedRow {
    pub row: MergedRow,
    pub below: Option<MergedRow>,
}

/// And what the device that owns a moved row is told: its new **Rank**, minted
/// by the device that merges the lists.
///
/// **The other sentence a drag is said in.** *This row, under that one* cannot
/// cross a device boundary — the neighbour may be a row the far end has never
/// heard of — so what travels is the key itself, which means the same thing on
/// every machine in the cluster. Reached on a member through the Relay, and used
/// by the hub on itself for its own rows too, so there is one way a rank is
/// written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NewRank {
    pub rank: String,
}

/// What became of starting one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Started {
    /// Started, and this is which one — the page goes straight to it.
    Started { id: i64 },

    /// There is no Repo with that id to attach it to.
    NoSuchRepo,
}

/// A Brief as the human has just written it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BriefEdit {
    pub markdown: String,
}

/// Which registered Repo a drafting Conversation is to be moved onto.
///
/// The id and nothing else, the way [`NewCompanion`] is: everything that
/// follows a switch — the base going back to the rule, a companion that has
/// just become the Conversation's own Repo going away — follows from the choice
/// rather than being said again beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RepoChoice {
    pub repo_id: i64,
}

/// What kind of work a drafting Conversation is for.
///
/// The Process and nothing else, the way [`RepoChoice`] is an id and nothing
/// else: which one it is is the whole of what the picker says.
///
/// Any of the five may be asked for — the wire carries all of them, and whether
/// the one asked for can be started yet is the server's list to keep rather than
/// something the shape of this refuses. See [`ProcessPicked::NotLanded`].
///
/// A plugin's Process is [`Process::Provided`] with `provided` saying which.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProcessChoice {
    pub process: Process,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub provided: Option<ProvidedProcess>,
}

/// What became of picking one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ProcessPicked {
    Picked,
    NoSuchConversation,

    /// The Conversation is past drafting, or its branch has been cut. The same
    /// refusal the Repo switch gives and under the same one word, for the same
    /// reason: a Conversation with a worktree is not one a dropdown rewrites,
    /// and which of the two it is makes no difference to what the human can do
    /// about it.
    ///
    /// Which is the whole of how a Process is frozen at Start. Nothing is
    /// written when the work begins; from the moment there is a worktree there
    /// is no way left to change it.
    NotDrafting,

    /// That Process has no stage behind it yet: the record reads and writes all
    /// five, and only the ones whose stage has landed can be picked on.
    ///
    /// A refusal of its own rather than one of the above, because it is
    /// something different about the world — nothing the human does to this
    /// Conversation makes it pickable, and what they are waiting on is
    /// Verkstead rather than themselves. Which Processes have landed is the
    /// server's list; the rows the picker draws are the viewer's, and a stage
    /// that adds one adds the other.
    NotLanded,

    /// No plugin loaded here offers that Process: it was never installed, its
    /// plugin is switched off, or it is in trouble — see the Plugins page.
    NotOffered,
}

/// Where a saved draft's work has gone: the device it was moved onto, and the
/// Conversation it became there (ADR-0020, *Drafting on a device*).
///
/// What the compose page sends to finish a move — the Brief, the branch and the
/// files having been replayed onto that other device already — so that the draft
/// left here is closed with the words on its Timeline saying where to look.
///
/// **The name travels with the id.** A Device Id is what a record and a URL name
/// a device by, and it is not what a human reads; and the machine that made the
/// move is the only one that is certainly linked to both ends of it — a laptop
/// moves a draft from the desktop to the WSL beside it, and the desktop need
/// never have been linked to the WSL. So the name comes from the browser that
/// knows it rather than being looked up at the end that cannot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ConversationMove {
    /// The Device Id of the machine the work went to.
    pub device: String,

    /// And what that machine is shown as, for the sentence on the Timeline.
    pub name: String,

    /// The Conversation the work became there, which is a number on that
    /// machine: every Verkstead issues a Conversation 1, so this is read with
    /// the device beside it and never alone.
    pub conversation: i64,
}

/// What the branch is to be called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BranchRename {
    pub branch: String,
}

/// And what the work is pointed at: a pull request URL, a `#number` or a
/// branch, as it was typed.
///
/// One string whichever of the three it is, because which it is, is not a
/// question the field asks — it is decided when the Target is read, at Start.
/// Blank is the field cleared, which is the target taken away rather than one
/// called nothing, exactly as a blank [`BranchRename`] is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TargetNamed {
    pub target: String,
}

/// The branch to come off, or `null` to go back to the default-branch rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BaseBranchChoice {
    /// One of the repository's own branches, local or remote-tracking, by name.
    /// Stored as the name and resolved when grilling starts, so the work comes
    /// off wherever that branch stands then.
    pub branch: Option<String>,
}

/// Which registered Repo to work alongside.
///
/// The id and nothing else: everything a companion holds beyond which Repo it
/// is has a default worth having, and a press in a menu is one decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct NewCompanion {
    pub repo_id: i64,
}

/// What became of adding one.
///
/// Every refusal is named rather than collapsed into one, because each is a
/// different sentence to put in front of the human — and two of them are about
/// what a companion *is* rather than about anything that has gone wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionAdded {
    /// Added, read-only, on the default-branch rule.
    Added,

    NoSuchConversation,

    /// The Conversation is past drafting: its configuration froze when grilling
    /// started, and the setup card it was changed on is gone with it.
    NotDrafting,

    /// There is no Repo with that id — taken off the registry between the menu
    /// reading it and the press that picked one.
    NoSuchRepo,

    /// It is the Conversation's own Repo. The work is already being done in it,
    /// and a companion checkout of it would be that repository twice in one
    /// sandbox.
    OwnRepo,

    /// It is a companion of this Conversation already.
    AlreadyAdded,

    /// It is under another Author than the Conversation's own Repo. One
    /// sandbox is one `GH_TOKEN` and one git author, so a companion of
    /// another account could neither be fetched inside nor committed in as
    /// its own — refused in either mode (ADR-0025).
    OtherAuthor(OtherAuthor),
}

/// A companion whose Author is not the Conversation's own Repo's, named with
/// both Authors: what every door that composes a sandbox refuses it with.
///
/// The Authors by the name the Repos pane draws them under — the display name,
/// or the git name where nobody gave one — because that pane is where the
/// human goes to put one of them right.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct OtherAuthor {
    /// What the companion Repo is called.
    pub companion: String,

    /// Who it is committed and pushed as.
    pub companion_author: String,

    /// And who the Conversation's own Repo is.
    pub author: String,
}

/// And of taking one away.
///
/// No *no such companion*: a row that is not there is the state the press asked
/// for, so it comes back as [`CompanionRemoved::Removed`] like any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionRemoved {
    Removed,
    NoSuchConversation,

    /// The Conversation is past drafting, for [`CompanionAdded::NotDrafting`]'s
    /// reason.
    NotDrafting,
}

/// How far into a companion a session may reach, as the switch on its row sends
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CompanionModeChoice {
    pub mode: CompanionMode,
}

/// What became of flipping that switch.
///
/// *No such companion* is among these and is not among a removal's refusals: a
/// removal asked for a row to be gone, and a row that was never there is that.
/// A configuration asked for a row to say something, and where there is no row
/// there is nothing to say it — so the press did nothing, which is worth
/// saying rather than reporting as done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionModeChosen {
    Chosen,
    NoSuchConversation,

    /// The Conversation is past drafting, for [`CompanionAdded::NotDrafting`]'s
    /// reason.
    NotDrafting,

    /// That Repo is not a companion of this Conversation — taken off between
    /// the card drawing the row and the press that configured it.
    NoSuchCompanion,
}

/// And of choosing the branch a companion's checkout comes off.
///
/// The Conversation's own [`BaseRecorded`] with the companion refusal added,
/// rather than that enum reused: the branch this is about is the companion
/// repository's own, and a Conversation and a companion of it are two
/// repositories with two lists of branches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionBaseRecorded {
    Recorded,
    NoSuchConversation,
    NotDrafting,

    /// That Repo is not a companion of this Conversation any more.
    NoSuchCompanion,

    /// The companion's own repository has no branch by that name — see
    /// [`BaseRecorded::NoSuchBranch`], which is the same refusal about the
    /// Conversation's own.
    NoSuchBranch,
}

/// And of naming the branch a read-write companion's work is done on.
///
/// The empty name is not refused, because empty is not a name: it is
/// *mirroring*, which is what a companion nobody has typed into is on and what
/// clearing the field goes back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionBranchRenamed {
    Renamed,
    NoSuchConversation,
    NotDrafting,

    /// That Repo is not a companion of this Conversation any more.
    NoSuchCompanion,

    /// Not a name git would take for a branch, asked of git itself — see
    /// [`BranchRenamed::NotABranchName`].
    NotABranchName,
}

/// What became of an edit to a Brief.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum BriefSaved {
    Saved,
    NoSuchConversation,

    /// The Conversation is past drafting, so its Brief is frozen: a steered
    /// round adds a new Brief rather than editing this one.
    NotDrafting,
}

/// What became of attaching a file to a Conversation.
///
/// Every refusal is a sentence the composer has to put in front of the human —
/// a file too large, a Brief that froze while they were choosing, a name that
/// is not a name — so each of them is named rather than reported as a status.
/// Only a server that could not write the file at all answers with one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Attached {
    /// Kept, and this is the record it made — the name as it stands on disk,
    /// which is not always the name that was sent.
    Attached {
        attachment: AttachmentView,
    },

    NoSuchConversation,

    /// The Conversation is past drafting, so its files are frozen with its
    /// Brief — see [`BriefSaved::NotDrafting`], which is the same freeze.
    NotDrafting,

    /// Larger than a file may be. The composer says the cap in words; what is
    /// refused here is the body that was actually sent.
    TooLarge,

    /// Not a plain base name: a separator, a leading dot, or nothing at all.
    /// The name has to be one an agent can type out of a listing in its prompt,
    /// which is what rules the rest of them out.
    NotAName,
}

/// And of taking one off again.
///
/// No *no such attachment*, for [`CompanionRemoved`]'s reason: a file that is
/// not there is the state the press asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AttachmentRemoved {
    Removed,
    NoSuchConversation,

    /// The Conversation is past drafting, for [`Attached::NotDrafting`]'s
    /// reason: what freezes with the Brief cannot be taken off it either.
    NotDrafting,
}

/// What became of attaching a declared MCP server to a Conversation.
///
/// [`Attached`]'s two refusals, and one of its own. There is no *already
/// attached*: a server the Conversation holds already is taken out of the menu,
/// and the state a second press asks for is the state there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ServerAttached {
    /// On it, and drawn as a chip beside the files.
    Attached,

    NoSuchConversation,

    /// The Conversation is past drafting, so its servers are frozen with its
    /// Brief — see [`Attached::NotDrafting`], which is the same freeze.
    NotDrafting,

    /// Nothing of that name is declared on the settings page. The menu is drawn
    /// from what was declared a moment ago, and a declaration deleted between
    /// the drawing and the press is what this is for: a chip is a reference by
    /// name, and one made against a name nothing answers to would be a chip born
    /// pointing at nothing.
    NoSuchServer,

    /// Two or more live declarations share that name, which only replication
    /// brings about, and a session would be handed neither: a chip made now
    /// would be one born clashing. Removing one on the settings page is the way
    /// out.
    Clashes,
}

/// And of taking one off again.
///
/// No *no such server*, for [`AttachmentRemoved`]'s reason twice over: a chip
/// that is not there is the state the × asked for, and a chip whose declaration
/// has been deleted is exactly the one the human is most likely to be pressing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ServerRemoved {
    Removed,
    NoSuchConversation,

    /// The Conversation is past drafting, for [`ServerAttached::NotDrafting`]'s
    /// reason: what freezes with the Brief cannot be taken off it either.
    NotDrafting,
}

/// What became of attaching an installed Skill Pack to a Conversation.
///
/// [`ServerAttached`]'s shape, with *no such pack* in place of its two about
/// declarations: a pack is installed or it is not, and two plugins never hold
/// one name — the second is refused as it loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PackAttached {
    /// On it, and drawn as a chip beside the servers.
    Attached,

    NoSuchConversation,

    /// The Conversation is past drafting, so its packs are frozen with its
    /// Brief — see [`Attached::NotDrafting`], which is the same freeze.
    NotDrafting,

    /// No plugin loaded on this device provides a pack of that name — never
    /// installed, disabled or removed since the menu was drawn, or in trouble
    /// — or it is the built-in `verkstead`, which every session has already.
    NoSuchPack,
}

/// And of taking one off again — [`ServerRemoved`]'s reasons, said of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PackRemoved {
    Removed,
    NoSuchConversation,
    NotDrafting,
}

/// What became of putting a file on an Answer.
///
/// [`Attached`]'s three refusals said again — a file too large, a name that is
/// not a name, and nothing there to attach to — with the freeze in the other
/// place: what fixes an Answer's files is the Set settling rather than the
/// Brief, so each way that can have happened is named for the sheet to say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AnswerAttached {
    /// Kept, and this is the record it made — the name as it stands on disk,
    /// and the label it was put under.
    Attached {
        attachment: AttachmentView,
    },

    NoSuchSet,

    /// The Set has been answered, so what was put on it is the record of what
    /// the human sent and no longer theirs to change.
    Answered,

    /// The Set was locked unanswered, which fixes it the same way: nothing more
    /// is going to the agent, so nothing more goes on the sheet.
    Locked,

    /// The Set's Conversation is Closed. Its files are kept — a Steer can bring
    /// a Closed Conversation back — and nothing is added to them while it is.
    Closed,

    /// Not a Question this Set asks: a Heading, which asks nothing of its own, a
    /// label the Set does not carry, or a Set nobody here can read at all. All
    /// three are one refusal, because all three are a file put where no Answer
    /// would ever draw it.
    NoSuchLabel,

    /// Larger than a file may be — see [`Attached::TooLarge`], the same cap.
    TooLarge,

    /// Not a plain base name — see [`Attached::NotAName`], the same rule.
    NotAName,
}

/// And of taking one off an Answer again.
///
/// No *no such attachment*, for [`AttachmentRemoved`]'s reason: a file that is
/// not there is the state the press asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AnswerAttachmentRemoved {
    Removed,
    NoSuchSet,

    /// The three freezes [`AnswerAttached`] is refused by, for the same reason
    /// the Brief's removal shares its own: what cannot be put on an Answer
    /// cannot be taken off it either.
    Answered,
    Locked,
    Closed,
}

/// One thing picked on a Question Set's sheet to add to the work, as the sheet
/// and the Set's record draw it (ADR-0028).
///
/// Picked at a Question's Attach menu, under its label, or at the set-level
/// comment box's, under none — and recorded on the Set the moment it is picked,
/// so a reload and a second device draw the same chip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AdditionView {
    pub id: i64,

    /// The label of the Question it was picked at, or `null` for the comment
    /// box.
    pub label: Option<String>,

    pub added: Added,

    pub state: AdditionState,
}

/// What was picked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Added {
    /// A declared MCP server, by name, and whether the settings still declare
    /// one by it — the chip says so where they do not, as the composer's does.
    Server { name: String, declared: bool },

    /// An installed Skill Pack, by name, and whether a plugin loaded on the
    /// device the work is on still provides it — the chip says so where none
    /// does, as the composer's does.
    Pack { name: String, installed: bool },

    /// A registered Repo to become a Companion, in this mode, off this base —
    /// `null` being its default branch — on this branch where it is read-write,
    /// `null` there being *mirroring*: the Conversation's own branch name.
    ///
    /// With the Repo's name as it is registered now, which is what the chip
    /// says; `null` where the Repo has been unregistered since the pick.
    Companion {
        repo_id: i64,
        name: Option<String>,
        mode: CompanionMode,
        base_ref: Option<String>,
        branch: Option<String>,
    },

    /// A read-only Companion opened up to read-write, its new branch cut from
    /// this base on this branch, named as [`Self::Companion`]'s are.
    OpenedUp {
        repo_id: i64,
        name: Option<String>,
        base_ref: Option<String>,
        branch: Option<String>,
    },

    /// Another device of the cluster the work may be moved to, by Device Id,
    /// with the name the cluster shows it under — `null` where the cluster no
    /// longer holds it.
    Device {
        device: String,
        name: Option<String>,
    },

    /// A repo picked on the device the work was moved from that no repo on
    /// this one matched, by the name it had there: struck as it crossed, and
    /// never applied.
    Unmatched { name: String },
}

/// Where an addition has got to: pending while the Set waits, applied by the
/// Submit that answered it, struck where the Set settled without applying it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AdditionState {
    Pending,
    Applied,
    Struck,
}

/// A pick made at an Attach menu on the sheet: where it was made, and what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Picking {
    /// The Question's label, or `null` for the set-level comment box.
    pub label: Option<String>,

    pub pick: Pick,
}

/// What a row of the menu picks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Pick {
    /// A declared MCP server, by name.
    Server { name: String },

    /// An installed Skill Pack, by name.
    Pack { name: String },

    /// A registered Repo to work alongside, from the card the row opens: the
    /// mode, the base — `null` being its default branch — and, read-write, the
    /// branch name, `null` being *mirroring*.
    Companion {
        repo_id: i64,
        mode: CompanionMode,
        base_ref: Option<String>,
        branch: Option<String>,
    },

    /// A read-only Companion of the work to open up to read-write, from the
    /// same card with the mode fixed.
    OpenedUp {
        repo_id: i64,
        base_ref: Option<String>,
        branch: Option<String>,
    },

    /// A device of the cluster to tick under *May be transferred to*.
    Device { device: String },
}

/// What became of a pick.
///
/// The refusals a file on an Answer meets, for the same reasons — see
/// [`AnswerAttached`] — and those only a server, a pack, a Repo or a device
/// can.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AdditionMade {
    /// Recorded, pending, and this is the record.
    Added {
        addition: AdditionView,
    },

    NoSuchSet,
    Answered,
    Locked,
    Closed,
    NoSuchLabel,

    /// Nothing is declared by that name.
    NoSuchServer,

    /// No plugin loaded on this device provides a pack by that name.
    NoSuchPack,

    /// The Conversation has that already: the server, the pack, the Repo — its own, or
    /// a Companion — the Companion opened up, or the device permitted.
    AlreadyOn,

    /// No Repo of that id is registered.
    NoSuchRepo,

    /// The Repo to open up is not a Companion of the Conversation.
    NotACompanion,

    /// No device of that id is in the cluster.
    NotAMember,

    /// It is the device the work is on now, which is not a place to move it
    /// to.
    WorkIsHere,
}

/// What a Question Set's sheet offers to add past the MCP servers, as the
/// Conversation stands while the Set waits (ADR-0028).
///
/// What is on the Conversation already is left out here, by the server, which
/// is what knows; what has been picked on the Set and is still pending is the
/// sheet's to leave out, off the Set's own additions.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AddableView {
    /// Every registered Repo that is neither the Conversation's own nor a
    /// Companion of it already, in the order the Repo list draws them.
    pub repos: Vec<RepoEntry>,

    /// The Companions it holds read-only, each of which may be opened up.
    pub read_only: Vec<CompanionView>,

    /// The cluster's other devices the work may be moved to that are not
    /// permitted already: not the device it is on, not the one it was drafted
    /// on, and not one ticked. Empty with no cluster.
    pub devices: Vec<crate::DeviceIdentity>,

    /// Every device of the cluster, this one included, each with the platform
    /// its OS word marks it as and where it stands with this Conversation —
    /// which is what the direction chooser draws its ticks from, under a
    /// proposal that wants a platform.
    ///
    /// Beside `devices` rather than instead of it, because that list leaves
    /// out what is permitted already and the device the work is on, and the
    /// chooser has to tell *no Windows device is linked* from *the Windows
    /// device is permitted already*. `null` where this Verkstead is in no
    /// cluster, and on a share.
    pub cluster: Option<Vec<ClusterDevice>>,

    /// What a read-write branch left blank comes to: the Conversation's own
    /// branch, which is what the card's branch field is filled in with.
    pub branch: String,
}

/// One device of the cluster, as the direction chooser places the work by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ClusterDevice {
    pub device: crate::DeviceIdentity,

    /// The platform its OS word says it is — *Linux (WSL)* being a Linux — or
    /// `null` for a word this build has never heard of, which no proposal can
    /// want. What it is *drawn* as is another question: see
    /// `platform::os_platform` beside `platform::mark`.
    pub platform: Option<WantedPlatform>,

    pub standing: DeviceStanding,
}

/// Where one device of the cluster stands with a Conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum DeviceStanding {
    /// It may be ticked: the work could be permitted to move there.
    Tickable,

    /// The work may be transferred there already: it was ticked before, or it
    /// is the device the Conversation was drafted on.
    Permitted,

    /// It is the device the work is on.
    WorkIsHere,
}

/// And of taking a pick off again, refused by the same freezes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AdditionRemoved {
    Removed,
    NoSuchSet,
    Answered,
    Locked,
    Closed,
}

/// What became of moving a Conversation onto another Repo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum RepoSwitched {
    /// Moved: the Conversation is on that Repo, its base is back on the
    /// default-branch rule, and the companion it has just become — if it was one
    /// — is gone.
    Switched,

    NoSuchConversation,

    /// The Conversation is past drafting, or its branch has been cut. The same
    /// refusal the branch name and the base give, for the stronger version of
    /// the same reason: a checkout is of one repository, and no dropdown moves
    /// work that has already been done.
    NotDrafting,

    /// The Conversation is adopting a roadmap, which is a file in the Repo it is
    /// on: only the roadmap's name is kept, so work moved elsewhere would go
    /// looking for that name in a repository that has no such roadmap — or has a
    /// different one under the same name. What is the human's here is putting
    /// the roadmap down, not carrying it across.
    Adopting,

    /// There is no registered Repo with that id — taken off the registry between
    /// the panel listing it and the press that picked it.
    NoSuchRepo,

    /// A companion the switch would keep is under another Author than the
    /// Repo switched onto — see [`CompanionAdded::OtherAuthor`]. Refused
    /// rather than the companion dropped: what the human composed is theirs
    /// to take apart.
    OtherAuthor(OtherAuthor),
}

/// What became of naming the branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum BranchRenamed {
    Renamed,
    NoSuchConversation,

    /// The Conversation is past drafting: the branch exists by now, and renaming
    /// it is not a thing a text field does.
    NotDrafting,

    /// Not a name git would take for a branch. Asked of git itself rather than
    /// guessed at from a list of forbidden characters.
    NotABranchName,
}

/// What became of naming what the work is pointed at.
///
/// Two refusals rather than the branch field's three, and the missing one is
/// the point: nothing here asks git whether the string is a well-formed branch
/// name, because a pull request URL is not one and is the commonest thing to
/// type in. What the string names is decided at Start, where there is a GitHub
/// and a git to ask — a branch origin has never heard of and a URL of another
/// repository are refused there, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TargetRecorded {
    Recorded,
    NoSuchConversation,

    /// The Conversation is past drafting, so what it was pointed at was read
    /// when the work started and is not a text field any more. The Branch
    /// field's own rule, and for its reason.
    NotDrafting,
}

/// What became of choosing the branch the work comes off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum BaseRecorded {
    Recorded,
    NoSuchConversation,

    /// The Conversation is past drafting, and the base commit was captured when
    /// grilling started.
    NotDrafting,

    /// That repository has no branch by that name. Refused now rather than at
    /// grill start, where it would be a failure with nobody watching — and
    /// asked of the branches themselves, because a branch is the whole of what
    /// there is to pick.
    NoSuchBranch,
}

/// What became of starting a Conversation grilling.
///
/// Every refusal is named rather than collapsed into one, because each of them
/// is something different for the human to go and do: choose a Profile, write a
/// Brief, pick another commit, deal with a branch that is already there. A
/// single "cannot start" would leave them guessing which.
///
/// A companion repo can fail in four of the same ways the Conversation's own
/// does, and which repository it was is the thing the human needs — so those
/// four are carried together under [`GrillingStarted::Companion`], named for
/// the Repo they are about. Nothing gates the button on a companion: the
/// configuration is always complete, so refusal at the start is the whole story.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum GrillingStarted {
    /// The branch and the worktree are made, and the Conversation is grilling.
    Started,

    NoSuchConversation,

    /// It is past drafting, so it has been started once already — or closed.
    NotDrafting,

    /// No Pairing is settled for one of the roles the Conversation's Process
    /// declares.
    ///
    /// **Every role it names**, because each is a session something would
    /// launch: they are fixed before the work starts rather than swapped
    /// underneath it, and which of them there are is the Process's to say
    /// (ADR-0030, *Process*). A role the human picked away is settled — what it
    /// says is that no session runs there.
    NoPairing(RoleWanted),

    /// A chosen Profile cannot be run under as things stand — its account is
    /// not where it was left or has signed out, or it is a member's and
    /// something about this device or that one is in the way. Which of them,
    /// said the way the Profile's own row says it.
    ProfileBroken(crate::ProfileTrouble),

    /// The Brief is empty, and the Brief is what the grilling starts from.
    /// Freezing an empty one would freeze nothing worth having.
    EmptyBrief,

    /// Its Process is a plugin's that isn't offered here any more: the
    /// plugin was switched off, removed, or is in trouble. Pick another, or
    /// put the plugin right on the Plugins page.
    ProcessNotOffered,

    /// No git author is configured, so there is nobody for Verkstead to commit
    /// on the branch as — and the first thing it commits there is the clearing
    /// of whatever task list the base was carrying.
    ///
    /// Refused whether or not the base carries one: onboarding collects an
    /// author, so a start without one is a misconfiguration to name rather than
    /// a case to work around.
    NoGitAuthor,

    /// The Repo records an Author `config.yaml` no longer holds — a hand edit
    /// took it out — so there is nobody to commit as. Named, and sent to the
    /// Repos pane to pick another: falling back to the first Author was
    /// turned down (ADR-0025).
    RepoAuthorGone {
        repo: String,
    },

    /// Or it records none, and there is more than one Author it could be.
    RepoAuthorUnpicked {
        repo: String,
    },

    /// Or it records an Author whose record says a token is held for it, and
    /// the copy of that token has not reached this device yet from whichever
    /// member holds one (ADR-0028): working as that Author without it, or as
    /// the host's own login, was turned down (ADR-0025).
    RepoAuthorTokenAwaited {
        repo: String,
    },

    /// A companion is under another Author than the Repo, which it can only
    /// have become since it was added — a hand edit of `config.yaml`, or a
    /// repoint. Asked again at the cut for that reason, before anything is made:
    /// see [`CompanionAdded::OtherAuthor`].
    OtherAuthor(OtherAuthor),

    /// Git would not fetch from the Repo's remote, so what the work would come
    /// off cannot be trusted to be what the remote is holding. Refused rather
    /// than branched from refs that may be stale: being offline, or having lost
    /// an authentication, is something the human can go and fix.
    FetchFailed,

    /// Nothing in the repository answers to what the work would branch from —
    /// an overridden commit that has gone, or a default branch that has.
    NoBaseCommit,

    /// The branch is already there. Verkstead did not make it, so it will not
    /// take it over: what is on it is somebody's work.
    BranchExists,

    /// Git would not make the worktree. The reason is in the server's log — this
    /// is the one refusal with nothing for the human to correct.
    WorktreeRefused,

    /// One of the Conversation's companion repos could not be checked out, and
    /// so none of it was: the whole start is refused, naming the repository and
    /// what git could not do about it.
    Companion {
        /// What the companion Repo is called, which is what the human picked it
        /// by and what they will go and look at.
        repo: String,

        why: CompanionRefusal,
    },
}

/// Which of a companion repo's ways of not being checked out this was.
///
/// The Conversation's own, asked of a companion: everything git is asked for one
/// is what it is asked for the other, in the same order and for the same
/// reasons. Separate from [`GrillingStarted`] rather than that many more
/// variants of it, so that the repository is named once instead of once apiece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompanionRefusal {
    /// Git would not fetch from that repository's remote, so what its checkout
    /// would come off cannot be trusted to be what the remote is holding.
    FetchFailed,

    /// Nothing in it answers to the base its checkout would come off — a branch
    /// picked while drafting that has since gone, or a default branch that has.
    NoBaseCommit,

    /// A read-write companion's branch is already there, in that repository.
    /// Verkstead did not make it, so it will not take it over.
    BranchExists,

    /// A branch of that repository stands where a component of the companion's
    /// own branch path would go, so git will not make that branch there at all —
    /// `roadmaps`, where what is being mirrored is a stage's branch.
    ///
    /// Carries it for the reason [`Adopted::BranchInTheWay`] does: the
    /// repository is half of what there is to go and do about it and the branch
    /// to move is the other half, and git's own refusal reaches the server log
    /// and nobody else.
    BranchInTheWay {
        /// The branch of that repository standing in the companion's way.
        by: String,
    },

    /// Git would not make the worktree. The reason is in the server's log.
    WorktreeRefused,
}

/// What became of pressing Resume.
///
/// Named the way [`GrillingStarted`]'s refusals are, and for a reason of its
/// own on top of theirs: Resume is never silent. Either something is running —
/// which needs no announcement, the session showing up on the Timeline — or
/// nothing is, and the one place that can say why is the answer to the press.
/// A recompute that quietly found nothing to launch is exactly the failure this
/// whole feature is replacing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Resumed {
    /// Driving has started again: the stop is cleared and what the lifecycle
    /// and the branch say should be running is being launched.
    Resumed,

    NoSuchConversation,

    /// It is drafting, done or closed, so nothing was ever supposed to be
    /// driving it. None of the three is a Conversation standing still.
    NotDriven,

    /// Something is driving it already — a session, a runner, a wrap-up's
    /// watchers. The second press of the button is the first one arriving
    /// again, and starting a second driver would be two agents in one Worktree.
    AlreadyDriven,

    /// There is no Worktree on the record to work in. A Conversation past
    /// drafting is supposed to have one, so this is a record that cannot be
    /// true.
    NowhereToWork,

    /// There is one on the record, the directory it names is not a worktree any
    /// more, and it could not be made again from the branch. The one refusal
    /// here with nothing for the human to correct: the reason is in the
    /// server's log, as a worktree git refused at grill time is.
    WorktreeRefused,

    /// It says it is implementing and nothing says how the work is being built,
    /// which is another record that cannot be true: a Conversation implements
    /// because a direction was picked.
    NoDirection,

    /// The backlog it was working has nothing left in it and this branch never
    /// wrote one: there is no step to read off `.tasks/` and nothing built on
    /// the branch to carry to a pull request either. A backlog that *was*
    /// written and worked to empty is not this — that one has work on the
    /// branch, so the press has somewhere to go.
    NothingToWork,

    /// The grilling Pairing has gone, and a grilling runs under that one
    /// whatever else has happened since.
    NoGrillingPairing,

    /// And the implementation Pairing has gone, which is what every session of
    /// the work itself runs under.
    NoImplementationPairing,

    /// It says it is following the work up and nothing on its Timeline says what
    /// about: another record that cannot be true, a steer being the only way
    /// into Follow-up and one without a brief being refused.
    NoFollowUpBrief,

    /// And it says it is investigating and nothing on its Timeline says what
    /// about: the same record that cannot be true, read for the state beside
    /// it. Both ways into Investigating carry the question in, and neither is
    /// allowed in without one.
    NoInvestigation,
}

/// What became of pressing **Resolve conflicts** on a finished Conversation's
/// pull request.
///
/// Named the way [`Resumed`]'s refusals are, and for the same reason: the press
/// either sets a resolution going or it does not, and a button that quietly did
/// nothing would leave the human waiting on a session that was never dispatched.
///
/// The refusals are of two kinds. Two of them are readings that have moved on
/// rather than anything for the human to correct — the button is drawn off the
/// record, and the record is what this is answered from — so each says what has
/// changed since the pane was drawn. The other two are about the checkout the
/// resolution session would work in, which a Conversation left Done for weeks is
/// the likeliest of any to have lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Resolved {
    /// The Conversation is wrapping up again: the press is on its Timeline, the
    /// conflict is something the wrap-up waits on once more, the goes the
    /// machine had already spent are forgotten, and the watchers are on it.
    ///
    /// What they find is a review already settled, which runs nothing, and a
    /// pull request that will not merge, which dispatches a resolution session.
    Resolving,

    NoSuchConversation,

    /// It is not Done any more: something else has moved it since the pane was
    /// drawn. A Conversation that is wrapping up has the watchers on it already
    /// and needs no press; one that has been closed is the human finished with
    /// the work.
    NotDone,

    /// Nothing on it conflicts any more. The pull request merges again —
    /// somebody resolved it, or the freshening the pane does as it opens found
    /// the conflict gone — and a press that put the Conversation back to
    /// Wrapping for it would be a round trip to Done with nothing done on the
    /// way.
    NothingConflicts,

    /// There is no Worktree on the record for the resolution session to work in.
    /// A Conversation past drafting is supposed to have one, so this is a record
    /// that cannot be true.
    ///
    /// [`Resumed::NowhereToWork`] under another press, and the same thing: a
    /// conflict is resolved by a session doing git in a checkout, and there is
    /// no checkout here to name.
    NowhereToWork,

    /// There is one on the record, the directory it names is not a worktree any
    /// more, and it could not be made again from the branch.
    ///
    /// The one refusal here with nothing for the human to correct, exactly as
    /// [`Resumed::WorktreeRefused`] is: the reason is in the server's log. A
    /// Conversation stays Done for as long as nobody merges its pull request,
    /// which is time enough for a directory to go — so this is the press
    /// refusing over the checkout rather than moving the work back into a
    /// wrap-up that had nowhere to do it.
    WorktreeRefused,
}

/// What pressing Steer found, which is what the press does with the page next.
///
/// The press is an act of its own rather than the first half of the submit: it
/// stops the drive and writes the **pending steer** the form is drawn on, so
/// that nothing new is launched while the human composes and the world the form
/// was written against is the world the submit arrives in. Cancel leaves the
/// Conversation stopped with Resume on offer, which is accepted rather than a
/// bug — the press is what froze it.
///
/// **Two words, because the press has two answers and no more.** A first press
/// and a second are one outcome between them: what the page does with either is
/// go to the item at the end of the Timeline, so which of them happened is the
/// server's own business and is said in its log rather than here.
///
/// Nor does this say what was running. The form's **Interrupt current task**
/// tick follows the live Conversation's `working` — the item may sit open for
/// hours and the session may have been seen out meanwhile — so what the press
/// found is a fact that stops being true, and nothing draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerOpened {
    /// The drive has stopped — or there was never anything driving it — and
    /// there is a pending steer to go to.
    Opened,

    NoSuchConversation,
}

/// What cancelling a pending steer came to.
///
/// Cancel is a press now rather than a modal being dismissed: it takes the
/// pending steer away and leaves the Conversation exactly as the first press
/// left it — stopped, with Resume on offer. Nothing is posted to the Timeline,
/// a steer that decided nothing being no Event, and the stop's own Notice
/// already says the human pressed.
///
/// Nothing to cancel is [`Cancelled`] all the same: a cancel landing behind a
/// submit or another device's cancel has got what it asked for.
///
/// [`Cancelled`]: SteerCancelled::Cancelled
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerCancelled {
    Cancelled,
    NoSuchConversation,
}

/// Where a steer can send a Conversation.
///
/// Draft and Closed are not among them and never will be: each has a way in of
/// its own, and a steer is for the states the work is *done in* — the four rungs
/// of the ladder, and Follow-up and Investigating beside them. A target the form
/// offers is a target something can be set going in, which is why the two that
/// turn on a pull request are drawn out where there is none: an instruction is
/// writable anywhere, Done needs nothing and a question can be asked about work
/// at any stage, but there is no wrapping up and no following up of work nobody
/// can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerTarget {
    /// A new round: the work grilled again, from whatever brief the human writes
    /// on the form and against as much of the last interview as they ask for.
    ///
    /// The target that recreates the most, because it is the one reachable from
    /// the states that hold the least. A Draft has neither branch nor Worktree
    /// and gets both, its base commit resolved as a grill start resolves one; a
    /// closed Conversation kept its branch and lost its Worktree, and gets the
    /// branch checked out again into one.
    Grilling,

    /// The work built: either carrying on from what the branch already holds —
    /// the next task of the backlog, the roadmap it has written — or doing what
    /// the human wrote on the form.
    ///
    /// **The instruction is what makes this a target from anywhere.** Where
    /// something stands, writing nothing carries it on and what is next is the
    /// branch’s own answer, asked exactly as every other turn of the run asks
    /// it — see [`ConversationView::ready_to_continue`], which is the rule the
    /// form offers that by. Where nothing stands there is nothing to pick up,
    /// so an instruction is required and a submit without one is refused by
    /// name — see [`ConversationSteered::NoInstruction`].
    ///
    /// An instruction session is a driver rather than an errand: registered as
    /// driving while it runs, judged by the ordinary end-of-session rules, and
    /// on a clean finish the pipeline carries on from whatever the branch then
    /// holds. Which is why a Conversation that has never said how its work is
    /// built is recorded as building it inline as the steer lands — a state
    /// something runs in with nothing saying how is a record a pressed Resume
    /// refuses on.
    Implementing,

    /// The branch looked at again: the checks watched, the review run, the
    /// comments answered. No payload — the wrap-up's watchers work out for
    /// themselves what is left to do, which is what a pressed Resume already
    /// asks of them.
    ///
    /// Offered only where the record already holds a pull request. A wrapping
    /// Conversation is defined by the one under it, so a steer here is a move
    /// onto a pull request that is already there rather than a way of opening
    /// one — see [`ConversationSteered::NoPullRequest`].
    Wrapping,

    /// The pull request followed up on: a session started on the brief the human
    /// wrote, which answers what they asked, does what they want done about work
    /// that is already pushed, and goes on asking until they are finished.
    ///
    /// **The brief is required**, unlike either of the other written payloads:
    /// there is nothing on the branch that could stand for it, a follow-up being
    /// a thing the human wanted rather than a step of the run. A submit without
    /// one is refused by name — see [`ConversationSteered::NoFollowUpBrief`].
    ///
    /// Offered only where the record holds a pull request, as Wrapping is and
    /// refused by the same name, and only from Done, Wrapping and Closed: what
    /// a follow-up follows up is work that has been seen through or stopped
    /// over its pull request, and a Conversation still building has the
    /// ordinary ways of saying what to do next.
    FollowUp,

    /// A question about this work answered without changing it: a session
    /// started on the brief the human wrote, which finds out what they asked
    /// and goes on asking until they are finished, committing nothing.
    ///
    /// **The brief is required**, as a follow-up's is and for the same reason:
    /// there is nothing on the branch that could stand for the question. It
    /// carries it in a field of its own, as every payload here does, and a
    /// submit without one is refused under its own name — see
    /// [`ConversationSteered::NoInvestigationBrief`].
    ///
    /// Reachable from every state, unlike either of the other two that run: an
    /// investigation is a question about the work rather than a step of it, so
    /// there is nowhere the work can have got to that makes asking one wrong.
    /// Where it leads back to is the state it was steered from — or Done, for the
    /// states nothing returns to.
    Investigating,

    /// Finished with. Nothing runs, so there is no Pairing to settle and no
    /// payload to carry: a steer into Done is the move alone.
    Done,

    /// One of the states the Conversation's Process declares, named by the
    /// submission's [`SteerSubmission::state`]: a state its manifest marks as
    /// taking a steer, with the brief that mark says (ADR-0030, *Process*;
    /// Set 1765, Q28). What runs there is the state's Activity, started with
    /// what the human wrote.
    Declared,

    /// Closed, which is Verkstead's rather than a state any Process declares,
    /// and so on every Steer form whatever the Process: the ordinary Close,
    /// made from the form.
    Close,
}

impl SteerTarget {
    /// Whether work goes on in this state, which is what the rest of the form's
    /// shape follows from.
    ///
    /// A target something runs in needs a Pairing settled and a Worktree to run
    /// in; one nothing runs in needs neither. Said once here because the page
    /// draws the picker by it and the server refuses by it, and two readings of
    /// the same question could come to different answers.
    pub fn runs(self) -> bool {
        match self {
            Self::Grilling
            | Self::Implementing
            | Self::Wrapping
            | Self::FollowUp
            | Self::Investigating
            | Self::Declared => true,
            Self::Done | Self::Close => false,
        }
    }
}

/// One row of the Steer form: somewhere the Conversation can be steered into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerRow {
    /// What a submit names it by.
    pub target: SteerTarget,

    /// The declared state's id, where [`Self::target`] is
    /// [`SteerTarget::Declared`].
    pub state: Option<String>,

    /// What the row reads: the state's word, as its manifest writes it.
    pub word: String,

    /// What the form draws under it, and the field a submit carries it in.
    pub brief: SteerBrief,

    /// Whether the state returns to where it was steered from once its
    /// Activity ends.
    pub detour: bool,

    /// The role whose Pairing the row's one picker settles: the first of the
    /// roles the target state declares, by its name — or nothing where nothing
    /// runs there. A state declaring more takes this pick for the first and
    /// fills the rest where they have none.
    pub role: Option<String>,
}

/// The brief a steer into a state takes, as its manifest's steer mark says
/// (Set 1877, Q5): each a set of fields Verkstead knows how to draw, and the
/// field of [`SteerSubmission`] it is carried in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerBrief {
    /// A new round's Brief and the digest tick: [`SteerSubmission::brief`] and
    /// [`SteerSubmission::digest`].
    Round,

    /// What the human wants done, or nothing where the branch has something
    /// standing: [`SteerSubmission::instruction`].
    Instruction,

    /// What to take up about work already pushed, required:
    /// [`SteerSubmission::follow_up`].
    FollowUp,

    /// The question an investigation answers, required:
    /// [`SteerSubmission::investigation`].
    Question,

    /// Nothing written.
    None,
}

/// What the human settled on the form: where the Conversation goes, what runs
/// the work there, and what to do about anything still running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SteerSubmission {
    /// Which state to move it into.
    pub target: SteerTarget,

    /// The declared state's id, where [`Self::target`] is
    /// [`SteerTarget::Declared`]. What the human writes under it is carried in
    /// the field its brief kind draws — see [`SteerBrief`].
    #[serde(default)]
    pub state: Option<String>,

    /// Whether to end the session that is running where it stands.
    ///
    /// `false` is the default and the ordinary case: the click stopped the
    /// drive, so nothing was started after what is running, and what ends it is
    /// this steer's own launch taking the Worktree from it. `true` is the human
    /// saying they will not wait for it — which is what saves the wait where the
    /// launch would have had to queue behind it, and what ends it at all into
    /// Done, where nothing is launched.
    pub interrupt: bool,

    /// The Pairing the work runs under from here, for a target something runs
    /// in — and what is picked is recorded as the *Conversation's*, because
    /// steering re-settles what runs the work rather than picking for one
    /// session.
    ///
    /// Absent where the target runs nothing, and absent where the human left
    /// the picker on what the Conversation already had: both are a submit that
    /// changes no Pairing. A Conversation with none fixed yet — a steered draft
    /// — is why the pick is part of the form rather than an error path, and one
    /// that arrives with neither this nor a Pairing of its own is refused by
    /// name.
    #[serde(default)]
    pub pairing: Option<ProfileChoice>,

    /// The new round's Brief, for a steer into Grilling.
    ///
    /// It lands as a Brief Event of its own, frozen the moment it does: a Brief
    /// freezes when its round leaves Draft, and a round steered into has no
    /// Draft to leave. A second Brief beside the first rather than an edit of
    /// it — what the earlier round was built from stays on the record.
    ///
    /// Absent is the ordinary case and not a refusal: the session starts on the
    /// Brief that is already there, and the steer leaves nothing but its own
    /// Event behind.
    #[serde(default)]
    pub brief: Option<String>,

    /// The hand-written work, for a steer into Implementing.
    ///
    /// It lands as the Steer Event's own body and a session is started on it —
    /// a driver of the Conversation rather than an errand beside it, so what
    /// follows a clean finish is whatever the branch then holds.
    ///
    /// **Required where nothing stands to be carried on**, and optional beside
    /// carrying on where something does: a branch with a backlog left in it has
    /// an answer to what is next, and a branch with nothing on it has none. A
    /// submit that names Implementing with neither is refused by name — see
    /// [`ConversationSteered::NoInstruction`].
    ///
    /// Whitespace alone is nothing written, exactly as the brief above it: a
    /// textarea somebody tabbed through is not an instruction.
    ///
    /// Nothing anywhere else reads it. A target that starts no session has
    /// nothing to write an instruction for.
    #[serde(default)]
    pub instruction: Option<String>,

    /// The brief, for a steer into Follow-up.
    ///
    /// It lands as the Steer Event's own body, exactly as the instruction above
    /// it does, and the session started on it opens the follow-up: it answers
    /// what the brief asks, does what it asks for, and asks the human what else
    /// there is until they say there is nothing.
    ///
    /// **Required**, which is what makes it the one written payload with no
    /// quiet meaning. Nothing on the branch could stand in for it — a follow-up
    /// is not a step of the run to be picked up — so a submit that names
    /// Follow-up without one is refused by name; see
    /// [`ConversationSteered::NoFollowUpBrief`].
    ///
    /// Whitespace alone is nothing written, as everywhere else here.
    #[serde(default)]
    pub follow_up: Option<String>,

    /// And the question, for a steer into Investigating.
    ///
    /// The follow-up's rule word for word: it lands as the Steer Event's own
    /// body, the session started on it is primed with it as its Brief, it is
    /// **required** because nothing on the branch could stand for a question
    /// somebody wanted asked, and whitespace alone is nothing written. A submit
    /// that names Investigating without one is refused by name — see
    /// [`ConversationSteered::NoInvestigationBrief`].
    ///
    /// Its own field rather than [`Self::follow_up`] sent under another name,
    /// because the form keeps the two apart: what a submit carries is what the
    /// human wrote under the target they picked.
    #[serde(default)]
    pub investigation: Option<String>,

    /// Whether the session is primed with everything the human has already
    /// answered.
    ///
    /// The digest a relaunched grilling assembles for itself — every answered
    /// Question Set of the Conversation, in the order it was asked — offered
    /// here as a choice rather than always sent. A fresh brief is often the
    /// point of the steer, and priming it with the whole of the last interview
    /// would be steering into the argument that has just been left behind.
    ///
    /// Nothing anywhere else reads it: a target that starts no grilling starts
    /// nothing to prime.
    #[serde(default)]
    pub digest: bool,

    /// The registered Repos to put into the sandbox the sessions to come run
    /// in, each with what a setup row would have said about it.
    ///
    /// Sandbox setup rather than a property of one state, which is why it rides
    /// every target work goes on in rather than one of them. Empty is the
    /// ordinary case and the whole of what most steers carry.
    ///
    /// **Adding only.** Nothing here may name a companion the Conversation
    /// already has — one that does is refused rather than obeyed, because the
    /// frozen set only widens and what a session was once given is never taken
    /// back mid-Conversation. Which is also why there is no list beside this
    /// one for taking a companion away.
    ///
    /// Nothing anywhere else reads it: a target nothing runs in has no sandbox
    /// to set up.
    #[serde(default)]
    pub added: Vec<CompanionAddition>,

    /// And the companions already there that the steer opens up: read-only
    /// until now, read-write from here, each with what the branch cut in it is
    /// called.
    ///
    /// **Upgrading only, which is why there is no mode on the rows.** Read-only
    /// is not something this can ask for and neither is removal, so a
    /// downgrade cannot be spelled here at all — what a session was once given
    /// is never taken back mid-Conversation. Nothing here may name a companion
    /// that is read-write already, or a Repo the Conversation has not got: both
    /// are refused rather than obeyed, the first being a row with nothing left
    /// to open and the second a page arguing with the record.
    ///
    /// Nothing anywhere else reads it, for [`Self::added`]'s reason: a target
    /// nothing runs in has no sandbox to open up.
    #[serde(default)]
    pub upgraded: Vec<CompanionUpgrade>,

    /// And the Conversation whose uncommitted changes may go with the close that
    /// makes way for this steer, sent back by the submit that confirms it.
    ///
    /// **The take-up's [`Confirming::discarding`] on the other press** — see
    /// ADR-0020. A steer back into a state something runs in closes the
    /// Conversation that took this pull request over and has finished with it, and
    /// a close takes the Worktree away with whatever was left uncommitted in it.
    /// So a submit stopped over that comes back naming who would lose something —
    /// [`ConversationSteered::WouldDiscard`] — and the submit after it names them
    /// here, which is the human saying to go ahead.
    ///
    /// **What may be lost rather than what will be.** The server reads the
    /// checkouts again on that submit, so a Conversation that is clean by then is
    /// closed without this having meant anything, and one that is dirty and not
    /// named here stops the submit all over again.
    ///
    /// Empty on a first submit, which is every submit that has not been stopped.
    #[serde(default)]
    pub discarding: Vec<i64>,
}

/// One registered Repo a steer puts on a Conversation, with everything a setup
/// row would have settled about it.
///
/// The same four facts a drafting companion is configured with — which Repo,
/// how far into it the work may reach, what its checkout comes off, and what a
/// read-write one's branch is called — because this is the one other moment
/// those questions can be asked: the setup rows have gone by the time anything
/// is steered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CompanionAddition {
    pub repo_id: i64,

    pub mode: CompanionMode,

    /// The branch of that repository's own the checkout comes off, or `null`
    /// for the rule the Conversation's own base follows: that repository's
    /// default branch, as origin holds it at the moment of the steer.
    pub base_ref: Option<String>,

    /// What a read-write one's branch is to be called, or empty for
    /// *mirroring* — the Conversation's own branch name. Empty on a read-only
    /// one as well, its checkout being detached and holding no branch.
    pub branch: String,
}

/// One companion of a Conversation the steer opens up: read-only until now,
/// read-write from here.
///
/// **Two fields rather than four, and the missing two are the point.** There is
/// no mode, because there is one direction — a row that could carry read-only
/// would be a row that could take back what a session was given. And there is
/// no base: what the upgrade comes off is the base already on the row, picked
/// while the Conversation drafted, re-resolved at this moment because the
/// companion is joining the work now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CompanionUpgrade {
    pub repo_id: i64,

    /// What the branch cut in it is to be called, or empty for *mirroring* —
    /// the Conversation's own branch name, exactly as at draft time.
    pub branch: String,
}

/// What became of submitting one.
///
/// Named the way [`GrillingStarted`]'s refusals are, and nothing here is about
/// the state the Conversation was in: the human has looked at the work and said
/// where it goes, so the source is not something to be refused for. What is left
/// to be wrong about is the *target* — a state whose work cannot be set going
/// from what the record holds.
///
/// **Which one other Conversation's state is among**, and only one: a steer into
/// a state something runs in wants the branch, and the pull request this
/// Conversation is on may by now be somebody else's — see [`Self::AlreadyHeld`]
/// and [`Self::WouldDiscard`], and ADR-0020. That is still a fact about whether
/// the target's work can be set going rather than about where the work has got
/// to here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConversationSteered {
    /// Moved: the Steer Event is on the Timeline beside the move, and any stop
    /// the click wrote is gone.
    Steered,

    NoSuchConversation,

    /// Wrapping or Follow-up was named for a Conversation whose work is on no
    /// pull request.
    ///
    /// A wrapping Conversation is defined by the one under it — the store writes
    /// the move and the pull-request row as one act — so there is no wrapping up
    /// to steer into here, and nothing for a follow-up to follow up either. The
    /// form does not offer either target on such a Conversation; this is the
    /// same rule asked again on arrival, the way every named refusal here is.
    NoPullRequest,

    /// Implementing was named with nothing written, for a Conversation with
    /// nothing on its branch to carry on: no backlog with work left in it, and
    /// no roadmap it has written.
    ///
    /// One or the other, never neither. A steer into Implementing either picks
    /// up what stands or does what the human wrote, so a branch where nothing
    /// stands and a form where nothing was written is a session with no job.
    /// The form requires the instruction on such a Conversation rather than
    /// offering the submit and refusing it — see
    /// [`ConversationView::ready_to_continue`], which is what it draws that by
    /// — and this is the same rule asked again on arrival.
    NoInstruction,

    /// Follow-up was named with no brief written.
    ///
    /// One of the two written payloads that are always required. A steer into
    /// Implementing with nothing written carries on what the branch holds and a
    /// steer into Grilling with nothing written grills the Brief that is there;
    /// a follow-up is neither the run's next step nor a round of it, so an empty
    /// one is a session with nothing to follow up.
    NoFollowUpBrief,

    /// And Investigating was named with no question written.
    ///
    /// The same rule on the other required payload, refused under its own name
    /// because what the human is owed is a sentence about what they were doing:
    /// an investigation is a question about the work, and the follow-up's words
    /// name a pull request that a steer into Investigating need not have.
    NoInvestigationBrief,

    /// The state named takes no steer: the Conversation's Process declares no
    /// such state, or declares it without marking it as one a steer goes
    /// into. Named, so the refusal says which.
    NotSteerable {
        state: String,
    },

    /// Grilling was named with no brief written, for a Conversation whose newest
    /// Brief is empty.
    ///
    /// The rule a pressed *Start grilling* is refused by — see
    /// [`GrillingStarted::EmptyBrief`] — asked of the other way in. A grilling
    /// starts from a Brief and a round steered into is frozen where it lands, so
    /// an empty one is an interview about nothing that nothing can go back and
    /// edit. Reachable on a Draft alone in practice: everything past drafting
    /// was grilled out of a Brief somebody wrote.
    EmptyBrief,

    /// Nothing says which account and model the work runs under from here:
    /// neither a Pairing picked on the form nor one the Conversation already
    /// had.
    NoPairing,

    /// The Pairing picked names a Profile that is not there — it was removed
    /// between the list the form read and the pick it made from it.
    NoSuchProfile,

    /// Or a model that Profile does not list, for the same reason.
    NoSuchModel,

    /// Another Conversation is still at work on this Conversation's pull request,
    /// and there is one *open* Conversation per pull request — see ADR-0020.
    ///
    /// The way back is the rule turned around. A Conversation closed to make way
    /// for a take-up — or closed by hand long before — is steered back into work
    /// on the pull request it is on, and the Conversation that took it over may
    /// still be wrapping it up. Which one that is, is the whole of what the human
    /// needs: two live wrap-ups pushing to one branch is what the rule is for, so
    /// the way on is that Conversation rather than this one beside it.
    ///
    /// Only a holder that is still at work. One that has finished with the pull
    /// request is closed to make way and the steer carries on, so a Done, Closed
    /// or Archived Conversation on it is no refusal at all — and a steer into
    /// Done, which runs nothing and needs no checkout, asks none of this.
    AlreadyHeld {
        /// The Conversation that has it, for the way there.
        conversation: i64,
    },

    /// The Conversation this steer would close has uncommitted changes in a
    /// checkout it may write in, so the submit stops and names it. Nothing is
    /// closed and nothing is made, and the pending steer stands.
    ///
    /// **Which is the one thing a close is asked about**, here as at the take-up
    /// — see [`TakenUp::WouldDiscard`], which is this outcome on the other press.
    /// A close takes the Worktree away by force, so whatever was left uncommitted
    /// in it goes with it, and that is the only part of making way that cannot be
    /// undone.
    ///
    /// The submit that follows is the confirming one: it sends these Conversations
    /// back as [`SteerSubmission::discarding`], and the server closes and steers.
    /// The checkouts are read again on that submit rather than trusted from this
    /// one, so a Conversation written in since stops it all over again.
    WouldDiscard {
        /// Every Conversation that would lose something.
        ///
        /// A list rather than one, for the shape's sake: a steer is about the
        /// Conversation's own pull request and nobody else's, so there is one of
        /// them here. Stacks are a Fix Merge Issues start's to clear.
        uncommitted: Vec<Uncommitted>,
    },

    /// The branch has never been made and nothing in the repository answers to
    /// what it would come off.
    ///
    /// A Draft alone, which is the one source with no branch behind it: what it
    /// branches from is the base the human fixed while drafting, or the Repo's
    /// default branch where they fixed none, and a repository that has since
    /// lost either is one they can point at another.
    NoBaseCommit,

    /// What the record names is not a Worktree any more, and git would not make
    /// it again from the branch.
    WorktreeRefused,

    /// One of the Repos the form named is not on the registry — taken off it
    /// between the list the form read and the submit that named it.
    ///
    /// The one companion refusal with no repository in it, because there is no
    /// repository to name: a Repo that is not registered is a row Verkstead
    /// knows nothing about but the id the page sent.
    NoSuchCompanionRepo,

    /// A companion could not be put into the sandbox, and this is which one and
    /// why.
    ///
    /// The repository said, because *which one* is the whole of what the human
    /// needs — the same reason [`GrillingStarted::Companion`] says it. Nothing
    /// is made and nothing is moved for any of these: every question a
    /// companion turns on is asked in front of the session that gets ended, the
    /// stop that gets cleared and the worktree that gets rebuilt, so a steer
    /// refused here is a press that did not happen.
    Companion {
        /// The Repo's registered name.
        repo: String,

        why: SteerCompanionRefusal,
    },
}

/// Which of a companion's ways of not being delivered by a steer this was.
///
/// [`CompanionRefusal`]'s four asked again at the other moment a companion is
/// checked out, and four more that only a steer can meet: the setup card
/// catches those the moment a row is pressed, and a steer is where the same
/// questions are asked past drafting, with nothing in front of them but the
/// submit.
///
/// Two of the four are about the *set* rather than about git, and they come in
/// a pair because a steer does two things to it: an add is refused where the
/// Repo is a companion already, and an upgrade is refused where it is not one
/// yet — or where it is already as open as a companion gets.
///
/// A vocabulary of its own rather than more variants of the grill start's, for
/// the reason [`SteerTarget`] is not [`crate::Lifecycle`]: what a grilling can
/// be refused for and what a steer can be refused for are different lists, and
/// one list would say each press can be refused for things it never could.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum SteerCompanionRefusal {
    /// The Repo named is the Conversation's own. It is already the work's
    /// repository, so adding it beside itself would be a second checkout of it
    /// in one sandbox.
    OwnRepo,

    /// It is under another Author than the Conversation's own Repo, named with
    /// both — see [`CompanionAdded::OtherAuthor`], the same rule a steer is
    /// held to.
    OtherAuthor {
        companion_author: String,
        author: String,
    },

    /// It is a companion of this Conversation already.
    ///
    /// Not an add that quietly changes the row it found: the frozen set only
    /// widens, so a submit naming one that is already there is a page arguing
    /// with the record rather than a change to obey.
    AlreadyAdded,

    /// An upgrade named a Repo that is not a companion of this Conversation at
    /// all — its own repository, or one nothing ever put in.
    ///
    /// The mirror of [`Self::AlreadyAdded`], and refused for its reason: a
    /// steer opens up a row that is there, and one that is not there is a page
    /// arguing with the record rather than a change to obey.
    NotACompanion,

    /// An upgrade named a companion that is read-write already, which is as
    /// open as a companion gets.
    ///
    /// Obeying it would be re-cutting a branch over work that has been
    /// committed to one — the taking-back the whole of this is written to
    /// prevent — so it is refused rather than done again.
    AlreadyReadWrite,

    /// Git would not fetch from that repository's remote, so what its checkout
    /// would come off cannot be trusted to be what the remote is holding.
    FetchFailed,

    /// Nothing in it answers to the base its checkout would come off.
    NoBaseCommit,

    /// A read-write companion's branch is already there, in that repository.
    /// Verkstead did not make it, so it will not take it over.
    BranchExists,

    /// Git would not make the worktree. The reason is in the server's log.
    WorktreeRefused,
}

/// What became of pressing Adopt.
///
/// Named the way [`GrillingStarted`]'s refusals are, and for the same reason: a
/// human is at the workbench pressing the button, and each of these is
/// something different for them to go and do. What is decided while nobody is
/// watching says itself on a Timeline instead — see the server's `continuing`
/// module, which starts the same stage by the other route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Adopted {
    /// The branch and the worktree are made, the stage brief is the Brief, and
    /// the Conversation is implementing the stage.
    Adopted,

    NoSuchConversation,

    /// It is past drafting, so it has been adopted once already — or closed.
    NotDrafting,

    /// It is adopting nothing, which is every Conversation that began with a
    /// Brief and a grilling. There is no roadmap here to take a stage from.
    NotAdopting,

    /// No Pairing is settled for one of the roles the Conversation's Process
    /// declares — every one of which an adopted stage carries, its successors
    /// inheriting them from it.
    NoPairing(RoleWanted),

    /// A chosen Profile cannot be run under as things stand — its account is
    /// not where it was left, or it is a member's and something about this
    /// device or that one is in the way. Which of them, said the way the
    /// Profile's own row says it.
    ProfileBroken(crate::ProfileTrouble),

    /// No git author is configured, so there is nobody for Verkstead to commit
    /// the clearing of an inherited task list as — see
    /// [`GrillingStarted::NoGitAuthor`], the same refusal at the other door and
    /// for the same reason.
    NoGitAuthor,

    /// The Repo's Author is gone, unpicked or awaiting its token — see
    /// [`GrillingStarted::RepoAuthorGone`], the same refusals at the other
    /// door.
    RepoAuthorGone {
        repo: String,
    },
    RepoAuthorUnpicked {
        repo: String,
    },
    RepoAuthorTokenAwaited {
        repo: String,
    },

    /// A companion is under another Author than the Repo — see
    /// [`GrillingStarted::OtherAuthor`], the same refusal at the other door.
    OtherAuthor(OtherAuthor),

    /// Git would not fetch from the Repo's remote, so the roadmap at the base
    /// commit cannot be trusted to be the roadmap origin is holding. Refused
    /// rather than adopted off refs that may be stale: being offline, or having
    /// lost an authentication, is something the human can go and fix.
    FetchFailed,

    /// Nothing in the repository answers to what the stage would branch from —
    /// an overridden commit that has gone, or a default branch that has.
    NoBaseCommit,

    /// No roadmap by that name is readable at the base commit, or what is there
    /// plans nothing.
    NoRoadmap,

    /// The roadmap is there and declares badly, so nothing of it may start
    /// anywhere — and this is the fault, in the words the judgement refuses it
    /// in.
    ///
    /// The one refusal that carries a whole sentence, for
    /// [`Adopted::BranchInTheWay`]'s reason: what there is to go and do about it
    /// is in a line of `ROADMAP.md`, and no phrasing of *that roadmap cannot
    /// start* could say which line or what is wrong with it. The same sentence a
    /// running roadmap leaves on a Timeline and the roadmap's own session is
    /// refused by at `verkstead done`, so one fault reads as one fault wherever
    /// the human meets it.
    Misdeclared {
        /// Why, as the judgement put it.
        why: String,
    },

    /// Every stage of it is done. The roadmap finished — between the notice
    /// being drawn and the button being pressed, if it had a stage a moment
    /// ago.
    RoadmapComplete,

    /// The next stage names a brief that cannot be read at the base commit. The
    /// roadmap's own to fix: starting the stage after it instead would be
    /// Verkstead deciding to skip work.
    NoBrief,

    /// Somebody or something is already on the next stage: Verkstead's own record
    /// says so, or — where it says nothing about that stage — the roadmap
    /// annotates it with a branch that still exists.
    StageInFlight,

    /// The stage's own slug branch is already there. Verkstead did not make it
    /// for this, so it will not take it over — and a branch git would not answer
    /// about counts as one that is there.
    ///
    /// Either under the name a stage is given now or under the one the scheme
    /// gave it before, a stage started under the former shape being just as
    /// started as one started under this shape.
    BranchExists,

    /// A branch of the repository stands where a component of the stage's own
    /// branch path would go — `roadmaps`, or `roadmaps/<roadmap>` — and git
    /// keeps a branch as a file, so it will not make the stage's branch while
    /// that one is there.
    ///
    /// The one refusal that names something for the human to rename, which is
    /// why it carries a name at all: git's own complaint about it goes to the
    /// server log, and the roadmap stalls for good until somebody moves the
    /// branch out of the way.
    BranchInTheWay {
        /// The branch that is in the way.
        by: String,
    },

    /// Git would not make the worktree. The reason is in the server's log — this
    /// is the one refusal with nothing for the human to correct.
    WorktreeRefused,

    /// A companion repo could not be checked out beside the stage's own, and
    /// this is which one and why.
    ///
    /// A Conversation adopting a roadmap is drafting like any other, so its
    /// setup card configures companions like any other — and adoption is the
    /// other press that takes a Draft past drafting, so it checks them out
    /// exactly as a grill start does. Which is why this is
    /// [`GrillingStarted::Companion`] word for word: the same four questions
    /// asked of the same repositories at the other door.
    Companion {
        /// The Repo's registered name.
        repo: String,

        why: CompanionRefusal,
    },
}

/// What became of pressing Start on a **Review** Draft.
///
/// [`Adopted`]'s sibling over the other kind of thing a Draft takes up, and
/// named the same way for the same reason: a human is at the workbench pressing
/// the button, and each of these is something different for them to go and do.
///
/// The refusals it does not share with [`Adopted`] are the ones about a branch
/// that is already there. A stage's branch is a name nothing has yet, so what
/// refuses an adoption is a name being *taken*; a pull request's head branch is
/// the whole point, so what refuses a take-up is that branch holding something
/// origin does not, or somebody else standing on it.
///
/// And the ones in front of all of those, which an adoption has no equivalent
/// of: a stage is named by the row that was pressed, where a Review is pointed at
/// its work in the **Target** field — typed in, or filled out of a Brief that
/// named a pull request — and what that field holds is read at the press. So this
/// list begins with what the field said and what GitHub made of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TakenUp {
    /// The worktree is on the pull request's head branch, the pull request is
    /// recorded, and the Conversation is wrapping it up.
    TakenUp,

    NoSuchConversation,

    /// It is past drafting, so it has been taken up once already — or closed.
    NotDrafting,

    /// It is neither a Review nor one of the Drafts that were started holding a
    /// pull request, so there is nothing here to wrap up.
    NotHoldingOne,

    /// Its Process's plugin is unticked or in trouble, so nothing new starts
    /// on it.
    ProcessNotOffered,

    /// The **Target** field is empty, so there is nothing for this Review to take
    /// up. Anything in it at all is a pull request or a branch — see
    /// [`Self::NoHeadBranch`], which is what a name origin has nothing under
    /// comes back as.
    ///
    /// The press is inert on the page while the field is empty, so this is
    /// what a page whose copy of the world has gone stale gets back.
    NoTarget,

    /// The Target's URL names a pull request of another repository, and `gh`
    /// answers for this Repo's origin. Which repository it named is the whole
    /// of what the human needs: either the URL is the wrong one, or this
    /// Conversation is on the wrong Repo.
    AnotherRepository {
        /// The `owner/repo` the URL said, as it was written.
        named: String,
    },

    /// GitHub has nothing open under that number in this Repo — never opened,
    /// or merged or closed since the Brief was written.
    NoSuchPullRequest {
        /// The number that was asked about.
        number: i64,
    },

    /// GitHub could not be asked at all: no `gh` on the PATH, nobody logged in,
    /// no GitHub remote, a GitHub that would not answer. In `gh`'s own words,
    /// because which of those it is, is the whole of what to go and fix.
    GitHubRefused {
        /// Why, in the sentence the server put it in.
        why: String,
    },

    /// The pull request's head branch is in a fork, so nothing a wrap-up did
    /// could be pushed to it — the fixes would have nowhere to go.
    Fork,

    /// Another Conversation is still at work on that pull request, and there is
    /// one *open* Conversation per pull request — see ADR-0020. Which one is the
    /// whole of what the human needs: the way on is that Conversation rather than
    /// a second one over the same branch.
    ///
    /// Only a holder that is still at work. One that has finished with the pull
    /// request is closed to make way and the take-up carries on, so a Done, Closed
    /// or Archived Conversation on it is no refusal at all.
    AlreadyHeld {
        /// The Conversation that has it, for the way there.
        conversation: i64,
    },

    /// A Conversation this start would close has uncommitted changes in a
    /// checkout it may write in, so the press stops and names it. Nothing is
    /// closed and nothing is made: the Draft is still a Draft.
    ///
    /// **Which is the one thing a close is asked about** — see ADR-0020. A close
    /// takes the Worktree away by force, so whatever was left uncommitted in it
    /// goes with it, and that is the only part of making way that cannot be
    /// undone. A holder whose checkouts are clean is closed with no question at
    /// all.
    ///
    /// The press that follows is the confirming one: it sends these Conversations
    /// back as [`Confirming::discarding`], and the server closes and takes up.
    /// The checkouts are read again on that press rather than trusted from this
    /// one, so a Conversation written in since stops it all over again.
    WouldDiscard {
        /// Every Conversation that would lose something, in the order they
        /// would be closed in.
        ///
        /// A list rather than one: a stack is taken up a link at a time, and
        /// every Conversation standing on a link of it is closed by the one
        /// press.
        uncommitted: Vec<Uncommitted>,
    },

    /// The branch this start needs — the head, or a link of the stack around it —
    /// is checked out somewhere that is no Conversation's: the human's own
    /// checkout of the Repo, or a worktree they made by hand. Git holds one
    /// checkout per branch, so the press stops and names each of them. Nothing is
    /// switched, closed or made: the Draft is still a Draft.
    ///
    /// **The way on is moving that checkout off the branch**, and the press that
    /// follows is the human saying to: it sends these checkouts back as
    /// [`Confirming::switching`], and the server runs `git switch` onto the Repo's
    /// default branch in each before it takes up — or `git switch --detach` at its
    /// tip, where the default branch is checked out somewhere already. See
    /// [`CheckedOut::detaching`]. Read again on that press rather
    /// than trusted from this one, as [`Self::WouldDiscard`]'s list is: a checkout
    /// that has moved off the branch since needs no switch, and one this list did
    /// not name stops the press all over again.
    ///
    /// Asked after [`Self::WouldDiscard`] where both would stop the press, so a
    /// start that needs both is two confirming presses — which takes a stack with
    /// one link held dirty by a Done Conversation and another checked out by hand.
    WouldSwitch {
        /// Every checkout to switch, the head branch's first and then the
        /// stack's from the bottom.
        checkouts: Vec<CheckedOut>,

        /// The branch each would be switched to, or detached at the tip of: the
        /// Repo's default branch.
        to: String,
    },

    /// Git would not switch a checkout off the branch this start needs, so
    /// nothing was taken up and nothing closed. Git's own words, because what it
    /// refuses over is the human's files — a change it could not carry across,
    /// or a merge or rebase in progress — and which files is the whole of what
    /// to go and see to.
    ///
    /// Verkstead never stashes and never discards to get past this: a checkout
    /// git will not switch is one only the human can tidy.
    SwitchRefused {
        /// The checkout, as git named it.
        at: String,

        /// What git said, as it said it.
        said: String,
    },

    /// No Pairing is settled for one of the roles the Conversation's Process
    /// declares — what a red check and a conflict are fixed under among them.
    ///
    /// A **Review** and a **Fix merge issues** declare no grilling role, which
    /// is why this never names one: the work on a pull request is built, there
    /// is no round for a grilling to open, and no picker is drawn for one.
    NoPairing(RoleWanted),

    /// A chosen Profile cannot be run under as things stand — its account is
    /// not where it was left, or it is a member's and something about this
    /// device or that one is in the way. Which of them, said the way the
    /// Profile's own row says it.
    ProfileBroken(crate::ProfileTrouble),

    /// No git author is configured, so there is nobody for the sessions that
    /// fix what is found on the branch to commit and push as — see
    /// [`GrillingStarted::NoGitAuthor`], the same refusal at the other door.
    NoGitAuthor,

    /// The Repo's Author is gone, unpicked or awaiting its token — see
    /// [`GrillingStarted::RepoAuthorGone`], the same refusals at the other
    /// door.
    RepoAuthorGone {
        repo: String,
    },
    RepoAuthorUnpicked {
        repo: String,
    },
    RepoAuthorTokenAwaited {
        repo: String,
    },

    /// A companion is under another Author than the Repo — see
    /// [`GrillingStarted::OtherAuthor`], the same refusal at the other door.
    OtherAuthor(OtherAuthor),

    /// Git would not fetch from the Repo's remote, so what origin holds on the
    /// head branch cannot be known. Refused rather than taken up against refs
    /// that may be a week old.
    FetchFailed,

    /// Origin has no branch by the name being taken up — the head GitHub gave for
    /// a pull request, deleted since or never pushed to this remote, or a
    /// **Target** naming a branch that is not on origin at all. Which is nothing
    /// to wrap up either way: there is nowhere for a review to happen.
    NoHeadBranch,

    /// There is a local branch by that name, and it holds commits origin does
    /// not. Pushing them is the human's, and Verkstead moving the branch under
    /// them would be Verkstead throwing work away.
    BranchAhead,

    /// A local branch by that name has gone its own way, so the press stops and
    /// asks whether to give it up. Nothing is switched, closed or made: the Draft
    /// is still a Draft.
    ///
    /// **Which is a stop rather than a refusal because origin is the authority.**
    /// What is being taken up lives on the remote, and this repository's copy of
    /// the branch is a copy — so the way on is the copy going, and the one thing
    /// in the way of doing that unasked is that a diverged branch can hold work
    /// somebody made here and never pushed. A take-up cannot tell a stale copy of
    /// a rebase from commits written by hand, so it names what it would throw away
    /// and lets the human say.
    ///
    /// **Never silently, and never a guess about which it is.** Discarding without
    /// asking was rejected for the unpushed work, and so was asking only where the
    /// local commits are not patch-equivalent to origin's: the confirm costs one
    /// press and is never wrong.
    ///
    /// The press that follows is the confirming one: it sends this back as
    /// [`Confirming::moving`], and the server moves the local branch on to origin's
    /// tip and takes up. Read again on that press rather than trusted from this
    /// one, as [`Self::WouldDiscard`]'s list is: a branch no longer diverged by then
    /// is taken up by the ordinary rules, and one standing somewhere other than
    /// [`Self::WouldMove::tip`] stops the press all over again.
    ///
    /// Asked after [`Self::WouldSwitch`] where both would stop the press, the stops
    /// being one per thing — so a start that needs a discard, a switch and this is
    /// three presses.
    ///
    /// **A branch merely *ahead* of origin is no stop at all**: see
    /// [`Self::BranchAhead`], which stays a refusal. Discarding there would lose
    /// commits with nothing newer replacing them.
    WouldMove {
        /// The local branch that would be moved on to origin's copy of it.
        branch: String,

        /// The commit it stands at, which is both what the human is being asked
        /// about and what the confirming press is checked against.
        ///
        /// `None` where git lists the branch and will not resolve it — a
        /// repository answering two ways about one name. There is no tip to
        /// compare and nothing to move, so confirming means giving up whatever
        /// the name holds: the branch is deleted and one is cut off origin's in
        /// its place.
        tip: Option<String>,

        /// How many commits it holds that origin's copy has not, which is what
        /// would go.
        ///
        /// `None` where git would not say how the two stand. The stop then says
        /// plainly that what the local branch holds cannot be told, and
        /// confirming gives it up all the same.
        commits: Option<u32>,
    },

    /// A local branch that has gone its own way, found too late to ask about.
    ///
    /// **A backstop now rather than the answer**, which is [`Self::WouldMove`]
    /// above: a press stops there with nothing closed and nothing switched, and
    /// what reaches this is divergence no confirmation covers — a branch moved
    /// between the two presses, or one that went its own way after the stop was
    /// drawn. Refused having made way, which is a thing to say rather than a thing
    /// to undo, and pressing again asks the question over the branch as it stands.
    BranchDiverged,

    /// Git would not move the local branch on to origin's, though it stands
    /// behind it. The reason is in the server's log.
    FastForwardFailed,

    /// The head branch is checked out somewhere already — the human's own
    /// checkout, or another worktree — and git holds one checkout per branch.
    /// Which place it is, is the whole of what the human needs.
    ///
    /// **A backstop now rather than the answer.** A checkout that is no
    /// Conversation's stops the press as [`Self::WouldSwitch`] and is switched
    /// off the branch on the press after it, so what reaches this is the branch
    /// checked out again between that switch and the worktree being made — or a
    /// checkout already on the default branch, which no switch would free.
    CheckedOutElsewhere {
        /// Where it is checked out, as git named it.
        at: String,
    },

    /// Git would not make the worktree. The reason is in the server's log —
    /// this is the one refusal with nothing for the human to correct.
    WorktreeRefused,

    /// A companion repo could not be checked out beside the head branch, and
    /// this is which one and why.
    ///
    /// A Conversation holding a pull request drafts like any other, so its
    /// setup card configures companions like any other — and the take-up is the
    /// press that takes this Draft past drafting, so it checks them out exactly
    /// as a grill start does.
    Companion {
        /// The Repo's registered name.
        repo: String,

        why: CompanionRefusal,
    },
}

/// A Conversation a take-up would close that has something uncommitted in it.
///
/// What [`TakenUp::WouldDiscard`] is made of, and what the composer draws under
/// the press: the id is the way there, and the branch is what the human knows
/// it by — a Conversation is called by its branch everywhere it is listed, once
/// anybody has named one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Uncommitted {
    /// The Conversation, for the way there.
    pub conversation: i64,

    /// The branch it goes under.
    pub branch: String,
}

/// A checkout that is no Conversation's, standing on a branch a take-up needs.
///
/// What [`TakenUp::WouldSwitch`] is made of: where it is, which is what the human
/// knows it by, the branch it is on, which is what pressing again moves it off,
/// and whether it lands on the default branch or detached at its tip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CheckedOut {
    /// Where it is, as `git worktree list` names it.
    pub at: String,

    /// The branch checked out there.
    pub branch: String,

    /// Whether it is detached at the default branch's tip rather than switched
    /// onto it, which is what happens where the default branch is checked out
    /// somewhere already — the human's own checkout of the Repo, nearly always,
    /// beside a worktree they made by hand. Git holds one checkout per branch for
    /// the default branch too, so the files are the default branch's and the
    /// branch itself stays where it is.
    pub detaching: bool,
}

/// What a take-up's press says beyond which Draft is making it.
///
/// Empty on a first press, which is every press that has not been stopped — so
/// this is a body of nothing until a [`TakenUp::WouldDiscard`] gives it
/// something to carry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Confirming {
    /// The Conversations whose uncommitted changes may go: the ones a
    /// [`TakenUp::WouldDiscard`] named, sent back by the press that confirms
    /// them.
    ///
    /// **What may be lost rather than what will be.** The server reads every
    /// checkout again on this press, so a Conversation that is clean by then is
    /// closed without this having meant anything, and one that is dirty and not
    /// named here stops the press all over again.
    #[serde(default)]
    pub discarding: Vec<i64>,

    /// The checkouts that may be switched to the Repo's default branch: the ones
    /// a [`TakenUp::WouldSwitch`] named, by where they are, sent back by the
    /// press that confirms them.
    ///
    /// Read again on this press, as [`Self::discarding`] is: a checkout no longer
    /// on the branch is left alone, and one standing there that this does not
    /// name stops the press all over again.
    #[serde(default)]
    pub switching: Vec<String>,

    /// The local branch that may be given up: the one a [`TakenUp::WouldMove`]
    /// named, sent back by the press that confirms it.
    ///
    /// Read again on this press, as the two above are. A branch that is no longer
    /// diverged is taken up by the ordinary rules and this means nothing; one
    /// standing somewhere other than the tip named here stops the press all over
    /// again, naming where it stands now.
    #[serde(default)]
    pub moving: Option<Moving>,
}

/// The local branch a press says to give up, as the press before it named it.
///
/// What [`Confirming::moving`] carries, and the whole of what makes the
/// confirmation honest: the human saw this branch at this tip, and a press is
/// only an answer to the question it was asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Moving {
    /// The branch, as [`TakenUp::WouldMove`] named it.
    pub branch: String,

    /// The commit it stood at when the stop was drawn, which the server checks
    /// the branch against before it writes: the move is a compare-and-set, so a
    /// branch that has moved since refuses the write rather than losing what
    /// arrived on it.
    ///
    /// `None` where the stop had no tip to name — a branch git lists and will not
    /// resolve. Confirming that means giving up whatever the name holds, there
    /// being nothing to compare.
    pub tip: Option<String>,
}

/// What became of pressing Stop or Force stop.
///
/// One answer for both presses, because they ask for the same thing and differ
/// only in what they will wait for: the run is to stop, and nothing is to be
/// started for this Conversation until Resume is pressed. [`Stopped`] and
/// [`Stopping`] are the two ways that is now true — see each.
///
/// Named the way [`Resumed`]'s refusals are, and for the same reason: a press
/// that quietly did nothing would leave the human watching a run they thought
/// they had stopped.
///
/// [`Stopped`]: ConversationStopped::Stopped
/// [`Stopping`]: ConversationStopped::Stopping
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConversationStopped {
    /// It has stopped: the stop is written, the Notice is on the Timeline, and
    /// nothing more will be launched. Force stop always answers this, and so
    /// does a Stop pressed with nothing running to see out.
    Stopped,

    /// It is stopping: the session running now runs to its own end, and the
    /// Conversation stops before anything else is started. What Stop answers
    /// where there was something to see out.
    Stopping,

    /// It has stopped already, so the stop standing is the one that explains it.
    /// Getting going again is Resume's, not a second stop's.
    AlreadyStopped,

    /// It is drafting, done or closed, so nothing was ever driving it and there
    /// is nothing to stop.
    NotDriven,

    NoSuchConversation,
}

/// What became of closing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConversationClosed {
    /// Closed: the worktree is gone and the branch is not.
    ///
    /// Said too where the worktree would not go — a directory git no longer
    /// reads as a worktree is logged and left, rather than standing between the
    /// human and the end of the Conversation. See [`crate::ConversationView`]'s
    /// worktree, which is `None` from here on either way.
    Closed,

    /// It was closed already, which is not an error — what was asked for holds
    /// either way.
    AlreadyClosed,

    NoSuchConversation,
}

/// And what became of archiving one: putting a Closed Conversation away, so the
/// sidebar stops drawing it.
///
/// Reversible, which is why nothing here is confirmed and why the refusals are
/// so mild: the worst of them says the human asked for something that is already
/// true.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConversationArchived {
    /// Archived: it is off the list, and everything else about it is where it
    /// was.
    Archived,

    /// It was archived already, which is not an error — what was asked for holds
    /// either way.
    AlreadyArchived,

    /// It has not been closed, so there is nothing to put away. A Conversation
    /// still being worked on belongs on the list it is being worked from.
    NotClosed,

    NoSuchConversation,
}

/// And what became of taking one back out, which is the way back from it.
///
/// One refusal fewer than archiving has: there is no state a Conversation can
/// be in that is the wrong one to put back on the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConversationUnarchived {
    /// Unarchived: it is on the list again, for good.
    Unarchived,

    /// It was not archived, which is not an error — what was asked for holds
    /// either way.
    NotArchived,

    NoSuchConversation,
}

/// Whether the sidebar is drawing what the human has archived, and whether
/// there is anything of theirs to draw.
///
/// Their standing choice rather than this device's: it is read back off the
/// server on every load. What is *sent* when the switch is flipped is
/// [`ShowArchived`] rather than this — a position, and nothing about what is
/// behind it, that half being the server's own fact.
///
/// **One switch for the whole merged list**, which is the device the browser
/// opened's: every member of its cluster is asked for its rows at this position
/// rather than filtering by its own (ADR-0020, *The opened device relays*).
///
/// Two answers in one payload because the page has one question. The sidebar's
/// list is filtered by the switch in SQL, so an empty list says nothing about
/// which of the two empties it is — nothing archived, or everything archived
/// and hidden — and that is precisely what decides whether a page with no
/// sidebar draws the switch at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ShowingArchived {
    /// On: the archived Conversations are on the list, in their ordinary
    /// places. Off: they are not drawn at all.
    pub showing: bool,

    /// And whether there is anything archived at all, whichever position the
    /// switch is in. False is a switch with nothing behind it, which is a
    /// switch not worth drawing.
    ///
    /// **Anything archived anywhere in the cluster**, this being the switch for
    /// the merged list: a device with nothing of its own still draws it while a
    /// member has something behind it.
    pub any: bool,
}

/// And putting that switch where the human has just put it.
///
/// The position rather than a flip, so what is sent is what they are looking
/// at — a switch says where it stands, and saying it twice says the same thing.
///
/// Its own type rather than [`ShowingArchived`] said in the other direction:
/// what comes back carries whether there is anything archived as well, and that
/// is the server's fact about the record rather than anything a device could be
/// telling it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ShowArchived {
    /// Where the switch has been put.
    pub showing: bool,
}

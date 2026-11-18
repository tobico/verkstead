//! What Verkstead has been told — the GitHub token, the git author, the
//! languages a session gets build support for and whether a Conversation is
//! shared to its pull request when it settles to Done — as the viewer receives
//! it, and what it sends to change any of them.
//!
//! The token goes one way only. What comes back about it is that there is one,
//! its last four characters and when it was saved, and nothing here can be made
//! to hand over the rest: a page that could show a token is a page that puts one
//! in a browser's history, a screenshot and a scroll-back, and there is nothing
//! the human does with the whole of it that seeing the tail will not do. The
//! four characters are what tells one token from another, which is the only
//! question a settings page has to answer about a secret it holds.
//!
//! Saving one asks GitHub who it authenticates as, and the answer rides back
//! with the save rather than being fetched afterwards: the moment a token is
//! pasted is the moment a wrong one is worth saying so about, and the human is
//! looking at the page then. The save itself happens either way — see
//! [`SettingsSaved`].
//!
//! The languages are the plain half of all this: a switch each and, on the one
//! whose store an sccache bounds, a size — all of them values, all of them
//! readable back. They are the one thing about a Sandbox here that nobody has
//! to configure: a language is on with nothing said, and the switch is the one
//! that takes it away, where the paths below are holes somebody typed. What
//! they are drawn from is the descriptors the server loaded, so a language an
//! installer wrote into `config.yaml` has a box here without a line of this
//! crate knowing its name. One fact travels one way only: whether a session's
//! compiling is cached as well as its downloads and, where it is not, why not —
//! which is the server's own environment and its own platform, and nobody's
//! setting.
//!
//! The Cleanup is that shape twice over: two rows, each a switch and a
//! duration, each read back with the flag that says whether the duration is one
//! somebody typed. What is different is that the two rows fall back the
//! two different ways — the trim is on with nothing configured and the delete
//! is off — and that neither is ever refused: a delete sooner than a trim is
//! two independent clocks doing exactly what they were told.
//!
//! And how much Verkstead runs at once is the Cleanup's field without its switch:
//! one whole number — how many stages of one roadmap may be under way together —
//! read back with the flag that says whether it is one somebody typed, so the page
//! can draw the default as a placeholder. It is the one number here with a floor
//! under it: a limit below one would be a roadmap that starts nothing, so the page
//! refuses one rather than sending it, and a save that carried one anyway
//! configures nothing.
//!
//! Sharing to the pull request is plainer still: one switch, written and read
//! back as itself. It is the one setting here that is **off** with nothing
//! configured — what it turns on writes to GitHub under the human's own
//! account — so what comes back is where it sits rather than whether anybody
//! has been to the page.
//!
//! And how a conflict is resolved is the plainest of the lot: one of two words,
//! written and read back as itself. What travels with it is the warning the page
//! draws beside the second of them — a rebase is force-pushed, and a
//! force-pushed branch rewrites what reviewers have read.
//!
//! And the paths — the Sandbox Configuration binds — are the one thing here
//! said in two places at once. The installation says its own on the command
//! line and the human says theirs in `config.yaml`, and what Verkstead goes by
//! is the union. So each entry comes back saying which of the two said it, and
//! whether the server can see what it names right now: the first is what makes
//! an entry editable here rather than read-only, and the second is a report
//! rather than a refusal — a save lands whatever it was told, and an entry the
//! server cannot see is a row that says so.
//!
//! And the ignore rules are the one thing here a save can be *refused* over: a
//! list of patterns for the comments no agent is ever to be spun up about, and
//! a pattern the regex engine will not take is a rule that would silence
//! nothing while reading as though it silenced something. So they travel as an
//! action rather than as a value — a section that is not about them says
//! nothing about them, and cannot have its own save turned down by a rule
//! somebody hand-edited into the file weeks ago. What comes back names the row
//! and the box, because that is what the page has to draw the error at.
//!
//! And the MCP servers are the ignore rules' shape a second time, for the same
//! reason: a name, a URL and the headers each is spoken to with, and the one
//! other thing on this page a save can be *refused* over — a name that is not
//! lowercase letters, digits and hyphens, or one another declaration already
//! has, is a name nothing could refer to a server by. So they travel as an
//! action too, and what comes back names the row and the box the error is drawn
//! at.
//!
//! **And their header values go the way the token goes.** They are what an API
//! key is sent in, static headers being the only authentication a declaration
//! has, so every one of them is a secret: what comes back about a server's
//! headers is their names, and nothing here can be made to hand over a value.
//! Which is why the declarations are the one thing on this page whose two
//! directions are different shapes — [`McpServer`] going out and
//! [`McpServerEdit`] coming in, with the token's three actions said once per
//! header. A value box left blank keeps what is there, so correcting a URL does
//! not take a key away.
//!
//! **And a declaration that is written down is then tried**, the way a token
//! that is written down is: one MCP `initialize` over streamable HTTP, made by
//! this server with the declaration's own headers, after the save has landed
//! and never before it. What comes back is per server and says one of two
//! things — reached, with the name the server gives for itself, or refused,
//! with which of the three ways it went wrong. A report rather than a refusal:
//! the declaration is saved either way, because a server that cannot be reached
//! from here may be reachable from inside a session's network. See
//! [`ServerTried`].
//!
//! What is different is which way a refusal points. A rule that will not compile
//! silences nothing while reading as though it silenced something; a name that
//! is taken would leave a Conversation's chip pointing at either of two servers.
//! Both are worth turning a save down over, and neither is something a section
//! that is not about them should be able to be turned down by.
//!
//! **A declaration is never renamed here.** The name is what everything that
//! refers to a server refers to it by, so what travels back is the list as it is
//! to stand and the page offers a name field on a new row alone — renaming one
//! is deleting it and declaring another.
//!
//! And the instructions are one text, both ways, and nothing else: the words
//! every session is given whatever harness runs it, in place of the global
//! `CLAUDE.md` a Built Root does not carry. A value like the binds — what is
//! sent is what the file holds afterwards — and the one setting here that
//! nothing could refuse, there being no grammar in a paragraph of prose to get
//! wrong. It travels verbatim in both directions, because verbatim is what a
//! harness is handed.

use serde::{Deserialize, Serialize};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The settings as they stand, read off the two files at the moment they are
/// asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SettingsView {
    pub git_author: Author,

    /// What can be said about that Author's token, or `null` where it holds
    /// none — which is what a Verkstead nobody has told anything looks like.
    pub github_token: Option<TokenSaved>,

    /// And every Author, in the order `config.yaml` lists them — empty on a
    /// Verkstead nobody has told anything. The first of them is `git_author`
    /// above, which is the one a form about something else sends back and the
    /// wizard's git step asks for.
    ///
    /// What the Git section's dropdown offers, once there are two to choose
    /// between, and what its fields are drawn from.
    pub authors: Vec<AuthorSaved>,

    /// And the languages a session is given build support for, one per
    /// descriptor the server loaded — the ones Verkstead ships with whatever
    /// `config.yaml` says merged over them.
    ///
    /// In the order the descriptors were written, which is the order the pane
    /// draws them in: the built-ins first and an installer's own after them.
    /// Never empty, Rust being built into the binary.
    pub languages: Vec<LanguageView>,

    /// And what the Cleanup does to an archived Conversation, and how long
    /// after the archiving it does it.
    pub cleanup: CleanupView,

    /// And how much Verkstead runs at once: how many stages of one roadmap may
    /// be under way together, how many Conversations take a place across the
    /// whole server, and how many of those places are taken as this was drawn.
    pub at_once: AtOnceView,

    /// And how a conflicted pull request is resolved in every Repo that has not
    /// said otherwise.
    ///
    /// Never null, the way a language's switch is never null: nothing
    /// configured is a merge, so what comes back is where the setting sits
    /// rather than whether anybody has been here. A Repo's own override is on
    /// the Repo — see [`crate::RepoView::conflict_resolution`].
    pub conflict_resolution: ConflictResolution,

    /// And whether a Conversation's record is published and linked on its pull
    /// request when the work settles to Done.
    ///
    /// Never null either, and false where nobody has said: this is the one
    /// setting on the page whose unconfigured state is the off one, because
    /// what it turns on writes to GitHub under the human's own account.
    pub share_on_done: bool,

    /// And the Sandbox Configuration binds, from both of the places they are said.
    pub paths: PathsView,

    /// And whether Smart App Control is on, on a Windows machine that has it —
    /// which is the standing line in the Sandbox section, and the second of the
    /// three places that state is drawn.
    ///
    /// **Read-only, the way a language's `compiling` is**: it is the machine
    /// rather than a setting, and turning it off is the human's one-way
    /// decision in Windows Security. It is here because the wizard is a first
    /// run rather than somewhere to go back to, and this is where a condition
    /// is read long after one — a machine that has hardened since onboarding
    /// says so here and nowhere else on the page.
    ///
    /// `null` is every machine with nothing to warn about, which is both
    /// Unixes and every Windows box the setting is off on. See
    /// [`crate::AppControl`].
    pub app_control: Option<crate::onboarding::AppControl>,

    /// And how much memory one session of this device may take before the
    /// kernel ends it, where this platform bounds what a session takes at all.
    ///
    /// `null` is a Mac and a Windows box: a seatbelt and a local account bound
    /// what a session *reaches* and not what it takes, so there is no ceiling
    /// to draw and the Sandbox pane draws no field for one — see
    /// [`MemoryCeilingView`].
    pub memory_ceiling: Option<MemoryCeilingView>,

    /// And the comments nobody wants addressed, in the order they were written
    /// down — empty on a Verkstead that has been told to ignore nothing, which
    /// is the ordinary condition rather than a setting half made.
    ///
    /// Exactly as the file holds them, a pattern that will not compile
    /// included: this is what the editor draws back into its rows, and a rule
    /// quietly left out of the read would be one the human could not correct.
    pub ignored_comments: Vec<IgnoreRule>,

    /// And the MCP servers declared for this installation, in the order they
    /// were written down — empty on a Verkstead nobody has declared any on,
    /// which is a Conversation with nothing to attach.
    ///
    /// Exactly as the file holds them, a name the page would have refused
    /// included: this is what the section draws back into its rows, and a
    /// declaration quietly left out of the read would be one the human could
    /// neither use nor correct.
    pub mcp_servers: Vec<McpServer>,

    /// And the one text every session is given, whatever harness runs it —
    /// empty on a Verkstead nobody has typed one into, which is a session told
    /// nothing beyond what its Repo carries.
    ///
    /// A string rather than an optional, and empty for nothing, the way the
    /// author's two halves are: the box on the page holds a string either way,
    /// and clearing it is how the text is taken off.
    ///
    /// Verbatim, line breaks and leading spaces and all. What a harness is
    /// handed is these words, so what comes back here has to be the ones that
    /// were typed rather than a tidied copy of them.
    pub instructions: String,

    /// And what is running as this was drawn, which is what a language's
    /// Clear is refused over — see [`LanguageCleared`].
    pub running: Running,
}

/// How many sessions and Conversation Terminals are running this moment.
///
/// Both, because both are sandboxed with the stores: a Clear while either runs
/// would take a package from under a build. Counted apart, so the page can say
/// which it is waiting on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Running {
    pub sessions: usize,
    pub terminals: usize,
}

/// What became of a Clear: every store of one language emptied — sccache's
/// included for Rust — or why not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum LanguageCleared {
    /// Emptied, and the settings as they stand afterwards — the cleared
    /// language's disk use measured again, so the page draws what is left.
    Cleared { settings: Box<SettingsView> },

    /// Refused, because something is running: a Clear never waits, the way the
    /// sweep does, because a human pressed it and is there to be told.
    Running(Running),

    /// No language of that name is loaded, or it names no store to clear.
    NoSuchLanguage,
}

/// How a merge conflict between a pull request and its base branch is resolved.
///
/// Two words for two ways of putting the base's work on a branch that has
/// diverged from it, and what tells them apart is what happens to the commits
/// already pushed: a merge leaves every one of them where it is, and a rebase
/// writes them again and has to be force-pushed — which rewrites what reviewers
/// have read and breaks anything stacked on the branch.
///
/// Which is why the page says so beside the choice rather than leaving it to be
/// found later, and why merge is what nobody choosing anything gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ConflictResolution {
    /// Merge the base branch into the work branch and push the merge.
    Merge,

    /// Rebase the work branch onto the base branch and force-push what comes
    /// out.
    Rebase,
}

/// Every path Verkstead has been told about, from both sources at once: the
/// extra directories a sandbox is given beyond the surface every one of them
/// has.
///
/// The installation's own entries come first, and the settings' follow in the
/// order they were written down. That is the order the two were decided in: a
/// flag is said once when the machine is set up, and the file is where somebody
/// has been adding to it since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PathsView {
    /// Every configured bind, which is a directory every sandbox gets.
    pub binds: Vec<BindEntry>,
}

/// And one Sandbox Configuration bind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct BindEntry {
    /// The directory bound in, read out of the entry — and the whole entry as
    /// it was written, where nothing could be read out of it at all. A row
    /// nobody can see is a row nobody can correct.
    pub path: String,

    pub source: PathSource,

    pub resolution: PathResolution,
}

/// Which of the two places an entry was said in.
///
/// What decides whether the page will let it be edited: the installation's are
/// the unit's word or the command line's and are read-only wherever they are
/// drawn, and the settings' own are the human's to add to and take away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PathSource {
    /// A `--sandbox-bind`, from the command line or from the environment the
    /// server was started in.
    Installation,

    /// And one out of `config.yaml`, which is the file this page writes.
    Settings,
}

/// Whether the server can see what an entry names, at the moment it was asked.
///
/// Reported rather than refused: a save lands whatever it was told, so an entry
/// naming a directory nobody has made yet is something to say on the row rather
/// than something to turn a save down over. It is also how a nix install learns
/// that a path added here needs the installer to widen the unit's namespace
/// before it can do anything — the file says it, and the server cannot see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PathResolution {
    /// The server can see it, which for a bind is anything at all being there.
    Resolves,

    /// It cannot, and this is why, in the words it is logged in.
    Unresolved { why: String },
}

/// One language as the settings page draws it: what to call it, whether
/// sessions get it, and how big its store may grow.
///
/// **Every key of an entry that a save writes is here, the size included.**
/// One request writes the whole of `config.yaml`, so a page that only knew the
/// sizes it drew a field for would be a save that emptied the rest — see
/// [`LanguageEdit`], which is those same two keys going the other way.
///
/// The switch is never null. Nothing configured is on, so what comes back is
/// where the switch *sits* rather than whether anybody has touched it — a page
/// that drew a third state would be asking the human to understand a
/// distinction the server does not make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct LanguageView {
    /// The name `config.yaml` keys it by — `rust` — which is what a save names
    /// it back and what nothing on the page ever shows.
    pub name: String,

    /// And what to call it where somebody reads it: the descriptor's `label`,
    /// or the name above where the file gave none. Always a word to draw, so
    /// the page never has to decide what an unlabelled language is called.
    pub label: String,

    /// Whether sessions get it at all.
    pub enabled: bool,

    /// The built-in plugin whose tick on the Plugins page is this switch, by
    /// its display name — `Rust & C/C++` — where one provides it: the page
    /// draws no checkbox for it, and a save's `enabled` for it is not written.
    /// Null for a language only `config.yaml` describes, whose box is here.
    pub plugin: Option<String>,

    /// How big its store may grow, in sccache's own words — `30G`, `500M`:
    /// what is written down where somebody wrote one, and the default where
    /// nobody did. Always a value, so the page always has a word to draw.
    ///
    /// **As written, even where it is not a size** — which only a hand-edit of
    /// `config.yaml` can make it, and which `size_unread` below then says. It
    /// is what a save puts back, and a save about a checkbox has no business
    /// rewriting a word somebody typed into the file.
    ///
    /// **Every language's, not only the ones with a field for it.** It is a key
    /// of that language's entry whoever wrote it, and the page sends both keys
    /// of every entry back; what decides whether there is a field is `store`
    /// below.
    pub size: String,

    /// Whether that size is one somebody typed, rather than the default being
    /// shown. What says which of the two a save is putting back.
    pub size_configured: bool,

    /// And the default itself: what the store is held to where nobody has
    /// said, and where what they said is not a size. `30G` for Rust, `10G` for
    /// everything else. What a field draws as its placeholder — a value nobody
    /// chose should not look like a choice.
    pub default_size: String,

    /// Why the size written down is not the one in force, where it is not: a
    /// clause following the word, the same one a save sending it would have
    /// been refused in. The store is held to `default_size` meanwhile.
    pub size_unread: Option<String>,

    /// Whether the language has a store of its own, which is what says there is
    /// a size field to draw under its box. False for C/C++, whose whole
    /// descriptor is the Compile Server's launchers: that server's store is
    /// sized by the first language naming it, which says so under its own box.
    pub store: bool,

    /// And how much its store holds on disk, beside the size above — measured
    /// in the background and handed over as it was last measured, so a read of
    /// this page never waits on a walk of a store.
    pub disk_use: DiskUse,

    /// And each directory of that store, with how it is kept under the size
    /// above — in the order the descriptor names them, and empty for a
    /// language naming none.
    pub stores: Vec<StoreView>,

    /// And when those of its stores the sweep keeps under the size were last
    /// swept, RFC 3339 — null where they have not been since the server
    /// started, which is also every language whose stores the sweep never
    /// touches.
    ///
    /// A sweep runs only while no session or terminal does, so a machine that
    /// is never idle is never swept, and this is where that is seen.
    pub swept: Option<String>,

    /// Whether this language compiles through the Compile Server, and where it
    /// does, whether that compiling is really being cached — null for a
    /// language whose descriptor names no such capability.
    ///
    /// Hung off the language rather than standing beside the list, because it
    /// is the language's: the server runs one Compile Server, sized by
    /// whichever switched-on language asks for it.
    ///
    /// Read-only, and the one fact here nobody can set from a page: it is the
    /// server's own environment and its own platform. Anything but
    /// [`CompileCaching::Cached`] means a session's downloads are still shared
    /// and its dependencies are compiled every time, which is a slow build
    /// rather than a broken one.
    pub compiling: Option<CompileCaching>,

    /// And why this language's entry in `config.yaml` was not used, where it
    /// was not — null for the ordinary case, which is every language on a
    /// machine whose file reads.
    ///
    /// Read-only, the way `compiling` above is: what it reports is the file
    /// rather than a setting, and the fix is in the file. Which is
    /// what makes it the one thing on this page that turns a language's
    /// controls off — see [`UnreadEntry`].
    pub unread: Option<UnreadEntry>,
}

/// How much a language's store holds on disk, as the server last measured it.
///
/// **A figure the server holds rather than one it reads for this request.**
/// Measuring is a walk of every file in a store, which for a year's packages is
/// seconds of disk, so it runs on a pace of its own and this is whatever it
/// last found — or that it has found nothing yet, which a server that has just
/// started says until its first walk is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum DiskUse {
    /// The descriptor names no store directory, so there is nothing of it to
    /// measure — an installer's own that gives variables and says nothing of
    /// where they write, or C/C++, whose objects are Rust's store.
    NoStore,

    /// It names one and has not been measured since the server started.
    NotMeasured,

    /// Every directory of its store together, in bytes: each file once, however
    /// many links it has, and nothing a symlink points at.
    ///
    /// **And `in_units`, the part of that the sweep holds to the size**: what
    /// is in the units of the stores it takes whole packages out of. Null for a
    /// language with no such store. The rest — an index, metadata, a store its
    /// tool evicts, what no unit names — is on the disk too, and is not what
    /// the sweep holds to the size, because it is nothing the sweep can take.
    Measured { bytes: u64, in_units: Option<u64> },
}

/// One directory of a language's store, by the name its descriptor keys it
/// under, and how it is kept under the language's size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StoreView {
    pub name: String,
    pub eviction: Eviction,
}

/// How one store is kept under its language's size — one of three answers, each
/// the descriptor's own.
///
/// **Every store held to the size by the sweep is held to it together**, and a
/// store its tool evicts is held to it on its own: so a language with one of
/// each, which is Rust, may hold up to twice its size between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Eviction {
    /// The tool filling it is handed the size and evicts for itself, and the
    /// sweep leaves it alone — sccache.
    ByItsTool,

    /// The sweep takes whole packages out of it, oldest first, while no
    /// session is running.
    ByUnit,

    /// Nothing: its descriptor names no unit, so it is never swept and grows
    /// as its tool fills it.
    NotSwept,
}

/// What became of a language whose entry in `config.yaml` could not be read.
///
/// **Both halves are drawn**, because they are two different things to do. The
/// reason is what there is to fix — and where a variable is what was refused it
/// names the variable, that being the whole of the fix. What it is running on
/// meanwhile is whether anything is broken right now: a language that fell back
/// to the descriptor Verkstead ships is one whose cache is working exactly as it
/// did before the entry was written, and a language with nothing to fall back to
/// is off until somebody goes and looks.
///
/// And while it is here the page draws that language's controls disabled. The
/// two keys they write go into the entry this reports on, and an entry nothing
/// could read is one nothing can be written into: a box that sprang back the
/// moment it was ticked would be a worse answer than a box that says why it
/// cannot be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct UnreadEntry {
    /// Why, as a clause the page puts the words *its entry in `config.yaml`* in
    /// front of — `sets PATH, which the Sandbox sets itself. Take that name out
    /// of the entry`, or `could not be read: …` in the reader's own words.
    ///
    /// The server's sentence rather than a code the page turns into one: what
    /// goes wrong in a file somebody hand-wrote is open-ended, and a viewer
    /// holding the vocabulary would be a release that could not add a reason.
    pub why: String,

    /// And what the language is running on meanwhile.
    pub running_on: RunningOn,
}

/// Which of the two happened to a language whose entry would not load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum RunningOn {
    /// The descriptor Verkstead ships, which is what this language had before
    /// that entry was written. Nothing is broken; the entry is.
    BuiltIn,

    /// Nothing — there is no built-in of that name — so the language is off
    /// until the entry is fixed.
    Nothing,
}

/// Whether a session's compiling is cached, and where it is not, what would
/// have to change.
///
/// **It carried a third answer and does not any more.** There used to be a
/// platform where no session compiled through an sccache whatever was
/// installed: a Windows session ran inside an AppContainer, which is refused
/// the loopback an sccache client reaches its server over. That was a thing
/// nobody could fix and a page telling them to install something would have
/// been lying about — so it was its own answer, drawn with its own sentence. A
/// Windows session runs as a local account of Verkstead's own now and reaches
/// the loopback like anything else, so the answer went with the reason for it.
///
/// An enum rather than the boolean two answers come to, because what is being
/// said is *why not* rather than *whether*: a platform that could not reach a
/// compile server would be an answer here again, with its own true reason —
/// see `build_cache::compiles_through_an_sccache` on the server, which is the
/// one place a platform's answer is said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum CompileCaching {
    /// The server found an sccache, and every session compiles through the one
    /// Compile Server this machine runs.
    Cached,

    /// It found none on its own `PATH`, so a session downloads once for the
    /// machine and compiles for itself. Installing sccache where the server can
    /// see it is the whole of what is missing.
    NoSccache,
}

/// The Cleanup as the settings page draws it: the two things that happen to an
/// archived Conversation, and when.
///
/// Two rows of the same shape and two different answers with nothing
/// configured, which is what the page has to draw: the trim is on at three
/// days, and the delete is off at thirty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CleanupView {
    /// The bulk taken out of an archived Conversation: the full agent output,
    /// the Transcripts and the session names, which is everything a Share never
    /// carried.
    pub trim: CleanupStepView,

    /// And the whole of it taken away, which is the one thing here that
    /// forgets.
    pub delete: CleanupStepView,
}

/// One of those two: whether it happens, and how long after the archiving.
///
/// The switch is never null, the way a language's is not: what comes back
/// is where the switch *sits* rather than whether anybody has touched it. The
/// days are always a number for the same reason, with the flag beside them
/// saying whether it is one somebody chose — which is what lets the field draw
/// the default as a placeholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CleanupStepView {
    pub enabled: bool,

    /// How many days after the archiving, counted from the archiving itself
    /// rather than from the other step: the two clocks are independent, so a
    /// delete sooner than a trim is a Conversation deleted before it was ever
    /// trimmed rather than anything to put right.
    pub days: u32,

    /// Whether those days are ones somebody typed, rather than the default
    /// being shown.
    pub days_configured: bool,
}

/// And the Cleanup as the human has just set it.
///
/// The days are a string because that is what a form holds, and an empty one is
/// *no duration configured* rather than a duration of nothing — which is what
/// clearing the field means and what puts the default back. So is anything that
/// is not a whole number of days: the page sends what was typed, and nothing
/// here is refused over it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CleanupEdit {
    pub trim: CleanupStepEdit,
    pub delete: CleanupStepEdit,
}

/// One row of it: the switch, and the days as they were typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct CleanupStepEdit {
    pub enabled: bool,
    pub days: String,
}

/// How much Verkstead runs at once, as the settings page draws it.
///
/// Two numbers: how many stages of one roadmap may be under way together, and
/// how many Conversations take a place across the whole server. Each is always
/// there, the way the Cleanup's days are, with the flag beside it saying whether
/// it is one somebody chose — which is what lets the field draw the default as a
/// placeholder.
///
/// And the switch the first of those numbers stands under: whether a roadmap's
/// stages may run side by side at all, which is **off where nobody has said**
/// and the one answer on this page given before anybody chose it.
///
/// And **how many of the server's places are taken**, which is neither a setting
/// nor a default but a reading: a server whose places are all held by stages
/// waiting on answers starts nothing more until one is answered, and the pane
/// draws that beside the limit rather than leaving it to look like a stall.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AtOnceView {
    /// How many stages of one roadmap may be under way together. At least one,
    /// always: a roadmap with no places would start nothing at all.
    ///
    /// A count of places rather than a quantity of anything, which is what the
    /// scheduler is handed — see `stages::next_stage` on the server.
    pub roadmap_stages: usize,

    /// Whether that number is one somebody typed, rather than the default being
    /// shown.
    pub roadmap_stages_configured: bool,

    /// And how many Conversations take a place across the whole server, whatever
    /// roadmap or Process they belong to. At least one for the reason above it: a
    /// server with no places would start nothing at all.
    pub conversations: usize,

    /// And whether *that* number is one somebody typed.
    pub conversations_configured: bool,

    /// Whether a roadmap's stages may run **side by side**, which is what the
    /// first number above is a limit on: unticked, a roadmap runs one stage at a
    /// time whatever its lines declare, and nothing consults that number.
    ///
    /// A switch with no flag beside it, unlike the two numbers: there is no
    /// third state to draw. Off is both the answer nobody has given and an
    /// answer somebody chose, because the cheaper of the two — one chain, every
    /// stage cut from the top of it — is what an unasked human gets (ADR-0031).
    pub stages_side_by_side: bool,

    /// How many of those places are taken, **as of the moment the page asked**.
    ///
    /// Off the two registers a place is counted from — a Conversation with a
    /// session running or a driver registered — so it is the same count the next
    /// unattended start will be measured against, and not a reading of anything
    /// stored. It may stand above `conversations`: a press goes ahead over the
    /// limit and is counted from then on.
    pub places_taken: usize,
}

/// How much memory one session of this device may take before the kernel ends
/// it: the **Memory Ceiling**, as the Sandbox pane draws and sets it (ADR-0032).
///
/// **The device's own figure rather than a work setting mirrored across the
/// cluster.** What a session may take is a fact about the machine it is taken
/// from, so this is read off that machine's `config.yaml` and written back to
/// it, and the figure on another device of the cluster is that device's.
///
/// The three fields are the shape a size wears everywhere on this page — see
/// [`LanguageView::size`], which is the build cache's: what is written down,
/// whether somebody wrote it, and the default to draw as a placeholder where
/// nobody did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct MemoryCeilingView {
    /// The figure as `config.yaml` holds it, or the device's own default where
    /// nobody has written one. Always a value, so the field always has a word
    /// to draw.
    ///
    /// **As written, even where it is not a size** — which only a hand-edit of
    /// that file can make it, and which `size_unread` below then says. It is
    /// what a save puts back, and a page that quietly redrew a typo as the
    /// default would take it away without saying so.
    pub size: String,

    /// Whether that figure is one somebody wrote, rather than the default being
    /// shown. What says which of the two a save is putting back.
    pub size_configured: bool,

    /// And the default itself: what a session is bounded at where nobody has
    /// said, which the packaged module passes and which is 8 GB where nothing
    /// did. What the field draws as its placeholder — a value nobody chose
    /// should not look like a choice.
    pub default_size: String,

    /// Whether what is written down is not a size at all, so the default is in
    /// force instead. A hand-edit is the only way to get here, the page
    /// refusing a figure it cannot read rather than sending it.
    pub size_unread: bool,
}

/// And how much Verkstead is to run at once, as the human has just set it.
///
/// Strings because that is what a form holds, and an empty one is *nothing
/// configured* rather than a limit of nothing — which is what clearing the field
/// means and what puts the default back.
///
/// What the page will not send is a number below one, in either field. Every
/// other field here sends whatever was typed and lets the server read what it can
/// of it; these two have a floor, because what a limit of nought asks for is a
/// roadmap — or a server — that never starts anything, and there is no reading of
/// that worth writing down. A save carrying one anyway configures nothing, which
/// is the default again.
///
/// And the switch those two stand under as a value rather than a string, a tick
/// having two answers and no empty state: a save says which of the two this is,
/// the way [`SettingsEdit::share_on_done`] does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AtOnceEdit {
    pub roadmap_stages: String,
    pub conversations: String,

    /// Whether a roadmap's stages may run side by side at all. Sent by every
    /// section, as every value here is: one request writes the whole of
    /// `config.yaml`, so a save that left the tick out would be a save that
    /// unticked it.
    pub stages_side_by_side: bool,
}

/// Who a session's commits are by: the Author the Git section is about, which
/// is whichever its dropdown picked — the first in `config.yaml`'s list, on a
/// read and wherever there is only one.
///
/// The names as strings rather than optionals, empty where nothing is
/// configured: the form holds them that way, and half an author is a real
/// state — a name with no address is what git complains about by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Author {
    /// The uuid it is kept under, or `null` where there is no Author yet —
    /// which is a fresh install. A save sending `null` is about the first
    /// Author, and makes it under a fresh uuid where there is none and the
    /// fields hold anything. A save sending a uuid that is not in the list is
    /// a new Author, written on the end of it: that is **Add author**, which
    /// mints the uuid in the page.
    pub id: Option<String>,

    /// What it is called in rows and pickers, empty where nobody named it and
    /// the git name stands in. Sent back as it came on a save from a section
    /// that does not draw it.
    pub display_name: String,

    pub name: String,
    pub email: String,
}

/// One Author as the settings files hold it, with what can be said about its
/// token beside it.
///
/// Its uuid is always there, unlike [`Author`]'s: this is a read of an Author
/// that exists, where that is also what a fresh install's save sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AuthorSaved {
    pub id: String,

    /// What it is called in rows and pickers, empty where nobody named it and
    /// the git name stands in.
    pub display_name: String,

    pub name: String,
    pub email: String,

    /// What can be said about its token, or `null` where it holds none.
    pub github_token: Option<TokenSaved>,
}

/// One Author of the cluster's **one list**: a record every device holds,
/// whichever made it (ADR-0028).
///
/// What `GET /api/ui/authors` answers, to this device's pages and to a member
/// across the link alike — which is why there is **nothing of the token** here,
/// not even its last four: whether one is held is all a row says about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AuthorEntry {
    pub id: String,

    /// What it is called in rows and pickers, empty where nobody named it and
    /// the git name stands in.
    pub display_name: String,

    pub name: String,
    pub email: String,

    /// Whether this device's `secrets.yaml` holds a GitHub token for it.
    pub holds_token: bool,
}

/// One Author's **token**, as a member holding a copy hands it to another for
/// the copy kept in its own `secrets.yaml` (ADR-0028).
///
/// A member's own call on the Peer Listener and never the viewer's: no page
/// draws it, so it is not in the viewer's types. `null` is an Author the
/// device asked holds no token for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorToken {
    pub token: Option<String>,
}

/// One MCP server declaration's **header values**, as a member holding a copy
/// hands them to another for the copy kept in its own `secrets.yaml`
/// (ADR-0028), by header name.
///
/// A member's own call on the Peer Listener and never the viewer's, as
/// [`AuthorToken`] is. Empty is a declaration the device asked holds no values
/// for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpHeaderValues {
    pub headers: std::collections::BTreeMap<String, String>,
}

/// One Author's fields and its token, edited alone, on the device it is
/// pressed on: a write to the Author's record there, which every member pulls.
///
/// The Author alone rather than a [`SettingsEdit`], which is the whole of the
/// files it is made on. The fields are values and the token is an action, as
/// they are in a settings save, for its reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AuthorEdit {
    pub display_name: String,
    pub name: String,
    pub email: String,
    pub github_token: TokenEdit,
}

/// What became of an [`AuthorEdit`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AuthorEdited {
    /// Written to the Author's record, and the token into this device's
    /// `secrets.yaml` where the edit set one — with what GitHub made of it,
    /// asked from here, or `null` where the edit was not about a token.
    Saved { verified: Option<Verified> },

    /// No live Author has that uuid: one removed since the page was drawn,
    /// most likely.
    NoSuchAuthor,
}

/// What became of removing an Author, from the Git section's switcher — or of
/// **Repoint them all to…** on the refusal, which removes it once every Repo
/// pointing at it has been pointed elsewhere.
///
/// Refused while a registered Repo points at it (ADR-0025, ADR-0028): its next
/// session would have nobody to commit as. This device's Repos are looked at
/// and every member's that answers; a member that does not is skipped and named
/// in `unasked`, and blocks nothing. An unregistered Repo keeps the association
/// as history and blocks nothing either.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AuthorRemoved {
    /// A deletion stamp on its record, which every member pulls, and its
    /// token out of `secrets.yaml`. `unasked` names the members that were not
    /// answering, whose Repos were not looked at.
    Removed { unasked: Vec<String> },

    /// No Author with that uuid is configured: one removed since the page was
    /// drawn, most likely. Or, for a repoint, the Author picked to repoint to.
    NoSuchAuthor,

    /// Registered Repos point at it, each with its device: this device's first,
    /// then each member's, alphabetically within each. Never empty.
    InUse {
        repos: Vec<PointingRepo>,
        unasked: Vec<String>,
    },

    /// **Repoint them all to…** was refused for these Repos, so the Author
    /// stays. The rest were repointed. Never empty.
    Unrepointed {
        repos: Vec<UnrepointedRepo>,
        unasked: Vec<String>,
    },
}

/// A Repo an Author's removal found pointing at it, named with its device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PointingRepo {
    /// What its device calls it, which is its directory's own name.
    pub name: String,

    /// The member it is registered on, by the name the human gave that
    /// machine, or `null` for this device.
    pub device: Option<String>,
}

/// A Repo **Repoint them all to…** could not repoint, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct UnrepointedRepo {
    pub repo: PointingRepo,
    pub why: Unrepointing,
}

/// Why one Repo was not repointed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Unrepointing {
    /// Live work has it in it, named by branch, as a repoint on its own row is
    /// refused: the Conversations on it in `on`, and the ones holding it as a
    /// Companion Repo in `beside`.
    InUse {
        on: Vec<String>,
        beside: Vec<String>,
    },

    /// Its device does not hold the Author picked yet: one made since that
    /// device last pulled the records.
    NoSuchAuthor,

    /// Its device did not take the repoint, in a sentence naming the machine.
    Refused(String),
}

/// Everything about the Author's token that is not the token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct TokenSaved {
    /// Its last four characters — fewer, for a token shorter than that, which
    /// is a hand-edit rather than anything GitHub issued.
    pub last_four: String,

    /// When the secrets file was last written, RFC 3339. The file's own
    /// modification time rather than a stamp stored beside the token: the file
    /// is the source of truth, and a hand-edit that moved the token would leave
    /// a stored stamp saying the wrong day.
    pub at: String,
}

/// The settings as the human has just written them.
///
/// The author fields and the token travel together because the page saves as
/// one — and the token's half is an action rather than a value, because most
/// saves are not about the token at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SettingsEdit {
    pub git_author: Author,

    /// What is to become of the token of the Author `git_author` is about —
    /// the one it names, or the one a `null` uuid makes.
    pub github_token: TokenEdit,

    /// The languages as the page has just left them, as values rather than as
    /// an action: there is nothing secret about a switch or a size, so a save
    /// says where each of them is to stand and the server writes it down.
    ///
    /// One entry per language the page was given, carrying the two keys it
    /// draws and no others — see [`LanguageEdit`]. The rest of a descriptor is
    /// an installer's and is never sent, so a save from this page cannot take a
    /// language off the machine.
    pub languages: Vec<LanguageEdit>,

    /// And what the Cleanup is to do after an archiving, as values for that
    /// reason again: two switches and two durations, and a save says where each
    /// of them is to stand.
    pub cleanup: CleanupEdit,

    /// And how much Verkstead is to run at once, as values again: what is sent is
    /// what the file holds afterwards, and an empty field is the default asked for
    /// back.
    pub at_once: AtOnceEdit,

    /// And how a conflicted pull request is resolved where its Repo says
    /// nothing, as a value for the same reason: there are two answers and a save
    /// says which of them this is to be.
    pub conflict_resolution: ConflictResolution,

    /// And whether Done shares the record to the pull request, as a value for
    /// that reason too — a switch has two answers and a save says which of them
    /// this is to be.
    pub share_on_done: bool,

    /// The Sandbox Configuration binds the settings own, as values again: what
    /// is sent is what `config.yaml` holds afterwards, so a row taken off the
    /// page is a row taken out of the file. In the grammar `--sandbox-bind`
    /// uses, which is `/abs/path` for a bind every sandbox gets.
    ///
    /// Strings rather than a shape of their own, because a string is what the
    /// file holds — and one grammar for both of the places a bind is said is
    /// one thing to learn rather than two.
    ///
    /// The installation's own are not here and cannot be sent. They are the
    /// unit's word rather than this page's, and a save leaves them exactly
    /// where they are — see [`PathSource`].
    pub sandbox_binds: Vec<String>,

    /// And how much memory one session of this device may take before the
    /// kernel ends it, as the field was left — a value for the reason the
    /// binds above are one.
    ///
    /// A string because that is what a form holds, and an empty one is *nothing
    /// configured* rather than a ceiling of nothing: clearing the field is how
    /// the human asks for the device's own default back. A figure that is not a
    /// size never arrives — the page refuses one rather than sending it, the way
    /// it refuses a limit below one — and a save carrying one anyway configures
    /// nothing, which is that default again.
    ///
    /// **Sent by every section, as every value here is**, and empty from a page
    /// that drew no field: a Mac and a Windows box bound what a session reaches
    /// and not what it takes, so there is no ceiling there to draw and the key a
    /// save clears is one that reached no session on that machine anyway.
    pub session_memory_ceiling: String,

    /// And what is to become of the ignore rules, which is an action rather
    /// than a value — the one other field here that is.
    ///
    /// The token's half is an action because it is write-only. This one is
    /// because it is the only setting a save can be *refused* over: a pattern
    /// that will not compile is turned down, and a section that rode the rules
    /// along as values would have a language's switch refused over a
    /// pattern somebody hand-edited into the file weeks ago. So a save that is
    /// not about the rules says nothing about them, and the ones on disk are
    /// left exactly where they are.
    pub ignored_comments: IgnoredCommentsEdit,

    /// And what is to become of the declared MCP servers, which is an action for
    /// the reason the rules above it are one: they are the other thing here a
    /// save can be refused over, and a section that rode them along as values
    /// could have its own save turned down by a name somebody hand-edited into
    /// the file weeks ago.
    ///
    /// The whole list where it is sent, in the order it is to be read back in:
    /// a row taken off the page is a declaration taken out of the file, and a
    /// row whose URL was rewritten is that declaration with the new one.
    pub mcp_servers: McpServersEdit,

    /// And what is to become of the text every session is given, which is an
    /// action for a reason of its own: the text is one record for the whole
    /// cluster, the newest write winning (ADR-0028), so a section that rode it
    /// along as a value would write back whatever the page last read — over a
    /// newer text saved on another device since. So only the Instructions'
    /// own form speaks for it, and every other section sends `Keep`.
    ///
    /// Nothing about it can be turned down. It is a paragraph of somebody's
    /// prose for an agent to read: there is no grammar to get wrong, nothing to
    /// compile and nobody to ask about it, so a save carrying it cannot fail
    /// the way one carrying a rule can.
    pub instructions: InstructionsEdit,
}

/// What is to become of the Instructions on a save — see
/// [`SettingsEdit::instructions`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum InstructionsEdit {
    /// Leave the text alone. What every section but the Instructions' own
    /// sends.
    Keep,

    /// Make this the text, exactly as it was typed — an empty one being the
    /// text cleared, which is still a text rather than a removal. Nothing is
    /// written where it is what the record already says.
    Set { text: String },
}

/// One language as the human has just left it: the two keys of its entry the
/// settings page writes, and nothing else.
///
/// The size is a string because it is sccache's own word for one, and an empty
/// one is *no size configured* rather than a size of nothing — which is what
/// clearing the field means and what puts the default back.
///
/// **Sent for every language, whether the page drew a field for it or not.**
/// It draws one only where something reads a size, and a save built out of the
/// fields alone would write the file with every other language's size gone —
/// see [`LanguageView::size`], which is where this comes back from.
///
/// Whether compiling is cached is not here. It is the server's own
/// circumstance rather than anything a page can decide, so it travels one way
/// only — see [`LanguageView::compiling`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct LanguageEdit {
    /// Which language this is about, by the name `config.yaml` keys it by — a
    /// name the server has never heard of is an entry written into that file
    /// under it, which is how an installer's own language is saved.
    pub name: String,

    pub enabled: bool,
    pub size: String,
}

/// What is to become of the configured token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum TokenEdit {
    /// Leave whatever is there alone. What a save of the author fields alone
    /// sends, and what an empty write-only field means: a page that read a
    /// blank box as *clear this* would take a token away every time somebody
    /// corrected their email address.
    Keep,

    /// Save this one in place of whatever is there.
    Set { token: String },

    /// Take the configured one away.
    Clear,
}

/// What became of a save.
///
/// One refusal to name, and it is the ignore rules' — see [`RuleRefused`].
/// There is nothing about a name, an address or a token this server declines to
/// write down, and a file it could not write at all is the other failure —
/// which is a status code rather than a named outcome, because it is something
/// to try again rather than something to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SettingsSaved {
    /// How the settings stand now, read back off the files rather than echoed
    /// from what came in — the files are the source of truth, and a hand-edit
    /// made a moment ago is part of what the page should be showing.
    pub settings: SettingsView,

    /// What GitHub made of the token that was just saved, or `null` where the
    /// save was not about a token.
    pub verified: Option<Verified>,

    /// The rules that would not be written down, or empty where the save
    /// landed — which is every save that did not send any.
    ///
    /// A refusal here is the whole request refused: not one rule dropped and
    /// the rest kept, and not the author written while the rules were turned
    /// down. Neither file is touched, so `settings` above is how things stood
    /// before the save as much as after it, and the page has one thing to do
    /// with it — draw the errors at the rows and leave what the human typed
    /// where it is.
    pub refused: Vec<RuleRefused>,

    /// And the declarations that would not be written down, or empty where the
    /// save landed — which is every save that did not send any.
    ///
    /// Its own list rather than the one above, because the two name different
    /// things: a rule is refused by where it stood among the rules, and a
    /// declaration by where it stood among the declarations. A save turned down
    /// over either is the whole request refused and neither file touched, so
    /// what this says and what `refused` says are both drawn over what the human
    /// still has in front of them.
    pub refused_servers: Vec<ServerRefused>,

    /// And the store sizes that would not be written down, or empty where the
    /// save landed. A refusal here is the whole request refused, like the two
    /// lists above: neither file is touched.
    ///
    /// Only a size that was *changed* is refused. One a hand-edit wrote into
    /// `config.yaml` that is not a size goes back as it was on a save about
    /// something else, so a tick is never turned down over a field the human
    /// did not touch — see `LanguageView::size_unread`, which is how the page
    /// says that one.
    pub refused_sizes: Vec<SizeRefused>,

    /// And what came of speaking to each declaration that *was* written down,
    /// in the order they were declared — empty on every save that said nothing
    /// about them, and on one that was turned down, nothing having been written
    /// to speak to.
    ///
    /// By name rather than by position, unlike the two lists above: this is
    /// only ever about declarations that landed, so each of them has a name
    /// that is a name and no two share one — see [`McpServer`], where the name
    /// is the identity.
    pub tried: Vec<ServerTried>,
}

/// What came of trying one declared server as it was saved.
///
/// The token's [`Verified`] said about a server, and for the reason that is
/// carried back with a save rather than fetched afterwards: the moment a URL is
/// typed is the moment a wrong one is worth saying something about, and the
/// human is looking at the page then.
///
/// **It is saved either way.** The outcome is told rather than enforced — a
/// server that cannot be reached today is still declared, because it may be
/// reachable tomorrow or only from inside a session's network. And it is tried
/// here and nowhere else: an unreachable server never holds a launch, which is
/// ADR-0021's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ServerTried {
    /// The declaration this is about, by the name it was saved under.
    pub server: String,

    /// And what came of it.
    pub outcome: Tried,
}

/// Whether a declaration answered, and what it called itself or why it did not.
///
/// **Nothing the server sent back is quoted in a refusal.** What it is spoken
/// to with are the header values, which are secrets — see [`McpHeader`] — and a
/// service that echoed one into an error message would otherwise put it on the
/// page. So a refusal is Verkstead's own words about which of the three ways it
/// went wrong, and the one thing carried over from the server itself is the
/// name it gives for itself, which is what `initialize` is asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Tried {
    /// It answered `initialize`, which is the whole of what being reachable
    /// means here.
    Reached {
        /// The name it gives for itself, where it gives one — `serverInfo.name`
        /// in what it answered. `null` on a server that named itself nothing,
        /// which is one that is reachable and says so in fewer words.
        named: Option<String>,
    },

    /// Or it did not, in words to put on the row: it did not answer, it
    /// answered with a status that means the headers were not accepted, or what
    /// answered was not an MCP server.
    Refused { why: String },
}

/// One class of comment nobody wants an agent addressing.
///
/// Two patterns, either of which may be empty for *no constraint on that part*
/// — strings rather than optionals, and empty for nothing, the way the author's
/// two halves are: the row on the page holds a box either way, and clearing one
/// is how the constraint is taken off.
///
/// Regular expressions in the regex crate's syntax, matched anywhere in their
/// text rather than against the whole of it, and case-sensitive unless the
/// pattern opens with `(?i)`. The author's is matched against the login of
/// whoever wrote the comment and the body's against the markdown as it was
/// written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct IgnoreRule {
    pub author: String,
    pub body: String,
}

/// What is to become of the ignore rules on a save.
///
/// An action rather than a value, for the reason [`TokenEdit`] is one and not
/// the same reason: nothing about a rule is secret, but the rules are the one
/// thing a save can be refused over, and a section that is not about them
/// should not be able to have its own save turned down by a pattern it never
/// showed anybody.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum IgnoredCommentsEdit {
    /// Leave whatever is written down alone. What every section but the rules'
    /// own sends, and what makes those saves ones that cannot be refused.
    Keep,

    /// Write these in place of whatever is there — the whole list, in the order
    /// it is to be read back in, so a row taken off the page is a rule taken
    /// out of the file. An empty list is the human having removed the last one.
    Set { rules: Vec<IgnoreRule> },
}

/// One MCP server declared for this installation, as the page is told about it:
/// a name, the URL it is reached at, and the names of the headers it is spoken
/// to with.
///
/// **The names of the headers, and no part of a value.** Every header value is
/// a secret and goes the way the GitHub token goes — written where a secret is
/// written and never returned. What the page has to draw is which headers a
/// server has, so that one can be kept, rewritten or taken away; what it does
/// with a value is send a new one. So this is not the shape a save sends, unlike
/// [`IgnoreRule`], which is the same both ways: see [`McpServerEdit`].
///
/// **The name is the identity the agent and the chips see** — lowercase
/// letters, digits and hyphens, unique among the live declarations, and never
/// changed. It is what a Conversation's chip refers to and what the agent sees
/// in front of the server's tool names, so a renamed declaration would be one
/// every chip pointing at it had lost. **The record is the uuid**: a name
/// removed and declared again is a new record under a new one.
///
/// **HTTP only.** There is no command, no arguments and no transport to choose:
/// a stdio server is a child process an agent starts inside its own sandbox, and
/// it was turned down in the grilling this was settled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct McpServer {
    /// The uuid of the declaration's record, which a save sends back to say
    /// which record a row is (ADR-0028).
    pub id: String,
    pub name: String,
    pub url: String,

    /// The headers it is spoken to with, in the order they are sent. Empty is a
    /// server that wants none.
    pub headers: Vec<McpHeader>,
}

/// One header of a declaration, as the page is told about it: its name, and
/// whether there is a value kept to send in it.
///
/// **Whether, and nothing more.** That is exactly what the token's own view
/// gives — see [`TokenSaved`] — and it is what the page has to know to draw the
/// box: a header with a value kept says so and offers to replace or clear it, a
/// header declared and never given one says that instead. Neither says what the
/// value is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct McpHeader {
    pub name: String,

    /// Whether anything is kept to send in it. False is a header the
    /// declaration names with nothing behind it — which is a header nothing is
    /// sent in, rather than one sent empty.
    pub set: bool,
}

/// And one as a save sends it: the same two halves, and an action per header
/// rather than a value.
///
/// Its own shape because a value never comes back. What the page was shown is
/// the header names — see [`McpServer`] — so what it can say about a value is
/// what is to *become* of it, which is the token's three actions said once per
/// header.
///
/// The whole list of headers, in the order they are to be read back in: a header
/// taken off the row is one the declaration no longer names, and one added is a
/// name with a value to set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct McpServerEdit {
    /// The uuid of the record the row was drawn from, or `null` for a row
    /// added on the page — a new declaration, under a uuid the server mints.
    /// A row drawn from a record keeps that record's name, whatever it sends.
    pub id: Option<String>,
    pub name: String,
    pub url: String,
    pub headers: Vec<McpHeaderEdit>,
}

/// One header on a declaration a save is sending: its name, and what is to
/// become of the value sent in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct McpHeaderEdit {
    pub name: String,
    pub value: HeaderEdit,
}

/// What is to become of one header's value.
///
/// [`TokenEdit`]'s three actions, once per header and for the same reason: the
/// value is write-only, so a blank box is the human not touching it rather than
/// the human emptying it. Correcting a URL leaves every key where it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum HeaderEdit {
    /// Leave whatever is kept for this header alone. What an untouched value box
    /// sends, and what every header of a server somebody only renamed a URL on
    /// sends.
    Keep,

    /// Send this in it from now on.
    Set { value: String },

    /// And take away what is kept, leaving the header declared with nothing to
    /// send in it — which is how a key is withdrawn without the header being
    /// taken off the declaration.
    Clear,
}

/// What is to become of the declared MCP servers on a save.
///
/// An action for the reason [`IgnoredCommentsEdit`] is one: they are the other
/// thing on this page a save can be refused over, so a section that is not about
/// them says nothing about them and cannot be turned down by one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum McpServersEdit {
    /// Leave whatever is declared alone. What every section but the servers'
    /// own sends.
    Keep,

    /// Write these: every row the page holds, in the order it draws them —
    /// each drawn from a record an edit of it, each added a new declaration —
    /// and a deletion stamp on each record of `removed`, by uuid, which is
    /// every row taken off the page.
    ///
    /// **Removed by uuid rather than by being left out**, because the page is
    /// not the only writer: a declaration merged from another device after the
    /// page was read is one it never drew, and leaving it out says nothing
    /// about it.
    Set {
        servers: Vec<McpServerEdit>,
        #[serde(default)]
        removed: Vec<String>,
    },
}

/// One declaration a save was turned down over, by where it stood in what was
/// sent.
///
/// By position rather than by name, for the reason [`RuleRefused`] is by
/// position: the row it names is the row the human is looking at, and one of the
/// two things that can be wrong with a name is that it is the same as another's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ServerRefused {
    /// Where it stood among the declarations that were sent, counting from zero.
    pub server: u32,

    /// Which of its two boxes the error is drawn at. Never absent, unlike a
    /// rule's: every way a declaration goes wrong is a way one of its two halves
    /// does, so there is always a box to say it at.
    pub field: ServerField,

    /// Why, in words to put on the row.
    pub why: String,
}

/// One store size a save was turned down over.
///
/// By the language's name rather than by position: there is one size per
/// language and one field per size, so the name is the field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct SizeRefused {
    /// The language whose size it is, as `config.yaml` keys it.
    pub language: String,

    /// Why, as a clause following the word that was sent — see
    /// `crate::languages::bytes` on the server.
    pub why: String,
}

/// Which of a declaration's two halves something is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ServerField {
    /// The name a Conversation refers to the server by.
    Name,

    /// And the URL it is reached at.
    Url,
}

/// One rule a save was turned down over, by where it stood in what was sent.
///
/// By position rather than by content, because the row it names is the row the
/// human is looking at: what they typed is still in front of them, and a
/// refusal that described the rule instead would leave the page matching it up
/// against its own boxes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RuleRefused {
    /// Where it stood among the rules that were sent, counting from zero.
    pub rule: u32,

    /// Which of the two patterns is at fault, or `null` where the rule itself
    /// is — a rule giving neither field is refused as a whole, and there is no
    /// box to draw that at.
    pub field: Option<RuleField>,

    /// Why, in words to put on the row. The regex engine's own for a pattern it
    /// would not take, on one line: what draws this is a small box under a text
    /// field, and the engine's message is a diagram across three or four.
    pub why: String,
}

/// Which of a rule's two patterns something is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum RuleField {
    /// The one matched against who wrote the comment.
    Author,

    /// And the one matched against what it says.
    Body,
}
/// Who a token authenticates as, or why nobody could be asked.
///
/// The failure is an answer here rather than a failed save. A token is pasted
/// once, out of a page on GitHub that will not show it again, and a network
/// that was briefly down is no reason to make the human go back for another
/// one: the token is written down, and this says what happened when it was
/// tried.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Verified {
    /// GitHub says the token is this account's.
    Account {
        login: String,

        /// The scopes Verkstead needs that GitHub says this token has not been
        /// given — empty on one that can do everything asked of it.
        ///
        /// `gist` is the whole of the list, and it is a list because the answer
        /// is *what to go and tick*: publishing a share writes a secret gist,
        /// which is Verkstead's own write to GitHub rather than a session's, and
        /// a token issued for reading repositories does not carry it. The
        /// scopes a *session* needs are not checked here — a session
        /// authenticates as this token too, but what it does with it is the
        /// repository's review process rather than anything this server asks
        /// for.
        ///
        /// Empty as well where GitHub said nothing about scopes at all, which is
        /// what a fine-grained token comes back as: it has permissions rather
        /// than scopes, and reporting the absence of a header as a missing scope
        /// would be sending the human to re-issue a token that works.
        missing: Vec<String>,
    },

    /// GitHub would not say, in `gh`'s own words or Verkstead's about `gh`.
    Refused { why: String },
}

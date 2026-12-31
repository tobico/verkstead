//! The Verkstead server: the agents' HTTP API and the human's web UI, over one
//! SQLite store and out of one binary.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use sqlx::SqlitePool;
use verkstead_store::{Settlements, Waits};

/// The same two presses made from the answer sheet, which put a file on an
/// Answer to a Question Set rather than on the Brief.
mod answer_files;

/// And what is picked at those same menus to add to the work, recorded on the
/// Set until its Submit (ADR-0028).
mod answer_additions;

/// An Activity's component, started on a Conversation and run to its Outcome
/// over the same host every driver launches through (ADR-0030, *Activity*).
pub mod activities;

/// What a Keeper does to its Annex's box, said once for every way of having
/// one, and the WSL distro that is the first of them (ADR-0024).
pub mod annex;

/// Whether Smart App Control is on, on a Windows machine that has it — which is
/// whether a session can run the binaries it builds there.
///
/// Public for the reason the sandbox is: what a session can and cannot do
/// inside its own worktree is the product's own promise rather than an
/// implementation detail of an endpoint.
pub mod app_control;

/// The files the human put on a Conversation for its sessions to read: where
/// the bytes are kept, and what a file is called once they are there.
///
/// Public for the reason [`handoffs`] is — a Conversation's directory is part
/// of the surface its sessions run on rather than an implementation detail of
/// an endpoint.
pub mod attachments;
mod browsing;

/// The shared Rust build cache every sandbox is given: where it is, and whether
/// there is an sccache to compile through.
///
/// Public for the reason [`sandbox`] is — what a session builds into is part of
/// the surface it runs on rather than an implementation detail of an endpoint,
/// and standing a router up that runs sessions means saying where it is.
/// How long a Conversation's boundary lasts on the platform whose boundary is
/// an identity: the entries written at its first session, taken away with its
/// Worktree, and swept for at startup.
///
/// Public for the reason the sandbox is: how long what a session may reach
/// lasts is part of the product's own promise rather than an implementation
/// detail of an endpoint, and what proves a boundary has really been taken back
/// is a suite standing where the close and the sweep do — see
/// `crates/server/tests/suite/sandbox_windows.rs`.
pub mod boundaries;
pub mod build_cache;
mod capture;
mod carrying;
mod checklist;
mod checks;
mod cleanup;
mod commenting;
mod comments;
mod commits;
mod continuing;

mod conversations;
/// What a roadmap's stage line declares: the stages it stands on, and the
/// platform it wants.
mod declarations;
mod deferrals;
/// What this Verkstead is: the device id and the self-signed certificate made
/// at its first start and read back at every one after (ADR-0020).
///
/// Public for the reason [`key`] is — what a device *is* is the product's own
/// boundary rather than an implementation detail of an endpoint, and what
/// proves an identity survives a restart is a suite standing where a start
/// does.
pub mod device;
/// The uncommitted changes the server reads for a Question Set's Diff.
mod diffs;
/// How a device is found by one nobody has typed an address into: what this one
/// says about itself on the LAN, over mDNS (ADR-0020, *Discovery*).
///
/// Public for the reason [`device`] above is: what a machine says about itself
/// to whoever is on the wire is the product's own boundary, and a suite that
/// browses for it is standing where another Verkstead stands.
pub mod discovery;
/// How much each language's store holds on disk, measured in the background.
mod disk_use;
/// Whether this process has a display to draw on — a window station somebody is
/// looking at, or a Linux session that names one.
///
/// Not the **Screen** — `crate::screen`, the terminal grid a session's Capture is
/// held as. That is the word this crate and CONTEXT.md's glossary already spend
/// on the other sense, so this one is a display.
///
/// Public for the reason [`platform`] is — whether there is anybody at this
/// machine to draw for is a fact about the machine rather than an endpoint's
/// business. It is asked once as a server starts, for the two things that turn
/// on it: [`StartedBy::escalation`], which is installed only where the answer
/// is yes, and [`StartedBy::hands_over_the_link`].
pub mod display;
mod done;
mod drivers;
/// The one implementation of [`remote::Elevate`]: the platform's own password
/// dialog, put in front of the one command Verkstead ever asks for a privilege
/// for.
///
/// Public for the reason [`display`] is — how this desktop is asked for a
/// privilege is the product's own answer rather than an endpoint's, and the
/// three arms are spawned commands with no toolkit behind them, so the asking
/// lives with the server rather than with the app that has the screen.
pub mod elevate;
/// What a session says about itself in an escape on its own terminal — the
/// state it is in, and the name its harness gave it.
mod escapes;
/// The sweep that keeps each language's store under its size.
///
/// Public for [`units`]'s reason: the proofs that fill a store with each tool
/// for real sweep it too, and install again out of what is left.
pub mod eviction;
mod exchanges;
/// The Worktrees Code reads: the roots its tree stands on, and one folder of
/// one of them at a time.
mod files;
mod fixes;
/// What a follow-up session is started on, and read back from where it stands.
mod follow_ups;
mod followers;
/// The Forge as an Activity reaches it, over [`forges::Forge`].
pub mod forge;
mod forges;
/// The ports of members' terminals held on this device's own `localhost`, from
/// the first time the terminal's tab is opened here until the server stops or
/// the terminal ends.
mod forwarding;
/// Grilling a Conversation again, where the session that was grilling it died.
mod grillings;
mod guides;
/// Where a Conversation's handoff document is written, and how it reaches the
/// Timeline.
///
/// Public for the reason the sandbox is: the directory is part of the surface a
/// session runs on — every sandbox binds one — so standing a router up that runs
/// sessions means saying where they live.
pub mod handoffs;
/// Every harness a session can be run on, reached through one trait
/// (ADR-0030, *Agent*).
pub mod harness;
/// What this Verkstead was installed as, which says whether its row on
/// **Devices** can be offered an Update (ADR-0027).
mod install;
mod investigations;
mod joins;
/// The Workbench Key: the secret the human's browser holds and a session cannot
/// read, and the gate that answers 401 to everything which has not shown it.
///
/// Public for the reason [`sandbox`] is — what stands between a session and the
/// workbench is the product's boundary rather than an implementation detail of
/// an endpoint, and standing the served router up means saying which key it is
/// keyed with.
pub mod key;
/// What a session is given of the language it builds in, said as data: the
/// descriptors Verkstead ships, embedded in the binary in the grammar an
/// installer writes (ADR-0021).
///
/// Public for the reason [`build_cache`] is: what a session's environment holds
/// is the product's own promise rather than an implementation detail, and the
/// suite that proves it stands outside this crate.
pub mod languages;
mod lending;
mod limits;
/// A Profile's login, run by Verkstead in the Profile's own sandbox and drawn in
/// a modal any device can open.
mod logins;
/// Which of a member's Repos is this repository: origin URL first, then name
/// where neither has one (ADR-0020, *Repos across devices*).
///
/// Public for the reason [`device`] is — which repository a path belongs to is
/// the product's own boundary rather than an implementation detail of an
/// endpoint, and what settles it is a reading a suite makes standing where the
/// device that is about to sync or transfer stands.
pub mod matching;
/// Trying a declared MCP server as it is saved, which is the one place one is
/// ever spoken to from here — see ADR-0021, where an unreachable server never
/// holds a launch.
mod mcp;
/// The session the kernel ended for passing its **Memory Ceiling**, and the
/// carry-on that answers one rather than a stop (ADR-0032).
mod memory_kills;
/// Leaving a Memo for the sessions after this one, from a building session
/// alone (ADR-0023).
mod memos;
/// Watching a pull request go on merging after the work on it is Done — see
/// [`checks`] for the watcher that covers a wrap-up, which this takes over from.
mod merges;
/// One sidebar for the cluster: every member's Conversations held in memory and
/// merged with this device's own by Rank (ADR-0020, *The opened device relays*).
mod merging;
/// What a device holds of an Agent Profile not bound on it: a copy of the
/// account, fetched before each launch from a device it is bound on, and the
/// memory store synced with that same device (ADR-0020, *Shared Profiles*;
/// ADR-0028).
///
/// Public for the reason [`matching`] is: what a session that runs from a copy
/// is given of an account is the product's own boundary rather than an
/// implementation detail of a launch, and what proves it is a suite standing
/// where the device about to launch stands — see
/// [`mirroring::account::fetched`].
pub mod mirroring;
/// The models an account can run, asked of its harness — see
/// [`verkstead_render::ModelsListed`].
mod models;
/// Telling the open viewer pages that the pending world moved (ADR-0009).
///
/// Public for the one thing a Nudge is announced about from outside the
/// workbench's own routes: a join arriving on the peer listener, which is a
/// different listener in the same process — so the handle the pages listen
/// through is made once and given to both, and a suite standing the two up is
/// what has to be able to make one.
pub mod nudge;
/// Telling a session idling on a stored ask that its Answers are there to fetch.
mod nudging;
/// Whether this Verkstead can do anything yet: the objective a fresh one is
/// short of, and the mode it enters at startup where it is.
///
/// Public for the reason the sandbox is — what says a machine is ready is the
/// product's own answer rather than an endpoint's, and what proves each arm of
/// it is a server stood up over a stated machine, which is a test standing
/// where a start does.
pub mod onboarding;
/// An OpenCode login, which on the 2.x line is `credential` rows in the store
/// rather than a file — see [`opencode::holds_a_login`] and [`opencode::lent`].
mod opencode;
mod own_sets;
/// What a Repo nothing has grilled arrives with in its pickers when there is no
/// last start to copy: one account per harness order and a model per role.
mod pairing_defaults;
/// The passwd database, asked about the user this server runs as: the login
/// shell a **Terminal** comes up in, and the home a browse opens on.
mod passwd;
/// Every Sandbox Configuration bind as the settings page reads them: which of
/// the two places said each one, and whether the server can see it.
mod paths;
/// The listener devices talk to each other over: TLS on a port of its own,
/// presenting this device's certificate and asking every caller for one
/// without insisting on it (ADR-0020).
///
/// Public for the reason [`device`] is — what a device is reached *on* is the
/// product's own surface rather than an implementation detail of an endpoint,
/// and a suite that proves a handshake completes has to be able to stand one
/// up and dial it.
pub mod peer;
/// The bytes of a picture a diff names, fetched by its blob id (ADR-0026).
mod pictures;
/// The named pipe the server listens on beside its socket, which is what a
/// sandboxed Windows session asks Verkstead through — the one way in when that
/// platform's boundary was an AppContainer, and a transport that has stayed
/// because no firewall has to agree with it.
///
/// Public for the reason [`sandbox`] is: what a session reaches Verkstead
/// through is the product's answer rather than an endpoint's, and what proves a
/// pipe is a pipe is a request really made over one.
///
/// Windows' own. The other platforms have a loopback nothing refuses them, so
/// there is no pipe here and no Unix-socket twin beside it either.
#[cfg(windows)]
pub mod pipe;
/// The look that starts a roadmap stage which waited for a place the whole
/// server has, made as one comes free.
mod places;
/// Moving a task of the backlog to the platform its line declares, before its
/// session starts (ADR-0029).
mod placing;
/// Where a directory of Verkstead's own goes when nobody has said: the
/// platform's own place for the Data Directory, and the environment values it
/// is resolved out of.
///
/// Public for the reason [`sandbox`] is — where Verkstead keeps what it makes is
/// the product's business rather than an endpoint's, and the default is one rule
/// for every binary that parses a [`Config`] rather than the server's alone.
pub mod platform;
/// Plugins: a directory with a `plugin.yaml` at its root, and the reading of
/// one (ADR-0030). Public for `verkstead plugin check`, which reads a manifest
/// with no server running.
pub mod plugins;
pub mod preflight;
/// Suggesting a Preview for trying the work by hand, from a building session
/// alone (ADR-0024).
mod previews;
mod processes;
mod profiles;
/// Putting a share where a link reaches it, which is Verkstead's own write to
/// GitHub.
mod publishing;
/// A session asking the Repo's Forge to open a pull request, which is how
/// every session opens one (ADR-0030, *Forge*).
mod pull_requests;
/// Telling the phones what happened while nobody was watching — and, in a
/// cluster, telling the members so that one phone hears from all of them.
pub mod push;
/// Where the human just dropped one row of the merged sidebar: the **Rank**
/// minted here and written to the device that owns the row.
mod ranking;
/// The store an OpenCode session keeps of itself, followed while it runs.
mod records;
/// A call for one of this device's members, put to that member over the Peer
/// Listener and answered back to the browser untouched.
mod relaying;
/// Which release of a harness is on this machine: asked of the harness at a
/// press, put on every session's record, and the 1.x opencode refused.
mod releases;
/// Whether this machine can be reached from a phone: what its Tailscale is
/// doing, and whether the tailnet name is in front of the workbench.
pub mod remote;
/// Following a Conversation's branch to the name a session renamed it to,
/// rather than repairing a checkout that has not come adrift after all.
mod renames;
pub mod replicating;
mod reply;
mod reporting;
mod repos;
/// Speaking to a session that has gone idle without asking anything.
mod rescues;
/// A path as the filesystem has it, which is the one a Repo and an Agent
/// Profile are recorded under.
mod resolved;
/// Getting a finished Conversation's merge conflict resolved, at the human's
/// press.
mod resolving;
mod responding;
mod responses;
/// Starting to drive a Conversation again, from wherever it now stands.
mod resume;
mod review;
mod runner;
/// What a session can reach: the bwrap surface built around one Conversation's
/// worktree.
///
/// Public because it is the product's boundary rather than an implementation
/// detail of the endpoints — and because what proves a boundary is a probe run
/// inside it, which is a test standing where the orchestrator does.
pub mod sandbox;
mod screen;
mod sessions;
mod sets;
/// What Verkstead was told about the human's credentials and identity: the
/// settings files under the Data Directory.
///
/// Public for the reason the sandbox is — what a session authenticates and
/// commits as is the product's business rather than an endpoint's, and standing
/// a router up that runs sessions means saying where both are read from.
pub mod settings;
mod settling;
mod sharing;
/// A Claude session's account signing out, and the stop whose Notice offers the
/// login (ADR-0022).
mod signouts;
/// What a session is grilled by: the skills Verkstead ships and installs into
/// every sandbox.
///
/// Public for the reason the sandbox is — they are part of the surface a session
/// runs on rather than an implementation detail of an endpoint, and standing a
/// router up that runs sessions means saying where they are installed.
pub mod skills;
/// The chain of pull requests a Fix Merge Issues was pointed into the middle
/// of: walked on GitHub at Start, recorded, and said on the Timeline.
mod stacks;
mod stages;
/// The check that says when a Conversation has Stalled: in a driven state,
/// with nothing driving it and nothing asking the human about it.
mod stalls;
/// GitHub's stand-in, and the Forge that reaches it: what every suite here
/// stands up where GitHub goes.
///
/// Public for the reason [`plugins::component::Redirect`] is: the suites that
/// need it are integration tests in another crate, and standing a router up is
/// choosing which GitHub it asks.
pub mod stand_in;
/// The stand-in programs the tests run in place of the machine's own.
#[cfg(test)]
mod stand_ins;
/// The human steering a Conversation: the press that stops the drive and opens
/// the form, and the submit that moves the work where they said.
mod steering;
mod stopping;
/// The human stopping a Conversation on purpose: Stop, which waits for the step
/// it is on, and Force stop, which does not.
mod stops;
/// The Antigravity CLI's index of its conversations, read from outside the
/// program writing it to find which conversation a session is having.
mod summaries;
/// What a **Review** Conversation is to take up: the **Target** field read at the
/// press, and the Brief read for the pull request URL or bare `#number` that
/// fills that field while it is empty.
mod targets;
mod tasks;
/// The pseudo-terminal a session runs on — Verkstead's own, rather than one
/// `script` made inside the sandbox.
///
/// Public for the reason the sandbox is: what a session runs on is part of the
/// surface it runs on rather than an implementation detail of an endpoint, and
/// what proves a terminal is a terminal is a process running on one saying so.
pub mod terminal;
/// The terminals a Conversation holds of its own: a human's shell inside its
/// Sandbox, in the Screen's own machinery pointed at a shell.
///
/// Public for the reason the sandbox is: which shell a human gets at their own
/// machine is the product's answer rather than an endpoint's, and what proves
/// one is a shell really running inside a Sandbox — a test standing where the
/// orchestrator does, asking the machine the same question it asks.
pub mod terminals;
mod transcript;
/// Moving a Conversation onto another device of the cluster: the press, the
/// wait for the turn to end, and the move itself.
mod transfers;
/// What Verkstead says to a running session: the keystrokes the rescue and the
/// nudge both go in as.
mod typing;
mod ui;
/// The units a store is swept by, found the way its descriptor says.
///
/// Public for the reason [`languages`] is: that a unit is a whole package is
/// the product's promise about a store, and the proofs that fill one with each
/// tool for real stand outside this crate.
pub mod units;
/// Running a program without putting a window on the human's screen, which is
/// Windows' question and nobody else's.
///
/// Public for the reason [`platform`] is — what starting a program does to the
/// human's screen is a fact about the machine rather than an endpoint's
/// business. Every spawn in this crate says it, because a server started as the
/// desktop app's sidecar has no console for a child to inherit.
pub mod unseen;
mod updates;
/// This device's own Update: the press, the line the desktop app acts on, and
/// the progress it reports back (ADR-0027).
pub mod updating;
mod viewer;
mod waiting;
/// Following the disk: the watcher a Code pane's attachment runs over the
/// Worktrees it is drawn on, and the `files` Nudge it announces them moving as.
mod watchers;
mod worktrees;
mod wrapping;

/// How this server runs a Conversation's agents. Public for the reason the
/// sandbox is: what a session is launched as is the product's business rather
/// than an endpoint's, and standing a router up is choosing it.
pub use sessions::Agents;

/// How fast the backlog is worked, which is part of the same choice — see
/// [`Agents::at_pace`].
pub use runner::Pace;

/// Why something a device put to one of its members was never answered, naming
/// the machine that did not take it — see [`relaying::Refusal`].
///
/// Re-exported because [`matching`] answers with one: a reading across a link
/// has to be able to say *that machine did not take it* rather than *nothing
/// over there matched*, and telling the two apart is what the caller acts on.
pub use relaying::Refusal;

/// Persistence lives in its own crate so the viewer's endpoints can reach it
/// without depending on the binary that links them. It is re-exported here
/// because, from the API's side of things, it is still the server's store.
pub use verkstead_store as store;
pub use verkstead_store::open_database;

/// What a site the server can serve is, for the tests that stand one up in place
/// of the built viewer — see [`router_with_viewer`].
pub use rust_embed::Embed;

/// How large a submitted Question Set may be. Generous, because the CLI
/// attaches the whole uncommitted Diff to every Set.
const MAX_SET_BYTES: usize = 32 * 1024 * 1024;

/// What the agents' API hangs off, before the id of the Conversation asking.
///
/// Every Set is asked from a Conversation and lands on its Timeline, so the
/// whole of the agent contract is under here: a session is handed this and its
/// own id as `VERKSTEAD_SERVER` — see [`sandbox::Reachable`] — and the bundled
/// CLI then names the Conversation in every request it makes without knowing it
/// is doing so.
///
/// The same word the viewer routes a Conversation on, because it is the same
/// Conversation: `/conversations/7` in a browser is the workbench open on the
/// one whose sessions ask here.
pub(crate) const ASKING_FROM: &str = "/conversations";

/// The longest a client may ask to have a wait held open. There is no expiry
/// on the waiting itself — the client owns retry (ADR-0001), so it picks the
/// hold length and the server only bounds it.
const MAX_HOLD: Duration = Duration::from_secs(60);

/// How many settlements a held wait can fall behind before it gives up
/// following along and goes back to the store instead. One notification per
/// Set settled, for a single human settling them: this is generous.
const SETTLEMENT_BACKLOG: usize = 64;

/// What the handlers share: the store, word of what has just moved — so held
/// waits need not poll for a Set arriving and open pages hear about everything
/// else — which Sets a wait is being held on, which sessions are running, which
/// of them a pick has armed a watcher on, what is driving each Conversation,
/// whether a newer Verkstead has been released than this one, and which
/// directories any of it may touch.
#[derive(Clone)]
pub(crate) struct AppState {
    pool: SqlitePool,
    nudges: nudge::Nudges,
    settlements: Settlements,
    waits: Waits,
    sessions: sessions::Sessions,

    /// And the terminals each Conversation is holding of its own — see
    /// [`terminals`]. A register beside the sessions rather than a bend in it:
    /// a Conversation has one session and may have any number of terminals, and
    /// what runs on one is the human rather than an agent.
    terminals: terminals::Terminals,

    /// And the logins being run for Profiles — see [`logins`]. One per Profile,
    /// which is why it is a register shared by every clone of this.
    logins: logins::Logins,

    /// And the ports of members' terminals this device holds on its own
    /// `localhost`, which is the other end of a terminal's ports: read off the
    /// member as it moves and held here until the server stops or the terminal
    /// ends — see [`forwarding`].
    forwards: forwarding::Forwards,

    /// And which Conversations have a Code pane attached, with the watcher the
    /// first attachment on each started — see [`watchers`]. A register beside
    /// the terminals' for the terminals' reason: a Conversation may be drawn in
    /// any number of panes, and what the watcher turns on is whether it is
    /// drawn in any.
    watchers: watchers::Watchers,

    /// The watcher each Conversation's latest pick armed — see [`followers`].
    /// Beside the sessions rather than inside them, because a watcher is a task
    /// of Verkstead's own and a session is an agent's process.
    followers: followers::Followers,

    /// And what is driving each of them, which is the other half of the same
    /// question: a session is one agent running, and a driver is the task that
    /// keeps starting them — see [`drivers`].
    drivers: drivers::Drivers,

    /// And which of them are stages held before their finish, waiting for the
    /// chain below them to settle — see [`joins`]. Beside the drivers rather
    /// than inside them, because a held stage is being driven: the run holding
    /// it is the driver, and this is what it is holding it for.
    joins: joins::Joins,

    /// And the open Sets of Verkstead's own being waited on, each holding a
    /// driver registration while it is — see [`own_sets::Holds`].
    own_holds: own_sets::Holds,

    /// And what each running session is to be ended on the Done signal for,
    /// where something is waiting on one — see [`done`].
    signals: done::Signals,

    updates: updates::Updates,

    /// And the Sandbox Configuration the installation was started with, which is
    /// here for the settings page rather than for a session: a session's binds
    /// are composed where its sandbox is built, and this page draws every bind
    /// there is and says which of the two places said each one — see [`paths`].
    binds: sandbox::SandboxConfig,

    /// How Verkstead itself asks the Forge about a pull request — GitHub, the
    /// one Forge there is yet, authenticating as the configured token. See
    /// [`forges`].
    github: Arc<dyn forges::Forge>,

    /// And the Forges registered on it in-process, ahead of every built-in —
    /// none on a served one. See [`forge::Registered`].
    forge: forge::Registered,

    /// And which Conversations have a **Wrap-up** Activity running, with the
    /// stops the host's watchers have given each up with — see [`wrapping`].
    wrap_ups: wrapping::WrapUps,

    /// And how it asks this machine whether a phone can reach the workbench —
    /// the host's `tailscale`, in front of the port this server is listening
    /// on. A handle rather than a reading: what it answers is read at the moment
    /// the Remote access pane asks, so a `tailscale up` run in a terminal shows
    /// on the next load rather than on the next restart — see [`remote`].
    remote: remote::Tailscale,

    /// What this Verkstead is, as the Devices section of that same pane reads
    /// it — see [`device::Devices`]. A handle for the reason the one above it
    /// is: the id and the certificate are off the disk and do not move, and
    /// the machine around them is read at the moment the pane asks.
    ///
    /// `None` is a router stood up without a Data Directory to have invented
    /// an identity in, which is every router but the served one — the section
    /// is refused there rather than answered about a device that does not
    /// exist, the way **Reset key** is refused where there is no key.
    devices: Option<device::Devices>,

    /// And the list each of those members last answered, which is what the
    /// sidebar is merged out of — see [`merging`].
    ///
    /// Held rather than fetched per load, and in memory rather than in the
    /// store: every row in it is a Conversation of somebody else's, and what
    /// keeps it fresh is that member's own Nudges. Empty on every router with no
    /// identity, there being no member to hold a list of.
    merged: merging::MemberLists,

    /// And what holds two drops onto that list apart, which is the transaction
    /// a mint off a held merge no longer has — see [`ranking`].
    minting: ranking::Minting,

    /// What this device is called by every record written through this state:
    /// the Device Id, which is the suffix on every Rank a start mints — see
    /// [`store::rank_the_conversations`] and [`device::Devices::id`].
    ///
    /// The id off the handle above where there is one, and [`STATED_DEVICE`]
    /// where there is not: a router stood up without a Data Directory invented
    /// no identity, and a rank still has to say whose it is. Which is a test's
    /// router rather than a served one — a serve has both, and the rank a
    /// Conversation is started with there is this machine's.
    device: String,

    /// The Workbench Key the gate in front of this router stands on, where it
    /// stands on one — see [`key`].
    ///
    /// Held for the one press that changes it, which is **Reset key** on the
    /// Remote access pane: the gate reads this handle on every request, so
    /// re-issuing through it logs every device holding the old secret out at
    /// once. `None` is a router with no gate over it, where there is no key to
    /// re-issue and nothing a re-issue would mean.
    key: Option<key::WorkbenchKey>,

    /// Whether this Verkstead can do anything yet, and the machine that is
    /// probed to say so — see [`onboarding`].
    ///
    /// A handle rather than a reading, like the two above it, and with one
    /// thing in it that is neither: the mode, which is settled once at startup
    /// and held for the length of the run. Everything else it answers is
    /// probed at the moment the wizard asks.
    onboarding: onboarding::Onboarding,

    /// The two files the human tells Verkstead their credentials and their
    /// identity in. A handle rather than what is in them: the files are read at
    /// the moment they are wanted, so the settings page and the next session to
    /// spawn see the same thing — see [`settings`].
    settings: settings::Settings,

    /// What loading the installed Plugins on this device came to — see
    /// [`plugins::installed`]. The list is the cluster's record; each device's
    /// reading of its own copies is held here.
    plugins: plugins::installed::Installed,

    /// What each language's store held when it was last measured — see
    /// [`disk_use`].
    disk_use: disk_use::DiskUse,

    /// And when each language's stores were last swept under their size — see
    /// [`eviction`].
    sweeps: eviction::Sweeps,

    /// Where Verkstead keeps what it makes — the worktrees, for now. Not one of
    /// the directories the human points Verkstead at: this is the one Verkstead
    /// was given for its own things.
    data_dir: PathBuf,

    /// Held across the window between a checkout being made and the record
    /// naming it.
    ///
    /// A start makes its directories and *then* writes the rows that name them,
    /// which is the right way round — a row naming a directory that was never
    /// made is the worse of the two half-states, and it is the order every start
    /// here is written in. But it leaves a moment in which a live checkout is on
    /// disk and nothing in the store says so, and the sweep of orphaned
    /// worktrees decides what to delete by exactly that reading. So the two are
    /// serialised on this: every make-then-record window takes it, and
    /// [`worktrees::sweep`] holds it across reading the keep-set and acting on
    /// what it read.
    ///
    /// Nothing is inside it. What it protects is a window rather than a value,
    /// and the value that window is about is the store.
    ///
    /// **The window is the making, and nothing before it.** A start asks git
    /// plenty before it makes anything — a fetch per repository above all,
    /// which has no deadline to answer within — and a lock held around the
    /// asking as well would let one unreachable remote hold every close in the
    /// workbench behind it, a close being the one thing that must never be
    /// held. So each of these takes it as late as it can. The three that plan
    /// inside a blocking half take it in there, past the fetches, and hand the
    /// guard back out to the record; a steer plans before it takes anything,
    /// so it holds it from its own [`steering::make`] onwards.
    ///
    /// A rebuild does not take it. What that remakes is a directory the record
    /// already names, so the keep-set holds it whenever the sweep looks.
    checkouts: Arc<tokio::sync::Mutex<()>>,

    /// And held across one unattended reading of a roadmap, from what it has
    /// ready to the last stage of it started.
    ///
    /// Two things bring that reading about — a wrap-up settling and a look for a
    /// free place — and they arrive on their own clocks, so the same roadmap can
    /// be read twice at once. Each reading is a reading of the record, and a
    /// stage is not in the record until it has started: two that overlapped
    /// would find the same stage ready and start it twice, on one branch, in two
    /// Conversations. So they take this and hold it to the end, and the second
    /// reads what the first wrote.
    ///
    /// **The readings alone.** A press takes nothing — it is over the limit by
    /// design and refused by the branch where it would collide — and neither
    /// does anything else here: what this serialises is Verkstead starting work
    /// nobody asked for. See [`continuing::reading`].
    starting: Arc<tokio::sync::Mutex<()>>,
}

/// What a router stood up without a Data Directory calls itself where a record
/// it writes has to name a device.
///
/// Every router but the served one — see [`AppState::device`]. Shaped like the
/// ids [`device`] invents, because what reads one is a comparison and a string
/// of some other shape would be a device no rank could be told apart from.
const STATED_DEVICE: &str = "00000000000000000000000000000000";

/// The port Verkstead is served on when nobody has said otherwise, and so the
/// port `tailscale serve` is put in front of — see the Remote access pane in
/// [`remote`].
///
/// Written once and read twice: it is the `--listen` default below, and what a
/// router stood up without a listening socket reads a serve against.
const WORKBENCH_PORT: u16 = 8422;

/// The one name the database is ever kept under, inside the Data Directory.
/// Fixed rather than configurable: the directory is what an operator points
/// Verkstead at, and a file inside it is Verkstead's own business.
const DATABASE_NAME: &str = "verkstead.db";

/// How several directories are separated when one environment variable holds
/// more than one: however the platform writes `PATH`. A `:` on Unix; a `;` on
/// Windows, where a `:` is a drive letter's own punctuation and splitting on
/// it would cut `C:\src` into a drive that is not a path and a path that is
/// not absolute.
///
/// clap applies a delimiter to the flag as well as to the variable, so this is
/// what `--sandbox-bind` is parsed with too: wrong on Windows, it refuses
/// every startup that names a real directory.
#[cfg(windows)]
const PATH_LIST_SEPARATOR: char = ';';

/// See the Windows one above.
#[cfg(not(windows))]
const PATH_LIST_SEPARATOR: char = ':';

/// How the server is pointed at its data directory and its socket. There is no
/// app-level auth: the tailnet is the perimeter, so the defaults keep the
/// server on the loopback interface until told otherwise.
#[derive(Debug, Clone, clap::Parser)]
#[command(name = "verkstead serve", version, about = "Verkstead server")]
pub struct Config {
    /// Where Verkstead keeps everything it makes: the database, at
    /// `verkstead.db` inside it, the Conversations' worktrees, the installed
    /// Skills, the handoff directories and the settings files. Created if it
    /// does not exist.
    ///
    /// This is the Data Directory, and not one to point at a directory the
    /// human works in: a Repo and an Agent Profile are what the human points
    /// Verkstead at, and this is Verkstead's own.
    ///
    /// Unsaid, it is the platform's own place for it — `~/.local/share/verkstead`
    /// on Linux, `~/Library/Application Support/Verkstead` on macOS,
    /// `%APPDATA%\Verkstead` on Windows — so that a Verkstead started from an
    /// icon and one started from a shell keep their work in the same place. A
    /// developer running out of a checkout says `--data-dir .` for what that
    /// used to be by default.
    ///
    /// What is held here is what was *said*, which is why it is an option and
    /// not a resolved path: a machine with nowhere to resolve to is refused at
    /// startup, where a refusal has somewhere to be worded — see
    /// [`platform::data_dir`].
    #[arg(long, env = "VERKSTEAD_DATA_DIR", value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// Address and port to bind. Bind a tailnet address to reach the server
    /// from other devices.
    #[arg(
        long,
        env = "VERKSTEAD_LISTEN",
        default_value_t = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), WORKBENCH_PORT),
    )]
    pub listen: SocketAddr,

    /// Address and port the peer listener binds — the second listener, which is
    /// the one other devices dial (ADR-0020).
    ///
    /// Every interface by default, where the workbench's is the loopback: the
    /// device calling this one may be on the LAN or on the tailnet, and neither
    /// of those is the loopback. What stands in front of it is not a secret on
    /// the address but the handshake — a caller reaches nothing here without
    /// presenting a certificate this device's cluster holds, the one identity
    /// endpoint aside.
    ///
    /// Two Verksteads on one machine want a port each, the way they want a
    /// `--listen` each: an address somebody else is already on refuses the
    /// start rather than coming up with half a server.
    #[arg(
        long,
        env = "VERKSTEAD_PEER_LISTEN",
        default_value_t = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), peer::PEER_PORT),
    )]
    pub peer_listen: SocketAddr,

    /// Address and port the Annex Forward binds — the listener a Keeper puts a
    /// third device through to its Annex's peer listener on, forwarding raw
    /// TCP and never terminating the TLS inside it (ADR-0024).
    ///
    /// Every interface by default, for the peer listener's reason: the device
    /// reaching an Annex through here may be on the LAN or on the tailnet. A
    /// connection is closed as soon as it is accepted until an Annex is linked,
    /// so a device that keeps none forwards nothing. A second Verkstead on this
    /// machine wants a port of its own here too.
    #[arg(
        long,
        env = "VERKSTEAD_ANNEX_FORWARD_LISTEN",
        default_value_t = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), peer::ANNEX_FORWARD_PORT),
    )]
    pub annex_forward_listen: SocketAddr,

    /// An extra read-write bind every sandbox gets. Repeat the flag, or separate
    /// several in the environment variable the way the platform writes `PATH`.
    ///
    /// This is the Sandbox Configuration: the package registries and the caches
    /// a session needs beyond its own worktree that Verkstead does not provide
    /// itself. Each names a directory of somebody else's and is a hole in the
    /// boundary a sandbox is, which is why a bind that is not there refuses
    /// startup rather than being skipped: a flag is the installation's own word,
    /// and nobody is watching when it is wrong.
    ///
    /// Not a requirement either, and not the only place they are said. The
    /// workbench settings take the same grammar, a session gets the union of
    /// the two, and the settings' own are the ones that are never fatal — see
    /// [`sandbox::SandboxConfig`].
    ///
    /// A Rust build cache is not one of them: the server provides that one — see
    /// `--build-cache-dir` — and the switch that turns it off is in the
    /// workbench settings.
    #[arg(
        long = "sandbox-bind",
        env = "VERKSTEAD_SANDBOX_BINDS",
        value_delimiter = PATH_LIST_SEPARATOR,
        value_name = "DIR"
    )]
    pub sandbox_binds: Vec<String>,

    /// Where the shared Rust build cache goes: one directory every sandboxed
    /// session downloads its crates and compiles its dependencies into, so a
    /// dependency is built once for the machine rather than once per
    /// Conversation.
    ///
    /// Defaults to `$XDG_CACHE_HOME/verkstead`, or `~/.cache/verkstead` where
    /// that is unset. Made where it is not there, which is the one directory
    /// outside the Data Directory Verkstead creates — the path is Verkstead's
    /// own choice unless this says otherwise, and a feature that is on by
    /// default cannot ask for a `mkdir` first.
    ///
    /// Unlike a Sandbox Configuration bind this is not a hole somebody typed
    /// into the boundary: it is the server's own directory, holding nothing but
    /// build output, which is why it is opened for a human who never asked and
    /// the only control over it — in the workbench settings, beside the size it
    /// may grow to — is the one that closes it.
    #[arg(long, env = "VERKSTEAD_BUILD_CACHE_DIR", value_name = "DIR")]
    pub build_cache_dir: Option<PathBuf>,

    /// How much memory one session of this device may take before the kernel
    /// ends it: this machine's **Memory Ceiling**, 8 GB where nothing says
    /// otherwise (ADR-0032).
    ///
    /// A number of bytes, or a figure with `k`, `M`, `G` or `T` after it — `8G`,
    /// `8 GB`, `8192M`. Each Linux session is launched into a cgroup of its own
    /// with this written on it, so a session that passes it is killed alone and
    /// the server, every other session and the machine carry on. Linux only:
    /// a Mac's seatbelt and a Windows local account bound what a session reaches
    /// and not what it takes, and nothing of this reaches either.
    ///
    /// This is the *default* rather than the figure. The packaged NixOS module
    /// passes 8 GB here and the flake a Keeper generates for its Annex may pass
    /// a figure suited to that box's RAM; `session_memory_ceiling` in
    /// `config.yaml` is what a human sets over it from the workbench, read at
    /// every session spawn so a change applies to the next session without a
    /// restart.
    ///
    /// A figure that is not a size refuses startup rather than falling back,
    /// which is where this parts company with the settings key: a flag is the
    /// installer's word, said once, and a server that quietly bounded every
    /// session at 8 GB over a typo in a unit is one that nothing says so on.
    #[arg(
        long,
        env = "VERKSTEAD_SESSION_MEMORY_CEILING",
        value_name = "SIZE",
        value_parser = sandbox::ceiling::typed,
    )]
    pub session_memory_ceiling: Option<u64>,

    /// Don't ask GitHub whether a newer Verkstead has been released, and so
    /// never show the Update Notice. The check is one unauthenticated request
    /// a day and installs nothing, but anything that reaches the internet at
    /// all has to be able to be told not to.
    #[arg(
        long,
        env = "VERKSTEAD_NO_UPDATE_CHECK",
        action = clap::ArgAction::SetTrue,
        // Anything that is not a falsey word counts as set. This one is thrown
        // from a service unit or a shell as often as from the command line, and
        // `=1` is how a switch is thrown there; clap's own parser for a flag
        // would refuse it for not being the word `true`.
        value_parser = clap::builder::FalseyValueParser::new(),
    )]
    pub no_update_check: bool,

    /// Don't say what this device is on the LAN, and so be found only by a
    /// machine somebody has typed this one's address into (ADR-0020).
    ///
    /// What advertising puts on the wire is this machine's hostname, the word
    /// for its operating system and its device id, and the LAN it goes out on
    /// may not be the human's alone — so it is a switch for the reason the
    /// update check above is one. On by default all the same, for the reason
    /// `openFirewall` is on by default in the NixOS module: a discovery nothing
    /// can hear is a feature that silently does not work, with nothing on
    /// either machine saying why.
    ///
    /// It is the advertising half: what this turns off is what other devices
    /// hear of this one.
    #[arg(
        long,
        env = "VERKSTEAD_NO_ADVERTISING",
        action = clap::ArgAction::SetTrue,
        // Anything that is not a falsey word counts as set, for the reason the
        // update check's own parser is this one: `=1` is how a switch is thrown
        // in a service unit, and clap's own parser for a flag would refuse it
        // for not being the word `true`.
        value_parser = clap::builder::FalseyValueParser::new(),
    )]
    pub no_advertising: bool,
}

impl Config {
    /// Where the update check asks about releases, or `None` where it has been
    /// turned off — the one thing [`Config::no_update_check`] decides, named so
    /// that what it decided can be asked about rather than inferred.
    pub fn releases(&self) -> Option<&'static str> {
        (!self.no_update_check).then_some(updates::LATEST_RELEASE)
    }

    /// Whether this device says what it is on the LAN — the one thing
    /// [`Config::no_advertising`] decides, named so that what it decided can be
    /// asked about rather than inferred, which is what [`Config::releases`]
    /// above is for.
    pub fn advertises(&self) -> bool {
        !self.no_advertising
    }

    /// And whether it does once `told` — what its `config.yaml` says — has had
    /// its word: never for an Annex, whatever the switch says.
    ///
    /// A kept device's address is its Keeper's (ADR-0024, *The Keeper forwards
    /// for its Annex*), so an advertisement of its own would be a row on
    /// another machine's Discovered list that dials the one place it cannot be
    /// reached. Only the advertising half: what it hears of others is the
    /// browse's, and that is untouched.
    pub fn advertises_over(&self, told: &settings::Config) -> bool {
        self.advertises() && told.kept_by().is_none()
    }

    /// The Data Directory this configuration comes to, made where it is not
    /// there yet.
    ///
    /// What the flag holds is what was *said*, which may be nothing at all: a
    /// machine with nowhere to resolve one to is refused here, where a refusal
    /// still has somewhere to be worded — see [`platform::data_dir`].
    ///
    /// Resolving it is what a caller that is not the server itself comes for.
    /// The desktop app has to reach the Workbench Key before it has started
    /// serving, and both halves arriving at one directory is what makes it the
    /// same key rather than two.
    pub fn data_directory(&self) -> Result<PathBuf> {
        let data_dir = platform::data_dir(self.data_dir.as_deref())?;

        std::fs::create_dir_all(&data_dir)
            .with_context(|| format!("creating data directory {}", data_dir.display()))?;

        Ok(data_dir)
    }

    /// The Workbench Key this configuration's Data Directory holds: whatever is
    /// in there, or a new one written where a first start finds nothing.
    ///
    /// **The one call a start makes**, and it is [`run`]'s: the login link on
    /// the startup line is built from the key, so it is read or written before
    /// anything else that start does. The desktop app holds the same secret by
    /// reading the same file out of the Data Directory it started the sidecar
    /// against rather than through this, so what a key re-issued here changes is
    /// what both of them hand out — see [`key::WorkbenchKey`], and
    /// `desktop/src/key.ts`.
    pub fn workbench_key(&self) -> Result<key::WorkbenchKey> {
        let data_dir = self.data_directory()?;

        key::WorkbenchKey::issued(&data_dir)
            .with_context(|| format!("keeping the workbench key in {}", data_dir.display()))
    }
}

/// The SQLite file, which is [`DATABASE_NAME`] inside the Data Directory and is
/// never anywhere else: one directory is what an operator says, and everything
/// in it is Verkstead's to name.
///
/// Taking the directory rather than the [`Config`], because the directory is
/// what was resolved and the configuration only holds what was said.
pub fn database(data_dir: &Path) -> PathBuf {
    data_dir.join(DATABASE_NAME)
}

/// Everything the server answers in a serialised format: the agents' contract
/// under `/api/v1/`, and the viewer's own namespace under `/api/ui/`.
///
/// Both live under `/api/`, which is also the one prefix the viewer's fallback
/// refuses to answer with the document — see [`viewer`].
///
/// Keeping nothing: it is given no Data Directory, so it has nowhere to put a
/// worktree. That is what everything with no checkout to make wants — see
/// [`router_keeping`] for the other one.
pub fn router(pool: SqlitePool) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// The same, keeping what it makes in `data_dir`.
///
/// It runs no sessions: starting a grilling makes the branch and the worktree
/// and records that it did, and there is nothing here to launch inside them.
/// See [`router_running_sessions`] for the one that does.
pub fn router_keeping(pool: SqlitePool, data_dir: PathBuf) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// The same, over what the *installation* configured — the Sandbox Configuration
/// binds its flags named — and reaching GitHub through `forge`.
///
/// What the settings endpoints are stood up over where the question is about
/// paths: the page draws both sources at once and says which of the two said
/// each entry, so a test of that labelling needs a router that was configured by
/// an installation as well as by a file — see [`paths`].
pub fn router_installed(
    pool: SqlitePool,
    binds: sandbox::SandboxConfig,
    data_dir: PathBuf,
    forge: stand_in::Forge,
) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::none(),
        Some(forge),
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// And the same again, running its sessions under `agents` and reaching GitHub
/// through `forge` — which is what the served router does, and what a test asking
/// whether a session's output reaches the Timeline has to stand up for itself.
///
/// The Forge is a parameter for the reason the agent inside `agents` is one: what
/// a finish step leaves behind is a pull request on GitHub, and asking the real
/// one would be a test that needed a network and an account.
pub fn router_running_sessions(
    pool: SqlitePool,
    data_dir: PathBuf,
    agents: Agents,
    forge: stand_in::Forge,
) -> Router {
    // Taken off the agents rather than asked for again: the binds a session gets
    // and the binds the settings page draws as the installation's are the one
    // set, and two ways of saying it would be two things to keep in step.
    let binds = agents.binds().clone();

    routed(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        Some(forge),
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// And the same again, handing back beside it the seam that starts an
/// Activity on one of its Conversations — what the suite drives a fixture
/// component through, for an Activity no Process of this build's names: see
/// [`activities::Hosting`].
pub fn router_hosting_activities(
    pool: SqlitePool,
    data_dir: PathBuf,
    agents: Agents,
    forge: stand_in::Forge,
) -> (Router, activities::Hosting) {
    // Taken off the agents for the reason [`router_running_sessions`] does.
    let binds = agents.binds().clone();
    let gate = key::Gate::open();
    let github = forge_of(Some(forge), &pool, &data_dir);

    let state = standing(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        github,
        tailnet(),
        &gate,
        onboarding::Machine::here(),
        None,
        no_device(),
        nudge::Nudges::new(),
    );

    (
        serving(state.clone(), &gate),
        activities::Hosting::over(state),
    )
}

/// And the same answering for `devices` too, which is what a desktop install
/// serves: the Devices section beside running sessions, for the suite asking
/// what this device's Update's confirm card names — the sessions running here
/// (ADR-0027, *A device updates itself*).
pub fn router_running_sessions_answering_devices(
    pool: SqlitePool,
    data_dir: PathBuf,
    agents: Agents,
    forge: stand_in::Forge,
    devices: device::Devices,
) -> Router {
    // Taken off the agents for the reason [`router_running_sessions`] does.
    let binds = agents.binds().clone();

    routed(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        Some(forge),
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        Some(devices),
    )
}

/// A router keeping its files in `data_dir` and reaching GitHub through `forge`,
/// running no session at all.
///
/// What the settings endpoints are stood up over: saving a GitHub token asks
/// GitHub who it authenticates as, and asking the real one would be a test that
/// needed a network and somebody's account — so the Forge is a parameter here for
/// the reason it is one on [`router_running_sessions`].
pub fn router_asking_github(pool: SqlitePool, data_dir: PathBuf, forge: stand_in::Forge) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        Some(forge),
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// The Sandbox Configuration of a router the installation configured none for,
/// which is every one of them but the served router and the test that is about
/// what an installation said.
fn nothing_bound() -> sandbox::SandboxConfig {
    sandbox::SandboxConfig::default()
}

/// A router whose onboarding probes `machine` rather than the one the tests are
/// running on, keeping its settings files in `data_dir`.
///
/// The seam the onboarding suite is stood up over, and a parameter for the
/// reason [`router_reading_tailscale`]'s Tailscale is one: what the wizard
/// answers is a fact about the machine underneath it, and a wizard that has to
/// say something about three platforms, nine distributions and a `bwrap` that
/// will not run cannot be asked about any of them on the one machine the suite
/// happens to be on. See [`onboarding::Machine::stated`].
///
/// The Data Directory because two of the three steps are read from there: the
/// git author is in `config.yaml`, and the Profiles are in the database beside
/// it.
pub fn router_onboarding(
    pool: SqlitePool,
    data_dir: PathBuf,
    machine: onboarding::Machine,
) -> Router {
    router_onboarding_asking_github(pool, data_dir, machine, stand_in::Forge::itself())
}

/// The same, reaching GitHub through `forge`.
///
/// What the wizard's last step is stood up over: its token field is prefilled
/// from the environment, and
/// asking the real one would be a test that answered differently on every box
/// — see [`router_asking_github`], which is a parameter for the same reason.
pub fn router_onboarding_asking_github(
    pool: SqlitePool,
    data_dir: PathBuf,
    machine: onboarding::Machine,
    forge: stand_in::Forge,
) -> Router {
    router_onboarding_elevating(pool, data_dir, machine, forge, None)
}

/// And the same again, raising the wizard's install run through `escalation`.
///
/// What the installer's own suite is stood up over, and a parameter for the
/// reason the machine above is one: what a press does is put a password dialog
/// on somebody's screen and run a package manager behind it, and neither of
/// those is a thing to do to the box a suite happens to be running on. A stub
/// records the command it was handed and answers for the human — see
/// [`remote::Elevate`], which is the same seam the desktop app hands the served
/// router.
///
/// `None` is the arm every other server is: nothing to ask with, so a run
/// installs nothing and every ticked row says why.
pub fn router_onboarding_elevating(
    pool: SqlitePool,
    data_dir: PathBuf,
    machine: onboarding::Machine,
    forge: stand_in::Forge,
    escalation: Option<Arc<dyn remote::Elevate>>,
) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        Some(forge),
        tailnet(),
        key::Gate::open(),
        machine,
        escalation,
        no_device(),
    )
}

/// A router reading this machine's Tailscale through `remote`, over a database
/// with nothing in it.
///
/// What the Remote access pane's own suite is stood up over, and a parameter for
/// the reason the Forge above is one: what it answers is a fact about the machine
/// running the tests, and a pane that has to say four different things about
/// four different machines cannot be asked about any of them on the one machine
/// it happens to be running on. See [`remote::Tailscale::running`].
pub fn router_reading_tailscale(pool: SqlitePool, remote: remote::Tailscale) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        remote,
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// The same, gated on `key` — which is what the half of that suite about the
/// login link stands up.
///
/// Both halves rather than one, because the two are the same fact: the link the
/// pane draws is the served address with the key on it, and **Reset key** is the
/// press that changes what every request is checked against. A router reading a
/// stated machine and holding no key could be asked neither question.
///
/// Requests to it carry the cookie, the way a browser's do — see
/// [`key::WorkbenchKey::cookie`].
pub fn router_reading_tailscale_keyed(
    pool: SqlitePool,
    remote: remote::Tailscale,
    key: key::WorkbenchKey,
) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        remote,
        key::Gate::keyed(key),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// A router answering for `devices`: what this Verkstead is, and the machine it
/// is on.
///
/// What the Devices section of that same pane is stood up over — a third
/// reading beside the serve and the key, and a parameter for the reason the
/// Tailscale above is one. The id and the certificate are made in a directory
/// the test owns, and the hostname, the OS and the addresses are the box the
/// suite happens to be running on unless they are stated — see
/// [`device::reading::Reading::stated`], which is what puts a WSL in front of
/// this on a machine that is not one.
pub fn router_answering_devices(pool: SqlitePool, devices: device::Devices) -> Router {
    router_answering_devices_telling(pool, devices, nudge::Nudges::new())
}

/// The same, asking about newer releases at `releases` the way
/// [`router_checking_updates`] does — which is what tags a Devices row
/// *update available*.
pub fn router_answering_devices_checking_updates(
    pool: SqlitePool,
    devices: device::Devices,
    releases: &str,
) -> Router {
    routed_telling(
        pool,
        updates::watching(Some(releases)),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        Some(devices),
        nudge::Nudges::new(),
    )
}

/// The same, over a Nudge stream the caller made.
///
/// For the suite that stands a whole Verkstead up: a join arrives on the peer
/// listener and the modal it raises is drawn on a page this router serves, so
/// what has to be asked is whether a page listening here hears a join landing
/// there — which it can only do over one handle. See [`routed_telling`], and
/// [`peer::router`], which takes the other half of it.
pub fn router_answering_devices_telling(
    pool: SqlitePool,
    devices: device::Devices,
    nudges: nudge::Nudges,
) -> Router {
    routed_telling(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        Some(devices),
        nudges,
    )
}

/// The same, asking about newer releases at `releases` as well — which is what
/// tells a member pressed on its row of the release it is to come back on.
pub fn router_answering_devices_telling_checking_updates(
    pool: SqlitePool,
    devices: device::Devices,
    nudges: nudge::Nudges,
    releases: &str,
) -> Router {
    routed_telling(
        pool,
        updates::watching(Some(releases)),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        Some(devices),
        nudges,
    )
}

/// And **both** of that device's routers over **one** state, which is what a
/// running server serves: the workbench its own browser asks, and the slice of
/// it a member reaches over the link (see [`Routers`]).
///
/// A constructor of its own because one endpoint in that namespace now answers
/// the two listeners differently and the difference is about the *state*: the
/// sidebar is this device's own Conversations merged with the lists it holds of
/// its members, and what a member gets is this device's own rows alone — see
/// [`merging`], and [`ui::conversations`]. Two routers built separately would be
/// two devices asked the one question, each holding its own memory of the
/// cluster.
///
/// The peer half is handed to [`peer::router`] the way [`router_over_the_link`]'s
/// is, which is what puts the Member Gate in front of it.
///
/// **And `machine` is what the Profiles not bound here are judged on**, which is
/// the one thing a clustered router probes that a lone one never does: a Profile
/// not bound here whose harness is not on this box reads broken in the
/// onboarding probe's own word, so a suite about them has to say what this
/// box has rather than take whatever the runner happens to hold — see
/// [`profiles::broken`]. A served Verkstead passes [`onboarding::Machine::here`],
/// as every other constructor does.
pub fn routers_answering_devices_telling(
    pool: SqlitePool,
    devices: device::Devices,
    nudges: nudge::Nudges,
    machine: onboarding::Machine,
) -> Routers {
    let gate = key::Gate::open();
    let github = forge_of(None, &pool, &nowhere());

    let state = standing(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        github,
        tailnet(),
        &gate,
        machine,
        None,
        Some(devices),
        nudges,
    );

    Routers {
        workbench: serving(state.clone(), &gate),
        over_the_link: peer::workbench::served(state),
    }
}

/// And the same two routers over a device that keeps its settings files in
/// `data_dir`, which is what a suite about the Authors needs: an Author is at
/// home in `config.yaml` and `secrets.yaml`, and a router handed nowhere to keep
/// them has nowhere to save one (ADR-0025).
pub fn routers_keeping_answering_devices_telling(
    pool: SqlitePool,
    data_dir: PathBuf,
    devices: device::Devices,
    nudges: nudge::Nudges,
    machine: onboarding::Machine,
) -> Routers {
    let gate = key::Gate::open();
    let github = forge_of(None, &pool, &data_dir);

    let state = standing(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        github,
        tailnet(),
        &gate,
        machine,
        None,
        Some(devices),
        nudges,
    );

    Routers {
        workbench: serving(state.clone(), &gate),
        over_the_link: peer::workbench::served(state),
    }
}

/// And both of them over a device that **runs sessions**, keeping what it makes
/// in `data_dir` and reaching GitHub through `forge`.
///
/// What a served Verkstead in a cluster is, and what a suite asking whether a
/// session that runs from a copy comes up logged in has to stand up: the Profile
/// records are pulled off the membership behind the state, the account of a
/// Profile not bound here is fetched over the cluster handle as each session
/// starts (see [`mirroring::account`]), and the agent that runs is `agents`'.
/// Every other clustered constructor here runs no session at all, which is every
/// question about a cluster but that one.
///
/// And `machine` is what its Profiles not bound here are judged on, for the
/// reason [`routers_answering_devices_telling`] takes one: a session that runs
/// from a copy is refused where the harness it would run is not on this box, and
/// what a suite stubs the agent with is not what the probe walks a `PATH` for.
pub fn routers_running_sessions_answering_devices(
    pool: SqlitePool,
    data_dir: PathBuf,
    agents: Agents,
    forge: stand_in::Forge,
    devices: device::Devices,
    nudges: nudge::Nudges,
    machine: onboarding::Machine,
) -> Routers {
    // Taken off the agents rather than asked for again, for
    // [`router_running_sessions`]'s reason: the binds a session gets and the
    // binds the settings page draws as the installation's are the one set.
    let binds = agents.binds().clone();
    let gate = key::Gate::open();
    let github = forge_of(Some(forge), &pool, &data_dir);

    let state = standing(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        github,
        tailnet(),
        &gate,
        machine,
        None,
        Some(devices),
        nudges,
    );

    Routers {
        workbench: serving(state.clone(), &gate),
        over_the_link: peer::workbench::served(state),
    }
}

/// The Tailscale of a router that was not stood up to be reached from a phone:
/// the host's own binary, in front of the port the workbench takes when nobody
/// has said otherwise.
///
/// Never asked anything, in practice — nothing but the served router answers the
/// Remote access pane — and honest where it is: what a suite that wants a
/// stated answer stands up is [`router_reading_tailscale`].
fn tailnet() -> remote::Tailscale {
    remote::Tailscale::on_path(WORKBENCH_PORT)
}

/// The served router's own: the host's `tailscale` in front of the port this
/// server bound, taking the operator grant through `escalation` where whatever
/// started the process handed one over.
///
/// One place rather than two, because the two arms are one behaviour: what the
/// pane does about a refused serve is show the line, and an app that can ask for
/// the grant asks for it first — see [`remote::Elevate`].
///
/// And holding the Workbench Key, because the pane draws more than the serve:
/// the address a serve puts in front of the workbench is only half of what a
/// phone needs, and the key on the end of it is the other half — see [`key`].
fn tailnet_over(
    port: u16,
    escalation: Option<Arc<dyn remote::Elevate>>,
    key: key::WorkbenchKey,
) -> remote::Tailscale {
    let tailscale = remote::Tailscale::on_path(port).keyed(key);

    match escalation {
        Some(escalation) => tailscale.escalating(escalation),
        None => tailscale,
    }
}

/// The data directory of a router that has no use for one.
///
/// The empty path, which nothing is created in — and nothing tries: a router
/// stood up for a question about neither a Conversation nor a checkout has no
/// worktree to put anywhere.
fn nowhere() -> PathBuf {
    PathBuf::new()
}

/// And the identity of a router that was never given one.
///
/// A device is invented in a Data Directory and read back out of it at every
/// start, so a router handed [`nowhere`] to keep anything in has none to draw —
/// and the Devices section is refused there rather than answered about a
/// device that was never made, the way **Reset key** is refused on a router
/// standing behind no gate.
///
/// What a suite asking about that section stands up is
/// [`router_answering_devices`].
fn no_device() -> Option<device::Devices> {
    None
}

/// The same, with the update check running against `releases` — where to ask
/// about the latest release, which is GitHub in the running server and a server
/// the test stood up itself under test. `None` is the check turned off: nothing
/// is started, and no request is ever made.
///
/// Where GitHub lives is a parameter rather than a flag on [`Config`]: the
/// address is a fact about this project, not a choice anyone running the server
/// has to make.
pub fn router_checking_updates(pool: SqlitePool, releases: Option<&str>) -> Router {
    routed(
        pool,
        updates::watching(releases),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet(),
        key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// Eleven, because the state a router holds is what a router is built out of:
/// each of these is one thing the served router was given and every other one
/// stands in for. A struct of them would be this list with a name on it.
///
/// The stream the open pages listen on is this router's own, which is right for
/// every router but the served one: nothing else in a suite is announcing to it
/// from another listener. Where the peer listener beside this one has to reach
/// the same pages — a join arriving raises a modal — the handle is made outside
/// and both are given it, which is [`routed_telling`].
#[allow(clippy::too_many_arguments)]
fn routed(
    pool: SqlitePool,
    updates: updates::Updates,
    binds: sandbox::SandboxConfig,
    data_dir: PathBuf,
    sessions: sessions::Sessions,
    github: Option<stand_in::Forge>,
    remote: remote::Tailscale,
    gate: key::Gate,
    machine: onboarding::Machine,
    escalation: Option<Arc<dyn remote::Elevate>>,
    devices: Option<device::Devices>,
) -> Router {
    routed_telling(
        pool,
        updates,
        binds,
        data_dir,
        sessions,
        github,
        remote,
        gate,
        machine,
        escalation,
        devices,
        nudge::Nudges::new(),
    )
}

/// The same, over a Nudge stream somebody else made.
///
/// **One handle rather than one per listener**, which is the whole of why this
/// parameter exists: a join lands on the peer listener and the modal it raises
/// is drawn on a page this router served, so the two have to be announcing on
/// the same channel. See [`nudge`], and [`peer::router`], which takes the other
/// half of it.
#[allow(clippy::too_many_arguments)]
fn routed_telling(
    pool: SqlitePool,
    updates: updates::Updates,
    binds: sandbox::SandboxConfig,
    data_dir: PathBuf,
    sessions: sessions::Sessions,
    github: Option<stand_in::Forge>,
    remote: remote::Tailscale,
    gate: key::Gate,
    machine: onboarding::Machine,
    escalation: Option<Arc<dyn remote::Elevate>>,
    devices: Option<device::Devices>,
    nudges: nudge::Nudges,
) -> Router {
    let github = forge_of(github, &pool, &data_dir);

    serving(
        standing(
            pool, updates, binds, data_dir, sessions, github, remote, &gate, machine, escalation,
            devices, nudges,
        ),
        &gate,
    )
}

/// The Forge a router holds: GitHub's own component, reaching GitHub where it
/// says, with its tokens read out of this router's own Data Directory.
///
/// `standing_in` is a stand-in a suite put where GitHub goes, which is the one
/// thing a router under test is stood up differently with — see
/// [`stand_in::Forge`]. `None` on every running Verkstead.
fn forge_of(
    standing_in: Option<stand_in::Forge>,
    pool: &SqlitePool,
    data_dir: &Path,
) -> Arc<dyn forges::Forge> {
    let settings = settings::Settings::in_data_dir(data_dir);

    match standing_in {
        Some(standing_in) => standing_in.forge(settings, pool),
        None => forges::plugged::github(settings, pool),
    }
}

/// The state every router here is built over, and the sweeps a start makes
/// before it answers anything.
///
/// **Made once and shared, which is what a second listener costs.** A relayed
/// call has to land on the state this device's own browser lands on — the same
/// held waits, the same terminals, the same watchers — so the workbench's
/// router and the slice of it the Peer Listener answers are two routers over
/// one of these rather than two of these. See [`serving`] and
/// [`peer::workbench::served`], which are the two of them, and [`Routers`],
/// which is a start taking both.
///
/// `gate` is read rather than held: what the state wants of it is the key
/// behind it, for the one press that re-issues one — see [`key::Gate::held`] —
/// and what stands it in front of a namespace is [`serving`].
#[allow(clippy::too_many_arguments)]
fn standing(
    pool: SqlitePool,
    updates: updates::Updates,
    binds: sandbox::SandboxConfig,
    data_dir: PathBuf,
    sessions: sessions::Sessions,
    github: Arc<dyn forges::Forge>,
    remote: remote::Tailscale,
    gate: &key::Gate,
    machine: onboarding::Machine,
    escalation: Option<Arc<dyn remote::Elevate>>,
    devices: Option<device::Devices>,
    nudges: nudge::Nudges,
) -> AppState {
    let state = AppState {
        pool,

        // A handle on the two files rather than what is in them: they are read
        // at the moment they are wanted, so what the settings page saves reaches
        // the next session without a restart — see [`settings`].
        settings: settings::Settings::in_data_dir(&data_dir),
        plugins: plugins::installed::Installed::default(),
        disk_use: disk_use::DiskUse::default(),
        sweeps: eviction::Sweeps::default(),
        nudges,
        settlements: Settlements::new(SETTLEMENT_BACKLOG),
        waits: Waits::new(),
        sessions,
        terminals: terminals::Terminals::new(),
        logins: logins::Logins::default(),

        // And nothing forwarded yet, which is every start: a Forward stands on a
        // tab open in a browser that asks this server — see [`forwarding`].
        forwards: forwarding::Forwards::new(),

        watchers: watchers::Watchers::new(),
        followers: followers::Followers::new(),
        drivers: drivers::Drivers::new(),
        joins: joins::Joins::new(),
        own_holds: own_sets::Holds::new(),
        signals: done::Signals::new(),
        updates,

        // What the installation asked every sandbox to bind, kept whole for
        // the settings page: what a session gets is this composed with whatever
        // the file holds at the moment it spawns — see [`sandbox`].
        binds,

        github,
        forge: forge::Registered::new(),
        wrap_ups: wrapping::WrapUps::new(),

        // And the host's `tailscale`, which is the whole of what the Remote access
        // pane reads — see [`remote`].
        remote,

        // And what this Verkstead is called by everything it writes down, which
        // is the id off that same handle — see [`AppState::device`]. Taken off
        // it rather than passed in beside it, there being one identity and no
        // choice to make about which of the two a record names.
        device: devices.as_ref().map_or_else(
            || STATED_DEVICE.to_owned(),
            |devices| devices.id().to_owned(),
        ),

        // And what this Verkstead is, which the Devices section of that same
        // pane draws — see [`device::Devices`]. `None` on every router that was
        // not stood up over a Data Directory: an identity is invented in one,
        // and a router with nowhere to have invented it has no device to draw.
        devices,

        // And nothing held of any member yet, which is what a start is: the
        // lists arrive as the Nudge streams to them are taken up, and the loop
        // below is what listens for that — see [`merging`].
        merged: merging::MemberLists::none(),

        // And nothing being minted against it, which is what a start is there
        // too: this is a lock rather than a record — see [`ranking::Minting`].
        minting: ranking::Minting::new(),

        // And the key the gate below stands on, so that the one press that
        // re-issues it goes through the very handle every request is checked
        // against — see [`key::Gate::held`].
        key: gate.held(),

        // And the machine the onboarding probes are made against, held with the
        // verdict they settle at startup and with the way this process asks for
        // a privilege — which is what the wizard's install run raises one
        // command through. See [`onboarding`], and [`remote::Elevate`].
        //
        // Pointed at this server's Data Directory here rather than where it was
        // read, that being the one thing about the machine only a router knows:
        // the account a Windows session runs as is named after it, and the
        // sandbox row is whether this machine has one — see
        // [`onboarding::Machine::against`].
        onboarding: onboarding::Onboarding::probing(machine.against(&data_dir), escalation),

        data_dir,
        checkouts: Arc::new(tokio::sync::Mutex::new(())),
        starting: Arc::new(tokio::sync::Mutex::new(())),
    };

    // First of all, the worktrees directory swept of everything no Conversation
    // is working in any more. A close sweeps after itself, so what is on disk
    // unrecorded when a server comes up is what the last one never got to — and
    // nothing else is ever going to look at it. See [`worktrees::at_startup`].
    worktrees::at_startup(&state);

    // And the attachments root swept the same way, for the same reason one step
    // along: the Cleanup's delete is the one thing that takes a Conversation's
    // files, and a delete that could not have the directory deleted the rows
    // anyway. See [`attachments::at_startup`].
    attachments::at_startup(&state);

    // And the boundaries of the Conversations that have stopped, which is the
    // same sweep one platform further out: a close takes a Conversation's
    // entries with its Worktree, and a server that died took nothing at all —
    // so what is written down under the Data Directory and belongs to a
    // Conversation that has finished or closed is a set of entries on the
    // human's own directories that nothing else will ever look at. See
    // [`boundaries::at_startup`].
    boundaries::at_startup(&state);

    // Before anything is served, because it is about what was already happening
    // rather than about anything a request will start: every Conversation the
    // last server was driving is one nothing is driving now, and nobody but this
    // is going to look at any of them — see [`resume::at_startup`].
    //
    // Turned into a signal rather than a handle, because two things below wait
    // for it and a task can be awaited by one — see [`resume::taken_up`].
    let resumed = resume::taken_up(resume::at_startup(&state));

    // And then, once that is done, the check for the Conversations it could not
    // take up: a restart holds no driver registrations at all, so what is still
    // undriven after everything that resumes has resumed is what genuinely has
    // nobody — see [`stalls`].
    stalls::sweeping(&state, resumed.clone());

    // And the look for a stage that is waiting on a place the whole server has,
    // which waits for the same signal and for the mirror image of the reason:
    // the places are counted off those same registrations, so a look in front of
    // the resume would find every one of them free. After that it is woken by a
    // place coming free rather than by a clock — see [`places`].
    places::looking(&state, resumed);

    // And the pull requests of everything that has already finished, which is a
    // sweep of its own at a pace of its own: a base goes on moving under a
    // branch nobody is working on, and a wrap-up's watchers stop at Done. See
    // [`merges`].
    merges::sweeping(&state);

    // And the Conversations the human has archived and finished looking at,
    // which is the one sweep that takes something away rather than writing
    // something down. See [`cleanup`].
    cleanup::sweeping(&state);

    // And how much each language's store holds, measured in the background so
    // that the settings page reading it never waits on a walk of a disk. See
    // [`disk_use`].
    disk_use::measuring(&state);

    // And the sweep that keeps each of those stores under its size, whole
    // packages out oldest first, and only while nothing runs. See
    // [`eviction`].
    eviction::sweeping(&state);

    // And a listener on the one channel a Set is settled through, so that a
    // session idling on a stored ask is told its Answers have landed whether the
    // human answered from the viewer or an agent answered over the API — see
    // [`nudging::listening`]. Here rather than in either of those endpoints,
    // because a nudge sent from one and silently not from the other is a session
    // waiting for a line nobody is going to type.
    nudging::listening(&state);

    // And the task that starts again a run whose session signed out on a login
    // that had already been replaced, once that session has gone — see
    // [`signouts::carrying_on`].
    signouts::carrying_on(&state);

    // And the one that resumes a run here signed out on a Profile it runs from
    // a copy of, when the device that Profile is bound on says a login landed —
    // see [`signouts::hearing`].
    signouts::hearing(&state);

    // And the lists this device holds of its members, which is what the sidebar
    // is merged out of: read once now, and again whenever a member says
    // something its own sidebar would be re-read on (ADR-0020, *The opened
    // device relays*) — see [`merging`]. Here rather than beside the streams
    // themselves, which are held by a task spawned before this state exists:
    // what the two share is the one Nudge channel, and this end of it is the
    // one that needs the state.
    merging::refreshing(&state);

    // And every member's Replicated records pulled and merged into this
    // device's, beside it and on the same channel: read once now, and again
    // whenever a member says its records moved or the membership itself does,
    // so every device holds the cluster's Authors, Agent Profiles, Instructions,
    // MCP servers and Plugins (ADR-0028) — see [`replicating`].
    replicating::pulling(&state);

    // And the Plugins installed here loaded, each through the manifest reader
    // and the wasm component loader, once now and again whenever their records
    // move — see [`plugins::installed`]. One that fails to load is trouble on
    // its row, and nothing else (Set 1762, Q15).
    plugins::installed::loading(&state);

    // And the stages this device holds away from their home, each telling that
    // device where it stands, on the same channel again and on a slow clock for
    // a home that was asleep — see [`reporting`] (ADR-0029).
    reporting::reporting(&state);

    // And what this device forwards, on the same channel again: a member's
    // `ports` Nudge is that Conversation's ports read over the link and held on
    // this device's `localhost` — see [`forwarding`].
    forwarding::holding(&state);

    // And the verdict about the machine itself, which is the one sweep here
    // that decides something rather than tidying something: whether this
    // Verkstead has what it takes to run a session at all, reached once, now,
    // and held for the length of the run — see [`onboarding::at_startup`].
    onboarding::at_startup(&state);

    state
}

/// The workbench listener's own router over that state: the agents' contract,
/// the health check, and the viewer's namespace behind `gate`.
///
/// **This is the listener a session and a browser share**, which is why the
/// gate is in the middle of it rather than over the lot: the two routes a
/// session dials are open, and everything the human's browser asks is behind
/// the key. See [`key`].
fn serving(state: AppState, gate: &key::Gate) -> Router {
    Router::new()
        // The one route that is nobody's Conversation: whether the server is up
        // is not a question about a piece of work.
        .route("/api/v1/health", get(health))
        // And the rest of the agent contract, under the Conversation the session
        // asking is running for — see [`ASKING_FROM`].
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/sets"),
            post(sets::create_set).layer(DefaultBodyLimit::max(MAX_SET_BYTES)),
        )
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/sets/{{id}}/response"),
            post(responses::submit_response).get(responses::wait_for_response),
        )
        // And the session saying its work is finished, which is what ends it.
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/done"),
            post(done::signal),
        )
        // And asking for the work to be moved onto another device, which the
        // mover acts on once the session has ended (ADR-0020, *The agent's call*).
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/transfer"),
            post(transfers::call),
        )
        // And asking the Repo's Forge to open the pull request its work goes
        // on, which is how every session opens one (ADR-0030, *Forge*).
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/pull-requests"),
            post(pull_requests::open),
        )
        // And leaving what it learned for the sessions after it (ADR-0023).
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/memos"),
            post(memos::leave),
        )
        // And taking one back that no longer holds.
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/memos/{{id}}/retire"),
            post(memos::retire),
        )
        // And saying how to try the work by hand (ADR-0024), and taking that
        // back.
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/previews"),
            post(previews::suggest),
        )
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/previews/retire"),
            post(previews::retire),
        )
        // And the Guide's half that is the harness's own, which `verkstead
        // guide` splices into the core it carries.
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/guide"),
            get(guides::section),
        )
        // And saying it is waiting on work of its own, which keeps it at work.
        .route(
            &format!("{ASKING_FROM}/{{conversation}}/api/v1/waiting"),
            post(waiting::declare),
        )
        // The viewer's half. It shares this state rather than holding its own:
        // a submit or a locking from the browser has to reach an agent
        // waiting on the endpoint above, and both halves have to agree about
        // which Sets a wait is being held on.
        //
        // And it is behind the gate, where the two routes above are not: this
        // namespace is the human's browser asking about everybody's work, and a
        // session reaching the loopback must not be able to ask any of it. The
        // first of the gate's two attachments — the other is over the fallback
        // that answers every page of the workbench, which is put on in
        // [`routers_with_ui`]. See [`key`].
        .merge(gate.guarding(ui::routes()))
        // And the same namespace again for each of this device's members,
        // under a prefix of its own: a call the browser makes here and this
        // device puts to the member over the Peer Listener (ADR-0020, *The
        // opened device relays*). Behind the same gate, because it is the
        // human's browser asking — what admits it over *there* is this
        // device's certificate, and a member's own key is no part of it.
        //
        // Here rather than in [`ui::routes`], which is the router that is
        // mounted twice: a member reaching this would be a relay of a relay.
        // See [`relaying`].
        .merge(gate.guarding(relaying::routes()))
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

/// The two routers the one binary serves, over the one state — see
/// [`standing`], which makes it.
///
/// **Two listeners rather than two servers.** The workbench's own is the human's
/// browser and its sessions; the other is what a member reaches over the Peer
/// Listener, which is the viewer's namespace and nothing else (ADR-0020, *The
/// opened device relays*). They are built together because they answer out of
/// one state: a Set answered through a relay has to end a wait this device is
/// genuinely holding, and two states over one database would be two servers
/// disagreeing about their own work.
pub struct Routers {
    /// Everything this device serves its own browser: the agents' contract, the
    /// viewer's namespace behind the Workbench Key, and the workbench's pages
    /// on the fallback.
    pub workbench: Router,

    /// And what a member reaches over the link it already holds: the same
    /// namespace, minus the prefixes this device keeps to itself, with the
    /// Member Gate in front of it instead of the key — handed to
    /// [`peer::router`], which is what puts that gate there. See
    /// [`peer::workbench`].
    pub over_the_link: Router,
}

/// Everything the one binary serves: the API above, plus the viewer built into
/// it on every other path — and the same API again for the Peer Listener, as
/// [`Routers`] says.
///
/// The viewer takes the fallback, so `/api/v1/` and `/api/ui/` keep their exact
/// paths and everything else — the document, the bundles, the app shell's own
/// files — is [`viewer`]'s to answer. None of that is on the other router:
/// `/api/v1/` is a session's and answers the loopback and the named pipe, the
/// health check is nobody's Conversation, and a page is something a browser
/// asks its own device for.
///
/// This is also the only router that checks for updates, because it is the only
/// one with a viewer to draw the Notice in — see [`router_checking_updates`] for
/// what `releases` is.
///
/// And the only one that is keyed, because it is the only one anybody is served
/// by: `key` is the Workbench Key this Data Directory holds, and the gate over
/// the viewer's namespace and over the fallback is what a session reaching the
/// loopback finds instead of the workbench — see [`key`].
///
/// `remote` is the host's `tailscale` in front of the port this router is being
/// served on, which is the one thing here that has to be told where the server
/// is listening: a serve is this workbench's when it proxies to that port — see
/// [`remote`].
///
/// And `escalation` is how this process asks the machine for a privilege it has
/// not got, where whatever started it handed a way over: the operator grant the
/// Remote access pane takes, and the one elevated command the onboarding
/// wizard's install run raises — see [`remote::Elevate`], which both of them go
/// through. `None` is a server started from a shell or a unit file, with nobody
/// at that machine to put a dialog in front of.
///
/// And `devices` is what this Verkstead is — the id and the certificate this
/// Data Directory holds, the machine they are on, and who it is linked to. It
/// is required here where it is optional inside, because this is the router
/// with the settings page on it and the Devices section is one of its sections:
/// a served workbench that could not say what device it was would be the one
/// Verkstead where that section is refused.
///
/// And `nudges` is the stream the pages it serves listen on, made outside
/// because the peer listener beside this router announces on it too: a join
/// arriving there raises a modal on a page served from here — see [`nudge`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn routers_with_ui(
    pool: SqlitePool,
    releases: Option<&str>,
    data_dir: PathBuf,
    agents: Agents,
    forge: Arc<dyn forges::Forge>,
    remote: remote::Tailscale,
    key: key::WorkbenchKey,
    escalation: Option<Arc<dyn remote::Elevate>>,
    devices: device::Devices,
    nudges: nudge::Nudges,
) -> Routers {
    // Off the agents, for the reason [`router_running_sessions`] takes it off
    // them: one configured set, said once.
    let binds = agents.binds().clone();
    let gate = key::Gate::keyed(key);

    let state = standing(
        pool,
        updates::watching(releases),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        forge,
        remote,
        &gate,
        onboarding::Machine::here(),
        escalation,
        Some(devices),
        nudges,
    );

    Routers {
        workbench: serving(state.clone(), &gate)
            .fallback_service(guarded_viewer::<viewer::Built>(&gate)),

        // The same state, and no gate of this kind at all: what admits a caller
        // over there is the handshake, and a member's own Workbench Key is no
        // more use on this device than a stranger's would be.
        over_the_link: peer::workbench::served(state),
    }
}

/// The same, over a site named by the caller, which is how the tests ask what the
/// server does with one without waiting on `pnpm build` to produce it.
pub fn router_with_viewer<V: Embed + 'static>(pool: SqlitePool) -> Router {
    router(pool).fallback(viewer::serve::<V>)
}

/// [`router`], keyed: what the suite that asks about the gate itself stands up.
///
/// A constructor of its own rather than a flag on the others, because the others
/// are what several hundred requests across the suites are built on and every
/// one of them assumes an answer rather than a 401 — see [`key::Gate`].
pub fn router_keyed(pool: SqlitePool, key: key::WorkbenchKey) -> Router {
    routed(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        nowhere(),
        sessions::Sessions::none(),
        None,
        tailnet().keyed(key.clone()),
        key::Gate::keyed(key),
        onboarding::Machine::here(),
        None,
        no_device(),
    )
}

/// [`router`] as a member reaches it over the Peer Listener: the viewer's own
/// namespace, minus the prefixes this device keeps to itself, and nothing else
/// — see [`peer::workbench`].
///
/// A constructor of its own for the reason [`router_keyed`] is one: what the
/// suite about that listener stands up is the far end of a relay hop, and every
/// other constructor here answers the whole of `/api/`. It is handed to
/// [`peer::router`], which is what puts the Member Gate in front of it — a
/// router asked in process is a namespace with no gate at all, which is why the
/// suite dials a real socket instead.
///
/// `data_dir` is what it keeps in, which the relay suite needs a real one of:
/// an attachment put on a Conversation through the hop is a file on the far
/// end's disk, and what that suite asserts is that it landed there.
pub fn router_over_the_link(pool: SqlitePool, data_dir: PathBuf) -> Router {
    let github = forge_of(None, &pool, &data_dir);

    peer::workbench::served(standing(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        github,
        tailnet(),
        &key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
        nudge::Nudges::new(),
    ))
}

/// The same namespace over a Nudge stream the caller made, which is what the
/// suite about a member's *news* stands up at the far end.
///
/// A constructor of its own beside [`router_over_the_link`] for the reason
/// [`router_answering_devices_telling`] is one beside its own plain version:
/// what this device holds to a member is that member's `/api/ui/nudges`, so a
/// suite asking whether news crosses the link needs the handle the far end
/// announces on — and in a running server that handle is the state's, shared by
/// the two routers standing over it (see [`Routers`]).
pub fn router_over_the_link_telling(
    pool: SqlitePool,
    data_dir: PathBuf,
    nudges: nudge::Nudges,
) -> Router {
    let github = forge_of(None, &pool, &data_dir);

    peer::workbench::served(standing(
        pool,
        updates::Updates::nothing_learned(),
        nothing_bound(),
        data_dir,
        sessions::Sessions::none(),
        github,
        tailnet(),
        &key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
        nudges,
    ))
}

/// And the same namespace with Sandboxes behind it, which is what the suite about
/// a relayed *socket* stands up at the far end.
///
/// A constructor of its own beside [`router_over_the_link`] for one reason: a
/// Conversation terminal is a human's shell inside the far Sandbox, so a device
/// whose sessions are nobody's cannot open one, and a socket relayed onto a
/// refusal would be a hop proved against nothing. Everything else is that
/// function's — the Member Gate is [`peer::router`]'s to put on, and `data_dir`
/// is what this end keeps in.
pub fn router_over_the_link_running_sessions(
    pool: SqlitePool,
    data_dir: PathBuf,
    agents: Agents,
) -> Router {
    // Taken off the agents rather than asked for again, for the reason
    // [`router_running_sessions`] takes them off there.
    let binds = agents.binds().clone();

    let github = forge_of(None, &pool, &data_dir);

    peer::workbench::served(standing(
        pool,
        updates::Updates::nothing_learned(),
        binds,
        data_dir,
        sessions::Sessions::under(agents),
        github,
        tailnet(),
        &key::Gate::open(),
        onboarding::Machine::here(),
        None,
        no_device(),
        nudge::Nudges::new(),
    ))
}

/// And the same with a site behind it, which is what the workbench's own pages
/// are asked for through: the gate's second attachment is over the fallback, so
/// a suite asking whether a page is gated needs a router that has one.
pub fn router_keyed_with_viewer<V: Embed + 'static>(
    pool: SqlitePool,
    key: key::WorkbenchKey,
) -> Router {
    let gate = key::Gate::keyed(key.clone());

    router_keyed(pool, key).fallback_service(guarded_viewer::<V>(&gate))
}

/// The viewer's fallback with the gate over it.
///
/// A router of its own rather than a layer on the outer one: the two routes the
/// gate is not over — the health check and a session's own Conversation-scoped
/// API — are on the outer router, and a layer there would cover them too.
fn guarded_viewer<V: Embed + 'static>(gate: &key::Gate) -> Router {
    gate.guarding(Router::new().fallback(viewer::serve::<V>))
}

/// Who started this server, which is the whole of what a command line can say
/// about it.
///
/// The desktop app starts the very same binary an operator does, with
/// `--desktop` on the serve verb, and what that flag names is the caller rather
/// than a setting: everything it changes, the server does differently because
/// there is somebody at the machine rather than a journal on it
/// ([ADR-0020](../../../docs/adr/0020-electron-desktop.md)). So it crosses in
/// here as a value of its own rather than as a field of [`Config`] — that struct
/// is what points *any* caller at a Data Directory and an address, and who is
/// standing at the machine is not one of the things a caller is pointed at.
///
/// **Nothing about it reaches the wire.** It is behaviour on this side of the
/// socket: nothing serialisable carries it and no viewer can read it, which is
/// what ADR-0020 leaves to the preload bridge instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartedBy {
    /// A shell, or a unit file: the line hands the link over, and there is
    /// nobody at the machine to put a password dialog in front of.
    AnOperator,
    /// The desktop app, which started this as its sidecar: it opens its own
    /// window on the link, so the line names the address alone.
    TheDesktopApp,
}

impl StartedBy {
    /// Who hands the login link over on this install, which is what the startup
    /// line carries and what it leaves off — see [`key::HandsOverTheLink`].
    ///
    /// The whole of the difference is who is holding a browser. The desktop app
    /// reads the key out of the Data Directory and opens its window on the link
    /// itself, so the line names the address alone and the secret stays out of
    /// the log file the app's own menu opens. A machine started from a unit file
    /// has no window and nobody to press anything in, and what somebody reading
    /// the journal pastes is the whole link (ADR-0015, as amended).
    ///
    /// **And `display`, for the sidecar that turns out to have none.** A
    /// `--desktop` run over SSH or in a container is a sidecar whose app cannot
    /// be there: Electron will not start without somewhere to draw any more
    /// than a tray will, so the caller this line is trusting to have opened a
    /// window on the link has opened nothing. Leaving the link off *there* is
    /// the redacting-everywhere ADR-0015 turned down — it would leave a machine
    /// serving a workbench whose only way in is a file nobody has been told to
    /// go and read. So this is the daemon's line exactly where the sidecar has
    /// become the daemon, and the one case it fires in is the one case where
    /// there is no app log for the secret to sit in, the app not being there.
    pub fn hands_over_the_link(self, display: bool) -> key::HandsOverTheLink {
        match self {
            StartedBy::AnOperator => key::HandsOverTheLink::TheStartupLine,
            StartedBy::TheDesktopApp if display => key::HandsOverTheLink::TheCaller,
            StartedBy::TheDesktopApp => key::HandsOverTheLink::TheStartupLine,
        }
    }

    /// And how this server asks the machine for a privilege it has not got,
    /// where there is anybody to ask — see [`remote::Elevate`], and
    /// [`elevate::Graphical`], which is what the asking comes to.
    ///
    /// **The flag and a display, both.** The operator grant the Remote access
    /// pane wants, and the one elevated command the onboarding wizard's install
    /// run raises, are commands this process has no privilege to run — and what
    /// an app can do about that is put the platform's own password dialog in
    /// front of one, having somebody at the machine where a daemon has nobody.
    /// So the flag is half the answer, and it is the half that is said rather
    /// than guessed: a plain `verkstead serve` hands the `sudo` line back the
    /// way it always has, whatever else is true of the machine.
    ///
    /// `display` is the other half — [`display::there_is_one`], asked by the
    /// caller rather than read here, so that both answers are answers a test can
    /// ask for. A sidecar started over SSH or in a container is the app with
    /// nowhere to draw, and a dialog nobody can see is a press waiting on a
    /// dismissal that cannot arrive: there nothing is installed and the line is
    /// shown, which is what a machine with nobody at it wanted said anyway.
    pub fn escalation(self, display: bool) -> Option<Arc<dyn remote::Elevate>> {
        match self {
            StartedBy::AnOperator => None,
            StartedBy::TheDesktopApp => {
                display.then(|| Arc::new(elevate::Graphical::here()) as Arc<_>)
            }
        }
    }
}

/// Move an installation's one `git_author` and `github_token` into the list
/// of Authors, and record every Repo it registered as that Author (ADR-0025):
/// what a start does before anything reads an Author or answers a route.
///
/// The uuid minted, where anything was moved — the second start finds the
/// list and moves nothing, and records nothing either. See
/// [`settings::Settings::moving_the_single_author`] and
/// [`store::record_the_repo_authors`].
pub async fn moving_the_single_author(
    settings: &settings::Settings,
    pool: &SqlitePool,
) -> Result<Option<String>> {
    let Some(id) = settings
        .moving_the_single_author()
        .context("moving the one git author and GitHub token into the list of Authors")?
    else {
        return Ok(None);
    };

    store::record_the_repo_authors(pool, &id)
        .await
        .context("recording the Repos as the Author the git author became")?;

    Ok(Some(id))
}

/// Take the address, open the database, and serve until the process is stopped.
///
/// **The socket is taken before anything is made.** Everything below makes
/// something — the Data Directory, the Skills written into it, the Build Cache,
/// the database — and an address somebody else is already listening on is no
/// reason to have made any of it. So the bind is the first thing that can fail,
/// and a second Verkstead is refused by the socket rather than after it has
/// written over the first one's directory.
///
/// **And it is the one way in.** There were three of these — this, the same on a
/// socket the caller had already bound, and the same again with the Workbench
/// Key and a way of escalating already in hand — because the tray app ran the
/// server in-process and arrived holding both. Nothing does that any more: the
/// desktop app of ADR-0020 starts this binary as a sidecar and comes in through
/// `verkstead serve` like every other caller, so what those three said between
/// them is said here once.
///
/// A bare `verkstead serve` is configured by nobody and comes up all the same:
/// there is nothing here that has to be said before the server can be reached,
/// and everything that *was* said is resolved before it is served over.
pub async fn run(config: Config, started_by: StartedBy) -> Result<()> {
    let listener = std::net::TcpListener::bind(config.listen)
        .with_context(|| format!("binding {}", config.listen))?;

    // The Data Directory resolved and made, and the key in it read or written,
    // before anything else this start does — see [`Config::workbench_key`]. The
    // browser is pointed at the login link, and the key is what makes one.
    let key = config.workbench_key()?;

    // Asked once, because both answers below turn on it: whether there is
    // anywhere on this machine to draw a window. A sidecar with nowhere is a
    // sidecar whose app is not there to have started it — see [`display`].
    let display = display::there_is_one();

    // And the two things `started_by` decides, both of them behaviour on this
    // side of the socket. The startup line: whether it is this install's handing
    // over of the login link, or the address alone because the caller has opened
    // a window on one already — and the link again where the flag said a caller
    // would and this machine says none can, which is the sidecar becoming the
    // daemon. See [`StartedBy::hands_over_the_link`].
    //
    // And how a privilege this process has not got is asked for: the operator
    // grant the Remote access pane wants and the onboarding wizard's one
    // elevated command go through the platform's own password dialog where the
    // sidecar has a display to draw one on, and hand the `sudo` line back where
    // a plain `serve` is the daemon it has always been — see
    // [`StartedBy::escalation`] and [`remote::Elevate`].
    let escalation = started_by.escalation(display);
    let hands_over = started_by.hands_over_the_link(display);

    // Resolved at startup: a bind that names nothing, and a HOME the unit never
    // said, are misconfigurations to report now rather than sessions that fail
    // to start weeks later with nobody watching. The home is where a sandbox
    // reads who git commits as, and it is what `~` means inside one, so a server
    // without one can run no session at all.
    let binds = sandbox::SandboxConfig::resolve(&config.sandbox_binds)?;

    // The same directory the key was kept in, resolved again rather than
    // threaded through: what it comes to is the flag or the platform's own place
    // for it, and neither of those changes between two calls a moment apart.
    // Where the flag said nothing this is the platform's own directory — see
    // [`platform::data_dir`] — so the startup line below is the only place a
    // human finds out which one that turned out to be.
    let data_dir = config.data_directory()?;

    // The database, opened before anything that reads a row out of it — which
    // on this path is the membership below, and through it the identity. Every
    // other reader of it is a route, and no route is answered until the serve
    // at the foot of this function.
    let pool = open_database(&database(&data_dir)).await?;

    // And who this device is linked to, which is the rows that database keeps —
    // see [`peer::Members`]. The peer listener's gate asks it whether a caller
    // is one, the Devices section asks it for a tab apiece, and the identity
    // below asks it the third question.
    //
    // Which is why it is read here rather than beside the listeners it is
    // handed to: a certificate near its expiry is made again at a start, and
    // whether the new one can be presented straight away is whether any member
    // is owed an announcement of it. That is also what puts the database open
    // above it rather than beside the router: a membership that reads rows
    // cannot be built before there is anything to read.
    let members = peer::Members::recorded(pool.clone());

    // And the joins in flight, which are what puts a row in that membership: a
    // link asked for and not yet settled, kept on both sides of the asking —
    // see [`peer::joining::Joins`]. Rows rather than memory, so that a restart
    // inside the ten minutes a request is held for is a question still being
    // held rather than one silently dropped.
    let joins = peer::joining::Joins::recorded(pool.clone());

    // And the stream this device's open workbenches hear what moved on. Made
    // here rather than inside the router, because this is the one start with two
    // listeners on it and a join arriving on the peer one has to reach a page
    // served by the other: the modal that asks this human about a device is
    // raised wherever they happen to be looking — see [`nudge`].
    let nudges = nudge::Nudges::new();

    // And what this Verkstead is, which is read out of that directory or
    // invented into it: the device id every record and URL in a cluster names it
    // by, and the self-signed certificate a link is made of (ADR-0020) — see
    // [`device`]. Both are on the startup line below, the fingerprint because it
    // is what two machines are checked against each other by.
    //
    // This is also where the expiry is seen to. A certificate with less than
    // thirty of its ninety days left is made again here, and with no member
    // owed an announcement of the new one the changeover is over before the
    // line below is printed — see [`device::Changeover`], which is what says
    // which of those happened.
    let device = device::Device::issued(&data_dir, &members)
        .await
        .with_context(|| {
            format!(
                "keeping this device's id and certificate in {}",
                data_dir.display()
            )
        })?;

    // And the Conversations of a database written before the sidebar was ordered
    // by a Rank, ranked in the order that sidebar has been drawing them in — see
    // [`store::rank_the_conversations`]. Here rather than inside the open, which
    // is the one rewrite that cannot be: a rank carries the device that issued
    // it, and the identity above is read out of the very pool the open is
    // running on. So it goes at the first moment both are in hand, and before
    // the routes are stood up at the foot of this function: a sidebar answered
    // ahead of it would be one with rows nothing could drag.
    store::rank_the_conversations(&pool, device.id())
        .await
        .context("ranking the Conversations of a database written before there were ranks")?;

    // And the key each of them was born under, stamped on every Conversation
    // that has none: this device's id and the row's own, which is what a
    // Conversation that has never moved has (ADR-0020, *Transfer*) — see
    // [`store::stamp_the_births`]. Here for the reason the ranking above is
    // here, and before the routes for the same one: a sidebar answered ahead of
    // it would be a merged list with rows nothing could tell from a copy of
    // somebody else's work.
    store::stamp_the_births(&pool, device.id())
        .await
        .context("stamping the Conversations of a database written before there were birth keys")?;

    // And which device this is, to the Profiles: the device every record and
    // binding taken up at the open was written by, and the one this device's
    // own were minted on where they were numbered before they had uuids — see
    // [`store::stamp_the_profiles`]. Here for the reason the two above are,
    // and before the routes because a Profile here is read through this
    // device's binding of it, and the list a member reads carries the minting.
    store::stamp_the_profiles(&pool, device.id())
        .await
        .context("stamping the Profiles of a database written before they had uuids")?;

    // And each member's account mirrored here moved from the Profile's integer
    // to its uuid, before anything launches into one — see
    // [`mirroring::account::renumbered`].
    mirroring::account::renumbered(&pool, &data_dir)
        .await
        .context("moving the account mirrors to the uuids their Profiles are named by")?;

    // And the listener that presents it, taken now: the peer port is the second
    // address this start claims, and one somebody else is already on is a
    // misconfiguration to refuse here rather than a Verkstead that comes up
    // answering the workbench and nothing else (ADR-0020) — see [`peer`]. Right
    // behind the device, because the certificate it stands behind is the one
    // that was just read: a start that got an identity it cannot present is one
    // to stop at the file a human could delete.
    let peer = peer::Listener::bound(config.peer_listen, &device)?;

    // And the Annex Forward beside it, taken for the same reason: a third
    // address this start claims, and one somebody else is on is a start to
    // refuse rather than a Keeper whose Annex nobody can reach (ADR-0024) — see
    // [`peer::annex_forward`]. Pointed nowhere until the Keeper's Join points
    // it, which is what the handle is for.
    //
    // **Not on an Annex**, whose `config.yaml` names a Keeper: a forward is a
    // Keeper's, and an Annex keeps nothing. Under WSL's mirrored networking an
    // Annex shares its Keeper's interfaces, so the port is the Keeper's already
    // and binding it would refuse the Annex's start (ADR-0024, *The Keeper
    // forwards for its Annex*).
    let annex_forward = if settings::Settings::in_data_dir(&data_dir)
        .config()
        .kept_by()
        .is_some()
    {
        None
    } else {
        Some(peer::annex_forward::Listener::bound(
            config.annex_forward_listen,
        )?)
    };
    let annex_pointing = peer::annex_forward::Pointing::at_nothing();

    // And where a session's HOME comes from, which wants the Data Directory
    // above on the platform that makes a real one under it — see
    // [`sandbox::Homes`]. Refused for the reason the binds are: a HOME the unit
    // never said is a misconfiguration to report now rather than a session that
    // fails to start weeks later with nobody watching.
    let homes = sandbox::Homes::of_the_server(&data_dir).with_context(|| {
        format!(
            "no {} is set: a session's `~` is the home directory of whoever runs Verkstead, \
             and the machine's git identity is read out of it, so whatever starts the \
             server has to say what it is",
            platform::home_variable(platform::Platform::HERE),
        )
    })?;

    // And the skills written out into it, before anything can ask for a session:
    // they are what a grilling session is pointed at, and this binary's are what
    // every sandbox gets, whatever an earlier one left there.
    let skills = skills::Skills::installed(platform::Platform::HERE, &data_dir)
        .context("installing the skills every sandbox is given")?;

    // And the Plugins this binary ships, each read and its wasm component
    // started through the loader an installed plugin goes through — see
    // [`plugins::built_in`]. One that fails to load is trouble, said here, and
    // never a start that stops (Set 1762, Q15).
    let built_ins =
        plugins::built_in::started(platform::Platform::HERE, Some(homes.servers())).await;
    for started in &built_ins {
        if let Some(trouble) = &started.trouble {
            tracing::warn!(
                plugin = started.name(),
                %trouble,
                "a built-in plugin didn't load, and is left out",
            );
        }
    }
    let built_ins_loaded = built_ins
        .iter()
        .filter(|started| started.trouble.is_none())
        .count();

    // And where the credentials are read from, which is the same directory
    // again — both the ones a session runs with and the one the server's own
    // the Forge authenticates as. Nothing is read here: the files are read as
    // each session is spawned and as each Forge call is made, so what the human saves
    // through the settings page applies without a restart — see [`settings`].
    //
    // Before the build cache below, which wants the descriptors this
    // installation has: whether anything names a store beside the Worktrees is
    // what says whether there is a directory to make.
    let settings = settings::Settings::in_data_dir(&data_dir);

    // And the one author and the one token an installation from before the
    // Author list wrote, moved into that list as one Author — here, before
    // anything below reads an Author, so that from the first session on the
    // files have one shape (ADR-0025). A file nothing can parse is left for the
    // human to fix; one that cannot be written is a Data Directory this start
    // cannot work in. See [`settings::Settings::moving_the_single_author`].
    //
    // And every Repo that installation registered is recorded as that Author,
    // which is what it has been committing as all along — here because the uuid
    // was only minted a moment ago, in a file the store's own open cannot see,
    // and before the routes for the reason the rankings above are: a Repo list
    // answered ahead of it would be one with Repos nobody had said were whose.
    // See [`store::record_the_repo_authors`].
    if let Some(id) = moving_the_single_author(&settings, &pool).await? {
        tracing::info!(author = %id, "the one git author and GitHub token are now an Author");
    }

    // And then the list of Authors taken up out of `config.yaml` into the
    // database, once, under the uuids the file carried — so nothing a Repo
    // records changes — and the table's live records held for the settings to
    // resolve out of from here on (ADR-0028). After the move above, whose
    // Author is one of the list's; and before anything reads an Author. See
    // [`replicating::authors::taken_up`].
    replicating::authors::taken_up(&pool, &settings, device.id())
        .await
        .context("taking the Authors up out of config.yaml into the database")?;

    // And the Instructions text the same way, once: a non-empty text stamped
    // older than any edit, an empty one or an Annex's never taken up — see
    // [`replicating::instructions::taken_up`].
    replicating::instructions::taken_up(&pool, &settings, device.id())
        .await
        .context("taking the Instructions up out of config.yaml into the database")?;

    // And the five work settings the same way, once and key by key under a
    // marker apiece: a value somebody chose stamped older than any edit, a key
    // holding the default every form writes on everybody's behalf dropped
    // rather than taken up, and an Annex's dropped for its own reason — and
    // the records held before anything resolves a conflict, shares a record at
    // Done, reads a review, trims an archived Conversation or works a
    // roadmap's stages. See [`replicating::work_settings::taken_up`].
    replicating::work_settings::taken_up(&pool, &settings, device.id())
        .await
        .context("taking the work settings up out of config.yaml into the database")?;

    // And the declared MCP servers the same way, once: each under a uuid
    // derived from its name, stamped older than any edit, its header values
    // rekeyed under that uuid; an Annex's never taken up — see
    // [`replicating::mcp_servers::taken_up`].
    replicating::mcp_servers::taken_up(&pool, &settings, device.id())
        .await
        .context("taking the MCP servers up out of config.yaml into the database")?;

    // And each built-in Language plugin's switch the same way, once: on where
    // any of its languages was on here, put together with every other
    // device's take-up by on winning — and the languages it leaves off held
    // for the settings before anything below builds a session's languages.
    // See [`replicating::plugins::taken_up`].
    replicating::plugins::taken_up(&pool, &settings, device.id())
        .await
        .context("taking the languages' switches up out of config.yaml into the database")?;

    // And the shared build cache, which is resolved for the reason the binds
    // above are and *made* here, which they never are — see
    // [`build_cache::BuildCache::resolve`] for why this one directory is
    // Verkstead's to create. After the Data Directory, because it wants the
    // Worktrees directory inside it: that is what the shared compile server is
    // given, and a bind of nothing will not start. An sccache that could not be
    // found is not a failure: what is left still shares the downloads, and the
    // log line says so.
    let cache = build_cache::BuildCache::resolve(
        config.build_cache_dir.as_deref(),
        &data_dir,
        &languages::configured(&settings.config()),
    )?;

    // And the executable every sandbox asks with, which is this one: `verkstead
    // serve` and `verkstead ask` are two verbs of one binary, so a session's CLI
    // is the running server's own build and cannot disagree with it about a
    // schema, a Guide or a wire format — see [`sandbox::Executable`].
    //
    // Found and then *run*, here and once: a `guide` in the environment a
    // session would get, which is what says the file will run for somebody
    // other than whatever launched this process — see [`Executable::probed`],
    // and the AppImage it is written for.
    //
    // Not a reason to refuse to start, unlike the two above. A server with no
    // image to hand over has nothing to equip a session with, and which session
    // that costs is the thing worth reporting — so *which* is said as one is
    // started rather than here, where there is nothing to name.
    //
    // And *why* is said here, by whichever of the two steps found out: neither
    // an image that could not be found nor one that will not run leaves anything
    // to look at by the time a session is refused, so each says so as it
    // happens. See [`Executable::of_the_server`] and [`Executable::probed`].
    let verkstead =
        sandbox::Executable::of_the_server(&data_dir).and_then(sandbox::Executable::probed);

    // And where a Conversation's handoff document is written, which is a root
    // under the same directory: each Conversation's own is made as its first
    // session starts.
    let handoffs = handoffs::Handoffs::under(&data_dir);

    // And where the files the human attaches to a Conversation are kept, which
    // is a root under the same directory again: each Conversation's own is made
    // as its first file lands in it, and read-only inside every session it has
    // after that — see [`attachments`].
    let attachments = attachments::Attachments::under(&data_dir);

    // With one exception, read here and held for the run: the directories
    // Verkstead has installed into, which a session's `PATH` leads with. It is
    // a startup value because the `PATH` it composes with is one — see
    // [`sandbox::machine_path`] — and the one thing that moves it afterwards is
    // an install landing in a directory, which appends to both the held list and
    // the file at once. Before the router below, whose probes read what this
    // held.
    sandbox::hold_session_path(&settings);

    // And the cgroup subtree a session's Memory Ceiling is written in, found and
    // arranged here for a sharper reason than *held for the run*: arranging it
    // moves this process into a subgroup of its own, and a child spawned before
    // the move is one left sitting in a subtree root that nothing can then
    // enable a controller in. So it happens before the Compile Server, before a
    // session and before anything else this process starts. A machine that
    // delegates none says so once in the log and runs its sessions with no
    // ceiling — see [`sandbox::ceiling::held`], and ADR-0032.
    sandbox::ceiling::held();

    // And this device's own default for the figure written on each of them, which
    // the packaged module passes and which a Keeper's generated flake may set to
    // suit its Annex's RAM. Held for the run because what said it is the unit:
    // `session_memory_ceiling` in `config.yaml` is what a human sets over it, and
    // that is read at every spawn — see [`sandbox::ceiling::in_force`].
    sandbox::ceiling::installing(config.session_memory_ceiling);

    listener
        .set_nonblocking(true)
        .context("putting the listening socket into the mode the runtime reads it in")?;
    let listener = tokio::net::TcpListener::from_std(listener)
        .context("handing the listening socket to the runtime")?;

    // The syntax definitions built on a blocking thread while the server comes
    // up, rather than under the first Diff somebody opens. Nothing waits on it:
    // it is spawned and left, so serving starts when the bind does, and a
    // request that arrives before it finishes simply waits where it would have
    // waited anyway.
    tokio::task::spawn_blocking(verkstead_render::warm_highlighter);

    // And the pipe beside the socket, which is what a sandboxed Windows session
    // asks through. Here rather than with the bind, because its name comes off
    // the Data Directory — see [`pipe`] — and that is only settled above.
    //
    // Granting the account this installation's sessions run as, beside the one
    // this server runs as — and nobody where there is no such account, which is
    // a machine the elevated verb has never been run on and is a machine that
    // will refuse every session anyway. There is one account for the whole
    // installation, so this is settled here rather than added to later; see
    // [`pipe`], where the whole of that is.
    #[cfg(windows)]
    let session_account = sandbox::account::machine::sid_of(homes.session_account());

    #[cfg(windows)]
    if let Err(why) = &session_account {
        tracing::warn!(
            account = homes.session_account(),
            why,
            "there is no local account for this Data Directory to run sessions as, so the \
             named pipe is granting nobody beyond this server — and no session will start \
             until `{}` has been run from an elevated terminal",
            sandbox::account::MAKE_IT,
        );
    }

    #[cfg(windows)]
    let pipe = pipe::Listener::open(
        &data_dir,
        session_account.as_ref().ok().map(|sid| sid.text()),
    )
    .context("opening the named pipe a Windows session asks through")?;

    // And the grant left where the wizard's install run can reach it, which is
    // the one thing that makes an account while a server is up: a machine that
    // came up granting nobody re-opens the pipe behind that verb rather than
    // waiting for a restart — see [`pipe::granted`], and [`onboarding::install`].
    #[cfg(windows)]
    pipe::hold_the_grant(pipe.regranting());

    // Whether this device says what it is on the LAN: the switch, and then
    // whether `config.yaml` names a Keeper — an Annex is never advertised
    // (ADR-0024), its address being its Keeper's. Read once here, the
    // advertisement being registered once below and the line under this one
    // saying which it was.
    let advertising = config.advertises_over(&settings.config());

    // The one line an operator reads as Verkstead comes up — and, on the
    // install where it is the handing over, the login link itself: the address
    // with the key on it, which is what a browser has to be pointed at to be
    // let in at all (ADR-0015). A machine started from a unit file has no tray
    // to press Open in, and this is what somebody reading the journal can
    // paste.
    //
    // The secret is in the log *there*, therefore, and that is the point of it.
    // The journal is read by whoever the machine lets read it, which is where
    // every other credential this server was started with is too — and
    // re-issuing the key is what takes a link back off somebody who has read
    // one. That reasoning is the daemon's rather than every caller's: a caller
    // that hands the link over itself says the address alone here, because its
    // log is a file on a desk that a menu item opens — see
    // [`key::HandsOverTheLink`].
    //
    // And what this Verkstead is, on the same line: `device=` is the id every
    // record and URL in a cluster names it by, and `fingerprint=` is what
    // another machine's operator checks this one against by eye — the two
    // together are what makes an identity something an operator can see rather
    // than something two servers agree about privately (ADR-0020).
    //
    // And `peer_listen=` beside the workbench's own address, because they are
    // two listeners rather than one: it is what another device dials to link to
    // this one, said as the socket really landed rather than as it was asked
    // for.
    tracing::info!(
        listen = %config.listen,
        peer_listen = %peer.address(),
        annex_forward = %annex_forward
            .as_ref()
            .map_or_else(|| "none".to_owned(), |forward| forward.address().to_string()),
        workbench = %hands_over.startup_line(config.listen, &key),
        data_dir = %data_dir.display(),
        device = %device.id(),
        fingerprint = %device.fingerprint(),
        update_check = config.releases().is_some(),
        advertising,
        home = %homes.servers().display(),
        sandbox_binds = binds.count(),
        build_cache = ?cache.dir(),
        caches_compiles = cache.caches_compiles(),
        skills = %skills.path().display(),
        built_in_plugins = built_ins_loaded,
        verkstead = ?verkstead.as_ref().map(sandbox::Executable::path),
        "verkstead is listening",
    );

    // And what this start did about the certificate's expiry, on a line of its
    // own rather than as a field on the one above — for the reason the pipe
    // below is: a changeover is a handful of days in a certificate's life, and
    // a field saying *not due* at every other startup would be a line about
    // nothing (ADR-0020) — see [`device::Changeover`].
    //
    // Both fingerprints where there are two of them, because over a changeover
    // that is the only way anybody tells which of the two a peer met: the one
    // going out is still what the handshake presents, and the one coming in is
    // what every member has to be told before it can.
    match device.changeover() {
        device::Changeover::NotDue => {}

        device::Changeover::NobodyToTell => tracing::info!(
            fingerprint = %device.fingerprint(),
            "this device's certificate was near its expiry and has been made again, \
             and there was no member to announce the new fingerprint to",
        ),

        device::Changeover::YetToTell(owed) => tracing::info!(
            fingerprint = %device.fingerprint(),
            incoming = %device.incoming_fingerprint().unwrap_or_default(),
            owed,
            "this device's certificate has been made again and is waiting on members to \
             acknowledge the new fingerprint, so the old one is still what it presents",
        ),
    }

    // The pipe on a line of its own rather than as a field on the one above:
    // the other platforms have no pipe, and a field saying so at every startup
    // there would be a line about nothing. In the spelling a client is given
    // rather than the one Win32 takes, so that a human can paste what they read
    // straight into `--server` — see `pipe::Listener::asked_through`.
    #[cfg(windows)]
    tracing::info!(pipe = %pipe.asked_through(), "verkstead is listening on a named pipe too");

    // Where a session is told Verkstead is: the socket everywhere, and the pipe
    // beside it on the platform that opened one — a Windows session is headed
    // for a container refused the loopback interface, and the pipe is what an
    // identity can be granted instead. Which of the two a session is handed is
    // [`sandbox::Reachable`]'s, off the Platform it runs on.
    let reachable = sandbox::Reachable::at(config.listen);

    #[cfg(windows)]
    let reachable = reachable.piped(pipe.asked_through());

    // Whatever `tailscale` this machine has, which two of the readings below run
    // and one of them presses: where this device is on the tailnet, which nodes
    // of that tailnet are up, and the pane's own four things. The port it is
    // built with is the one the workbench bound — a serve is this workbench's when
    // it proxies there — which is nothing the two readings ask about.
    //
    // One handle rather than three, because it is one daemon on one machine asked
    // three questions; the pane's own is built again below, that one holding the
    // Workbench Key and a way to escalate and being the only one of them that
    // does anything to the machine.
    let tailscale = remote::Tailscale::on_path(config.listen.port());

    // And the machine this device is on, read at each answer rather than held
    // from here: the hostname it is shown under, the word for its OS, and every
    // address a peer could reach it on — see [`device::reading`]. Through the
    // handle above, because the tailnet half of those addresses is the same
    // `status --json` the Remote access pane stands on.
    //
    // One handle rather than one per listener, because the two listeners
    // describe one machine: what a peer reads off the identity endpoint and
    // what the Devices section draws are the same answer told to two different
    // askers. Told by this Data Directory's own
    // config whether it is an Annex, which is part of what it answers — and,
    // being one, asking its Keeper what to advertise rather than reading its
    // own interfaces (ADR-0024, *advertise as told*). And knowing where its
    // own Annex Forward landed, which is the port it tells an Annex of its own
    // to advertise at.
    //
    // And what this start was installed as, which this device's row is
    // offered an Update or a by-hand line for and which every member is told
    // beside the release (ADR-0027) — read off the executable serving and said
    // in the log, where a row that reads wrong is checked.
    let installed = install::of_this_process(started_by);
    tracing::info!(install = ?installed, "Verkstead read what it was installed as");

    let reading = device::reading::Reading::of_this_machine(tailscale.clone())
        .installed_as(Some(installed))
        .told_by(settings.clone())
        .asking_its_keeper(peer::dialling::Peers::of(device.clone(), members.clone()));
    let reading = match &annex_forward {
        Some(forward) => reading.forwarding_at(forward.address().port()),
        None => reading,
    };

    // And what this device says about itself on the LAN, so that a Verkstead on
    // the next desk can draw a row for it with nobody typing an address
    // (ADR-0020) — see [`discovery`]. Four things: the device id, the name and
    // the OS word out of the reading above, and the port the peer listener
    // *landed* on rather than the one the configuration asked for — a `:0` is a
    // port the operating system chose, and an advertisement naming any other
    // number is one nothing can be dialled at.
    //
    // Registered here rather than beside the bind, because this is where the
    // reading is: the machine a discovered row draws and the machine the
    // identity endpoint answers for are one answer told to two askers.
    let advertisement = discovery::Advertisement::of_this_device(
        advertising,
        &discovery::Announcement::of(&device, &reading, peer.address().port()),
    );

    // And the signal an ordered stop arrives as, listened for from here rather
    // than from the moment it is awaited: one that arrives before the handler is
    // in place is one that kills the process, and what would be lost with it is
    // the goodbye that takes the row above off every other machine's list at
    // once — see [`discovery::ToldToStop`].
    let mut stopping = discovery::ToldToStop::listening();

    // And this device's Annex, where it can have one: a Keeper only — an Annex
    // keeps nothing, which is what its forward being absent says — and on
    // Windows only, the one platform with a way of having a box. Booted below,
    // and held on the devices handle so that the wizard's install run, which
    // makes the box, boots and links it through the same one — see
    // [`annex::booting::Annexed::up`].
    let annexed = (platform::Platform::HERE == platform::Platform::Windows
        && annex_forward.is_some())
    .then(|| {
        Arc::new(
            annex::booting::Annexed::of(Arc::new(annex::wsl::Wsl::here()), settings.clone())
                .running(annex::flake::Binary::from_env()),
        )
    });

    // And this device's cluster as something to *do* things to rather than to
    // read: the Devices section's presses go through it, and so does the one thing
    // in a cluster that nobody presses at all — the announcement of a certificate
    // this start made again, below.
    let devices = device::Devices::of(
        device.clone(),
        reading.clone(),
        members.clone(),
        joins.clone(),
    )
    // And the other half of the discovery above: a browse of the same service,
    // which is what the Discovered list under those rows is drawn from. Started
    // by the first read of that list rather than here — a server nobody is
    // looking at browses nothing — and dropped again once nothing has read it
    // for a spell, which is what the reading being read is the only signal for
    // (ADR-0020) — see [`discovery::Browse`]. An open pane re-reads on an interval
    // of its own to keep it, a browse that hears nothing new having nothing to
    // announce and so nothing to prompt the next read with.
    //
    // The nudges, because a browse is the one reading here that answers before
    // it knows: a cold one has heard nothing, so the rows arrive over the seconds
    // after the pane was drawn and each of them is a word to the open pages.
    //
    // Not behind the advertising switch. What that turns off is what this machine
    // *says* about itself on a LAN that may not be the human's; hearing the
    // devices whose operator chose to say something is the other half, and a
    // machine that has been told to keep quiet has not been told to go deaf.
    .browsing(discovery::Browse::of_this_device(nudges.clone()))
    // And the tailnet half of the same list, which is asked rather than heard:
    // there is no multicast on a tailnet for an advertisement to go out over, so
    // what finds a device there is the peers `tailscale status` names, each asked
    // on the peer port what it is as the list is read (ADR-0020) — see
    // [`discovery::Probe`]. Bounded, because how many nodes a tailnet has is
    // somebody else's decision.
    //
    // Not behind the advertising switch either, and for the same reason the browse
    // is not: what that turns off is what this machine *says* about itself, and a
    // machine told to keep quiet has not been told to stop looking.
    .probing(discovery::Probe::of_this_tailnet(tailscale))
    // And the Annex Forward's handle, which linking an Annex points — see
    // [`device::Devices::keep`].
    .forwarding_for_the_annex(annex_pointing.clone())
    // And the port this start bound its peer listener on, which an Annex it
    // makes is told to dial it at — see [`device::Devices::keeping`].
    .peering_on(peer.address().port())
    // And the pages to tell when the list moves with nobody pressing anything,
    // which is this start forgetting an Annex whose box has gone — see
    // [`device::Devices::forget_annex`].
    .nudging(nudges.clone());

    let devices = match &annexed {
        Some(annexed) => devices.keeping_an_annex(annexed.clone()),
        None => devices,
    };

    // Which is where the changeover above is picked up. A start that re-issued the
    // certificate owes every member the new fingerprint, and until they hold it
    // the old one is what goes out — so without this the day this device began
    // presenting the new one would be the day every link it holds stopped working
    // (ADR-0020) — see [`device::Devices::announce_renewal`], which does nothing
    // at all at every other start.
    //
    // **In a task rather than waited on**, and before the serve rather than after
    // it: a member that is switched off costs a dial's patience apiece down its
    // addresses, and a start that would not finish coming up until somebody's
    // laptop had answered would be a changeover costing exactly the call it exists
    // not to cost. The serve below never returns, so anything after it would never
    // run.
    tokio::spawn({
        let devices = devices.clone();

        async move { devices.announce_renewal().await }
    });

    // And the news coming the other way: one Nudge stream held to each member,
    // with everything down it announced locally under the device it came from, so
    // that a page drawing a member's Conversation hears about a Set answered over
    // there without a poll and without a reload (ADR-0020, *The opened device
    // relays*) — see [`relaying::freshness`].
    //
    // **In a task rather than waited on**, and before the serve, for the reasons
    // the changeover above is both: what it does first is dial every member, some
    // of which are laptops that are shut, and the serve below never returns. It
    // never returns either — a stream let go of is one taken up again, which is
    // what makes a member that was off a member that comes back.
    tokio::spawn({
        let devices = devices.clone();
        let nudges = nudges.clone();

        async move { devices.stay_fresh(nudges).await }
    });

    // And the cluster left where a notification can reach it, which is the one
    // thing in a cluster that is set off from the far end of the tree: a stop, a
    // rescue or a roadmap moving on sends a push, and in a cluster it owes the
    // same sentence to every member so that a phone installed from any one device
    // hears from all of them (ADR-0020, *The opened device relays*) — see
    // [`push::hold_the_cluster`], which says why it is held rather than threaded
    // through a session's relay loop.
    push::hold_the_cluster(&pool, &devices);

    // And this device's Annex booted and linked again, where it has one: a
    // Keeper's start boots the box and runs the Keeper's Join with the two
    // addresses read off it, and its stop terminates it (ADR-0024) — see
    // [`annex::booting`].
    //
    // **In a task rather than waited on**, and before the serve, for the
    // reasons the two above are: a box is most of a minute from up, and the
    // serve never returns. The handle itself was made before the devices, so
    // the install run that makes the box boots and links it the same way.
    if let Some(annexed) = &annexed {
        tokio::spawn({
            let annexed = annexed.clone();
            let devices = devices.clone();

            async move { annexed.started(&devices).await }
        });
    }

    let Routers {
        workbench: app,
        over_the_link,
    } = routers_with_ui(
        pool.clone(),
        config.releases(),
        data_dir,
        Agents::new(
            homes,
            reachable,
            binds,
            cache,
            skills,
            verkstead,
            handoffs,
            attachments,
            settings.clone(),
        ),
        // The built-in GitHub plugin's own component, asking as the Author's
        // token for it — read at the moment of each call, and set in the
        // component's environment for that one call (ADR-0030, *Forge*).
        forges::plugged::github(settings, &pool),
        // And whatever `tailscale` it has, asked about the port this server just
        // bound: a serve is this workbench's when it proxies there, and an
        // install told to listen somewhere else is one whose serve has to point
        // somewhere else too — see [`remote`]. With whatever this process was
        // started with a way to escalate through, where it was started with one.
        tailnet_over(config.listen.port(), escalation.clone(), key.clone()),
        // And the key this Data Directory holds, which is what the workbench
        // and the viewer's own namespace are behind.
        key,
        // And that same way of escalating again, for the other thing that takes
        // one: the elevated command the onboarding wizard's install run raises
        // — see [`onboarding::install`]. One handle rather than two, because it
        // is one dialog on one machine.
        escalation,
        // And what this Verkstead is, which the Devices section of the Remote
        // access pane draws: the same device, machine and membership the peer
        // listener below answers a stranger out of — see [`device::Devices`].
        // The browser cannot read the identity endpoint itself, that listener
        // presenting a certificate nothing but another Verkstead has a reason
        // to trust, so the answer is assembled over here as well.
        devices,
        nudges.clone(),
    );

    // And what the peer listener answers, which is a router of its own rather
    // than the one above: this port is other devices' and the workbench's is
    // the human's browser and its sessions — see [`peer`]. The member list it is
    // gated on is the rows above: a caller presenting a recorded certificate
    // reaches what a membership admits, and everything else is refused for not
    // being a member's. Inside the gate is one membership said three ways — a
    // device put on this one's list, one taken off it, and the certificate one of
    // them stands under changed — and, beside them, the viewer's own namespace
    // over the state the workbench answers out of, which is what makes this
    // device's whole workbench reachable through a member (ADR-0020, *The opened
    // device relays*). Outside the gate are the identity endpoint and the two
    // routes a join is made of, which stand there because a join comes from a
    // non-member.
    let peers = peer::router(device, reading, members, joins, nudges, over_the_link);

    // The workbench and the peer listener together, and on Windows the named
    // pipe beside them: everything a request can ask for over the socket it can
    // ask for over the pipe, and a peer asks over neither. Whichever ends first
    // is the server ending — there is no graceful shutdown, the process
    // stopping being the whole of stopping — so a listener that has stopped
    // answering is a Verkstead that has stopped serving.
    #[cfg(windows)]
    {
        tokio::select! {
            served = axum::serve(listener, app.clone()) => served.context("serving Verkstead"),
            served = axum::serve(pipe, app) => served.context("serving Verkstead over its named pipe"),
            served = peer.serving(peers) => served,
            served = peer::annex_forward::serving(annex_forward, annex_pointing) => served,
            signal = stopping.told() => stopped(signal, &advertisement, annexed.as_deref()).await,
        }
    }

    // And the socket beside the peer listener everywhere else, there being no
    // pipe to serve.
    #[cfg(not(windows))]
    {
        tokio::select! {
            served = axum::serve(listener, app) => served.context("serving Verkstead"),
            served = peer.serving(peers) => served,
            served = peer::annex_forward::serving(annex_forward, annex_pointing) => served,
            signal = stopping.told() => stopped(signal, &advertisement, annexed.as_deref()).await,
        }
    }
}

/// The ordered stop: this device's Annex terminated, the advertisement
/// withdrawn, and then this server ending the way it always did.
///
/// **The two things this process does on its way out, and the only reason it
/// has a way out at all.** A row on another machine's **Discovered** list runs
/// out on its own TTL, which is what covers a killed server and a lid that shut
/// — this is what makes a restart tidy rather than what makes a stale row
/// impossible. An Annex's box is the same: a killed Keeper's goes on WSL's idle
/// timeout (see [`annex::booting`]), and this stops it at once. Nothing else is
/// drained, stopped or closed in order: no request waits, no session is asked
/// to finish, and the listeners go with the process.
async fn stopped(
    signal: &str,
    advertisement: &discovery::Advertisement,
    annexed: Option<&annex::booting::Annexed>,
) -> Result<()> {
    tracing::info!(signal, "verkstead has been asked to stop");

    if let Some(annexed) = annexed {
        annexed.stopped().await;
    }

    advertisement.withdrawn().await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sidecar asks this machine where there is somewhere to draw the asking
    /// — and shows the line where there is not, a dialog nobody can see being a
    /// press waiting on a dismissal that cannot arrive.
    #[test]
    fn the_flag_installs_the_grant_only_where_there_is_a_display() {
        assert!(StartedBy::TheDesktopApp.escalation(true).is_some());
        assert!(StartedBy::TheDesktopApp.escalation(false).is_none());
    }

    /// And a `serve` with no flag on it is the daemon it has always been,
    /// whatever the machine it is running on happens to have: the flag is what
    /// says somebody is at it, and a display is not who started this.
    #[test]
    fn a_serve_without_the_flag_asks_nobody_whatever_the_display_says() {
        assert!(StartedBy::AnOperator.escalation(true).is_none());
        assert!(StartedBy::AnOperator.escalation(false).is_none());
    }

    /// And the line names the address alone only where the app the flag speaks
    /// for could be there to have opened a window: the same display the grant
    /// above is installed on, because Electron will not start without one any
    /// more than a tray will.
    #[test]
    fn the_flag_leaves_the_link_off_the_line_only_where_there_is_a_display() {
        assert_eq!(
            StartedBy::TheDesktopApp.hands_over_the_link(true),
            key::HandsOverTheLink::TheCaller,
        );
        assert_eq!(
            StartedBy::TheDesktopApp.hands_over_the_link(false),
            key::HandsOverTheLink::TheStartupLine,
        );
    }

    /// And a `serve` with no flag on it hands the link over in its line
    /// whatever this machine has on it, which is the daemon's way and the thing
    /// ADR-0015 refused to take away: a journal is where a headless machine
    /// hands one over at all.
    #[test]
    fn a_serve_without_the_flag_says_the_link_whatever_the_display_says() {
        for display in [true, false] {
            assert_eq!(
                StartedBy::AnOperator.hands_over_the_link(display),
                key::HandsOverTheLink::TheStartupLine,
            );
        }
    }
}

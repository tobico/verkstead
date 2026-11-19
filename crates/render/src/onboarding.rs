//! What the wizard is drawn from: whether this Verkstead can do anything yet,
//! what machine it is standing on, and what is missing from it.
//!
//! Nothing here is a setting. Every field is what the server found a moment
//! ago — a `PATH` walked, a `bwrap` run, `/etc/os-release` read — which is why
//! there is no stored half to reconcile against: an install that lands while
//! the page is open reads here on the next re-read, exactly as one that was
//! there all along.
//!
//! **Except the one field that is not read at all.** [`OnboardingView::mode`]
//! is the verdict the server reached at startup and has held ever since, and it
//! is what says whether the wizard is the only page there is. The steps beside
//! it are read afresh like everything else, so the two can disagree — a Profile
//! deleted while the server runs is a step that stands unmet under a mode that
//! is off — and that disagreement is the decision rather than a gap in it: the
//! wizard is a first run rather than a state to fall back into, and what says
//! so is the settings page's own empty state.
//!
//! **The distro is one of nine**, and they are the wizard's tabs: the platforms
//! that have no distro to speak of — of which a Mac is two, Homebrew having
//! dropped Intel — the five Linux distributions whose install commands are
//! written down, and everything else. The detected one opens and the other
//! eight stay reachable, because a detection read off `ID_LIKE` is a guess
//! about a derivative and the human is the one looking at the machine.
//!
//! **The accounts are the machine's too.** What is found in the server's own
//! home is one account per harness at most — each shape is a fixed path under a
//! home — offered as the Profile it would be saved as, with whether that
//! harness is on the machine carried beside it. See [`AccountView`].
//!
//! **The git step's prefills are a read of their own.** What `git config
//! --global` and the environment can tell a Verkstead that has been told
//! nothing is [`PrefillView`], asked for by the step that has those fields
//! rather than carried on every reading above — see that type, where the
//! reasoning is.
//!
//! **A row is present, absent or neither.** Neither is the Windows sandbox
//! row, which is not a thing to install there — see [`DependencyState`]. A
//! present one carries the file a session would run, and an absent one carries
//! whatever the machine said about it: the failed `bwrap` run's own standard
//! error on Linux, and — for a name that is on this machine somewhere a session
//! cannot use it — where it was seen. See [`Seen`], which is the difference
//! between a program to install and a `PATH` to fix.
//!
//! **And the install run is the one thing here that is neither.** What the
//! wizard's first step does about a missing row is install it, and a run of
//! that is a thing that is happening rather than a thing that was read — see
//! [`RunView`] and [`InstallState`]. It is still not a setting: a run belongs
//! to this server's life and nothing about it is written down, so a Verkstead
//! that was restarted has none.
//!
//! **And where a session looks is the list itself.** A session's `PATH` is
//! composed out of the one the server was started with, behind the directories
//! Verkstead has itself installed into, so which directories those are is a fact
//! about this machine rather than about the platform — see
//! [`OnboardingView::path`].

use serde::{Deserialize, Serialize};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// Whether a fresh Verkstead can do anything yet, and what it would take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct OnboardingView {
    /// Whether onboarding mode is on: the verdict of the objective, reached
    /// once at startup and standing until the wizard finishes.
    pub mode: bool,

    /// Whose rules this machine plays by, which is what the sandbox row and the
    /// wording around it are about.
    pub platform: Platform,

    /// And which install commands it takes, which is the tab that opens.
    pub distro: Distro,

    /// And what this machine calls itself: its hostname, the word the devices
    /// pane and the install run's status line already name it by.
    ///
    /// **For the wizard's rail, which says what it is reading.** The page
    /// re-reads the machine on an interval while a step waits on it, and the
    /// line at the foot of the rail names the machine being read rather than
    /// saying *this machine* — a phone on the tailnet walking the wizard is not
    /// standing at the box, and the name is how it knows which box it is.
    pub machine: String,

    /// Every row of the dependencies step, in the order it is drawn.
    pub dependencies: Vec<DependencyView>,

    /// And where a session looks for a program, in the order it looks: the
    /// `PATH` a session is given, as this server composed it out of its own.
    ///
    /// **The list rather than a sentence about one.** What a session searches
    /// is what Verkstead installed into ahead of the server's own `PATH`, and
    /// that ahead of the platform's floor — see `sandbox::composed` — so which
    /// directories those are is a fact about *this* machine rather than about
    /// the platform, and a tab of written-down prose could not say it. A wizard
    /// telling somebody where to put a binary has to name the directories a
    /// session really looks in, which is the whole of why this is on the wire.
    ///
    /// Verkstead's own directory is not on it, that being the one entry
    /// holding nothing a human installs.
    pub path: Vec<String>,

    /// And every agent account already on this machine, in the order the
    /// harnesses above are drawn. Empty on a machine that has none, which is
    /// the step saying what to run rather than what to tick.
    pub accounts: Vec<AccountView>,

    /// And whether each of the three steps stands met, at this moment.
    pub steps: StepsView,

    /// And the install run, where one has been started in this server's life —
    /// going, or over and the last thing that happened here. See [`RunView`].
    ///
    /// Nothing until the first Next is pressed on the dependencies step, which
    /// is every reading a wizard nobody has pressed anything on draws.
    pub run: Option<RunView>,

    /// And the Data Directory this server keeps, for the one instruction that
    /// is about it.
    ///
    /// **The Windows sandbox row, and nothing else on the page.** What that row
    /// is, is the local account this Data Directory's sessions run as, and the
    /// verb that makes one takes the directory as an argument — so the line the
    /// hint screen hands somebody to run in an elevated terminal has to name
    /// the directory *this* server keeps. A `verkstead session-account create`
    /// with nothing after it resolves the platform's default, which makes an
    /// account of a different name, leaves the row absent and says nothing
    /// about why.
    ///
    /// Which matters on exactly the machines that screen is for. A server
    /// started from a terminal or a unit file is the one that could not raise a
    /// dialog and so sent the row here, and it is also the one most likely to
    /// have been pointed at a Data Directory of its own.
    ///
    /// On the wire for the reason [`OnboardingView::path`] is: a wizard telling
    /// somebody what to run has to name the directory this machine really
    /// keeps, and no prose written in the viewer could say which that is.
    /// `None` is a machine nothing told, which is a stated one no suite pointed
    /// at a directory.
    pub data_directory: Option<String>,

    /// And whether Smart App Control is on, on a Windows machine that has it —
    /// which is the one thing this reading says about the machine that no row
    /// of it is a thing to install.
    ///
    /// `null` is every machine it is off on and every machine that has no such
    /// setting, which is both Unixes: nothing to warn about is nothing drawn.
    /// See [`AppControl`], which is what each of the two states means for a
    /// session.
    pub app_control: Option<AppControl>,
}

/// Whether Smart App Control is on, and in which of its two states.
///
/// **Windows decides what may run on the machine, and a session's own build is
/// not on its list.** What the setting enforces is that an executable be signed
/// by somebody Microsoft's cloud service vouches for, so a binary a session
/// compiled a minute ago in its own worktree will not start at all — *An
/// Application Control policy has blocked this file* — and nothing Verkstead
/// can do reaches that: the policy takes no allow rule and trusts no
/// certificate added on the machine. Turning it off is the human's, in Windows
/// Security, and it cannot be turned back on without reinstalling Windows.
/// Verkstead says what the state is and never writes it.
///
/// Read unprivileged off the machine's own code-integrity policy — see
/// `crate::app_control` on the server side, which is the one read, and the
/// three places that draw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AppControl {
    /// On, and blocking: a session on this machine cannot run what it builds.
    Enforcing,

    /// On and in evaluation, which blocks nothing today. Windows is watching
    /// what runs here and decides for itself whether to harden into enforcing,
    /// so this is a machine that can cross into the state above with nobody
    /// told — which is the whole reason this state is drawn rather than folded
    /// in with off.
    Evaluation,
}

/// The three platforms, as the viewer receives one.
///
/// Its own type beside [`Distro`], which carries the same fact for three of its
/// nine values: the distro is which set of commands to draw, and this is which
/// machine they are for — a sandbox row that ticks, one that is run, and one
/// that is nothing to install. Both Macs are this one platform, `sandbox-exec`
/// being Apple's own on either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

/// And which of the wizard's nine tabs this machine is.
///
/// The five Linux distributions whose commands are written down, everything
/// else that is a Linux, and the platforms whose answer is the platform's own —
/// which is two machines on a Mac. Read off `/etc/os-release` — `ID` first and
/// then `ID_LIKE`, so that a derivative gets its parent's commands rather than
/// the generic list.
///
/// **The order is the order the tabs are drawn in**, and the two Macs are
/// beside each other: the strip scrolls on a phone, and the human reading it is
/// the one whose detection went wrong — so the other Mac is the tab next door
/// rather than the one past every Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Distro {
    MacOs,

    /// And a Mac that is not Homebrew's: its installer refuses an Intel Mac
    /// outright and its formulae there get no bottles, so that machine has a
    /// tab of its own with no `brew` on it — see ADR-0016's *Macs*. Told apart
    /// by `hw.optional.arm64`, which answers for the Mac rather than for the
    /// slice this server happens to be running as.
    MacOsIntel,

    Windows,
    NixOs,
    Ubuntu,
    Fedora,
    Debian,
    Arch,

    /// A Linux naming none of them, which gets the generic list of what is
    /// needed rather than a command that would be wrong.
    OtherLinux,
}

/// One row of the dependencies step: a thing a session needs, and whether this
/// machine has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct DependencyView {
    pub dependency: Dependency,
    pub state: DependencyState,

    /// And what the install run has made of it, where one has been started at
    /// all — see [`InstallState`], which is *installing*, *failed with why*, or
    /// nothing.
    ///
    /// Beside the state above rather than folded into it, because the two are
    /// different questions asked at the same moment: whether this machine has
    /// the thing is probed on every read, and whether Verkstead is in the
    /// middle of putting it there is what the run says. A row that is
    /// installing is a row that was absent — which is why it could be ticked —
    /// and the same row a moment later is present with nothing under it.
    pub install: InstallState,
}

/// What the install run has made of one row.
///
/// Flat on the wire — `{"install": "Failed", "why": "…"}` — the way
/// [`DependencyState`] is, so the viewer narrows on a field rather than
/// unwrapping a variant name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "install")]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum InstallState {
    /// Nothing. No run has been started, or this row was not ticked, or its
    /// unit has landed and the state beside this is what says how that went.
    ///
    /// A row still waiting for a unit further down the run reads this too: how
    /// far the run has got is the bar's question — see [`RunView::done`] — and
    /// a row saying *queued* would be a second answer to it.
    Idle,

    /// Its unit is running now.
    Installing,

    /// Its unit is over, and the thing is not installed.
    Failed {
        /// In the machine's own words: the first line the run printed on
        /// standard error — the package manager's or the vendor installer's,
        /// whichever unit this row was — or whatever a dismissed password
        /// dialog was refused in, and *cancelled* for a unit that was skipped
        /// rather than run.
        why: String,
    },
}

/// What a row is about.
///
/// **A harness's row is the harness**, by its id: the five built-ins and every
/// harness an enabled Agent plugin declares (ADR-0030, *Agent*), so which of
/// them a machine is asked about is the harness list's to say rather than a
/// closed word list's here.
///
/// **One string on the wire**, the way it always was: `Sandbox`, `Git`, `Gh`,
/// `Wsl`, or the harness's id — and a built-in's id is the word its row was
/// called before a harness could be a plugin's, `Claude` to `Agy`, so a
/// built-in's row reads exactly as it did. A plugin's id is its uuid, which
/// none of the four words is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "typescript",
    derive(TS),
    ts(
        export_to = "types.ts",
        type = "\"Sandbox\" | \"Git\" | \"Gh\" | \"Wsl\" | AgentType"
    )
)]
pub enum Dependency {
    /// What a session is run inside: `bwrap` on Linux, the seatbelt on macOS,
    /// and on Windows the local account of Verkstead's own that a session runs
    /// as — a boundary that is an identity rather than a program, and one the
    /// wizard can make.
    Sandbox,

    /// Which is not optional: every Conversation is a branch and a worktree.
    Git,

    /// A harness, which a session needs one of.
    Harness(crate::AgentType),

    /// The one row that never gates, GitHub being a choice rather than a
    /// dependency — see the objective in ADR-0016.
    Gh,

    /// And the row that is no program at all: WSL, and the **Annex**
    /// Verkstead makes in it (ADR-0024). Drawn on Windows alone, unticked
    /// until WSL answers, and it never gates — a session on this machine
    /// needs none of it.
    Wsl,
}

impl Dependency {
    /// The word a row that is not a harness is said as.
    const WORDS: [(&'static str, Dependency); 4] = [
        ("Sandbox", Dependency::Sandbox),
        ("Git", Dependency::Git),
        ("Gh", Dependency::Gh),
        ("Wsl", Dependency::Wsl),
    ];

    /// The row as the wire says it.
    pub fn as_str(&self) -> &str {
        match self {
            Dependency::Harness(id) => id.as_str(),
            row => Dependency::WORDS
                .iter()
                .find(|(_, word)| word == row)
                .map(|(said, _)| *said)
                .expect("every row that is not a harness has a word"),
        }
    }

    /// And back again: one of the four words, or a harness's id.
    pub fn read(said: &str) -> Dependency {
        Dependency::WORDS
            .iter()
            .find(|(word, _)| *word == said)
            .map_or_else(
                || Dependency::Harness(crate::AgentType(said.to_owned().into())),
                |(_, row)| row.clone(),
            )
    }
}

impl Serialize for Dependency {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Dependency {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let said = String::deserialize(deserializer)?;

        Ok(Dependency::read(&said))
    }
}

/// And whether the machine has it.
///
/// Flat on the wire — `{"state": "Absent", "trouble": "…"}` — so the viewer
/// narrows on a field rather than unwrapping a variant name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state")]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum DependencyState {
    /// A session would find it, and this is the file it would run.
    ///
    /// **Which file it is, is the point.** A distribution's `claude` too old to
    /// connect, shadowing the current one the human installed under their own
    /// home, is a row that ticks either way and two entirely different
    /// programs — so a row that is there says which one it found.
    Present {
        /// The path the name resolved to on a session's `PATH`: the entry it
        /// was found in with the name on the end of it.
        ///
        /// Nothing on the sandbox row of the two platforms where a sandbox is
        /// no program to find — Apple's own, and the account a Windows session
        /// runs as. Every other present row has one.
        at: Option<String>,

        /// And the file that path finally lands on, where it is a link and the
        /// two are not the same file. Claude's native installer leaves
        /// `~/.local/bin/claude` pointing into its versions directory, and
        /// which version is about to run is the half worth reading.
        target: Option<String>,
    },

    /// It would not.
    Absent {
        /// What the machine said about it, where anything was said at all: the
        /// standard error of a `bwrap` that is installed and would not run,
        /// which is where an unprivileged user namespace that is switched off
        /// says so in its own words. Nothing where the answer was simply that
        /// no such program is on the sandbox's `PATH`.
        trouble: Option<String>,

        /// And where the name *was* seen, where it was seen somewhere a session
        /// cannot use it — see [`Seen`]. Nothing where it is on no `PATH` at
        /// all, which is a row with nothing to say beyond *install one*.
        seen: Option<Seen>,
    },

    /// It is not there, and this machine is part of the way to it: the WSL
    /// row's two middle states, each of them a row still to be ticked.
    Owed {
        /// What is still owed.
        owed: Owed,
    },

    /// It cannot be had on this machine as it stands, and no press here
    /// changes that: a row with the reason under it and no checkbox.
    Refused {
        /// Why, which the viewer words.
        barred: Barred,
    },
}

/// What a row that is part of the way there is still owed.
///
/// The WSL row's alone, and its wording is the viewer's, the way [`Seen`]'s
/// is: what is here is what the machine is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Owed {
    /// WSL is turned on and the restart that finishes turning it on is still
    /// to come. That is the human's to do, so the row goes to the hint screen.
    Restart,

    /// WSL answers and there is no Annex in it yet, which is Verkstead's to
    /// make — so the row starts ticked.
    Annex,
}

/// Why a row cannot be had on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Barred {
    /// The firmware has virtualization turned off, so WSL can start no
    /// machine. It is turned on in the firmware's own settings, never from
    /// here.
    Virtualization,
}

/// Where a program was seen that a session still cannot run.
///
/// The half of *absent* that is worth a sentence. A name is missing in five
/// ways that are not the same thing to do anything about, and a row saying only
/// *absent* would send somebody to install what they have already got: a
/// program on the server's own `PATH` and not on a session's is a shell profile
/// and a restart rather than an install, a `claude` that is the desktop app is
/// Claude Code already on the machine with no CLI on the end of its name, and
/// an `opencode` on the 1.x line is an install to replace rather than one to
/// start.
///
/// Flat on the wire — `{"seen": "Beyond", "at": "…"}` — the way
/// [`DependencyState`] is, so the viewer narrows on a field rather than
/// unwrapping a variant name. The wording is the viewer's own, like the install
/// commands beside it: what is here is what the machine is, and what to say
/// about it is the same four sentences on every Verkstead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "seen")]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Seen {
    /// On the `PATH` the *server* was started with, in a directory a session's
    /// own does not hold: an `/opt/foo/bin`, or one of the `/mnt/c/…` entries
    /// WSL appends. The program is on this machine and no session can open it.
    Beyond {
        /// Where it was seen, with the name on the end of it.
        at: String,
    },

    /// Where a session looks, and a link into somewhere a session cannot
    /// reach: an install under `/opt` that no sandbox binds.
    Leading {
        /// The link, on a `PATH` entry a session has.
        at: String,

        /// And what it points at, which is the part a session cannot open.
        target: String,
    },

    /// Where a session looks, and a link with nothing at the end of it — what
    /// an uninstall leaves behind.
    Dangling {
        /// The link that leads nowhere.
        at: String,
    },

    /// Where a session looks, and the file there is Claude Code's **desktop
    /// app** rather than the CLI: a program that really is there and really
    /// would run, and that a session handed it exits from without printing
    /// anything.
    ///
    /// The desktop app includes Claude Code and has no CLI on the end of that
    /// name, so what is wanted is the CLI installed beside it — which is the
    /// row's own instruction, unchanged. What is here is the file, and the
    /// sentence saying which of the two it is, is the viewer's like the rest.
    Desktop {
        /// The desktop app, where the name resolved.
        at: String,
    },

    /// Where a session looks, and the program there is a release Verkstead
    /// cannot run a session on: an opencode on the 1.x line, which the port to
    /// opencode 2 left behind.
    ///
    /// **The one row whose tick is a question about a version.** Every other
    /// answer here is a program found or not found; this one is found, runs,
    /// and is the wrong line — the launch, the store, the login and the idle reading
    /// are all opencode 2's now — so a row that ticked on it would be a wizard
    /// saying this machine was set up for work the first press refuses. See
    /// `releases`, where the release is read, and ADR-0011's *which release the
    /// binary is*.
    ///
    /// What is here is the file and what it answered; the sentence is the
    /// viewer's, like the rest, and what to do about it is the row's own
    /// instruction underneath — the install that replaces it.
    TooOld {
        /// Where the name resolved, which is the install to be replaced.
        at: String,

        /// And the release it answered with, as it said it: `1.19.6`.
        version: String,
    },
}

/// One account this machine already has, offered as the Agent Profile it would
/// be saved as.
///
/// **Found rather than configured.** The server looks in its own home for the
/// shapes a session mounts an account from, so what is here is an account some
/// agent wrote there by being logged into once. At most one per harness, each
/// shape being a fixed path under a home — which is the same fact an unnamed
/// Profile's uniqueness is per harness for.
///
/// **And it is the whole account**, in the shape the profile form sends one:
/// the wizard saves a ticked row by handing it straight back to the profile
/// create, with no name and the models its harness declares, rather
/// than by naming paths of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct AccountView {
    /// What was found, ready to be saved as it stands.
    pub account: crate::ProfileAccount,

    /// And whether the harness that runs it is on this machine — the same
    /// answer that harness's [`Dependency`] row carries, so a row is offered
    /// ticked or drawn greyed without the viewer pairing the two lists up. An
    /// account whose binary is missing is not one to make a Profile of yet.
    pub harness: bool,
}

/// Whether each of the wizard's three steps stands met, read at the moment the
/// endpoint is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct StepsView {
    /// A sandbox, `git`, and at least one harness: a built-in, or one an
    /// enabled Agent plugin declares.
    pub dependencies: bool,

    /// At least one Agent Profile, however it was made — a **mirror** of a
    /// member's among them, whose account is fetched from the device it is at
    /// home on before every launch (ADR-0020, *Shared Profiles*). What the step
    /// asks is whether there is an account for a session to run under, and one
    /// of those is.
    pub accounts: bool,

    /// And a git author: both halves of one, because that is what git asks for.
    /// The GitHub token is not in this — see ADR-0016.
    pub git: bool,
}

/// The install run as a whole: what it is doing, and how far it has got.
///
/// **One run at a time, and it is this server's.** The wizard's first step is
/// ticked and pressed, and what that press starts is a sequence of commands —
/// the elevated batch that installs this distribution's packages, and a vendor
/// installer for each row no package manager carries. This is what the install
/// screen is drawn from while they run: a status line, a bar, and the Cancel
/// beside it.
///
/// **The rows say the rest.** Which row is installing and which one failed is
/// on the row — see [`InstallState`] — because that is where the human is
/// looking for it. What is here is the run's own half: what it is about at this
/// moment, and how much of it is behind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RunView {
    /// What the status line is about — see [`RunPhase`].
    pub phase: RunPhase,

    /// And the line itself, in words: *Waiting for the password dialog on
    /// ada-box*, *Installing bubblewrap, git*, and what the run came to once it
    /// is over.
    ///
    /// Written by the server rather than composed by the viewer, unlike every
    /// other sentence about this step: the words name this machine and the
    /// packages this distribution calls them, neither of which the viewer
    /// knows.
    pub status: String,

    /// How many of the ticked rows are behind the run, whether they were
    /// installed, refused or skipped.
    pub done: u32,

    /// And how many were ticked, which is what `done` is out of.
    pub total: u32,

    /// Whether Cancel has been pressed and the unit under way has not finished
    /// yet.
    ///
    /// A press cannot stop a package manager that is already running — a
    /// half-installed machine is worse than a fully installed one — so what
    /// Cancel does is skip what has not started. This is the window between the
    /// press and the run reaching that point.
    pub cancelling: bool,
}

/// What the status line is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum RunPhase {
    /// A password dialog is up on the machine Verkstead is running on, and
    /// nothing else can happen until somebody answers it.
    ///
    /// Its own phase because of who is reading it: the human may be on a phone
    /// on the tailnet, and a wizard that sat saying *installing* while a dialog
    /// waited on a screen in another room would be a wizard that looked stuck.
    /// The status line names the machine for that reason.
    Asking,

    /// Something is being installed.
    Installing,

    /// The run is over: everything ticked is either installed or on the hint
    /// screen with a reason under it.
    Done,
}

/// The press that starts one: the rows that were ticked.
///
/// Every one of them is a row the reading said was absent. A row that is
/// present is not offered a checkbox to tick, and one this machine cannot
/// install is not known in advance — what cannot be done is reported by the run
/// rather than refused at the door, because what Verkstead can install is a fact
/// about the distribution rather than about the row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct InstallPress {
    /// What to install, in any order: the run puts them in its own.
    pub dependencies: Vec<Dependency>,
}

/// What this machine can offer the git step, for each field Verkstead has not
/// been told yet.
///
/// **Its own read, beside [`OnboardingView`] rather than in it.** The reading
/// above is probed every ten seconds while a step is unmet and again by the
/// workbench's own gate on every start, and neither of those has any business
/// running `git config` — or handing a GitHub token to a page that is drawing
/// a sidebar. This is asked for once, by the step that has the fields, and
/// only while they are still empty.
///
/// **Found rather than configured, and only where nothing is configured.** A
/// value Verkstead already holds is what the field shows, so it is not
/// prefilled over: what is here is what the machine could tell a Verkstead
/// that has been told nothing. A field nothing answered for is absent, which
/// is a field that stays empty until somebody types in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PrefillView {
    /// Who the machine's own git commits are by.
    pub name: Option<Prefilled>,

    /// And what address they carry.
    pub email: Option<Prefilled>,

    /// And a GitHub token this machine is already holding somewhere — which is
    /// the one optional field of the three, GitHub being a choice.
    pub token: Option<Prefilled>,
}

/// One field's prefill: what was found, and where.
///
/// The source travels with the value because the human is being asked to
/// confirm something they did not type: a name off a `git config` and a token
/// out of an environment variable are two different things to be sure about,
/// and a field that only showed the value would be asking them to trust it
/// blind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Prefilled {
    pub value: String,
    pub source: Source,
}

/// And where a prefill came from.
///
/// Four values rather than a variable name carried as a string: the wording
/// around each of them is the viewer's, the way the install commands are, and
/// which environment variable answered is part of what there is to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Source {
    /// `git config --global`, run by the server as whoever it is.
    GitConfig,

    /// `GH_TOKEN` in the server's own environment, which is where a token
    /// meant for everything on this machine is usually put.
    GhToken,

    /// And `GITHUB_TOKEN`, where `GH_TOKEN` said nothing.
    GithubToken,

    /// And the login the host's own `gh` is holding — `gh auth token`, asked
    /// last because it is the one of the three that is a process.
    HostGh,
}

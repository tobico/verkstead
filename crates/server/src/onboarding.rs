//! Whether this Verkstead can do anything yet: the objective, the probes it is
//! answered by, and the mode a server that cannot enters at startup.
//!
//! **The objective is three things** (ADR-0016): a sandbox, `git` and at least
//! one harness present, a built-in or one an enabled Agent plugin declares; at
//! least one Agent Profile; a git author.
//! The GitHub token is not among them — GitHub may not be in use at all, while
//! git is not optional and its author is what git asks for.
//!
//! **The verdict is reached once, at startup**, and what it settles is the
//! mode: a server short of the objective is a server whose every URL is the
//! wizard until the wizard finishes. It never re-enters inside a run. Deleting
//! the last Profile mid-run leaves the mode where it was, and the step beside
//! it reading unmet — which is the decision rather than a gap in it: a page
//! that came back over work somebody has is what a live predicate would give
//! them, and the settings page's own empty state is where a Profile that has
//! gone is said. See [`Mode`].
//!
//! **Everything else is probed on every read.** The probes are a `PATH` walked,
//! one `bwrap` run, one `xcode-select` asked, a home looked in and a settings
//! file read, and probing on read is what leaves nothing running while nobody
//! is looking: the wizard re-reads while a step is unmet, so an install that
//! lands is ticked within ten seconds of landing, an account that appears is
//! offered as quickly, and a closed workbench asks the machine nothing at all.
//!
//! **Present means a session would find it.** A session resolves its binaries
//! on the `PATH` inside the Sandbox, so every probe here resolves on that same
//! list — [`crate::sandbox::machine_path`], walked by that module's own lookup.
//! That list is composed out of the `PATH` the server itself was started with,
//! read once at startup and shared with the sandbox builder, so a row and a
//! session cannot come to disagree: a harness found somewhere no session looks
//! would be a row that ticked and a session that could not start, which is
//! exactly the failure the wizard exists to move forward in time. The names are
//! [`crate::sandbox::programs`]'s, which is the harness names
//! [`crate::sessions::binary`] gives with `git` and `gh` beside them: what a row
//! is about is a program a session is launched as or reaches for, and every one
//! of them is followed into its install by the sandbox and by the probe alike —
//! see [`crate::sandbox::opened`]. So a name that is a link into somewhere no
//! session can reach reads absent here, a row promising a session that starts
//! rather than a file that happens to be on a list.
//!
//! **A row says where, and not only whether.** Which `claude` a session found
//! is the whole of what this is for: a distribution's, too old to connect, and
//! the current one under `~/.local/bin` are the same tick and two different
//! programs, so a row that is there carries the path it resolved to and the
//! file that path lands on. And a row that is *not* there says where the name
//! was seen, where it was seen at all — on an entry of the server's own `PATH`
//! that the composing dropped, or at the end of a link a session could not
//! follow. Both of those are a `PATH` to fix rather than a program to install.
//! See [`crate::sandbox::standing`], which decides all four, and
//! [`Machine::looks_in`], which is the list a session searches put in front of
//! whoever is reading the row.
//!
//! **The accounts are found in the server's own home**, which is where an
//! agent that has been logged into once wrote one. What a shape is made of is
//! [`crate::sandbox::account_in_home`]'s — the same list a session's account is
//! mounted from — so a home holds at most one account per harness, and each is
//! offered as the Profile the wizard would save it as. Which home that is, is
//! the platform's: `$HOME` on the two Unixes and `%USERPROFILE%` on Windows,
//! read the one way [`crate::platform::home_dir`] reads it.
//!
//! **The sandbox row is a run rather than a lookup** on Linux, because a
//! `bwrap` that is installed is not yet a `bwrap` that works: unprivileged user
//! namespaces can be switched off, and an AppImage cannot carry one. So the row
//! runs the most trivial sandbox there is and keeps what the failure said. On
//! macOS `sandbox-exec` is on every Mac and the row ticks; and on Windows a
//! session's boundary is an identity rather than a program, so the row is the
//! local account this Data Directory's sessions run as — resolved on the
//! machine at every read, and gating the step, because a server without one
//! starts no session at all. See [`Machine::session_account`].
//!
//! **The git step's prefills are a read apart.** What `git config --global`
//! says the machine commits as, and whatever GitHub token it is already
//! holding, are asked for by the step that has those fields rather than
//! carried on every reading — see [`Onboarding::prefill`]. Two processes and
//! an environment read are not something to run every ten seconds while
//! somebody waits for an install, and a token is not something to hand a page
//! that is drawing a sidebar.
//!
//! **And one thing here is done rather than read**: installing what the first
//! step is missing. The human ticks the absent rows they want and presses Next
//! once, and what that starts is a sequence of commands raised through the
//! [`crate::remote::Elevate`] handle the desktop app hands the server — see
//! [`install`], which is the whole of the run. It is still nothing written
//! down: a run belongs to the life of this server, and the rows under it go on
//! being probed at every read, which is what says a row that was installing has
//! landed.
//!
//! **All of it follows [`crate::platform`]'s discipline**: the platform is a
//! value rather than a `cfg`, and the machine is a set of values read at the
//! edge and passed down — see [`Machine`]. That is what leaves every arm,
//! including the two this runner will never be, a unit test on this one.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use sqlx::SqlitePool;
use tokio::sync::OnceCell;
use verkstead_render::{
    AccountView, AppControl, Barred, Dependency, DependencyState, DependencyView, Distro,
    InstallState, OnboardingView, Owed, PrefillView, Prefilled, RunView, Seen, Source, StepsView,
};

use crate::annex::{self, Backend};
use crate::platform::{Environment, Platform, hostname};
use crate::remote::Elevate;
use crate::settings::Settings;
use crate::unseen::Unseen;
use crate::{profiles, releases, sandbox, sessions, store};

mod install;

pub(crate) use install::Refusal;

/// Where a Linux machine says which distribution it is.
///
/// The one file, rather than the several a distribution may also have: it is
/// what systemd standardised and what every distribution the wizard writes a
/// command for ships.
const OS_RELEASE: &str = "/etc/os-release";

/// And what a Mac says which Mac it is with: Apple's own `sysctl`, at the path
/// every Mac keeps it.
///
/// **Named in full rather than resolved.** What a session searches is the
/// machine's own `PATH`, which is somebody's to arrange; what this asks about
/// is the hardware, and the program that answers for it is Apple's own and has
/// been at this path since long before any Mac Verkstead runs on.
const SYSCTL: &str = "/usr/sbin/sysctl";

/// The one thing it is asked, which is whether this Mac's processor is Apple's.
///
/// **It answers for the Mac rather than for the process.** A universal binary
/// translated by Rosetta is an x86_64 process on an Apple-silicon Mac, and
/// `uname -m` in it says `x86_64` — while Homebrew's prefix on that machine is
/// still `/opt/homebrew` and its formulae still have bottles. So the question
/// is put to the hardware, and the architecture this server was built for is
/// read nowhere.
const ARM64: &str = "hw.optional.arm64";

/// What the sandbox row runs on Linux: a mount namespace holding the machine
/// read-only, running the one program every machine really has.
///
/// The smallest thing that is a sandbox. What it proves is not that this
/// argument vector works but that `bwrap` can make a namespace at all, which is
/// the thing a machine with unprivileged user namespaces switched off cannot
/// do.
///
/// **`/bin/sh` because it is the one path a Linux is obliged to have.** POSIX
/// names it and every distribution honours it — NixOS keeps `sh` there and
/// nothing else, which is exactly the case a `/bin/true` got wrong: a machine
/// with a working `bwrap` answered `execvp /bin/true: No such file or
/// directory`, and the row it drew held the wizard on a dependency the human
/// had already installed. `-c :` is the shell's own do-nothing, so what is run
/// inside the namespace is still nothing at all.
const TRIVIALLY: &[&str] = &["--ro-bind", "/", "/", SHELL, "-c", ":"];

/// The program run inside it, which is the half of that vector that is a claim
/// about the machine rather than about `bwrap`.
///
/// Its own constant so that the claim can be asked of a real machine — see
/// `what_the_sandbox_row_runs_inside_is_a_program_this_machine_has`, which is
/// the test a stub `bwrap` cannot be.
const SHELL: &str = "/bin/sh";

/// The program the Linux sandbox row is about.
const BWRAP: &str = "bwrap";

/// The program the Mac's `git` row asks whether Apple's command line tools are
/// installed.
///
/// **Asked instead of the `git` it is about.** Every Mac has a `/usr/bin/git`,
/// and without the tools behind it that file is a stub whose whole behaviour is
/// to open Apple's install dialog and exit — so running it to find out is
/// opening that dialog on a machine nobody is standing at, every ten seconds
/// the wizard re-probes. This is the program that answers the same question and
/// opens nothing. See [`Machine::command_line_tools`].
const XCODE_SELECT: &str = "xcode-select";

/// The one thing it is asked, which prints the tools' own directory.
///
/// Its own constant so that the claim can be asked of a real machine — see
/// `what_the_git_row_asks_about_the_tools_is_a_question_this_machine_answers`,
/// which is the test a stub `xcode-select` cannot be.
const PRINTED: &str = "-p";

/// The `git` Apple ships, which is the one a Mac has whether anybody installed
/// anything or not.
///
/// **Read as three components rather than as the one path**, the way the
/// sandbox module reads Claude Code's desktop app by the directory it stands
/// in: what a path *is* is a question about its components, and a shape is a
/// thing a stated machine can have — a fixture's `usr/bin/git` under a
/// temporary directory is the same file this is about, and on the machine the
/// shape sits at the root.
const APPLES_GIT: &str = "usr/bin/git";

/// What the `git` row says on a Mac with no `xcode-select` on the `PATH` to
/// ask.
///
/// An unanswered question is not a yes: the file a session would run is Apple's
/// stub either way, so what the row can say is that it could not find out
/// rather than that the tools are missing.
const NO_XCODE_SELECT: &str = "The git a session would run is the stub Apple ships under \
     /usr/bin, and there's no xcode-select on this machine's PATH to ask whether the command \
     line tools behind it are installed.";

/// What a stated machine is called, which is a name nobody's box has: what
/// a test asserts about is what the server made of what it was told, and a
/// hostname read off the box the suite is on would be a golden fixture nobody
/// could commit.
const STATED: &str = "a-machine";

/// What this machine says about [`ARM64`], where it is a machine with an
/// opinion — which is a Mac and nothing else.
///
/// Read at the edge with everything else about the machine — see
/// [`Machine::here`] — and never again: which processor a Mac has is not a
/// thing that changes under a running server.
///
/// **Nothing is run anywhere but a Mac.** The OID is Apple's, and a `sysctl`
/// on a Linux is a different program answering different questions; the other
/// two platforms say nothing here and are the two Macs' opposite in
/// [`distro`], where saying nothing is what an Intel Mac says.
fn sysctl(platform: Platform) -> Option<String> {
    if platform != Platform::MacOs {
        return None;
    }

    let run = Command::new(SYSCTL)
        .arg("-n")
        .arg(ARM64)
        .stdin(Stdio::null())
        .output()
        .ok()?;

    // An Intel Mac has no such OID: `sysctl` exits non-zero and complains on
    // standard error, which is the same answer as a zero and is read as one.
    run.status
        .success()
        .then(|| String::from_utf8_lossy(&run.stdout).into_owned())
}

/// One row of the dependencies step, as this server works with it: the wire's
/// [`Dependency`] with a harness held by its [`store::AgentType`], which is a
/// value as cheap to pass around as the closed list it replaced.
///
/// **A harness's row is the harness**, the built-ins in the order
/// [`crate::harness::every`] lists them and after them the harnesses this
/// server's enabled Agent plugins declare (ADR-0030, *Agent*). Each is probed
/// under the program a session of it is launched as. The built-ins' names are
/// the sandbox module's too — [`sandbox::programs`], which holds those five with
/// the `git` and `gh` a row is drawn for beside them — because what is done with
/// a name is that module's: every name here is followed into its install and
/// granted where that install is the human's own. What holds the two lists
/// together is
/// `every_name_the_wizard_has_a_row_for_is_a_name_a_session_is_followed_into`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Row {
    Sandbox,
    Git,
    Harness(store::AgentType),
    Gh,
    Wsl,
}

impl Row {
    pub(crate) const CLAUDE: Row = Row::Harness(store::AgentType::CLAUDE);
    #[cfg(test)]
    pub(crate) const CODEX: Row = Row::Harness(store::AgentType::CODEX);
    pub(crate) const GROK: Row = Row::Harness(store::AgentType::GROK);
    pub(crate) const OPENCODE: Row = Row::Harness(store::AgentType::OPENCODE);
    pub(crate) const AGY: Row = Row::Harness(store::AgentType::AGY);

    /// The row a reading or a press names.
    pub(crate) fn of(dependency: &Dependency) -> Row {
        match dependency {
            Dependency::Sandbox => Row::Sandbox,
            Dependency::Git => Row::Git,
            Dependency::Harness(id) => Row::Harness(profiles::stored(id)),
            Dependency::Gh => Row::Gh,
            Dependency::Wsl => Row::Wsl,
        }
    }

    /// And as the wire says it.
    pub(crate) fn shown(self) -> Dependency {
        match self {
            Row::Sandbox => Dependency::Sandbox,
            Row::Git => Dependency::Git,
            Row::Harness(id) => Dependency::Harness(profiles::agent_type(id)),
            Row::Gh => Dependency::Gh,
            Row::Wsl => Dependency::Wsl,
        }
    }

    /// The harness a plugin declares, where this row is one: a harness that is
    /// not built into this binary, which the install run installs with the
    /// commands its manifest declares — see [`install`].
    pub(crate) fn plugged(self) -> Option<store::AgentType> {
        match self {
            Row::Harness(id) if id.built_in().is_none() => Some(id),
            _ => None,
        }
    }
}

impl From<Dependency> for Row {
    fn from(dependency: Dependency) -> Row {
        Row::of(&dependency)
    }
}

/// Every harness a row is drawn for, in the order they are drawn: the
/// built-ins, and then `plugged`.
fn harnesses(plugged: &[store::AgentType]) -> impl Iterator<Item = store::AgentType> + '_ {
    crate::harness::every()
        .map(|(agent_type, _)| agent_type)
        .chain(plugged.iter().copied())
}

/// The machine the probes are made against: whose rules a name is read by,
/// where a session would look for one, and what this box calls itself.
///
/// A value rather than a set of reads, for the reason [`crate::platform`] holds
/// one: the environment is read once, at the edge, and every arm below is then
/// a function of what was read. That is what lets the Windows lookup and each
/// distribution's mapping be asked about on the Linux runner, without a test
/// mutating a process environment its neighbours are sharing.
#[derive(Debug, Clone)]
pub struct Machine {
    /// Whose rules a name is read by, and which sandbox row this is.
    platform: Platform,

    /// The `PATH` a session resolves its binaries on — the machine's own half
    /// of it, which is the half a human installs anything into.
    ///
    /// **`None` on the machine this server is running on**, where it is
    /// composed afresh at every read instead: an install that landed inside
    /// this run has grown `session_path` — see [`sandbox::installed_into`] —
    /// and a value held here since startup would be the wizard going on saying
    /// a row is absent after the install that filled it. A stated machine is a
    /// test's own word and holds whatever it was told.
    path: Option<OsString>,

    /// And the `PATH` the server itself was started with, which the one above
    /// was composed out of.
    ///
    /// What it answers is *where was it then*: a `claude` in a directory the
    /// composing dropped is a program on this machine that no session can open,
    /// and a row that said only *absent* would send somebody to install what
    /// they already have. See [`sandbox::standing`], which is where the two
    /// lists are read against each other, and [`Seen`], which is what a row
    /// carries about it.
    servers: OsString,

    /// And `%PATHEXT%`, which is what says a name is a program on the one
    /// platform where a bare one is not. Nothing on the two Unixes reads it.
    pathext: Option<OsString>,

    /// What `/etc/os-release` said, where the machine keeps one — the whole
    /// file, because which line answers is [`distro`]'s business rather than
    /// the reading's.
    os_release: Option<String>,

    /// And what `sysctl` said [`ARM64`] was, on the platform that is asked —
    /// what was printed rather than what it means, for the reason the file
    /// above is held whole: which Mac that makes this is [`distro`]'s business.
    ///
    /// `None` is a machine that said nothing, which is an Intel Mac, either of
    /// the other two platforms, and every stated machine a suite has not said
    /// otherwise about.
    arm64: Option<String>,

    /// And the home of whoever is running this server, which is where the
    /// accounts are looked for. Whichever variable the platform keeps it in —
    /// see [`crate::platform::home_dir`] — and `None` on a machine that names
    /// none, which is a machine with no account to be found.
    home: Option<PathBuf>,

    /// And what whoever is running this server is called, which is the one
    /// thing an install run needs that is neither a directory nor a program:
    /// Homebrew's prefix is made by an elevated step and handed to this name —
    /// see [`install`].
    user: Option<String>,

    /// And the two variables a GitHub token is prefilled out of, in the order
    /// `gh` itself reads them: `GH_TOKEN` and then `GITHUB_TOKEN`. Read at the
    /// edge with everything else here, so the arm that prefers one to the other
    /// is a unit test rather than a process environment a suite has to mutate.
    gh_token: Option<String>,
    github_token: Option<String>,

    /// And what this box calls itself, which is the one thing here that is
    /// neither a probe nor a setting: it is what the install run's status line
    /// names while a password dialog is up — see [`install`] — and what the
    /// wizard's rail says it is reading, as [`OnboardingView::machine`].
    ///
    /// Stated like everything else rather than read where it is wanted, and for
    /// the same reason: a status line that had this box's own hostname in it
    /// would be a golden fixture that read differently on every machine.
    hostname: String,

    /// The Data Directory this server keeps, which is what the account a
    /// Windows session runs as is named after — see
    /// [`sandbox::account::named`], and [`Machine::session_account`], which is
    /// the sandbox row on that platform.
    ///
    /// Put on here rather than read where it is wanted because it is the same
    /// directory twice over: the name the row is probed under, and the
    /// `--data-dir` the elevated verb that makes one is run with. `None` is a
    /// machine nothing told, which is every stated one a suite has not pointed
    /// at a directory.
    data_dir: Option<PathBuf>,

    /// And the image this server is running, which is the program that verb is
    /// a verb of.
    ///
    /// Read off the process on the machine this server is on and stated
    /// otherwise, for the reason the hostname is: a command a suite asserts the
    /// words of cannot have the test harness's own path in it. `None` is a
    /// process that cannot say what it is running, which is a machine the
    /// account cannot be made on from here.
    verkstead: Option<PathBuf>,

    /// And the box an **Annex** would run in on this machine, which is what
    /// the WSL row is probed through — see [`annex::Backend`].
    ///
    /// WSL on the Windows this server is running on, and nothing anywhere
    /// else: no other platform has a backend yet. A stated machine has what
    /// its suite stood it up with.
    annex: Option<Arc<dyn Backend>>,

    /// And whether Smart App Control is on, which is the one thing a reading of
    /// this machine says that is not a thing to install — see
    /// [`crate::app_control`].
    ///
    /// **Read afresh at every read on the machine this server is running on**,
    /// the way the `PATH` above is and for the same reason: this is the one
    /// state Verkstead asks the human to go and change, so a value held here
    /// since startup would be the settings page going on saying a session
    /// cannot run what it builds after they had turned the setting off on the
    /// strength of its saying so. One registry read, which is what makes that
    /// affordable where the `PATH`'s walk is put on a thread. A stated machine
    /// is a suite's own word and holds whatever it was told, which is what lets
    /// all three surfaces be asserted on a runner with no such policy to read.
    app_control: AppControlSaid,
}

/// Whether a machine's Smart App Control state is read off the machine or
/// stated — [`Machine::path`]'s shape said in two words rather than as an
/// `Option` inside an `Option`.
#[derive(Debug, Clone, Copy)]
enum AppControlSaid {
    /// Read off this machine, at the moment it is asked for — see
    /// [`crate::app_control::of_this_machine`].
    Read,

    /// What a suite stood this machine up saying, and nothing read. `None` is a
    /// machine with nothing to warn about, which is every Unix and every
    /// Windows box the setting is off on.
    Stated(Option<AppControl>),
}

impl Machine {
    /// The machine this server is running on: the one read of it, made where a
    /// router is stood up and passed down from there.
    ///
    /// **With no `PATH` of its own held**, which is the one thing this has that
    /// a stated machine has not: what a session searches is composed at every
    /// read instead, so that a directory an install landed in inside this run
    /// is on the very next probe — see [`Machine::path`].
    pub fn here() -> Machine {
        Machine::of(
            Platform::HERE,
            None,
            sandbox::servers_path(),
            std::env::var_os("PATHEXT"),
            std::fs::read_to_string(OS_RELEASE).ok(),
            &Environment::of_the_process(),
            hostname(),
        )
        // And the image this process is running, which is the program the
        // elevated verb that makes a Windows session account belongs to — see
        // [`Machine::verkstead`]. `None` where the process cannot say, which
        // [`crate::sandbox::Executable::of_the_server`] logs about at startup
        // for the other thing it costs.
        .running(std::env::current_exe().ok())
        // And which Mac this is, where it is one — the one read here that is a
        // command rather than a file or a variable.
        .arm64(sysctl(Platform::HERE))
        // And the box an Annex would run in, on the one platform there is a
        // way of having one.
        .annexing(
            (Platform::HERE == Platform::Windows)
                .then(|| Arc::new(annex::wsl::Wsl::here()) as Arc<dyn Backend>),
        )
        // And whether Smart App Control is on, asked at every read rather than
        // held from here: the human turns that setting off on the strength of
        // what Verkstead said about it, and a reading held since startup would
        // go on saying the old thing until this server was restarted — see
        // [`crate::app_control`], and [`Machine::path`], whose reason is the
        // same one.
        .reading_app_control()
    }

    /// A machine stated rather than read, which is what a test stands a server
    /// up over.
    ///
    /// The whole of what a probe can see, so a suite can put every platform,
    /// every distribution and a `bwrap` that will not run in front of the same
    /// code the served router runs — see [`crate::router_onboarding`], which is
    /// the same seam [`crate::remote::Tailscale::running`] is for the machine's
    /// Tailscale.
    pub fn stated(
        platform: Platform,
        path: OsString,
        servers: OsString,
        pathext: Option<OsString>,
        os_release: Option<String>,
        env: &Environment,
    ) -> Machine {
        Machine::of(
            platform,
            Some(path),
            servers,
            pathext,
            os_release,
            env,
            STATED.to_owned(),
        )
    }

    /// The same, called something in particular — which is what the one
    /// sentence that names this machine reads: the status line of an install
    /// run, while a password dialog is up on its screen.
    pub fn called(self, hostname: String) -> Machine {
        Machine { hostname, ..self }
    }

    /// And the same again, keeping its Data Directory at `data_dir`.
    ///
    /// Said here rather than passed to [`Machine::here`], because the directory
    /// is settled where a router is built and the machine is read before that —
    /// see [`crate::routed`], which is the one caller that is not a suite. What
    /// it answers is the Windows sandbox row: an account is named after the
    /// Data Directory whose sessions run as it.
    pub fn against(self, data_dir: &Path) -> Machine {
        Machine {
            data_dir: Some(data_dir.to_owned()),
            ..self
        }
    }

    /// And running `verkstead`, which is the image the elevated verb that makes
    /// that account is a verb of — see [`Machine::verkstead`].
    pub fn running(self, verkstead: Option<PathBuf>) -> Machine {
        Machine { verkstead, ..self }
    }

    /// And the same, having heard `said` from `sysctl` about [`ARM64`], which
    /// is what tells the two Macs apart — see [`distro`].
    ///
    /// Said here rather than passed to [`Machine::stated`] for the reason the
    /// hostname and the Data Directory are: it is one fact about one platform,
    /// and every suite that states a Linux or a Windows would be carrying a
    /// `None` through it for nothing.
    pub fn arm64(self, said: Option<String>) -> Machine {
        Machine {
            arm64: said,
            ..self
        }
    }

    /// And the same, with `annex` as the box an Annex would run in — see
    /// [`Machine::annex`].
    pub fn annexing(self, annex: Option<Arc<dyn Backend>>) -> Machine {
        Machine { annex, ..self }
    }

    /// And the same, with `said` standing in for what the machine's
    /// code-integrity policy says about Smart App Control — see
    /// [`crate::app_control`].
    ///
    /// A suite's own word, which stands instead of a read rather than beside
    /// one: the real answer is one registry value on a machine nobody's runner
    /// is standing on, and this is what lets all three surfaces be asserted
    /// anyway.
    ///
    /// Said here rather than passed to [`Machine::stated`] for the reason
    /// [`Machine::arm64`] is: it is one fact about one platform, and every
    /// suite that states a Linux or a Mac would be carrying a `None` through it
    /// for nothing.
    pub fn guarded(self, said: Option<AppControl>) -> Machine {
        Machine {
            app_control: AppControlSaid::Stated(said),
            ..self
        }
    }

    /// And the same, reading Smart App Control off this machine at every read
    /// rather than holding what it says now — which is what [`Machine::here`]
    /// wants and no stated machine does.
    fn reading_app_control(self) -> Machine {
        Machine {
            app_control: AppControlSaid::Read,
            ..self
        }
    }

    /// The two ways of making one, said once: a `PATH` a caller stated, or none
    /// at all for the machine that composes its own.
    #[allow(clippy::too_many_arguments)]
    fn of(
        platform: Platform,
        path: Option<OsString>,
        servers: OsString,
        pathext: Option<OsString>,
        os_release: Option<String>,
        env: &Environment,
        hostname: String,
    ) -> Machine {
        Machine {
            platform,
            path,
            servers,
            pathext,
            os_release,
            // Read here rather than taken as a path, because which variable
            // holds it is one of the things this platform decides: a `HOME` on
            // a Windows machine was set by somebody's shell, and the account
            // the wizard is looking for is under the profile.
            home: crate::platform::home_dir(platform, env),
            user: env.user.clone(),
            gh_token: env.gh_token.clone(),
            github_token: env.github_token.clone(),
            hostname,
            data_dir: None,
            verkstead: None,
            arm64: None,
            annex: None,
            app_control: AppControlSaid::Stated(None),
        }
    }

    /// The same, composing its `PATH` the way the machine this server is
    /// running on does rather than holding the one it was stated.
    ///
    /// **What a test about an install *landing* needs.** A stated machine's
    /// `PATH` is a test's own word and stands still, which is what every probe
    /// suite wants; a machine a run has installed on has one that moves, the
    /// directory the installer wrote into having been added to `session_path`
    /// mid-run. This is the one and the other: a stated platform, distribution
    /// and home, over the `PATH` [`sandbox::machine_path`] composes now. See
    /// `tests/vendor_installers.rs`, the one caller.
    pub fn composing(self) -> Machine {
        Machine { path: None, ..self }
    }

    /// What this machine calls itself.
    fn hostname(&self) -> &str {
        &self.hostname
    }

    /// And the home of whoever runs this server, which is where a vendor's own
    /// installer lands what it installs — see [`install`].
    fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// And what that user is called, which is who an elevated step hands
    /// Homebrew's prefix to — `None` on a machine whose environment names
    /// nobody.
    fn user(&self) -> Option<&str> {
        self.user.as_deref()
    }

    /// And the Data Directory whose sessions the Windows account belongs to —
    /// see the field, and [`install`], which runs the verb that makes one.
    fn data_dir(&self) -> Option<&Path> {
        self.data_dir.as_deref()
    }

    /// And the image that verb is a verb of.
    fn verkstead(&self) -> Option<&Path> {
        self.verkstead.as_deref()
    }

    /// And whether Smart App Control is on, which the wizard's machine step and
    /// the settings page's Sandbox section both say — see
    /// [`crate::app_control`], and [`crate::ui`], which is the second of them.
    ///
    /// Asked of the machine here rather than answered off something held, on
    /// the machine this server is running on: both surfaces are read long after
    /// startup, and the setting is the one thing on this reading that the human
    /// is being told to go and change.
    pub(crate) fn app_control(&self) -> Option<AppControl> {
        match self.app_control {
            AppControlSaid::Read => crate::app_control::of_this_machine(),
            AppControlSaid::Stated(said) => said,
        }
    }

    /// And the box an Annex would run in, on a Windows machine that has a way
    /// of having one — which is the whole of where the WSL row is drawn.
    fn annex(&self) -> Option<&dyn Backend> {
        self.annex
            .as_deref()
            .filter(|_| self.platform == Platform::Windows)
    }

    /// And which of the wizard's nine tabs it is, which is also which package
    /// manager an install run raises — see [`install`].
    fn distro(&self) -> Distro {
        distro(
            self.platform,
            self.os_release.as_deref(),
            self.arm64.as_deref(),
        )
    }

    /// Everything a reading of this machine asks it, made in one hop off the
    /// runtime: the rows, and the accounts whose harnesses those rows are.
    fn probed(&self, plugged: &[store::AgentType], unticked: &[store::AgentType]) -> Probed {
        let dependencies = self.rows_with(plugged, unticked);
        let accounts = self.accounts(&dependencies);

        Probed {
            dependencies,
            path: self.looks_in(),
            accounts,
        }
    }

    /// Every row of the dependencies step, in the order it is drawn: the
    /// sandbox, `git`, the five built-in harnesses, `gh`, and WSL on Windows.
    ///
    /// Blocks: a `PATH` walk apiece, one `bwrap` run on Linux, one
    /// `xcode-select` on a Mac whose `git` is Apple's, and one
    /// `opencode --version` where there is an `opencode` to ask.
    ///
    /// Reachable from outside the crate because one row is a question about the
    /// machine that no router can be stood up to ask: the Windows sandbox row
    /// is the account a Data Directory's sessions run as, and the Data
    /// Directory a suite wants to ask about is the machine's real one — which
    /// is not a directory to stand a server over. See
    /// `tests/suite/account_windows.rs`.
    pub fn rows(&self) -> Vec<DependencyView> {
        self.rows_with(&[], &[])
    }

    /// The same, with a row for each of `plugged` after the built-ins: the
    /// harnesses this server's enabled Agent plugins declare, each probed by
    /// the binary its manifest names, the way the five are. And none for a
    /// built-in of `unticked`, whose plugin is as disabled as a plugin left
    /// out of `plugged` — see [`profiles::unticked`].
    fn rows_with(
        &self,
        plugged: &[store::AgentType],
        unticked: &[store::AgentType],
    ) -> Vec<DependencyView> {
        let mut rows = vec![row(Row::Sandbox, self.sandbox())];

        rows.push(row(Row::Git, self.git()));

        rows.extend(
            harnesses(plugged)
                .filter(|agent_type| !unticked.contains(agent_type))
                .map(|agent_type| row(Row::Harness(agent_type), self.harness_row(agent_type))),
        );

        rows.push(row(Row::Gh, self.installed(sandbox::GH)));

        // And WSL last, on Windows alone: it never gates, and it is the one
        // row a session on this machine has no use for.
        if let Some(annex) = self.annex() {
            rows.push(row(Row::Wsl, annexed(annex.probe())));
        }

        rows
    }

    /// Every agent account already in this server's home, in the order the
    /// harness rows are drawn.
    ///
    /// A home holds at most one account per harness — see
    /// [`sandbox::account_in_home`], which is where the shapes are — so this is
    /// five looks and never a search. Each carries whether its harness is
    /// there, read off the row that was already probed rather than probed
    /// again: one answer, so the tick and the row cannot disagree.
    ///
    /// **What a card asks of that row is whether the harness is installed at
    /// all** — see [`installed_at_all`] — which is the one place that differs
    /// from the row's own tick. An opencode on the 1.x line is a row with work
    /// to do and an account that can perfectly well be taken on as a Profile:
    /// what that Profile says until the install is lifted is
    /// [`verkstead_render::Broken::HarnessTooOld`] on its own row, pointing at
    /// setup, and a card saying *OpenCode isn't on this machine* would be the
    /// one sentence here that is not true.
    ///
    /// Nothing at all where the platform names no home, which is a machine
    /// there is nowhere to look in.
    fn accounts(&self, dependencies: &[DependencyView]) -> Vec<AccountView> {
        let Some(home) = self.home.as_deref() else {
            return Vec::new();
        };

        dependencies
            .iter()
            .filter_map(|row| match Row::of(&row.dependency) {
                Row::Harness(agent_type) => Some((agent_type, installed_at_all(&row.state))),
                _ => None,
            })
            .filter_map(|(agent_type, harness)| {
                Some(AccountView {
                    account: profiles::account(&sandbox::account_in_home(agent_type, home)?),
                    harness,
                })
            })
            .collect()
    }

    /// Whether a session would find `program`, said as a row's state — and
    /// where, which is the half of the answer this feature is about.
    ///
    /// **A row that is there says which file it is.** A distribution's `claude`
    /// too old to connect and the current one under `~/.local/bin` are the same
    /// tick and two different programs, and which of them a session got is the
    /// one thing the human cannot read off a tick.
    ///
    /// **And a row that is not says where it was seen**, where it was seen at
    /// all — on a `PATH` entry the composing dropped, at the end of a link a
    /// session could not follow, or standing where the Claude Code desktop app
    /// installs. The first two are somebody's `PATH` to fix rather than a
    /// program to install and the third is Claude Code with no CLI on the end
    /// of its name, and a row that said only *absent* would send them to
    /// install what they have. See [`sandbox::standing`], which is where all
    /// five answers are decided, and [`stood`], which is that answer read as a
    /// row — kept apart from the walk so that the `git` row, which asks a
    /// second question of what it walked to, can read the same standing rather
    /// than walk for it twice.
    fn installed(&self, program: &str) -> DependencyState {
        stood(self.reaches(program))
    }

    /// And one harness's row, which is that walk and — for the one harness
    /// that has two lines to tell apart — what the program it found answered
    /// when it was asked which release it is.
    ///
    /// **opencode's alone**, and the whole of why: the port to opencode 2 took
    /// the 1.x launch arm with it, so a 1.x install is a program that is there,
    /// runs, and is not one a session can be started on — refused by name at
    /// the press (ADR-0011's *which release the binary is*). A row that ticked
    /// on it would be a wizard calling this machine ready for work the first
    /// press refuses, so the row says what was found and the tick installs the
    /// 2.x that replaces it — see [`Seen::TooOld`], and [`releases::read`],
    /// which is the reading.
    ///
    /// **A reading that could not be made changes nothing.** A harness that
    /// would not run, did not answer in time, or answered with no version in
    /// it is the walk's own answer and nothing more: this adds the one
    /// suspicion it can name and no others, which is the rule the press's
    /// reading is held to as well.
    ///
    /// Blocks: one `PATH` walk, and one `--version` where that walk found an
    /// opencode and this server knows its Data Directory.
    pub(crate) fn harness_row(&self, agent_type: store::AgentType) -> DependencyState {
        let standing = self.reaches(sessions::binary(agent_type));

        if !releases::reads_a_release(agent_type) {
            return stood(standing);
        }

        // A machine nothing told a Data Directory has nowhere to run the probe
        // in: the probe writes opencode's whole directory skeleton before it
        // answers, and a server given *nowhere* to keep anything would have it
        // land in whatever directory the process happens to be standing in. So
        // the row is the walk's own answer there, which is what every router
        // built with no Data Directory reads — `lib`'s `nowhere`, an empty path
        // rather than a directory.
        let probing = self
            .data_dir()
            .filter(|data_dir| !data_dir.as_os_str().is_empty());

        let (sandbox::Standing::Found { at, landed, .. }, Some(data_dir)) = (&standing, probing)
        else {
            return stood(standing);
        };

        match releases::read(landed, data_dir) {
            Some(release) if !release.runnable() => absent(Seen::TooOld {
                at: shown_path(at),
                version: release.version,
            }),
            _ => stood(standing),
        }
    }

    /// And whether one harness is on this machine, which is the same probe
    /// asked as a yes or a no.
    ///
    /// **The wizard's own finding, borrowed.** A **mirror** of a member's
    /// Profile names a harness this device may simply not have, and a row that
    /// said so in words of its own would be a second vocabulary for a fact the
    /// dependencies step already has one for. So it is this probe, under the
    /// name a session of that type is launched as, and the row reads in that
    /// step's word — see `crate::profiles::broken`.
    ///
    /// Blocks: one `PATH` walk, which is why every caller is already off the
    /// runtime.
    pub(crate) fn harness(&self, agent_type: store::AgentType) -> bool {
        self.runs(sessions::binary(agent_type))
    }

    /// And the same probe asked of whatever is to run, which is a harness's
    /// name — or, where a test stands something else there, the path it stands
    /// — see [`crate::sessions::Agents::harness`]. A path is there or it is
    /// not: there is nothing on a `PATH` to look it up on.
    ///
    /// Blocks: one `PATH` walk, or one `stat`.
    pub(crate) fn runs(&self, program: &str) -> bool {
        let named = Path::new(program);

        if named.is_absolute() {
            return named.is_file();
        }

        present(&self.installed(program))
    }

    /// And every one of them, the built-ins and the ones the Agent plugins
    /// this server offers declare, `plugged` — which is what a device answers
    /// a member asking what could be launched here at all — see
    /// [`crate::peer::harnesses`].
    ///
    /// **The dependency step's own list**, walked in the order those rows are
    /// drawn: a second spelling of *the harnesses* is a list that would go out
    /// of step with the one the wizard installs from.
    ///
    /// Blocks: one `PATH` walk apiece.
    pub(crate) fn harnesses(&self, plugged: &[store::AgentType]) -> Vec<(store::AgentType, bool)> {
        harnesses(plugged)
            .map(|agent_type| (agent_type, self.harness(agent_type)))
            .collect()
    }

    /// The `PATH` a session searches, which on the machine this server is
    /// running on is composed now rather than read off a field — see
    /// [`Machine::path`] for why that one has none held, and
    /// [`sandbox::machine_path`], which is the value a session is really given.
    fn path(&self) -> Cow<'_, OsStr> {
        match &self.path {
            Some(stated) => Cow::Borrowed(stated.as_os_str()),
            None => Cow::Owned(sandbox::machine_path(self.platform)),
        }
    }

    /// Where `program` really is for a session: resolved on the `PATH` a
    /// session gets and followed into whatever it links into — see
    /// [`sandbox::standing`], which is the rule and is the same one the sandbox
    /// grants by.
    ///
    /// So a `~/.local/bin/claude` linking into the versions directory the
    /// native installer keeps is a row that ticks, and one linking into
    /// somewhere no session can reach is a row that says absent: what a row
    /// promises is a session that can start.
    ///
    /// The server's own `PATH` goes in beside a session's because the answer
    /// runs to more than yes: where a name was seen is read off the entries the
    /// composing dropped.
    fn reaches(&self, program: &str) -> sandbox::Standing {
        sandbox::standing(
            self.platform,
            program,
            Some(&self.path()),
            Some(self.servers.as_os_str()),
            self.pathext.as_deref(),
            self.home.as_deref(),
        )
    }

    /// And where a session looks, in the order it looks: a session's own `PATH`
    /// as the directories it names.
    fn looks_in(&self) -> Vec<String> {
        sandbox::entries(self.platform, &self.path())
            .iter()
            .map(|directory| shown_path(directory))
            .collect()
    }

    /// And `program` resolved on that same list and nothing more asked of it:
    /// no link followed, no reach checked, no second list read.
    ///
    /// The shorter question, for the four things that go and *run* something
    /// out here rather than say whether a session could. The Linux sandbox row
    /// starts a `bwrap` in this process, the Mac's `git` row asks an
    /// `xcode-select` whether the command line tools are installed, the git
    /// step reads a `git config` out of the machine's own, and the profile
    /// form asks `opencode models` what an account can run — see
    /// [`Machine::sandbox`], [`Machine::command_line_tools`],
    /// [`Machine::configured`] and [`crate::models`], which are the four. What each needs is a file
    /// this process can start, and following a link into an install a *session*
    /// could not reach would be answering somebody else's question with it.
    ///
    /// A session's `PATH` rather than the server's all the same, so that what a
    /// row reports having run is a program on the list the row is about — see
    /// [`Machine::reaches`], which is that list asked the whole question.
    pub(crate) fn found(&self, program: &str) -> Option<PathBuf> {
        sandbox::on_the_path(
            self.platform,
            program,
            Some(&self.path()),
            self.pathext.as_deref(),
        )
    }

    /// And what the sandbox row says, which is the one row that is a different
    /// question on each platform.
    fn sandbox(&self) -> DependencyState {
        match self.platform {
            // Every Mac has `sandbox-exec`; it is Apple's own and there is no
            // version of macOS without it, so there is nothing to probe and
            // nothing anybody could install — and so no file to name under the
            // row either.
            Platform::MacOs => DependencyState::Present {
                at: None,
                target: None,
            },

            // And on Windows what holds a session to its own work is the
            // identity it runs as: the local account of Verkstead's own, which
            // is a thing to have rather than a thing to install — see
            // [`Machine::session_account`].
            Platform::Windows => self.session_account(),

            Platform::Linux => match self.found(BWRAP) {
                Some(bwrap) => trivially(&bwrap),
                None => DependencyState::Absent {
                    trouble: None,
                    seen: None,
                },
            },
        }
    }

    /// And what that comes to on Windows: whether the local account this Data
    /// Directory's sessions run as is on this machine.
    ///
    /// **Which is the sandbox row there** (ADR-0014, *Amended: the Sandbox is
    /// an account*). A Windows session is held to its own work by the identity
    /// it runs as rather than by a namespace, so what the row is about is an
    /// account rather than a program — and it **gates the step**, because a
    /// server without one starts no session at all: every spawn is refused in
    /// the words [`sandbox::account::Missing`] says it in.
    ///
    /// **Read and never made.** Making one is an administrator's call and is
    /// the elevated verb's — see [`install`], which is what a ticked row runs.
    /// All this does is resolve the name to a SID, which is nobody's privilege
    /// and is the same call a session start makes.
    ///
    /// A machine nothing pointed at a Data Directory has no name to ask about,
    /// and a build with no account database has nothing to ask — the second
    /// being every platform that is not Windows, which only a suite ever
    /// reaches with a stated machine.
    fn session_account(&self) -> DependencyState {
        let Some(data_dir) = self.data_dir() else {
            return no_account(NO_DATA_DIRECTORY.to_owned());
        };

        match resolving(&sandbox::account::named(data_dir)) {
            // No file to name: an account is not one, which is why the row's
            // own `at` is nothing here the way the Mac's is.
            Ok(()) => DependencyState::Present {
                at: None,
                target: None,
            },
            Err(why) => no_account(why),
        }
    }

    /// And what the `git` row says, which on a Mac is a second question.
    ///
    /// **Every Mac has a `/usr/bin/git`, and without Apple's command line tools
    /// it is a stub**: run, it opens the install dialog and exits non-zero. So a
    /// row that ticked on the file being there ticked on every Mac ever made,
    /// and handed each session of the ones without the tools a `git` that fails
    /// — which is [ADR 0016](../../../docs/adr/0016-onboarding.md)'s *Macs*:
    /// git on a Mac counts only with the command line tools.
    ///
    /// So where the file a session would run is Apple's — see [`APPLES_GIT`],
    /// which is that file read by its shape — the row is present only where
    /// `xcode-select` says the tools are there, and absent with what it printed
    /// underneath where it does not, the way a `bwrap` that would not run leaves
    /// its stderr under the sandbox row.
    ///
    /// **And the stub is never the thing run.** Running it is what opens the
    /// dialog, on a machine nobody is standing at, every ten seconds the wizard
    /// re-probes: `git` is resolved and [`XCODE_SELECT`] is what is asked.
    ///
    /// A `git` that resolved anywhere else is Homebrew's or nix's or somebody's
    /// own, and is the walk alone the way it is on every other platform —
    /// Linux and Windows being the walk alone whatever it resolved to.
    fn git(&self) -> DependencyState {
        let standing = self.reaches(sandbox::GIT);

        // Apple's own file on a Mac, which is the one case there is a second
        // question about.
        let stub = matches!(
            &standing,
            sandbox::Standing::Found { landed, .. } if self.is_apples_git(landed),
        );

        if stub && let Err(trouble) = self.command_line_tools() {
            return DependencyState::Absent {
                trouble,
                seen: None,
            };
        }

        stood(standing)
    }

    /// Whether `git` is the file Apple ships under `/usr/bin`, which is the one
    /// `git` on any machine there is a second question about — see
    /// [`APPLES_GIT`], which is that file read by its shape.
    ///
    /// **Asked by both the things that hold a resolved `git`**: the row, which
    /// says whether a session could use it, and the git step's prefill, which
    /// would otherwise run it. A `git` anywhere else, and a `git` on a machine
    /// that is not a Mac, is whatever somebody installed and has no dialog
    /// behind it.
    fn is_apples_git(&self, git: &Path) -> bool {
        self.platform == Platform::MacOs && git.ends_with(APPLES_GIT)
    }

    /// Whether Apple's command line tools are on this Mac, and what
    /// `xcode-select` said where they are not.
    ///
    /// `xcode-select -p` prints the tools' own directory and exits zero where
    /// they are installed, and exits non-zero with a sentence of its own where
    /// they are not — which is the sentence that goes under the row, kept as it
    /// is for the same reason `bwrap`'s is: see [`trivially`].
    ///
    /// A Mac with no `xcode-select` to ask is [`NO_XCODE_SELECT`], which is the
    /// row saying it could not find out rather than claiming an answer.
    fn command_line_tools(&self) -> Result<(), Option<String>> {
        let Some(xcode_select) = self.found(XCODE_SELECT) else {
            return Err(Some(NO_XCODE_SELECT.to_owned()));
        };

        let run = Command::new(xcode_select)
            .arg(PRINTED)
            .unseen()
            .stdin(Stdio::null())
            .output();

        match run {
            Ok(run) if run.status.success() => Ok(()),
            Ok(run) => Err(words(&run.stderr)),
            // An `xcode-select` that was found and would not start at all,
            // which is the same pair of arms [`trivially`] has.
            Err(trouble) => Err(Some(trouble.to_string())),
        }
    }

    /// What this machine can offer the git step, for each field of it Verkstead
    /// has not been told — see [`Wanted`].
    ///
    /// Blocks: a `git config` apiece for the two fields that are wanted, and at
    /// most one `gh` for the third.
    fn prefilled(&self, gh: &dyn crate::forges::Forge, wanted: Wanted) -> PrefillView {
        PrefillView {
            name: self.configured(wanted.name, "user.name"),
            email: self.configured(wanted.email, "user.email"),
            token: wanted.token.then(|| self.token(gh)).flatten(),
        }
    }

    /// What `git config --global` says `key` is, where it is wanted at all.
    ///
    /// The `git` a session would run, resolved the way every other row here is:
    /// what the wizard is about is the machine a session stands on, and the
    /// author it commits as comes off the same one.
    ///
    /// Nothing where there is no `git`, where it would not run, or where it
    /// printed nothing — all of which are the same thing to a field: there is
    /// nothing to offer, so it stays empty.
    ///
    /// **And nothing where the `git` it resolved is Apple's stub**, which is
    /// the one machine where asking is worse than not knowing. A `git config`
    /// on a Mac with no command line tools opens Apple's install dialog as
    /// surely as any other invocation of that file does, on a machine nobody is
    /// standing at — see [`Machine::git`], where the row asks `xcode-select`
    /// instead rather than run it. The field stays empty, which is what every
    /// other unanswerable probe here comes to, and the human types their name.
    fn configured(&self, wanted: bool, key: &str) -> Option<Prefilled> {
        if !wanted {
            return None;
        }

        let git = self.found(sandbox::GIT)?;

        if self.is_apples_git(&git) && self.command_line_tools().is_err() {
            return None;
        }

        let run = Command::new(git)
            .args(["config", "--global", "--get", key])
            .unseen()
            .stdin(Stdio::null())
            .output()
            .ok()?;

        run.status
            .success()
            .then(|| words(&run.stdout))
            .flatten()
            .map(|value| prefilled(value, Source::GitConfig))
    }

    /// And a GitHub token this machine is already holding: the server's own
    /// environment first, in the order `gh` itself reads the two variables, and
    /// the host `gh`'s own login after them.
    ///
    /// The environment before the process, because reading a variable costs
    /// nothing and running `gh` is a process — and because a token put in the
    /// environment of the thing that is running is the more deliberate of the
    /// two.
    fn token(&self, gh: &dyn crate::forges::Forge) -> Option<Prefilled> {
        let said = |held: &Option<String>| {
            held.as_deref()
                .map(str::trim)
                .filter(|token| !token.is_empty())
                .map(str::to_owned)
        };

        if let Some(token) = said(&self.gh_token) {
            return Some(prefilled(token, Source::GhToken));
        }

        if let Some(token) = said(&self.github_token) {
            return Some(prefilled(token, Source::GithubToken));
        }

        gh.host_token()
            .map(|token| prefilled(token, Source::HostGh))
    }
}

/// Which of the git step's three fields there is anything to prefill.
///
/// **A field Verkstead has been told is not one to prefill**: what the human is
/// looking at is then what is written down, and a value found on the machine
/// drawn over it would be the wizard proposing to overwrite the settings with
/// the environment. So this is read off the settings and the probes are made
/// for what is left — which is also what keeps a configured token from being
/// handed back to a browser that had no business being sent one.
#[derive(Debug, Clone, Copy)]
struct Wanted {
    name: bool,
    email: bool,
    token: bool,
}

/// One field's prefill.
fn prefilled(value: String, source: Source) -> Prefilled {
    Prefilled { value, source }
}

/// What one look at the machine found: the rows, and the accounts beside them.
///
/// The two together because they are one hop off the runtime and one answer:
/// whether a harness is there is a row's state and an account's tick both, and
/// asking twice would be two `PATH` walks that could disagree.
struct Probed {
    dependencies: Vec<DependencyView>,

    /// And where those rows were looked for, which is where a session looks.
    path: Vec<String>,

    accounts: Vec<AccountView>,
}

/// Onboarding mode: the verdict this server reached at startup, and the machine
/// every read of it probes.
///
/// A handle rather than a reading, the way [`crate::settings::Settings`] is:
/// what a state holds is where the answer comes from, and the answer itself is
/// made at the moment somebody asks for it. The one thing that is *not* made
/// afresh is the mode, which is the whole point of [`Mode`].
#[derive(Debug, Clone)]
pub struct Onboarding {
    machine: Machine,
    mode: Arc<Mode>,

    /// And the install run, which is the one thing the wizard *does* to this
    /// machine rather than reads off it — see [`install`].
    ///
    /// Held beside the mode for the same reason the mode is held: a run belongs
    /// to the life of this server, so what is here is what has happened since it
    /// came up, and a restart has none of it.
    installer: Arc<install::Installer>,
}

/// Whether the wizard is the only page there is, held for the length of a run.
///
/// **Settled once.** The cell is what makes it once and the startup read is
/// what makes it *at startup*: whichever gets there first computes the verdict,
/// and every reader afterwards is handed what it decided. A first read that
/// beat the startup task to it would reach the same answer off the same
/// machine, so there is no window in which two callers could disagree.
///
/// **And cleared once.** The wizard's last Next is the one thing inside a
/// run that takes the mode off, and it is a flag beside the verdict rather than
/// a rewrite of it: the verdict is what was true at startup and stays said,
/// while this is what has happened since.
#[derive(Debug, Default)]
struct Mode {
    /// The verdict: whether the objective was unmet when it was reached.
    settled: OnceCell<bool>,

    /// And whether the wizard has finished since.
    finished: AtomicBool,
}

impl Onboarding {
    /// A server that probes `machine`, and installs what its wizard is missing
    /// by raising a command through `escalation`.
    ///
    /// `None` is a server nothing handed a way to ask: it probes and draws
    /// exactly as the other does, and a run started on it installs nothing and
    /// says why on every ticked row — see [`install`].
    pub fn probing(machine: Machine, escalation: Option<Arc<dyn Elevate>>) -> Onboarding {
        Onboarding {
            machine,
            mode: Arc::new(Mode::default()),
            installer: Arc::new(install::Installer::raising(escalation)),
        }
    }

    /// The machine this server probes, for the one reader of it that is not
    /// the wizard.
    ///
    /// Whether a harness is on this machine is the dependencies step's own
    /// question, and a **mirror** of a member's Profile has to ask it too — see
    /// [`Machine::harness`], and `crate::profiles::broken`, which is where a
    /// row of a type this device has not got is read as broken in that step's
    /// word.
    pub(crate) fn machine(&self) -> &Machine {
        &self.machine
    }

    /// The whole of what the wizard is drawn from, read now.
    ///
    /// The probes and the store together, because the steps are the one thing
    /// both halves answer: what is on the machine is a `PATH` and a `bwrap`,
    /// and what is configured is a Profile and an author.
    ///
    /// `plugged` is the harnesses this server's enabled Agent plugins declare,
    /// each a row after the built-ins, and a built-in whose tick is off has
    /// none.
    pub(crate) async fn read(
        &self,
        pool: &SqlitePool,
        settings: &Settings,
        plugged: &[store::AgentType],
    ) -> Result<OnboardingView> {
        // The run first, where one has been started: what the probe answers is
        // whether the machine has the thing, and what the run answers is
        // whether Verkstead is in the middle of putting it there.
        //
        // **In that order, because the two are read a moment apart and only one
        // of the two pairings is honest.** A run read after the probe can have
        // gone from installing to over in between, which is a reading that says
        // the install finished over a row that says the program is not there —
        // the one thing a wizard drawn from these two must never say, and what
        // the human would be looking at is a screen telling them to install
        // what it has just installed. Read first, the staleness falls the other
        // way: a row already present under a run that still says it is working,
        // which is the next poll away from settling and says nothing untrue on
        // the way.
        let going = self.installer.reading();

        // Off the runtime: a `PATH` walk is a handful of `stat` calls and the
        // sandbox row is a process, and neither belongs on a thread that is
        // meant to be answering requests. The accounts are looked for in the
        // same hop, being more of the same `stat` calls.
        let machine = self.machine.clone();
        let plugged = plugged.to_vec();
        let unticked = profiles::unticked(pool).await?;
        let probed =
            tokio::task::spawn_blocking(move || machine.probed(&plugged, &unticked)).await?;

        let steps = steps(&probed.dependencies, pool, settings).await?;

        let (run, dependencies) = installing(probed.dependencies, going);

        // And whether this Verkstead is somebody's Annex, which the verdict is
        // never reached over — see [`Onboarding::mode`].
        let kept = settings.config().kept_by().is_some();

        Ok(OnboardingView {
            mode: self.mode(steps, kept).await,
            platform: shown(self.machine.platform),
            distro: self.machine.distro(),
            machine: self.machine.hostname().to_owned(),
            dependencies,
            path: probed.path,
            accounts: probed.accounts,
            steps,
            run,

            // And the directory the Windows sandbox row's own instruction is
            // about — see [`OnboardingView::data_directory`], which is the one
            // line on that screen this machine is the word on.
            data_directory: self.machine.data_dir().map(shown_path),

            // And whether Smart App Control is on, which is the one thing here
            // that is a warning rather than a row to tick: Verkstead says what
            // the state is and never writes it — see [`crate::app_control`].
            app_control: self.machine.app_control(),
        })
    }

    /// Start an install run over `ticked`, and answer as soon as it is going.
    ///
    /// **Refused while the wizard is not the page there is.** A run installs
    /// software on the machine this server is on, behind a password dialog, and
    /// the one thing that says somebody asked for it is the wizard being up:
    /// see [`Refusal::Over`], which is a Verkstead that came up with the
    /// objective met or one whose wizard has already finished.
    ///
    /// **And while one is going**, which is the same press twice — see
    /// [`Refusal::Going`].
    ///
    /// `devices` is this device as the Annex a ticked WSL row makes is told of
    /// it, and what boots and links that Annex once it is made — see
    /// [`crate::annex::booting::Annexed::up`] — and `None` on a server with no
    /// identity to keep one by.
    ///
    /// `offered` is the plugin harnesses this server offers: a row of any other
    /// plugin's harness is never drawn, so one a press names anyway — a
    /// disabled plugin's, its harness still standing in this process — is
    /// left out of the run rather than having its commands run.
    pub(crate) async fn install(
        &self,
        settings: &Settings,
        ticked: Vec<Dependency>,
        offered: &[store::AgentType],
        devices: Option<&crate::device::Devices>,
    ) -> Result<(), Refusal> {
        if !self.wizarding() {
            return Err(Refusal::Over);
        }

        let ticked = ticked
            .iter()
            .map(Row::of)
            .filter(|row| {
                row.plugged()
                    .is_none_or(|harness| offered.contains(&harness))
            })
            .collect();

        self.run(settings, ticked, devices).await
    }

    /// Start the wizard's run for the WSL row alone, from the Components pane
    /// (ADR-0024: *Install from the pane is the wizard's run*).
    ///
    /// **Taken whether or not the wizard is the page there is**, which is the
    /// whole of how it differs from [`Onboarding::install`]: this is a machine
    /// that skipped the row at setup, and the press is the settings page's.
    /// Everything else is that press's — the same plan, the same units, and the
    /// same [`install::Installer`], so a press while any run is going is
    /// refused as [`Refusal::Going`] and there is still one run at a time.
    pub(crate) async fn annex(
        &self,
        settings: &Settings,
        devices: Option<&crate::device::Devices>,
    ) -> Result<(), Refusal> {
        self.run(settings, vec![Row::Wsl], devices).await
    }

    /// Start the wizard's run for one plugin's harness alone, from that
    /// plugin's row on the Plugins page (Set 1764, Q19).
    ///
    /// **Taken whether or not the wizard is the page there is**, as
    /// [`Onboarding::annex`] is, and for the same reason: the press is the
    /// settings page's, on a machine past its wizard. Everything else is the
    /// wizard's run, so the commands the manifest declares run here and at the
    /// onboarding row's press, and at no other time.
    pub(crate) async fn harness(
        &self,
        settings: &Settings,
        agent_type: store::AgentType,
    ) -> Result<(), Refusal> {
        self.run(settings, vec![Row::Harness(agent_type)], None)
            .await
    }

    /// What the last run made of one harness's row, where a run has been
    /// started and that row was in it — the Plugins page's reading of the
    /// press above.
    pub(crate) fn installing(&self, agent_type: store::AgentType) -> InstallState {
        self.installer
            .reading()
            .and_then(|(_, rows)| {
                rows.into_iter()
                    .find(|(row, _)| *row == Row::Harness(agent_type))
                    .map(|(_, install)| install)
            })
            .unwrap_or(InstallState::Idle)
    }

    /// Start a run over `ticked`, whoever pressed for it.
    async fn run(
        &self,
        settings: &Settings,
        ticked: Vec<Row>,
        devices: Option<&crate::device::Devices>,
    ) -> Result<(), Refusal> {
        let keeping = devices.map(crate::device::Devices::keeping);

        // The run is a thread of its own rather than a task, so the boot and
        // the link it ends with are waited on through this runtime.
        let linking = devices.and_then(|devices| {
            let annexed = devices.annexed()?.clone();
            let devices = devices.clone();
            let runtime = tokio::runtime::Handle::current();

            Some(install::Linking::by(move || {
                runtime.block_on(annexed.up(&devices))
            }))
        });

        // Off the runtime, being a `PATH` walk and a thread spawned. It answers
        // as soon as the run is going rather than when it is over: what is on
        // the other side of it is a human reading a dialog.
        let installing = self.clone();

        // And the settings with it, because a unit that lands in a directory
        // writes it to `session_path` — see [`install::Installer::start`].
        let settings = settings.clone();

        tokio::task::spawn_blocking(move || {
            installing
                .installer
                .start(&installing.machine, &settings, &ticked, keeping, linking)
        })
        .await
        .unwrap_or(Ok(()))
    }

    /// Cancel whatever is going: the unit under way finishes, and the units
    /// after it are skipped.
    ///
    /// Nothing where nothing is going, and refused for nothing: a press that
    /// stops something is not one to hold up over whether the wizard is still
    /// the page.
    pub(crate) fn cancel(&self) {
        self.installer.cancel();
    }

    /// What this machine can offer the git step, for whatever Verkstead has
    /// not been told.
    ///
    /// **Its own read rather than a part of [`Onboarding::read`]**, and the
    /// reasoning is the cost of the probes and what one of them carries: the
    /// reading above is made every ten seconds while a step is unmet and again
    /// by the workbench's own gate at every start, and neither of those has any
    /// business running `git config` twice and `gh` once — or handing a GitHub
    /// token to a page that is drawing a sidebar. This is asked for by the step
    /// that has the fields, while they stand empty.
    pub(crate) async fn prefill(
        &self,
        settings: &Settings,
        gh: &dyn crate::forges::Forge,
    ) -> Result<PrefillView> {
        // What is wanted is decided here, off the settings, and the probes are
        // made for that alone — see [`Wanted`].
        //
        // About the first Author, which is the one the step's fields are: the
        // wizard asks for one, and more are the settings page's to add.
        let wanted = {
            let config = settings.config();
            let author = config.authors().first();

            Wanted {
                name: author.and_then(|author| author.name()).is_none(),
                email: author.and_then(|author| author.email()).is_none(),
                token: author
                    .is_none_or(|author| settings.secrets().author_token(author.id()).is_none()),
            }
        };

        // Off the runtime, for the reason the probes above are: every one of
        // these is a process.
        let machine = self.machine.clone();
        let gh = gh.as_author(None);

        Ok(tokio::task::spawn_blocking(move || machine.prefilled(&*gh, wanted)).await?)
    }

    /// The wizard is over: the mode is off for the rest of this run.
    ///
    /// Pressed by the wizard's last Next, which is the one thing inside a
    /// run that takes the mode off.
    ///
    /// Nothing about the verdict is rewritten and nothing is written down —
    /// the mode is a fact about this process, and the next start reaches it
    /// again off a machine that now has what it was missing.
    pub fn finished(&self) {
        self.mode.finished.store(true, Ordering::SeqCst);
    }

    /// Whether the mode is on: the verdict, settled off `steps` where nothing
    /// has settled it yet, and off for good once the wizard has finished.
    ///
    /// **A `kept` server is never in it** (ADR-0024): an Annex is a Verkstead
    /// whose `config.yaml` names a Keeper, and its workbench is a viewer nobody
    /// opens — the human drives its work from the Keeper's. The mode only
    /// redirects such a viewer, and a mode nothing will ever clear is worse than
    /// none, so the verdict is settled off whatever the steps say. Settled
    /// rather than skipped, so that it is as fixed for the run as any other.
    async fn mode(&self, steps: StepsView, kept: bool) -> bool {
        let unmet = self
            .mode
            .settled
            .get_or_init(|| async { !kept && !met(steps) })
            .await;

        *unmet && !self.mode.finished.load(Ordering::SeqCst)
    }

    /// The same question asked without a reading in hand, which is what a press
    /// has: whether this server is still the wizard.
    ///
    /// **A verdict nothing has settled yet reads as the wizard.** The startup
    /// read settles it within a moment of the server coming up — see
    /// [`at_startup`] — so what this is about is the sliver before that, and a
    /// press inside it came from a page that is drawing the wizard. Refusing it
    /// would be refusing the one thing the human is there to do.
    fn wizarding(&self) -> bool {
        self.mode.settled.get().copied().unwrap_or(true)
            && !self.mode.finished.load(Ordering::SeqCst)
    }
}

/// The rows with whatever a run has made of them written over the top, and the
/// run itself.
///
/// Two lists rather than one, because they are answers to different questions
/// asked a moment apart: the rows come off a probe of the machine and the run
/// off what this server is doing to it. A row a run says nothing about is left
/// exactly as the probe found it.
///
/// **And the probe is the one that wins.** A row the machine now has carries
/// nothing of the run whatever the run made of it, because the run's word
/// outlives the trouble it is about: what it holds is held for the life of this
/// server, so a row it could not install would go on saying so long after
/// somebody had installed the thing in the other window and watched the row
/// tick. The two of them are one row on a screen, and *present with a refusal
/// under it* is not a state this machine is ever in.
fn installing(
    dependencies: Vec<DependencyView>,
    run: Option<(RunView, Vec<(Row, InstallState)>)>,
) -> (Option<RunView>, Vec<DependencyView>) {
    let Some((run, installing)) = run else {
        return (None, dependencies);
    };

    let dependencies = dependencies
        .into_iter()
        .map(|row| {
            match installing
                .iter()
                .find(|(of, _)| *of == Row::of(&row.dependency))
            {
                // And nothing at all over a row the machine now has. A run holds
                // what each of its rows came to for the life of this server, so
                // a row it could not install and somebody installed by hand
                // would go on carrying the refusal underneath its own tick —
                // see [`InstallState`], where a row that is present is a row
                // with nothing under it. It is the rule the row's own `trouble`
                // is drawn by as well: what the machine has is the answer, and
                // what a run made of it is what happened on the way to it.
                Some((_, install)) if !present(&row.state) => DependencyView {
                    install: install.clone(),
                    ..row
                },
                _ => row,
            }
        })
        .collect();

    (Some(run), dependencies)
}

/// Settle the verdict, as early in a run as there is a runtime to settle it on.
///
/// The read is what settles it — see [`Onboarding::mode`] — so this is that
/// read, made once with nobody asking for the answer. It is here rather than in
/// the first request for the reason every other sweep in [`crate::routed`] is:
/// what it decides is about the machine as this server came up on it, and a
/// first request an hour later would be deciding about a different one.
pub(crate) fn at_startup(state: &crate::AppState) {
    let state = state.clone();

    tokio::spawn(async move {
        match state
            .onboarding
            .read(&state.pool, &state.settings, &state.plugins.harnesses())
            .await
        {
            Ok(reading) => tracing::info!(
                mode = reading.mode,
                dependencies = reading.steps.dependencies,
                accounts = reading.steps.accounts,
                git = reading.steps.git,
                "the onboarding objective was read at startup"
            ),
            Err(trouble) => {
                tracing::warn!(?trouble, "the onboarding objective could not be read");
            }
        }
    });
}

/// Whether each of the three steps stands met, at this moment.
async fn steps(
    dependencies: &[DependencyView],
    pool: &SqlitePool,
    settings: &Settings,
) -> Result<StepsView> {
    // Every reading of a Profile is this list, so there is nothing cheaper to
    // ask: a machine has a handful of them.
    let profiles = store::profiles(pool).await?;
    let config = settings.config();

    Ok(StepsView {
        dependencies: dependencies_met(dependencies),

        // **A Profile not bound here counts, however it was made.** What this
        // step asks is whether there is an account for a session to run under,
        // and a member's Profile is one: the login and the configuration a Built
        // Root is made from are fetched from a device it is bound on before
        // every launch, which is the whole of what ADR-0020's *Shared Profiles*
        // is for. A device with no binding of its own runs sessions, so a rule
        // that wanted one bound here would hold the wizard open over
        // a machine that works — and the objective is what Onboarding Mode is
        // decided off, so it would hold the machine at `/setup` after the next
        // start rather than merely leave a tick off.
        //
        // Every row rather than every runnable row, for the reason the harness
        // probes are not asked here either: whether a device it is bound on is
        // answering is a fact about this moment, and a verdict that moved with
        // the network would take a Verkstead in and out of the wizard as a
        // laptop's lid opened.
        accounts: !profiles.is_empty(),

        // An Author configured, both halves of it, as a git author was before
        // there could be more than one.
        git: config
            .authors()
            .iter()
            .any(|author| author.configured().is_some()),
    })
}

/// The whole objective, which is the three steps together.
fn met(steps: StepsView) -> bool {
    steps.dependencies && steps.accounts && steps.git
}

/// And the first of them: a sandbox, `git`, and at least one harness — a
/// built-in or an enabled Agent plugin's.
///
/// *At least one*, because a session runs under one Profile and a Profile is of
/// one agent type: the other rows left unticked hold nothing up. And `gh` holds
/// nothing up at all, GitHub being a choice rather than a dependency.
fn dependencies_met(dependencies: &[DependencyView]) -> bool {
    there(dependencies, Row::Sandbox)
        && there(dependencies, Row::Git)
        && dependencies
            .iter()
            .any(|row| matches!(Row::of(&row.dependency), Row::Harness(_)) && present(&row.state))
}

/// Whether one row of a reading says the machine has that thing.
///
/// The one reading of a row's state, so that the objective and an account's
/// tick are answering off the same list.
fn there(dependencies: &[DependencyView], dependency: Row) -> bool {
    dependencies
        .iter()
        .any(|row| Row::of(&row.dependency) == dependency && present(&row.state))
}

/// Whether a row is one the objective can be met with, which is that the
/// machine has the thing.
///
/// Every row on every platform: the two that are not a program to find — Apple's
/// seatbelt, and the account a Windows session runs as — are a fact about the
/// machine the same way, and the one of those that can be missing gates the
/// step like any other row. See [`Machine::sandbox`].
fn present(state: &DependencyState) -> bool {
    matches!(state, DependencyState::Present { .. })
}

/// And whether the machine has the program at all, which is the same row read
/// one step less strictly: a release this build does not run is a program that
/// is installed.
///
/// **The accounts step's question rather than the objective's.** A card asks
/// whether there is a harness here for an account to become a Profile under,
/// and an opencode 1.x is one — the Profile reads
/// [`verkstead_render::Broken::HarnessTooOld`] until the install is lifted,
/// which is the surface that finding belongs on. Nothing else reads a row this
/// way: the tick, the step and the verdict are all [`present`]'s.
fn installed_at_all(state: &DependencyState) -> bool {
    present(state)
        || matches!(
            state,
            DependencyState::Absent {
                seen: Some(Seen::TooOld { .. }),
                ..
            }
        )
}

/// Which of the wizard's nine tabs this machine is.
///
/// `ID` first, and `ID_LIKE` after it, which is what makes a derivative get its
/// parent's commands: Linux Mint says `ID=linuxmint` and `ID_LIKE="ubuntu
/// debian"`, and the first of those two is the one whose `apt` line is right.
/// A machine naming none of them is *other Linux*, which the wizard answers
/// with the generic list rather than with a command that would be wrong.
///
/// A Mac is two of the nine, and which of them is [`mac`]'s answer.
fn distro(platform: Platform, os_release: Option<&str>, arm64: Option<&str>) -> Distro {
    match platform {
        Platform::MacOs => mac(arm64),
        Platform::Windows => Distro::Windows,
        Platform::Linux => linux(os_release.unwrap_or_default()),
    }
}

/// And which of the two Macs, out of what [`ARM64`] said.
///
/// **A one is Apple silicon and everything else is Intel.** The OID is absent
/// on an Intel Mac, where `sysctl` exits non-zero and there is nothing to read
/// at all, so an answer that is not a one is a machine to keep Homebrew away
/// from: the prefix step there is a `chmod /usr/local` no Mac since Catalina
/// allows, and the installer behind it refuses the machine anyway.
///
/// Which is what a read that could not be made comes to as well. A Mac whose
/// `sysctl` would not run reads Intel and draws the tab that installs no
/// Homebrew — the wrong tab on such a machine, and the one whose commands still
/// work; the other is a press away, as every tab is, the detection having
/// always been a guess the human can overrule.
fn mac(arm64: Option<&str>) -> Distro {
    match arm64.map(str::trim) {
        Some("1") => Distro::MacOs,
        _ => Distro::MacOsIntel,
    }
}

/// And what a Linux calls itself, out of the file it says so in.
fn linux(os_release: &str) -> Distro {
    let named = |word: &str| {
        NAMED
            .iter()
            .find(|(id, _)| id.eq_ignore_ascii_case(word))
            .map(|(_, distro)| *distro)
    };

    said(os_release, "ID")
        .and_then(named)
        .or_else(|| {
            said(os_release, "ID_LIKE")?
                .split_whitespace()
                .find_map(named)
        })
        .unwrap_or(Distro::OtherLinux)
}

/// The five distributions the wizard writes a command for, under the `ID` each
/// of them takes.
const NAMED: &[(&str, Distro)] = &[
    ("nixos", Distro::NixOs),
    ("ubuntu", Distro::Ubuntu),
    ("fedora", Distro::Fedora),
    ("debian", Distro::Debian),
    ("arch", Distro::Arch),
];

/// What an os-release file says `key` is, unquoted, or nothing where it says
/// nothing.
///
/// The file is shell-syntax and its values are optionally quoted — `ID=fedora`
/// beside `ID_LIKE="ubuntu debian"` — so the quotes come off whichever pair
/// they were written with. Nothing else about the syntax is read: what is
/// wanted is two keys, and a parser for the rest would be a parser for a
/// language nothing here evaluates.
fn said<'a>(os_release: &'a str, key: &str) -> Option<&'a str> {
    os_release
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim().trim_matches(['"', '\'']))
}

/// One row, as the probe alone answers it: whatever an install run has made of
/// it is written over the top afterwards — see [`installing`].
fn row(dependency: Row, state: DependencyState) -> DependencyView {
    DependencyView {
        dependency: dependency.shown(),
        state,
        install: InstallState::Idle,
    }
}

/// What the WSL row says, which is the probe of the box an Annex runs in read
/// as a row.
///
/// **Five answers and four states.** No WSL is a row to tick, like any other
/// absent one. WSL turned on with its restart still to come, and WSL answering
/// with no Annex in it, are each part of the way there — see [`Owed`] — and a
/// firmware with virtualization off is a row nothing here can do anything
/// about. An Annex that is there is present whether it is running or not:
/// whether it is up is the Keeper's business at its start, not the wizard's.
fn annexed(probed: annex::Probed) -> DependencyState {
    match probed {
        annex::Probed::NoWsl => DependencyState::Absent {
            trouble: None,
            seen: None,
        },
        annex::Probed::NeedsRestart => DependencyState::Owed {
            owed: Owed::Restart,
        },
        annex::Probed::NoDistro | annex::Probed::Unread => {
            DependencyState::Owed { owed: Owed::Annex }
        }
        annex::Probed::VirtualizationOff => DependencyState::Refused {
            barred: Barred::Virtualization,
        },
        annex::Probed::Present { .. } => DependencyState::Present {
            at: None,
            target: None,
        },
    }
}

/// What `bwrap` at this path made of the most trivial sandbox there is.
///
/// A run rather than a lookup, because the file being there says nothing about
/// whether it works: a kernel with unprivileged user namespaces switched off
/// refuses every one of them, and so does an AppImage's own `bwrap` under a
/// sandbox it is already inside. What it printed is kept as it is — the line
/// naming the sysctl to set is the one worth reading, and no sentence written
/// here would be as useful.
fn trivially(bwrap: &Path) -> DependencyState {
    let run = Command::new(bwrap)
        .args(TRIVIALLY)
        .unseen()
        .stdin(Stdio::null())
        .output();

    match run {
        // The file that was run, named the way every other present row names
        // one: this row is the server's own `PATH` walked rather than a
        // session's — a `bwrap` is started out here — and which `bwrap` was
        // tried is what its words underneath are about.
        Ok(run) if run.status.success() => DependencyState::Present {
            at: Some(shown_path(bwrap)),
            target: None,
        },
        Ok(run) => DependencyState::Absent {
            trouble: words(&run.stderr),
            seen: None,
        },
        // A `bwrap` that was found and would not start at all: a file that is
        // not executable, or one that has gone between the walk and the run.
        Err(trouble) => DependencyState::Absent {
            trouble: Some(trouble.to_string()),
            seen: None,
        },
    }
}

/// What the Windows sandbox row says on a machine nothing told which Data
/// Directory it keeps.
///
/// A server always says — see [`crate::routed`] — so this is a stated machine a
/// suite pointed at no directory, and the honest answer is that there is no
/// name to ask about rather than that the account is missing.
const NO_DATA_DIRECTORY: &str = "This server wasn't told which data directory it keeps, so \
     there's no account name to ask this machine about.";

/// And what it says where there is no account database to ask at all, which is
/// every build that is not a Windows one.
#[cfg(not(windows))]
const NO_ACCOUNT_DATABASE: &str =
    "This Verkstead wasn't built for Windows, so it has no account database to ask.";

/// Whether the local account called `name` is on this machine, and what the
/// machine said where it is not.
///
/// The same resolution a session start makes — see
/// [`sandbox::account::machine::sid_of`] — so the row and the spawn cannot come
/// to disagree about whether there is an account.
#[cfg(windows)]
fn resolving(name: &str) -> Result<(), String> {
    sandbox::account::machine::sid_of(name).map(|_| ())
}

/// And nowhere else. The account database is Windows', so a stated Windows
/// machine on another platform — which is the only way this arm is reached — is
/// one this cannot answer for, and says so rather than claiming the account is
/// missing.
#[cfg(not(windows))]
fn resolving(_: &str) -> Result<(), String> {
    Err(NO_ACCOUNT_DATABASE.to_owned())
}

/// A sandbox row that is not there because the account is not, in the machine's
/// own words.
fn no_account(why: String) -> DependencyState {
    DependencyState::Absent {
        trouble: Some(why),
        seen: None,
    }
}

/// Where a program stands, read as the row that says it — [`sandbox::Standing`]
/// and [`DependencyState`] being the same five answers in the probe's words and
/// in the wizard's.
///
/// A function of the standing and of nothing else, so that a row which has more
/// to ask about what it walked to — the Mac's `git`, see [`Machine::git`] — can
/// ask it and then read the same standing, rather than walking the `PATH`
/// twice for one row.
fn stood(standing: sandbox::Standing) -> DependencyState {
    match standing {
        sandbox::Standing::Found { at, landed, .. } => DependencyState::Present {
            at: Some(shown_path(&at)),
            // The link's target, and only where it is another file: a program
            // that is no link has one path and would read as two.
            target: (landed != at).then(|| shown_path(&landed)),
        },
        sandbox::Standing::Beyond { at } => absent(Seen::Beyond {
            at: shown_path(&at),
        }),
        sandbox::Standing::Leading { at, target } => absent(Seen::Leading {
            at: shown_path(&at),
            target: shown_path(&target),
        }),
        sandbox::Standing::Dangling { at } => absent(Seen::Dangling {
            at: shown_path(&at),
        }),
        sandbox::Standing::Desktop { at } => absent(Seen::Desktop {
            at: shown_path(&at),
        }),
        sandbox::Standing::Nowhere => DependencyState::Absent {
            trouble: None,
            seen: None,
        },
    }
}

/// A row that is not there because the name was seen somewhere a session
/// cannot use it, or standing as a program that is not the harness — which is
/// a `PATH` to fix or an install to finish rather than one to start.
fn absent(seen: Seen) -> DependencyState {
    DependencyState::Absent {
        trouble: None,
        seen: Some(seen),
    }
}

/// A path as the wizard shows one.
///
/// Lossily, and deliberately: what this is for is somebody reading it off a
/// page, and a directory whose name is not valid UTF-8 is still a directory
/// worth naming. Nothing is resolved from what is drawn.
fn shown_path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// What a failed run said, where it said anything.
fn words(stderr: &[u8]) -> Option<String> {
    let said = String::from_utf8_lossy(stderr).trim().to_owned();

    (!said.is_empty()).then_some(said)
}

/// The platform as the viewer receives it.
fn shown(platform: Platform) -> verkstead_render::Platform {
    match platform {
        Platform::Linux => verkstead_render::Platform::Linux,
        Platform::MacOs => verkstead_render::Platform::MacOs,
        Platform::Windows => verkstead_render::Platform::Windows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::Gh;
    use crate::stand_ins::program;
    use verkstead_render::RunPhase;

    /// A machine on `platform` whose `PATH` is `dir`, which says nothing about
    /// itself and whose home is `dir` as well.
    ///
    /// One directory for both because the two questions are asked apart: a
    /// `PATH` walk looks for names this puts there and an account is a shape
    /// under a home, and no test here writes both.
    fn machine(platform: Platform, dir: &Path) -> Machine {
        Machine::stated(
            platform,
            dir.as_os_str().to_owned(),
            dir.as_os_str().to_owned(),
            None,
            None,
            &home(platform, dir),
        )
    }

    /// A Linux machine whose session `PATH` is `dir` and whose server is
    /// running under `servers_home` — the two the per-user rules are read
    /// against, which the one-directory machine above cannot say apart.
    fn looking_in(dir: &Path, servers_home: &Path) -> Machine {
        Machine::stated(
            Platform::Linux,
            dir.as_os_str().to_owned(),
            dir.as_os_str().to_owned(),
            None,
            None,
            &home(Platform::Linux, servers_home),
        )
    }

    /// An environment naming `dir` as the home, in whichever variable this
    /// platform keeps one in.
    fn home(platform: Platform, dir: &Path) -> Environment {
        let dir = Some(dir.to_owned());

        match platform {
            Platform::Windows => Environment {
                userprofile: dir,
                ..Environment::default()
            },
            Platform::Linux | Platform::MacOs => Environment {
                home: dir,
                ..Environment::default()
            },
        }
    }

    /// A machine whose `PATH` is Apple's own `usr/bin` under `dir` and then
    /// `dir` itself, and whose home is `dir`.
    ///
    /// Two entries rather than the one [`machine`] gives, because what the git
    /// row asks about a Mac is *which* directory the name resolved in: Apple's
    /// stub stands in a `usr/bin` — see [`APPLES_GIT`], which is that file read
    /// as the shape it is, so that a stated machine can have one — and
    /// everything else stands beside it.
    #[cfg(unix)]
    fn with_a_usr_bin(platform: Platform, dir: &Path) -> Machine {
        let apples = dir.join(APPLES_GIT);
        let path = std::env::join_paths([apples.parent().unwrap(), dir]).unwrap();

        Machine::stated(
            platform,
            path.clone(),
            path,
            None,
            None,
            &home(platform, dir),
        )
    }

    /// A `git` at `at` that nothing may run: it leaves `ran` behind and fails
    /// loudly if anything does.
    ///
    /// Which is the whole of the claim on a Mac. Apple's `/usr/bin/git` without
    /// the command line tools opens a dialog when it is run, so a probe that
    /// ran what it resolved would open one every ten seconds on a machine
    /// nobody is standing at — and a stub that merely answered would not notice.
    #[cfg(unix)]
    fn a_git_nothing_runs(at: &Path, ran: &Path) {
        std::fs::create_dir_all(at.parent().expect("a git stands in a directory")).unwrap();

        program(
            at,
            &format!(
                "#!/bin/sh\n: > \"{}\"\necho \"the probe ran the git it resolved\" >&2\nexit 1\n",
                ran.display(),
            ),
        );
    }

    /// What `xcode-select -p` says on a Mac with the command line tools, which
    /// is their directory and a zero — with the argument vector asserted, the
    /// way the `bwrap` stand-in asserts its own.
    #[cfg(unix)]
    const WITH_THE_TOOLS: &str =
        "#!/bin/sh\ntest \"$*\" = '-p' && echo /Library/Developer/CommandLineTools\n";

    /// And on a Mac without them, which is Apple's own sentence and a two.
    #[cfg(unix)]
    const WITHOUT_THE_TOOLS: &str = "#!/bin/sh\necho 'xcode-select: error: unable to get active \
                                     developer directory' >&2\nexit 2\n";

    /// The four shapes an account comes in, made under `home` — the same paths
    /// a session's account is mounted from.
    fn an_account(home: &Path, agent_type: store::AgentType) {
        let dirs: Vec<PathBuf> = match agent_type {
            store::AgentType::CLAUDE => vec![home.join(".claude")],
            store::AgentType::CODEX => vec![home.join(".codex")],
            store::AgentType::GROK => vec![home.join(".grok")],
            store::AgentType::OPENCODE => {
                vec![
                    home.join(".config/opencode"),
                    home.join(".local/share/opencode"),
                ]
            }
            store::AgentType::AGY => vec![home.join(".gemini/antigravity-cli")],
            other => panic!("no account of {other} to make"),
        };

        for dir in dirs {
            std::fs::create_dir_all(dir).unwrap();
        }

        if agent_type == store::AgentType::CLAUDE {
            std::fs::write(home.join(".claude.json"), "{}\n").unwrap();
        }
    }

    /// Which harnesses a machine found an account for, in the order it offered
    /// them.
    fn offered(machine: &Machine) -> Vec<store::AgentType> {
        machine
            .probed(&[], &[])
            .accounts
            .iter()
            .map(|found| crate::profiles::stored(&found.account.agent_type))
            .collect()
    }

    /// A machine whose `PATH` and home are `dir`, holding whatever the two
    /// token variables were set to.
    fn holding(dir: &Path, gh_token: Option<&str>, github_token: Option<&str>) -> Machine {
        Machine::stated(
            Platform::Linux,
            dir.as_os_str().to_owned(),
            dir.as_os_str().to_owned(),
            None,
            None,
            &Environment {
                gh_token: gh_token.map(str::to_owned),
                github_token: github_token.map(str::to_owned),
                ..home(Platform::Linux, dir)
            },
        )
    }

    /// A `git` in `dir` answering `git config --global --get user.name` with
    /// `name` and the email likewise, and saying nothing where nothing was
    /// configured — which is what a machine nobody has set up does.
    #[cfg(unix)]
    fn a_git(dir: &Path, name: Option<&str>, email: Option<&str>) {
        let said = |value: Option<&str>| match value {
            Some(value) => format!("echo '{value}'"),
            None => "exit 1".to_owned(),
        };

        program(
            &dir.join(sandbox::GIT),
            &format!(
                r#"#!/bin/sh
test "$1 $2 $3" = 'config --global --get' || exit 2
case "$4" in
  user.name) {};;
  user.email) {};;
  *) exit 1;;
esac
"#,
                said(name),
                said(email),
            ),
        );
    }

    /// And a `gh` that is logged in as somebody, or is not.
    #[cfg(unix)]
    fn a_gh(dir: &Path, token: Option<&str>) -> Gh {
        let path = dir.join(sandbox::GH);

        program(
            &path,
            &match token {
                Some(token) => format!(
                    r#"#!/bin/sh
test "$*" = 'auth token' || exit 2
echo {token}
"#
                ),
                None => "#!/bin/sh\nexit 1\n".to_owned(),
            },
        );

        Gh::running(vec![path.to_string_lossy().into_owned()])
    }

    /// Everything wanted, which is a Verkstead that has been told nothing.
    const EVERYTHING: Wanted = Wanted {
        name: true,
        email: true,
        token: true,
    };

    /// A row that is there, where which file it is, is not what is being asked
    /// about: the objective is met by a row's standing rather than by a path.
    const THERE: DependencyState = DependencyState::Present {
        at: None,
        target: None,
    };

    /// And one that is not, with nothing seen anywhere on the machine.
    const NOT_THERE: DependencyState = DependencyState::Absent {
        trouble: None,
        seen: None,
    };

    /// What one row of a reading says.
    fn state(machine: &Machine, dependency: impl Into<Row>) -> DependencyState {
        let dependency = dependency.into();

        machine
            .rows()
            .into_iter()
            .find(|row| Row::of(&row.dependency) == dependency)
            .expect("every dependency is a row")
            .state
    }

    /// The five distributions the wizard writes commands for say so in `ID`,
    /// and each of them is its own tab.
    #[test]
    fn a_distribution_is_named_by_the_id_it_calls_itself() {
        for (id, expected) in [
            ("nixos", Distro::NixOs),
            ("ubuntu", Distro::Ubuntu),
            ("fedora", Distro::Fedora),
            ("debian", Distro::Debian),
            ("arch", Distro::Arch),
        ] {
            let os_release = format!("NAME=\"Something\"\nID={id}\nVERSION_ID=\"1\"\n");

            assert_eq!(
                distro(Platform::Linux, Some(&os_release), None),
                expected,
                "{id} is its own tab",
            );
        }
    }

    /// And a derivative gets its parent's commands, which is the whole of what
    /// `ID_LIKE` is read for: Mint's `apt` line is Ubuntu's.
    #[test]
    fn a_derivative_takes_the_commands_of_the_first_parent_it_names() {
        for (os_release, expected) in [
            ("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n", Distro::Ubuntu),
            ("ID=raspbian\nID_LIKE=debian\n", Distro::Debian),
            ("ID=manjaro\nID_LIKE=arch\n", Distro::Arch),
            (
                "ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n",
                Distro::Fedora,
            ),
            ("ID=pop\nID_LIKE=ubuntu debian\n", Distro::Ubuntu),
        ] {
            assert_eq!(
                distro(Platform::Linux, Some(os_release), None),
                expected,
                "{os_release:?} is a derivative of a distribution with a command",
            );
        }
    }

    /// `ID` beats `ID_LIKE`, so a distribution with commands of its own is
    /// never read as its parent.
    #[test]
    fn the_id_is_read_before_what_it_is_like() {
        assert_eq!(
            distro(Platform::Linux, Some("ID=ubuntu\nID_LIKE=debian\n"), None),
            Distro::Ubuntu,
            "Ubuntu's own tab rather than Debian's, which is what it says it is like",
        );
    }

    /// Everything else is *other Linux*: a distribution naming nothing the
    /// wizard knows, and a machine with no such file at all.
    #[test]
    fn a_linux_naming_nothing_the_wizard_knows_is_the_generic_tab() {
        for os_release in [
            None,
            Some(""),
            Some("ID=gentoo\n"),
            Some("ID=alpine\nID_LIKE=\"\"\n"),
            Some("NAME=\"Something\"\n"),
        ] {
            assert_eq!(
                distro(Platform::Linux, os_release, None),
                Distro::OtherLinux,
                "{os_release:?} names no distribution with a command written for it",
            );
        }
    }

    /// And the platforms that have no distribution to be read never read one,
    /// whatever happens to be in a file of that name.
    #[test]
    fn the_platforms_that_are_not_a_linux_are_their_own_tab() {
        for (platform, arm64, expected) in [
            (Platform::MacOs, Some("1"), Distro::MacOs),
            (Platform::MacOs, None, Distro::MacOsIntel),
            (Platform::Windows, None, Distro::Windows),
        ] {
            assert_eq!(
                distro(platform, Some("ID=ubuntu\n"), arm64),
                expected,
                "{platform:?} is what it is whatever a file says",
            );
        }
    }

    /// And which Mac it is, is `hw.optional.arm64` and nothing else: a one is
    /// Apple silicon, and a zero or a machine that would not answer is the
    /// Intel Mac Homebrew has dropped.
    #[test]
    fn a_mac_is_apple_silicon_where_it_says_its_processor_is() {
        for (said, expected) in [
            (Some("1\n"), Distro::MacOs),
            (Some("1"), Distro::MacOs),
            (Some("0\n"), Distro::MacOsIntel),
            (Some(""), Distro::MacOsIntel),
            (None, Distro::MacOsIntel),
        ] {
            assert_eq!(
                distro(Platform::MacOs, None, said),
                expected,
                "{said:?} is what `sysctl` printed about this Mac",
            );
        }
    }

    /// And a Mac under Rosetta is an Apple-silicon Mac, which is the whole of
    /// why the question is put to `sysctl` rather than to this process.
    ///
    /// **Which this suite is the case of.** The process asking is whatever the
    /// runner is — an x86_64 one on this CI, as a translated universal binary
    /// is on an Apple-silicon Mac — and the answer is the machine's own either
    /// way: the tab is Homebrew's, whose prefix on that Mac is `/opt/homebrew`
    /// and whose formulae there have bottles.
    #[test]
    fn a_mac_under_rosetta_is_the_mac_it_is_running_on() {
        assert_eq!(
            distro(Platform::MacOs, None, Some("1\n")),
            Distro::MacOs,
            "the slice this process is says nothing about the Mac under it",
        );
    }

    /// And on a Mac the read is really made: Apple's `sysctl` is where it is
    /// said to be, and the one thing it is asked answers a yes or a no.
    ///
    /// **The claim a stated machine cannot make.** Everything above is what the
    /// wizard does with an answer, which is asked on any runner; this is that
    /// there is one to be had — the program at [`SYSCTL`], and an [`ARM64`]
    /// that is a one on an Apple-silicon Mac and absent on an Intel one, which
    /// is what [`mac`] reads.
    #[test]
    #[cfg_attr(
        not(target_os = "macos"),
        ignore = "the `sysctl` this reads is a Mac's"
    )]
    fn a_real_mac_says_which_processor_it_has() {
        assert!(
            Path::new(SYSCTL).is_file(),
            "{SYSCTL} is Apple's own and on every Mac",
        );

        assert!(
            matches!(
                sysctl(Platform::MacOs).as_deref().map(str::trim),
                None | Some("0") | Some("1"),
            ),
            "what this Mac says {ARM64} is: {:?}",
            sysctl(Platform::MacOs),
        );
    }

    /// And nothing is asked of a machine that is not a Mac: the OID is Apple's,
    /// and the `sysctl` on a Linux answers other questions.
    #[test]
    fn only_a_mac_is_asked_what_processor_it_has() {
        for platform in [Platform::Linux, Platform::Windows] {
            assert_eq!(
                sysctl(platform),
                None,
                "{platform:?} has nothing to say about hw.optional.arm64",
            );
        }
    }

    /// An os-release value is shell syntax, so it may be quoted or bare and is
    /// the same value either way.
    #[test]
    fn a_quoted_os_release_value_is_the_value_inside_the_quotes() {
        assert_eq!(said("ID=fedora\n", "ID"), Some("fedora"));
        assert_eq!(said("ID=\"fedora\"\n", "ID"), Some("fedora"));
        assert_eq!(said("ID='fedora'\n", "ID"), Some("fedora"));
        assert_eq!(
            said("ID=debian\nID_LIKE=\"ubuntu debian\"\n", "ID_LIKE"),
            Some("ubuntu debian"),
            "and a value holding several is one string, split by whoever reads it",
        );
        assert_eq!(said("ID=debian\n", "ID_LIKE"), None);
    }

    /// A harness is probed under the name a session is launched as, on the
    /// `PATH` a session gets — so a program in a directory on that list is a
    /// row that ticks.
    #[cfg(unix)]
    #[test]
    fn a_program_on_the_path_a_session_gets_is_present() {
        let dir = tempfile::tempdir().unwrap();
        program(&dir.path().join("claude"), "#!/bin/sh\n");

        let machine = machine(Platform::Linux, dir.path());

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Present {
                at: Some(dir.path().join("claude").to_string_lossy().into_owned()),
                target: None,
            },
            "the name a session launches Claude Code under is on this PATH, and \
             the row says which file that is",
        );
        assert_eq!(
            state(&machine, Row::CODEX),
            DependencyState::Absent {
                trouble: None,
                seen: None,
            },
            "and the three that are not there say so, with nothing to say about \
             it: a name on no `PATH` at all was seen nowhere",
        );
    }

    /// A harness the vendor's own installer left is a link into a versions
    /// directory, and the row that ticks for it is the row for the file that
    /// link lands on.
    ///
    /// The install this whole feature is about, asked of the wizard: the sandbox
    /// grants the directory it lands in — see [`sandbox::installs`] — so the row
    /// and the session are saying the one thing.
    #[cfg(unix)]
    #[test]
    fn a_harness_linked_into_its_own_install_under_the_home_is_present() {
        let servers_home = tempfile::tempdir().unwrap();
        let local = servers_home.path().join(".local/bin");
        let version = servers_home
            .path()
            .join(".local/share/claude/versions/0.0.0");

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        program(&version.join("claude"), "#!/bin/sh\n");
        std::os::unix::fs::symlink(version.join("claude"), local.join("claude")).unwrap();

        let machine = looking_in(&local, servers_home.path());

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Present {
                at: Some(local.join("claude").to_string_lossy().into_owned()),
                target: Some(version.join("claude").to_string_lossy().into_owned()),
            },
            "a session would follow that link and run what is at the end of it, \
             and the row says both halves: the name on the `PATH` and the \
             version it is really running",
        );
    }

    /// And the same install on a Mac started from the Dock, whose `PATH` names
    /// none of it: the row is present all the same, because the Mac floor
    /// carries the home's own `.local/bin` — see [`sandbox::composed`], and
    /// ADR-0016's *Macs*, where that is settled for this platform alone.
    ///
    /// The case the whole slice is about. launchd hands an app four system
    /// directories, so the `claude` Anthropic's installer left was a program
    /// the human had installed, the wizard said was missing, and a session
    /// could not have started either.
    #[cfg(unix)]
    #[test]
    fn a_harness_under_the_home_is_present_on_a_mac_whose_path_never_named_it() {
        let servers_home = tempfile::tempdir().unwrap();
        let local = servers_home.path().join(".local/bin");
        let version = servers_home
            .path()
            .join(".local/share/claude/versions/0.0.0");

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        program(&version.join("claude"), "#!/bin/sh\n");
        std::os::unix::fs::symlink(version.join("claude"), local.join("claude")).unwrap();

        // What an app started from the Dock is handed, and the whole of it.
        let launchd = OsString::from("/usr/bin:/bin:/usr/sbin:/sbin");

        let path = sandbox::composed(Platform::MacOs, &[], &launchd, Some(servers_home.path()));

        let machine = Machine::stated(
            Platform::MacOs,
            path.clone(),
            launchd,
            None,
            None,
            &home(Platform::MacOs, servers_home.path()),
        );

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Present {
                at: Some(local.join("claude").to_string_lossy().into_owned()),
                target: Some(version.join("claude").to_string_lossy().into_owned()),
            },
            "the row says which file a session would run and which version it \
             links into, on a `PATH` the server was started with none of",
        );

        let path = path.to_string_lossy();
        let entries: Vec<&str> = path.split(':').collect();

        assert!(
            entries
                .iter()
                .take_while(|entry| **entry != "/usr/bin")
                .any(|entry| Some(*entry) == local.to_str()),
            "and it is ahead of the system directories launchd handed over, \
             which is what makes it the one a session finds: {entries:?}",
        );
    }

    /// And a link into somewhere no session can reach, or one that leads
    /// nowhere at all, reads absent: what a row promises is a session that can
    /// start, rather than a file that happens to be on a list.
    #[cfg(unix)]
    #[test]
    fn a_harness_linking_out_of_the_home_or_to_nothing_is_absent() {
        let servers_home = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let local = servers_home.path().join(".local/bin");

        std::fs::create_dir_all(&local).unwrap();

        // An install nothing binds — an `/opt/claude`, which a session opens
        // and finds absent.
        program(&elsewhere.path().join("claude"), "#!/bin/sh\n");
        std::os::unix::fs::symlink(elsewhere.path().join("claude"), local.join("claude")).unwrap();

        // And what an uninstall leaves behind.
        std::os::unix::fs::symlink(servers_home.path().join("gone/codex"), local.join("codex"))
            .unwrap();

        let machine = looking_in(&local, servers_home.path());

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Absent {
                trouble: None,
                seen: Some(Seen::Leading {
                    at: local.join("claude").to_string_lossy().into_owned(),
                    target: elsewhere
                        .path()
                        .join("claude")
                        .to_string_lossy()
                        .into_owned(),
                }),
            },
            "a link into somewhere a session cannot reach is not a harness a \
             session has — and the row says where it leads, that being what \
             there is to do something about",
        );
        assert_eq!(
            state(&machine, Row::CODEX),
            DependencyState::Absent {
                trouble: None,
                seen: Some(Seen::Dangling {
                    at: local.join("codex").to_string_lossy().into_owned(),
                }),
            },
            "and neither is a link with nothing at the end of it, which is what \
             an uninstall leaves behind rather than a harness never installed",
        );
    }

    /// And a `claude` that is the Claude Code desktop app reads absent with the
    /// file named: a program the human really has, that is not the one a
    /// session is launched as.
    ///
    /// What the row then draws under it is the install it already draws — the
    /// CLI is installed separately, which is the whole of what there is to say
    /// about it. See [`sandbox::desktop_app`], which is the three shapes, and
    /// the tests beside it, which are each of them.
    #[test]
    fn a_claude_that_is_the_desktop_app_is_absent_with_the_file_named() {
        let profile = tempfile::tempdir().unwrap();
        let app = profile
            .path()
            .join("AppData/Local/AnthropicClaude/app-1.2.3");

        std::fs::create_dir_all(&app).unwrap();
        program(&app.join("claude.EXE"), "an Electron app\n");

        let machine = Machine::stated(
            Platform::Windows,
            app.as_os_str().to_owned(),
            app.as_os_str().to_owned(),
            Some(OsString::from(".COM;.EXE;.BAT;.CMD")),
            None,
            &home(Platform::Windows, profile.path()),
        );

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Absent {
                trouble: None,
                seen: Some(Seen::Desktop {
                    at: app.join("claude.EXE").to_string_lossy().into_owned(),
                }),
            },
            "the desktop app includes Claude Code and has no CLI on the end of \
             that name, so the row says which of the two this file is rather \
             than ticking",
        );
    }

    /// A harness on the `PATH` the *server* was started with, in a directory
    /// the composing dropped, is absent with the place it was seen: what is
    /// wanted there is a `PATH` and a restart rather than an install.
    ///
    /// The `/opt/foo/bin` case, and the `/mnt/c/...` entries WSL appends with
    /// it — a program the human really has, that no session can open.
    #[cfg(unix)]
    #[test]
    fn a_harness_on_an_entry_the_composing_dropped_is_absent_with_where_it_was_seen() {
        let servers_home = tempfile::tempdir().unwrap();
        let beyond = tempfile::tempdir().unwrap();
        let local = servers_home.path().join(".local/bin");

        std::fs::create_dir_all(&local).unwrap();
        program(&beyond.path().join("claude"), "#!/bin/sh\n");

        // A session's own `PATH` holds the entry under the home; the server's
        // holds that and the one the composing would drop.
        let machine = Machine::stated(
            Platform::Linux,
            local.as_os_str().to_owned(),
            OsString::from(format!("{}:{}", local.display(), beyond.path().display())),
            None,
            None,
            &home(Platform::Linux, servers_home.path()),
        );

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Absent {
                trouble: None,
                seen: Some(Seen::Beyond {
                    at: beyond.path().join("claude").to_string_lossy().into_owned(),
                }),
            },
            "the program is on this machine and no session is told about the \
             directory it is in, which is what the row has to say",
        );
        assert_eq!(
            state(&machine, Row::CODEX),
            DependencyState::Absent {
                trouble: None,
                seen: None,
            },
            "while a name on neither list was seen nowhere at all",
        );
    }

    /// And where a session looks is the list a session was given, in order.
    #[cfg(unix)]
    #[test]
    fn the_reading_carries_the_path_a_session_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let machine = Machine::stated(
            Platform::Linux,
            OsString::from(format!("{}:/usr/bin", dir.path().display())),
            OsString::new(),
            None,
            None,
            &home(Platform::Linux, dir.path()),
        );

        assert_eq!(
            machine.probed(&[], &[]).path,
            vec![
                dir.path().to_string_lossy().into_owned(),
                "/usr/bin".to_owned()
            ],
            "the wizard says where a session looks by saying the directories it \
             looks in, in the order it looks",
        );
    }

    /// Every name the wizard draws a row for is a name the sandbox follows into
    /// its install, because they are the one list — see [`sandbox::programs`].
    ///
    /// What this holds together is a rule and its reach: a name a row ticked for
    /// and nothing followed would be a session handed a dangling link, and a
    /// name followed with no row would be a program nobody is told to install.
    #[test]
    fn every_name_the_wizard_has_a_row_for_is_a_name_a_session_is_followed_into() {
        let mut names: Vec<&str> = std::iter::once(sandbox::GIT)
            .chain(harnesses(&[]).map(sessions::binary))
            .chain(std::iter::once(sandbox::GH))
            .collect();

        let mut followed: Vec<&str> = sandbox::programs();

        names.sort_unstable();
        followed.sort_unstable();

        assert_eq!(
            names, followed,
            "one list: a backend that lands is a row and a name followed, and \
             neither is a second place to say so",
        );
    }

    /// And a harness the human installed for themselves is one of them: the
    /// vendor's own installer puts Claude Code in `~/.local/bin`, which a
    /// session searches because the `PATH` the server was started with is what
    /// a session's is composed out of — see [`sandbox::composed`].
    ///
    /// Ahead of the system directories, which is the whole point: a
    /// distribution's package too old to connect is what a session would find
    /// otherwise, and the row would tick on the wrong one.
    #[cfg(unix)]
    #[test]
    fn a_harness_under_the_servers_own_home_is_present_and_leads_the_path() {
        let servers_home = tempfile::tempdir().unwrap();
        let local = servers_home.path().join(".local/bin");

        std::fs::create_dir_all(&local).unwrap();
        program(&local.join("claude"), "#!/bin/sh\n");

        let path = sandbox::composed(
            Platform::Linux,
            &[],
            &OsString::from(format!("{}:/usr/bin", local.display())),
            Some(servers_home.path()),
        );

        let machine = Machine::stated(
            Platform::Linux,
            path.clone(),
            OsString::from(format!("{}:/usr/bin", local.display())),
            None,
            None,
            &home(Platform::Linux, servers_home.path()),
        );

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Present {
                at: Some(local.join("claude").to_string_lossy().into_owned()),
                target: None,
            },
            "a session would find that install, so the row says so — and says \
             which file it is",
        );

        let path = path.to_string_lossy();
        let entries: Vec<&str> = path.split(':').collect();

        assert_eq!(
            entries.first().copied(),
            local.to_str(),
            "and it is the first place a session looks: {entries:?}",
        );
        assert!(
            entries.contains(&"/usr/bin"),
            "with the machine's own still under it: {entries:?}",
        );
    }

    /// On Windows a bare name is not a program at all, and what says which
    /// names are is `%PATHEXT%` — so a `claude.CMD`, which is what an npm
    /// install writes, is found and the extensionless file beside it is not.
    ///
    /// Named in the case the extension list is written in, for the reason the
    /// open rendering's own tests name one that way: the machine running this
    /// is one that tells `.CMD` and `.cmd` apart, and the machine it is about
    /// is not.
    #[test]
    fn a_windows_name_is_read_with_the_extensions_that_machine_names() {
        let dir = tempfile::tempdir().unwrap();
        program(&dir.path().join("claude.CMD"), "@echo off\n");
        program(
            &dir.path().join("codex"),
            "not a program on this platform\n",
        );

        let machine = Machine::stated(
            Platform::Windows,
            dir.path().as_os_str().to_owned(),
            dir.path().as_os_str().to_owned(),
            Some(OsString::from(".COM;.EXE;.BAT;.CMD")),
            None,
            &Environment::default(),
        );

        assert_eq!(
            state(&machine, Row::CLAUDE),
            DependencyState::Present {
                at: Some(dir.path().join("claude.CMD").to_string_lossy().into_owned()),
                target: None,
            },
            "`claude.cmd` is what an npm install writes and what this platform runs",
        );
        assert_eq!(
            state(&machine, Row::CODEX),
            DependencyState::Absent {
                trouble: None,
                seen: None,
            },
            "and a file with no extension is a shell script for a Unix, which \
             nothing on this platform can start",
        );
    }

    /// `machine` with a box that probes `probed`.
    fn annexed(machine: Machine, probed: annex::Probed) -> Machine {
        machine.annexing(Some(Arc::new(annex::Probing(probed))))
    }

    /// The WSL row is drawn on Windows, last, and nowhere else — not on a
    /// Linux handed a box, and not on a Windows with no way of having one.
    #[test]
    fn the_wsl_row_is_windows_own_and_drawn_last() {
        let dir = tempfile::tempdir().unwrap();
        let wsl = |machine: &Machine| {
            machine
                .rows()
                .iter()
                .position(|row| row.dependency == Dependency::Wsl)
        };

        let windows = annexed(machine(Platform::Windows, dir.path()), annex::Probed::NoWsl);
        assert_eq!(wsl(&windows), Some(windows.rows().len() - 1));

        for platform in [Platform::Linux, Platform::MacOs] {
            let elsewhere = annexed(machine(platform, dir.path()), annex::Probed::NoWsl);
            assert_eq!(wsl(&elsewhere), None, "{platform:?}");
        }

        assert_eq!(wsl(&machine(Platform::Windows, dir.path())), None);
    }

    /// And what it says is the probe, read as a row: no WSL is a row to tick,
    /// a restart owed and no Annex are each owed, virtualization off is
    /// refused, and an Annex that is there is present, running or not.
    #[test]
    fn the_wsl_row_reads_the_probe() {
        let dir = tempfile::tempdir().unwrap();
        let reads = |probed| {
            state(
                &annexed(machine(Platform::Windows, dir.path()), probed),
                Dependency::Wsl,
            )
        };

        assert_eq!(
            reads(annex::Probed::NoWsl),
            DependencyState::Absent {
                trouble: None,
                seen: None,
            },
        );
        assert_eq!(
            reads(annex::Probed::NeedsRestart),
            DependencyState::Owed {
                owed: Owed::Restart
            },
        );
        assert_eq!(
            reads(annex::Probed::NoDistro),
            DependencyState::Owed { owed: Owed::Annex },
        );
        assert_eq!(
            reads(annex::Probed::VirtualizationOff),
            DependencyState::Refused {
                barred: Barred::Virtualization
            },
        );

        for running in [false, true] {
            assert_eq!(
                reads(annex::Probed::Present { running }),
                DependencyState::Present {
                    at: None,
                    target: None,
                },
            );
        }
    }

    /// The sandbox row on a Mac ticks whatever is on that machine's `PATH`:
    /// `sandbox-exec` is Apple's own and there is nothing to find.
    #[test]
    fn the_sandbox_row_on_a_mac_is_answered_by_the_platform() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(
            state(&machine(Platform::MacOs, dir.path()), Dependency::Sandbox),
            DependencyState::Present {
                at: None,
                target: None,
            },
            "every Mac has `sandbox-exec`, so there is nothing to install and no \
             file the row had to go and find",
        );
    }

    /// And on Windows it is the account this Data Directory's sessions run as,
    /// which is a thing to have rather than a program to find — so a machine
    /// nobody pointed at a Data Directory is a row with no name to ask about.
    ///
    /// Whether the account is really there is the machine's answer, and this
    /// runner has no account database to give one: what the two arms come to on
    /// a Windows box is `tests/suite/account_windows.rs`.
    #[test]
    fn the_sandbox_row_on_windows_is_the_session_account() {
        let dir = tempfile::tempdir().unwrap();

        let DependencyState::Absent { trouble, seen } =
            state(&machine(Platform::Windows, dir.path()), Dependency::Sandbox)
        else {
            panic!("a machine with no Data Directory has no account to have");
        };

        assert_eq!(seen, None, "an account is nowhere on a `PATH`");
        assert!(
            trouble.is_some_and(|why| why.contains("data directory")),
            "the row says why it could not answer",
        );
    }

    /// On Linux it is a run: a machine with no `bwrap` is absent with nothing
    /// said about it, because nothing was run to say anything.
    #[test]
    fn a_linux_with_no_bwrap_is_absent_and_says_nothing() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(
            state(&machine(Platform::Linux, dir.path()), Dependency::Sandbox),
            DependencyState::Absent {
                trouble: None,
                seen: None,
            },
            "there is no such program, which is a thing to install rather than \
             a failure to report",
        );
    }

    /// And a `bwrap` that is installed and will not make a namespace is absent
    /// with what it said kept — which is the line naming the sysctl that would
    /// let it.
    #[cfg(unix)]
    #[test]
    fn a_bwrap_that_will_not_run_keeps_what_it_said() {
        let dir = tempfile::tempdir().unwrap();
        program(
            &dir.path().join(BWRAP),
            "#!/bin/sh\necho 'bwrap: No permissions to creating new namespace' >&2\nexit 1\n",
        );

        assert_eq!(
            state(&machine(Platform::Linux, dir.path()), Dependency::Sandbox),
            DependencyState::Absent {
                trouble: Some("bwrap: No permissions to creating new namespace".to_owned()),
                seen: None,
            },
            "the machine's own words, which are the ones worth reading",
        );
    }

    /// A `bwrap` that makes one ticks, and what it was asked to make is the
    /// most trivial sandbox there is.
    #[cfg(unix)]
    #[test]
    fn a_bwrap_that_makes_a_namespace_ticks() {
        let dir = tempfile::tempdir().unwrap();
        program(
            &dir.path().join(BWRAP),
            "#!/bin/sh\ntest \"$*\" = '--ro-bind / / /bin/sh -c :'\n",
        );

        assert_eq!(
            state(&machine(Platform::Linux, dir.path()), Dependency::Sandbox),
            DependencyState::Present {
                at: Some(dir.path().join(BWRAP).to_string_lossy().into_owned()),
                target: None,
            },
            "it was asked for a read-only bind of the machine and the shell's \
             own do-nothing, and the row names the `bwrap` that answered",
        );
    }

    /// And what it is asked to run is a program this machine has.
    ///
    /// The one thing the stub above cannot say. A stub agrees with whatever
    /// argument vector it is written beside, so a payload no Linux ships would
    /// pass every test here and fail on the machine — which is what `/bin/true`
    /// did: NixOS keeps `sh` in `/bin` and nothing else, so the row came back
    /// absent on a `bwrap` that worked, holding the wizard on a dependency that
    /// was already installed.
    ///
    /// Asked of the running machine rather than of a fixture, because the claim
    /// is about machines: `/bin/sh` is what POSIX obliges a Linux to have, and
    /// this is the assertion that notices the day something is chosen that is
    /// not.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_the_sandbox_row_runs_inside_is_a_program_this_machine_has() {
        assert!(
            TRIVIALLY.contains(&SHELL),
            "the vector runs whatever this names, so the two have to agree",
        );
        assert!(
            Path::new(SHELL).is_file(),
            "the sandbox row runs {SHELL} inside the namespace, and this machine \
             has no such file — every Linux has /bin/sh and not every Linux has \
             anything else",
        );
    }

    /// A Mac's `git` row is the file a session would run *and* whether running
    /// it would work: Apple's stub without the command line tools opens a
    /// dialog and exits, so the row is absent with what `xcode-select` said
    /// underneath.
    #[cfg(unix)]
    #[test]
    fn a_mac_whose_git_is_apples_is_absent_without_the_command_line_tools() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(APPLES_GIT), &ran);
        program(&dir.path().join(XCODE_SELECT), WITHOUT_THE_TOOLS);

        assert_eq!(
            state(
                &with_a_usr_bin(Platform::MacOs, dir.path()),
                Dependency::Git
            ),
            DependencyState::Absent {
                trouble: Some(
                    "xcode-select: error: unable to get active developer directory".to_owned(),
                ),
                seen: None,
            },
            "the machine's own words, which are the ones that say what to run",
        );

        assert!(
            !ran.exists(),
            "the probe ran the stub, which is the dialog it exists not to open",
        );
    }

    /// And where they are installed the same file ticks, named the way every
    /// present row is named: `xcode-select` answered for it, and the `git` it
    /// answered about is still never run.
    #[cfg(unix)]
    #[test]
    fn a_mac_whose_git_is_apples_ticks_where_the_command_line_tools_are() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(APPLES_GIT), &ran);
        program(&dir.path().join(XCODE_SELECT), WITH_THE_TOOLS);

        assert_eq!(
            state(
                &with_a_usr_bin(Platform::MacOs, dir.path()),
                Dependency::Git
            ),
            DependencyState::Present {
                at: Some(dir.path().join(APPLES_GIT).to_string_lossy().into_owned()),
                target: None,
            },
            "the tools are there, so the git under /usr/bin is a git that runs",
        );

        assert!(!ran.exists(), "and it was not what was asked");
    }

    /// A `git` that resolved anywhere else is Homebrew's or nix's or somebody's
    /// own, and is the walk alone: the `xcode-select` beside it would say the
    /// tools are missing, and it is not asked, because the question is about
    /// Apple's file rather than about the Mac.
    #[cfg(unix)]
    #[test]
    fn a_mac_whose_git_is_not_apples_is_present_with_no_tools_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(sandbox::GIT), &ran);
        program(&dir.path().join(XCODE_SELECT), WITHOUT_THE_TOOLS);

        assert_eq!(
            state(
                &with_a_usr_bin(Platform::MacOs, dir.path()),
                Dependency::Git
            ),
            DependencyState::Present {
                at: Some(dir.path().join(sandbox::GIT).to_string_lossy().into_owned()),
                target: None,
            },
            "a git nobody's dialog stands behind is a git, and this one is there",
        );

        assert!(!ran.exists(), "nothing runs the git a row is about");
    }

    /// And a Mac with Apple's `git` and no `xcode-select` to ask about it says
    /// it could not find out, which is not the same as saying the tools are
    /// missing.
    #[cfg(unix)]
    #[test]
    fn a_mac_with_no_xcode_select_says_it_could_not_ask() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(APPLES_GIT), &ran);

        let DependencyState::Absent { trouble, seen } = state(
            &with_a_usr_bin(Platform::MacOs, dir.path()),
            Dependency::Git,
        ) else {
            panic!("a stub nothing vouched for is not a git a session can use");
        };

        assert_eq!(seen, None, "the name was where a session looks");
        assert!(
            trouble.is_some_and(|why| why.contains(XCODE_SELECT)),
            "the row says which question went unasked",
        );
        assert!(!ran.exists(), "and the stub is still not run");
    }

    /// Linux is the walk alone whatever the name resolved to: a `usr/bin/git`
    /// there is whatever the distribution installed, with no dialog behind it
    /// to ask anybody about.
    #[cfg(unix)]
    #[test]
    fn a_linux_git_under_usr_bin_is_present_with_no_tools_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(APPLES_GIT), &ran);
        program(&dir.path().join(XCODE_SELECT), WITHOUT_THE_TOOLS);

        assert_eq!(
            state(
                &with_a_usr_bin(Platform::Linux, dir.path()),
                Dependency::Git
            ),
            DependencyState::Present {
                at: Some(dir.path().join(APPLES_GIT).to_string_lossy().into_owned()),
                target: None,
            },
            "the command line tools are a Mac's, and this row is unchanged by them",
        );

        assert!(!ran.exists(), "and no row anywhere runs the git it found");
    }

    /// And what the tools are asked with is a question a real Mac answers.
    ///
    /// The one thing the stubs above cannot say. A stub agrees with whatever
    /// argument vector it is written beside, so an argument no `xcode-select`
    /// takes would pass every test here and fail on the machine — the row
    /// coming back absent on a Mac whose tools are installed, which is the
    /// wizard held on a dependency that is already there.
    ///
    /// Asked of the running machine rather than of a fixture, because the claim
    /// is about machines: `xcode-select` is Apple's own and on every Mac, and
    /// [`PRINTED`] either names the tools' directory or says why there is none.
    #[test]
    #[cfg_attr(
        not(target_os = "macos"),
        ignore = "the `xcode-select` this runs is a Mac's"
    )]
    fn what_the_git_row_asks_about_the_tools_is_a_question_this_machine_answers() {
        let xcode_select = Machine::here()
            .found(XCODE_SELECT)
            .expect("every Mac has an xcode-select, on the /usr/bin a session's PATH holds");

        let run = Command::new(&xcode_select)
            .arg(PRINTED)
            .output()
            .expect("the file the walk found is one this process can start");

        let said = String::from_utf8_lossy(&run.stdout).trim().to_owned();

        if run.status.success() {
            assert!(
                Path::new(&said).is_dir(),
                "a zero from `{XCODE_SELECT} {PRINTED}` names the tools' own directory: {said:?}",
            );
        } else {
            assert!(
                words(&run.stderr).is_some(),
                "and a Mac without them says why, which is what goes under the row",
            );
        }
    }

    /// Each of the five shapes in the server's home is offered as the Profile
    /// it would be saved as, in the order the harness rows are drawn.
    ///
    /// The paths are the account's own — the wizard hands them straight back to
    /// the profile create — and the tick beside each is that harness's row,
    /// which is what says an account there is one there is anything to run.
    #[cfg(unix)]
    #[test]
    fn every_account_in_the_home_is_offered_with_its_harness_beside_it() {
        let dir = tempfile::tempdir().unwrap();

        for agent_type in [
            store::AgentType::CLAUDE,
            store::AgentType::CODEX,
            store::AgentType::GROK,
            store::AgentType::OPENCODE,
            store::AgentType::AGY,
        ] {
            an_account(dir.path(), agent_type);
        }

        // And one harness on the machine, which is what tells the ticked row
        // from the greyed ones.
        program(&dir.path().join("claude"), "#!/bin/sh\n");

        let machine = machine(Platform::Linux, dir.path());
        let accounts = machine.probed(&[], &[]).accounts;

        assert_eq!(
            offered(&machine),
            vec![
                store::AgentType::CLAUDE,
                store::AgentType::CODEX,
                store::AgentType::GROK,
                store::AgentType::OPENCODE,
                store::AgentType::AGY,
            ],
            "a home holds one account per harness, and all five are here",
        );

        assert_eq!(
            accounts[0].account,
            verkstead_render::ProfileAccount::claude(
                dir.path().join(".claude").to_string_lossy().into_owned(),
                dir.path()
                    .join(".claude.json")
                    .to_string_lossy()
                    .into_owned()
            ),
            "Claude's is the pair, which is what a session mounts and what the \
             profile create is handed",
        );
        assert_eq!(
            accounts[3].account,
            verkstead_render::ProfileAccount::home(
                verkstead_render::AgentType::OPENCODE,
                dir.path().to_string_lossy().into_owned()
            ),
            "and opencode's is the home its XDG directories are under, which is \
             the home itself",
        );
        assert_eq!(
            accounts[4].account,
            verkstead_render::ProfileAccount::home(
                verkstead_render::AgentType::AGY,
                dir.path().join(".gemini").to_string_lossy().into_owned()
            ),
            "and agy's is `~/.gemini`, the directory it keeps its own inside",
        );

        assert!(
            accounts[0].harness,
            "the account whose harness is on this machine is one to offer ticked",
        );
        assert!(
            accounts[1..].iter().all(|found| !found.harness),
            "and the four whose binaries are missing are not accounts to make a \
             Profile of yet",
        );
    }

    /// An `opencode` on the 1.x line is a row with work to do rather than a row
    /// that ticks, and the row says which release it found.
    ///
    /// **The one row that asks a version.** The port to opencode 2 took the 1.x
    /// backend with it, so a session started on a 1.x binary is refused at the
    /// press (see [`releases`]) — and a row that ticked on it would call this
    /// machine ready for work that press refuses. The reading is the press's
    /// own, run against a probe home under this machine's Data Directory.
    #[cfg(unix)]
    #[test]
    fn an_opencode_on_the_1x_line_is_a_row_with_work_to_do() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join("opencode");

        // What the last of the 1.x line really prints for `--version`.
        program(&at, "#!/bin/sh\necho 1.19.6\n");

        let machine = machine(Platform::Linux, dir.path()).against(dir.path());

        assert_eq!(
            machine.harness_row(store::AgentType::OPENCODE),
            DependencyState::Absent {
                trouble: None,
                seen: Some(Seen::TooOld {
                    at: at.to_string_lossy().into_owned(),
                    version: "1.19.6".to_owned(),
                }),
            },
        );

        // And the 2.x line, which prints its own name and a `v` in front of the
        // version, is the row ticking with the file named the way every other
        // present row names one.
        program(&at, "#!/bin/sh\necho 'opencode v2.4.2'\n");

        assert_eq!(
            machine.harness_row(store::AgentType::OPENCODE),
            DependencyState::Present {
                at: Some(at.to_string_lossy().into_owned()),
                target: None,
            },
        );
    }

    /// And a harness that answers with no version in it is the walk's own
    /// answer and nothing more: this adds the one suspicion it can name and no
    /// others.
    ///
    /// Which is also every other harness's row. A `claude` is asked nothing at
    /// all — there being no two lines of it to tell apart — so a `claude` that
    /// printed `1.0.0` would tick like any other.
    #[cfg(unix)]
    #[test]
    fn a_harness_that_says_no_version_is_left_as_the_walk_found_it() {
        let dir = tempfile::tempdir().unwrap();

        // An `opencode` that answers `--version` the way a program that is not
        // opencode answers it, and a `claude` on the 1.x line of its own.
        program(
            &dir.path().join("opencode"),
            "#!/bin/sh\necho 'GNU bash, version 5.2.37(1)-release'\n",
        );
        program(&dir.path().join("claude"), "#!/bin/sh\necho 1.19.6\n");

        let machine = machine(Platform::Linux, dir.path()).against(dir.path());

        for (agent_type, program) in [
            (store::AgentType::OPENCODE, "opencode"),
            (store::AgentType::CLAUDE, "claude"),
        ] {
            assert_eq!(
                machine.harness_row(agent_type),
                DependencyState::Present {
                    at: Some(dir.path().join(program).to_string_lossy().into_owned()),
                    target: None,
                },
            );
        }
    }

    /// And a machine with no Data Directory asks the harness nothing, however
    /// old the install is.
    ///
    /// **Because the probe writes before it answers.** `opencode --version`
    /// puts its whole directory skeleton down first, so a reading made with
    /// *nowhere* to keep anything — `lib`'s own `nowhere`, which is an empty
    /// path and what every router built with no Data Directory carries — would
    /// land that skeleton in whatever directory the process was standing in.
    /// The row is the `PATH` walk's own answer there.
    #[cfg(unix)]
    #[test]
    fn a_machine_with_nowhere_to_keep_anything_asks_no_release() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join("opencode");

        program(&at, "#!/bin/sh\necho 1.19.6\n");

        let machine = machine(Platform::Linux, dir.path()).against(Path::new(""));

        assert_eq!(
            machine.harness_row(store::AgentType::OPENCODE),
            DependencyState::Present {
                at: Some(at.to_string_lossy().into_owned()),
                target: None,
            },
        );
    }

    /// And an account whose `opencode` is the 1.x line is still an account to
    /// take on: a card is about whether the harness is installed, and the
    /// release is the Profile's own row to say.
    ///
    /// **Which is the one place a card reads its row less strictly than the
    /// tick does** — see [`installed_at_all`]. The Profile made here reads
    /// `HarnessTooOld` until the install is lifted, pointing at setup, and a
    /// card saying *OpenCode isn't on this machine* over an opencode that is
    /// on it would be the one sentence in this step that is not true.
    #[cfg(unix)]
    #[test]
    fn an_account_whose_opencode_is_the_1x_line_is_still_offered() {
        let dir = tempfile::tempdir().unwrap();

        an_account(dir.path(), store::AgentType::OPENCODE);
        program(&dir.path().join("opencode"), "#!/bin/sh\necho 1.19.6\n");

        let machine = machine(Platform::Linux, dir.path()).against(dir.path());
        let probed = machine.probed(&[], &[]);

        let [found] = probed.accounts.as_slice() else {
            panic!("the one account in this home: {:?}", probed.accounts);
        };

        assert!(
            found.harness,
            "the harness is installed, which is what the card asks",
        );

        assert!(
            !there(&probed.dependencies, Row::OPENCODE),
            "and the row it was read off still says there is work to do",
        );
    }

    /// Half a shape is no account. Every path of it has to be there, because
    /// every one of them is mounted — and a row offered here that the profile
    /// create would refuse is a tick that saves nothing.
    #[cfg(unix)]
    #[test]
    fn a_shape_that_is_only_half_there_is_not_offered() {
        let dir = tempfile::tempdir().unwrap();

        // Claude's directory without the config file beside it, which is an
        // account the profile create refuses as `ConfigMissing`.
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();

        // And an opencode home with the config directory and no data
        // directory, which is the half of it the account is *not* in.
        std::fs::create_dir_all(dir.path().join(".config/opencode")).unwrap();

        // And a bare `~/.gemini`, which is what Gemini CLI leaves behind
        // rather than an Antigravity CLI account.
        std::fs::create_dir_all(dir.path().join(".gemini")).unwrap();
        std::fs::write(dir.path().join(".gemini/settings.json"), "{}\n").unwrap();

        assert_eq!(
            offered(&machine(Platform::Linux, dir.path())),
            Vec::new(),
            "none is a whole account, so none is offered",
        );
    }

    /// Where the home is, is the platform's own question: a Windows machine
    /// keeps it in `%USERPROFILE%`, and a `HOME` there was set by somebody's
    /// shell.
    #[test]
    fn a_windows_machine_looks_in_the_user_profile() {
        let dir = tempfile::tempdir().unwrap();
        an_account(dir.path(), store::AgentType::CODEX);

        assert_eq!(
            offered(&machine(Platform::Windows, dir.path())),
            vec![store::AgentType::CODEX],
            "the profile is where a Windows account is kept, and the shape under \
             it is the one a session mounts",
        );

        let shells_home = Machine::stated(
            Platform::Windows,
            OsString::new(),
            OsString::new(),
            None,
            None,
            &Environment {
                home: Some(dir.path().to_owned()),
                ..Environment::default()
            },
        );

        assert_eq!(
            offered(&shells_home),
            Vec::new(),
            "and a Windows machine naming no profile has no home to look in, \
             whatever a shell set HOME to",
        );
    }

    /// A machine that names no home at all is a machine with nowhere to look,
    /// which is nothing offered rather than a search.
    #[test]
    fn a_machine_with_no_home_offers_nothing() {
        for platform in [Platform::Linux, Platform::MacOs, Platform::Windows] {
            let nowhere = Machine::stated(
                platform,
                OsString::new(),
                OsString::new(),
                None,
                None,
                &Environment::default(),
            );

            assert_eq!(
                offered(&nowhere),
                Vec::new(),
                "{platform:?} says where a home is, and this one says nothing",
            );
        }
    }

    /// The objective wants a sandbox, `git` and *one* harness — so four rows
    /// left unticked hold nothing up, and `gh` holds nothing up at all.
    #[test]
    fn one_harness_meets_the_step_and_gh_never_gates() {
        let rows = |claude, gh| {
            vec![
                row(Row::Sandbox, THERE),
                row(Row::Git, THERE),
                row(Row::CLAUDE, claude),
                row(Row::CODEX, NOT_THERE),
                row(Row::GROK, NOT_THERE),
                row(Row::OPENCODE, NOT_THERE),
                row(Row::AGY, NOT_THERE),
                row(Row::Gh, gh),
            ]
        };

        assert!(
            dependencies_met(&rows(THERE, NOT_THERE)),
            "one harness is what a Profile runs under, and `gh` is a choice",
        );
        assert!(
            !dependencies_met(&rows(NOT_THERE, THERE)),
            "and no harness at all is a machine that can run no session",
        );
    }

    /// And the sandbox row holds the step on every platform, Windows' account
    /// included: a machine with no account starts no session, so a row that
    /// does not tick is a wizard that does not move on.
    #[test]
    fn a_sandbox_row_that_is_not_there_holds_the_step() {
        let met = |sandbox| {
            dependencies_met(&[
                row(Row::Sandbox, sandbox),
                row(Row::Git, THERE),
                row(Row::CLAUDE, THERE),
            ])
        };

        assert!(met(THERE));
        assert!(
            !met(no_account("there is no such account".to_owned())),
            "a Windows machine the elevated verb has never been run on can run \
             no session, so the step it holds up is this one",
        );
    }

    /// A run's word about a row goes under the row until the machine has the
    /// thing, and then it goes away.
    ///
    /// **Which is the one thing a run holding its rows for the life of a server
    /// costs.** The row a dialog was dismissed over is the row somebody goes and
    /// installs by hand off the hint screen, and it ticks there under the
    /// counter a moment later — so a reading that carried the refusal with it
    /// would draw a green tick with *user canceled* underneath, and go on doing
    /// it for as long as this Verkstead is up.
    #[test]
    fn what_a_run_made_of_a_row_goes_when_the_machine_has_the_thing() {
        let refused = || {
            let failed = InstallState::Failed {
                why: "Error: (-128) User canceled.".to_owned(),
            };

            Some((over(), vec![(Row::Sandbox, failed)]))
        };

        let (_, still_missing) = installing(vec![row(Row::Sandbox, NOT_THERE)], refused());

        assert!(
            matches!(still_missing[0].install, InstallState::Failed { .. }),
            "a row the run could not install says so while it is still missing",
        );

        let (_, installed_by_hand) = installing(vec![row(Row::Sandbox, THERE)], refused());

        assert_eq!(
            installed_by_hand[0].install,
            InstallState::Idle,
            "and says nothing at all once the machine has it: the probe is the \
             answer, and the run is what happened on the way to it",
        );
    }

    /// A run that is over, for the reading above: what it says of itself is not
    /// what is being asked about there.
    fn over() -> RunView {
        RunView {
            phase: RunPhase::Done,
            status: "1 of 1 couldn't be installed.".to_owned(),
            done: 1,
            total: 1,
            cancelling: false,
        }
    }

    /// The two fields git asks for come off the machine's own global config,
    /// labelled with where they were found.
    #[cfg(unix)]
    #[test]
    fn the_author_is_prefilled_from_the_machines_global_git_config() {
        let dir = tempfile::tempdir().unwrap();
        a_git(dir.path(), Some("Ada Lovelace"), Some("ada@example.com"));
        let gh = a_gh(dir.path(), None);

        let prefill = holding(dir.path(), None, None).prefilled(&gh, EVERYTHING);

        assert_eq!(
            prefill.name,
            Some(prefilled("Ada Lovelace".to_owned(), Source::GitConfig)),
        );
        assert_eq!(
            prefill.email,
            Some(prefilled("ada@example.com".to_owned(), Source::GitConfig)),
        );
    }

    /// And a machine whose git config says nothing leaves them empty, which is
    /// a field to type in rather than a wrong one to correct.
    #[cfg(unix)]
    #[test]
    fn a_machine_that_names_no_author_prefills_nothing() {
        let dir = tempfile::tempdir().unwrap();
        a_git(dir.path(), None, None);
        let gh = a_gh(dir.path(), None);

        let prefill = holding(dir.path(), None, None).prefilled(&gh, EVERYTHING);

        assert_eq!(prefill.name, None);
        assert_eq!(prefill.email, None);
        assert_eq!(prefill.token, None, "and no `gh` logged in is no token");
    }

    /// A machine with no `git` at all is the same nothing: the step above the
    /// git one is where that is put right, and this one has nothing to offer
    /// until it is.
    #[cfg(unix)]
    #[test]
    fn a_machine_with_no_git_prefills_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let gh = a_gh(dir.path(), None);

        let prefill = holding(dir.path(), None, None).prefilled(&gh, EVERYTHING);

        assert_eq!(prefill.name, None);
        assert_eq!(prefill.email, None);
    }

    /// And a Mac whose `git` is Apple's stub prefills nothing without running
    /// it, which is the dependency row's rule kept by the one other thing that
    /// holds a resolved `git`.
    ///
    /// A `git config` on a Mac with no command line tools opens Apple's install
    /// dialog exactly as any other invocation of that file does — see
    /// [`Machine::git`], which asks `xcode-select` rather than run it. The step
    /// after it would have put that dialog on the machine's screen anyway, with
    /// nobody standing at it, for two fields the human can type.
    #[cfg(unix)]
    #[test]
    fn a_macs_git_step_never_runs_apples_stub_either() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        a_git_nothing_runs(&dir.path().join(APPLES_GIT), &ran);
        program(&dir.path().join(XCODE_SELECT), WITHOUT_THE_TOOLS);
        let gh = a_gh(dir.path(), None);

        let prefill = with_a_usr_bin(Platform::MacOs, dir.path()).prefilled(&gh, EVERYTHING);

        assert_eq!(
            prefill.name, None,
            "nothing was asked, so nothing is offered"
        );
        assert_eq!(prefill.email, None);
        assert!(
            !ran.exists(),
            "and the stub was not run, which is the dialog it exists not to open",
        );
    }

    /// And where the tools are installed the same file is asked after all: what
    /// the guard is about is the stub rather than Apple's `git`.
    #[cfg(unix)]
    #[test]
    fn a_macs_git_step_reads_apples_git_where_the_tools_are_installed() {
        let dir = tempfile::tempdir().unwrap();
        let apples = dir.path().join(APPLES_GIT);

        std::fs::create_dir_all(apples.parent().unwrap()).unwrap();
        a_git(apples.parent().unwrap(), Some("Ada Lovelace"), None);
        program(&dir.path().join(XCODE_SELECT), WITH_THE_TOOLS);
        let gh = a_gh(dir.path(), None);

        let prefill = with_a_usr_bin(Platform::MacOs, dir.path()).prefilled(&gh, EVERYTHING);

        assert_eq!(
            prefill.name,
            Some(prefilled("Ada Lovelace".to_owned(), Source::GitConfig)),
            "a git the command line tools stand behind is a git to read a config out of",
        );
    }

    /// The token comes out of the server's own environment first, in the order
    /// `gh` itself reads the two variables — and which of them held it is what
    /// the field is labelled with.
    #[cfg(unix)]
    #[test]
    fn the_token_is_prefilled_from_gh_token_before_github_token() {
        let dir = tempfile::tempdir().unwrap();
        let gh = a_gh(dir.path(), Some("ghp_thehostslogin"));

        assert_eq!(
            holding(dir.path(), Some("ghp_first"), Some("ghp_second"))
                .prefilled(&gh, EVERYTHING)
                .token,
            Some(prefilled("ghp_first".to_owned(), Source::GhToken)),
        );

        assert_eq!(
            holding(dir.path(), None, Some("ghp_second"))
                .prefilled(&gh, EVERYTHING)
                .token,
            Some(prefilled("ghp_second".to_owned(), Source::GithubToken)),
            "and the second variable where the first said nothing",
        );

        assert_eq!(
            holding(dir.path(), Some("   "), Some("ghp_second"))
                .prefilled(&gh, EVERYTHING)
                .token,
            Some(prefilled("ghp_second".to_owned(), Source::GithubToken)),
            "a variable set to nothing but spaces holds no token",
        );
    }

    /// And the host's own `gh` where the environment holds neither, which is
    /// the one of the three that is a process.
    #[cfg(unix)]
    #[test]
    fn the_token_falls_back_to_the_login_the_host_gh_is_holding() {
        let dir = tempfile::tempdir().unwrap();
        let gh = a_gh(dir.path(), Some("ghp_thehostslogin"));

        assert_eq!(
            holding(dir.path(), None, None)
                .prefilled(&gh, EVERYTHING)
                .token,
            Some(prefilled("ghp_thehostslogin".to_owned(), Source::HostGh)),
        );
    }

    /// A field Verkstead has already been told is not prefilled at all, and the
    /// probe behind it is not made: what the human is looking at is what is
    /// written down, and a token already configured is one this endpoint has no
    /// business handing back to a browser.
    #[cfg(unix)]
    #[test]
    fn a_field_that_is_already_configured_is_not_prefilled() {
        let dir = tempfile::tempdir().unwrap();
        a_git(dir.path(), Some("Ada Lovelace"), Some("ada@example.com"));
        let gh = a_gh(dir.path(), Some("ghp_thehostslogin"));

        let prefill = holding(dir.path(), Some("ghp_first"), None).prefilled(
            &gh,
            Wanted {
                name: false,
                email: true,
                token: false,
            },
        );

        assert_eq!(prefill.name, None, "the name is Verkstead's own already");
        assert_eq!(prefill.token, None, "and so is the token");
        assert_eq!(
            prefill.email,
            Some(prefilled("ada@example.com".to_owned(), Source::GitConfig)),
            "and the one field that is still missing is the one that is offered",
        );
    }

    /// The verdict is reached once and stands: a second reading of steps that
    /// say something else does not move it.
    #[tokio::test]
    async fn the_mode_is_settled_by_the_first_reading_and_by_no_other() {
        let unmet = StepsView {
            dependencies: true,
            accounts: false,
            git: true,
        };
        let met = StepsView {
            dependencies: true,
            accounts: true,
            git: true,
        };

        let onboarding = Onboarding::probing(
            Machine::stated(
                Platform::Linux,
                OsString::new(),
                OsString::new(),
                None,
                None,
                &Environment::default(),
            ),
            None,
        );

        assert!(
            onboarding.mode(unmet, false).await,
            "the objective was not met"
        );
        assert!(
            onboarding.mode(met, false).await,
            "and a Profile made since is a step that ticks under a mode that stays on",
        );
    }

    /// And the wizard finishing is the one thing inside a run that takes it
    /// off.
    #[tokio::test]
    async fn the_wizard_finishing_takes_the_mode_off_for_the_rest_of_the_run() {
        let unmet = StepsView {
            dependencies: false,
            accounts: false,
            git: false,
        };

        let onboarding = Onboarding::probing(
            Machine::stated(
                Platform::Linux,
                OsString::new(),
                OsString::new(),
                None,
                None,
                &Environment::default(),
            ),
            None,
        );

        assert!(onboarding.mode(unmet, false).await);

        onboarding.finished();

        assert!(
            !onboarding.mode(unmet, false).await,
            "the steps still stand unmet, and the mode is off all the same: what \
             the wizard saved is what the next start will read",
        );
    }

    /// And a kept server never enters it, whatever its steps say: nothing
    /// would ever clear it.
    #[tokio::test]
    async fn a_kept_server_settles_the_mode_off_over_steps_that_stand_unmet() {
        let unmet = StepsView {
            dependencies: false,
            accounts: false,
            git: false,
        };

        let onboarding = Onboarding::probing(
            Machine::stated(
                Platform::Linux,
                OsString::new(),
                OsString::new(),
                None,
                None,
                &Environment::default(),
            ),
            None,
        );

        assert!(!onboarding.mode(unmet, true).await);
        assert!(
            !onboarding.wizarding(),
            "and a press is answered the way the reading is: there is no wizard here",
        );
    }

    /// The Components pane's press is the wizard's run for the WSL row, taken
    /// once the wizard is over, where the wizard's own press is not — and
    /// refused beside a run that is going, the way the wizard's is.
    #[tokio::test]
    async fn the_components_press_is_taken_after_the_wizard_is_over() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        let onboarding = Onboarding::probing(
            Machine::stated(
                Platform::Linux,
                OsString::new(),
                OsString::new(),
                None,
                None,
                &Environment::default(),
            ),
            None,
        );

        onboarding.finished();

        assert_eq!(
            onboarding
                .install(&settings, vec![Dependency::Git], &[], None)
                .await,
            Err(Refusal::Over),
        );
        assert_eq!(onboarding.annex(&settings, None).await, Ok(()));

        let (run, rows) = onboarding.installer.reading().expect("the press's run");

        assert_eq!(rows.len(), 1, "the WSL row alone: {rows:?}");
        assert_eq!(rows[0].0, Row::Wsl);
        assert_eq!(run.phase, verkstead_render::RunPhase::Done);
    }
}

//! Installing what the wizard's first step is missing: what the ticked rows
//! come to as commands, and the run that raises them.
//!
//! **The wizard used to draw a command per row and wait.** Every tab of that is
//! still written down — see `web/src/setup/instructions.ts` — because a machine
//! Verkstead cannot install on has to say what to type instead. What this
//! module is, is the other answer: the human ticks the rows they want, presses
//! Next once, and Verkstead installs them.
//!
//! **One press is one dialog.** Every package this distribution carries goes
//! into one command — `apt-get update; apt-get install -y bubblewrap git nodejs
//! npm`, with the `npm install -g` for a ticked npm harness joined onto the
//! same shell line — raised once through the [`Elevate`] handle whatever
//! started this server handed over. A second password dialog for a second
//! package would be a wizard nobody finishes, which is also why the one thing
//! in front of the install is there: an archive list a few weeks old is an
//! install that fails fetching a version the pool has dropped, and there is no
//! second dialog to try again on. See [`Packager::refresh`].
//!
//! **The privilege is the app's rather than this server's.** Nothing here runs
//! `sudo` and nothing here is installed setuid: the handle is the platform's own
//! password dialog put in front of one command, and a server handed none — a
//! unit file's, with nobody at that machine to ask — installs nothing at all and
//! says so on every ticked row. See [`crate::remote::Elevate`], which is the
//! same seam the Tailscale operator grant is taken through.
//!
//! **A run is a sequence of units, and a unit is one command.** The elevated
//! batch is the first of them, and a unit covers the rows it installs — so a
//! refusal lands on every row of that unit and on nothing else, and a row this
//! machine has no command for is failed before anything is raised, with a
//! sentence saying so where the hint screen draws it.
//!
//! **And the three rows that are not a package run as the user, after it.**
//! Claude Code is Anthropic's own installer, Grok Build is xAI's and the
//! Antigravity CLI is Google's — see [`CLAUDE`], [`GROK`] and [`AGY`] — and each
//! of them installs under the home of whoever ran it, so
//! raising either behind the password dialog would leave a harness in root's
//! home where no session could reach it. Neither needs the privilege in the
//! first place. What they land in is written to `session_path` instead, which is
//! what puts the row on the next probe and the program on the next session's
//! `PATH` with no shell profile edited and nothing restarted — see
//! [`crate::sandbox::installed_into`].
//!
//! **A Mac's packages are Homebrew's, and Homebrew refuses to run as root.** So
//! there the order is the other way up: every ticked row Homebrew carries is a
//! `brew install` of its own, run as the user, and the one thing that is ever
//! raised is the step that makes Homebrew's prefix on a Mac that has no `brew`
//! yet. That is the whole of what Homebrew's own installer would have called
//! `sudo` for, so the installer after it runs as the user too and asks for
//! nothing — see [`homebrew`], and [`Chain`], which is what makes a prefix
//! nobody could make fail every `brew` line behind it rather than each of them
//! separately. The two vendors' own installers are the same unit there as
//! everywhere else, wanting no Homebrew and raising nothing.
//!
//! **And a Windows machine raises everything.** There the dialog is UAC and
//! what is behind it is the same user with their administrator token, so
//! `%USERPROFILE%` is still the human's own: a vendor's installer raised there
//! lands where a session looks, which is what made the Unix arm keep those two
//! out of the dialog in the first place. So every ticked row is one raised unit
//! — `winget` for the packages, `npm install -g` for the two harnesses that
//! come off npm, and the vendors' PowerShell installers — and the sandbox row is
//! the one thing here that is not an install at all: it is the local account
//! this Data Directory's sessions run as, made by Verkstead's own elevated verb
//! and then granted on the named pipe without anything being restarted. See
//! [`windows`], and [`crate::pipe::granted`].
//!
//! **Nothing runs while nobody is looking.** A run is started by a press and
//! ends by itself; between presses the wizard is the probe it always was — a
//! `PATH` walked and one `bwrap` run — which is also what says a row that was
//! installing has landed. There is no sweep here and nothing is written down: a
//! run belongs to the life of this server, and a restart has none.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use base64::Engine;
use verkstead_render::{Distro, InstallState, RunPhase, RunView};

use super::{Machine, Row, SHELL};
use crate::annex::flake::{self, Binary};
use crate::annex::{Backend, Inside, Keeping, Probed, image, pinning};
use crate::platform::Platform;
use crate::remote::{Elevate, Raised};
use crate::settings::Settings;

/// Every row of the step a run knows by name, in the order the wizard draws
/// them: the two it gates on, every built-in harness in
/// [`crate::harness::every`]'s order — a built-in plugin's among them — and
/// the two optional rows. A harness an installed plugin declares, which the
/// wizard draws after the built-ins, is placed there by [`place`].
///
/// Which is the order a run works through them in and the order the packages
/// are named in. The same order [`Machine::rows`] probes in, held to it by
/// `the_rows_are_worked_in_the_order_the_wizard_draws_them`: a run installing in
/// one order under a page listing in another would be two accounts of one
/// press.
fn rows() -> Vec<Row> {
    [Row::Sandbox, Row::Git]
        .into_iter()
        .chain(crate::harness::every().map(|(agent_type, _)| Row::Harness(agent_type)))
        .chain([Row::Gh, Row::Wsl])
        .collect()
}

/// The program an npm harness is installed with, and the name whose absence
/// puts node into the elevated batch.
const NPM: &str = "npm";

/// One harness npm carries: the package installed, and the package it
/// replaces where it replaces one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Npm {
    /// What `npm install -g` is named.
    package: &'static str,

    /// And what `npm uninstall -g` is named in front of it, where this package
    /// is the successor to another — see [`OPENCODE_1`].
    replacing: Option<&'static str>,
}

/// opencode, which is the one harness here that has a package to replace.
///
/// **`@opencode/cli` is opencode 2 and `opencode-ai` is opencode 1**, and the
/// port to 2.x dropped the 1.x backend: setup is the upgrade path it left, so
/// a machine on the old package comes out of a press on the new one. See
/// [`OPENCODE_1`] for why the old one has to go rather than be installed over.
///
/// Read off the registry at **2.4.2**: `@opencode/cli` names twelve native
/// packages as optional dependencies — `-linux-x64`, `-linux-arm64`,
/// `-darwin-x64`, `-darwin-arm64`, `-windows-x64`, `-windows-arm64` and the
/// `baseline` and `musl` variants of those — so every machine the wizard
/// installs on has one, Intel Macs included. `opencode-ai`'s own `latest` is
/// still `1.19.6`.
const OPENCODE: Npm = Npm {
    package: "@opencode/cli",
    replacing: Some(OPENCODE_1),
};

/// The package opencode 1 came in, which a press takes off the machine before
/// it installs opencode 2.
///
/// **Both packages ship a program called `opencode`, and npm refuses the
/// second.** Measured against npm 11.19 and `@opencode/cli` 2.4.2: an
/// `npm install -g @opencode/cli` onto a prefix whose `bin/opencode` is
/// `opencode-ai`'s exits non-zero with `EEXIST … Remove the existing file and
/// try again`, and installs nothing at all. So an upgrade that left the old
/// package where it was would be a press that changed nothing, and the row
/// would stay exactly as it was underneath it.
///
/// **And taking it off a machine that never had it costs nothing**: the same
/// npm answers `npm uninstall -g opencode-ai` with `up to date` and an exit of
/// 0 where there is no such package, which is what lets the removal stand in
/// front of every install of this row rather than behind a question about what
/// is installed.
const OPENCODE_1: &str = "opencode-ai";

/// What that absence adds, which is the same two packages on all three package
/// managers.
const NODE: &[&str] = &["nodejs", "npm"];

/// What a skipped row reads.
const CANCELLED: &str = "Cancelled.";

/// The directory under the home a local install lands in, and the one a Mac
/// session reaches whichever way Verkstead was started: it leads the Mac floor
/// — see ADR-0016's *Macs*, and `sandbox`'s `composed`.
const LOCAL_BIN: &str = ".local/bin";

/// Anthropic's own installer, which is what a ticked Claude row runs.
///
/// **The command the wizard already shows**, and the install that stays
/// current: a distribution's `claude` can be too old to connect at all, which is
/// why the tab leads with this one and why the npm package — `npm install -g
/// @anthropic-ai/claude-code` — is not what the run installs. See
/// `web/src/setup/instructions.ts`, where the same line is written for the human
/// who has to type it on a machine Verkstead cannot install on.
const CLAUDE: Vendor = Vendor {
    who: "Anthropic",
    line: "curl -fsSL https://claude.ai/install.sh | bash",
    lands: LOCAL_BIN,
};

/// And xAI's, which is what a ticked Grok Build row runs.
///
/// The line and the directory are the ones the script its install page serves
/// really uses: `$HOME/.grok/bin` where `GROK_BIN_DIR` says nothing, with the
/// binary linked from a downloads directory beside it. Anywhere outside that
/// home is somewhere an unelevated run could not write in any case, which is why
/// the directory under it is the one worth putting on a session's `PATH`.
const GROK: Vendor = Vendor {
    who: "xAI",
    line: "curl -fsSL https://x.ai/cli/install.sh | bash",
    lands: ".grok/bin",
};

/// And Google's, which is what a ticked Antigravity CLI row runs on a Linux and
/// on either Mac.
///
/// The line and the directory are the ones the script really uses: one file at
/// `$HOME/.local/bin/agy`, with no versions directory beside it and no link, and
/// no shell profile edited — `agy install` after it may, which this runs none
/// of. The script downloads from Google's manifest service, checks a SHA-512,
/// and refuses to overwrite an `agy` already there, agy updating itself in the
/// background. `.local/bin` is on the floor every session is composed from, so
/// what the unit writes to `session_path` is a directory a session reaches
/// already.
///
/// No distribution, Homebrew or npm carries agy, so this is the row's only arm
/// everywhere but Windows.
const AGY: Vendor = Vendor {
    who: "Google",
    line: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
    lands: LOCAL_BIN,
};

/// Anthropic's installer on Windows, which is the PowerShell one.
///
/// The same install and the same landing place said the way this platform
/// spells them: `%USERPROFILE%\.local\bin`, which is what a ticked row writes to
/// `session_path`. The line is the one the wizard's own Windows tab shows — see
/// `web/src/setup/instructions.ts`.
const CLAUDE_ON_WINDOWS: Vendor = Vendor {
    who: "Anthropic",
    line: "irm https://claude.ai/install.ps1 | iex",
    lands: r".local\bin",
};

/// And xAI's, which is the PowerShell one too.
const GROK_ON_WINDOWS: Vendor = Vendor {
    who: "xAI",
    line: "irm https://x.ai/cli/install.ps1 | iex",
    lands: r".grok\bin",
};

/// And Google's, which is the PowerShell one too.
///
/// It lands `agy.exe` in `%LOCALAPPDATA%\agy\bin`, per user, and that directory
/// is what a ticked row writes to `session_path`. Read off the script on winvm
/// (agy 1.4.12): it copies the binary there and then runs `agy install`, which
/// puts the directory in front of the user's own `PATH` in the registry — a
/// `PATH` the server already running never rereads, so `session_path` is still
/// what a session finds it by. Said under the home, as every vendor's landing
/// place is here: `%LOCALAPPDATA%` is `%USERPROFILE%\AppData\Local` unless a
/// roaming profile has moved it, and the elevated run is the same user's.
const AGY_ON_WINDOWS: Vendor = Vendor {
    who: "Google",
    line: "irm https://antigravity.google/cli/install.ps1 | iex",
    lands: r"AppData\Local\agy\bin",
};

/// What installs a package on Windows: the word in front of every id, and what
/// goes after it.
///
/// **Answering no questions**, which is the same rule the three Linux package
/// managers' `-y` is here for: an install behind a password dialog has nobody
/// at a terminal to say yes. `--exact` because `--id` is a substring match
/// without it and two matches is a refusal; the two agreements because winget
/// stops for the source's on its first run and for a package's whenever there
/// is one; and `--silent` because an installer drawing its own windows on a
/// machine nobody is looking at is an install that never finishes.
///
/// The hint screen's Windows tab shows the bare line instead — a human at a
/// terminal is exactly who can answer what this has to answer in advance. See
/// `web/src/setup/instructions.ts`.
const WINGET: &str = "winget install --id";
const UNATTENDED: &str = "--exact --silent --accept-package-agreements --accept-source-agreements";

/// The node winget carries, which is what an npm harness is installed under
/// where this machine has no `npm`.
const NODE_ON_WINDOWS: &str = "OpenJS.NodeJS";

/// And the verb that makes the account a Windows session runs as, which is the
/// whole of what the sandbox row there installs.
///
/// Verkstead's own binary and an administrator's call (ADR-0014, *Amended: the
/// Sandbox is an account*) — which is what the runas arm is: the elevated
/// terminal the doc used to send somebody to, raised for them instead.
const MAKE_THE_ACCOUNT: &str = "session-account create --data-dir";

/// The program every install on a Mac goes through, and the name whose absence
/// puts Homebrew's own two units in front of them.
const BREW: &str = "brew";

/// Where Homebrew installs, which on the one Mac that reaches this is Apple
/// silicon's prefix and no other.
///
/// **Said rather than worked out, the machine having already answered.** The
/// line used to ask `uname -m` and fall back to Intel's `/usr/local`, from when
/// one Mac tab covered both. [`plan`] sends an Intel Mac to [`intel`] now, so
/// [`homebrew`] is reached for `Distro::MacOs` alone — the Mac
/// `hw.optional.arm64` said was Apple's, see `onboarding::mac` — and
/// `/opt/homebrew` is the only prefix this arm can rightly make.
///
/// **And `uname -m` was the wrong question to be left asking.** It answers for
/// the slice the process is rather than for the Mac under it, and a shell a
/// translated process starts is translated too — so a Verkstead under Rosetta
/// drew Homebrew's tab correctly off `sysctl` and then raised a `chmod ug=rwx
/// /usr/local`, which is the `Operation not permitted` this branch is here
/// about. See ADR-0016's *Macs*.
const PREFIX: &str = "/opt/homebrew";

/// And Homebrew's own installer, run as the user over the prefix the step in
/// front of it made.
///
/// `NONINTERACTIVE=1` because there is nobody at that machine to press return:
/// the human who pressed Next is on a phone on the tailnet, and the one thing
/// the installer would stop to ask about — the `sudo` for its prefix — has been
/// answered by the step in front of it.
///
/// The same script the hint screen's macOS tab hands a human to run, where this
/// could not be run for them — with the interactive line Homebrew publishes, a
/// human at a terminal being who that one is for. See
/// `web/src/setup/instructions.ts`.
const HOMEBREW: &str = "NONINTERACTIVE=1 bash -c \"$(curl -fsSL \
                        https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"";

/// What a unit that could not even be started says, a command with no output to
/// quote being a row with nothing else to carry.
const FAILED_SILENTLY: &str = "The installer failed and said nothing.";

/// What a server with no way to raise a dialog says on every ticked row.
const NO_DIALOG: &str = "Verkstead has no way to ask this machine for a password. The desktop \
                         app is what raises the dialog, and this server wasn't started by it.";

/// What the git row on an Intel Mac says.
///
/// **A dialog of Apple's rather than a command of anybody's.** Every Mac has a
/// `/usr/bin/git`, and without the command line tools it is a stub that opens
/// this dialog when it is run; `xcode-select --install` opens the same one. It
/// is somebody standing at that machine agreeing to a download, which is not a
/// thing an install run can do for them — and on the machine this wizard is
/// most often read from, a phone on the tailnet, it is not even visible.
const XCODE_TOOLS: &str = "Git comes with Apple's command line tools. Run \
                           xcode-select --install on that Mac and agree to Apple's own dialog, \
                           which is on its screen rather than a command Verkstead can run for you.";

/// And what a plugin harness's row there says, where its manifest's macOS
/// install is a Homebrew package: Homebrew has dropped this Mac, so there is
/// nothing to run, and the binary its own instructions offer is what is left.
fn on_an_intel_mac_by_hand(name: &str) -> String {
    format!(
        "{name} installs with Homebrew, which no longer supports Intel Macs. Put its binary \
         in ~/.local/bin, which every Mac session looks in."
    )
}

/// And what the OpenCode row there says on a Mac that has no `npm`.
///
/// **The one row this arm installs off npm**, opencode 2 coming in a package
/// and no longer in a script this Mac can run — see [`intel`]. node is the one
/// thing this arm cannot install for itself: Homebrew has dropped the machine,
/// so whatever node is here is the human's own, and a row that said only
/// *absent* would send somebody to install what they cannot install yet.
const NPM_ON_INTEL: &str = "OpenCode comes in an npm package, and this Mac has no npm — Homebrew, \
                            which carries node on the other Mac, has dropped this one. Install \
                            node from nodejs.org and tick this row again.";

/// And GitHub's own release, which is what a ticked `gh` row runs on the Mac
/// with no Homebrew to `brew install gh` with.
///
/// **A download rather than an installer**, GitHub publishing no script: every
/// release carries a `gh_<version>_macOS_amd64.zip` with the binary at `bin/gh`
/// inside it, and this is the four steps that turn one into a `gh` on a
/// session's `PATH` — the version, the zip, the unpacking, and the copy into
/// the home's own `.local/bin`.
///
/// **The version is this machine's to find, at the moment it installs.** It is
/// the last path segment of wherever `releases/latest` redirects to — the tag,
/// `v` and all, which the asset's name wants without it — so a Verkstead built
/// months ago installs today's `gh`, where a version written down here would go
/// stale with every release and be wrong for every human who pressed Next after
/// it.
///
/// **Unpacked somewhere temporary and copied from there**, rather than
/// extracted over a directory a session searches: a download that died halfway
/// leaves a broken `gh` on the `PATH` if the zip is opened in place, and leaves
/// nothing at all if it is opened in a directory that is thrown away either way.
/// The exit status is the chain's own, kept across the cleanup, so the row
/// carries what `curl` or `unzip` said rather than what `rm` did.
const GH_RELEASE: &str = "unpacked=$(mktemp -d \"${TMPDIR:-/tmp}/verkstead-gh.XXXXXX\") && \
     tag=$(curl -fsSLI -o /dev/null -w '%{url_effective}' \
     https://github.com/cli/cli/releases/latest) && tag=${tag##*/} && \
     curl -fsSL -o \"$unpacked/gh.zip\" \
     \"https://github.com/cli/cli/releases/download/$tag/gh_${tag#v}_macOS_amd64.zip\" && \
     unzip -q -j \"$unpacked/gh.zip\" '*/bin/gh' -d \"$unpacked\" && \
     mkdir -p \"$HOME/.local/bin\" && cp \"$unpacked/gh\" \"$HOME/.local/bin/gh\" && \
     chmod +x \"$HOME/.local/bin/gh\"; \
     landed=$?; rm -rf \"$unpacked\"; exit $landed";

/// And what a Mac with no Homebrew and nobody to hand a prefix to says on every
/// ticked row Homebrew would have installed.
const NO_USER: &str = "Homebrew's prefix has to belong to somebody, and this server was started \
                       without a name for whoever is running it.";

/// And what the Windows sandbox row says where this process cannot name the
/// image the elevated verb is a verb of.
///
/// Which is a server that cannot say what it is running — see
/// [`Machine::verkstead`]. The account is still Verkstead's own binary's to
/// make, so the row goes to the hint screen with the command a human runs.
const NO_IMAGE: &str = "Verkstead can't say which program it's running, so it has no binary to \
                        make the account with.";

/// And where it does not know which Data Directory the account would belong to,
/// which is a stated machine nobody pointed at one.
const NO_DATA_DIRECTORY: &str = "Verkstead wasn't told which data directory it keeps, so it \
                                 can't say which account to make.";

/// What goes under a ticked WSL row whose firmware has virtualization off —
/// which the row is drawn refused with, so a press only carries one here from
/// a page that read the machine before it was so.
const VIRTUALIZATION_OFF: &str = "Virtualization is off in this PC's firmware settings, so WSL \
                                  can't run. Turn it on there, then restart.";

/// And under one on a machine with no way of having an Annex, which is every
/// platform but Windows: the row is never drawn there.
const NO_ANNEX: &str = "WSL is part of Windows, and this machine has no Annex to make.";

/// And under one on a server with no identity of its own, which is a server
/// with nothing to keep a box by — no served Verkstead is one.
const NO_KEEPER: &str = "This Verkstead has no identity of its own, so it can't keep a distro.";

/// And under one whose box was made by a server with nothing to start it with
/// — one that was not served as a Keeper, which a served Windows Verkstead
/// always is. The box is made, so the next start boots and links it.
const NO_BOOT: &str = "The distro is made, but this Verkstead can't start it. It starts the next \
                       time Verkstead does.";

/// And under one whose box was rebuilt and then not found to start, which is a
/// distro taken away under the run.
const NOT_THERE: &str = "The Verkstead distro wasn't there to start. Press Next to make it again.";

/// Where the Annex's settings files go in the box — see
/// [`crate::annex::flake::Written`].
const STATE: &str = crate::annex::DATA_DIR;

/// How often the marker is glanced at while a dialog is up — see [`STARTED`].
const GLANCE: Duration = Duration::from_millis(200);

/// The file an elevated command touches before it does anything else, which is
/// how this side finds out the password dialog has been answered.
///
/// **There is nothing else to read.** Raising a command is one blocking call
/// that returns when the command is over, so between the press and that return
/// this server cannot otherwise tell a human staring at a password prompt from a
/// package manager half way through unpacking. That difference is the whole of
/// what the status line is for, and the human reading it may be on a phone whose
/// screen the dialog is *not* on — so it is worth one file: the command writes
/// it as its first act, and a glance every [`GLANCE`] moves the line on.
const STARTED: &str = "started";

/// The install run, and the way this process asks for a privilege.
///
/// One run at a time, and it is this server's: a press while a run is going is
/// refused rather than queued — see [`Refusal`].
#[derive(Debug)]
pub(crate) struct Installer {
    /// How one command is raised, where whatever started this server handed a
    /// way over.
    ///
    /// `None` is every server but the desktop app's: there is nobody at that
    /// machine to put a dialog in front of, so a run started there installs
    /// nothing and every ticked row says why.
    escalation: Option<Arc<dyn Elevate>>,

    /// What is going on, or the last thing that was. `None` until the first
    /// press.
    run: Mutex<Option<Arc<Run>>>,
}

/// One run: what each ticked row has come to, and what the status line is
/// about.
///
/// Shared between the thread working through the units and every read of the
/// wizard, which is what the lock is for. The cancel flag is beside that lock
/// rather than under it, being the one thing written from outside while the run
/// is holding it.
#[derive(Debug)]
struct Run {
    going: Mutex<Going>,

    /// What this machine calls itself, for the one sentence that names it.
    hostname: String,

    /// Whether Cancel has been pressed. Read between units and never inside
    /// one: what is already running is left to finish.
    cancelled: AtomicBool,
}

/// The half of a run a reading is drawn from.
#[derive(Debug)]
struct Going {
    /// Every ticked row and where it has got to, in [`rows`] order.
    rows: Vec<(Row, Progress)>,

    phase: RunPhase,
    status: String,
}

/// Where one ticked row has got to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Progress {
    /// Its unit has not started.
    Waiting,

    /// Its unit is running.
    Installing,

    /// Its unit is over and said it worked. What the row reads from here is the
    /// probe's business, which is the point of leaving it there: a command that
    /// exited zero and left no program behind is an absent row rather than a
    /// tick.
    Installed,

    /// Its unit is over and the thing is not installed.
    Failed(String),
}

/// Why a press was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The wizard is not the page there is: this server came up with the
    /// objective met, or the wizard has already finished in this run.
    Over,

    /// A run is going. A press that would start a second one is refused, and
    /// what the page does about it is read the run it already has.
    Going,
}

/// One command of a run, and the rows it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Unit {
    /// What to run, as one shell line.
    line: String,

    /// The rows it installs: what it comes to lands on every one of them, and
    /// on nothing else.
    covers: Vec<Row>,

    /// And what the status line says while it is running.
    doing: String,

    /// Whether it goes behind the password dialog or runs as the user.
    how: How,

    /// And the directory whatever it installs lands in, where it is an installer
    /// that has one of its own.
    ///
    /// Written to `session_path` once the unit has run and left something there,
    /// which is what puts the row on the next probe — see [`landing`]. Nothing
    /// for the elevated batch, a package manager installing onto the machine's
    /// own floor, which every session's `PATH` already ends with.
    lands: Option<PathBuf>,

    /// And what this unit is part of, where it is part of anything: a unit that
    /// fails takes every later unit of its own chain with it — see [`Chain`].
    chain: Option<Chain>,

    /// And the local account it makes, where what it makes is one.
    ///
    /// **The Windows sandbox row and nothing else.** The named pipe a sandboxed
    /// Windows session asks through is opened granting the account this Data
    /// Directory's sessions run as, and a server that came up before there was
    /// one is granting nobody — so the unit that makes the account says which
    /// one it made, and the pipe is opened again granting it. See
    /// [`crate::pipe::granted`], which is what makes a session started a minute
    /// later able to ask without anything having restarted.
    regrants: Option<String>,

    /// And the step of making the Annex it is, where it is one: worked here
    /// against the box rather than run as a line — see [`Making`].
    making: Option<Making>,
}

/// One step of making the Annex, in the order a run takes them.
///
/// **Calls rather than lines.** Each is a download, a `wsl.exe` or a command
/// inside the box that this process runs and watches — the status line is how
/// far the download has got, and then what the rebuild last printed — so the
/// unit's own line is empty, and only the firewall rule is ever raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Making {
    /// The image, into the disk's directory, checked.
    Download,

    /// It imported as the box.
    Import,

    /// The Keeper's firewall opened to the box, raised — and nothing, where it
    /// is open already or the box shares the Keeper's network.
    Firewall,

    /// The flake, its configuration and the Annex's settings written in.
    Write,

    /// The box rebuilt onto them.
    Rebuild,

    /// And the box booted and linked by the Keeper's Join, the forward up —
    /// see [`Linking`].
    Link,
}

/// What making the Annex works with, beside the run: the box, the Keeper it is
/// made for, the binary it is to run, and what boots and links it once made.
#[derive(Debug, Clone)]
struct Annexing {
    annex: Arc<dyn Backend>,

    /// `None` on a server with no identity — see [`NO_KEEPER`].
    keeping: Option<Keeping>,

    binary: Binary,

    /// `None` on a server that was not served as a Keeper — see [`NO_BOOT`].
    linking: Option<Linking>,
}

/// What boots the box a run has made and links it, waited on to its end: the
/// Keeper's own [`crate::annex::booting::Annexed::up`], so the box the run
/// booted is the one the Keeper terminates at its stop.
///
/// `Ok(true)` is an Annex up and linked, `Ok(false)` no box made to the end to
/// boot, and the error is the line its row on the Devices list carries too.
#[derive(Clone)]
pub(crate) struct Linking(Arc<dyn Fn() -> Result<bool, String> + Send + Sync>);

impl Linking {
    pub(crate) fn by(link: impl Fn() -> Result<bool, String> + Send + Sync + 'static) -> Linking {
        Linking(Arc::new(link))
    }
}

impl std::fmt::Debug for Linking {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Linking")
    }
}

/// A run of units that stand or fall together.
///
/// **A unit that installs the program the units behind it are run with.** Every
/// install on a Mac is a `brew install`, so a Mac without `brew` has two units
/// in front of the ticked rows — the prefix, and the installer that fills it —
/// and a row installed by a `brew` that was never installed is a command that
/// would fail saying nothing anybody can act on. So the first of the chain that
/// fails fails the rest of it, in the words it failed in, and nothing after it
/// is run. A unit outside the chain is untouched: Grok Build's installer wants
/// no Homebrew and is nobody's business but its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chain {
    /// Homebrew: the prefix, the installer, and every `brew install` after
    /// them.
    Homebrew,

    /// And node on Windows: the `winget` that puts `npm` on this machine, and
    /// every `npm install -g` behind it — which would otherwise each fail
    /// saying the machine has no `npm`, which is the failure in front of them
    /// said worse.
    Node,

    /// And WSL: turning it on, and the update behind it, which would be
    /// updating a WSL nobody allowed onto the machine.
    Wsl,
}

/// How a unit is run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    /// Behind the platform's own password dialog, which is where a package
    /// manager writing into `/usr` has to go.
    Raised,

    /// Or as the user this server runs as, which is where an installer writing
    /// under that user's home belongs — see [`Vendor`].
    AsTheUser,
}

/// A vendor's own installer: the command a ticked row runs, and where it puts
/// what it installs.
///
/// **Three of the nine rows are one of these rather than a package.** None of
/// Claude Code, Grok Build and the Antigravity CLI is carried by a distribution
/// under a name that is really the vendor's, so what a tick runs is the script the vendor publishes —
/// the same one the hint screen tells a human to run where Verkstead cannot run
/// it for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Vendor {
    /// Whose installer it is, which is the whole of what the status line says
    /// while it runs: *Running Anthropic's installer*.
    who: &'static str,

    /// The line, as one shell command.
    line: &'static str,

    /// And where it lands what it installs, under the home it ran as.
    lands: &'static str,
}

/// What a unit that runs as the user is given: the server's own environment,
/// with the two values the machine is the word on put back.
///
/// Read off the machine at the press rather than out of the process, for the
/// reason everything else here is: a stated machine's home is a test's own
/// directory and its `PATH` a test's own list, and an installer run against this
/// box's would be a suite installing a harness on whoever ran it.
#[derive(Debug, Clone)]
struct AsTheUser {
    /// The home the installers land under — `None` on a machine that names
    /// none, which is a machine no vendor installer is planned for at all.
    home: Option<PathBuf>,

    /// And the `PATH` a session searches, which is what the line reaches for:
    /// the directories Verkstead has installed into lead it, so an installer
    /// that looks for what it is upgrading finds what a session would.
    path: OsString,
}

/// What a press comes to: the commands to raise, and the rows nothing here can
/// install.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Plan {
    units: Vec<Unit>,

    /// Each with the sentence that goes under it on the hint screen. They fail
    /// before anything is raised: a machine Verkstead has no command for is one
    /// to say so about rather than one to put a password dialog on.
    beyond: Vec<(Row, String)>,

    /// And whose shell a unit's line is one of, which is the one thing about
    /// running it that is not written on the unit: `/bin/sh` on the two Unixes
    /// and PowerShell on Windows — see [`raising`].
    platform: Platform,
}

impl Installer {
    /// An installer raising through `escalation`, with nothing running.
    pub(crate) fn raising(escalation: Option<Arc<dyn Elevate>>) -> Installer {
        Installer {
            escalation,
            run: Mutex::new(None),
        }
    }

    /// Start a run over `ticked`, and return as soon as it is going.
    ///
    /// **Blocking, and briefly.** What happens here is a `PATH` walk for `npm`
    /// and a thread spawned; the waiting on a human reading a dialog is that
    /// thread's.
    ///
    /// `settings` is what a unit that lands in a directory writes `session_path`
    /// to — see [`landing`] — and, with `keeping`, what the Annex a ticked WSL
    /// row makes is told of its Keeper. `linking` is what boots and links that
    /// Annex once it is made — see [`Linking`].
    pub(crate) fn start(
        &self,
        machine: &Machine,
        settings: &Settings,
        ticked: &[Row],
        keeping: Option<Keeping>,
        linking: Option<Linking>,
    ) -> Result<(), Refusal> {
        let mut held = self.run.lock().expect("the install run's lock");

        if held.as_ref().is_some_and(|run| run.going()) {
            return Err(Refusal::Going);
        }

        let ticked = ordered(ticked);

        let plan = match self.escalation.as_ref() {
            Some(_) => plan(machine, &ticked),
            None => nothing(machine, &ticked, NO_DIALOG),
        };

        let run = Arc::new(Run::of(&plan, machine.hostname()));
        *held = Some(run.clone());

        // The lock goes back before the run starts: what is under it is read by
        // every wizard poll, and a run holding it across a password dialog would
        // be a page that stopped answering the moment it had something to draw.
        drop(held);

        // A plan with no command in it is over before it started — every row it
        // has is already failed — so there is nothing for a thread to do, and a
        // thread that ran would only be a race with the reading that answers
        // this press.
        let Some(escalation) = self.escalation.clone().filter(|_| !plan.units.is_empty()) else {
            run.over();
            return Ok(());
        };

        let user = AsTheUser::of(machine);
        let settings = settings.clone();
        let annexing = machine.annex.clone().map(|annex| Annexing {
            annex,
            keeping,
            binary: Binary::from_env(),
            linking,
        });

        std::thread::spawn(move || {
            work(
                &run,
                &plan,
                escalation.as_ref(),
                &settings,
                &user,
                annexing.as_ref(),
            )
        });

        Ok(())
    }

    /// Cancel whatever is going: the unit under way finishes, and the units
    /// after it are skipped.
    ///
    /// Nothing at all where nothing is going, which is a press the page made
    /// about a run that ended while it was in flight.
    pub(crate) fn cancel(&self) {
        let held = self.run.lock().expect("the install run's lock");

        if let Some(run) = held.as_ref().filter(|run| run.going()) {
            run.cancelled.store(true, Ordering::SeqCst);
        }
    }

    /// The run as the wizard reads it, and what each row it holds is doing.
    ///
    /// Nothing where no press has been made in this server's life.
    pub(crate) fn reading(&self) -> Option<(RunView, Vec<(Row, InstallState)>)> {
        let held = self.run.lock().expect("the install run's lock");

        held.as_ref().map(|run| run.reading())
    }
}

impl Run {
    /// A run of `plan`, with every row it cannot install already failed.
    fn of(plan: &Plan, hostname: &str) -> Run {
        let mut rows: Vec<(Row, Progress)> = plan
            .units
            .iter()
            .flat_map(|unit| unit.covers.iter().copied())
            .map(|dependency| (dependency, Progress::Waiting))
            .chain(
                plan.beyond
                    .iter()
                    .map(|(dependency, why)| (*dependency, Progress::Failed(why.clone()))),
            )
            .collect();

        rows.sort_by_key(|(dependency, _)| place(*dependency));

        Run {
            going: Mutex::new(Going {
                rows,
                phase: RunPhase::Asking,
                status: asking(hostname),
            }),
            hostname: hostname.to_owned(),
            cancelled: AtomicBool::new(false),
        }
    }

    /// Whether this run is still working.
    fn going(&self) -> bool {
        self.held().phase != RunPhase::Done
    }

    /// The rows of `unit` are this run's business now, and the dialog is up.
    fn asking(&self, unit: &Unit) {
        let mut going = self.held();

        going.phase = RunPhase::Asking;
        going.status = asking(&self.hostname);
        going.set(&unit.covers, Progress::Installing);
    }

    /// The rows of `unit` are this run's business now, and there is nothing to
    /// wait for: it runs as the user, so there is no dialog between the press
    /// and the install.
    fn running(&self, unit: &Unit) {
        self.held().set(&unit.covers, Progress::Installing);
        self.installing(&unit.doing);
    }

    /// The dialog has been answered and the command is running.
    fn installing(&self, doing: &str) {
        let mut going = self.held();

        going.phase = RunPhase::Installing;
        going.status = doing.to_owned();
    }

    /// A unit is over: every row it covered reads `landed`.
    fn landed(&self, unit: &Unit, landed: Progress) {
        self.held().set(&unit.covers, landed);
    }

    /// And the run is over: whatever is still waiting was skipped, and the
    /// status line says what the whole of it came to.
    fn over(&self) {
        let mut going = self.held();

        for (_, progress) in going.rows.iter_mut() {
            if *progress == Progress::Waiting {
                *progress = Progress::Failed(CANCELLED.to_owned());
            }
        }

        let failed = going
            .rows
            .iter()
            .filter(|(_, progress)| matches!(progress, Progress::Failed(_)))
            .count();

        going.phase = RunPhase::Done;
        going.status = match failed {
            0 => "Everything that was ticked is installed.".to_owned(),
            failed => format!("{failed} of {} couldn't be installed.", going.rows.len()),
        };
    }

    /// What the wizard draws of it.
    fn reading(&self) -> (RunView, Vec<(Row, InstallState)>) {
        let going = self.held();

        let done = going
            .rows
            .iter()
            .filter(|(_, progress)| matches!(progress, Progress::Installed | Progress::Failed(_)))
            .count();

        let view = RunView {
            phase: going.phase,
            status: going.status.clone(),
            done: done as u32,
            total: going.rows.len() as u32,

            // Only while there is still something for it to stop: a run that is
            // over is not cancelling anything, whatever was pressed on the way.
            cancelling: self.cancelled.load(Ordering::SeqCst) && going.phase != RunPhase::Done,
        };

        let rows = going
            .rows
            .iter()
            .map(|(dependency, progress)| (*dependency, progress.shown()))
            .collect();

        (view, rows)
    }

    /// The half a reading is drawn from, locked.
    fn held(&self) -> std::sync::MutexGuard<'_, Going> {
        self.going.lock().expect("a run's lock")
    }
}

impl AsTheUser {
    /// What `machine` says a unit running as the user is given.
    fn of(machine: &Machine) -> AsTheUser {
        AsTheUser {
            home: machine.home().map(Path::to_owned),
            path: machine.path().into_owned(),
        }
    }
}

impl Going {
    /// Every row in `covers` reads `progress`.
    fn set(&mut self, covers: &[Row], progress: Progress) {
        for (dependency, held) in self.rows.iter_mut() {
            if covers.contains(dependency) {
                *held = progress.clone();
            }
        }
    }
}

impl Progress {
    /// The row's install state as the viewer receives it.
    ///
    /// A row that has landed reads as nothing, the way one still waiting does:
    /// what says whether the program is there is the probe beside it, made
    /// afresh on every read — see [`verkstead_render::InstallState`].
    fn shown(&self) -> InstallState {
        match self {
            Progress::Waiting | Progress::Installed => InstallState::Idle,
            Progress::Installing => InstallState::Installing,
            Progress::Failed(why) => InstallState::Failed { why: why.clone() },
        }
    }
}

/// Work through `plan`, one unit at a time.
///
/// On a thread of its own, because the first thing the elevated unit does is
/// wait for somebody to read a password dialog, and how long that takes is
/// theirs.
fn work(
    run: &Arc<Run>,
    plan: &Plan,
    escalation: &dyn Elevate,
    settings: &Settings,
    user: &AsTheUser,
    annexing: Option<&Annexing>,
) {
    // The one directory a run makes, and it goes when the run does: what is in
    // it is the marker each raised unit touches, which is how the status line
    // finds out the dialog was answered — see [`STARTED`]. A machine with
    // nowhere to put one is a run whose status line stays on the dialog, and
    // nothing worse.
    let marking = tempfile::Builder::new()
        .prefix("verkstead-install")
        .tempdir()
        .ok();

    // The chain that has already failed, and what it failed with: every unit of
    // it after this is that failure's too — see [`Chain`].
    let mut broken: Option<(Chain, String)> = None;

    for (number, unit) in plan.units.iter().enumerate() {
        // Between units and never inside one: a package manager that is already
        // running is left to finish, a machine half way through an unpack being
        // worse than one that finished the unpack nobody wanted.
        if run.cancelled.load(Ordering::SeqCst) {
            break;
        }

        // And a unit whose chain is broken is not run at all: what it needed was
        // the unit that failed, so what it would say is the first failure said
        // better.
        if let Some((_, why)) = broken
            .as_ref()
            .filter(|(chain, _)| unit.chain == Some(*chain))
        {
            run.landed(unit, Progress::Failed(why.clone()));
            continue;
        }

        let marker = marking
            .as_ref()
            .map(|dir| dir.path().join(format!("{STARTED}-{number}")));

        let landed = match (unit.making, unit.how) {
            (Some(Making::Firewall), _) => opened(
                run,
                plan.platform,
                unit,
                marker.as_deref(),
                escalation,
                annexing,
            ),

            (Some(making), _) => {
                run.running(unit);
                made(run, making, annexing)
            }

            (None, How::Raised) => {
                run.asking(unit);
                raised(run, plan.platform, unit, marker.as_deref(), escalation)
            }

            (None, How::AsTheUser) => {
                run.running(unit);
                as_the_user(&unit.line, user)
            }
        };

        if landed == Progress::Installed {
            landing(unit, settings);
            regranted(unit);
        }

        if let (Progress::Failed(why), Some(chain)) = (&landed, unit.chain) {
            broken = Some((chain, why.clone()));
        }

        run.landed(unit, landed);
    }

    run.over();
}

/// A plugin's install `commands` as one line of `platform`'s shell that runs
/// each as a step of its own and stops at the first that fails.
///
/// **A step apiece rather than the lines joined.** A line is the plugin
/// author's and may end in a comment, or be several lines itself: joined with
/// `&&`, a `# comment` swallows every command after it and the run reads as
/// installed. And the shell Windows raises is Windows PowerShell, which has no
/// `&&` at all. So each command stands on lines of its own, closed before the
/// check on it begins. **One unit even so**, so that Windows asks for the
/// elevation once rather than once a command.
fn stepped(platform: Platform, commands: &[String]) -> String {
    commands
        .iter()
        .map(|command| match platform {
            // A subshell apiece, so nothing one step sets reaches the next, as
            // nothing would between units.
            //
            // **And under `set -e` inside it**, so that a command running over
            // several lines fails where any of them does rather than where its
            // last one does. Not `|| exit` on the subshell, which would turn
            // `set -e` off inside it: the shell ignores `-e` throughout
            // anything whose status a `||` is testing.
            Platform::Linux | Platform::MacOs => format!(
                "(\nset -e\n{command}\n)\nstep=$?\nif [ \"$step\" -ne 0 ]; then exit \"$step\"; fi"
            ),
            // A cmdlet that fails throws, `$ErrorActionPreference` being
            // `Stop` — see [`powershell`] — and a program that fails says so
            // in `$LASTEXITCODE`, which is asked after every line of it that
            // ends a statement: see [`each_line_checked`].
            Platform::Windows => format!(
                "& {{\n{}\n}}\nif ($LASTEXITCODE) {{ exit $LASTEXITCODE }}",
                each_line_checked(command)
            ),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `command`, a PowerShell command of a plugin's that may run over several
/// lines, with `$LASTEXITCODE` asked after each line that ends a statement.
///
/// **Windows PowerShell 5.1 does not stop at a program that fails**, whatever
/// `$ErrorActionPreference` says, and `$LASTEXITCODE` holds only the last
/// program's: an `npm` that failed followed by one that did not would read as
/// a step that passed. So the check goes after every line it can go after —
/// one not inside a here-string, not inside a bracket left open, and not ending
/// in what carries the statement on to the next line. A line the check cannot
/// follow is checked at the next line it can.
fn each_line_checked(command: &str) -> String {
    const CHECK: &str = "if ($LASTEXITCODE) { exit $LASTEXITCODE }";

    let mut depth: i64 = 0;
    let mut here: Option<char> = None;
    let mut out: Vec<String> = Vec::new();

    for line in command.lines() {
        out.push(line.to_owned());

        let trimmed = line.trim();
        if let Some(quote) = here {
            if trimmed.starts_with(&format!("{quote}@")) {
                here = None;
            } else {
                continue;
            }
        }
        if trimmed.ends_with("@\"") || trimmed.ends_with("@'") {
            here = trimmed.chars().last();
            continue;
        }

        // The line as code: what is quoted counted as nothing, and nothing
        // after a comment begins.
        let mut code = String::new();
        let mut quote: Option<char> = None;
        for c in line.chars() {
            match quote {
                Some(open) if c == open => quote = None,
                Some(_) => {}
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == '#' => break,
                None => code.push(c),
            }
        }
        let opened = code.chars().filter(|c| matches!(c, '{' | '(')).count();
        let closed = code.chars().filter(|c| matches!(c, '}' | ')')).count();
        depth += opened as i64 - closed as i64;

        let code = code.trim_end();
        let carried = code.ends_with(['|', '`', ',', '=']);
        if depth <= 0 && !carried && !code.is_empty() {
            out.push(CHECK.to_owned());
        }
    }

    out.join("\n")
}

/// Put `unit` behind the platform's password dialog, moving the status line on
/// where `marker` appears.
fn raised(
    run: &Arc<Run>,
    platform: Platform,
    unit: &Unit,
    marker: Option<&Path>,
    escalation: &dyn Elevate,
) -> Progress {
    let watching = marker.map(|marker| watch(run, marker.to_owned(), unit.doing.clone()));

    let raised = escalation.raise(&raising(platform, &unit.line, marker));

    if let Some((over, watching)) = watching {
        over.store(true, Ordering::SeqCst);
        let _ = watching.join();
    }

    match raised {
        Raised::Done => Progress::Installed,
        Raised::Refused { why } => Progress::Failed(why),
    }
}

/// And run `line` as the user this server runs as, which is what a vendor's own
/// installer is.
///
/// **The server's own environment, with `HOME` and `PATH` as the machine reads
/// them** — see [`AsTheUser`]. What it exited with is the whole of the verdict,
/// and what it printed on standard error is what the row carries: an installer
/// that could not reach the network has said why in one line, and a sentence of
/// Verkstead's own over the top of it would be a worse account of the same
/// thing.
fn as_the_user(line: &str, user: &AsTheUser) -> Progress {
    let mut running = std::process::Command::new(SHELL);

    running.arg("-c").arg(line).env("PATH", &user.path);

    if let Some(home) = &user.home {
        running.env("HOME", home);
    }

    match running.output() {
        Ok(told) if told.status.success() => Progress::Installed,
        Ok(told) => Progress::Failed(first_line(&told.stderr)),
        Err(error) => Progress::Failed(error.to_string()),
    }
}

/// The Keeper's firewall opened to the box, raised — where the box says there is
/// anything to open.
///
/// **Asked of the box after the import**, never planned ahead of it: the
/// adapter the rule is on is there only once the WSL machine has run, and
/// whether the box shares the Keeper's network at all is the box's to say. A
/// rule already there and a network shared are nothing to raise, so a machine
/// that needs neither never sees a second dialog.
fn opened(
    run: &Arc<Run>,
    platform: Platform,
    unit: &Unit,
    marker: Option<&Path>,
    escalation: &dyn Elevate,
    annexing: Option<&Annexing>,
) -> Progress {
    let Some(annexing) = annexing else {
        return Progress::Failed(NO_ANNEX.to_owned());
    };

    let Some(keeping) = annexing.keeping.as_ref() else {
        return Progress::Failed(NO_KEEPER.to_owned());
    };

    run.running(unit);

    match annexing.annex.opening(keeping.port) {
        None => Progress::Installed,
        Some(line) => {
            let unit = Unit {
                line,
                ..unit.clone()
            };

            run.asking(&unit);
            raised(run, platform, &unit, marker, escalation)
        }
    }
}

/// One step of making the Annex, worked against the box — see [`Making`].
///
/// What it failed with is the row's reason as it stands, every cause under it
/// said: a download that stopped part way is worth saying why.
fn made(run: &Arc<Run>, making: Making, annexing: Option<&Annexing>) -> Progress {
    let Some(annexing) = annexing else {
        return Progress::Failed(NO_ANNEX.to_owned());
    };

    let annex = annexing.annex.as_ref();

    let done = match making {
        Making::Download => {
            let image = annex.image();

            image::fetched(&image, annex.disk(), &mut |so_far, whole| {
                run.installing(&downloading(image.name, so_far, whole))
            })
            .map(drop)
        }

        Making::Import => annex.make(&annex.disk().join(annex.image().file)),
        Making::Write => written(annexing, &run.hostname),
        Making::Rebuild => rebuilt(run, annex),
        Making::Link => linked(annexing),

        // Raised, and so never here — see [`opened`].
        Making::Firewall => Ok(()),
    };

    match done {
        Ok(()) => Progress::Installed,
        Err(error) => Progress::Failed(format!("{error:#}")),
    }
}

/// The box the run made booted and linked by the Keeper's Join, waited on —
/// see [`Linking`]. What would not come up is the row's reason, in the words
/// its row on the Devices list carries.
fn linked(annexing: &Annexing) -> anyhow::Result<()> {
    let Some(linking) = annexing.linking.as_ref() else {
        anyhow::bail!("{NO_BOOT}");
    };

    match (linking.0)() {
        Ok(true) => Ok(()),
        Ok(false) => anyhow::bail!("{NOT_THERE}"),
        Err(line) => anyhow::bail!("{line}"),
    }
}

/// What the status line says while the image downloads.
fn downloading(name: &str, so_far: u64, whole: Option<u64>) -> String {
    const MB: u64 = 1_000_000;

    match whole {
        Some(whole) => format!("Downloading {name}… {} of {} MB", so_far / MB, whole / MB),
        None => format!("Downloading {name}… {} MB", so_far / MB),
    }
}

/// The flake, its configuration and the Annex's two settings files, written
/// into the box as its root — and the binary beside the flake, where this is a
/// development build that names one (see [`Binary::Copied`]).
///
/// **Through the box rather than through `\\wsl$`**, so what is written is the
/// box's root's and not this machine's user's. The two settings files go to
/// the module's Data Directory before its service user exists, and the
/// rebuild's service start is what hands them over — see [`rebuilt`].
fn written(annexing: &Annexing, hostname: &str) -> anyhow::Result<()> {
    let Some(keeping) = annexing.keeping.as_ref() else {
        anyhow::bail!("{NO_KEEPER}");
    };

    let files = flake::written(
        &flake::Keeper {
            hostname,
            kept_by: &keeping.kept_by,
        },
        &annexing.binary,
    )?;

    let annex = annexing.annex.as_ref();

    pinning::put(
        annex,
        &flake::System {
            flake: files.flake,
            configuration: files.configuration,
        },
        &annexing.binary,
    )?;

    annex.write(
        &format!("{STATE}/config.yaml"),
        files.config.as_bytes(),
        0o640,
    )?;
    annex.write(
        &format!("{STATE}/secrets.yaml"),
        files.secrets.as_bytes(),
        0o600,
    )?;

    Ok(())
}

/// The box rebuilt onto what [`written`] put in it, each line it prints moving
/// the status line on, and the box then said to be made — see
/// [`pinning::rebuilt`], which the re-pin at the Keeper's start rebuilds with
/// too.
///
/// **And the Data Directory handed to the service user** once the rebuild has
/// made one: systemd hands over a `StateDirectory` it finds owned by somebody
/// else when the service starts, and this says so outright rather than
/// leaving `secrets.yaml` to that.
///
/// A rebuild that failed leaves its last lines as the reason.
fn rebuilt(run: &Arc<Run>, annex: &dyn Backend) -> anyhow::Result<()> {
    pinning::rebuilt(annex, &mut |line| run.installing(line))?;

    let handed = annex.run(Inside::Root, &["chown", "-R", "verkstead:verkstead", STATE])?;

    if !handed.status.success() {
        anyhow::bail!(
            "Verkstead couldn't hand {STATE} to the service: {}",
            first_line(&handed.stderr)
        );
    }

    annex.made()
}

/// The directory `unit` installed into goes on `session_path`, where it really
/// landed something.
///
/// **Which is what makes the row go present without a restart**: a session's
/// `PATH` is composed with the list this grows, so the very next probe walks the
/// directory the installer wrote into and finds the program there — no shell
/// profile to edit, and no second start of the server. See
/// [`crate::sandbox::installed_into`], which writes `config.yaml` and the held
/// list together.
///
/// **Only a directory that is there**, because a command that exited zero and
/// left nothing behind has installed nothing: writing its intended landing place
/// down would be `config.yaml` carrying a directory nobody ever made.
fn landing(unit: &Unit, settings: &Settings) {
    let Some(directory) = unit.lands.as_deref().filter(|lands| lands.is_dir()) else {
        return;
    };

    if let Err(error) = crate::sandbox::installed_into(settings, directory) {
        tracing::warn!(
            error = ?error,
            directory = %directory.display(),
            "an install landed in a directory that could not be written to \
             `session_path` — a session's `PATH` will not name it until it is",
        );
    }
}

/// And the named pipe is opened again granting the account `unit` made.
///
/// **Which is what makes the row worth pressing at all.** A Windows server that
/// came up before there was an account opened its pipe granting nobody, and a
/// session of the account just made would be refused by it — so the SID is
/// resolved here, the moment the verb has run, and the listener opens the pipe
/// again with it. Nothing is restarted and no session has started yet.
///
/// A name the machine will not resolve a moment after the verb reported making
/// it is a log line and nothing else: the account is there, so the row ticks
/// and sessions start, and it is the pipe alone that goes on granting nobody
/// until this server is next started.
#[cfg(windows)]
fn regranted(unit: &Unit) {
    let Some(account) = unit.regrants.as_deref() else {
        return;
    };

    match crate::sandbox::account::machine::sid_of(account) {
        Ok(sid) => crate::pipe::granted(sid.text()),
        Err(why) => tracing::warn!(
            account,
            why,
            "the session account was made and this machine will not say what its SID is, so \
             the named pipe goes on granting nobody until Verkstead is started again",
        ),
    }
}

/// And nothing anywhere else: no other platform opens a pipe, and no other
/// platform's plan makes an account.
#[cfg(not(windows))]
fn regranted(_: &Unit) {}

/// The first thing a command that failed printed on standard error, which is
/// what its rows carry.
fn first_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(FAILED_SILENTLY)
        .to_owned()
}

/// Watch for `marker` until the unit is over, moving the status line on where
/// it appears.
///
/// A thread rather than a task, because what it sits beside is a blocking call
/// on a thread of its own: there is no runtime in reach here to spawn anything
/// onto.
fn watch(run: &Arc<Run>, marker: PathBuf, doing: String) -> (Arc<AtomicBool>, JoinHandle<()>) {
    let over = Arc::new(AtomicBool::new(false));

    let watching = std::thread::spawn({
        let over = over.clone();
        let run = run.clone();

        move || {
            while !over.load(Ordering::SeqCst) {
                if marker.exists() {
                    run.installing(&doing);
                    return;
                }

                std::thread::sleep(GLANCE);
            }
        }
    });

    (over, watching)
}

/// What `ticked` comes to on this machine: the commands, and the rows nothing
/// here installs.
///
/// **Four shapes, and which one a machine is, is the platform's answer rather
/// than a preference.** A Linux installs out of the archive its distribution
/// carries, raised once; an Apple-silicon Mac installs out of Homebrew, raised
/// never — see [`homebrew`]; an Intel Mac has no Homebrew to install out of and
/// runs the vendors' own installers alone — see [`intel`]; and a Windows raises
/// every ticked row on its own — see [`windows`].
///
/// **A match rather than a comparison**, so that a machine the wizard learns to
/// tell apart is a machine this has to be told what to do with: an arm missing
/// here would be a new Distro quietly handed the Linux packager's *nothing*,
/// which is a hint screen saying there is no command for a machine there is one
/// for.
fn plan(machine: &Machine, ticked: &[Row]) -> Plan {
    let distro = machine.distro();

    // The WSL row is the box's rather than any package manager's, so it is
    // worked here and none of the arms below ever sees it — see [`annexing`].
    // And a plugin's harness is its manifest's commands, so it is worked here
    // too — see [`plugging`] — unless what its manifest declares is a package
    // this machine's arm installs, which it then installs as a built-in's.
    let wsl = ticked.contains(&Row::Wsl);
    let (plugged, rows): (Vec<Row>, Vec<Row>) = ticked
        .iter()
        .copied()
        .filter(|row| *row != Row::Wsl)
        .partition(|row| {
            (row.plugged().is_some() || declared(*row, machine.platform).is_some())
                && !packaged(distro, *row)
        });
    let ticked = rows.as_slice();

    let mut plan = match distro {
        Distro::MacOs => homebrew(machine, ticked),
        Distro::MacOsIntel => intel(machine, ticked),
        Distro::Windows => windows(machine, ticked),

        Distro::NixOs
        | Distro::Ubuntu
        | Distro::Fedora
        | Distro::Debian
        | Distro::Arch
        | Distro::OtherLinux => match packager(distro) {
            Some(packager) => packages(machine, ticked, packager),
            None => nothing(machine, ticked, &no_command(distro)),
        },
    };

    plugging(machine, &plugged, &mut plan);

    if wsl {
        annexing(machine, &mut plan);
    }

    plan
}

/// How a plugin's harness is installed on `platform`, where `row` is one that
/// says: a built-in plugin's as its manifest reads for `platform` — see
/// [`crate::plugins::built_in::agent_install`] — and an installed one's off
/// its harness.
fn declared(row: Row, platform: Platform) -> Option<crate::harness::Install<'static>> {
    let Row::Harness(agent_type) = row else {
        return None;
    };

    match agent_type
        .built_in()
        .and_then(|built_in| crate::plugins::built_in::agent_install(built_in.uuid, platform))
    {
        Some(install) => crate::harness::plugged::installing(install),
        None => crate::harness::of(agent_type)?.install(),
    }
}

/// Whether a plugin's `row` is a package `distro`'s own arm installs, the way
/// it installs a built-in's: an npm package on a Linux or a Windows, and a
/// Homebrew one on either Mac — the Intel one sending it to the hint screen,
/// Homebrew having dropped it. On the two Linuxes with no command at all,
/// anything packaged goes there too, with that sentence.
fn packaged(distro: Distro, row: Row) -> bool {
    let platform = match distro {
        Distro::MacOs | Distro::MacOsIntel => Platform::MacOs,
        Distro::Windows => Platform::Windows,
        _ => Platform::Linux,
    };

    declared(row, platform).is_some_and(|install| match distro {
        Distro::MacOs | Distro::MacOsIntel => install.brew.is_some() || install.cask.is_some(),
        Distro::Windows | Distro::Ubuntu | Distro::Fedora | Distro::Debian | Distro::Arch => {
            install.npm.is_some()
        }
        Distro::NixOs | Distro::OtherLinux => install.npm.is_some() || install.nix.is_some(),
    })
}

/// The npm package a plugin's `row` was routed to `platform`'s arm for.
fn npm_package(row: Row, platform: Platform) -> &'static str {
    declared(row, platform)
        .and_then(|install| install.npm)
        .expect("a plugin's row reaches an npm arm only for its npm package — see `packaged`")
}

/// And the Homebrew one, a cask before a formula.
fn brew_package(row: Row) -> Brew {
    let install = declared(row, Platform::MacOs);
    match (
        install.and_then(|install| install.cask),
        install.and_then(|install| install.brew),
    ) {
        (Some(name), _) => Brew { name, cask: true },
        (None, Some(name)) => Brew { name, cask: false },
        (None, None) => {
            unreachable!("a plugin's row reaches a Mac's arm only for its Homebrew package")
        }
    }
}

/// What each ticked harness a plugin declares adds to `plan`, after the
/// package manager's and the vendors' units: the commands its manifest
/// declares for this platform, in one unit of a step apiece (Set 1764, Q19)
/// — see [`stepped`].
///
/// **As the user**, the way a vendor's installer runs: what a manifest says to
/// run is that plugin author's, and nothing about it asks for a privilege — a
/// command that wants one says `sudo` itself. **And raised on Windows**, where
/// every unit is, its lines being PowerShell's.
///
/// Where the install lands is the manifest's business and is not written to
/// `session_path`: the row ticks when a session's `PATH` finds the binary, as
/// it does for a program installed by hand. A harness that declares no
/// command is a row for the hint screen, with its instructions.
fn plugging(machine: &Machine, plugged: &[Row], plan: &mut Plan) {
    for row in plugged {
        let install = row
            .plugged()
            .and_then(crate::harness::of)
            .map(|harness| (harness.named(), harness.install()));

        let Some((name, Some(install))) = install
            .filter(|(_, install)| install.is_some_and(|install| !install.commands.is_empty()))
        else {
            plan.beyond.push((*row, no_commands(*row)));
            continue;
        };

        plan.units.push(Unit {
            line: stepped(machine.platform, install.commands),
            covers: vec![*row],
            doing: format!("Installing {name}…"),
            how: match machine.platform {
                Platform::Windows => How::Raised,
                Platform::Linux | Platform::MacOs => How::AsTheUser,
            },
            lands: None,
            chain: None,
            regrants: None,
            making: None,
        });
    }
}

/// What goes under a plugin harness's row that declares nothing to run here.
fn no_commands(row: Row) -> String {
    format!(
        "{} has no install command for this machine. Install it by hand.",
        named(row)
    )
}

/// What a ticked WSL row adds to `plan`, after every other row: what the probe
/// of the box an Annex runs in says is still to do.
///
/// **No WSL is the backend's commands, each raised** — see
/// [`crate::annex::Backend::turning_on`] — in one chain, so a first dialog
/// nobody allowed fails the row in its own words rather than leaving the second
/// to fail for want of a WSL. The row is the last command's, the way node's
/// `winget` is nobody's: the run's bar counts rows, and one row is one step of
/// it.
///
/// **A restart owed is nothing to run**: it is the human's, so the row goes on
/// to the hint screen, which tells them. And virtualization off is a row the
/// page draws refused — one carried here anyway is the hint screen's, with the
/// reason.
///
/// **WSL answering with no Annex is the Annex made** — see [`Making`]: the
/// image downloaded, imported, the firewall opened, the files written, the box
/// rebuilt, and then booted and linked by the Keeper's Join, in one chain, the
/// row the link's — so the row ticks on an Annex the device select already
/// lists, and a first link that fails says why on it. Every step but the
/// firewall's runs as the user, the box being theirs, and a step that finds
/// its work done already — an image downloaded, a box imported — is a step
/// that does nothing, so a press after a Keeper stopped part way picks the run
/// up where it was.
fn annexing(machine: &Machine, plan: &mut Plan) {
    let Some(annex) = machine.annex() else {
        plan.beyond.push((Row::Wsl, NO_ANNEX.to_owned()));
        return;
    };

    match annex.probe() {
        Probed::NoWsl => {
            let steps = annex.turning_on();

            plan.units
                .extend(steps.iter().enumerate().map(|(number, step)| Unit {
                    line: step.line.to_owned(),
                    covers: if number + 1 == steps.len() {
                        vec![Row::Wsl]
                    } else {
                        Vec::new()
                    },
                    doing: step.doing.to_owned(),
                    how: How::Raised,
                    lands: None,
                    chain: Some(Chain::Wsl),
                    regrants: None,
                    making: None,
                }));
        }

        Probed::NoDistro | Probed::Unread => {
            const STEPS: &[(Making, How, &str)] = &[
                (Making::Download, How::AsTheUser, "Downloading NixOS-WSL…"),
                (
                    Making::Import,
                    How::AsTheUser,
                    "Importing the Verkstead distro…",
                ),
                (
                    Making::Firewall,
                    How::Raised,
                    "Opening the firewall to the distro…",
                ),
                (
                    Making::Write,
                    How::AsTheUser,
                    "Writing the distro's configuration…",
                ),
                (Making::Rebuild, How::AsTheUser, "Rebuilding the distro…"),
                (Making::Link, How::AsTheUser, "Starting the distro…"),
            ];

            plan.units
                .extend(STEPS.iter().map(|(making, how, doing)| Unit {
                    line: String::new(),
                    covers: match making {
                        Making::Link => vec![Row::Wsl],
                        _ => Vec::new(),
                    },
                    doing: (*doing).to_owned(),
                    how: *how,
                    lands: None,
                    chain: Some(Chain::Wsl),
                    regrants: None,
                    making: Some(*making),
                }));
        }

        Probed::VirtualizationOff => plan.beyond.push((Row::Wsl, VIRTUALIZATION_OFF.to_owned())),

        Probed::NeedsRestart | Probed::Present { .. } => {}
    }
}

/// Every ticked row on a machine whose archive carries what it is asking for:
/// the one raised command, and the vendors' own installers after it.
fn packages(machine: &Machine, ticked: &[Row], packager: Packager) -> Plan {
    let mut packages: Vec<&str> = Vec::new();
    let mut from_npm: Vec<Npm> = Vec::new();
    let mut covers: Vec<Row> = Vec::new();
    let mut vendors: Vec<(Row, Vendor, PathBuf)> = Vec::new();
    let mut beyond: Vec<(Row, String)> = Vec::new();

    for row in ticked {
        match installs(packager, *row) {
            Installs::Package(package) => {
                packages.push(package);
                covers.push(*row);
            }

            Installs::FromNpm(npm) => {
                from_npm.push(npm);
                covers.push(*row);
            }

            // Where the installer would land it is under the home this server
            // runs as, so a machine that names none is one neither of these can
            // be planned for: what it installed would be somewhere nobody could
            // say, and a directory nobody can name is one no session's `PATH`
            // could be composed with.
            Installs::Vendor(vendor) => match machine.home() {
                Some(home) => vendors.push((*row, vendor, home.join(vendor.lands))),
                None => beyond.push((*row, no_home(*row))),
            },
        }
    }

    // Node where an npm harness was ticked and this machine has no `npm`, which
    // is the one thing the elevated batch installs that nobody asked for: an
    // `npm install -g` on a machine with no npm is a line that fails, and a row
    // of its own for something no session ever runs would be a row about
    // plumbing.
    if !from_npm.is_empty() && machine.found(NPM).is_none() {
        packages.extend(NODE);
    }

    let mut lines: Vec<String> = Vec::new();

    if !packages.is_empty() {
        let installing = format!("{} {}", packager.install.join(" "), packages.join(" "));

        // With this archive's list brought up to date in front of it where it
        // keeps one — see [`Packager::refresh`], where both the `;` and which
        // package managers get one are argued.
        lines.push(match packager.refresh {
            Some(refresh) => format!("{}; {installing}", refresh.join(" ")),
            None => installing,
        });
    }

    lines.extend(npm_lines(&from_npm));

    // Joined rather than raised apart, so that one press is one dialog — and
    // with `&&`, so that a package manager that failed is not followed by an
    // `npm` that was going to fail too.
    let batch = (!lines.is_empty()).then(|| Unit {
        line: lines.join(" && "),
        covers,
        doing: format!(
            "Installing {}…",
            packages
                .iter()
                .copied()
                .chain(from_npm.iter().map(|npm| npm.package))
                .collect::<Vec<&str>>()
                .join(", ")
        ),
        how: How::Raised,
        lands: None,
        chain: None,
        regrants: None,
        making: None,
    });

    // And the vendors' own installers after it, one unit apiece and none of them
    // elevated: the dialog is the package manager's business, and a run that put
    // a second one in front of a `curl | bash` writing under this user's home
    // would be asking for a privilege to do something that needs none.
    let units = batch
        .into_iter()
        .chain(
            vendors
                .into_iter()
                .map(|(row, vendor, lands)| vendors_own(row, vendor, lands)),
        )
        .collect();

    Plan {
        units,
        beyond,
        platform: machine.platform,
    }
}

/// What installing `harnesses` off npm comes to: the removals, and then the one
/// `npm install -g` naming every package.
///
/// **Two lines rather than one**, and in that order: a package being replaced
/// has to be off the machine before its successor can be installed at all —
/// both of them ship a program called `opencode` and npm refuses the second
/// (see [`OPENCODE_1`]) — so the removal cannot be left to follow the install
/// or be joined onto it the other way round.
///
/// **And one removal line for all of them**, the way the install is one line
/// for all of them: `npm uninstall -g` takes a list, and what is being kept to
/// here is one dialog per press.
///
/// Nothing at all where nothing came off npm, which is what keeps an empty
/// `npm install -g` out of the batch.
fn npm_lines(harnesses: &[Npm]) -> Vec<String> {
    if harnesses.is_empty() {
        return Vec::new();
    }

    let replaced: Vec<&str> = harnesses.iter().filter_map(|npm| npm.replacing).collect();

    let installing = format!(
        "{NPM} install -g {}",
        harnesses
            .iter()
            .map(|npm| npm.package)
            .collect::<Vec<&str>>()
            .join(" "),
    );

    if replaced.is_empty() {
        return vec![installing];
    }

    vec![
        format!("{NPM} uninstall -g {}", replaced.join(" ")),
        installing,
    ]
}

/// One unit running `vendor`'s own installer for `row`, as the user, landing in
/// `lands`.
///
/// The same unit on every platform that has one: what a vendor's installer is
/// is a line to run under this user's home, and neither the archive beside it
/// nor the Homebrew beside it has anything to say about that.
fn vendors_own(row: Row, vendor: Vendor, lands: PathBuf) -> Unit {
    Unit {
        line: vendor.line.to_owned(),
        covers: vec![row],
        doing: format!("Running {}'s installer…", vendor.who),
        how: How::AsTheUser,
        lands: Some(lands),
        chain: None,
        regrants: None,
        making: None,
    }
}

/// And every ticked row on a Mac, which is Homebrew's but for the two that are
/// their vendors' own.
///
/// **One unit per row, and each of them as the user**, Homebrew refusing to run
/// as root at all. A `brew install` lands nowhere worth writing down: both
/// prefixes are on the floor a Mac session's `PATH` is composed from — see
/// `sandbox::APPLE_INSTALLS` — so the row goes present off the very next probe
/// without `session_path` being touched. A vendor's installer writes what it
/// landed in the way it does on a Linux: the home's `.local/bin` is on that
/// floor too, and writing it is what the unit's `lands` has always meant.
///
/// **And where there is no `brew` yet, two units in front of them.** The
/// elevated one makes the prefix and hands it over, which is the whole of what
/// Homebrew's installer would have raised a dialog for; the installer itself
/// runs as the user over a prefix it finds writable. Both are the same [`Chain`]
/// as the `brew` lines behind them, so a prefix nobody could make fails every
/// ticked row at once, in the words it failed in, and no installer is run at
/// all.
///
/// **The sandbox row is neither.** `sandbox-exec` is Apple's own and on every
/// Mac, so the row is ticked by the probe rather than by anybody — and a press
/// that named it anyway has nothing to install and nothing to say about it.
fn homebrew(machine: &Machine, ticked: &[Row]) -> Plan {
    let getting = getting(machine, ticked);

    let mut units: Vec<Unit> = Vec::new();
    let mut beyond: Vec<(Row, String)> = Vec::new();

    for row in ticked {
        match on_a_mac(*row) {
            OnAMac::Nothing => {}

            OnAMac::Brew(brew) => match &getting {
                Getting::Beyond(why) => beyond.push((*row, why.clone())),
                _ => units.push(brew.unit(*row)),
            },

            // The two rows here that are not Homebrew's: their vendors' own
            // installers, under this user's home the way they are on a Linux —
            // see [`CLAUDE`] and [`GROK`].
            OnAMac::Vendor(vendor) => match machine.home() {
                Some(home) => units.push(vendors_own(*row, vendor, home.join(vendor.lands))),
                None => beyond.push((*row, no_home(*row))),
            },
        }
    }

    if let Getting::First(first) = getting {
        units.splice(0..0, first);
    }

    Plan {
        units,
        beyond,
        platform: machine.platform,
    }
}

/// What a `brew install` on this machine wants before it would work.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Getting {
    /// Nothing: `brew` is there.
    Nothing,

    /// The prefix and the installer, in that order, in front of everything
    /// ticked.
    First(Vec<Unit>),

    /// Or nothing doing, in the words of why — which every ticked `brew` row
    /// carries to the hint screen instead.
    Beyond(String),
}

/// Which of the three this machine is.
///
/// Asked once per press rather than per row: what it comes to is a `PATH` walk
/// for `brew`, and seven walks for one answer would be six too many.
fn getting(machine: &Machine, ticked: &[Row]) -> Getting {
    // A press with no `brew` line in it wants no Homebrew: a ticked Grok Build
    // by itself is xAI's installer and nothing else, and a Mac that has never
    // heard of Homebrew is not a machine to install one on over it.
    if machine.found(BREW).is_some()
        || !ticked
            .iter()
            .any(|row| matches!(on_a_mac(*row), OnAMac::Brew(_)))
    {
        return Getting::Nothing;
    }

    // The prefix is made as root and handed to somebody, so a machine whose
    // environment names nobody is one there is no handing it to: a prefix left
    // owned by root is a Homebrew that asks for a password at every install,
    // from a server that has nobody to ask.
    let Some(user) = machine.user() else {
        return Getting::Beyond(NO_USER.to_owned());
    };

    Getting::First(vec![
        Unit {
            line: format!(
                "mkdir -p {PREFIX} && chmod ug=rwx {PREFIX} && \
                 chgrp admin {PREFIX} && chown {} {PREFIX}",
                quoted(user),
            ),
            covers: Vec::new(),
            doing: "Making Homebrew's prefix…".to_owned(),
            how: How::Raised,
            lands: None,
            chain: Some(Chain::Homebrew),
            regrants: None,
            making: None,
        },
        Unit {
            line: HOMEBREW.to_owned(),
            covers: Vec::new(),
            doing: "Installing Homebrew…".to_owned(),
            how: How::AsTheUser,
            lands: None,
            chain: Some(Chain::Homebrew),
            regrants: None,
            making: None,
        },
    ])
}

/// What Homebrew calls one row, and which of its two shelves it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Brew {
    /// The name to install.
    name: &'static str,

    /// And whether it is a cask — an application rather than a formula, which
    /// is how Homebrew carries the two harnesses that ship as one.
    cask: bool,
}

impl Brew {
    /// The unit that installs it for `row`.
    fn unit(&self, row: Row) -> Unit {
        Unit {
            line: format!(
                "{BREW} install {}{}",
                if self.cask { "--cask " } else { "" },
                self.name,
            ),
            covers: vec![row],
            doing: format!("Installing {}…", self.name),
            how: How::AsTheUser,

            // Both Homebrew prefixes are on a Mac session's floor already, so
            // there is nothing here to write to `session_path` — see
            // [`homebrew`].
            lands: None,
            chain: Some(Chain::Homebrew),
            regrants: None,
            making: None,
        }
    }
}

/// How one row is installed on a Mac: Homebrew's, the vendor's own, or nothing
/// at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnAMac {
    /// The sandbox row, and only it: `sandbox-exec` is Apple's own.
    Nothing,

    /// A formula or a cask — the same names the hint screen's macOS tab shows,
    /// which is where the human who has to type one reads them.
    Brew(Brew),

    /// Or the vendor's own installer: Claude Code, which Anthropic's own
    /// installer keeps current where Homebrew's cask was only ever there for
    /// the Dock's `PATH`, and Grok Build, there being no Homebrew name that is
    /// really xAI's grok — see [`CLAUDE`] and [`GROK`].
    Vendor(Vendor),
}

/// Which of the three one row is.
fn on_a_mac(dependency: Row) -> OnAMac {
    match dependency {
        Row::Sandbox => OnAMac::Nothing,

        Row::Git => OnAMac::Brew(Brew {
            name: "git",
            cask: false,
        }),
        // Whose stable formula is opencode 2, so this is the one arm the port
        // to 2.x left alone: what a tick does on a Mac still on the 1.x
        // formula is upgrade it, `brew install` upgrading a formula that is
        // installed and outdated unless `HOMEBREW_NO_INSTALL_UPGRADE` says
        // otherwise (Homebrew's own manual page, `brew install`). Every other
        // platform's OpenCode row changed package — see [`OPENCODE`].
        Row::OPENCODE => OnAMac::Brew(Brew {
            name: "opencode",
            cask: false,
        }),
        Row::Gh => OnAMac::Brew(Brew {
            name: "gh",
            cask: false,
        }),

        // And the two rows that are their vendors' own installers here, the
        // way they are on a Linux. Claude Code's cask was the row for as long
        // as `~/.local/bin` was somewhere a Mac session could not look; the
        // Mac floor carries it now, so what a tick runs is the install that
        // stays current — see [`CLAUDE`], and ADR-0016's *Macs*.
        Row::CLAUDE => OnAMac::Vendor(CLAUDE),
        Row::GROK => OnAMac::Vendor(GROK),
        Row::AGY => OnAMac::Vendor(AGY),

        Row::Wsl => unreachable!("the WSL row is worked by `annexing`"),

        // A plugin's, whose manifest names its formula or its cask — see
        // [`packaged`].
        Row::Harness(_) => OnAMac::Brew(brew_package(dependency)),
    }
}

/// And every ticked row on an Intel Mac, which is the vendors' own installers,
/// one npm package, and GitHub's release zip.
///
/// **Nothing is raised here at all, and there is no `brew` line to raise it
/// for.** Homebrew has dropped this machine: its installer refuses an Intel Mac
/// outright and its formulae there get no bottles, so the elevated step that
/// made its prefix — a `chmod /usr/local`, on a firmlink root no Mac since
/// Catalina allows one on — is a dialog this arm never puts up. See ADR-0016's
/// *Macs*.
///
/// **What is left is what installs under this user's home**: Anthropic's for
/// Claude Code and xAI's for Grok Build, each of them the same unit the other
/// arms run as the user, each landing under the home and each written to
/// `session_path`.
///
/// **And OpenCode is npm's here as it is everywhere else.** It was this arm's
/// third vendor script until the port to opencode 2: that script installs the
/// 1.x line and refuses 2.x outright, while `@opencode/cli` names a
/// `-darwin-x64` native package of its own — so the row is the same
/// `npm install -g` the Linux and Windows arms run, as the user, nothing
/// raised. **Run only where this machine has an `npm`**, which is the one
/// thing this arm cannot install: node is a package manager's or a version
/// manager's, and Homebrew has dropped this machine. Without one the row goes
/// to the hint screen with the sentence that says so — see [`NPM_ON_INTEL`].
///
/// **And what an `npm install -g` lands in is nowhere worth writing down**,
/// the way it is on a Linux: a global install under the node a Mac without
/// Homebrew has is `/usr/local/bin`, which is on the floor a Mac session's
/// `PATH` is composed from already — see `sandbox::APPLE_INSTALLS`.
///
/// **And `gh` is GitHub's own release**, which is the one row here that is
/// neither a package nor a vendor's script: a zip per release, unpacked into
/// the home's `.local/bin` as the user, at the version `releases/latest`
/// redirects to when the human presses Next — see [`GH_RELEASE`].
///
/// **And two rows go to the hint screen**, which is what a row with nothing to
/// run has always done: `git` is Apple's command line tools and the dialog that
/// installs them is on that machine's screen, and a plugin's harness whose
/// manifest names a Homebrew package has nothing a Mac without Homebrew can
/// use. Each carries the sentence that says so — see [`XCODE_TOOLS`] and
/// [`on_an_intel_mac_by_hand`].
///
/// **The sandbox row is neither**, as it is on the other Mac: `sandbox-exec` is
/// Apple's own and the probe ticks it.
fn intel(machine: &Machine, ticked: &[Row]) -> Plan {
    let mut units: Vec<Unit> = Vec::new();
    let mut beyond: Vec<(Row, String)> = Vec::new();

    for row in ticked {
        match on_an_intel_mac(*row) {
            OnAnIntelMac::Nothing => {}

            OnAnIntelMac::Vendor(vendor) => match machine.home() {
                Some(home) => units.push(vendors_own(*row, vendor, home.join(vendor.lands))),
                None => beyond.push((*row, no_home(*row))),
            },

            // As the user and raising nothing, this arm raising nothing at
            // all: a global install is the human's node's business and the
            // dialog this Mac never puts up could not help it.
            OnAnIntelMac::FromNpm(npm) => match machine.found(NPM) {
                Some(_) => units.push(Unit {
                    line: npm_lines(&[npm]).join(" && "),
                    covers: vec![*row],
                    doing: format!("Installing {}…", npm.package),
                    how: How::AsTheUser,
                    lands: None,
                    chain: None,
                    regrants: None,
                    making: None,
                }),
                None => beyond.push((*row, NPM_ON_INTEL.to_owned())),
            },

            // Which lands under the home the same way a vendor's installer
            // does, and is the hint screen's for the same reason where there
            // is none to land under.
            OnAnIntelMac::Release => match machine.home() {
                Some(home) => units.push(ghs_release(home)),
                None => beyond.push((*row, no_home(*row))),
            },

            OnAnIntelMac::Beyond(why) => beyond.push((*row, why)),
        }
    }

    Plan {
        units,
        beyond,
        platform: machine.platform,
    }
}

/// How one row is installed on an Intel Mac: the vendor's own installer, a
/// package npm carries, GitHub's own release, nothing at all, or nothing that
/// can be done from here.
#[derive(Debug, Clone, PartialEq, Eq)]
enum OnAnIntelMac {
    /// The sandbox row, and only it: `sandbox-exec` is Apple's own.
    Nothing,

    /// A vendor's own installer, run as the user under this user's home.
    Vendor(Vendor),

    /// Or a package npm carries, installed globally under whatever node this
    /// machine has — the OpenCode row, and only it, there being no Homebrew
    /// here to carry node for the other one.
    FromNpm(Npm),

    /// Or GitHub's release zip, unpacked under that home — the `gh` row, and
    /// only it. See [`GH_RELEASE`].
    Release,

    /// Or a row this machine has nothing to run for, with the sentence that
    /// goes under it on the hint screen.
    Beyond(String),
}

/// Which of the four one row is.
fn on_an_intel_mac(dependency: Row) -> OnAnIntelMac {
    match dependency {
        Row::Sandbox => OnAnIntelMac::Nothing,

        Row::CLAUDE => OnAnIntelMac::Vendor(CLAUDE),
        Row::GROK => OnAnIntelMac::Vendor(GROK),
        Row::AGY => OnAnIntelMac::Vendor(AGY),
        Row::OPENCODE => OnAnIntelMac::FromNpm(OPENCODE),
        Row::Gh => OnAnIntelMac::Release,

        Row::Git => OnAnIntelMac::Beyond(XCODE_TOOLS.to_owned()),

        Row::Wsl => unreachable!("the WSL row is worked by `annexing`"),

        // A plugin's whose manifest names a Homebrew package — see
        // [`packaged`].
        Row::Harness(_) => OnAnIntelMac::Beyond(on_an_intel_mac_by_hand(named(dependency))),
    }
}

/// And installing one npm harness as PowerShell takes it: the removal and the
/// install, in that order, on one line.
///
/// One row is one raised unit on this platform, so a package being replaced is
/// removed inside that unit rather than in a line of its own — see
/// [`npm_lines`], which is the same two commands where the dialog is a Unix
/// shell's.
fn windows_npm(npm: Npm) -> String {
    let installing = format!("{NPM} install -g {}", npm.package);

    match npm.replacing {
        Some(replaced) => format!("{NPM} uninstall -g {replaced}; {installing}"),
        None => installing,
    }
}

/// One unit unpacking GitHub's release of `gh` into `home`'s own `.local/bin`,
/// as the user.
///
/// **The shape every as-the-user unit here has**, and for the reason they all
/// do: nothing it writes is outside this user's home, so a password dialog in
/// front of it would be asking for a privilege it has no use for. What it
/// landed in is written to `session_path` like any other — `.local/bin` is on
/// the Mac floor already, and writing it is what the unit's `lands` has always
/// meant.
fn ghs_release(home: &Path) -> Unit {
    Unit {
        line: GH_RELEASE.to_owned(),
        covers: vec![Row::Gh],
        doing: "Unpacking GitHub's release of gh…".to_owned(),
        how: How::AsTheUser,
        lands: Some(home.join(LOCAL_BIN)),
        chain: None,
        regrants: None,
        making: None,
    }
}

/// And every ticked row on a Windows machine, which is one raised unit apiece.
///
/// **Everything goes behind the dialog here**, which is the other way up from
/// both Unixes and is what that dialog is: `Start-Process -Verb RunAs` raises
/// the *same* user with their administrator token, so `%USERPROFILE%` on the
/// far side of it is still the human's own. A vendor's installer raised there
/// lands where a session looks, which is the whole of what kept those two out
/// of the dialog on a Linux — see [`vendors_own`]. And a package manager
/// needs it: `winget` writing into Program Files is an administrator's call.
///
/// **One unit each rather than one batch.** `winget` takes one id at a time,
/// and the two harnesses that come off npm are their own line apiece, so
/// there is no batch to be made: what one press comes to is a dialog per
/// ticked row, which is what this platform has instead.
///
/// **And node in front of the npm rows** where this machine has no `npm`,
/// chained to them so that a `winget` nobody allowed fails them in its own
/// words rather than leaving each to fail for want of a program — see
/// [`Chain::Node`].
///
/// **The sandbox row is not an install at all.** It is the local account this
/// Data Directory's sessions run as, and what it runs is Verkstead's own
/// elevated verb — see [`the_account`]. A machine this server cannot name
/// itself on, or one it was never told the Data Directory of, is a row for the
/// hint screen with the line a human runs instead.
fn windows(machine: &Machine, ticked: &[Row]) -> Plan {
    let mut units: Vec<Unit> = Vec::new();
    let mut beyond: Vec<(Row, String)> = Vec::new();
    let mut from_npm = false;

    for row in ticked {
        match on_windows(*row) {
            OnWindows::Account => match the_account(machine) {
                Ok(unit) => units.push(unit),
                Err(why) => beyond.push((*row, why)),
            },

            OnWindows::Winget(id) => units.push(winget(vec![*row], id, None)),

            OnWindows::FromNpm(npm) => {
                from_npm = true;

                units.push(Unit {
                    // The two lines joined with `;` rather than `&&`, this
                    // dialog's shell being Windows PowerShell, where `&&` is
                    // not a word at all — see [`powershell`]. Nothing is lost
                    // by it: a removal that really failed leaves the old
                    // program where it was, so the install behind it fails in
                    // npm's own words and the row says so.
                    line: windows_npm(npm),
                    covers: vec![*row],
                    doing: format!("Installing {}…", npm.package),
                    how: How::Raised,
                    lands: None,
                    chain: Some(Chain::Node),
                    regrants: None,
                    making: None,
                });
            }

            // Under the home this machine names, which is `%USERPROFILE%` —
            // see [`crate::platform::home_dir`]. A server started without one
            // is a machine neither installer has anywhere to land in, exactly
            // as it is on a Linux.
            OnWindows::Vendor(vendor) => match machine.home() {
                Some(home) => units.push(Unit {
                    how: How::Raised,
                    ..vendors_own(*row, vendor, home.join(vendor.lands))
                }),
                None => beyond.push((*row, no_home(*row))),
            },
        }
    }

    // The node winget carries, where an npm harness was ticked and this machine
    // has no `npm`. In front of every ticked row rather than only in front of
    // those two, which is where Homebrew's own units go and for the same
    // reason: what is being installed first is what the rest is installed with.
    //
    // A row of nobody's, like Homebrew's two: what a session runs is the
    // harness, and a row for the plumbing under it would be a row about
    // plumbing.
    if from_npm && machine.found(NPM).is_none() {
        units.insert(0, winget(Vec::new(), NODE_ON_WINDOWS, Some(Chain::Node)));
    }

    Plan {
        units,
        beyond,
        platform: machine.platform,
    }
}

/// One `winget install` of `id`, for the rows it installs.
///
/// `covers` is empty for the one that installs node, which is a unit nobody's
/// row is about.
fn winget(covers: Vec<Row>, id: &str, chain: Option<Chain>) -> Unit {
    Unit {
        line: format!("{WINGET} {id} {UNATTENDED}"),
        covers,
        doing: format!("Installing {id}…"),
        how: How::Raised,

        // A winget install lands on the machine's own floor, which every
        // session's `PATH` already ends with — so there is nothing here to
        // write to `session_path`.
        lands: None,
        chain,
        regrants: None,
        making: None,
    }
}

/// And the unit that makes the account a Windows session runs as, which is what
/// the sandbox row installs.
///
/// **Verkstead's own verb, raised.** Creating a local account is an
/// administrator's call (ADR-0014, *Amended: the Sandbox is an account*), which
/// is why it was a line to type in an elevated terminal — and the runas arm is
/// that terminal, opened for the human by the press. The Data Directory is said
/// outright rather than left to the environment, the account's name being a
/// fingerprint of it: a verb that resolved a different directory would make a
/// different account.
///
/// And it says which account it made, so that the named pipe is re-opened
/// granting it — see [`Unit::regrants`].
fn the_account(machine: &Machine) -> Result<Unit, String> {
    let Some(verkstead) = machine.verkstead() else {
        return Err(NO_IMAGE.to_owned());
    };

    let Some(data_dir) = machine.data_dir() else {
        return Err(NO_DATA_DIRECTORY.to_owned());
    };

    let account = crate::sandbox::account::named(data_dir);

    Ok(Unit {
        line: format!(
            "& {} {MAKE_THE_ACCOUNT} {}",
            said(&verkstead.to_string_lossy()),
            said(&data_dir.to_string_lossy()),
        ),
        covers: vec![Row::Sandbox],
        doing: format!("Making the local account {account} sessions run as…"),
        how: How::Raised,
        lands: None,
        chain: None,
        regrants: Some(account),
        making: None,
    })
}

/// How one row is installed on Windows: the account itself, a package winget
/// carries, a package npm carries, or the vendor's own installer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnWindows {
    /// The sandbox row, which on this platform is the local account this Data
    /// Directory's sessions run as — see [`the_account`].
    Account,

    /// A package winget carries, under the id it carries it as — the same ids
    /// the hint screen's Windows tab shows.
    Winget(&'static str),

    /// A package npm carries, installed globally under the node the unit in
    /// front of it made sure of.
    FromNpm(Npm),

    /// Or the vendor's own installer, which is the PowerShell one here — see
    /// [`CLAUDE_ON_WINDOWS`] and [`GROK_ON_WINDOWS`].
    Vendor(Vendor),
}

/// Which of the four one row is.
///
/// **The same three-way split the other platforms have, with the account in
/// front of it.** Claude Code is the native installer here as it is on a Linux
/// — winget carries no Anthropic package — and the two npm harnesses are npm's
/// for want of anything else that is really theirs.
fn on_windows(dependency: Row) -> OnWindows {
    match dependency {
        Row::Sandbox => OnWindows::Account,

        Row::Git => OnWindows::Winget("Git.Git"),
        Row::Gh => OnWindows::Winget("GitHub.cli"),

        Row::OPENCODE => OnWindows::FromNpm(OPENCODE),

        Row::CLAUDE => OnWindows::Vendor(CLAUDE_ON_WINDOWS),
        Row::GROK => OnWindows::Vendor(GROK_ON_WINDOWS),
        Row::AGY => OnWindows::Vendor(AGY_ON_WINDOWS),

        Row::Wsl => unreachable!("the WSL row is worked by `annexing`"),

        // A plugin's whose manifest names its npm package — see [`packaged`].
        Row::Harness(_) => OnWindows::FromNpm(Npm {
            package: npm_package(dependency, Platform::Windows),
            replacing: None,
        }),
    }
}

/// A plan that installs nothing, every ticked row failed with the same
/// sentence.
fn nothing(machine: &Machine, ticked: &[Row], why: &str) -> Plan {
    Plan {
        units: Vec::new(),
        beyond: ticked
            .iter()
            .map(|dependency| (*dependency, why.to_owned()))
            .collect(),
        platform: machine.platform,
    }
}

/// One distribution's package manager: the words that install a list, and the
/// one name the three of them disagree about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Packager {
    /// What goes in front of the package names, answering no questions: an
    /// install behind a password dialog has nobody at a terminal to say yes.
    install: &'static [&'static str],

    /// And what brings its list of what the archive holds up to date first,
    /// where this one keeps such a list and will not fetch it for itself.
    ///
    /// **Which is `apt` and nothing else here.** A Debian or an Ubuntu whose
    /// lists are a few weeks old is asking the archive for a version the pool
    /// has already dropped, and the install fails fetching it — on the one
    /// dialog this whole design allows, taking every ticked row with it and
    /// landing the human on a hint screen whose line would fail the same way.
    /// `dnf` refreshes metadata it considers expired without being asked, and
    /// `pacman`'s refresh is the thing Arch itself says not to do on its own:
    /// `-Sy` in front of an install is the partial upgrade that breaks a
    /// machine, and `-Syu` is a whole system upgrade, which is a great deal
    /// more than anybody pressed Next for.
    ///
    /// **Best effort, and joined with `;` rather than `&&`.** A refresh exits
    /// non-zero for one unreachable source, and a desktop carrying a third-party
    /// list that has gone away is the ordinary case of that — so a refresh that
    /// could not reach everything is not a reason to refuse an install of
    /// packages the machine's own archive still carries. What it is for is the
    /// install's chances rather than its permission.
    refresh: Option<&'static [&'static str]>,

    /// What the GitHub CLI is called in this archive. `bubblewrap`, `git`,
    /// `nodejs` and `npm` are the same word on all three.
    gh: &'static str,
}

/// How one row is installed on a machine whose package manager is known.
///
/// **Every row has one of the three**, which is what makes the hint screen a
/// screen about machines rather than about rows: on a distribution Verkstead has
/// a command for, nothing that was ticked is left with nowhere to go — see
/// [`no_command`], which is the whole of the other arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Installs {
    /// A package this distribution carries, under the name it calls it.
    Package(&'static str),

    /// A package npm carries, installed globally under the node the elevated
    /// batch has just made sure of.
    FromNpm(Npm),

    /// Or the vendor's own installer, run as the user — see [`Vendor`].
    Vendor(Vendor),
}

/// Which of the three one row is, on a machine whose `packager` is this one.
///
/// **Claude Code's npm package is not what a ticked row installs.** The native
/// installer is the one that stays current, which is why the wizard's own tab
/// leads with it and why the two npm harnesses here are the other two. And the
/// `grok-cli` in nixpkgs and the one on npm are other people's projects rather
/// than xAI's grok, so neither is a package this could name.
fn installs(packager: Packager, dependency: Row) -> Installs {
    match dependency {
        // `bubblewrap`, `git`, `nodejs` and `npm` are the same word in all three
        // archives; the GitHub CLI is the one they disagree about.
        Row::Sandbox => Installs::Package("bubblewrap"),
        Row::Git => Installs::Package("git"),
        Row::Gh => Installs::Package(packager.gh),

        Row::OPENCODE => Installs::FromNpm(OPENCODE),

        Row::CLAUDE => Installs::Vendor(CLAUDE),
        Row::GROK => Installs::Vendor(GROK),
        Row::AGY => Installs::Vendor(AGY),

        Row::Wsl => unreachable!("the WSL row is worked by `annexing`"),

        // A plugin's whose manifest names its npm package — see [`packaged`].
        Row::Harness(_) => Installs::FromNpm(Npm {
            package: npm_package(dependency, Platform::Linux),
            replacing: None,
        }),
    }
}

/// And which package manager a distribution has.
///
/// The three Linux families whose command is written down, and nothing for the
/// rest: NixOS installs from its configuration rather than from a command, a
/// Linux naming none of the five is one no line here would be right on, a Mac
/// never reaches this at all — Homebrew is no archive of the machine's and has
/// its own arm, see [`homebrew`] — and Windows is its own task.
fn packager(distro: Distro) -> Option<Packager> {
    match distro {
        Distro::Ubuntu | Distro::Debian => Some(Packager {
            install: &["apt-get", "install", "-y"],
            refresh: Some(&["apt-get", "update"]),
            gh: "gh",
        }),
        Distro::Fedora => Some(Packager {
            install: &["dnf", "install", "-y"],
            refresh: None,
            gh: "gh",
        }),
        Distro::Arch => Some(Packager {
            install: &["pacman", "-S", "--noconfirm"],
            refresh: None,
            gh: "github-cli",
        }),
        Distro::NixOs
        | Distro::OtherLinux
        | Distro::MacOs
        | Distro::MacOsIntel
        | Distro::Windows => None,
    }
}

/// What goes under a row on a machine there is no command for at all.
fn no_command(distro: Distro) -> String {
    match distro {
        Distro::NixOs => {
            "NixOS installs what it has from its configuration rather than from a command."
        }
        Distro::OtherLinux => "Verkstead has no install command for this distribution.",
        _ => "Verkstead has no install command for this machine.",
    }
    .to_owned()
}

/// And what goes under a row whose installer would land under a home this
/// machine does not name.
///
/// The vendors' installers all write under `$HOME`, so a server started
/// with none — a unit file's environment with the variable unset — has nowhere
/// to put what they install and nothing to write to `session_path` afterwards.
fn no_home(dependency: Row) -> String {
    format!(
        "{} installs under a home directory, and this server was started \
         without one.",
        named(dependency)
    )
}

/// What a row is called in a sentence.
fn named(dependency: Row) -> &'static str {
    match dependency {
        Row::Sandbox => "bubblewrap",
        Row::Git => "git",
        Row::CLAUDE => "Claude Code",
        Row::GROK => "Grok Build",
        Row::OPENCODE => "OpenCode",
        Row::AGY => "The Antigravity CLI",
        Row::Gh => "The GitHub CLI",
        Row::Wsl => "WSL",
        // A plugin's, by the name its manifest gives it.
        Row::Harness(agent_type) => {
            crate::harness::of(agent_type).map_or("The harness", |harness| harness.named())
        }
    }
}

/// `line` as the command a dialog is put in front of, touching `marker` before
/// anything else it does.
///
/// One shell line rather than an argument vector, because the elevated batch is
/// two commands joined and the marker is a third — see [`STARTED`]. Whose shell
/// is the platform's: `/bin/sh` on the two Unixes, and PowerShell on the one
/// whose installers are written in it.
fn raising(platform: Platform, line: &str, marker: Option<&Path>) -> Vec<String> {
    if platform == Platform::Windows {
        return powershell(line, marker);
    }

    let line = match marker {
        Some(marker) => format!(": > {} && {line}", quoted(&marker.to_string_lossy())),
        None => line.to_owned(),
    };

    vec![SHELL.to_owned(), "-c".to_owned(), line]
}

/// And the same line as PowerShell takes one: encoded, and in one word.
///
/// **Encoded because of what raises it.** The runas arm hands the command to
/// `Start-Process -ArgumentList`, which joins its arguments with spaces and
/// quotes none of them — so a script with a space in it would arrive as a
/// dozen arguments. `-EncodedCommand` takes base64 of UTF-16, which is one word
/// with nothing in it a command line has an opinion about. See
/// [`crate::elevate`], which is the arm this is for.
///
/// **`Stop` because a cmdlet that fails is not a shell that failed.** A failing
/// native command sets `$LASTEXITCODE` and a failing cmdlet — which is what
/// `irm` is — writes an error and carries on, so without this an installer that
/// could not reach the network would be a unit that reported success. With it
/// the error is terminating, PowerShell exits non-zero, and the row fails.
fn powershell(line: &str, marker: Option<&Path>) -> Vec<String> {
    let mut script = String::from("$ErrorActionPreference = 'Stop'; ");

    if let Some(marker) = marker {
        script.push_str(&format!(
            "New-Item -Force -ItemType File -Path {} | Out-Null; ",
            said(&marker.to_string_lossy()),
        ));
    }

    // And out with what the line exited with, `Start-Process -PassThru` on the
    // other side of the dialog reporting the exit code of *this* process. A
    // line that ran no native command leaves `$LASTEXITCODE` unset, which exits
    // nought: nothing failed, and a cmdlet that did would have thrown above.
    script.push_str(line);
    script.push_str("; exit $LASTEXITCODE");

    let utf16: Vec<u8> = script
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();

    vec![
        "powershell".to_owned(),
        "-NoProfile".to_owned(),
        "-NonInteractive".to_owned(),
        "-EncodedCommand".to_owned(),
        base64::engine::general_purpose::STANDARD.encode(utf16),
    ]
}

/// `word` as one word of a shell line.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// And as one word of a PowerShell line, where the character that ends a
/// literal string is written twice to mean itself.
fn said(word: &str) -> String {
    format!("'{}'", word.replace('\'', "''"))
}

/// What the status line says while a dialog is up.
///
/// It names the machine because of who may be reading it: the human answering
/// this wizard can be on a phone on the tailnet, and a dialog is on the screen
/// of the machine Verkstead is running on.
fn asking(hostname: &str) -> String {
    format!("Waiting for the password dialog on {hostname}…")
}

/// `ticked` in the order the step draws its rows, each of them once.
fn ordered(ticked: &[Row]) -> Vec<Row> {
    let mut ordered: Vec<Row> = Vec::new();

    for row in ticked {
        if !ordered.contains(row) {
            ordered.push(*row);
        }
    }

    // Stable, so plugins' harnesses keep the order they were ticked in, which
    // is the order the wizard draws them.
    ordered.sort_by_key(|row| place(*row));
    ordered
}

/// Where one row is in that order: a plugin's harness after the built-ins and
/// before `gh`, which is where the wizard draws it.
fn place(dependency: Row) -> usize {
    let rows = rows();
    let after_the_built_ins = rows
        .iter()
        .position(|row| *row == Row::Gh)
        .unwrap_or(rows.len());

    match dependency.plugged() {
        Some(_) => after_the_built_ins,
        None => rows
            .iter()
            .position(|row| *row == dependency)
            .map_or(rows.len(), |place| {
                place + usize::from(place >= after_the_built_ins)
            }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    use crate::platform::{Environment, Platform};

    /// A plugin's commands run a step apiece: a comment ending one takes
    /// nothing after it with it, and the first that fails stops the rest and
    /// fails the line.
    #[cfg(unix)]
    #[test]
    fn a_plugins_commands_run_a_step_apiece_and_stop_at_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let ran = |commands: &[&str]| {
            let commands: Vec<String> = commands.iter().map(|line| (*line).to_owned()).collect();
            std::process::Command::new(SHELL)
                .arg("-c")
                .arg(stepped(Platform::HERE, &commands))
                .current_dir(dir.path())
                .status()
                .unwrap()
                .success()
        };

        assert!(ran(&["touch one  # the first", "touch two"]));
        assert!(
            dir.path().join("two").exists(),
            "a comment swallowed the next step"
        );

        assert!(!ran(&["false", "touch three"]));
        assert!(
            !dir.path().join("three").exists(),
            "a step ran after a failure"
        );

        assert!(!ran(&["false\ntouch four", "touch five"]));
        assert!(
            !dir.path().join("four").exists() && !dir.path().join("five").exists(),
            "a step running over several lines went on past a line that failed"
        );
    }

    /// A check after each line that ends a statement, and none inside a block
    /// left open, a here-string, or a line carried on to the next.
    #[test]
    fn a_windows_step_is_checked_after_every_statement_it_holds() {
        const CHECK: &str = "if ($LASTEXITCODE) { exit $LASTEXITCODE }";

        assert_eq!(
            each_line_checked("npm i -g one\nnpm i -g two"),
            format!("npm i -g one\n{CHECK}\nnpm i -g two\n{CHECK}")
        );
        assert_eq!(
            each_line_checked("foreach ($p in 'a', 'b') {\n  npm i -g $p\n}"),
            format!("foreach ($p in 'a', 'b') {{\n  npm i -g $p\n}}\n{CHECK}")
        );
        assert_eq!(
            each_line_checked("$text = @\"\nnot (a statement\n\"@\nGet-Item x |\n  Out-Null"),
            format!("$text = @\"\nnot (a statement\n\"@\nGet-Item x |\n  Out-Null\n{CHECK}")
        );
    }

    /// And under the shell Windows raises, Windows PowerShell 5.1, as the one
    /// script the raise hands it: a comment ending one step takes nothing with
    /// it, and the first step that fails — a program exiting non-zero or a
    /// cmdlet that throws — stops the rest and fails the script, with the
    /// program's own exit code.
    #[cfg(windows)]
    #[test]
    fn a_plugins_commands_run_under_windows_powershell_a_step_apiece() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| said(&dir.path().join(name).to_string_lossy());
        let made = |name: &str| format!("New-Item -ItemType File -Path {} | Out-Null", at(name));
        let ran = |commands: &[String]| {
            let script = raising(
                Platform::Windows,
                &stepped(Platform::Windows, commands),
                None,
            );
            let (program, arguments) = script.split_first().unwrap();
            std::process::Command::new(program)
                .args(arguments)
                .output()
                .unwrap()
        };

        let edition = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "$PSVersionTable.PSVersion.Major"])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&edition.stdout).trim(),
            "5",
            "the shell raised is Windows PowerShell 5.1"
        );

        let all = ran(&[
            format!("{}  # the first", made("one")),
            "cmd.exe /c exit 0".to_owned(),
            made("two"),
        ]);
        assert!(all.status.success(), "{all:?}");
        assert!(
            dir.path().join("two").exists(),
            "a comment swallowed the next step"
        );

        let exited = ran(&["cmd.exe /c exit 3".to_owned(), made("three")]);
        assert_eq!(exited.status.code(), Some(3), "{exited:?}");
        assert!(
            !dir.path().join("three").exists(),
            "a step ran after a program failed"
        );

        let early = ran(&[format!("cmd.exe /c exit 5\n{}", made("five")), made("six")]);
        assert_eq!(early.status.code(), Some(5), "{early:?}");
        assert!(
            !dir.path().join("five").exists() && !dir.path().join("six").exists(),
            "a step running over several lines went on past a program that failed"
        );

        let threw = ran(&[format!("Get-Item {}", at("missing")), made("four")]);
        assert!(!threw.status.success(), "{threw:?}");
        assert!(
            !dir.path().join("four").exists(),
            "a step ran after a cmdlet threw"
        );
    }

    /// And on Windows, where the shell is Windows PowerShell and has no `&&`,
    /// each is a script block of its own lines, checked once it is closed.
    #[test]
    fn a_plugins_commands_on_windows_are_a_block_apiece() {
        let commands = [
            "npm i -g stub  # global".to_owned(),
            "stub --setup".to_owned(),
        ];

        assert_eq!(
            stepped(Platform::Windows, &commands),
            "& {\nnpm i -g stub  # global\nif ($LASTEXITCODE) { exit $LASTEXITCODE }\n}\n\
             if ($LASTEXITCODE) { exit $LASTEXITCODE }\n\
             & {\nstub --setup\nif ($LASTEXITCODE) { exit $LASTEXITCODE }\n}\n\
             if ($LASTEXITCODE) { exit $LASTEXITCODE }"
        );
        assert!(!stepped(Platform::Windows, &commands).contains("&&"));
    }

    /// The sandbox, git and one npm harness, which is the ticking the whole of
    /// this is about: two packages, a package manager that has neither of the
    /// other two, and a harness that comes off npm.
    const TICKED: &[Row] = &[Row::Sandbox, Row::Git, Row::CODEX];

    /// The home a stated machine runs under, which is what the two vendors'
    /// installers land under.
    const HOME: &str = "/home/you";

    /// And who it runs as, which is who a Mac hands Homebrew's prefix to.
    const USER: &str = "ada";

    /// A machine on `distro` with nothing on its `PATH`, which is a machine
    /// with no `npm` and no `brew`.
    fn machine(distro: Distro) -> Machine {
        stated(distro, &PathBuf::new())
    }

    /// The same, searching `dir` — which is how a machine that *has* one of
    /// them is stated.
    ///
    /// **Unix only, and that is what `dir` is.** A stated Unix machine's `PATH`
    /// is a Unix `PATH` wherever it is read — [`crate::sandbox::on_the_path`]
    /// splits one on `:` on every host, deliberately, because the value it is
    /// splitting is that platform's rather than the runner's. So a directory
    /// this suite really put a stub in can only be named on a host whose
    /// directories are nameable that way: on Windows the temp directory is
    /// `C:\…`, which splits into a drive letter and a path on no drive, and the
    /// stub is found nowhere. Every caller carries the `cfg`, and the machines
    /// stated with nothing on their `PATH` — [`machine`] — need none of it.
    fn stated(distro: Distro, dir: &Path) -> Machine {
        under(distro, dir, Some(PathBuf::from(HOME)))
    }

    /// And the same again under `home`, which is `None` for the one machine
    /// this asks about that names none.
    fn under(distro: Distro, dir: &Path, home: Option<PathBuf>) -> Machine {
        named(distro, dir, home, Some(USER.to_owned()))
    }

    /// And the whole of it, for the other machine that names nobody.
    fn named(distro: Distro, dir: &Path, home: Option<PathBuf>, user: Option<String>) -> Machine {
        let (platform, os_release) = match distro {
            // Both Macs are the one platform, and what tells them apart is
            // what `sysctl` said — which is stated below.
            Distro::MacOs | Distro::MacOsIntel => (Platform::MacOs, None),
            Distro::Windows => (Platform::Windows, None),
            Distro::NixOs => (Platform::Linux, Some("ID=nixos\n")),
            Distro::Ubuntu => (Platform::Linux, Some("ID=ubuntu\n")),
            Distro::Fedora => (Platform::Linux, Some("ID=fedora\n")),
            Distro::Debian => (Platform::Linux, Some("ID=debian\n")),
            Distro::Arch => (Platform::Linux, Some("ID=arch\n")),
            Distro::OtherLinux => (Platform::Linux, None),
        };

        // Whichever variable this platform keeps a home in, so that a stated
        // Windows machine names one the way a stated Linux does — see
        // [`crate::platform::home_dir`].
        let environment = match platform {
            Platform::Windows => Environment {
                userprofile: home,
                user,
                ..Environment::default()
            },
            Platform::Linux | Platform::MacOs => Environment {
                home,
                user,
                ..Environment::default()
            },
        };

        Machine::stated(
            platform,
            OsString::from(dir.as_os_str()),
            OsString::from(dir.as_os_str()),
            None,
            os_release.map(str::to_owned),
            &environment,
        )
        // The one a Mac answers `hw.optional.arm64` with, which is what makes
        // it Homebrew's Mac — see `onboarding::mac`. Every other machine says
        // nothing, an Intel Mac included.
        .arm64((distro == Distro::MacOs).then(|| "1".to_owned()))
    }

    /// The profile a stated Windows machine runs under, which is where its
    /// vendors' installers land.
    const PROFILE: &str = r"C:\Users\ada";

    /// And the Data Directory it keeps, and the image it is running: the two
    /// the account row wants, and the two only the Windows arm asks for.
    const DATA_DIR: &str = r"C:\ProgramData\verkstead";
    const VERKSTEAD: &str = r"C:\Program Files\Verkstead\verkstead.exe";

    /// And what it calls a program, which is the one thing on this platform
    /// that says a name on the `PATH` is one: `npm` is `npm.cmd` here, so a
    /// machine asked whether it has one has to be told the extensions.
    const PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

    /// A stated Windows machine that knows all of them, searching `dir`.
    fn windows_machine(dir: &Path) -> Machine {
        Machine::stated(
            Platform::Windows,
            OsString::from(dir.as_os_str()),
            OsString::from(dir.as_os_str()),
            Some(OsString::from(PATHEXT)),
            None,
            &Environment {
                userprofile: Some(PathBuf::from(PROFILE)),
                user: Some(USER.to_owned()),
                ..Environment::default()
            },
        )
        .against(Path::new(DATA_DIR))
        .running(Some(PathBuf::from(VERKSTEAD)))
    }

    /// The one command a plan of one unit raises.
    fn line(plan: &Plan) -> &str {
        let [unit] = plan.units.as_slice() else {
            panic!("one press is one dialog: {plan:?}");
        };

        &unit.line
    }

    /// Nothing at all, which is what a run does on a machine it installs
    /// nothing on: the two arms that use it never reach a unit.
    fn as_nobody() -> AsTheUser {
        AsTheUser {
            home: None,
            path: OsString::new(),
        }
    }

    /// And a settings handle over a directory nothing here writes: the two
    /// plans worked below have no unit that lands anywhere.
    fn nowhere() -> Settings {
        Settings::in_data_dir(Path::new("/nonexistent"))
    }

    /// Which rows a plan says nothing here can install.
    fn beyond(plan: &Plan) -> Vec<Row> {
        plan.beyond.iter().map(|(row, _)| *row).collect()
    }

    /// The order the rows are worked in is the order the wizard draws them,
    /// which is the order the probe answers in.
    ///
    /// Two lists in two modules, held together here: a run that installed in
    /// one order under a page that listed in another would be two accounts of
    /// one press.
    #[test]
    fn the_rows_are_worked_in_the_order_the_wizard_draws_them() {
        // A Windows with a box, which is the one machine drawing every row.
        let drawn: Vec<Row> = annexed(Probed::NoWsl)
            .rows()
            .iter()
            .map(|row| Row::of(&row.dependency))
            .collect();

        assert_eq!(drawn, rows());
    }

    /// A built-in plugin's install is read for the platform the plan is for,
    /// not the one the suite runs on: Codex is an npm package on Linux and
    /// Windows and a cask on a Mac, which is what lets a Mac runner plan the
    /// other platforms' installs.
    #[test]
    fn a_built_in_plugins_install_is_read_for_the_platform_planned_for() {
        for platform in [Platform::Linux, Platform::Windows] {
            let install = declared(Row::CODEX, platform).expect("Codex declares an install");
            assert_eq!(install.npm, Some("@openai/codex"), "{platform:?}");
            assert_eq!(install.cask, None, "{platform:?}");
        }

        let mac = declared(Row::CODEX, Platform::MacOs).expect("and one on a Mac");
        assert_eq!((mac.npm, mac.cask), (None, Some("codex")));
    }

    /// Each of the three package managers is its own line, and every ticked
    /// package is on it.
    #[test]
    fn one_command_per_distribution_names_every_ticked_package() {
        assert_eq!(
            line(&plan(&machine(Distro::Ubuntu), TICKED)),
            "apt-get update; apt-get install -y bubblewrap git nodejs npm && \
             npm install -g @openai/codex",
        );

        assert_eq!(
            line(&plan(&machine(Distro::Debian), TICKED)),
            "apt-get update; apt-get install -y bubblewrap git nodejs npm && \
             npm install -g @openai/codex",
        );

        assert_eq!(
            line(&plan(&machine(Distro::Fedora), TICKED)),
            "dnf install -y bubblewrap git nodejs npm && npm install -g @openai/codex",
        );

        assert_eq!(
            line(&plan(&machine(Distro::Arch), TICKED)),
            "pacman -S --noconfirm bubblewrap git nodejs npm && npm install -g @openai/codex",
        );
    }

    /// And a ticked OpenCode row takes the 1.x package off the machine before
    /// it installs the 2.x one, in the same batch and in that order.
    ///
    /// **An install that left `opencode-ai` where it was would change
    /// nothing.** Both packages ship a program called `opencode`, and npm
    /// refuses to overwrite one it did not install: measured against npm 11.19
    /// and `@opencode/cli` 2.4.2, the install exits non-zero with `EEXIST` and
    /// lands nothing at all. So the removal is in front of it, joined with
    /// `&&` — a removal that really failed leaves the old program where it is,
    /// and the install behind it would fail for exactly that.
    ///
    /// **One removal line for every ticked npm row**, the way the install is
    /// one line for all of them: a press is one dialog, and `npm uninstall -g`
    /// takes a list.
    #[test]
    fn a_ticked_opencode_row_removes_the_1x_package_before_installing_the_2x_one() {
        assert_eq!(
            line(&plan(&machine(Distro::Ubuntu), &[Row::OPENCODE])),
            "apt-get update; apt-get install -y nodejs npm && \
             npm uninstall -g opencode-ai && npm install -g @opencode/cli",
        );

        // And beside Codex, which replaces nothing: one removal naming the one
        // package that has a predecessor, and one install naming both.
        assert_eq!(
            line(&plan(
                &machine(Distro::Arch),
                &[Row::CODEX, Row::OPENCODE],
            )),
            "pacman -S --noconfirm nodejs npm && npm uninstall -g opencode-ai && \
             npm install -g @openai/codex @opencode/cli",
        );
    }

    /// And the GitHub CLI is the one name they disagree about.
    #[test]
    fn the_github_cli_is_named_as_the_archive_names_it() {
        let ticked = &[Row::Gh];

        assert_eq!(
            line(&plan(&machine(Distro::Ubuntu), ticked)),
            "apt-get update; apt-get install -y gh",
        );

        assert_eq!(
            line(&plan(&machine(Distro::Arch), ticked)),
            "pacman -S --noconfirm github-cli",
        );
    }

    /// Node stays out of the batch where the machine already has `npm`.
    ///
    /// Unix only, for [`stated`]'s reason: what says this machine has one is a
    /// stub on a `PATH` written the Unix way, and a Windows host has no
    /// directory that can be named on one. The other direction — a machine with
    /// no `npm` and an npm harness ticked, which is where node goes *in* — is
    /// [`one_command_per_distribution_names_every_ticked_package`], stated with
    /// nothing on its `PATH` and asked about on every runner.
    #[cfg(unix)]
    #[test]
    fn node_is_installed_only_where_the_machine_has_no_npm() {
        let dir = tempfile::tempdir().unwrap();
        crate::stand_ins::program(&dir.path().join(NPM), "#!/bin/sh\nexit 0\n");

        assert_eq!(
            line(&plan(&stated(Distro::Ubuntu, dir.path()), TICKED)),
            "apt-get update; apt-get install -y bubblewrap git && \
             npm install -g @openai/codex",
        );
    }

    /// And nothing about node where no npm harness was ticked, whatever the
    /// machine has: what it is there for is the line beside it.
    #[test]
    fn node_stays_out_where_no_npm_harness_was_ticked() {
        assert_eq!(
            line(&plan(&machine(Distro::Ubuntu), &[Row::Git])),
            "apt-get update; apt-get install -y git",
        );
    }

    /// A distribution with no command of its own asks for nothing and fails
    /// every ticked row.
    #[test]
    fn a_distribution_with_no_command_raises_nothing() {
        for distro in [Distro::NixOs, Distro::OtherLinux] {
            let plan = plan(&machine(distro), TICKED);

            assert!(plan.units.is_empty(), "{distro:?}: {plan:?}");
            assert_eq!(beyond(&plan), TICKED);
        }

        assert!(
            plan(&machine(Distro::NixOs), TICKED).beyond[0]
                .1
                .contains("configuration"),
            "NixOS says what it installs from",
        );
    }

    /// A plugin's harness is placed after the built-ins and before `gh`, in
    /// the order the wizard draws it, and one this server has no harness for
    /// is the hint screen's rather than a command anybody guessed at.
    #[test]
    fn a_plugins_harness_is_worked_after_the_built_ins_and_needs_its_own_command() {
        let stub = Row::Harness(crate::store::AgentType::read(
            "0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a",
        ));

        assert_eq!(
            ordered(&[Row::Gh, stub, Row::CLAUDE, Row::Sandbox, stub]),
            [Row::Sandbox, Row::CLAUDE, stub, Row::Gh],
        );

        let plan = plan(&machine(Distro::Ubuntu), &[Row::Git, stub]);

        assert_eq!(beyond(&plan), [stub]);
        assert!(
            plan.units.iter().all(|unit| !unit.covers.contains(&stub)),
            "nothing is run for it: {plan:?}",
        );
    }

    /// The two rows that are not a package are a unit each, after the elevated
    /// batch and run as the user, landing where the vendor's own installer puts
    /// what it installs.
    #[test]
    fn the_vendor_installers_are_their_own_units_after_the_batch() {
        let plan = plan(
            &machine(Distro::Ubuntu),
            &[Row::Git, Row::CLAUDE, Row::GROK],
        );

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [batch, claude, grok] = plan.units.as_slice() else {
            panic!("the batch and one unit per vendor: {plan:?}");
        };

        assert_eq!(batch.line, "apt-get update; apt-get install -y git");
        assert_eq!(batch.how, How::Raised);
        assert_eq!(batch.lands, None);

        assert_eq!(
            claude.line,
            "curl -fsSL https://claude.ai/install.sh | bash"
        );
        assert_eq!(claude.how, How::AsTheUser);
        assert_eq!(claude.doing, "Running Anthropic's installer…");
        assert_eq!(claude.covers, [Row::CLAUDE]);
        assert_eq!(claude.lands, Some(PathBuf::from(HOME).join(".local/bin")));

        assert_eq!(grok.line, "curl -fsSL https://x.ai/cli/install.sh | bash");
        assert_eq!(grok.how, How::AsTheUser);
        assert_eq!(grok.doing, "Running xAI's installer…");
        assert_eq!(grok.lands, Some(PathBuf::from(HOME).join(".grok/bin")));
    }

    /// And the Antigravity CLI is Google's own installer, the same unit: run as
    /// the user after the batch, landing in the home's `.local/bin`, which is
    /// where its script puts `agy` and nowhere else.
    #[test]
    fn the_antigravity_cli_is_googles_installer_landing_in_local_bin() {
        let plan = plan(&machine(Distro::Fedora), &[Row::Git, Row::AGY]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [batch, agy] = plan.units.as_slice() else {
            panic!("the batch and Google's installer: {plan:?}");
        };

        assert_eq!(batch.line, "dnf install -y git");

        assert_eq!(
            agy.line,
            "curl -fsSL https://antigravity.google/cli/install.sh | bash"
        );
        assert_eq!(agy.how, How::AsTheUser);
        assert_eq!(agy.doing, "Running Google's installer…");
        assert_eq!(agy.covers, [Row::AGY]);
        assert_eq!(agy.lands, Some(PathBuf::from(HOME).join(".local/bin")));
        assert_eq!(agy.chain, None);
    }

    /// And on a machine that names no home there is nowhere for either of them
    /// to land, so both are the hint screen's, the packages going ahead without
    /// them.
    #[test]
    fn a_machine_with_no_home_installs_neither_of_them() {
        let plan = plan(
            &under(Distro::Ubuntu, &PathBuf::new(), None),
            &[Row::Git, Row::CLAUDE, Row::GROK],
        );

        assert_eq!(line(&plan), "apt-get update; apt-get install -y git");
        assert_eq!(beyond(&plan), [Row::CLAUDE, Row::GROK]);
        assert!(
            plan.beyond[0].1.contains("Claude Code") && plan.beyond[0].1.contains("home"),
            "the row is named in its own words: {:?}",
            plan.beyond[0].1,
        );
    }

    /// A Mac with Homebrew is one `brew` line per packaged row, every one of
    /// them run as the user and nothing raised at all — with the two vendors'
    /// own installers beside them, the way they are on a Linux.
    ///
    /// The sandbox row is neither a unit nor a sentence: `sandbox-exec` is on
    /// every Mac, so a press that named it has nothing to do about it.
    ///
    /// Unix only, for [`stated`]'s reason: what says this machine has `brew` is
    /// a stub on a `PATH` written the Unix way, and a Windows host has no
    /// directory that can be named on one. The Mac that has *no* `brew` is
    /// [`a_mac_without_homebrew_installs_it_before_anything_else`], stated with
    /// nothing on its `PATH` and asked about on every runner.
    #[cfg(unix)]
    #[test]
    fn a_mac_with_homebrew_installs_every_packaged_row_with_it() {
        let dir = tempfile::tempdir().unwrap();
        crate::stand_ins::program(&dir.path().join(BREW), "#!/bin/sh\nexit 0\n");

        let plan = plan(
            &stated(Distro::MacOs, dir.path()),
            &[Row::Sandbox, Row::Git, Row::CLAUDE, Row::GROK],
        );

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [git, claude, grok] = plan.units.as_slice() else {
            panic!("one unit per ticked row, and none for the sandbox: {plan:?}");
        };

        assert_eq!(git.line, "brew install git");
        assert_eq!(git.how, How::AsTheUser);
        assert_eq!(git.covers, [Row::Git]);
        assert_eq!(git.lands, None, "Homebrew's prefix is on the Apple floor");

        // Anthropic's own installer rather than Homebrew's cask, which is the
        // install that stays current — and what it lands is written down, the
        // home's `.local/bin` being where it puts `claude` here as everywhere
        // else.
        assert_eq!(
            claude.line,
            "curl -fsSL https://claude.ai/install.sh | bash"
        );
        assert_eq!(claude.how, How::AsTheUser);
        assert_eq!(claude.doing, "Running Anthropic's installer…");
        assert_eq!(claude.lands, Some(PathBuf::from(HOME).join(".local/bin")));
        assert_eq!(
            claude.chain, None,
            "Anthropic's installer wants no Homebrew"
        );

        // And xAI's beside it, under this user's home the way it is everywhere
        // else.
        assert_eq!(grok.line, "curl -fsSL https://x.ai/cli/install.sh | bash");
        assert_eq!(grok.lands, Some(PathBuf::from(HOME).join(".grok/bin")));
        assert_eq!(grok.chain, None, "xAI's installer wants no Homebrew");
    }

    /// And Google's installer for the Antigravity CLI on both Macs, the same
    /// unit as on a Linux: Homebrew carries no agy, so neither Mac wants a
    /// `brew` for it, and `.local/bin` is on the Mac floor.
    #[test]
    fn both_macs_install_the_antigravity_cli_with_googles_own() {
        for distro in [Distro::MacOs, Distro::MacOsIntel] {
            let plan = plan(&machine(distro), &[Row::AGY]);

            assert!(plan.beyond.is_empty(), "{distro:?}: {plan:?}");

            let [agy] = plan.units.as_slice() else {
                panic!("{distro:?}: Google's installer and no Homebrew: {plan:?}");
            };

            assert_eq!(
                agy.line,
                "curl -fsSL https://antigravity.google/cli/install.sh | bash"
            );
            assert_eq!(agy.how, How::AsTheUser, "{distro:?}");
            assert_eq!(agy.lands, Some(PathBuf::from(HOME).join(".local/bin")));
            assert_eq!(agy.chain, None, "{distro:?}");
        }
    }

    /// And a Mac with no `brew` and Claude alone ticked installs no Homebrew:
    /// the prefix and the installer are raised in front of a `brew` line, and
    /// there is none.
    ///
    /// **Which is the press this task is for.** Claude Code was the Mac's one
    /// cask that mattered, so ticking it by itself used to be a run that made
    /// Homebrew's prefix behind the password dialog and installed Homebrew
    /// before it could install anything — on an Intel Mac, the `chmod
    /// /usr/local` that fails outright. Now it is one unit of one command, run
    /// as the user and raising nothing.
    #[test]
    fn a_mac_with_claude_alone_ticked_installs_no_homebrew() {
        let plan = plan(&machine(Distro::MacOs), &[Row::CLAUDE]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [claude] = plan.units.as_slice() else {
            panic!("the one row, and one unit for it: {plan:?}");
        };

        assert_eq!(
            claude.line,
            "curl -fsSL https://claude.ai/install.sh | bash"
        );
        assert_eq!(claude.how, How::AsTheUser);
        assert_eq!(claude.covers, [Row::CLAUDE]);
        assert_eq!(
            claude.lands,
            Some(PathBuf::from(HOME).join(".local/bin")),
            "which is what goes on `session_path`, so the row ticks off the next probe",
        );
        assert_eq!(claude.chain, None);
    }

    /// And a Mac without it makes Homebrew's prefix and installs Homebrew
    /// first: one raised unit and one as the user, in front of every `brew`
    /// line and in the same chain as them.
    #[test]
    fn a_mac_without_homebrew_installs_it_before_anything_else() {
        let plan = plan(&machine(Distro::MacOs), &[Row::Git, Row::GROK, Row::Gh]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [prefix, installing, git, grok, gh] = plan.units.as_slice() else {
            panic!("the prefix, Homebrew, and a unit per ticked row: {plan:?}");
        };

        // The one thing a Mac ever raises, and it is a directory made and
        // handed over rather than an install.
        assert_eq!(prefix.how, How::Raised);
        assert!(prefix.covers.is_empty(), "a prefix is nobody's row");
        assert_eq!(
            prefix.line,
            "mkdir -p /opt/homebrew && chmod ug=rwx /opt/homebrew && \
             chgrp admin /opt/homebrew && chown 'ada' /opt/homebrew",
            "Apple silicon's prefix, which is the only Mac this arm is reached \
             for, made and handed to the user",
        );

        // And the machine is never asked which slice it is: `uname -m` answers
        // for the process rather than for the Mac, so under Rosetta it named
        // the one prefix whose `chmod` fails — see [`PREFIX`].
        assert!(
            !prefix.line.contains("uname") && !prefix.line.contains("/usr/local"),
            "nothing here asks the process what it is, and nothing names Intel's \
             prefix: {}",
            prefix.line,
        );

        assert_eq!(
            installing.how,
            How::AsTheUser,
            "Homebrew refuses to be root"
        );
        assert_eq!(installing.line, HOMEBREW);
        assert!(installing.covers.is_empty());

        assert_eq!(git.line, "brew install git");
        assert_eq!(gh.line, "brew install gh");

        for unit in [prefix, installing, git, gh] {
            assert_eq!(
                unit.chain,
                Some(Chain::Homebrew),
                "every one of them stands on the prefix: {unit:?}",
            );
        }

        assert_eq!(grok.chain, None, "and xAI's installer does not");
    }

    /// A refused prefix fails every row Homebrew would have installed, in the
    /// words the dialog was refused in, and nothing behind it is run.
    #[test]
    fn a_refused_prefix_fails_every_brew_row_and_runs_no_installer() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("the-installer-ran");

        // The one program Homebrew's own line reaches for, as a stub that
        // leaves a mark: what is being asked is whether it is ever run.
        crate::stand_ins::program(
            &dir.path().join("bash"),
            &format!("#!/bin/sh\n: > '{}'\n", ran.display()),
        );

        let plan = plan(&machine(Distro::MacOs), &[Row::Git, Row::Gh]);
        let run = Arc::new(Run::of(&plan, "a-mac"));

        work(
            &run,
            &plan,
            &Refusing,
            &nowhere(),
            &AsTheUser {
                home: None,
                path: OsString::from(dir.path().as_os_str()),
            },
            None,
        );

        let (view, rows) = run.reading();

        assert_eq!(view.phase, RunPhase::Done);
        assert_eq!(view.status, "2 of 2 couldn't be installed.");

        for (dependency, state) in rows {
            assert_eq!(
                state,
                InstallState::Failed {
                    why: DISMISSED.to_owned(),
                },
                "{dependency:?} stands on the prefix that was refused",
            );
        }

        assert!(
            !ran.exists(),
            "a prefix nobody made is a Homebrew nobody installs",
        );
    }

    /// And a Mac whose environment names nobody has nobody to hand a prefix to,
    /// so every `brew` row is the hint screen's and nothing is raised.
    #[test]
    fn a_mac_that_names_nobody_installs_nothing_with_brew() {
        let plan = plan(
            &named(
                Distro::MacOs,
                &PathBuf::new(),
                Some(PathBuf::from(HOME)),
                None,
            ),
            &[Row::Git, Row::GROK, Row::Gh],
        );

        assert_eq!(
            line(&plan),
            "curl -fsSL https://x.ai/cli/install.sh | bash",
            "the one row that is not Homebrew's goes ahead",
        );

        assert_eq!(beyond(&plan), [Row::Git, Row::Gh]);
        assert!(
            plan.beyond[0].1.contains("Homebrew"),
            "the row says what could not be done: {:?}",
            plan.beyond[0].1,
        );
    }

    /// An Intel Mac runs the vendors' own installers and raises nothing: no
    /// `brew` line, no prefix, and no dialog on anybody's screen.
    ///
    /// **Which is the press that failed.** Ticking these four on this machine
    /// used to be a run that made Homebrew's prefix first — `chmod /usr/local`,
    /// which no Mac since Catalina allows — and then installed a Homebrew whose
    /// installer refuses the machine anyway. Now every one of them lands under
    /// this user's own home.
    ///
    /// OpenCode is not among them any more: it comes off npm here as it does
    /// everywhere else, which is
    /// [`an_intel_mac_installs_opencode_off_npm_as_the_user`].
    #[test]
    fn an_intel_mac_installs_with_the_vendors_own_and_raises_nothing() {
        let plan = plan(
            &machine(Distro::MacOsIntel),
            &[Row::Sandbox, Row::CLAUDE, Row::GROK, Row::Gh],
        );

        let [claude, grok, gh] = plan.units.as_slice() else {
            panic!("one unit per row that installs, and no other: {plan:?}");
        };

        assert_eq!(
            claude.line,
            "curl -fsSL https://claude.ai/install.sh | bash"
        );
        assert_eq!(claude.how, How::AsTheUser);
        assert_eq!(claude.covers, [Row::CLAUDE]);
        assert_eq!(claude.lands, Some(PathBuf::from(HOME).join(".local/bin")));

        // And xAI's, which is the same unit here as on every other machine.
        assert_eq!(grok.line, "curl -fsSL https://x.ai/cli/install.sh | bash");
        assert_eq!(grok.how, How::AsTheUser);
        assert_eq!(grok.lands, Some(PathBuf::from(HOME).join(".grok/bin")));

        for unit in plan.units.as_slice() {
            assert_eq!(
                unit.how,
                How::AsTheUser,
                "nothing on this machine is raised: {unit:?}",
            );
            assert_eq!(
                unit.chain, None,
                "and nothing stands on a Homebrew: {unit:?}"
            );
        }

        // And GitHub's own release, which is the row that is neither a package
        // nor a vendor's script: a zip a release carries, unpacked into the
        // same directory Anthropic's installer writes into.
        assert_eq!(gh.covers, [Row::Gh]);
        assert_eq!(gh.doing, "Unpacking GitHub's release of gh…");
        assert_eq!(gh.lands, Some(PathBuf::from(HOME).join(LOCAL_BIN)));
        assert!(
            gh.line
                .contains("https://github.com/cli/cli/releases/latest"),
            "which is where the version is read from: {}",
            gh.line,
        );

        // And it is read there rather than written down here: a pinned version
        // goes stale with every gh release, and the human pressing Next wants
        // today's. `amd64` is the only number in the line, and it is the
        // architecture rather than a version.
        assert!(
            !gh.line
                .replace("amd64", "")
                .chars()
                .any(|character| character.is_ascii_digit()),
            "no gh version is written into the line: {}",
            gh.line,
        );

        // The sandbox row is neither a unit nor a sentence, `sandbox-exec`
        // being Apple's own on this Mac as on the other.
        assert_eq!(beyond(&plan), []);
    }

    /// And git, which an Intel Mac has nothing to run for, goes to the hint
    /// screen with the sentence naming what it wants.
    #[test]
    fn an_intel_mac_sends_the_rows_it_cannot_install_to_the_hint_screen() {
        let plan = plan(&machine(Distro::MacOsIntel), &[Row::Git]);

        assert!(plan.units.is_empty(), "nothing to run for it: {plan:?}");
        assert_eq!(beyond(&plan), [Row::Git]);

        let [(_, said)] = plan.beyond.as_slice() else {
            panic!("one row: {plan:?}");
        };
        assert!(said.contains("xcode-select --install"), "{said}");
        assert!(
            !said.contains("brew") && !said.contains("Homebrew"),
            "nothing on this machine is Homebrew's: {said}",
        );
    }

    /// And a plugin's harness whose manifest names a Homebrew package goes
    /// there too, saying where its binary goes instead.
    ///
    /// Codex's is one only as a Mac reads its manifest — every other
    /// platform reads its npm package — so the plan is a Mac's to prove,
    /// and the sentence everybody's.
    #[test]
    fn an_intel_mac_sends_a_plugins_homebrew_package_to_the_hint_screen() {
        let said = on_an_intel_mac_by_hand("Codex");
        assert!(said.starts_with("Codex "), "{said}");
        assert!(said.contains("~/.local/bin"), "{said}");

        if Platform::HERE == Platform::MacOs {
            let plan = plan(&machine(Distro::MacOsIntel), &[Row::CODEX]);

            assert!(plan.units.is_empty(), "nothing to run for it: {plan:?}");
            assert_eq!(plan.beyond, [(Row::CODEX, said)]);
        }
    }

    /// OpenCode on an Intel Mac is npm's, run as the user, with the 1.x
    /// package taken off in front of it.
    ///
    /// **The one row of this arm that is a package rather than a script.** The
    /// vendor script this replaces installs the 1.x line and refuses 2.x
    /// outright, and `@opencode/cli` names a `-darwin-x64` native package of
    /// its own — so the row became the same `npm install -g` every other
    /// platform runs. Nothing is raised, this arm raising nothing at all, and
    /// nothing is written to `session_path`: a global install under the node a
    /// Mac without Homebrew has is `/usr/local/bin`, which is on the Mac floor
    /// already.
    ///
    /// Unix only, for [`stated`]'s reason: what says this machine has an `npm`
    /// is a stub on a `PATH` written the Unix way.
    #[cfg(unix)]
    #[test]
    fn an_intel_mac_installs_opencode_off_npm_as_the_user() {
        let dir = tempfile::tempdir().unwrap();
        crate::stand_ins::program(&dir.path().join(NPM), "#!/bin/sh\nexit 0\n");

        let plan = plan(
            &stated(Distro::MacOsIntel, dir.path()),
            &[Row::OPENCODE],
        );

        let [opencode] = plan.units.as_slice() else {
            panic!("the one row, and one unit for it: {plan:?}");
        };

        assert_eq!(
            opencode.line,
            "npm uninstall -g opencode-ai && npm install -g @opencode/cli",
        );
        assert_eq!(opencode.covers, [Row::OPENCODE]);
        assert_eq!(opencode.doing, "Installing @opencode/cli…");
        assert_eq!(
            opencode.how,
            How::AsTheUser,
            "nothing on this machine is raised",
        );
        assert_eq!(opencode.chain, None, "and nothing stands on a Homebrew");
        assert_eq!(
            opencode.lands, None,
            "a -g install is on the Mac floor already",
        );
        assert_eq!(beyond(&plan), []);
    }

    /// And an Intel Mac with no `npm` sends the row to the hint screen, naming
    /// the one thing this arm cannot install for itself.
    ///
    /// node is a package manager's or a version manager's, and Homebrew — which
    /// carries it on the other Mac — has dropped this one. So the sentence says
    /// where to get node rather than leaving the row saying *absent* over a
    /// program the human cannot yet install.
    #[test]
    fn an_intel_mac_with_no_npm_sends_the_opencode_row_to_the_hint_screen() {
        let plan = plan(&machine(Distro::MacOsIntel), &[Row::OPENCODE]);

        assert!(plan.units.is_empty(), "nothing to run: {plan:?}");
        assert_eq!(beyond(&plan), [Row::OPENCODE]);

        let why = &plan.beyond[0].1;

        assert!(why.contains("npm") && why.contains("nodejs.org"), "{why}");
    }

    /// And an Intel Mac whose environment names no home has nowhere for the
    /// installs that land under one, so each of them is the hint screen's —
    /// GitHub's release with them, it being a copy into that same home.
    ///
    /// OpenCode is not among them any more: an `npm install -g` lands on the
    /// floor rather than under the home, so what that row wants is an `npm`
    /// and not a home.
    #[test]
    fn an_intel_mac_with_no_home_installs_nothing() {
        let plan = plan(
            &under(Distro::MacOsIntel, &PathBuf::new(), None),
            &[Row::CLAUDE, Row::Gh],
        );

        assert!(plan.units.is_empty(), "{plan:?}");
        assert_eq!(beyond(&plan), [Row::CLAUDE, Row::Gh]);
        assert!(
            plan.beyond[0].1.contains("Claude Code") && plan.beyond[0].1.contains("home"),
            "the row is named in its own words: {:?}",
            plan.beyond[0].1,
        );
        assert!(
            plan.beyond[1].1.contains("GitHub CLI") && plan.beyond[1].1.contains("home"),
            "and so is this one: {:?}",
            plan.beyond[1].1,
        );
    }

    /// And the Apple-silicon Mac is untouched by any of it: a `brew` there
    /// still installs what Homebrew carries, OpenCode included.
    ///
    /// **Which is the one arm the port to opencode 2 left alone.** Homebrew's
    /// stable formula is already 2.x, and `brew install` upgrades a formula
    /// that is installed and outdated, so this line is the upgrade path on this
    /// Mac without naming a second command — see [`on_a_mac`].
    #[test]
    fn the_apple_silicon_mac_still_installs_opencode_with_homebrew() {
        let plan = plan(&machine(Distro::MacOs), &[Row::OPENCODE]);

        let [prefix, installing, opencode] = plan.units.as_slice() else {
            panic!("the prefix, Homebrew, and the row: {plan:?}");
        };

        assert_eq!(prefix.how, How::Raised);
        assert_eq!(installing.line, HOMEBREW);
        assert_eq!(opencode.line, "brew install opencode");
    }

    /// A Windows machine raises a unit per ticked row, with the node winget
    /// carries in front of the npm ones where it has no `npm`.
    ///
    /// Which is this task's own criterion: git and Codex ticked is `winget` for
    /// git, `winget` for node, and the `npm install -g` — every one of them
    /// behind the dialog.
    #[test]
    fn a_windows_machine_raises_a_unit_for_every_ticked_row() {
        let plan = plan(&windows_machine(&PathBuf::new()), &[Row::Git, Row::CODEX]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [node, git, codex] = plan.units.as_slice() else {
            panic!("node, and a unit per ticked row: {plan:?}");
        };

        assert_eq!(
            node.line,
            format!("winget install --id OpenJS.NodeJS {UNATTENDED}")
        );
        assert!(node.covers.is_empty(), "node is nobody's row");

        assert_eq!(
            git.line,
            format!("winget install --id Git.Git {UNATTENDED}")
        );
        assert_eq!(git.covers, [Row::Git]);
        assert_eq!(git.lands, None, "winget installs onto the machine's floor");
        assert_eq!(git.chain, None, "git wants no node");

        assert_eq!(codex.line, "npm install -g @openai/codex");
        assert_eq!(codex.covers, [Row::CODEX]);

        for unit in [node, git, codex] {
            assert_eq!(
                unit.how,
                How::Raised,
                "every Windows install goes through the runas arm: {unit:?}",
            );
        }

        // And the two that stand together: a node nobody allowed fails the
        // `npm` line in its own words rather than leaving it to fail for want
        // of a program.
        assert_eq!(node.chain, Some(Chain::Node));
        assert_eq!(codex.chain, Some(Chain::Node));
    }

    /// A stated Windows machine whose box probes `probed`.
    fn annexed(probed: Probed) -> Machine {
        windows_machine(&PathBuf::new()).annexing(Some(Arc::new(crate::annex::Probing(probed))))
    }

    /// A ticked WSL row on a machine with no WSL is the box's own two
    /// commands, each raised, in order and after every other row, standing
    /// together — and the row is the second's.
    #[test]
    fn a_ticked_wsl_row_with_no_wsl_raises_turning_it_on_and_the_update() {
        let machine = annexed(Probed::NoWsl);
        let plan = plan(&machine, &[Row::Wsl, Row::Git]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [git, on, update] = plan.units.as_slice() else {
            panic!("git, and the two that turn WSL on: {plan:?}");
        };

        assert_eq!(git.covers, [Row::Git]);

        let steps = machine.annex().unwrap().turning_on();
        assert_eq!(
            [on.line.as_str(), update.line.as_str()],
            [steps[0].line, steps[1].line],
        );

        assert!(on.covers.is_empty(), "one row is one step of the bar");
        assert_eq!(update.covers, [Row::Wsl]);

        for unit in [on, update] {
            assert_eq!(unit.how, How::Raised, "{unit:?}");
            assert_eq!(unit.chain, Some(Chain::Wsl), "{unit:?}");
        }
    }

    /// And the backend's two are `wsl --install --no-distribution` and then
    /// `wsl --update`.
    #[test]
    fn turning_wsl_on_is_the_install_and_then_the_update() {
        let lines: Vec<&str> = annexed(Probed::NoWsl)
            .annex()
            .unwrap()
            .turning_on()
            .iter()
            .map(|step| step.line)
            .collect();

        assert_eq!(
            lines,
            ["wsl.exe --install --no-distribution", "wsl.exe --update"]
        );
    }

    /// A restart owed is nothing for this run to do: it is the human's, and the
    /// hint screen says so.
    #[test]
    fn a_ticked_wsl_row_owing_a_restart_raises_nothing() {
        let plan = plan(&annexed(Probed::NeedsRestart), &[Row::Wsl]);

        assert!(plan.units.is_empty(), "{plan:?}");
        assert!(plan.beyond.is_empty(), "{plan:?}");
    }

    /// WSL answering with no Annex is the Annex made, after every other row:
    /// downloaded, imported, the firewall opened, written, rebuilt, and booted
    /// and linked, in that order and standing together. The firewall alone is
    /// raised, and the row is the link's.
    #[test]
    fn a_ticked_wsl_row_with_no_annex_makes_one() {
        let plan = plan(&annexed(Probed::NoDistro), &[Row::Wsl, Row::Git]);

        assert!(plan.beyond.is_empty(), "{plan:?}");

        let [git, making @ ..] = plan.units.as_slice() else {
            panic!("git, and the Annex made: {plan:?}");
        };

        assert_eq!(git.covers, [Row::Git]);

        let steps: Vec<(Option<Making>, How, &[Row])> = making
            .iter()
            .map(|unit| (unit.making, unit.how, unit.covers.as_slice()))
            .collect();

        assert_eq!(
            steps,
            [
                (Some(Making::Download), How::AsTheUser, &[][..]),
                (Some(Making::Import), How::AsTheUser, &[][..]),
                (Some(Making::Firewall), How::Raised, &[][..]),
                (Some(Making::Write), How::AsTheUser, &[][..]),
                (Some(Making::Rebuild), How::AsTheUser, &[][..]),
                (Some(Making::Link), How::AsTheUser, &[Row::Wsl][..]),
            ]
        );

        for unit in making {
            assert_eq!(unit.chain, Some(Chain::Wsl), "{unit:?}");
        }
    }

    /// The image a suite's box downloads, and the Keeper it is made for.
    const IMAGE: &[u8] = b"a NixOS-WSL image, near enough";

    /// A box over task 01's stub `wsl.exe` and stub PowerShell, its image
    /// served from this suite's own server.
    struct Stubbed {
        wsl: crate::annex::wsl::tests::Stub,
        powershell: crate::annex::wsl::tests::Stub,
        annex: Arc<crate::annex::wsl::Wsl>,
        _serving: crate::annex::image::serving::Serving,
    }

    impl Stubbed {
        /// Serving `image` as the release's, whose checksum is [`IMAGE`]'s.
        fn serving(image: &[u8]) -> Stubbed {
            use crate::annex::image::serving::{Serving, summed};

            let wsl = crate::annex::wsl::tests::Stub::new();
            let powershell = crate::annex::wsl::tests::Stub::new();

            let serving = Serving::of(&[
                (&format!("{}/nixos.wsl", flake::NIXOS_WSL), image.to_vec()),
                (
                    &format!("{}/nixos.wsl.sha256", flake::NIXOS_WSL),
                    summed(IMAGE, "nixos.wsl"),
                ),
            ]);

            let annex = Arc::new(
                crate::annex::wsl::Wsl::at(&wsl.program, &powershell.program)
                    .on(wsl.dir.path().join("disk"))
                    .downloading_from(serving.base.clone()),
            );

            Stubbed {
                wsl,
                powershell,
                annex,
                _serving: serving,
            }
        }

        /// A ticked WSL row with no Annex worked through to its end over the
        /// box, raising through `escalation`, and linked by a Keeper whose
        /// link comes up: the run, and the row.
        fn made(&self, escalation: &dyn Elevate) -> (RunView, InstallState) {
            self.made_by(escalation, Some(Linking::by(|| Ok(true))))
        }

        /// The same, linked by `linking`.
        fn made_by(
            &self,
            escalation: &dyn Elevate,
            linking: Option<Linking>,
        ) -> (RunView, InstallState) {
            let plan = plan(&annexed(Probed::NoDistro), &[Row::Wsl]);
            let run = Arc::new(Run::of(&plan, "ada-pc"));

            let annexing = Annexing {
                annex: self.annex.clone(),
                keeping: Some(Keeping {
                    kept_by: crate::settings::KeptBy::of(
                        "86f1933fecb070cbee865fbb84819d14",
                        "3F:0A:9C",
                    ),
                    port: 8423,
                }),
                binary: Binary::Released,
                linking,
            };

            work(
                &run,
                &plan,
                escalation,
                &nowhere(),
                &as_nobody(),
                Some(&annexing),
            );

            let (view, rows) = run.reading();
            let [(Row::Wsl, row)] = rows.as_slice() else {
                panic!("the WSL row: {rows:?}");
            };

            (view, row.clone())
        }

        fn disk(&self) -> PathBuf {
            self.wsl.dir.path().join("disk")
        }
    }

    /// An escalation that allows everything, and writes down what it raised.
    #[derive(Debug, Default)]
    struct Allowing {
        raised: Mutex<Vec<Vec<String>>>,
    }

    impl Elevate for Allowing {
        fn raise(&self, command: &[String]) -> Raised {
            self.raised.lock().unwrap().push(command.to_vec());
            Raised::Done
        }
    }

    /// The commands a write of each of the four files is, in order.
    fn writes() -> Vec<Vec<String>> {
        use crate::annex::wsl::tests::inside;

        [
            ("644", "/etc/nixos/flake.nix"),
            ("644", "/etc/nixos/configuration.nix"),
            ("640", "/var/lib/verkstead/config.yaml"),
            ("600", "/var/lib/verkstead/secrets.yaml"),
        ]
        .iter()
        .map(|(mode, path)| inside("root", &["install", "-D", "-m", mode, "/dev/stdin", path]))
        .collect()
    }

    /// The whole of it over the stub: the image downloaded and checked, the
    /// box imported, the firewall rule raised, the four files written as root,
    /// the box rebuilt with flakes said, its Data Directory handed over, and
    /// the box said to be made — and the row lands.
    #[test]
    fn the_annex_is_made_over_the_stub_and_the_row_lands() {
        use crate::annex::wsl::tests::{NO_DISTROS, inside, strings, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(2, utf16("The operation completed successfully.\r\n"), 0)
            .answers(3, "nat\n", 0)
            .answers(8, "building the system configuration...\nactivating\n", 0);

        let allowing = Allowing::default();
        let (view, row) = stubbed.made(&allowing);

        assert_eq!(view.phase, RunPhase::Done);
        assert_eq!(row, InstallState::Idle, "{view:?}");

        let disk = stubbed.disk();
        assert_eq!(std::fs::read(disk.join("nixos.wsl")).unwrap(), IMAGE);
        assert!(disk.join("made").is_file(), "the box is said to be made");

        let mut expected = vec![
            strings(&["--list", "--verbose"]),
            strings(&[
                "--import",
                "Verkstead",
                &disk.to_string_lossy(),
                &disk.join("nixos.wsl").to_string_lossy(),
                "--version",
                "2",
            ]),
            inside("root", &["wslinfo", "--networking-mode"]),
        ];
        expected.extend(writes());

        // The box asked where it stands, which every rebuild is preceded by —
        // see `annex::pinning::stood`.
        expected.push(inside("root", &["pwd", "-P"]));
        expected.push(inside(
            "root",
            &[
                "NIX_CONFIG=experimental-features = nix-command flakes",
                "sh",
                "-c",
                crate::annex::pinning::COREUTILS_FIRST,
                "nixos-rebuild",
                "switch",
                "--flake",
                "/etc/nixos#verkstead",
            ],
        ));
        expected.push(inside(
            "root",
            &["chown", "-R", "verkstead:verkstead", "/var/lib/verkstead"],
        ));
        assert_eq!(stubbed.wsl.calls(), expected);

        // The firewall asked about, and then the rule raised.
        assert_eq!(stubbed.powershell.calls().len(), 1);

        let raised = allowing.raised.lock().unwrap();
        let [command] = raised.as_slice() else {
            panic!("the firewall rule alone is raised: {raised:?}");
        };
        let script = decoded(command.last().unwrap());
        assert!(
            script.contains("New-NetFirewallRule -Name 'Verkstead-Annex-8423'"),
            "{script}"
        );
    }

    /// Under mirrored networking there is no adapter to open, so nothing is
    /// raised at all.
    #[test]
    fn under_mirrored_networking_the_annex_is_made_with_no_dialog() {
        use crate::annex::wsl::tests::{NO_DISTROS, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(3, "mirrored\n", 0);

        let allowing = Allowing::default();
        let (_, row) = stubbed.made(&allowing);

        assert_eq!(row, InstallState::Idle);
        assert!(allowing.raised.lock().unwrap().is_empty());
        assert!(stubbed.powershell.calls().is_empty());
    }

    /// An image that does not match the release's checksum fails the row with
    /// the reason, and nothing is imported.
    #[test]
    fn an_image_that_fails_its_checksum_fails_the_row() {
        let stubbed = Stubbed::serving(b"something else entirely");

        let (view, row) = stubbed.made(&Allowing::default());

        assert_eq!(view.phase, RunPhase::Done);
        let InstallState::Failed { why } = row else {
            panic!("the row failed: {row:?}");
        };
        assert!(why.contains("didn't match its checksum"), "{why}");
        assert!(stubbed.wsl.calls().is_empty(), "nothing is imported");
    }

    /// An import WSL refuses fails the row in WSL's own words, and nothing
    /// after it runs.
    #[test]
    fn a_failed_import_fails_the_row_with_what_wsl_said() {
        use crate::annex::wsl::tests::{NO_DISTROS, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed.wsl.answers(1, utf16(NO_DISTROS), -1).answers(
            2,
            utf16("The system cannot find the file specified.\r\n"),
            -1,
        );

        let allowing = Allowing::default();
        let (_, row) = stubbed.made(&allowing);

        assert_eq!(
            row,
            InstallState::Failed {
                why: "The system cannot find the file specified.".to_owned()
            }
        );
        assert_eq!(stubbed.wsl.calls().len(), 2);
        assert!(allowing.raised.lock().unwrap().is_empty());
    }

    /// A rebuild that fails leaves its last lines as the row's reason, and the
    /// box is not said to be made.
    #[test]
    fn a_failed_rebuild_fails_the_row_with_its_last_lines() {
        use crate::annex::wsl::tests::{NO_DISTROS, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(3, "mirrored\n", 0)
            // The ninth call: the list, the import, `wslinfo`, the four
            // writes, and the box asked where it stands — see
            // `annex::pinning::stood`.
            .answers(
                9,
                "building the system configuration...\n\
                 error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1\n",
                1,
            );

        let (_, row) = stubbed.made(&Allowing::default());

        assert_eq!(
            row,
            InstallState::Failed {
                why: "building the system configuration...\n\
                      error: builder for '/nix/store/abc-verkstead.drv' failed with exit code 1"
                    .to_owned()
            }
        );
        assert!(!stubbed.disk().join("made").exists());
        assert_eq!(stubbed.wsl.calls().len(), 9, "nothing is handed over");
    }

    /// The box made is booted and linked as the run's last step, once and
    /// after it is said to be made — so the row lands on an Annex that is
    /// linked, not one that waits for the Keeper's next start.
    #[test]
    fn the_annex_made_is_booted_and_linked_before_the_row_lands() {
        use crate::annex::wsl::tests::{NO_DISTROS, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(3, "mirrored\n", 0);

        let disk = stubbed.disk();
        let linked = Arc::new(Mutex::new(Vec::new()));
        let linking = Linking::by({
            let linked = linked.clone();

            move || {
                linked.lock().unwrap().push(disk.join("made").is_file());
                Ok(true)
            }
        });

        let (_, row) = stubbed.made_by(&Allowing::default(), Some(linking));

        assert_eq!(row, InstallState::Idle);
        assert_eq!(*linked.lock().unwrap(), [true], "linked once, once made");
    }

    /// A first link that fails fails the row with the line the Annex's row on
    /// the Devices list carries, and the box stays made for the next start.
    #[test]
    fn a_link_that_fails_fails_the_row_with_its_line() {
        use crate::annex::wsl::tests::{NO_DISTROS, utf16};

        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(3, "mirrored\n", 0);

        let (_, row) = stubbed.made_by(
            &Allowing::default(),
            Some(Linking::by(|| {
                Err("The annex didn't answer: its service is failed.".to_owned())
            })),
        );

        assert_eq!(
            row,
            InstallState::Failed {
                why: "The annex didn't answer: its service is failed.".to_owned()
            }
        );
        assert!(stubbed.disk().join("made").is_file());

        // And a server with nothing to start it with says so.
        let stubbed = Stubbed::serving(IMAGE);
        stubbed
            .wsl
            .answers(1, utf16(NO_DISTROS), -1)
            .answers(3, "mirrored\n", 0);

        let (_, row) = stubbed.made_by(&Allowing::default(), None);

        assert_eq!(
            row,
            InstallState::Failed {
                why: NO_BOOT.to_owned()
            }
        );
    }

    /// Virtualization off is drawn refused, so a press carrying the row
    /// anyway raises nothing and the hint screen has the reason.
    #[test]
    fn a_ticked_wsl_row_with_virtualization_off_goes_beyond_with_the_reason() {
        let plan = plan(&annexed(Probed::VirtualizationOff), &[Row::Wsl]);

        assert!(plan.units.is_empty(), "{plan:?}");
        assert_eq!(plan.beyond, [(Row::Wsl, VIRTUALIZATION_OFF.to_owned())]);
    }

    /// And a machine with no way of having an Annex raises nothing for it,
    /// whatever its platform.
    #[test]
    fn a_ticked_wsl_row_with_no_box_goes_beyond() {
        for machine in [machine(Distro::Ubuntu), windows_machine(&PathBuf::new())] {
            let plan = plan(&machine, &[Row::Wsl]);

            assert!(plan.units.is_empty(), "{plan:?}");
            assert_eq!(beyond(&plan), [Row::Wsl]);
        }
    }

    /// A server with no way to raise a dialog sends the row to the hint
    /// screen, the way it sends every other.
    #[test]
    fn a_ticked_wsl_row_on_a_server_that_cannot_ask_goes_beyond() {
        let installer = Installer::raising(None);

        installer
            .start(&annexed(Probed::NoWsl), &nowhere(), &[Row::Wsl], None, None)
            .unwrap();

        let (run, rows) = installer.reading().expect("a press makes a run");

        assert_eq!(run.phase, RunPhase::Done);

        let [(Row::Wsl, InstallState::Failed { why })] = rows.as_slice() else {
            panic!("the WSL row, failed: {rows:?}");
        };

        assert!(why.contains("desktop app"), "{why}");
    }

    /// And node stays out where the machine has `npm`, the way it does on a
    /// Linux.
    #[test]
    fn a_windows_machine_with_npm_installs_no_node() {
        let dir = tempfile::tempdir().unwrap();
        crate::stand_ins::program(&dir.path().join("npm.CMD"), "@exit 0\n");

        let plan = plan(&windows_machine(dir.path()), &[Row::OPENCODE]);

        assert_eq!(
            line(&plan),
            "npm uninstall -g opencode-ai; npm install -g @opencode/cli",
            "and the 1.x package comes off in front of the 2.x one, joined with \
             a `;` rather than an `&&`: this dialog's shell is PowerShell",
        );
    }

    /// And the removal is opencode's alone: a row whose package replaces
    /// nothing is one `npm install -g` and no more.
    #[test]
    fn a_windows_npm_row_that_replaces_nothing_removes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        crate::stand_ins::program(&dir.path().join("npm.CMD"), "@exit 0\n");

        let plan = plan(&windows_machine(dir.path()), &[Row::CODEX]);

        assert_eq!(line(&plan), "npm install -g @openai/codex");
    }

    /// The sandbox row there is the account this Data Directory's sessions run
    /// as, and what it runs is Verkstead's own elevated verb — said with the
    /// directory outright, the account's name being a fingerprint of it.
    #[test]
    fn the_windows_sandbox_row_makes_the_session_account() {
        let plan = plan(&windows_machine(&PathBuf::new()), &[Row::Sandbox]);

        let [account] = plan.units.as_slice() else {
            panic!("the one row, and one unit for it: {plan:?}");
        };

        assert_eq!(
            account.line,
            format!(
                "& 'C:\\Program Files\\Verkstead\\verkstead.exe' session-account create \
                 --data-dir '{DATA_DIR}'"
            ),
        );
        assert_eq!(account.how, How::Raised);
        assert_eq!(account.covers, [Row::Sandbox]);
        assert_eq!(account.lands, None, "an account lands on no `PATH`");

        // And it says which account it made, which is what the named pipe is
        // re-opened granting — see [`regranted`].
        assert_eq!(
            account.regrants.as_deref(),
            Some(crate::sandbox::account::named(Path::new(DATA_DIR)).as_str()),
        );
    }

    /// And a server that cannot name the image it is running has no binary to
    /// make one with, so that row is the hint screen's and the rest goes ahead.
    #[test]
    fn a_windows_machine_that_cannot_name_itself_makes_no_account() {
        let plan = plan(
            &windows_machine(&PathBuf::new()).running(None),
            &[Row::Sandbox, Row::Git],
        );

        assert_eq!(
            line(&plan),
            format!("winget install --id Git.Git {UNATTENDED}")
        );
        assert_eq!(beyond(&plan), [Row::Sandbox]);
        assert!(
            plan.beyond[0].1.contains("which program it's running"),
            "the row says what could not be done: {:?}",
            plan.beyond[0].1,
        );
    }

    /// The two vendors' installers are the PowerShell ones there, raised with
    /// everything else and landing under the profile.
    ///
    /// **Raised is right here and wrong on a Linux**, and the difference is
    /// what the dialog does: UAC raises the same user with their administrator
    /// token, so `%USERPROFILE%` on the far side of it is still the human's.
    #[test]
    fn the_windows_vendor_installers_are_raised_and_land_under_the_profile() {
        let plan = plan(&windows_machine(&PathBuf::new()), &[Row::CLAUDE, Row::GROK]);

        let [claude, grok] = plan.units.as_slice() else {
            panic!("a unit per vendor: {plan:?}");
        };

        assert_eq!(claude.line, "irm https://claude.ai/install.ps1 | iex");
        assert_eq!(claude.how, How::Raised);
        assert_eq!(claude.doing, "Running Anthropic's installer…");
        assert_eq!(
            claude.lands,
            Some(PathBuf::from(PROFILE).join(r".local\bin")),
            "which is what goes on `session_path`, so the row ticks off the next probe",
        );

        assert_eq!(grok.line, "irm https://x.ai/cli/install.ps1 | iex");
        assert_eq!(grok.how, How::Raised);
        assert_eq!(grok.lands, Some(PathBuf::from(PROFILE).join(r".grok\bin")));
    }

    /// And Google's for the Antigravity CLI, which lands `agy.exe` in
    /// `%LOCALAPPDATA%\agy\bin`: that directory is what the row writes to
    /// `session_path`, the user's own `PATH` it adds it to being one a running
    /// server never rereads.
    #[test]
    fn the_windows_antigravity_cli_lands_in_local_app_data() {
        let plan = plan(&windows_machine(&PathBuf::new()), &[Row::AGY]);

        let [agy] = plan.units.as_slice() else {
            panic!("Google's installer: {plan:?}");
        };

        assert_eq!(
            agy.line,
            "irm https://antigravity.google/cli/install.ps1 | iex"
        );
        assert_eq!(agy.how, How::Raised);
        assert_eq!(agy.doing, "Running Google's installer…");
        assert_eq!(
            agy.lands,
            Some(PathBuf::from(PROFILE).join(r"AppData\Local\agy\bin")),
        );
    }

    /// And a Windows command crosses as one encoded word, because what raises
    /// it joins its arguments with spaces and quotes none of them.
    #[test]
    fn a_windows_command_is_one_encoded_word() {
        let raised = raising(
            Platform::Windows,
            "winget install --id Git.Git",
            Some(Path::new(r"C:\Temp\run\started")),
        );

        let [program, profile, interactive, encoded, script] = raised.as_slice() else {
            panic!("PowerShell, its switches and the script: {raised:?}");
        };

        assert_eq!(program, "powershell");
        assert_eq!(profile, "-NoProfile");
        assert_eq!(interactive, "-NonInteractive");
        assert_eq!(encoded, "-EncodedCommand");

        assert_eq!(
            decoded(script),
            "$ErrorActionPreference = 'Stop'; \
             New-Item -Force -ItemType File -Path 'C:\\Temp\\run\\started' | Out-Null; \
             winget install --id Git.Git; exit $LASTEXITCODE",
        );
    }

    /// What `-EncodedCommand` was handed, read back: base64 of UTF-16.
    fn decoded(encoded: &str) -> String {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .expect("base64, which is what that switch takes");

        let utf16: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();

        String::from_utf16(&utf16).expect("UTF-16, which is what that switch takes")
    }

    /// A press on a server with nothing to raise a dialog with installs
    /// nothing, asks nothing, and every ticked row says why.
    #[test]
    fn a_server_with_no_way_to_ask_installs_nothing() {
        let installer = Installer::raising(None);

        installer
            .start(&machine(Distro::Ubuntu), &nowhere(), TICKED, None, None)
            .unwrap();

        let (run, rows) = installer.reading().expect("a press makes a run");

        assert_eq!(run.phase, RunPhase::Done);
        assert_eq!((run.done, run.total), (3, 3));

        for (dependency, state) in rows {
            let InstallState::Failed { why } = state else {
                panic!("{dependency:?} was ticked on a server that cannot ask: {state:?}");
            };

            assert!(why.contains("desktop app"), "{why}");
        }
    }

    /// Cancel finishes the unit under way and skips the rest.
    #[test]
    fn cancelling_finishes_what_is_running_and_skips_the_rest() {
        let plan = Plan {
            units: vec![
                unit("first", Row::Sandbox),
                unit("second", Row::Git),
                unit("third", Row::Gh),
            ],
            beyond: Vec::new(),
            platform: Platform::Linux,
        };

        let run = Arc::new(Run::of(&plan, "a-machine"));

        // Pressed from inside the first unit, which is the window the button is
        // pressed in: a flag set before the run started would prove nothing
        // about a unit finishing.
        let escalation = Pressing {
            raised: Mutex::new(Vec::new()),
            cancel: run.clone(),
        };

        work(&run, &plan, &escalation, &nowhere(), &as_nobody(), None);

        assert_eq!(
            escalation.raised.lock().unwrap().len(),
            1,
            "the unit under way finishes and nothing after it starts",
        );

        let (view, rows) = run.reading();

        assert_eq!(view.phase, RunPhase::Done);
        assert_eq!((view.done, view.total), (3, 3));
        assert!(!view.cancelling, "a run that is over is cancelling nothing");

        assert_eq!(
            rows,
            [
                // It ran, so what it reads is the probe's business again.
                (Row::Sandbox, InstallState::Idle),
                (
                    Row::Git,
                    InstallState::Failed {
                        why: CANCELLED.to_owned(),
                    },
                ),
                (
                    Row::Gh,
                    InstallState::Failed {
                        why: CANCELLED.to_owned(),
                    },
                ),
            ],
        );
    }

    /// A refused dialog lands on every row of that unit, in the words the
    /// asking was refused in.
    #[test]
    fn a_refusal_lands_on_every_row_of_the_unit_that_was_refused() {
        let plan = plan(&machine(Distro::Ubuntu), TICKED);
        let run = Arc::new(Run::of(&plan, "a-machine"));

        work(&run, &plan, &Refusing, &nowhere(), &as_nobody(), None);

        let (view, rows) = run.reading();

        assert_eq!(view.phase, RunPhase::Done);
        assert_eq!(view.status, "3 of 3 couldn't be installed.");

        for (dependency, state) in rows {
            assert_eq!(
                state,
                InstallState::Failed {
                    why: DISMISSED.to_owned(),
                },
                "{dependency:?}",
            );
        }
    }

    /// The command a dialog is put in front of touches the marker before it
    /// does anything else, so that the status line can move on without waiting
    /// for the whole install.
    #[test]
    fn the_command_says_it_has_started_before_it_starts() {
        let raised = raising(
            Platform::Linux,
            "apt-get install -y git",
            Some(Path::new("/tmp/run/started")),
        );

        assert_eq!(
            raised,
            [
                SHELL,
                "-c",
                ": > '/tmp/run/started' && apt-get install -y git",
            ],
        );
    }

    /// One raised unit installing one row.
    fn unit(line: &str, covers: Row) -> Unit {
        Unit {
            line: line.to_owned(),
            covers: vec![covers],
            doing: format!("Installing {line}"),
            how: How::Raised,
            lands: None,
            chain: None,
            regrants: None,
            making: None,
        }
    }

    /// What a dismissed password dialog said.
    const DISMISSED: &str = "Error: (-128) User canceled.";

    /// An asking that records what it was handed, presses Cancel while it is
    /// holding the run, and says it worked.
    #[derive(Debug)]
    struct Pressing {
        raised: Mutex<Vec<Vec<String>>>,
        cancel: Arc<Run>,
    }

    impl Elevate for Pressing {
        fn raise(&self, command: &[String]) -> Raised {
            self.raised.lock().unwrap().push(command.to_vec());
            self.cancel.cancelled.store(true, Ordering::SeqCst);

            Raised::Done
        }
    }

    /// And one the human dismissed.
    #[derive(Debug)]
    struct Refusing;

    impl Elevate for Refusing {
        fn raise(&self, _: &[String]) -> Raised {
            Raised::Refused {
                why: DISMISSED.to_owned(),
            }
        }
    }
}

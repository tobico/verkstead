//! The sandbox a session runs in: a surface built around one Conversation's
//! worktree, and nothing else.
//!
//! **What is inside is one description, and the mechanism under it is the
//! platform's.** [`Sandbox::surface`] says what a session may reach, once; a
//! renderer turns that into bubblewrap's flags on Linux — see [`bwrap`] — or
//! into a deny-by-default policy on a Mac — see [`seatbelt`]. No rendering is
//! the description, no two of them are the same boundary, and nothing above
//! this module learns which one it got (ADR-0012).
//!
//! **And on Windows into an identity, which is that platform's whole boundary**
//! — see [`account`] for the local account of Verkstead's own that a session
//! runs *as*, [`granting`] for the access-control entries that are the entirety
//! of what it reaches, and [`entries`] for the Conversation those entries belong
//! to. There is nothing to mount and no policy to write there: a process started
//! as that account reaches the paths the account has been granted and is refused
//! the rest of the machine, which the description above becomes one entry at a
//! time (ADR-0014, *Amended: the Sandbox is an account*). [`open`] is the
//! process half of it — the environment said, the Worktree started in, the
//! vector run — and names the account rather than standing in front of the
//! program.
//!
//! **A boundary that cannot be made refuses the session** on that platform, the
//! way a missing `bwrap` does on this one: no account, no password for it, and
//! an entry that will not be written are all answered by starting nothing, with
//! no unsandboxed session to fall back to.

//!
//! Evolved from `tobico-scripts/bin/sandbox`, which is the working reference —
//! but narrowed where it matters. That script binds the whole of `~/src`
//! read-write, so every session it starts can reach every repository on the
//! machine; here the only checkout inside is the Conversation's own. The
//! filesystem is the boundary, and a boundary with everything behind it is not
//! one.
//!
//! What is inside:
//!
//! - **read-write** — the Conversation's worktree, the Repo's common `.git`
//!   directory, and what the Profile's account is joined in as — for Claude a
//!   root of Verkstead's own at `~/.claude`, see [`root`], beside a copy of
//!   `~/.claude.json` whose changes are merged back
//! - **read-only** — `/nix` and the system paths, the bundled skills in a
//!   directory of Verkstead's own — see [`own_directory`] — the files the human
//!   attached to the Conversation beside them, and the executable serving all
//!   this, as `verkstead`
//! - **tmpfs** — `/tmp`, and everything else in HOME simply absent
//! - **by mode** — each companion repo the Conversation was configured with,
//!   its worktree and its git directory together, read-only or read-write as
//!   the human said — see [`companion_binds`]
//! - **the shared Rust build cache** — one directory of Verkstead's own,
//!   writable, plus the sccache it compiles through read-only beside the
//!   `verkstead` binary, so a crate is downloaded and compiled once for the
//!   machine rather than once per Conversation — see [`crate::build_cache`]
//!
//! That last one has a process outside every sandbox to go with it: the sccache
//! *server*, which is what actually runs `rustc`, and which Verkstead runs in a
//! sandbox of its own rather than leaving each session to start one. What the
//! sandbox composed here holds is only the client's half. See
//! [`crate::build_cache::BuildCache::compiling`].
//!
//! Credentials are on none of those lists, and neither is who a session commits
//! as. Both arrive in the environment out of the settings files the human filled
//! in — see [`crate::settings`] — GitHub auth as `GH_TOKEN`, and the whole of
//! git's configuration as `GIT_CONFIG_COUNT` and the pairs it counts. So there
//! are no gh files inside a sandbox and no `.gitconfig` either, and no question
//! of which account a session turned out to be running as.
//!
//! The network is not a boundary here: it is shared with the host, whole and
//! unfiltered. An agent has to reach GitHub, the npm registry, the model's API
//! and whatever a build downloads, and an allowlist that has to hold all of that
//! is one nobody will keep honest. What stops a session doing damage is that
//! there is nothing to damage: it can push the branch it is on and write the
//! worktree it is in. A proxy allowlist can come later, in front of this, and
//! the seam for it is that nothing here reads the network's absence.

// Built wherever the tests are rather than on its own platform alone: a
// rendering is a description going in and a process coming out, so the arm this
// machine will never run is still an arm its tests call — the same reason
// `Platform` is a value rather than a `cfg`. Not on a Windows build outside
// one: there is no namespace to unshare there, and the renderer a Windows
// session gets is the third of them below.
#[cfg(any(not(any(target_os = "macos", target_os = "windows")), test))]
mod bwrap;
// The Apple rendering is built for its tests on a Unix and nowhere else: what
// it renders is a policy about a filesystem where every path is a Unix path,
// and the tests that read one back make symlinks with a call Windows has not
// got. There is no Mac to be tested for on a Windows machine, so the arm is
// left out rather than made portable for a platform it says nothing about.
#[cfg(any(target_os = "macos", all(test, unix)))]
mod seatbelt;
// And the third, built everywhere and gated by nothing. What it renders is the
// process the description describes — the environment said, the directory
// started in, the vector run — with no wrapper in front of it, so there is
// nothing there for a `cfg` to be about. The one call it makes that one
// platform has to itself is beside it, in a module with an arm for each.
//
// Reachable from the rest of the crate rather than from here alone, for one
// thing in it: how a Windows machine resolves the name of a program is also
// what the terminals module has to ask to find the shell it opens on — see
// [`open::found`] and [`crate::terminals::shell`], its one caller outside this
// module.
mod junction;
pub(crate) mod open;
// And the half of the Windows rendering that is the boundary: what a
// description comes to as an access-control entry on each real path it names.
// Built everywhere, because what a description comes to is a fact about the
// description — only the writing of one is a Win32 call, and that is `cfg`-ed
// inside.
pub(crate) mod granting;
// And who those entries are written for: the local account a Windows session
// runs as, the name it goes by and the password Verkstead keeps for it. Built
// everywhere for the reason [`granting`] is — what an account is *called* is
// arithmetic over a Data Directory, and only the machine's own account database
// is a Win32 call, which is `cfg`-ed inside.
//
// Public for the reason this module is: an account is the whole of the boundary
// on that platform, and the verb that makes one is the human's rather than an
// endpoint's — see `crates/cli`, which is where it is run from.
pub mod account;
// And the three ends of what a renderer is: the description going in, the
// process coming out, and what is left to see to once that process has gone.
// The last of those is little on the two platforms whose links follow their
// own target, which is why it is a value here rather than a `cfg` — see
// [`closing`].
mod closing;
mod rendering;
mod surface;

// And the Linux Sandbox's second bound, beside the three ends above: how much
// memory a session may take before the kernel ends it (ADR-0032). Not a
// rendering and not part of the description — a ceiling is a cgroup the server
// makes beside the process rather than anything said to `bwrap` — so it is here
// rather than inside [`bwrap`], and it is what [`Sandbox::launched`] opens one
// of per session.
//
// Built everywhere and read on one platform, for the reason [`granting`] is
// built everywhere: what a ceiling *is* — the figure, the files it is written
// to, the subtree it is found under — is arithmetic over `/proc` and a
// directory, which the suite can ask on any machine, and [`ceiling::held`]
// answers *no subtree* on anything that is not Linux. The one call in it that
// is a Unix's alone is the join a session makes between its fork and its exec,
// and that one is `cfg`-ed inside.
pub(crate) mod ceiling;

// And what a session is given of its account: a `.claude`, a `.grok`, a plugin
// harness's mounted directory or OpenCode's two directories of Verkstead's own,
// built out of an allowlist — see [`root`].
#[cfg(test)]
mod built_roots;
pub(crate) mod root;
mod sharing;

// And what a rendering cannot say on the platform it is for: how long what it
// started lives. Not a `cfg` at all — the platform is a value here, and both
// arms are built and called wherever the tests are.
pub(crate) mod outliving;

// And the two halves of the third rendering's boundary that are the machine's:
// a Conversation's own entries, held for as long as its work lasts, and what a
// process started as the session account takes to start at all. Both are Win32
// and neither has anything to say on a machine with no such call, so they are
// compiled where they are the answer and nowhere else — the way [`bwrap`] and
// [`seatbelt`] are.
//
// Public, both of them, for the reason this module is: what a session may reach
// is the product's own promise, and what proves a boundary is a process really
// started behind one — see `crates/server/tests/suite/account_windows.rs`.
#[cfg(windows)]
pub mod entries;
#[cfg(windows)]
pub mod starting;

// And the one thing in it every caller reaches for: a rendering started with
// nothing watching it, which is what everything that reads what a process
// printed rather than drawing it uses.
#[cfg(windows)]
pub use starting::off_a_console;

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

// And the description itself, which is not this module's alone: the compile
// server outside every session is composed of the same vocabulary and rendered
// by the same renderer — see [`crate::build_cache`], and [`on_the_machine`]
// for the part of it the two share.
pub(crate) use surface::{Access, Reach, Surface};

// And what a renderer hands back, which is not this module's alone either: it
// is what a session is started from, on whichever of the two arms of
// [`crate::terminal`] this machine has — and beside it what is left to see to
// once that session has gone, which is held by whoever is holding the session.
pub use closing::Closing;
use closing::Rejoin;
pub use rendering::Rendering;

use crate::attachments::{self, Attachments};
use crate::build_cache::{self, BuildCache, Compiles};
use crate::handoffs::{self, Handoffs};
use crate::platform::Platform;
use crate::settings::{Author, Config, GitAuthor, Secrets};
use crate::skills::Skills;
use crate::store;
use crate::terminal;
use crate::unseen::Unseen;

/// The system directories a sandbox gets read-only on this machine, in the
/// order they are said.
///
/// A `cfg!` rather than a `cfg`, for the reason [`crate::platform::Platform`]
/// is a value rather than one: what the system *is* differs by platform and the
/// list that says so is a fact either way, so both are here and both are
/// readable by a test on whichever machine is running it.
pub(crate) const SYSTEM: &[&str] = if cfg!(target_os = "macos") {
    APPLE_SYSTEM
} else {
    LINUX_SYSTEM
};

/// What that is on Linux.
///
/// `/nix` is the whole of what makes the box usable — every binary a session
/// runs is under it — and the rest is what a dynamic linker, a certificate store
/// and a shell need to exist at all. `/run/current-system` is NixOS's own, and
/// is what `PATH` below points at. Where one of the [`FOLLOWED`] entries under
/// `/etc` is a link to somewhere none of these reach, [`on_the_machine`] binds
/// that too.
///
/// One that is not there is skipped rather than refused: `/lib64` is an x86
/// fact, and a machine without `/run/current-system` is one that is not NixOS,
/// which is a thing to notice elsewhere than in a mount table.
///
/// `/lib` and `/lib64` are both here because a shell off NixOS needs both and
/// says so in a way that reads as something else entirely: Ubuntu's `/bin/sh` is
/// `dash`, whose interpreter is under `/lib64` but whose `libc.so.6` is under
/// `/lib`, and `execvp` reports a library it cannot find as `No such file or
/// directory` — naming the binary rather than the library. On a merged-`/usr`
/// distribution neither is a widening: both are symlinks into `/usr`, which is
/// bound above, so this reaches the same files by their other name. It is on
/// NixOS that they are nothing, which is why their absence went unnoticed —
/// there, `/nix` is the whole answer.
///
/// The compile server gets the same list, because what makes a machine usable
/// is the same whichever of the two is reading it — see
/// [`crate::build_cache::BuildCache::compiling`].
const LINUX_SYSTEM: &[&str] = &[
    "/nix",
    "/usr",
    "/bin",
    "/lib",
    "/lib64",
    "/etc",
    "/run/current-system",
];

/// And what it is on a Mac, which shares not one entry with it.
///
/// `/System/Library` rather than `/System`, and deliberately: the data volume
/// is firmlinked in under `/System/Volumes/Data`, so a session given the whole
/// of `/System` would reach every home directory on the machine by its other
/// name. What is here is the frameworks, the shared cache the dynamic linker
/// maps out of the cryptex, the machine-wide `/Library`, and the tools —
/// Apple's own under `/usr` and `/bin`, Homebrew's where somebody installed it,
/// and nix's where a Mac is running nix-darwin.
///
/// **The cryptex is under two names and the dynamic linker uses the second**,
/// which is why both are here. Apple ships the shared cache — and Safari, and
/// the rest of what arrives out of band — on a cryptex mounted at
/// `/System/Volumes/Preboot/Cryptexes`, and firmlinked back in at
/// `/System/Cryptexes`, which is what dyld actually opens. A firmlink is not a
/// symlink and resolves to itself, so a policy naming only the mount point is a
/// policy that says nothing about the path being used: every process started
/// under one dies on `SIGABRT` before it runs a line, because a dyld that
/// cannot map the cache has nowhere left to load libSystem from. It says
/// nothing while it does it, either — which is the whole of what made this cost
/// a CI run to find rather than a read.
///
/// `/var/select` is the one that reads as nothing: `/bin/sh` on a Mac reads
/// `/private/var/select/sh` to decide which shell it is being run as, and a
/// session without it has a shell that will not start.
///
/// One that is not there is skipped, as on Linux and for the same reason: a
/// Mac without Homebrew is a Mac without Homebrew, which is a thing to notice
/// elsewhere than in a policy.
///
/// `/run/current-system` is nix-darwin's, and it is the one entry here that is
/// about a Mac somebody has been to some trouble over: that machine's tools are
/// under it, [`APPLE_SYSTEM_PATH`] looks there, and a Mac without nix-darwin
/// skips it the way a machine without Homebrew skips `/opt/homebrew`.
const APPLE_SYSTEM: &[&str] = &[
    "/System/Library",
    "/System/Cryptexes",
    "/System/Volumes/Preboot/Cryptexes",
    "/Library",
    "/usr",
    "/bin",
    "/sbin",
    "/etc",
    "/var/select",
    "/opt/homebrew",
    "/nix",
    "/run/current-system",
];

/// Where a session finds the product itself: the skills it is grilled by, and
/// under `bin` the executable it asks with.
///
/// `/verkstead` on Linux, and it is nowhere on the host — the binds make it,
/// which is what says everything in it is the server's own rather than whatever
/// the machine happened to have under that name.
///
/// A Mac has neither half of that. There are no binds to make a directory with,
/// and nothing can be made at `/` to be found in one: the root volume is
/// read-only and sealed, and the one supported way past that is
/// `/etc/synthetic.conf`, which is root's and wants a reboot — neither of which
/// an app a human dragged out of a dmg has. So there it is the Data Directory.
/// The skills are already written out inside it, the binary is linked in beside
/// them, and no other part of it is reachable from a session at all — so what
/// is in it is still the server's own, said by the policy rather than by the
/// directory being nobody's. What a session is then told to read is the path
/// the file is really at.
///
/// Windows is the Mac's answer for the Mac's reason, arrived at from the other
/// end: there are no binds there either, so a path nothing makes is a path
/// nothing is at. What a session is told to read is therefore where the file
/// really is, under the Data Directory — and what keeps it Verkstead's is that
/// Verkstead wrote it, rather than a boundary, there being none yet.
pub fn own_directory(platform: Platform, data_dir: &Path) -> PathBuf {
    match platform {
        Platform::MacOs | Platform::Windows => data_dir.to_owned(),
        Platform::Linux => PathBuf::from(OWN_DIRECTORY),
    }
}

/// What that directory is where a bind makes it.
const OWN_DIRECTORY: &str = "/verkstead";

/// A path under one of the directories a session reaches, composed the way the
/// session that reads it will read it.
///
/// [`Path::join`] is the wrong tool for this and looks like the right one: it
/// composes with the *host's* separator, and these are paths a session opens
/// inside its sandbox rather than paths this process opens. On the two Unixes
/// the two characters are the same one, so nothing has ever turned on the
/// difference — but a Windows host composing a Linux path gets a backslash in
/// the middle of a POSIX one, and these are the paths the skills' own text is
/// written out of and that a session is told in prose.
///
/// A forward slash on Windows itself is what that costs, and it costs nothing:
/// every call there opens the path with Win32, which reads both separators, and
/// what a session is told in prose is a path it can open.
pub(crate) fn under(directory: &Path, name: &str) -> PathBuf {
    PathBuf::from(format!("{}/{name}", directory.display()))
}

/// And the two things inside it: the directory the executables are in, which
/// goes first on a session's `PATH`, and what the server's own image is called
/// there.
///
/// A directory rather than a name inside one of the system binds: those are the
/// host's and read-only, so there is nowhere in them to put a file. It holds
/// the one executable the server put there and nothing else.
const BIN: &str = "bin";
const VERKSTEAD: &str = "verkstead";

/// And where the mirrored accounts of Profiles not bound here are kept, one
/// directory per Profile under it — see [`Homes::account_mirror`].
const ACCOUNTS: &str = "accounts";

/// And the home a harness asked about itself is run against — see
/// [`Homes::probing`].
const PROBES: &str = "probes";

/// And the verb the server runs its own image with before it equips anybody
/// with it — see [`Executable::probe`], which is where the choice of this one
/// is argued.
const GUIDE: &str = "guide";

/// How much of what a refused image said for itself is carried into the log
/// line that refuses it.
///
/// A loader naming the library it could not find says it in a few words; an
/// image that failed some other way could say anything at all, and a log record
/// is no place to find out how much.
const COMPLAINT: usize = 500;

/// Where each agent type's account lands in HOME.
///
/// Claude's pair, and the one directory each backend after it keeps its whole
/// account under. Written out rather than derived, because they are the paths
/// those programs look in and not a scheme any of them follows. A plugin
/// harness's is its manifest's `mounted`.
pub(crate) const CLAUDE_DIR_INSIDE_HOME: &str = ".claude";
pub(crate) const CLAUDE_CONFIG_INSIDE_HOME: &str = ".claude.json";
pub(crate) const GROK_INSIDE_HOME: &str = ".grok";
pub(crate) const AGY_INSIDE_HOME: &str = ".gemini";

/// What makes a `~/.gemini` the Antigravity CLI's account rather than what
/// Gemini CLI left behind: the directory agy keeps its own state in, which
/// Gemini CLI never writes. Read off agy 1.4.12, which makes it at every start.
pub(crate) const AGY_ACCOUNT_MARK: &str = "antigravity-cli";

/// And OpenCode's, which is two of them rather than one: it keeps no
/// dot-directory of its own and reads the XDG base directories instead,
/// appending `opencode` to each, and makes all four at startup. First read off
/// opencode 1.18.25 and **re-verified against 2.3.0**, whose own
/// `opencode debug paths` named these two inside the home it was given.
///
/// **And on Windows too, which is the one thing nobody would guess here.** A
/// program on that platform keeps its settings under `%APPDATA%` and
/// `%LOCALAPPDATA%`, and opencode does not: a real **2.4.2** asked with none of
/// the four variables set and `USERPROFILE` pointed at a fresh directory
/// answered `<it>\.local\share\opencode` for its data and
/// `<it>\.config\opencode` for its config — the XDG layout, under the profile,
/// with backslashes. So these two constants are the paths on every platform
/// Verkstead runs, and the store reader, the login read and the memory carry
/// all find what they are looking for there without a variable being set.
///
/// **These are the paths inside the Profile's home as well as inside HOME.**
/// The sandbox's HOME is made fresh and empty, so the XDG defaults resolve
/// inside it and nothing has to be set in the environment (ADR-0011 allowed
/// either shape, and this is the cheaper one); and a Profile's home is an
/// opencode home too, being the directory left behind by running
/// `HOME=<it> opencode` once to log the account in. So one relative path
/// serves both ends of each join, which is what says the two homes are the
/// same shape.
///
/// **The config and the data, and not the other two.** The data directory is
/// the account — the store is in it, and the login with it, the credentials
/// being rows of that store rather than a file of their own — and the config
/// directory is what the human configures that account with. A session is
/// given both as a root built out of them, which carries the login, the store
/// and the provider and none of the rest — see [`root`].
///
/// **The cache and the state directories are neither**, and on 2.3.0 that is
/// worth more than it was. The cache holds what opencode downloaded for this
/// machine, under a `bin/` it names itself; the state holds the registration of
/// the **background service** opencode 2 talks to unless it is told not to — a
/// `service.json` the binary resolves out of `$XDG_STATE_HOME/opencode`, and an
/// `opencode-drive/instances/<id>.json` beside it. Both are derived things that
/// a session is welcome to make fresh in the HOME it is thrown away with, and
/// the service one is a second reason: the XDG defaults resolve inside that
/// fresh HOME, so a session cannot find the human's registration even before
/// `--standalone` stops it looking. A fresh HOME that ran one session had both
/// directories made and both empty, measured on opencode 2.3.0. What the pair
/// costs is a re-download of whatever tooling opencode fetches, once per
/// session.
pub(crate) const OPENCODE_CONFIG_INSIDE_HOME: &str = ".config/opencode";
pub(crate) const OPENCODE_DATA_INSIDE_HOME: &str = ".local/share/opencode";

/// What opencode is told to call the store it writes under the data directory.
///
/// Said rather than left to opencode, which names the file after the release
/// channel the install came from — a beta build writes `opencode-beta.db`
/// beside a stable build's `opencode.db`. Whichever channel the host installed,
/// a session under Verkstead writes the one file Verkstead named, so the reader
/// that follows a session's Transcript opens a path this chose rather than
/// guessing which of several is this session's — see [`crate::records`], which
/// reads this very constant.
///
/// A bare filename rather than a path: opencode resolves a relative
/// `OPENCODE_DB` against whichever data directory the session has: the
/// account's where the Profile shares its memory, and the root's own where it
/// does not.
///
/// Named for the reason the idle signature and the usage-limit phrase are: it
/// is somebody else's spelling, and moving it costs one edit here.
/// **Re-verified against opencode 2.3.0 and again against 2.4.2 on Windows**,
/// which still honour it and still resolve a relative value against the data
/// directory: `opencode debug paths db` under a set `OPENCODE_DB` named the
/// file this chose, inside the data directory it was given, on both. A stable
/// install of either names the file `opencode.db` on its own, so what this is
/// worth is the day the host installs a beta.
pub(crate) const OPENCODE_DB: &str = "OPENCODE_DB";
pub(crate) const OPENCODE_DB_FILE: &str = "opencode.db";

/// What takes opencode's own provider away from a session, written `1`.
///
/// **It takes one pool of models away and does not stop the swap.** opencode
/// drops a model the account cannot reach for the newest one it can and says
/// nothing about having done so — see [`root::OPENCODE_MODEL`] — and what it
/// reaches for first is its own provider's free models, which answer without a
/// login and so are always there. Take those away and that is one provider it
/// will not land on, which is worth having: it is where the session in the
/// Brief landed, and a session whose model is somebody else's has no business
/// on it.
///
/// **What it is not is the refusal.** `No model is available for session …`
/// happens only where there is nothing else to land on at all: driven against
/// 2.3.0 with an origin written for LM Studio and the named model absent, a
/// session with this set came up on a sibling of that model and ran — and with
/// nothing answering at that origin it came up on a catalogue model and looped
/// `ECONNREFUSED`. An origin in the configuration makes a provider *explicit*,
/// and opencode keeps an explicit provider's models listed whether or not
/// anything answers, so writing one is itself what puts something in the pool.
/// What refuses such a session is Verkstead, before it is launched — see
/// [`crate::models::serving_locally`].
///
/// So it goes to a session whose model is somebody else's — see
/// [`crate::harness::opencode`], which is where that rule is — and never to one
/// running a model of opencode's own, whose session it would leave with nothing
/// at all. The cost, which is the reason it is not given wider: a session on
/// somebody else's model cannot reach an opencode model from `/models` either,
/// having been told to do without that provider for as long as it runs.
///
/// **Read off opencode 2.3.0 and driven against it.** The binary takes `1` or
/// `true`, case-insensitively, in its `Model` service and again in
/// `opencode.provider.opencode`; with it set, `opencode models` for an account
/// reaching nothing else printed nothing at all — `opencode/big-pickle` going
/// with the free tier, so this is the whole provider rather than the models
/// named `-free` — and the same account reaching LM Studio printed its four
/// models and nothing besides. That last is also what shows what this does not
/// do: four models is four things a session can still be swapped onto.
///
/// Named for the reason [`OPENCODE_DB`] is: it is somebody else's spelling, and
/// moving it costs one edit here.
pub(crate) const OPENCODE_NO_FREE_MODELS: &str = "OPENCODE_DISABLE_FREE_MODELS";

/// What tells a Claude session not to update itself.
///
/// Claude's native binary keeps its versions under
/// `~/.local/share/claude/versions/` and writes a new one there when it finds
/// one, and that directory is read-only inside a session — see [`installs`],
/// which is what puts it inside at all. So an updater in there is a session
/// spending its first minutes on a write that cannot land, and a human's own
/// install is not a session's to move on either: what version the human runs is
/// theirs to say, and a session that changed it would change what every later
/// session runs.
///
/// Claude's own spelling, which is why it is named here rather than composed:
/// moving it costs one edit. Nothing but that backend reads it, so nothing else
/// is told it.
pub(crate) const DISABLE_AUTOUPDATER: &str = "DISABLE_AUTOUPDATER";

/// What sends an Antigravity CLI process on Windows to its file store rather
/// than the Credential Manager, and the value it is given.
///
/// **The Credential Manager is per user and nothing refuses it**: a session
/// runs as Verkstead's session account, and every Profile's login would land
/// in that one account's vault — one login per device rather than per Profile,
/// and none of it in the account the root links. agy has no switch for its
/// store, but it reads where it is: measured on agy 1.4.12 on Windows 11
/// 26200, a process with `SSH_CONNECTION` in its environment logs *Using
/// file-based token storage because SSH session detected* and keeps its token
/// in `~/.gemini/antigravity-cli/antigravity-oauth-token`, the file the root
/// already links — so the Linux design stands there unchanged. Its sign-in
/// address is offered to a piped standard input on Windows either way.
///
/// Said to every agy process on Windows — a session, its login and its
/// signed-out check alike — and to nothing else: no other harness reads it,
/// and on the two Unixes agy finds no keyring inside a sandbox by itself. The
/// value is the shape `sshd` gives it, a loopback to a loopback, since a
/// reader that went further than *is it set* would find nothing to follow.
pub(crate) const AGY_FILE_STORE: (&str, &str) = ("SSH_CONNECTION", "127.0.0.1 0 127.0.0.1 22");

/// Which backend a session is running, in its own environment.
///
/// Set for the Guide alone. Nothing else inside a sandbox needs to know — the
/// asking channel and the idle judgement are both decided server-side — but
/// `verkstead guide` prints the asking instructions for the backend reading it,
/// and there is nothing else inside a sandbox that says which one that is.
///
/// A Guide printed where this is unset is the blocking one, which is what a
/// `verkstead` run outside a sandbox altogether gets.
pub const AGENT_TYPE: &str = "VERKSTEAD_AGENT";

/// Where the executables of Verkstead's own are inside a sandbox: `bin` under
/// [`own_directory`].
///
/// Two things are in it and neither is the host's — the binary a session asks
/// with, and the sccache the shared build cache compiles through — so it is
/// what leads a `PATH` inside, in a session's sandbox and in the compile
/// server's alike. Made by the bind on Linux and really there on a Mac, which
/// is why it is a function of where the Data Directory is rather than a name.
/// See [`path`], [`Executable`] and [`crate::build_cache`].
///
/// **No session on Windows reads this.** A session there leads its `PATH` with
/// something else — nothing is bound and nothing is linked, so what a session
/// asks with is the running image where it really is, see [`Executable::at`],
/// and the directory holding *that* is what leads. The compile server, which is
/// this function's other caller, reads it on all three: it runs no `verkstead`
/// and asks with none, so what it wants of this is a name to lead a `PATH`
/// with that is Verkstead's own rather than the machine's — and a directory
/// nothing put anything in is a `PATH` entry that answers to nothing, which is
/// exactly what it should be there.
pub(crate) fn own_bin(platform: Platform, data_dir: &Path) -> PathBuf {
    under(&own_directory(platform, data_dir), BIN)
}

/// And where the sccache the shared build cache compiles through is found from
/// inside: in that directory on the platforms that join it in, and where it
/// really is on the one that joins in nothing.
///
/// One answer for the two things that ask — a session's sandbox and the compile
/// server's own surface — because they are one fact: what is on the far end of
/// a `RUSTC_WRAPPER` and what the compile server runs are the same file, and
/// two readings of where it is would be two ways for them to disagree.
///
/// **Windows joins in nothing here**, which is why its arm is the path itself.
/// The boundary on that platform is a grant written on the real path rather
/// than a mount in front of it, so nothing is joined in and the path outside
/// *is* the path inside — and what the description then says of it collapses to
/// nothing at all: a path bound onto itself is a path already where it is, see
/// [`Surface::elsewhere`]. What a session is told to compile through is
/// therefore where the sccache really is, which is a path the session account
/// has been granted read-only like any other.
pub(crate) fn sccache_inside(platform: Platform, ours: &Path, sccache: &Path) -> PathBuf {
    match platform {
        Platform::Linux | Platform::MacOs => ours.join(build_cache::SCCACHE),
        Platform::Windows => sccache.to_owned(),
    }
}

/// What a session's `PATH` is inside: `ours` first, and then the machine's own.
///
/// `ours` is the directory of Verkstead's own that the binary a session asks
/// with is in — see [`Executable`] for why a session asks with the server's own
/// build rather than with whatever the machine has installed. It goes first on
/// every platform, and it is passed in rather than said here because where it
/// is, is a fact about the machine too: `/verkstead/bin` where a bind makes it,
/// a directory under the Data Directory where nothing can, and the directory
/// the running image is really in where nothing is linked either — see
/// [`own_directory`] and [`Executable::at`].
///
/// The machine's own half is the `PATH` the server itself was started with,
/// composed for the platform a session runs on — see [`machine_path`], and
/// [`composed`] for the rules the two Unixes read it by. So the harness a human
/// installed for themselves is the one a session finds, and the fixed list this
/// used to be is a floor under what they wrote rather than the whole of it.
///
/// And what the compile server has, for the same reason it has everything else
/// a session does: what it can run is what a sandbox holds.
///
/// **On Windows that half is the server's `PATH` as it stands**, and the two
/// halves are joined by that platform's separator rather than by a colon, which
/// there is a drive letter's own punctuation. The separator is this one's own:
/// `crate::PATH_LIST_SEPARATOR` is what a flag is parsed with, and a session's
/// `PATH` is not a flag.
pub(crate) fn path(platform: Platform, ours: &Path) -> OsString {
    let mut path = ours.as_os_str().to_owned();

    path.push(separator(platform));
    path.push(machine_path(platform));

    path
}

/// How `PATH` is written on `platform` where it holds more than one directory.
fn separator(platform: Platform) -> &'static str {
    match platform {
        Platform::Linux | Platform::MacOs => ":",
        Platform::Windows => ";",
    }
}

/// The floor every sandbox Verkstead makes stands on, whatever it is for: the
/// system read-only, a process table of its own, the device nodes a program
/// opens by name, and somewhere to write a temporary file.
///
/// Said here rather than twice, because there are two sandboxes and they
/// share this much of what they hold — a session's own, and the compile
/// server every session's `rustc` goes through (see
/// [`crate::build_cache::BuildCache::compiling`]). What each adds on top of
/// it is its own, and so is where it starts: `chdir` is a Conversation's
/// Worktree for one of them and the compile server's own HOME for the other.
///
/// What is not on the machine is skipped rather than said: a rule about a
/// path that does not exist is a rule about nothing, and on Linux a bind of
/// one is a sandbox that will not start.
///
/// The one thing in it that is `platform`'s rather than the machine's is where
/// a temporary file goes. `/tmp` is a path both Unixes have and Windows has
/// not, and nothing there reaches for one: what a Windows program reads is
/// `TEMP`, which points inside the session's own profile — so that one is said
/// with the rest of the profile rather than here. See [`temporary_inside`].
///
/// **And `temporary` is how big that filesystem may get**, which is the one
/// thing here a caller decides rather than the machine. A session's `/tmp` is
/// sized at its Memory Ceiling, a filesystem in memory being the machine's
/// memory under another name (ADR-0032); the compile server's is under no
/// ceiling and so names no figure. See [`Access::Temporary`].
///
/// **And on Linux a handful of entries under `/etc` are bound wherever they
/// lead** — the [`FOLLOWED`] ones: the resolver, the certificate store, the
/// files a user's name is read out of, the hosts file and the name-service
/// switch, and the time zone. `/etc` is on the floor, but what is in it
/// is often a link out of it, and a link to somewhere the floor does not reach
/// is a name that dangles inside. WSL's resolver points at a file it writes
/// under `/mnt/wsl`, and systemd-resolved's into `/run`: a session behind either
/// has a network and no names on it, and every harness's first request fails
/// `EAI_AGAIN`, which reads as the internet being down. And a server run inside
/// an FHS env — the packed app under NixOS's `appimage-run` — is given an `/etc`
/// that is a tmpfs of links into `/.host-etc`, where the real one is: a session
/// handed that `/etc` and nothing under `/.host-etc` has no certificates, so
/// every `git push` and `curl` fails *unable to get local issuer certificate*,
/// no name for its own uid, so `whoami` fails and a prompt says *I have no
/// name!*; and a network with no `localhost` on it, so a server listening on
/// `localhost` and a client dialling it both fail *Name or service not known*.
///
/// Each is followed link by link rather than to where it lands, and every hop
/// off the floor is bound read-only at its own path — see [`off_the_floor_hops`],
/// which says why the hop in the middle is the one that matters. A name the
/// session's kernel resolves through the same links then lands in the same
/// place inside as out.
pub(crate) fn on_the_machine(
    platform: Platform,
    chdir: PathBuf,
    temporary: Option<u64>,
) -> Surface {
    let mut surface = Surface::starting_in(chdir);

    for path in SYSTEM.iter().map(Path::new).filter(|path| path.exists()) {
        surface.own(path, Reach::ReadOnly);
    }

    if platform == Platform::Linux {
        for hop in off_the_floor_hops(FOLLOWED, LINUX_SYSTEM) {
            surface.own(hop, Reach::ReadOnly);
        }
    }

    surface.made(Access::ProcessTable).made(Access::Devices);

    match platform {
        Platform::Linux | Platform::MacOs => {
            surface.made(Access::Temporary {
                path: PathBuf::from(TMP),
                size: temporary,
            });
        }
        Platform::Windows => {}
    }

    surface
}

/// The entries under `/etc` that [`on_the_machine`] follows off the floor on
/// Linux, in the order they are followed.
///
/// The leaves are named rather than `/etc/ssl` or `/etc/pki`, because the walk
/// follows the links on the path it is given and nothing beside it: under an
/// FHS env `/etc/ssl` is a real directory and its `certs` is the link. One that
/// is not on this machine is skipped, as a missing system directory is. Adding
/// another is a line here.
const FOLLOWED: &[&str] = &[
    // Where a program looks for the name servers.
    "/etc/resolv.conf",
    // OpenSSL's directory: Debian, NixOS, Arch, Alpine.
    "/etc/ssl/certs",
    // The single-bundle spelling some distributions add.
    "/etc/ssl/cert.pem",
    // Fedora's and RHEL's directory, which NixOS provides too.
    "/etc/pki/tls/certs",
    // What Fedora's `ca-bundle.crt` links into.
    "/etc/pki/ca-trust/extracted",
    // Debian's extracted store, which its `/etc/ssl/certs` links into.
    "/etc/ca-certificates",
    // NixOS's hub: most of its `/etc` is links through here into the store,
    // its certificate bundle among them.
    "/etc/static",
    // Where a uid's name is, and a gid's.
    "/etc/passwd",
    "/etc/group",
    // Where `localhost` and the machine's own names are.
    "/etc/hosts",
    // Which sources a name is looked up in, and in what order.
    "/etc/nsswitch.conf",
    // The device's time zone.
    "/etc/localtime",
];

/// `real`, where it is somewhere none of `floor` reaches — a hop that
/// [`on_the_machine`] has to bind by itself.
fn off_the_floor(real: &Path, floor: &[&str]) -> Option<PathBuf> {
    let reached = floor
        .iter()
        .any(|directory| within(real.as_os_str(), OsStr::new(directory)));

    (!reached).then(|| real.to_owned())
}

/// Every link on the way to each of `entries` that leads somewhere `floor`
/// does not reach, in the order they are met and each once.
///
/// **Every hop, and not only the last.** NixOS's certificate bundle is
/// `/etc/ssl/certs/ca-certificates.crt → /etc/static/ssl/certs/… →
/// /nix/store/…`, and under an FHS env `/etc/static` is itself a link into
/// `/.host-etc`. Where that chain lands is on the floor; the hop in the middle
/// is not, and it is the one a session's kernel has to get through. So each
/// path is walked a component at a time from the root, the way the kernel walks
/// one, and a link's target — read against the link's own directory and
/// [`normalised`], which is safe here because everything above it has already
/// been walked down to a real directory — is a hop. One off the floor and on
/// the machine is kept, and the walk carries on *from* it, since its own path
/// can hold a link too.
///
/// **The hop as it is written, not where it lands**: binding `/.host-etc/static`
/// at `/.host-etc/static` is what makes the link `/etc/static` resolve inside,
/// and bubblewrap follows the host's own links from there when it mounts it.
/// Kept in the order they are met, so a later hop's parents are reachable by
/// the time it is mounted. [`HOPS`] is where a loop stops.
fn off_the_floor_hops(entries: &[&str], floor: &[&str]) -> Vec<PathBuf> {
    let mut hops: Vec<PathBuf> = Vec::new();

    for entry in entries {
        let mut pending = names(&normalised(Path::new(entry)));
        let mut walked = PathBuf::from("/");
        let mut followed = 0;

        while let Some(name) = pending.pop() {
            let candidate = walked.join(name);

            let Ok(metadata) = std::fs::symlink_metadata(&candidate) else {
                break;
            };

            if !metadata.file_type().is_symlink() {
                walked = candidate;
                continue;
            }

            followed += 1;

            let (true, Ok(target)) = (followed <= HOPS, std::fs::read_link(&candidate)) else {
                break;
            };

            let hop = normalised(&walked.join(target));

            if off_the_floor(&hop, floor).is_some() && hop.exists() && !hops.contains(&hop) {
                hops.push(hop.clone());
            }

            pending.extend(names(&hop));
            walked = PathBuf::from("/");
        }
    }

    hops
}

/// The names in an absolute, [`normalised`] `path`, the first of them last —
/// what [`off_the_floor_hops`] has left to walk, popped off the end.
fn names(path: &Path) -> Vec<OsString> {
    path.components()
        .rev()
        .filter_map(|piece| match piece {
            std::path::Component::Normal(name) => Some(name.to_owned()),
            _ => None,
        })
        .collect()
}

/// A directory that is really there and really empty.
///
/// What [`Access::Empty`] comes to on the two platforms that have to make one
/// rather than mount one — see [`seatbelt`] and [`open`], which are both of
/// them. Emptied rather than left where something is already in it: a HOME is
/// one Conversation's and every session of it is given the same one, so what a
/// session finds there should be what *it* was given rather than what the last
/// one left — which is what the other platform's tmpfs does for nothing.
///
/// Nothing under it is followed on the way out. A junction and a symbolic link
/// are both names for somewhere else and both are removed as the names they
/// are, which is what keeps emptying a profile from emptying the account joined
/// into it.
///
/// The path is Verkstead's own and nothing else is ever passed here: see
/// [`Homes`], which is the only thing that says where one goes.
pub(crate) fn emptied(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    std::fs::create_dir_all(path)
}

/// And `surface` as the process that runs it, by whichever mechanism
/// `platform` has one: bubblewrap wherever there is a kernel with namespaces to
/// unshare, Apple's own on a Mac, and the open one where the boundary is on the
/// process's token rather than in front of it — see [`bwrap`], [`seatbelt`] and
/// [`open`].
///
/// **The identity is not this function's**, which is why it hands back a
/// rendering naming none: what an entry is written for is a profile that has to
/// be created and held for as long as the session runs, and this is called by
/// the compile server as well — see [`Sandbox::command`], which is where the
/// two are put together.
///
/// The one place any rendering is reached from, so that a sandbox is a
/// description going in and a [`Rendering`] coming out wherever one is made.
///
/// **A value rather than the `cfg` this used to be**, for the reason
/// [`Platform`] is a value everywhere else: the arm this machine will never run
/// is still an arm its tests call. The arms are `cfg`-ed all the same, because
/// a renderer is compiled where there is a machine to run it or a test to ask
/// it — see the modules at the top of this file — and the last arm is what a
/// build with none for the platform it was handed has to say. Nothing outside a
/// test passes anything but [`Platform::HERE`], whose arm is always here.
pub(crate) fn rendered(platform: Platform, surface: &Surface) -> (Rendering, Closing) {
    match platform {
        #[cfg(any(not(any(target_os = "macos", target_os = "windows")), test))]
        Platform::Linux => (bwrap::command(surface), Closing::nothing()),
        #[cfg(any(target_os = "macos", all(test, unix)))]
        Platform::MacOs => (seatbelt::command(surface), Closing::nothing()),
        Platform::Windows => open::command(surface),
        #[allow(unreachable_patterns)]
        elsewhere => {
            unreachable!("this build carries no rendering for {elsewhere:?}")
        }
    }
}

/// Everything a Conversation's boundary left on this machine, taken back: on
/// the platform whose boundary is an identity, the entries written for the
/// session account and the record of them.
///
/// **The one call the rest of the server makes about a boundary's ending**,
/// which is why it is here rather than inside the Windows arm: what ends one is
/// a Conversation being closed or a sweep finding one that has stopped — see
/// [`crate::boundaries`] — and neither of those is a fact about Win32. The two
/// platforms that hide a session behind a wrapper leave nothing behind for this
/// to take: a mount namespace and a policy are gone with the process they were
/// around.
///
/// So the record is what a machine with no such call still has to see to. There
/// are none on a Unix — nothing writes one there — and the sweep that reads
/// them is the same sweep either way, which is what lets one test say what it
/// decides on any machine.
///
/// Blocks: it walks back the directory trees the entries were written on.
pub(crate) fn taken_back(data_dir: &Path, conversation: i64) {
    #[cfg(windows)]
    entries::taken_back(data_dir, conversation);

    #[cfg(not(windows))]
    granting::remembering::forget(data_dir, conversation);
}

/// The id a Profile's login keeps its boundary under on the platform whose
/// boundary is an identity, where a boundary is kept by Conversation and a
/// login has none — see [`Sandbox::for_login`].
///
/// **A negative number read off the Profile's uuid, which no Conversation's
/// id is.** A Conversation's id is a SQLite row id, which begins at one, and
/// zero is the Compile Server's — see `entries::NOBODYS`. The number is the
/// uuid's FNV-1a hash kept to sixty-two bits and turned negative past zero, so
/// it is never either of those, it is the same for one Profile at every start,
/// and two Profiles share one only by a chance of one in four quintillion.
///
/// Swept at startup by the ordinary rule, which takes back every record whose
/// Conversation is not working — see [`crate::boundaries`] — and is the right
/// answer for these: no login outlives the server that ran it.
pub(crate) fn login_boundary(profile_id: &str) -> i64 {
    let hashed = profile_id
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });

    -1 - (hashed >> 2) as i64
}

/// The boundary a Profile's login ran behind, taken off this machine once the
/// login is over — what a Conversation's close is to its session's. Nothing at
/// all where there is none, which is the two platforms whose boundary is a
/// wrapper.
///
/// Blocks: it walks back the directory trees the entries were written on.
pub(crate) fn login_taken_back(homes: &Homes, profile_id: &str) {
    taken_back(&homes.data, login_boundary(profile_id));
}

/// The machine's own half of a session's `PATH`: the `PATH` the server itself
/// was started with, composed for `platform` — see [`composed`], which is where
/// the rules are, and [`path`], which is this behind Verkstead's own directory.
///
/// **One value rather than one per caller**, which is what [`started_with`] is
/// for: the sandbox builder asks this to say what a session gets, and the
/// onboarding probes ask it to say what a session would *find*, and two reads
/// of an environment that had moved in between would be two answers to the one
/// question.
///
/// Reachable from outside this module because it is what *present* means: the
/// onboarding probes ask whether a session would find a program, and a session
/// finds one on this list — see [`crate::onboarding`], which walks it with
/// [`on_the_path`]. Verkstead's own directory is left off, that being the one
/// entry holding nothing a human installs.
pub fn machine_path(platform: Platform) -> OsString {
    let started = started_with();

    composed(
        platform,
        &held_session_path(),
        &started.path,
        started.home.as_deref(),
    )
}

/// The directories a session's `PATH` is composed with ahead of the server's
/// own, held for the run — `session_path` in `config.yaml`, read at startup by
/// [`hold_session_path`] and grown by [`installed_into`].
///
/// **The one value in this module that can move inside a run, and it moves one
/// way**: an install that landed in a directory appends it, so the next probe
/// and the next session are composed with it and nothing has to restart. The
/// server's own `PATH` beside it is still what the process was started with —
/// see [`started_with`], which is why *that* one is read once and never again.
///
/// Filtered on the way in rather than on the way out, which is what makes the
/// log line worth having: an entry a session could not reach is the human's
/// configuration being wrong, said once where it is read, rather than a warning
/// repeated at every probe.
static SESSION_PATH: std::sync::RwLock<Vec<PathBuf>> = std::sync::RwLock::new(Vec::new());

/// Read `session_path` out of `settings` and hold it for the run.
///
/// Called once as the server comes up, before a router is built or a session is
/// spawned — see [`crate::run`]. Everything that asks what a session's
/// `PATH` is asks [`machine_path`], which reads what this held.
pub fn hold_session_path(settings: &crate::settings::Settings) {
    let configured = kept_entries(
        Platform::HERE,
        settings.config().session_path(),
        started_with().home.as_deref(),
    );

    *SESSION_PATH
        .write()
        .unwrap_or_else(|held| held.into_inner()) = configured;
}

/// And an install that landed in `directory`: appended to the held list and
/// written to `session_path`, so that the next probe and the next session both
/// find what was just installed and the next start reads it back.
///
/// The file first and the held list after it, so that a write that failed is a
/// run whose `PATH` still says what the file does. A directory already on the
/// list is neither written twice nor searched twice — see
/// [`crate::settings::Config::with_session_path`].
///
/// Blocks: it writes `config.yaml`.
pub fn installed_into(
    settings: &crate::settings::Settings,
    directory: &Path,
) -> std::io::Result<()> {
    settings.save_config(&settings.config().with_session_path(directory))?;

    hold_session_path(settings);

    Ok(())
}

/// What is held now, which is what [`machine_path`] composes with.
fn held_session_path() -> Vec<PathBuf> {
    SESSION_PATH
        .read()
        .unwrap_or_else(|held| held.into_inner())
        .clone()
}

/// The configured directories `platform` can really lead a session's `PATH`
/// with, out of what `config.yaml` said — and a line in the log for each one it
/// cannot.
///
/// The two Unixes read them by two of the three rules [`composed`] reads the
/// server's own `PATH` by: **rooted**, because an entry measured from wherever
/// a session is standing names a Worktree rather than an install, and
/// **reachable**, because a directory under neither the server's home nor the
/// platform's own floor is one no session is granted and no name would be found
/// in. The third — first occurrence wins — is the composing's, there being
/// nothing to deduplicate against until the server's own entries are beside
/// these.
///
/// **Windows keeps whatever was written**, that platform having no floor to be
/// under and no mount table to be outside of: what a session there reaches is
/// decided by a grant written on the entry, exactly as it is for the server's
/// own `PATH` — see [`composed`].
fn kept_entries(platform: Platform, configured: &[String], home: Option<&Path>) -> Vec<PathBuf> {
    configured
        .iter()
        .map(PathBuf::from)
        .filter(|directory| {
            let entry = directory.as_os_str();

            if platform == Platform::Windows {
                return true;
            }

            let keeping = rooted(entry) && reachable(platform, entry, home);

            if !keeping {
                tracing::warn!(
                    directory = %directory.display(),
                    "a `session_path` directory is not one a session could reach — it is \
                     neither under the home Verkstead runs as nor on the machine's own floor \
                     — so no session's `PATH` was composed with it",
                );
            }

            keeping
        })
        .collect()
}

/// The `PATH` the server itself was started with, as it stands — the value
/// [`machine_path`] is composed out of, before any of the composing.
///
/// **One caller and one question**: the wizard asks where a name was seen when
/// a session would not find it, and a directory this holds that a session's
/// `PATH` does not is exactly the answer worth giving — an `/opt/foo/bin` with
/// a `claude` in it is a program the human has installed and no session can
/// open. See [`standing`], where that is decided, and [`crate::onboarding`],
/// which is what draws it.
///
/// The same read [`machine_path`] is of, so the raw list and the composed one
/// cannot come from two different moments — see [`started_with`].
pub fn servers_path() -> OsString {
    started_with().path.clone()
}

/// The directories `path` names, read the way `platform` writes one.
///
/// The one place a `PATH` is taken apart for something other than a search: the
/// wizard puts the list a session gets in front of the human, and a Windows
/// `PATH` is written with semicolons while the two Unixes' is written with
/// colons. Both splits are already here — see [`apart`] and [`open::entries`] —
/// so this is which of them, said as a value rather than as a `cfg`.
pub(crate) fn entries(platform: Platform, path: &OsStr) -> Vec<PathBuf> {
    match platform {
        Platform::Windows => open::entries(path),
        Platform::Linux | Platform::MacOs => apart(path).map(PathBuf::from).collect(),
    }
}

/// The machine's own half of a session's `PATH` on `platform`, out of the
/// `servers` `PATH` and the `home` the server is running under.
///
/// A function of the two values rather than of the process, for the reason
/// [`crate::platform`] resolves its directories that way: every arm, including
/// the two this runner will never be, is then an ordinary unit test on
/// whichever machine is running the suite.
///
/// **`session` leads, and what the server was started with is under it.** Those
/// are the directories Verkstead itself installed into — `session_path` in
/// `config.yaml`, held for the run — and they go first for the reason the
/// server's own entries go ahead of the floor: an install the human ticked is
/// the current one, and a distribution's package of the same name is what a
/// session would otherwise find. Everything below is read of the two halves
/// alike.
///
/// **The two Unixes then take the server's own `PATH` in the order it was
/// written.** A harness installed the vendor's way lands in `~/.local/bin`, and
/// a machine whose distribution packages one too old to connect has that
/// install as its only current one — so the order the human wrote is the order
/// a session searches, and the fixed list below is a floor under it rather than
/// the whole of it. Three rules on the way through, each of them about an entry
/// a session could not use:
///
/// - **The first occurrence of a directory wins**, which is how every shell
///   reads a `PATH` and is what keeps a `/usr/bin` written twice from being
///   searched twice.
/// - **An empty entry and a relative one are dropped.** Both mean the working
///   directory, which is a Worktree here rather than somewhere to go looking
///   for a program.
/// - **An entry neither under the server's home nor under the platform's own
///   floor is dropped**, because a session cannot reach it — see
///   [`reachable`], which is the one question and is asked of a followed link's
///   target too: what a sandbox makes readable is [`SYSTEM`] and the per-user
///   directories the `PATH` itself named, and nothing else. That is what takes
///   the `/mnt/c/...` entries WSL appends off the end of it, and `/snap/bin`
///   and an `/opt/something/bin` with them.
///
/// Then [`LINUX_PATH`], or the Mac's two halves, under it and deduplicated
/// against what is already there: a server started from a unit file with a
/// `PATH` of two entries still reaches the machine's own toolchain. Nothing is
/// added that the `PATH` did not name, the floor does not hold and
/// `session_path` does not say — a Linux server whose `PATH` has no
/// `~/.local/bin` and which has installed nothing gives a session none. That
/// last is ADR-0016's one amendment to the rule, and it is the settings
/// module's *told, not found*: a directory Verkstead installed into is one the
/// human ticked rather than one a guess turned up.
///
/// **A Mac's floor is two halves, and the installs are the half that leads the
/// system directories.** [`APPLE_INSTALLS`] — the home's own `.local/bin` and
/// `.cargo/bin`, then the two Homebrew prefixes and `/usr/local/bin` — is
/// composed ahead of
/// whichever of the server's own entries [`APPLE_SYSTEM_PATH`] already names,
/// and behind every other entry the server was started with; the rest of
/// [`APPLE_SYSTEM_PATH`] goes under all of it, first occurrence still winning.
/// An app started from the Dock has launchd's system directories and nothing
/// else, and composed under them those shadowed the tools the machine was
/// actually set up with — Apple's older `/usr/bin/git` ahead of Homebrew's, the
/// same app reading one way from the Dock and another from a terminal.
///
/// **What the human put in front of a system directory stays in front of the
/// floor.** It is the system half of the server's `PATH` the installs lead, and
/// only that: a terminal whose profile prepends a version manager's shims — or
/// a `~/bin`, or a toolchain of its own — hands a session those first, exactly
/// as it did before, because a `PATH` somebody wrote is an ordering somebody
/// meant. From the Dock there is no such ordering to keep: launchd's four
/// directories are the whole of that `PATH` and are every one of them the
/// system half, so there the installs lead everything. Linux keeps its one
/// floor under everything, for the reason the rule above is the rule there: a
/// Linux server is started from a session whose `PATH` the human's own profile
/// wrote.
///
/// **And the home's two are composed rather than written**, which is why the
/// leading half is a list and some paths rather than one constant: they are
/// [`HOME_INSTALLS`] under whatever home the server runs under, and a server
/// whose environment names none composes the floor without them. `.local/bin`
/// is where Anthropic's installer puts `claude` and `.cargo/bin` is where
/// rustup puts `cargo`, and from the Dock there is no `PATH` of the human's to
/// have named either — see ADR-0016's *Macs*, where the rule is reversed for
/// this platform alone. They are reached the way every entry under the home
/// is: [`per_user`] grants them, [`installs`] follows the links in them into
/// whatever they land on, and [`toolchains`] grants the rustup home behind the
/// shims.
///
/// **Windows is `session` and then the server's own `PATH` as it stands**,
/// which is what it has always been with the one list in front of it — see
/// [`started_with`], where that is argued. There is no floor to add and nothing
/// to drop: what a session there reaches is decided by a grant written on the
/// entry rather than by a mount table, so an entry that is not the human's own
/// is an entry a session finds nothing in.
pub(crate) fn composed(
    platform: Platform,
    session: &[PathBuf],
    servers: &OsStr,
    home: Option<&Path>,
) -> OsString {
    let (ahead, behind) = match platform {
        Platform::Linux => ("", LINUX_PATH),
        Platform::MacOs => (APPLE_INSTALLS, APPLE_SYSTEM_PATH),
        Platform::Windows => return windows_path(session, servers),
    };

    // The entries of a floor that are a fact about the server rather than a
    // string, and a Mac's alone — see [`HOME_INSTALLS`]. Composed with
    // [`under`] rather than joined, for that function's own reason: these are
    // entries of a Mac's `PATH`, and [`Path::join`] writes the separator of
    // whatever host is asking — a backslash on the Windows runner, which is
    // one of the machines that asks what a Mac would compose.
    let local: Vec<PathBuf> = match (platform, home) {
        (Platform::MacOs, Some(home)) => HOME_INSTALLS
            .iter()
            .map(|install| under(home, install))
            .collect(),
        _ => Vec::new(),
    };

    // The two rules read of a named entry, said once because the two lists
    // that hold one are no longer beside each other — see the three above.
    let could_look_in = |entry: &&OsStr| rooted(entry) && reachable(platform, entry, home);

    let installed = session
        .iter()
        .map(|directory| directory.as_os_str())
        .filter(could_look_in);

    let leading = local
        .iter()
        .map(|install| install.as_os_str())
        .chain(apart(OsStr::new(ahead)));

    // And the server's own, in two where there is a half to lead: what the
    // system list already names goes under the installs, and everything else
    // the human wrote stays in front of them — see the two paragraphs above,
    // which is the whole of the rule. Linux has no leading half, so there the
    // first of these is the whole of the `PATH` and the second is empty, which
    // is that platform's order untouched.
    let system = |entry: &&OsStr| {
        !ahead.is_empty() && apart(OsStr::new(behind)).any(|named| same(named, entry))
    };

    let their_own = apart(servers)
        .filter(could_look_in)
        .filter(|entry| !system(entry));

    let the_systems = apart(servers).filter(could_look_in).filter(system);

    let mut kept: Vec<&OsStr> = Vec::new();

    for entry in installed
        .chain(their_own)
        .chain(leading)
        .chain(the_systems)
        .chain(apart(OsStr::new(behind)))
    {
        if !kept.iter().any(|held| same(held, entry)) {
            kept.push(entry);
        }
    }

    joined(&kept)
}

/// Whether a Unix `PATH` entry names somewhere to look at all: a path from the
/// root, rather than `.` or anything else measured from wherever a session
/// happens to be standing.
///
/// Its own reading rather than [`absolute`]'s, which is the Sandbox
/// Configuration's and answers for a bind a human typed on any of the three
/// platforms. What is read here is a Unix `PATH` entry, where a drive letter is
/// not a place and the root is the one thing a path can start from.
fn rooted(entry: &OsStr) -> bool {
    entry.as_encoded_bytes().first() == Some(&b'/')
}

/// Whether `path` is `directory` or somewhere under it, both read as the Unix
/// paths they are.
///
/// By hand rather than by [`Path::starts_with`] for the reason [`apart`] splits
/// by hand: these are Unix paths wherever they are being read, and the job that
/// asks what a Mac would compose is asking about paths written with forward
/// slashes on whatever platform the suite is running on.
fn within(path: &OsStr, directory: &OsStr) -> bool {
    let (path, directory) = (ending(path), ending(directory));

    path == directory
        || (path.starts_with(directory)
            && (directory == b"/" || path.get(directory.len()) == Some(&b'/')))
}

/// And whether two entries name the one directory, which is the same reading
/// with neither of them holding the other.
fn same(one: &OsStr, other: &OsStr) -> bool {
    ending(one) == ending(other)
}

/// A path as the two comparisons above read one: with the trailing separators
/// off it, so that an entry written `/usr/bin/` and one written `/usr/bin` are
/// the one directory. The root keeps its own, having nothing else.
fn ending(path: &OsStr) -> &[u8] {
    let mut bytes = path.as_encoded_bytes();

    while bytes.len() > 1 && bytes.ends_with(b"/") {
        bytes = &bytes[..bytes.len() - 1];
    }

    bytes
}

/// And the entries put back together as the one value a session is handed.
///
/// By hand for [`apart`]'s reason, and on the same guarantee: an `OsStr`'s
/// encoding is self-synchronising, so pieces a split on an ASCII byte handed
/// back join on one too.
fn joined(entries: &[&OsStr]) -> OsString {
    let mut path = OsString::new();

    for entry in entries {
        if !path.is_empty() {
            path.push(":");
        }

        path.push(entry);
    }

    path
}

/// And what [`composed`] comes to on Windows: the directories Verkstead
/// installed into, and then the `PATH` the server was started with exactly as
/// it stands.
///
/// Its own function rather than a fall-through, because the separator is that
/// platform's own and there is nothing else to do: no floor to put underneath,
/// no entry to drop and nothing to deduplicate — a name found twice on a
/// Windows `PATH` is found in whichever directory was granted, and the grant is
/// what decides there.
fn windows_path(session: &[PathBuf], servers: &OsStr) -> OsString {
    let mut path = OsString::new();

    for directory in session {
        if !path.is_empty() {
            path.push(";");
        }

        path.push(directory);
    }

    // An empty entry means the working directory on that platform too, so a
    // server started with no `PATH` at all is one these lead and nothing
    // follows.
    if !servers.is_empty() {
        if !path.is_empty() {
            path.push(";");
        }

        path.push(servers);
    }

    path
}

/// The directories of `path` a session has to be *granted* rather than merely
/// told about: the entries under `home`, which is the home of whoever is
/// running the server.
///
/// A directory on a session's `PATH` is worth nothing unless a session can read
/// it, and the two Unixes both start from nothing. On Linux `~` inside is an
/// empty directory of Verkstead's own with the account mounted into it, and
/// what is not bound is not there at all; a Mac's policy denies by default, and
/// what is not allowed is refused. So a harness installed the vendor's way into
/// `~/.local/bin` is a name a session finds nothing at until this says
/// otherwise — see [`reaching`], which is where each of these becomes a
/// read-only grant like any other, and which both the sandboxes that hand out
/// a composed `PATH` go through.
///
/// **Read-only, and per-user directories the `PATH` itself named.** That is the
/// whole of the hole: nothing outside the home becomes reachable, an entry
/// [`composed`] dropped was never on this list to begin with, and a session
/// that could write into the human's own install would be a session that could
/// rewrite the harness the next one runs.
///
/// **Strictly under the home**, which is the rule rather than a nicety and is
/// the one the Windows boundary already reads a `PATH` by — see
/// [`granting::entries`]. An entry that *is* the home would otherwise grant the
/// human's whole account read-only, and the account is the one thing a boundary
/// is about.
///
/// **A directory that is not there is skipped rather than refused.** A stale
/// entry in somebody's shell profile is not a reason a session cannot start,
/// and on Linux a bind of a path with nothing behind it is a sandbox that will
/// not start at all.
///
/// **Nothing at all on Windows**, where the same rule is the boundary's own
/// rather than the description's: an entry is written on each `PATH` directory
/// under the human's profile as the boundary is written, out of the same
/// description and against the same home — see [`granting::entries`]. One rule,
/// said where each platform's boundary can hear it.
pub(crate) fn per_user(platform: Platform, path: &OsStr, home: &Path) -> Vec<PathBuf> {
    match platform {
        Platform::Windows => Vec::new(),
        Platform::Linux | Platform::MacOs => apart(path)
            .filter(|entry| beneath(entry, home.as_os_str()))
            .map(PathBuf::from)
            .filter(|directory| directory.is_dir())
            .collect(),
    }
}

/// Whether `path` is somewhere *under* `directory` rather than the directory
/// itself — [`within`] less the one case that would hand over a whole home.
fn beneath(path: &OsStr, directory: &OsStr) -> bool {
    within(path, directory) && !same(path, directory)
}

/// Whether a session could reach `path` at all, which is the one question a
/// `PATH` entry is kept by and a followed link's target is found by.
///
/// Two ways to be reachable and no third. **Strictly under the home of whoever
/// runs the server**, where a grant of Verkstead's own is what puts it inside —
/// see [`per_user`] for the `PATH`'s own entries and [`installs`] for the
/// directories a program's links land in, which are the two things that make
/// this true rather than merely hoped. Or **under the platform's own floor**,
/// which is the system every sandbox holds already — see [`system`].
///
/// Nothing else, and that is the boundary rather than a shortcut: a path this
/// says nothing of is a path a session opens and finds absent, so a `PATH`
/// entry naming one is worth nothing and a link leading to one is a program
/// that would fail to exec.
///
/// **Strictly, on the home's side, because that is what the two grants are.**
/// Neither [`per_user`] nor [`holding`] will hand over a home itself — an entry
/// that *is* one would grant the human's whole account read-only — so a path
/// this said was reachable on the home's own account would be a `PATH` entry
/// kept and never bound, and a name found in it that no session could then run.
/// One rule read the one way by the three that ask it: [`beneath`] here as
/// there.
///
/// The floor's side stays [`within`], and for the same reason turned around: a
/// `PATH` entry that *is* `/usr` is a directory bound whole, so a session
/// really does reach it.
fn reachable(platform: Platform, path: &OsStr, home: Option<&Path>) -> bool {
    home.is_some_and(|home| beneath(path, home.as_os_str()))
        || system(platform)
            .iter()
            .any(|directory| within(path, OsStr::new(directory)))
}

/// Whether a session on `platform` reaches `path` through the platform's own
/// floor alone — [`reachable`] asked with no home, which is what a program
/// installed on the machine rather than granted by Verkstead is reached by.
///
/// **Public for the proofs' sake.** `tests/suite/package_stores.rs` runs real package
/// managers by their host path *inside* a Sandbox, and a tool on the `PATH`
/// that resolves outside [`SYSTEM`] is one the shell in there reports as
/// absent — so the proof fails on `not found` where it meant to skip. The CI
/// job that installs those tools asks the same question of each of them with
/// `readlink -f`; this is so the suite can ask it wherever it runs, rather than
/// against a second copy of the floor written out beside it.
///
/// No home, and that is the answer rather than a simplification: the homes a
/// session is granted are the one the server runs as and the Profile's account,
/// and neither of them is where anybody installs a package manager.
pub fn reaches(platform: Platform, path: &Path) -> bool {
    reachable(platform, path.as_os_str(), None)
}

/// The system directories a session on `platform` holds read-only — [`SYSTEM`]
/// asked of a platform rather than of the build, the way every other arm here
/// is a value rather than a `cfg`.
///
/// Nothing at all on Windows, where no directory is bound and reach is decided
/// by a grant written on the real path instead — which is why the two callers
/// return before ever asking this with one.
fn system(platform: Platform) -> &'static [&'static str] {
    match platform {
        Platform::Linux => LINUX_SYSTEM,
        Platform::MacOs => APPLE_SYSTEM,
        Platform::Windows => &[],
    }
}

/// Every program a session is launched as or reaches for by name: the
/// built-in harnesses, then `git` and `gh`.
///
/// **One list, and it is every name the wizard has a row for** — see
/// [`crate::onboarding`], whose rows are drawn from the same names and whose
/// probe is [`opened`] below, so a row and a session cannot come to disagree
/// about which file a name is. Adding a name here is the whole of extending the
/// rule: it is resolved on a session's `PATH`, followed into whatever install
/// it links into, and granted where that install is the human's own.
///
/// The harness names are [`crate::harness::binaries`] rather than written
/// again, because what a row is about is the program a session of that type is
/// launched as — a plugin harness's read off its manifest.
pub(crate) fn programs() -> Vec<&'static str> {
    let mut programs = crate::harness::binaries();
    programs.extend([GIT, GH]);
    programs
}

/// The two names on that list that are nobody's harness: the one every session
/// works with and the one it opens a pull request with.
pub(crate) const GIT: &str = "git";
pub(crate) const GH: &str = "gh";

/// Where `program` really is for a session: the file a session would run, or —
/// where there is none — where the name was seen instead.
///
/// **The whole answer, because *absent* is four different things.** A name
/// nothing on the machine has is somebody's install to do; a name on the
/// server's own `PATH` in a directory a session's is not composed with is a
/// shell profile and a restart; a link into somewhere no sandbox binds is an
/// install to move; and a `claude` that is the desktop app is Claude Code
/// already on the machine with no CLI on the end of its name. The wizard says
/// which of the four a row is — see [`crate::onboarding`], which is the caller
/// that wants more than *found* — and [`opened`] beside this is the same walk
/// asked what a grant is made of.
///
/// **A name that is a link is followed, and where it lands has to be somewhere
/// a session can reach** — see [`reachable`], the same question a `PATH` entry
/// is kept by. Claude's native installer leaves `~/.local/bin/claude` a link
/// into `~/.local/share/claude/versions/`, which is under the home and is
/// granted on the program's account — see [`installs`]. A link into
/// `/opt/claude` is [`Standing::Leading`] and one that leads nowhere at all is
/// [`Standing::Dangling`]: a session given either would find a path with
/// nothing behind it, so neither is found.
///
/// **A name that resolves to a file where it stands is found as it is.** The
/// entry it was found in is one [`composed`] already kept, which is that same
/// question asked of the directory, so there is nothing left to ask of the
/// file.
///
/// **And the search goes on past one that lands nowhere**, rather than stopping
/// at the first entry holding the name. That is what a session's own `execvp`
/// does: a link with nothing behind it is `ENOENT`, and `ENOENT` is what makes
/// a `PATH` search a search. So a stale link in `~/.local/bin` leaves the
/// distribution's own `claude` further down the list still found — which is
/// [`on_the_path`]'s walk with one more thing asked of each candidate, and is
/// why this does not simply call it. What the walk passed over is what is said
/// when nothing further answers, the first such entry rather than the last:
/// where a session looks is what somebody is going to go and look at.
///
/// **`servers` is the `PATH` the server itself was started with**, and it is
/// read only once nothing on a session's own answered — see [`beyond`]. `None`
/// where the caller is not asking that question, which is every caller but the
/// wizard: a grant is made for a program a session can run.
///
/// **Windows follows nothing here.** What a session reaches on that platform is
/// granted on the real path rather than bound, and what a name means there is
/// `%PATHEXT%`'s — see [`on_the_path`], which is the whole of the resolving
/// there. A session's `PATH` is the server's own besides, so there is no entry
/// for a name to be seen beyond.
///
/// **And it is the platform the desktop app is on**, which is the one shape a
/// name resolving to a real file is still not a harness — see [`desktop_app`],
/// which is that whole question and is `stat`s and path reading.
///
/// Blocks: a handful of `stat` calls, and a `readlink` per hop.
pub(crate) fn standing(
    platform: Platform,
    program: &str,
    path: Option<&OsStr>,
    servers: Option<&OsStr>,
    pathext: Option<&OsStr>,
    home: Option<&Path>,
) -> Standing {
    if platform == Platform::Windows {
        return match on_the_path(platform, program, path, pathext) {
            Some(at) if desktop_app(platform, program, &at) => Standing::Desktop { at },
            Some(at) => Standing::Found {
                landed: at.clone(),
                at,
                through: Vec::new(),
            },
            None => Standing::Nowhere,
        };
    }

    // What the walk passed over, kept in case nothing further answers.
    let mut passed: Option<Standing> = None;

    for entry in path.into_iter().flat_map(apart) {
        let at = Path::new(entry).join(program);

        match landing(&at) {
            // Nothing of that name here: the next entry is where the search
            // goes, exactly as an `execvp` would.
            Landing::Nothing => {}

            // A file where it stands, which is nothing further to ask: the
            // entry it was found in is one the composing already kept.
            Landing::File { landed, through } if landed == at => {
                return Standing::Found {
                    at,
                    landed,
                    through,
                };
            }

            Landing::File { landed, through } => {
                // Every hop is a path a session opens, so every hop has to be
                // one a session can reach: a chain whose middle link sits
                // somewhere no sandbox binds fails to exec exactly as one whose
                // end does. The first out of reach is what is said about it,
                // that being where the trail goes cold.
                let out_of_reach = through
                    .iter()
                    .chain(std::iter::once(&landed))
                    .find(|opened| !reachable(platform, opened.as_os_str(), home))
                    .cloned();

                match out_of_reach {
                    None => {
                        return Standing::Found {
                            at,
                            landed,
                            through,
                        };
                    }
                    Some(target) => {
                        passed.get_or_insert(Standing::Leading { at, target });
                    }
                }
            }

            Landing::Dangling => {
                passed.get_or_insert(Standing::Dangling { at });
            }
        }
    }

    passed.unwrap_or_else(|| beyond(program, path, servers))
}

/// Where `program` stands for a session, which is one of five things and not
/// simply there or not — see [`standing`], the one thing that says which.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Standing {
    /// A session finds it: the entry the name resolved to, and the file the
    /// links from it land on — the same path where the name is no link.
    Found {
        /// Where the name resolved, on a `PATH` entry a session gets.
        at: PathBuf,

        /// And the file that is really run, which is what a grant is made of
        /// and what a version number is read off.
        landed: PathBuf,

        /// And every link's target walked through on the way between the two,
        /// `at` and `landed` neither of them among it — empty on all but a
        /// chain of more than one link. See [`Landing::File`], whose own field
        /// this is, and [`installs`], which grants each of these a directory
        /// the way it grants `landed` one.
        ///
        /// Nothing the wizard draws: what a row says is where the name resolved
        /// and what it runs, and the hops between are a fact about what a
        /// session must be able to open rather than about which program it got.
        through: Vec<PathBuf>,
    },

    /// The name is on the `PATH` the *server* was started with, in a directory
    /// the composing dropped: an `/opt/foo/bin`, or one of the `/mnt/c/…`
    /// entries WSL appends. The program is installed and no session is told
    /// about the directory it is in.
    Beyond { at: PathBuf },

    /// The name is where a session looks and is a link into somewhere a session
    /// cannot reach — an install under `/opt` that no sandbox binds.
    Leading { at: PathBuf, target: PathBuf },

    /// And a link with nothing at the end of it, which is what an uninstall
    /// leaves behind.
    Dangling { at: PathBuf },

    /// The name is where a session looks and the file there is Claude Code's
    /// **desktop app** rather than its CLI — see [`desktop_app`], which is the
    /// two shapes that say so.
    ///
    /// A file that really is there and really would run, which is what makes
    /// this worth a variant of its own: a session handed it printed nothing and
    /// exited, and nothing anywhere said why. The desktop app includes Claude
    /// Code and has no CLI on the end of that name, so what to do about it is
    /// to install the CLI beside it.
    Desktop { at: PathBuf },

    /// On no `PATH` at all: there is nothing to say about it but that it is not
    /// there.
    Nowhere,
}

/// Whether the file `at`, resolved for `program`, is a **desktop app** rather
/// than the command-line tool a session is launched as.
///
/// The harness the name belongs to is what answers — see
/// [`crate::harness::Harness::desktop_app`] — and Claude Code's is the one
/// that has one. A name that is no harness's, `git` and `gh`, is never one.
fn desktop_app(platform: Platform, program: &str, at: &Path) -> bool {
    crate::harness::every()
        .any(|(_, harness)| harness.binary() == program && harness.desktop_app(platform, at))
}

/// Where `program` was seen on the `PATH` the server itself was started with,
/// in a directory a session's own does not hold.
///
/// The last thing [`standing`] asks, and only because *absent* on its own sends
/// somebody to install what they have already got. What a session gets is
/// [`composed`] out of this list, and the entries it dropped are the ones a
/// session could not reach — so a `claude` in one of them is a program on this
/// machine that no session can open, and saying where it is, is saying what to
/// do about it.
///
/// **The entries a session's `PATH` already holds are skipped**, they having
/// been walked already: what is left is what the composing took out.
fn beyond(program: &str, path: Option<&OsStr>, servers: Option<&OsStr>) -> Standing {
    let held = |entry: &OsStr| {
        path.into_iter()
            .flat_map(apart)
            .any(|kept| same(kept, entry))
    };

    servers
        .into_iter()
        .flat_map(apart)
        .filter(|entry| !held(entry))
        .map(|entry| Path::new(entry).join(program))
        .find(|at| matches!(landing(at), Landing::File { .. }))
        .map_or(Standing::Nowhere, |at| Standing::Beyond { at })
}

/// Every file a session opens to run `program`, in the order it opens them —
/// each link's target on the way, and the file at the end of them last. Empty
/// where a session would not find it at all: [`standing`] asked the shorter
/// question.
///
/// The one every caller that is making a grant asks — see [`installs`] — a
/// directory being bound for a program a session runs rather than for one it
/// was going to be told about.
///
/// **The whole chain rather than the file at the end of it.** A chain of links
/// is resolved by whoever runs the program, so a link in the middle of one is a
/// path a session opens exactly as the file at the end is: a session granted
/// the file and not the link that points at it finds an `ENOENT` where a
/// harness was, however plainly the two ends are there. The name a session
/// resolved is not among these — the directory *it* is in is a `PATH` entry,
/// which is [`per_user`]'s to grant.
pub(crate) fn opened(
    platform: Platform,
    program: &str,
    path: Option<&OsStr>,
    pathext: Option<&OsStr>,
    home: Option<&Path>,
) -> Vec<PathBuf> {
    match standing(platform, program, path, None, pathext, home) {
        Standing::Found {
            landed,
            mut through,
            ..
        } => {
            through.push(landed);

            through
        }
        _ => Vec::new(),
    }
}

/// What `program` is at the end of its symlink chain: a file, a chain with
/// nothing at the end of it, or no such name at all.
///
/// The three rather than an `Option`, because the middle one is what a row has
/// something to say about — a `~/.local/bin/claude` left behind by an install
/// that has gone is not the same thing as a machine with no Claude Code on it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Landing {
    /// No such name: no link and no file.
    Nothing,

    /// A file, at the end of a chain of none or more links.
    File {
        /// The file itself.
        landed: PathBuf,

        /// And every link's target on the way to it, in the order they were
        /// followed, `landed` not among them — empty where the name was a file
        /// where it stood, and empty again where one link was the whole of it.
        ///
        /// **What a session has to be able to open besides the file.** A chain
        /// is resolved by whoever runs the program rather than by whoever found
        /// it, so a middle link is a path a session opens exactly as the file at
        /// the end is: a session given the two ends and not the middle finds an
        /// `ENOENT` where a harness was. See [`installs`], which grants the
        /// directory each of these sits in.
        through: Vec<PathBuf>,
    },

    /// A chain of links with nothing at the end of it — or one that never ends,
    /// which is the same thing to whoever tries to run it.
    Dangling,
}

/// Following that chain, the way the kernel follows one.
///
/// The chain rather than [`std::fs::canonicalize`], which would resolve every
/// directory above the file as well: what is being followed is the link an
/// installer left, and a home reached through a symlink of the machine's own —
/// which is every Mac's `/var` and every temporary directory under it — would
/// otherwise come back spelled a way the home it is measured against is not.
///
/// A relative target is read against the directory the link is in, the way the
/// kernel reads one, and [`HOPS`] is where a chain that never ends stops.
///
/// **What that join comes to is normalised before anything reads it** — see
/// [`normalised`]. A target of `../../opt/claude/claude` joined onto
/// `~/bin` spells a path that begins with the home and ends up outside it, and
/// what asks whether a target is under the home is [`within`], which compares
/// the name rather than the place. So the `..` comes out here, where the join
/// that put it in is: an unnormalised name would be read as the human's own and
/// bound on that account, which is the one thing nothing outside the home is to
/// be.
fn landing(program: &Path) -> Landing {
    let mut at = program.to_owned();

    // Every target walked through on the way, the one landed on taken off the
    // end below: what a session opens to reach the file is the file and each of
    // these — see [`Landing::File`].
    let mut through: Vec<PathBuf> = Vec::new();

    for hop in 0..HOPS {
        let Ok(target) = std::fs::read_link(&at) else {
            // Not a link, which is the end of the chain: a file is what was
            // being looked for, and anything else is a name with nothing
            // runnable at it — nothing at all where no link was followed to get
            // here, and a chain that led nowhere where one was.
            return match (at.is_file(), hop) {
                (true, _) => {
                    through.pop();

                    Landing::File {
                        landed: at,
                        through,
                    }
                }
                (false, 0) => Landing::Nothing,
                (false, _) => Landing::Dangling,
            };
        };

        at = match (target.is_absolute(), at.parent()) {
            (true, _) => normalised(&target),
            (false, Some(directory)) => normalised(&directory.join(target)),
            (false, None) => return Landing::Dangling,
        };

        through.push(at.clone());
    }

    Landing::Dangling
}

/// `path` with the `.` and `..` written in it taken out of the name.
///
/// What a link's target is spelled as, once it has been joined onto the
/// directory the link sits in — see [`landing`], the one caller. A `..` is the
/// ordinary way an installer writes a target, `npm` leaving
/// `~/.npm-global/bin/opencode` pointing at `../lib/node_modules/…`, and the name
/// that join makes is what [`within`] and [`beneath`] are then asked about.
/// Those two read the name rather than the place, so a `..` in it is a path
/// that reads as under one directory and is under another.
///
/// **The name and not the machine**, which is [`landing`]'s own rule and the
/// reason [`std::fs::canonicalize`] is no part of this: what a target has to be
/// measured against is a home spelled the way the server was told it, and
/// resolving the directories above the file would spell it the other way. What
/// that costs is a `..` climbing out through a directory that is itself a link,
/// where the kernel would land somewhere else than the name says — a path
/// nothing here has ever followed, every directory on this walk being one an
/// installer wrote rather than one a session opens.
///
/// A `..` at the root stays at the root, having nowhere above it to go, which
/// is what the kernel does with one.
fn normalised(path: &Path) -> PathBuf {
    let mut normalised = PathBuf::new();

    for piece in path.components() {
        match piece {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalised.pop();
            }
            piece => normalised.push(piece),
        }
    }

    normalised
}

/// How many links are followed before a chain is one nothing is at the end of.
///
/// The kernel's own limit, so that what this gives up on is what an `exec`
/// would have given up on: a chain longer than this is `ELOOP` to whoever runs
/// the program, which is a program that is not there.
const HOPS: usize = 40;

/// The directories a session has to be granted on a *program's* account: for
/// every name on [`programs`], the directory holding each file that name is
/// opened through, where that is under the home of whoever runs the server.
///
/// [`per_user`]'s sibling and the other half of the same hole. That one grants
/// the directories a session's `PATH` names, which is `~/.local/bin`; this one
/// grants what the program in there is a link *into*, which for Claude's native
/// install is `~/.local/share/claude/versions/X` — a directory no `PATH` names
/// and one a session without it finds a dangling link at.
///
/// **Every hop of the chain and not only the end of it** — see [`opened`],
/// which is what walks one. A link is resolved by whoever runs the program, so
/// a chain of two needs the directory the middle link sits in as much as it
/// needs the one holding the file: a session granted the two ends and not the
/// middle would find an `ENOENT` where the wizard's row said a harness was, the
/// row having probed out here where the whole chain is there.
///
/// **The directory holding each file and nothing above it.** A version's own
/// directory rather than the versions directory it is in, and an install's own
/// rather than the `~/.local/share` half the machine keeps everything else in
/// too: what a session needs is the file it runs and what sits beside it.
///
/// **Read-only, strictly under the home, and only what [`opened`] found.** A
/// chain leading anywhere else is not on this list at all — [`standing`] finds
/// no such name in the first place, whichever hop of it left the home — which
/// is what keeps the hole where [`per_user`] left it: nothing outside the home
/// is bound on a link's account. A directory the `PATH` itself already names is
/// not on it either: that one is [`per_user`]'s, and a path said twice in a
/// description is a path said once.
///
/// **Nothing at all on Windows**, for [`per_user`]'s reason: the same rule is
/// the boundary's own there, written on the real path as the boundary is.
pub(crate) fn installs(platform: Platform, path: &OsStr, home: &Path) -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = Vec::new();

    if platform == Platform::Windows {
        return directories;
    }

    // And every harness a plugin declares, followed as the built-ins are.
    let plugged = crate::harness::plugged_binaries();

    for program in programs().iter().chain(plugged.iter()) {
        for landed in opened(platform, program, Some(path), None, Some(home)) {
            let Some(directory) = holding(&landed, home) else {
                continue;
            };

            if !apart(path).any(|entry| same(entry, directory.as_os_str()))
                && !directories.contains(&directory)
            {
                directories.push(directory);
            }
        }
    }

    directories
}

/// The directory holding `landed` where that is a directory to grant: strictly
/// under `home`, for [`per_user`]'s reason — a file the human keeps in their
/// home itself would otherwise grant their whole account read-only.
///
/// `None` where it is anywhere else, which is a file a session reaches through
/// the floor already or not at all.
fn holding(landed: &Path, home: &Path) -> Option<PathBuf> {
    let directory = landed.parent()?;

    beneath(directory.as_os_str(), home.as_os_str()).then(|| directory.to_owned())
}

/// Everything `path` names that a sandbox has to be *told* about as well as
/// hand out, put on `surface` read-only: the per-user entries of the list
/// itself, and the installs the programs on it link into — see [`per_user`] and
/// [`installs`], which are the two halves and where each one's rule and bounds
/// are.
///
/// **Said once because two sandboxes hand out the same `PATH`.** A session's is
/// one and the compile server outside every session is the other — see
/// [`Sandbox::surface`] and [`crate::build_cache::BuildCache::compiling`] — and
/// both are given [`path`]'s answer, which leads with the human's own
/// directories. A list handed out without these is a sandbox told to look in
/// directories that are not inside it, which is not what either of them means
/// by a `PATH`.
///
/// **The `PATH` that was handed out rather than one composed again beside it.**
/// Both callers read the one value into this and set the same one on the
/// environment, because what a sandbox is granted has to be the directories it
/// was told about: two composings would be two answers to the one question.
///
/// **Where in the description it goes is the caller's**, the order being what a
/// description says — see [`Surface`]. Both put it after the empty HOME, that
/// directory being one these sit under on a Linux machine, and ahead of
/// whatever each of them says later.
pub(crate) fn reaching(platform: Platform, path: &OsStr, home: &Path, surface: &mut Surface) {
    for directory in per_user(platform, path, home) {
        surface.own(directory, Reach::ReadOnly);
    }

    for directory in installs(platform, path, home) {
        surface.own(directory, Reach::ReadOnly);
    }

    if let Some(toolchains) = toolchains(platform, path, home) {
        // The installation's rather than this boundary's — see
        // [`Surface::standing`]. It is the biggest tree anything here grants
        // and the one least about which Conversation is running: the same
        // read-only reach on the same rustup home for every session and the
        // Compile Server alike.
        surface
            .own(&toolchains, Reach::ReadOnly)
            .standing(toolchains);
    }
}

/// What a `rustup` on the `PATH` is the front of: the rustup home of whoever
/// runs the server, where there is one to grant.
///
/// **[`reaching`]'s third half, and the one that is not a directory the list
/// names.** `~/.cargo/bin/rustc` is not a compiler — it is a rustup shim, which
/// reads a settings file under the rustup home to decide which toolchain to run
/// and then runs a `rustc` out of that toolchain. Neither the settings file nor
/// the toolchain is under any directory the `PATH` holds, so a sandbox granted
/// the shim and not the install is one where `rustc --version` answers *rustup
/// could not choose a version of rustc to run*. Which is what a Windows session
/// answered, and the compile server behind it: on that platform there is no
/// floor of the machine's own for a toolchain to be on, so this is the whole of
/// how a session finds one.
///
/// **And it is told as well as granted.** The other two halves are directories
/// a `PATH` already names, so a sandbox that can open them is a sandbox that
/// finds them; this one is found through `%USERPROFILE%` — and a sandbox's
/// profile is a fresh directory of the Conversation's own, which is the very
/// thing that makes rustup look in the wrong place. So each caller sets
/// `RUSTUP_HOME` to what this answers, and the answer is worked out here for
/// both — see [`Sandbox::surface`] and `build_cache::compile_server`.
///
/// **`RUSTUP_HOME` where the machine says one, and `~/.rustup` where it does
/// not**, which is rustup's own rule read off the environment the server was
/// started with — and the two are bounded differently, because they are found
/// differently. A variable is the machine naming one directory on purpose, so
/// what it names is granted wherever it is; the fallback is a guess, so it is
/// taken only strictly under the home, which is [`per_user`]'s bound and is
/// there for its reason.
///
/// **Only where rustup is on the `PATH` that was handed out**, and only for a
/// directory that is really there. A machine whose toolchain is on the
/// platform's own floor, which is every nix machine, has no rustup on the list
/// and is granted nothing here.
///
/// **And the whole of it rather than the toolchain in use**, which is a real
/// cost: an entry on this directory is one Windows propagates through every
/// file of every toolchain under it, and a rustup home is gigabytes. Paid once
/// per Conversation — a grant already there is left alone — and the narrower
/// answer would be Verkstead reading rustup's settings file to work out which
/// toolchain a checkout will pick, which is rustup's business and not this
/// module's.
pub(crate) fn toolchains(platform: Platform, path: &OsStr, home: &Path) -> Option<PathBuf> {
    on_the_path(
        platform,
        RUSTUP,
        Some(path),
        std::env::var_os("PATHEXT").as_deref(),
    )?;

    let rustup = match std::env::var_os(RUSTUP_HOME) {
        Some(said) if Path::new(&said).is_absolute() => PathBuf::from(said),

        // The guess, which is inside the home because it is composed out of it:
        // the bound is in the arithmetic rather than in a check after it.
        _ => home.join(RUSTUP_INSIDE_HOME),
    };

    rustup.is_dir().then_some(rustup)
}

/// The program on a `PATH` that says a machine's Rust is rustup's.
const RUSTUP: &str = "rustup";

/// What it keeps its toolchains and its settings under, said by the machine.
pub(crate) const RUSTUP_HOME: &str = "RUSTUP_HOME";

/// And where that is where the machine says nothing, which is rustup's own
/// default.
const RUSTUP_INSIDE_HOME: &str = ".rustup";

/// Where the `gh` extension a stack is synced with is on `path`, as the real
/// file rather than the link the machine's profile holds — `None` where a
/// session on `platform` would not be given one.
///
/// **[`toolchains`]'s shape, for the same reason and with one difference.**
/// Both are a tool a session reaches that the `PATH` alone does not deliver:
/// rustup's shim needs the home behind it, and `gh` needs its extension
/// *inside* the home it runs under. The difference is that `gh` has no variable
/// naming one — `GH_DATA_DIR` is not honoured and a name on the `PATH` is not
/// found — so telling a session where it is means **placing** it there. See
/// [`gh_stack_inside`], which is the place, and [`Sandbox::surface`], which
/// binds the file into it.
///
/// **Canonicalised, because what the `PATH` holds is a link.** On a nix machine
/// `/run/current-system/sw/bin/gh-stack` is a symbolic link into the store, and
/// a read-only bind of a link is a link inside pointing at a store path the
/// session has not been granted. The real file is what is bound, and the store
/// is already inside.
///
/// **Linux only, for now.** A session starts with an empty profile on all three
/// platforms, so all three have the gap; the two that do not answer here are
/// the two whose rendering is a different job — a Mac renders
/// [`Access::Elsewhere`] through [`seatbelt`] rather than as a bind, and a
/// Windows profile keeps extensions under `LOCALAPPDATA\GitHub CLI` rather than
/// under the home. They are a follow-up rather than half an answer here, and
/// the rule lives in this one function so that what the check asks and what a
/// session is given cannot come to disagree — see [`crate::stacks::missing`],
/// which is the other caller.
///
/// **Reachable from outside this module** for the reason [`on_the_path`] is:
/// what this answers is what a session is *given*, and a suite asking what a
/// session finds in its HOME has to know whether this machine has one to give
/// — see `tests/suite/sandbox.rs`.
///
/// Blocks: it is a handful of `stat` calls.
pub fn stack_extension(platform: Platform, path: &OsStr) -> Option<PathBuf> {
    if platform != Platform::Linux {
        return None;
    }

    let found = on_the_path(
        platform,
        GH_STACK,
        Some(path),
        std::env::var_os("PATHEXT").as_deref(),
    )?;

    found.canonicalize().ok()
}

/// Where `gh` looks for that extension under a data directory:
/// `<data>/gh/extensions/gh-stack/gh-stack`, which is `~/.local/share` on this
/// platform unless `XDG_DATA_HOME` says otherwise.
///
/// **One arithmetic for both callers**, because the place is the whole of what
/// is being agreed on: a session is given the file here under its own home, and
/// the check lays it out here under a directory of its own to ask `gh` about —
/// see [`crate::stacks::missing`]. Two spellings would be a check answering
/// about a path no session has.
///
/// **No `manifest.yml` beside it.** Without one `gh` reads the directory as a
/// local extension and runs the executable in it, which is the whole of what is
/// wanted: there is no install to record and nothing to upgrade.
pub(crate) fn gh_stack_inside(data_home: &Path) -> PathBuf {
    data_home
        .join(GH_EXTENSIONS_UNDER_DATA)
        .join(GH_STACK)
        .join(GH_STACK)
}

/// The program on a `PATH` that is that extension, which is also the word a
/// human reads off a Notice saying a session would be given none — see
/// [`crate::stacks::PROGRAM`].
pub(crate) const GH_STACK: &str = "gh-stack";

/// And where `gh` keeps its extensions under a data directory.
const GH_EXTENSIONS_UNDER_DATA: &str = "gh/extensions";

/// The data directory under a home, which is where `gh` looks for an extension
/// when nothing says otherwise — see [`gh_stack_inside`].
pub(crate) const DATA_INSIDE_HOME: &str = ".local/share";

/// And the variable that moves it, which the check sets for the one `gh` it
/// runs and no session is ever handed.
///
/// **Never set for a session**, which is why it is named here and in
/// [`crate::stacks::missing`] and nowhere else: everything else under
/// `~/.local/share` is a session's own to write, and a session whose whole data
/// directory were the read-only one holding this file is a session whose every
/// XDG tool has nowhere to keep anything.
pub(crate) const XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// The home of whoever is running the server, as it was read at startup, or
/// `None` on a machine that names none.
///
/// [`started_with`]'s other half, reachable for the one caller that has no
/// Conversation to take a home off: the compile server is made once, outside
/// every session, where a session's description carries the same value by way
/// of [`Homes`] — see [`Sandbox::servers_home`]. One read either way, so the
/// two cannot come to disagree about whose home a `PATH` entry is under.
pub(crate) fn servers_home() -> Option<&'static Path> {
    started_with().home.as_deref()
}

/// Where `program` is on `path`, read the way `platform` reads a name, or
/// `None` where that platform would find it nowhere.
///
/// **What a name means is the platform's**, which is the whole of why this
/// takes one. A bare `git` is a file on the two Unixes and is nothing at all on
/// Windows, where what is installed is `git.exe` and what says so is `PATHEXT`
/// — so a walk of `PATH` alone would find a program on no Windows machine that
/// has one. That resolving is the open rendering's, which is where the rules
/// are written down: see [`open::found`].
///
/// **The `PATH` is a value rather than a read**, and that is what makes this
/// one function with two callers rather than two functions. The build cache
/// asks about the *server's* own environment, because what it is looking for is
/// a file to bind into a sandbox; the onboarding probes ask about
/// [`machine_path`], because what they are looking for is what a session would
/// find. One question — *is this program there, by this platform's rules* — and
/// the caller says which `PATH` it is being asked of.
///
/// Blocks: it is a handful of `stat` calls.
pub(crate) fn on_the_path(
    platform: Platform,
    program: &str,
    path: Option<&OsStr>,
    pathext: Option<&OsStr>,
) -> Option<PathBuf> {
    match platform {
        Platform::Windows => open::found(OsStr::new(program), path, pathext),
        Platform::Linux | Platform::MacOs => apart(path?)
            .map(|dir| Path::new(dir).join(program))
            .find(|candidate| candidate.is_file()),
    }
}

/// The `PATH` a program the server runs itself is looked for over on a Mac —
/// `gh` for the GitHub plugin's declared tool, `tailscale` for
/// [`crate::remote`].
///
/// **The server's own `PATH` is not enough there.** The desktop app is started
/// from the Dock, and launchd hands it `/usr/bin:/bin:/usr/sbin:/sbin` and
/// nothing else, so a bare word run on it misses everything Homebrew put in
/// `/opt/homebrew/bin`. The floor a session gets — [`machine_path`] — is what
/// the human's tools are on, so it is what these are looked for over too.
#[derive(Debug, Clone)]
pub(crate) enum MacFloor {
    /// The machine's own, which is [`machine_path`] read at the moment of
    /// looking.
    Machine,

    /// This one, for the suites, so that what they find is what they put there.
    Stated(OsString),
}

impl MacFloor {
    /// Where `program` is on this floor, or `None` where it is nowhere on it.
    ///
    /// Blocks: it is a handful of `stat` calls.
    pub(crate) fn find(&self, program: &str) -> Option<PathBuf> {
        let floor = match self {
            MacFloor::Machine => Cow::Owned(machine_path(Platform::MacOs)),
            MacFloor::Stated(floor) => Cow::Borrowed(floor),
        };

        on_the_path(Platform::MacOs, program, Some(&floor), None)
    }
}

/// The directories a Unix `PATH` names, in the order they were written, with
/// the empty ones left out — an empty entry means the working directory, which
/// is not somewhere to go looking for a program.
///
/// Split by hand rather than by [`std::env::split_paths`], which splits on the
/// separator of whatever platform the *server* was compiled for: this is a Unix
/// value wherever it is being read, and the Windows job asking this arm what it
/// resolves is asking about one written with colons. The same reading
/// [`open::apart`] is of the same value on the other platform, and put back
/// together the same way — an `OsStr`'s encoding is self-synchronising, so a
/// split on an ASCII byte lands on a boundary.
fn apart(path: &OsStr) -> impl Iterator<Item = &OsStr> {
    path.as_encoded_bytes()
        .split(|byte| *byte == b':')
        .filter(|piece| !piece.is_empty())
        .map(|piece| unsafe { OsStr::from_encoded_bytes_unchecked(piece) })
}

/// What the server itself was started with, as far as a session's `PATH` goes:
/// its own `PATH`, and the home it is running under.
///
/// **Read once, at the first ask, and held for the rest of the run.** Every
/// answer about what a session can run is composed out of this — see
/// [`machine_path`], whose two callers are the sandbox builder and the
/// onboarding probes — and the wizard's whole rule is *present means a session
/// would find it*, which two readings of a `PATH` that had moved in between
/// could not both be. A human who changes their `PATH` restarts the server,
/// which is what the wizard's own instructions say.
///
/// **There is no `WINDOWS_PATH` beside [`LINUX_PATH`] and the Mac's two**, and
/// that is the decision rather than an omission. Those two are lists of where a
/// packaged system puts its tools, and they are worth writing down because a
/// session should reach the machine's own toolchain whatever the unit that
/// started the orchestrator was handed. A Windows machine has no such list:
/// where `git`, `node` and an agent live there is wherever their installers put
/// them and wherever the human added, which is written down in one place and
/// that place is the machine's `PATH`. So a session there gets that and nothing
/// beside it, behind Verkstead's own directory.
///
/// What it costs is a session's `PATH` being a fact about how the server was
/// launched, which is now what the two Unixes buy too — the whole point being
/// that the harness the human prefers is the one a session finds. What it does
/// not cost is reach: a directory on this list is somewhere a session looks for
/// a program rather than somewhere it may read, and only those under the
/// server's own home are made readable — see [`granting::entries`], which is
/// where that rule is on the platform that already had it.
///
/// The home beside it because that is what the rule above is measured against,
/// and because it is the one other thing about the server's environment a
/// composed `PATH` turns on: read here rather than off [`Homes`] so that the
/// two callers share the one read, and read the platform's own way — see
/// [`crate::platform::home_dir`].
fn started_with() -> &'static StartedWith {
    static STARTED_WITH: std::sync::OnceLock<StartedWith> = std::sync::OnceLock::new();

    STARTED_WITH.get_or_init(|| StartedWith {
        path: std::env::var_os(PATH).unwrap_or_default(),
        home: crate::platform::home_dir(
            Platform::HERE,
            &crate::platform::Environment::of_the_process(),
        ),
    })
}

/// The two values that read is of — see [`started_with`], the one thing that
/// makes one.
#[derive(Debug)]
struct StartedWith {
    /// `PATH`, as the server was handed it.
    path: OsString,

    /// And the home of whoever is running the server, or `None` on a machine
    /// that names none — which is a machine whose `PATH` keeps only what the
    /// platform floor holds, there being nowhere for a per-user entry to be
    /// under.
    home: Option<PathBuf>,
}

/// The name that read is under, which is the name a session's own is set under
/// too — see [`Sandbox::command`].
const PATH: &str = "PATH";

/// What that is on Linux: the system profile, then the Nix default profile,
/// then the paths a non-NixOS `/usr` would put things in.
///
/// `/usr/local/bin` among them because that is where the Debian family's
/// `npm install -g` lands a binary, and an agent installed from npm is one of
/// the shapes ADR-0016 says a machine may have its harness in: a session that
/// could not find one there would be a session refused for a program the human
/// had installed. Ahead of `/usr/bin`, which is the ordering every Unix reads a
/// local install by and the one [`APPLE_INSTALLS`] already has.
const LINUX_PATH: &str = "/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin:\
                          /usr/local/bin:/usr/bin:/bin";

/// And the first half of a Mac's, which has none of NixOS in it until somebody
/// installs one: the directories somebody's own installs land in, composed
/// ahead of whichever of the server's own entries [`APPLE_SYSTEM_PATH`] names
/// and behind every other one — see [`composed`], where that half is argued.
///
/// Homebrew's two prefixes — the Apple-silicon one and the Intel one, which is
/// under `/usr/local` — because a Mac used for development has its actual
/// toolchain there and Apple's own `/usr/bin` holds older copies of half of it.
/// `~/.local/bin` and `~/.cargo/bin` lead them and are not written here, being
/// the server's home joined with [`HOME_INSTALLS`] rather than paths any Mac
/// has.
const APPLE_INSTALLS: &str = "/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin";

/// And the second: the system, which is what is there on a Mac nobody has
/// touched, composed behind the server's own entries.
///
/// Then nix's, last and present at all: a Mac running nix-darwin has tools
/// under `/run/current-system/sw/bin` that exist nowhere else on it, and a Mac
/// without one has an entry on its `PATH` that resolves to nothing, which costs
/// a session nothing. So neither kind of machine is made to do without the
/// other's — see [`APPLE_SYSTEM`], which lets the same directory be reached.
const APPLE_SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin:\
                                 /run/current-system/sw/bin:\
                                 /nix/var/nix/profiles/default/bin";

/// And where somebody's own installs go under their home, which is the one
/// entry of the Mac floor that is composed rather than written.
///
/// Anthropic's installer puts `claude` here, as a link into a versions
/// directory beside it; xAI's and OpenCode's put theirs under the home too, and
/// an `npm --prefix ~/.local` puts anything else. A Mac app started from the
/// Dock has launchd's `PATH` and no line of anybody's shell profile in it, so
/// this is the one place a harness the human installed could be that no `PATH`
/// would ever name — see [`composed`], and ADR-0016's *Macs*, which is where
/// that is settled for this platform alone.
const LOCAL_INSTALL: &str = ".local/bin";

/// And where rustup puts the shims of the toolchain it installs, `cargo` and
/// `rustc` among them and `rustup` itself, which is the program
/// [`toolchains`] reads a machine's Rust as rustup's by.
///
/// On the Mac floor for [`LOCAL_INSTALL`]'s reason: rustup's installer puts it
/// on a `PATH` by writing a line into a shell profile, and launchd reads none,
/// so from the Dock a session found no `cargo` and was granted no toolchain.
/// Behind `.local/bin` and ahead of Homebrew's prefixes, which is where that
/// line puts it in a terminal: a Mac with Homebrew's `rust` as well as
/// rustup's is one where the human installed rustup to be the one used.
const RUSTUP_INSTALL: &str = ".cargo/bin";

/// The two of those, in the order they lead a Mac's floor.
const HOME_INSTALLS: [&str; 2] = [LOCAL_INSTALL, RUSTUP_INSTALL];

/// And what a session's `SHELL` is: the one path every platform this runs on is
/// certain to have a shell at.
///
/// The one thing about the environment with no arm of its own. `/bin/sh` is
/// NixOS's and a Mac's alike — Apple's is what reads `/private/var/select/sh`
/// on its way up, which is why that path is in [`APPLE_SYSTEM`] — so the answer
/// that was right for one machine is right for the other.
///
/// And on Windows it is a name nothing reads: what a program shelling out there
/// runs is `ComSpec` — see [`MACHINE_NAMES`], which is where that is said — and
/// the shell a human types into is the terminals' to name, exactly as it is on
/// the two Unixes. So this stays the one answer rather than growing an arm for
/// a platform that asks the question elsewhere.
///
/// What every sandbox says unless its maker says otherwise — see
/// [`Sandbox::shelled`], which is a Conversation's own terminal naming the shell
/// it is about to run instead.
pub(crate) const SHELL: &str = "/bin/sh";

/// The names a Windows session is told about the machine it is on, which are
/// the machine's own to say.
///
/// Nothing on that platform runs without the first four. `cmd.exe` with no
/// `SystemRoot` does not start; a program that looks for a system library
/// resolves it against `SystemDrive`; `ComSpec` is what anything shelling out
/// runs, and [`open`] is one of them — see that module, which runs a batch file
/// through it; and `PATHEXT` is half of what finding a program on this platform
/// means, which is the other thing that module reads.
///
/// **And then where the machine keeps its programs, which is the same fact
/// again.** A session told none of `ProgramFiles` and its family is one where
/// everything that resolves `%ProgramFiles%` resolves it to nothing: NuGet
/// looks for its fallback package folders under that directory, so a `.NET`
/// build there fails at the restore rather than at anything it was asked to do.
/// `ProgramW6432` and the three `CommonProgramFiles` spellings are the same
/// directories asked for by a program of the other word size, and
/// `ALLUSERSPROFILE` is `ProgramData` under the name it has been read by since
/// before it was called that — so a list holding some of them would be a tool
/// sending somebody back here for the rest.
///
/// **And the processor and the Windows directory**, which are the remaining
/// facts of the same kind: `windir` is `SystemRoot` under the name half the
/// world spells it by, and `OS` and the five `PROCESSOR_` and `NUMBER_OF_`
/// names are what a build script reads when it wants to know which machine it
/// is on. The module's own rule applied once rather than a name at a time —
/// facts about the machine, not choices a sandbox makes — so nothing that reads
/// one of them sends anybody back to this list.
///
/// **`PUBLIC` and `DriverData` are left out on purpose.** Both name a directory
/// the whole machine shares, and the stance a session's profile is built on is
/// that its directories are its own: what it caches, what it writes down and
/// what it throws away are under the profile this Conversation was given — see
/// [`windows_names`]. They are facts about the machine in the same sense every
/// name above is, and they are the one kind of fact this list does not carry.
///
/// Read off the server's own environment because that is what they are, and the
/// server runs inside the human's own logon, so it has every one of them. One
/// that is somehow unset is left unsaid rather than invented — a value guessed
/// here would be a wrong answer standing where a missing one would have said
/// which.
const MACHINE_NAMES: [&str; 19] = [
    "SystemRoot",
    "SystemDrive",
    "ComSpec",
    "PATHEXT",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "ProgramData",
    "ALLUSERSPROFILE",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "CommonProgramW6432",
    "windir",
    "OS",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    "PROCESSOR_IDENTIFIER",
    "PROCESSOR_LEVEL",
    "PROCESSOR_REVISION",
];

/// Where the halves of a Windows profile are under it, which is where Windows
/// itself puts them: the roaming application data, the local application data,
/// and the temporary directory inside the second.
const APP_DATA: &str = "AppData";
const ROAMING: &str = "Roaming";
const LOCAL: &str = "Local";
const TEMPORARY: &str = "Temp";

/// And where a Windows session writes a temporary file: that last one, inside
/// the profile the session was given.
///
/// **Inside rather than the machine's own**, which is the one place this
/// platform's answer parts company with the Mac's: a Mac session writes into
/// the `/tmp` everybody on the box shares, and there is nothing about a Windows
/// profile that has to be shared — `TEMP` is already a variable, so pointing it
/// inside costs nothing and what a session throws away is thrown away with the
/// profile.
///
/// **And one harness takes that variable at its word for a whole directory of
/// its own.** opencode keeps a scratch directory outside its home, and asking
/// it where gives a different answer on each of the three platforms — which is
/// what decides whether two sessions of two Profiles share one:
///
/// - **Linux**: `/tmp/opencode`, and they do not share it — a session's `/tmp`
///   is a mount namespace of its own, so that path is the session's.
/// - **Windows**: `%TEMP%\opencode`, and they do not share it either — there is
///   no namespace to hide behind, but this function points the variable inside
///   the profile, so a session given a home here was answered that directory
///   under its own. Measured on 2.4.2.
/// - **macOS**: `/private/tmp/opencode`, and **they do share it**. A Mac
///   session is given no `TMPDIR` at all and its `/tmp` is the one everybody on
///   the box has, so every session of every Profile is answered the same
///   directory. Measured on 2.4.1 and 2.4.2 both, with and without `TMPDIR`
///   set: opencode honours it where it is there — `TMPDIR=<home>/tmp` moved the
///   answer to `<home>/tmp/opencode` — so pointing it inside a Mac session's
///   home would close this the way the Windows arm closes it.
///
/// **What it holds today is nothing**, which is why that is written down rather
/// than acted on here: a full `opencode run` turn on 2.4.1 left
/// `/private/tmp/opencode` created and empty. So this is a hole in the promise
/// above rather than a leak through it, and the day opencode puts something
/// there it is one line — a Mac session told `TMPDIR` inside its home — rather
/// than a question to work out again.
///
/// Said in two places off this one function: it is what [`windows_names`] sets
/// the variable to, and what the description says a session is given somewhere
/// to write — see [`Access::Temporary`], which is what really makes it.
pub(crate) fn temporary_inside(home: &Path) -> PathBuf {
    let [_, local] = app_data_inside(home);

    local.join(TEMPORARY)
}

/// The two halves of a Windows profile, roaming first: where a program keeps
/// the settings that follow the account between machines, and where it keeps
/// the ones that stay on this one.
///
/// Said off one function because three things ask, and the third is why this
/// exists at all: [`windows_names`] points `APPDATA` and `LOCALAPPDATA` at
/// them, [`temporary_inside`] puts the temporary directory inside the second,
/// and [`windows_profile`] makes both — because a program that never reads
/// either variable still finds them.
///
/// **It asks the shell instead**, which resolves the profile's halves against
/// `USERPROFILE` and then refuses to answer at all for a directory that is not
/// really there: `SHGetKnownFolderPath` verifies a folder exists unless it is
/// told not to. So a profile whose roaming half was never made is one where
/// every program built on that call — an sccache reaching for its config file
/// among them — fails at the question rather than at anything it was asked to
/// do.
pub(crate) fn app_data_inside(home: &Path) -> [PathBuf; 2] {
    let app_data = home.join(APP_DATA);

    [app_data.join(ROAMING), app_data.join(LOCAL)]
}

/// And what a Windows profile is made of, which is what the description says a
/// session and the compile server alike are given: the two halves above, and
/// the temporary directory inside the second.
///
/// The profile itself is not in here. It is emptied rather than made — see
/// [`Access::Empty`] — and it is emptied before these, which is why whoever
/// says it says it first.
pub(crate) fn windows_profile(home: &Path) -> [Access; 3] {
    let [roaming, local] = app_data_inside(home);

    [
        Access::Empty(roaming),
        Access::Empty(local),
        // And no figure on it: what this platform makes of a temporary
        // directory is a directory on a disk, which is nothing a size in
        // memory would be about — see [`Access::Temporary`].
        Access::Temporary {
            path: temporary_inside(home),
            size: None,
        },
    ]
}

/// Everything a Windows session is told beyond what every session is told: the
/// profile it keeps its own things under, and the machine it is on.
///
/// **A Windows program does not read `HOME`.** What it reads is `USERPROFILE`
/// for the account's own directory, `APPDATA` and `LOCALAPPDATA` for the two
/// halves of where a program keeps its settings, and `TEMP` and `TMP` for
/// somewhere to write a file it will throw away. All five are pointed inside
/// the HOME this sandbox was given, so that all five follow it — which is what
/// makes the fresh profile fresh: what a session caches, what a tool writes
/// down and what either of them throws away are under a directory of this
/// Conversation's own, and none of it in the human's. `HOME` is said beside
/// them and not for Windows' sake: `git` and every agent that grew up on a Unix
/// read it, and a session's is the one this sandbox chose.
///
/// And then [`MACHINE_NAMES`], which are the machine's own to say.
pub(crate) fn windows_names(home: &Path) -> Vec<(&'static str, OsString)> {
    let [roaming, local] = app_data_inside(home);
    let temporary = temporary_inside(home);

    let mut named = vec![
        ("USERPROFILE", home.as_os_str().to_owned()),
        ("APPDATA", roaming.into_os_string()),
        ("LOCALAPPDATA", local.into_os_string()),
        ("TEMP", temporary.as_os_str().to_owned()),
        ("TMP", temporary.into_os_string()),
    ];

    named.extend(
        MACHINE_NAMES
            .into_iter()
            .filter_map(|name| Some((name, std::env::var_os(name)?))),
    );

    named
}

/// Every variable a Sandbox sets for itself, which is what a language
/// descriptor is refused for naming — see [`crate::languages`].
///
/// **The union of all three platforms', on every platform.** Windows tells a
/// session five names for its profile and nineteen for the machine that the two
/// Unixes have no equivalent of, and a `config.yaml` that loaded on a Mac and
/// broke the same install on a Windows box would be worse than a refusal the
/// installer sees wherever they wrote it.
///
/// Refused rather than quietly overridden, and not because the file is not the
/// installer's own — they can already open binds with it. What is being stopped
/// is the accident: a descriptor that replaced `PATH` would be a session that
/// cannot find `verkstead`, and one that replaced `HOME` would be a session
/// whose agent has no login. Either is a build cache entry breaking the thing it
/// was written to speed up.
///
/// Every name here is one of the `set` calls in the surface a session is
/// rendered onto, and
/// `the_open_rendering_hands_a_session_the_environment_it_was_described_with`
/// in the sandbox suite is what keeps the two lists in step: what that test
/// reads off a started process is every name a session is given, and it asks of
/// each one that it be refused here.
const SANDBOX_NAMES: &[&str] = &[
    "HOME",
    PATH,
    "SHELL",
    "TERM",
    "VERKSTEAD_SERVER",
    AGENT_TYPE,
    NIXOS_ENVIRONMENT_DONE,
    DISABLE_AUTOUPDATER,
    OPENCODE_DB,
    AGY_FILE_STORE.0,
    RUSTUP_HOME,
    "GH_TOKEN",
    "GIT_CONFIG_COUNT",
    "GIT_TERMINAL_PROMPT",
    // And the Windows profile, which is where that platform reads what `HOME`
    // is read for — see [`windows_names`].
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "TEMP",
    "TMP",
];

/// And the two the Sandbox numbers, which are names rather than a name: git's
/// whole configuration goes into the environment, and how many pairs that comes
/// to is that configuration's own business.
const SANDBOX_PREFIXES: &[&str] = &["GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"];

/// Whether `name` is one a Sandbox sets itself, whatever case it is written in.
///
/// [`MACHINE_NAMES`] are read here beside the list above rather than written
/// into it, they being one list already — a Windows machine's own names, read
/// off the server's environment rather than made. Which is what makes a name
/// added there refused here by construction, with nothing to keep in step.
///
/// Case-insensitively, because Windows reads its environment that way: a `Path`
/// in a descriptor is the `PATH` a Windows session would lose, and a rule that
/// held on two platforms and not the third is exactly what the union above
/// exists to avoid.
pub fn sets_itself(name: &str) -> bool {
    SANDBOX_NAMES
        .iter()
        .chain(MACHINE_NAMES.iter())
        .any(|set| set.eq_ignore_ascii_case(name))
        || SANDBOX_PREFIXES.iter().any(|prefix| {
            name.len() > prefix.len() && name[..prefix.len()].eq_ignore_ascii_case(prefix)
        })
}

/// Where each shape of account is joined into a session's HOME: what the
/// Profile names on the host, and what it is called inside.
///
/// **One place says what an account is made of**, because two things ask: the
/// onboarding wizard, which finds an account by these paths — see
/// [`account_in_home`] — and whether the account can be joined in at all on the
/// platform whose links are hard ones — see [`across_volumes`]. A second reading
/// of the four shapes would be a backend arriving with an account of its own
/// and only one of them learning about it. What a session is given of it is a
/// root built out of these paths — see [`root`].
///
/// Claude's pair is a directory and a file; the three after it are directories,
/// one of them twice over. Which is exactly the distinction the Windows arm
/// turns on: a directory is joined in by a junction and a file by a hard link,
/// and only the second of those cares what volume anything is on.
///
/// Nothing for a harness this server has not got, whose account is never
/// mounted here.
fn account_inside(account: &store::Account, home: &Path) -> Vec<(PathBuf, PathBuf)> {
    crate::harness::of(account.agent_type())
        .map(|harness| harness.account_inside(account, home))
        .unwrap_or_default()
}

/// Where a session on this device reaches the device keeping it, as a URL's
/// address and no port: this install's `kept_by` address with the Keeper's peer
/// port taken off — see [`Sandbox::keeper`].
///
/// **`None` on a device that is nobody's Annex**, which is every device with no
/// `kept_by` at all, and on an Annex whose Keeper wrote none: a Keeper that
/// names no address is one its Annex reaches at what it advertises, and that is
/// read off the roster rather than written in the config, so there is nothing
/// here to take a port off.
///
/// The port comes off because the one on the record is the **Keeper's peer
/// port**, which is what the Annex dials *Verkstead* on — and what a provider's
/// origin wants is the same machine at that provider's own port instead. An
/// IPv6 literal goes back in its brackets, those being a URL's and not an
/// address's.
pub(crate) fn keeper_reached_at(config: &Config) -> Option<String> {
    let at = config.kept_by().and_then(crate::settings::KeptBy::at)?;

    match at.parse::<std::net::SocketAddr>() {
        Ok(std::net::SocketAddr::V4(reached)) => Some(reached.ip().to_string()),
        Ok(std::net::SocketAddr::V6(reached)) => Some(format!("[{}]", reached.ip())),

        // A name rather than a literal — nothing writes one today, and taking
        // the last colon's worth off is what a reader of the line would do.
        Err(_) => Some(match at.rsplit_once(':') {
            Some((address, port)) if port.chars().all(|digit| digit.is_ascii_digit()) => {
                address.to_owned()
            }
            _ => at.to_owned(),
        }),
    }
}

/// The account an agent of `agent_type` keeps directly in `home`, where the
/// whole of one is there.
///
/// **The same list as [`account_inside`] rather than a second one.** What a
/// session mounts an account *from* and what the onboarding wizard finds one
/// *in* are one question about one set of paths: this builds the account whose
/// own paths are the ones under `home`, and asks that list whether every one of
/// them is there. So a backend arriving with a shape of its own is offered by
/// the wizard the day it can be joined into a sandbox, rather than being taught
/// to both halves separately.
///
/// **At most one per harness**, which is what a home being asked about at all
/// turns on: each shape is a fixed path under it, so a home holds one Claude
/// account and one Grok Build account and no more — which is the same fact an
/// unnamed Profile is unique per harness for.
///
/// Blocking: one `stat` per path of the shape.
pub(crate) fn account_in_home(agent_type: store::AgentType, home: &Path) -> Option<store::Account> {
    let account = kept_in(agent_type, home)?;

    account_inside(&account, home)
        .into_iter()
        .all(|(host, _)| host.exists())
        .then_some(account)
}

/// And what such an account would be: the shape `agent_type` keeps one in,
/// rooted where that agent itself would have written it.
///
/// [`account_inside`]'s own arms read the other way round — the pair under
/// `~/.claude`, the one dot-directory each of the two after it, and, for
/// opencode, the home its XDG defaults resolve inside, which is the home
/// itself.
///
/// **And the shape a mirror of a member's account is written in**, under a home
/// of this device's own: the row travels and the account does not, so a device
/// launching under a Profile that lives elsewhere fetches the files a root is
/// made of into a directory under its Data Directory and this is the account
/// they go in — see [`Homes::account_mirror`] and [`root::mirrored_of`].
///
/// `None` for a harness this server has not got.
pub(crate) fn kept_in(agent_type: store::AgentType, home: &Path) -> Option<store::Account> {
    crate::harness::of(agent_type).map(|harness| harness.kept_in(home))
}

/// Whichever of `account`'s own paths cannot be joined into a profile at
/// `home`, and `None` where every one of them can.
///
/// **The whole of this is a Windows question**, and it is a hard link's. On the
/// two Unixes a path is mounted or symlinked into the fresh home and neither
/// cares what filesystem the other end is on; on Windows a file symlink wants a
/// privilege a per-user install has not got, so the link is a hard one — and a
/// hard link is two names for one file, which is a thing only one volume can
/// hold. See ADR-0014.
///
/// **The account is the end that can differ.** The profile is made under the
/// Data Directory and so is wherever that is; an account is wherever the Agent
/// Profile points at, which on a machine with a second drive may well be that
/// drive. So this asks the account's paths against the profile's, and what
/// comes back is the first that could not be joined in — which is a session
/// refused before it starts rather than one started into a profile with no
/// account in it. See [`Sandbox::for_conversation`], which is where it is
/// refused and where both paths are said.
///
/// Directories are left out, and that is the rule rather than an omission: a
/// junction is a path rather than a file, it crosses volumes, and it needs no
/// privilege. A name with nothing at it yet is taken as a file, that being the
/// one shape of account path that may not be there — an agent that has not
/// written its config out yet.
///
/// **And the login beside them**, where a session is given it as a file of its
/// own. A session is given a root rather than the account's directory (see
/// [`root`]), and the login is the one file joined into it — by hard link, like
/// the rest. An OpenCode account has no such file on either memory switch, its
/// credentials being rows in the store, so nothing of its login is asked here
/// at all — see [`root::Root::login_of`].
fn across_volumes(platform: Platform, home: &Path, account: &store::Account) -> Option<PathBuf> {
    if platform != Platform::Windows {
        return None;
    }

    let ours = volume(home);

    let login = root::Root::login_of(account);

    account_inside(account, home)
        .into_iter()
        .map(|(host, _)| host)
        .chain(login)
        .filter(|host| !host.is_dir())
        .find(|host| volume(host) != ours)
}

/// Which volume `path` is on: the machine's own answer where there is a machine
/// to ask, and what the name itself says where there is not.
///
/// Asked rather than read wherever it can be, because the two are not the same
/// question on this platform: a volume mounted into a directory rather than
/// given a letter of its own is under some drive letter and is another volume,
/// which is exactly the case a rule about hard links exists for. [`written`] is
/// what stands where the call cannot answer — a name for a volume that is not
/// mounted, and every machine that is not this one, which is where the tests
/// ask.
///
/// Compared rather than shown, so nothing here needs a spelling of its own: it
/// is bytes, upper-cased, and the only question ever asked of two of them is
/// whether they are the same.
///
/// **Asked of the plain name**, whichever of the two spellings came in — see
/// [`plainly`], which is what makes the two answers comparable at all.
fn volume(path: &Path) -> Option<Vec<u8>> {
    let path = plainly(path);

    asked(&path).or_else(|| written(&path))
}

/// `path` without the prefix that says only *hand the rest of this to the
/// filesystem unchanged*, which is a spelling of the same path rather than
/// another path.
///
/// **Every path this codebase stored by resolving it carries one.** Rust's
/// `canonicalize` writes `\\?\` on this platform and a Profile's account is
/// resolved through one — see [`crate::resolved::resolve`] — where a
/// session's own profile, built by joining names together, has none. And
/// [`asked`] answers in whichever namespace it was asked in: `\\?\C:\` for the
/// account and `C:\` for the profile, which compared as bytes are two volumes.
/// That is one drive refusing every session on the machine, so the prefix comes
/// off before either half of the question is asked.
///
/// `\\?\UNC\server\share` is the verbatim spelling of `\\server\share`, so what
/// replaces that prefix is the two separators a UNC name starts with rather
/// than nothing.
///
/// By hand rather than through [`Path::components`], for the reason [`written`]
/// is: this is a Windows path wherever it is being read, and the prefixes a
/// server compiled for Linux knows about are not these. Putting the pieces back
/// is what an `OsStr`'s own encoding documents as allowed — it is
/// self-synchronising, so a split on an ASCII byte lands on a boundary.
fn plainly(path: &Path) -> Cow<'_, Path> {
    let name = path.as_os_str().as_encoded_bytes();

    let [one, two, b'?' | b'.', three, rest @ ..] = name else {
        return Cow::Borrowed(path);
    };

    if !a_separator(*one) || !a_separator(*two) || !a_separator(*three) {
        return Cow::Borrowed(path);
    }

    let plain = match rest {
        [u, n, c, four, share @ ..]
            if u.eq_ignore_ascii_case(&b'U')
                && n.eq_ignore_ascii_case(&b'N')
                && c.eq_ignore_ascii_case(&b'C')
                && a_separator(*four) =>
        {
            let mut whole = vec![b'\\', b'\\'];
            whole.extend_from_slice(share);
            whole
        }
        _ => rest.to_vec(),
    };

    // Safety: `plain` is that name's own bytes, cut at ASCII separators and put
    // back with two more of them in front.
    Cow::Owned(PathBuf::from(unsafe {
        OsString::from_encoded_bytes_unchecked(plain)
    }))
}

/// What Windows says the volume of `path` is: the mount point it is under, or
/// `None` where the call could not answer.
///
/// **Spelled as [`written`] spells one**, because the two answer for each other
/// — one path of a pair can be one this call reaches and the other one it does
/// not — and a mount point comes back with a separator on its end where the
/// name itself carries none. `C:\` and `C:` are one drive, so one of them is
/// what both of these say.
#[cfg(windows)]
fn asked(path: &Path) -> Option<Vec<u8>> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    // The documented size for this, and the one every ordinary answer fits in:
    // a mount point is a drive letter or the directory a volume was mounted
    // into. A path that overflows it is one [`written`] answers instead.
    const MOUNT_POINT: usize = 260;

    let name: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut under = [0u16; MOUNT_POINT];

    // Safety: the name is NUL-terminated, and what is passed as the buffer's
    // length is the buffer's length.
    let answered = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetVolumePathNameW(
            name.as_ptr(),
            under.as_mut_ptr(),
            under.len() as u32,
        )
    };

    if answered == 0 {
        return None;
    }

    let end = under.iter().position(|word| *word == 0)?;

    let mut mount = OsString::from_wide(&under[..end])
        .as_encoded_bytes()
        .to_ascii_uppercase();

    while mount.last().is_some_and(|byte| a_separator(*byte)) {
        mount.pop();
    }

    // Which a mount point never is, and a name with nothing left of it is not
    // an answer to compare another one against.
    (!mount.is_empty()).then_some(mount)
}

/// And what a machine that is not Windows can be asked, which is nothing: the
/// name itself is the whole of the answer there.
#[cfg(not(windows))]
fn asked(_: &Path) -> Option<Vec<u8>> {
    None
}

/// What `path` itself says about the volume it is on: the drive letter it
/// begins with, or the share of a UNC name.
///
/// Read by hand rather than through [`Path::components`], whose idea of a
/// prefix is the one the *server* was compiled with: this is a Windows path
/// wherever it is being read, and a test on a Linux machine asking whether two
/// of them are on one volume is asking about names written with drive letters.
///
/// The share rather than the server, because two shares on one server are two
/// volumes. Upper-cased, `c:` and `C:` being one drive. `None` for a name with
/// neither — a relative path, or a POSIX one, which is what every path on the
/// machines that ask this in a test is.
fn written(path: &Path) -> Option<Vec<u8>> {
    let name = path.as_os_str().as_encoded_bytes();

    // The two prefixes that say only that what follows goes to the filesystem
    // unchanged, so what they are in front of is what says which volume.
    let name = match name {
        [one, two, b'?' | b'.', three, rest @ ..]
            if a_separator(*one) && a_separator(*two) && a_separator(*three) =>
        {
            rest
        }
        _ => name,
    };

    match name {
        // What a UNC name is left as once that prefix has been taken off it,
        // which is the server and the share behind one more word.
        [u, n, c, four, share @ ..]
            if u.eq_ignore_ascii_case(&b'U')
                && n.eq_ignore_ascii_case(&b'N')
                && c.eq_ignore_ascii_case(&b'C')
                && a_separator(*four) =>
        {
            named(share)
        }
        // And the same name written by hand, which is two separators and then
        // the two of them.
        [one, two, share @ ..] if a_separator(*one) && a_separator(*two) => named(share),
        [letter, b':', ..] if letter.is_ascii_alphabetic() => {
            Some(vec![letter.to_ascii_uppercase(), b':'])
        }
        _ => None,
    }
}

/// The server and share at the front of a UNC name, as the one value they are.
///
/// `None` where there is no share after the server, which is a name for a
/// machine rather than for somewhere on one.
fn named(share: &[u8]) -> Option<Vec<u8>> {
    let mut pieces = share
        .split(|byte| a_separator(*byte))
        .filter(|piece| !piece.is_empty());

    let server = pieces.next()?;
    let share = pieces.next()?;

    let mut whole = vec![b'\\', b'\\'];
    whole.extend_from_slice(server);
    whole.push(b'\\');
    whole.extend_from_slice(share);

    Some(whole.to_ascii_uppercase())
}

/// Whether `byte` is one of the two characters Windows separates a path with.
fn a_separator(byte: u8) -> bool {
    byte == b'\\' || byte == b'/'
}

/// What NixOS's own shell initialisation reads to decide whether it has already
/// run, said inside a sandbox that runs a shell.
///
/// **Every shell on a NixOS box rebuilds the environment as it starts, login
/// shell or not.** `/etc/bashrc`, `/etc/zshenv` and fish's own preinit each
/// source `/etc/set-environment` unless this variable is set, and that file
/// exports a `PATH` built out of the *host's* profiles — the system profile,
/// the user's `~/.nix-profile`, their flatpak exports — and prepends
/// `/run/wrappers/bin` to the lot. So a shell that said nothing would come up
/// with the sandbox's `PATH` replaced a moment after it started, and the
/// invariant that the running server's own `verkstead` is the first one found
/// would hold nowhere: a `verkstead ask` would run whatever the machine had
/// installed. Starting the shell without `-l` is not enough, which is the thing
/// worth knowing here — a login shell is not what provokes it.
///
/// So every sandbox says the environment has been set, which is true and is the
/// whole of what the variable claims: it was set here, by the description this
/// sandbox is, and it is deliberately not the host's.
///
/// **Every sandbox rather than only one built to run a shell**, which is what
/// this used to be and the reason it was found twice. ADR-0013 met it at a
/// terminal, where the shell is the thing being started, and a session looked
/// unaffected because what it starts is an agent. But an agent's every command
/// *is* a shell, and so is the `/bin/sh -c` the sessions suite drives one with
/// — so on a NixOS host a session's composed `PATH` was rebuilt in front of it,
/// and the one assertion that would have caught it,
/// `the_verkstead_a_session_asks_with_is_the_one_serving_it`, is green on the
/// runners and was red on the machine this was found on.
///
/// Somebody else's spelling, read off the `set-environment` a NixOS 25.11 box
/// generates, and named here for the reason opencode's are: moving it costs one
/// edit. Off NixOS it is a variable nothing reads, which costs a sandbox
/// nothing.
const NIXOS_ENVIRONMENT_DONE: &str = "__NIXOS_SET_ENVIRONMENT_DONE";

/// Where a session writes a temporary file.
///
/// The one thing in the description whose two renderings differ in what they
/// leave behind rather than in how they are spelled: on Linux this is a
/// filesystem of the session's own, holding nothing of the host's and gone when
/// the session is, and on a Mac it is the machine's own directory of that name
/// with a rule about it — see [`seatbelt`].
const TMP: &str = "/tmp";

/// GitHub over HTTPS, which is the one host a sandbox is given credentials for
/// and the one every SSH remote is rewritten to — see [`Sandbox::git_config`].
///
/// Without a trailing slash, because a credential scope has none and the URL
/// rewrite says its own.
const GITHUB: &str = "https://github.com";

/// Where a session's HOME comes from, on whichever platform is asking.
///
/// **On Linux it is the server's own directory, at the same path inside.**
/// Nothing of what is in it comes through: an empty directory is made over it,
/// and the Profile's account mounted into that — which is what makes one
/// account's sessions invisible to another's. Nothing is read out of it either.
/// It used to give up two things, what `gh` was authenticated as and who git
/// committed as, and both are now said rather than found — a token and an
/// author in the settings files, handed to the session in its environment. What
/// is left is a path, not a place credentials are collected from.
///
/// **On a Mac there is nothing to make a directory *over*.** A policy can
/// refuse a path and cannot empty one, so the directory a session gets has to
/// really be one: Verkstead's own, under the Data Directory beside the
/// handoffs, one per Conversation and made fresh as each session starts. The
/// server's own home is then no session's HOME at all, and is refused along
/// with the rest of the machine. What keeps one account out of another's is the
/// policy rather than the absence — everything outside this session's own is
/// denied — and what keeps one Conversation out of another's is that they are
/// different directories.
///
/// **And Windows is the Mac's answer**, arrived at from the other end: nothing
/// is mounted there either, so a session's profile has to be a directory that
/// really is one — Verkstead's own, under the Data Directory, one per
/// Conversation and made fresh as each session starts. It is the profile
/// `USERPROFILE` names as well as the `HOME` a tool that grew up on a Unix
/// reads, and the two halves of a Windows profile and the temporary directory
/// are inside it — see [`windows_names`] — so what npm caches, what a tool
/// writes down and what a session throws away all land there rather than in
/// the human's own. What keeps one Conversation out of another's is again
/// that they are different directories, and what keeps a session out of the
/// rest of the machine is the identity it runs as and what that identity has
/// been granted — see [`account`] and [`entries`].
///
/// **And Linux has one under the Data Directory too**, beside the HOME made
/// over the server's own. Not as HOME itself, which stays the empty directory
/// inside the namespace: as the directory a session's root is built in, which a
/// bind has to be made *from* and so has to be real — see [`root`].
///
/// **Emptied as each session starts — except while something of the
/// Conversation is still running in what would be emptied**, which the next
/// launch is given as it stands instead. On Linux that is the root, where
/// emptying it would unmount what is joined into the running session; on the
/// other two it is the profile as well, which is the one directory every root
/// of the Conversation sits in, so emptying it as a terminal starts would
/// delete the root a session is running out of. See [`sharing`].
///
/// One is emptied as each of that Conversation's sessions starts rather than
/// removed when the Conversation ends. What a session left in it is read where
/// its Profile shares no memory — the root is then the session's own store, and
/// its transcript is followed out of it (see [`crate::transcript`]), which is
/// why it stands until the next session of that Conversation starts. Where the
/// Profile shares its memory there is nothing in it to read: the account is
/// joined in rather than copied, so what is left is the session's own leavings.
/// And a Conversation's id is never handed out twice, so the only thing a
/// directory left behind can ever be given to is the Conversation it already
/// belonged to.
#[derive(Debug, Clone)]
pub struct Homes {
    /// The home of whoever is running the server, which is what `~` means
    /// inside on the platform that can make an empty one over it.
    servers: PathBuf,

    /// And the root a Conversation's own real one is made under, on the
    /// platform that cannot.
    root: PathBuf,

    /// The Data Directory the root above is under, kept because one more thing
    /// than a home is named from it: the record a Conversation's entries are
    /// written down in. Here rather than passed beside a `Homes`, so that what a
    /// sandbox is built against is one value however many things this machine
    /// names off that directory.
    data: PathBuf,

    /// And what the local account a Windows session runs as is called on this
    /// machine — the other thing named off that directory, and the one that can
    /// be said outright instead.
    ///
    /// **Why it is a field rather than arithmetic read where it is wanted.**
    /// The name is a fingerprint of the Data Directory (see [`account::named`]),
    /// and the account itself is made by an elevated verb run once — so a
    /// Verkstead pointed at a Data Directory that has never had the verb run for
    /// it has no account, and there is no call it could make to get one. That is
    /// the right answer for a server and the wrong one for a suite, which runs
    /// against a temporary Data Directory and cannot elevate: what those hand
    /// over is the account of the machine's *real* Data Directory, which is the
    /// one the human ran the verb for. See [`Homes::running_sessions_as`].
    ///
    /// Nothing about it is Windows-only here, for the reason `platform` below
    /// is a value: a name is arithmetic, and only having an account is not.
    account: String,

    /// Which of those a session gets. A value rather than a `cfg`, for the
    /// reason [`Platform`] is one: the arm this machine will never run is still
    /// an arm a test on it can ask for.
    platform: Platform,

    /// And which Conversations' roots something is running in, shared by every
    /// session and terminal this server starts — which is also what says
    /// whether a profile may be emptied at all. See [`sharing`].
    sharing: sharing::Sharing,
}

impl Homes {
    /// The homes this server hands out.
    ///
    /// The server's own is read from the environment rather than from the
    /// passwd database: a service unit says what HOME is, and that is the answer
    /// that should count — under the packaged unit it is what the module sets,
    /// and in a development shell it is the human's own. Which variable holds
    /// it is the platform's — see [`crate::platform::home_dir`], which is where
    /// Windows' `%USERPROFILE%` is read. `None` where nothing says, which on
    /// Linux is a server that can run no session; a Mac needs it for nothing
    /// here, and is refused with the rest for the sake of one answer rather
    /// than two.
    pub fn of_the_server(data_dir: &Path) -> Option<Homes> {
        Some(Homes::on(
            Platform::HERE,
            crate::platform::home_dir(
                Platform::HERE,
                &crate::platform::Environment::of_the_process(),
            )?,
            data_dir,
        ))
    }

    /// The same on `platform`, out of the two directories it decides between.
    pub fn on(platform: Platform, servers: PathBuf, data_dir: &Path) -> Homes {
        Homes {
            servers,
            root: data_dir.join("homes"),
            data: data_dir.to_owned(),
            account: account::named(data_dir),
            platform,
            sharing: sharing::Sharing::default(),
        }
    }

    /// The same, running its sessions as an account said outright rather than
    /// one named off the Data Directory.
    ///
    /// **What a suite hands over, and nothing else does** — see the `account`
    /// field, where the whole of the reason is. A server never calls this: the
    /// account of its own Data Directory is the one the elevated verb was run
    /// for, and a name said over the top of it would be a session running as
    /// somebody nobody decided on.
    pub fn running_sessions_as(mut self, account: impl Into<String>) -> Homes {
        self.account = account.into();

        self
    }

    /// The home of whoever is running the server, for the startup line that
    /// says which machine this is running on.
    pub fn servers(&self) -> &Path {
        &self.servers
    }

    /// And what the account a session runs as is called — see the field.
    pub fn session_account(&self) -> &str {
        &self.account
    }

    /// And whose platform these are, which is the same answer to two more
    /// questions a sandbox built against them has to have: which rendering it
    /// gets, and which platform's names its environment holds.
    ///
    /// Read off here rather than passed beside it, so that a test building a
    /// sandbox for a platform it is not on says which platform once.
    pub fn platform(&self) -> Platform {
        self.platform
    }

    /// And one Conversation's own, with the handoff directory it reaches
    /// beside it.
    ///
    /// The two together because one platform decides both: where a HOME is,
    /// and — where nothing can be mounted anywhere — that the Conversation's
    /// handoff directory is under it rather than at a `/tmp` every Conversation
    /// on the machine would be sharing. See [`handoffs::inside`].
    pub(crate) fn for_conversation(&self, conversation_id: i64) -> Home {
        let built = self.root.join(conversation_id.to_string());

        let path = match self.platform {
            Platform::MacOs | Platform::Windows => built.clone(),
            Platform::Linux => self.servers.clone(),
        };

        Home {
            handoffs: handoffs::inside(self.platform, &path),
            path,
            built,
            sharing: self.sharing.clone(),
        }
    }

    /// And a Profile's own, for the login Verkstead runs for it — see
    /// [`Sandbox::for_login`].
    ///
    /// **Beside the Conversations' and named apart from them**, so that a
    /// Profile and a Conversation that happen to share an id are two
    /// directories: a login is built and emptied as a session is, and the
    /// session whose HOME it emptied would be gone with it.
    ///
    /// The directory Claude is started in is under it too, there being no
    /// Worktree: an empty one of the login's own, made here — see [`Home::place`].
    pub(crate) fn for_login(&self, profile_id: &str) -> Home {
        let built = self.root.join(format!("login-{profile_id}"));

        let path = match self.platform {
            Platform::MacOs | Platform::Windows => built.clone(),
            Platform::Linux => self.servers.clone(),
        };

        Home {
            handoffs: handoffs::inside(self.platform, &path),
            path,
            built,
            sharing: self.sharing.clone(),
        }
    }

    /// And where the account of a **mirror** Profile is kept on this device: a
    /// home of its own per Profile, under the Data Directory.
    ///
    /// **Under the Data Directory, which is what makes the Windows rule hold by
    /// construction.** A session's own profile is made under that same directory
    /// and the login is joined into it by a hard link, which one volume is the
    /// whole of what it needs — so an account that is a mirror is on the
    /// profile's volume by arithmetic rather than by luck, and the check that
    /// refuses an account elsewhere cannot fire for one. See [`across_volumes`].
    ///
    /// **Per Profile rather than per session**, because that is what it is a
    /// mirror *of*: two Conversations grilling under one member's account share
    /// the one copy of it, exactly as two sessions under a local Profile share
    /// the one account. It is written fresh from a device the Profile is bound
    /// on before each launch — see [`crate::mirroring::account`].
    ///
    /// Named by the Profile's **uuid**, which is the one it has on every
    /// device.
    pub(crate) fn account_mirror(&self, profile_id: &str) -> PathBuf {
        accounts(&self.data).join(profile_id)
    }

    /// And the home a harness run to say which release it is gets — see
    /// [`crate::releases`], the one thing Verkstead runs a harness for that is
    /// about the install rather than about an account.
    ///
    /// **One for every harness rather than one apiece**, because what is asked
    /// in it is a question with one answer per machine; and under the Data
    /// Directory, because the skeleton opencode writes before it answers has
    /// to land somewhere that is neither the human's home nor an account's.
    /// Not a sandbox either: nothing of an agent's runs in here, and a
    /// `--version` that had to wait on a boundary being written would be a
    /// press waiting on it.
    pub(crate) fn probing(&self) -> PathBuf {
        probing(&self.data)
    }
}

/// The directory the account mirrors are kept under in `data_dir`, one per
/// Profile — see [`Homes::account_mirror`].
pub(crate) fn accounts(data_dir: &Path) -> PathBuf {
    data_dir.join(ACCOUNTS)
}

/// And the home a harness run to say which release it is gets, in `data_dir` —
/// see [`Homes::probing`], which is the same directory reached the way a
/// session's homes are.
///
/// Free of the homes as well, because the dependencies step asks the same
/// question off a [`crate::onboarding::Machine`], which knows its Data
/// Directory and has no [`Homes`] of its own — and two directories would be
/// two skeletons of opencode's for one reading.
pub(crate) fn probing(data_dir: &Path) -> PathBuf {
    data_dir.join(PROBES)
}

/// The directory `~` means inside one sandbox, and the handoff directory that
/// goes with it.
///
/// Made rather than constructed: it is [`Homes`] that decides where a session's
/// own is, and a HOME the caller chose is a directory a renderer would empty.
#[derive(Debug, Clone)]
pub struct Home {
    path: PathBuf,

    /// Where the Conversation's handoff directory is reached from inside, which
    /// is `/tmp/verkstead` wherever a mount makes that one directory per
    /// session and a directory under `path` where none does — see
    /// [`handoffs::inside`], which is where the whole of that difference is.
    handoffs: PathBuf,

    /// And the Conversation's own directory under the Data Directory, on the
    /// host: `path` itself on a Mac and on Windows, and on Linux the directory
    /// beside the namespace's HOME that a root is built in — see [`Homes`].
    built: PathBuf,

    /// And the server's register of which of those something is running in.
    sharing: sharing::Sharing,
}

impl Home {
    /// The directory itself, which is what `~` resolves to inside.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// And where this Conversation's handoff directory is inside.
    pub(crate) fn handoffs(&self) -> &Path {
        &self.handoffs
    }

    /// And the directory of Verkstead's own on the host that what a session is
    /// built out of goes in.
    pub(crate) fn built(&self) -> &Path {
        &self.built
    }

    /// And the directory a login is started in, which is the login's own
    /// rather than anybody's checkout: beside the HOME rather than inside it,
    /// because the HOME is emptied as each launch builds it — see
    /// [`Homes::for_login`].
    fn place(&self) -> PathBuf {
        let built = &self.built;
        let mut named = built.file_name().unwrap_or_default().to_owned();
        named.push(".place");

        built.with_file_name(named)
    }

    /// And the root's own `projects/` on the host, which is where a Claude
    /// session's transcript is written when its Profile shares no memory.
    pub(crate) fn claude_projects(&self) -> PathBuf {
        root::Root::projects_in(&self.built.join(CLAUDE_DIR_INSIDE_HOME))
    }

    /// And the root's own `sessions/` on the host, which is where a Grok Build
    /// session's log is written when its Profile shares no memory.
    pub(crate) fn grok_sessions(&self) -> PathBuf {
        root::Root::sessions_in(&self.built.join(GROK_INSIDE_HOME))
    }

    /// And the root's own database on the host, which is where an OpenCode
    /// session's records are written when its Profile shares no memory.
    pub(crate) fn opencode_database(&self) -> PathBuf {
        self.built
            .join(OPENCODE_DATA_INSIDE_HOME)
            .join(OPENCODE_DB_FILE)
    }

    /// And the root's own `antigravity-cli/` on the host, which is where an
    /// Antigravity CLI session's conversations are written when its Profile
    /// shares no memory.
    pub(crate) fn agy_store(&self) -> PathBuf {
        self.built.join(AGY_INSIDE_HOME).join("antigravity-cli")
    }
}

/// The Verkstead executable a session is given, which is the one serving it.
///
/// One binary carries both verbs — `verkstead serve` and `verkstead ask` — so a
/// running server has on disk exactly what a session needs, and handing it that
/// one is what keeps the two halves of an ask the same build. They share a
/// schema, a Guide and a wire format, and two builds that have drifted apart
/// cannot put a Question Set through together at all: the installed CLI this
/// replaces validated a `proposal` locally against a field the running server
/// refused as unknown, so no grilling could reach its closing move.
///
/// A machine's own install is therefore not a fallback. A session asking with a
/// binary nobody chose is the failure this removes, and where the server has no
/// image of its own to hand over the session is not started at all, and what is
/// logged is which session that cost.
///
/// **Having none is the wider of the two things that sounds like**: an image
/// the server cannot find, and one it found that will not run. The second is
/// asked at startup by running it — see [`Executable::probed`] — because the
/// invariant this type exists to keep is not one an existence check can stand
/// on. Both say *why* in the startup log as they happen, because by the time a
/// session is refused for want of an image there is nothing left to look at.
///
/// **And an image is a file.** It was not always: the Rust AppImage was a GTK
/// binary with no rpath, so the server read the runtime's `$APPDIR`, wrote a
/// launcher that pointed the loader at the libraries packed beside it, and
/// bound those in with the image. Nothing it shipped is left — the CLI a
/// desktop app carries is the static musl build, which has no loader to point
/// anywhere (ADR-0020) — and what a session is handed is the one file again.
#[derive(Debug, Clone)]
pub struct Executable {
    path: PathBuf,

    /// And where a session finds it, which is `bin/verkstead` under the
    /// directory of Verkstead's own — see [`own_directory`]. Made by the bind
    /// on Linux and really there on a Mac, and first on a session's `PATH`
    /// either way.
    inside: PathBuf,
}

impl Executable {
    /// The running server's own image, as a session started against `data_dir`
    /// finds it.
    ///
    /// `None` where the process cannot say what it is running, and `None` too
    /// where what it names is no longer a file: a binary replaced under a
    /// running server is exactly that, and `/proc` answers for it with a path
    /// marked `(deleted)` that no bind can be made from. **Both are said in the
    /// log here**, because neither is said anywhere else: the session that is
    /// refused for want of an image names which session it cost and cannot name
    /// why, there being nothing left by then to look at.
    pub fn of_the_server(data_dir: &Path) -> Option<Executable> {
        let running = match std::env::current_exe() {
            Ok(running) => running,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    "Verkstead cannot say what image it is running, so no session can be \
                     equipped to ask with it and none will be started"
                );
                return None;
            }
        };

        let Some(image) = Executable::at(Platform::HERE, running.clone(), data_dir) else {
            tracing::error!(
                verkstead = %running.display(),
                "Verkstead's own image is not a file any more — a binary replaced under a \
                 running server reads exactly like this — so no session can be equipped to \
                 ask with it and none will be started"
            );
            return None;
        };

        Some(image)
    }

    /// A named one, which is how a test puts the real CLI where the server's own
    /// image goes — a test harness being its own executable.
    ///
    /// `None` for a path with nothing behind it, for the reason above: what this
    /// is for is a bind, and a bind of nothing is a session that will not start.
    ///
    /// **On Windows a session finds it where it already is.** The other two
    /// platforms put it at `bin/verkstead` under the directory of Verkstead's
    /// own — made by a bind on Linux and linked into the Data Directory on a
    /// Mac — and neither of those happens on this one: nothing is bound and
    /// nothing is linked yet, so a name invented here would be a name pointing
    /// at nothing. The real path of the running image is what a session is
    /// given, and the directory holding it is what leads its `PATH` — which is
    /// the same invariant said of a different directory: what a session asks
    /// with is the build that is serving it.
    ///
    /// **`platform` rather than [`Platform::HERE`]**, for the reason
    /// [`own_directory`] and [`Homes::for_conversation`] take one: the arm this
    /// machine will never run is still an arm a test builds a description on,
    /// and the three answers above are three different paths. An Executable
    /// built for one platform and rendered into another's description names a
    /// path that platform has not got — and the rendering that joins a path in
    /// by hand would then be clearing and linking a name off the *host's* root
    /// rather than one inside the session's own profile. Everything outside a
    /// test passes [`Platform::HERE`].
    pub fn at(platform: Platform, path: PathBuf, data_dir: &Path) -> Option<Executable> {
        let path = unwrapped(&path);

        let inside = match platform {
            Platform::Windows => path.clone(),
            Platform::Linux | Platform::MacOs => under(&own_bin(platform, data_dir), VERKSTEAD),
        };

        path.is_file().then_some(Executable { path, inside })
    }

    /// The same image, having proved it runs — and `None`, with the reason in
    /// the log, where it does not.
    ///
    /// Run once, at startup, because that is when there is something to do
    /// about it: an image that will not run is a Verkstead nobody can grill
    /// with, and a human reading the startup line is the one who can replace
    /// it. Not a reason to refuse to start, for the reason a missing image is
    /// not — the workbench, the Timeline and every record in it are still
    /// there to read — so what is refused is sessions, one at a time and each
    /// of them named as it is refused (see [`crate::sessions`]).
    ///
    /// The *why* is therefore said here and the *which* is said there. Nothing
    /// probes at spawn: an image that ran at startup is the same file every
    /// session after it is handed, and running it once per session would be a
    /// second answer to a question already answered.
    pub fn probed(self) -> Option<Executable> {
        match self.probe() {
            Ok(()) => Some(self),
            Err(error) => {
                tracing::error!(
                    verkstead = %self.path.display(),
                    error = ?error,
                    "Verkstead's own image will not run in the environment a session runs it \
                     in, so no session can be equipped to ask with it and none will be started"
                );
                None
            }
        }
    }

    /// Whether it runs at all, asked by running it.
    ///
    /// `guide` is the verb, because it is the one that reaches for nothing: it
    /// prints a document compiled into the binary and opens no socket, reads no
    /// directory and asks no server. So a non-zero exit says the file itself
    /// would not run, which is the whole of what is being asked.
    ///
    /// **In the environment a session would get rather than the server's own**,
    /// which is the only reason the answer is worth having. A sandbox clears
    /// the environment and sets the handful of variables inside — see
    /// [`Sandbox::surface`] — so an image that runs only by grace of something
    /// whatever started the server exported runs for the server and for nobody
    /// the server starts. A desktop app's sidecar is started out of a bundle
    /// with an environment of its own, and this is where a build that leant on
    /// one is caught.
    fn probe(&self) -> anyhow::Result<()> {
        let output = Command::new(&self.path)
            .arg(GUIDE)
            .env_clear()
            .unseen()
            .stdin(Stdio::null())
            .output()
            .map_err(|error| anyhow::anyhow!("running {} {GUIDE}: {error}", self.path.display()))?;

        if output.status.success() {
            return Ok(());
        }

        // What it said before it gave up, which on the failure this is here to
        // catch is the loader naming the library it could not find. On one line
        // and no longer than a line, because where it is going is a field of a
        // log record rather than a terminal.
        let complaint: String = String::from_utf8_lossy(&output.stderr)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(COMPLAINT)
            .collect();

        anyhow::bail!(
            "{} {GUIDE} failed ({}){}{complaint}",
            self.path.display(),
            output.status,
            if complaint.is_empty() { "" } else { ": " },
        )
    }

    /// Where the image is on the host, which is what the probe runs.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Where a session finds the image, which is what a sandbox binds it at and
    /// what a Windows description grants — and on that platform it is where the
    /// image already is, see [`Executable::at`].
    ///
    /// Windows is also the one platform whose boundary needs a path *the session
    /// account* can reach rather than one the server can: a console there is
    /// made by a launcher verb of this binary, started on the far side of the
    /// boundary — see [`Rendering::launched_by`].
    pub(crate) fn inside(&self) -> &Path {
        &self.inside
    }

    /// And the directory a session finds it in, which is what goes first on a
    /// session's `PATH` — see [`path`].
    fn bin(&self) -> &Path {
        self.inside
            .parent()
            .expect("a path built by joining two names onto a directory has one")
    }
}

/// The wrapper beside `path` where `path` is what nix's `wrapProgram` left
/// behind one, and `path` itself everywhere else.
///
/// The packaged `verkstead` is a wrapper script that puts `git` on the CLI's
/// `PATH`, with the real executable beside it under a name that begins with a
/// dot and ends in `-wrapped`. A packaged server *is* that second one, because
/// that is what the wrapper execed — so binding what the process says it is
/// running would hand a session the binary without the wrapper's doing, and the
/// CLI shells out to git for a Set's project, its branch and its Diff.
pub(crate) fn unwrapped(path: &Path) -> PathBuf {
    let Some(wrapped) = path.file_name().and_then(OsStr::to_str) else {
        return path.to_owned();
    };

    let Some(name) = wrapped
        .strip_prefix('.')
        .and_then(|name| name.strip_suffix("-wrapped"))
    else {
        return path.to_owned();
    };

    let wrapper = path.with_file_name(name);

    if wrapper.is_file() {
        wrapper
    } else {
        path.to_owned()
    }
}

/// Where Verkstead is reachable from inside a sandbox, before the Conversation a
/// session is asking from.
///
/// The one thing a session is given that is not a directory. The network inside a
/// sandbox is the host's own — see this module's own documentation — so what a
/// session dials is what anything else on the machine would.
///
/// An address the server was told to listen on for the sake of the tailnet is
/// still that address. An unspecified one — `0.0.0.0`, `[::]` — is every
/// interface at once, and there is no such thing to put in a URL: the loopback
/// is the one of them certain to answer, and it is the one a session shares.
///
/// **And on one platform it is not an address at all.** A Windows server opens a
/// named pipe beside its socket — see [`crate::pipe`] — which is the transport a
/// Windows session was given when an AppContainer could not reach the loopback,
/// and which stays because it is the one no firewall has to agree with. So this
/// holds both of what a server opened and hands
/// out whichever the Platform a session runs on asks through: the pipe on
/// Windows, the URL as before on Linux and macOS.
#[derive(Debug, Clone)]
pub struct Reachable {
    base: String,

    /// The pipe beside it, in the spelling a client is told it in, where the
    /// server opened one. `None` on the platforms that have no such thing, and
    /// on anything built from an address alone.
    pipe: Option<String>,
}

impl Reachable {
    /// Where a server listening on `listen` can be reached.
    pub fn at(listen: SocketAddr) -> Reachable {
        let host = match listen.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
            named => named,
        };

        Reachable {
            // Through `SocketAddr` rather than by hand, because that is what puts
            // the brackets round an IPv6 address — `[::1]:8422` is a URL and
            // `::1:8422` is not a number anything could parse.
            base: format!("http://{}", SocketAddr::new(host, listen.port())),
            pipe: None,
        }
    }

    /// The same server, with the named pipe it opened beside that socket.
    ///
    /// `asked_through` is the pipe as a client is told it — `pipe://<name>`,
    /// the spelling `--server` and `VERKSTEAD_SERVER` take, which is
    /// [`crate::pipe::Listener::asked_through`]'s to say and nothing here's to
    /// spell.
    pub fn piped(self, asked_through: &str) -> Reachable {
        Reachable {
            pipe: Some(asked_through.to_owned()),
            ..self
        }
    }

    /// The base a session on `platform` and on `conversation_id` is given, which
    /// is what makes its Question Sets that Conversation's.
    ///
    /// Explicit rather than inferred: the CLI derives the project and the branch
    /// from the working directory, and two Conversations against one Repo would
    /// be indistinguishable by either.
    ///
    /// The Conversation goes on the end of whichever half of this a session asks
    /// through, so `{base}/api/v1/sets` composes over the pipe exactly as it
    /// composes over the socket — which is what the pipe being spelt like a URL
    /// at all is for. See [`crate::pipe`].
    pub(crate) fn asking_from(&self, platform: Platform, conversation_id: i64) -> String {
        format!(
            "{}{}/{conversation_id}",
            self.through(platform),
            crate::ASKING_FROM
        )
    }

    /// What a session on `platform` asks through: the pipe where that platform
    /// has one and this server opened it, and the URL in every other case.
    ///
    /// A Windows server with no pipe is the URL as well, rather than nothing at
    /// all: a session given no server could not ask anything, and the loopback
    /// is what a Windows session asked through before there was a pipe to ask
    /// through instead.
    fn through(&self, platform: Platform) -> &str {
        match (platform, &self.pipe) {
            (Platform::Windows, Some(pipe)) => pipe,
            _ => &self.base,
        }
    }
}

/// One directory bound into a sandbox beyond the surface every one of them has,
/// and how far into it a session may reach.
///
/// The reach travels with the path because the two are one decision. Everything
/// bound out here used to be read-write — a build cache is written to or it is
/// no cache at all — and a companion repo added read-only is a checkout a
/// session is meant to read and leave alone. A list of bare paths could not say
/// which of the two a directory is, and a second list beside it would be two
/// things to keep in step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bind {
    path: PathBuf,

    reach: Reach,
}

impl Bind {
    /// One a session may write in: a build cache, a read-write companion's
    /// checkout.
    pub fn writable(path: PathBuf) -> Bind {
        Bind {
            path,
            reach: Reach::ReadWrite,
        }
    }

    /// And one it may only read: a read-only companion's checkout, and the git
    /// directory behind it.
    pub fn readable(path: PathBuf) -> Bind {
        Bind {
            path,
            reach: Reach::ReadOnly,
        }
    }
}

/// Sandbox Configuration: the extra read-write binds a sandbox gets beyond the
/// surface every one of them has.
///
/// One set, and every sandbox gets the whole of it. This type is the
/// *installation's* half of it: what `--sandbox-bind` was given, resolved once
/// and kept. The settings file says binds too, in the same grammar — see
/// [`SandboxConfig::settings_binds`], which is where the two part company, in
/// what a bind that will not resolve costs.
///
/// A bind used to be able to name a Repo — `name=path`, given only to sessions
/// working in the Repo registered under that name — and that grammar is gone
/// (*revised 2026-09-15, building settings-ui-tidy*). A bind is a directory
/// every sandbox gets and nothing else, which is what a build cache and a
/// package registry always were: the scoped half was configuration nobody could
/// see from the workbench and a second rule to read every entry by.
#[derive(Debug, Clone, Default)]
pub struct SandboxConfig {
    /// What every sandbox gets.
    global: Vec<PathBuf>,
}

impl SandboxConfig {
    /// The binds as configured, checked once at startup.
    ///
    /// Each is an absolute path, and an entry that is not one — a relative path,
    /// or the retired `name=path` — is refused by name rather than skipped.
    ///
    /// A bind that is not there is refused rather than skipped too, which is
    /// where this parts company with the settings files: a setting nobody has
    /// filled in is an installation part-way through being set up, and a missing
    /// configured bind is a typo that would otherwise take every session down
    /// with it, weeks later, with nobody watching. Not created either: the path
    /// is the human's own word, so a directory made where they meant another one
    /// is an empty cache that looks like a working one.
    ///
    /// Which is the whole of what makes [`crate::build_cache`] the exception it
    /// is. That directory is Verkstead's own choice on a fresh install rather
    /// than something typed, there is nothing in it for a typo to hide, and a
    /// feature that is on by default cannot ask the human to `mkdir` first — so
    /// it is made, and only failing to make it refuses startup.
    pub fn resolve(binds: &[String]) -> anyhow::Result<SandboxConfig> {
        let mut config = SandboxConfig::default();

        for bind in binds {
            let path = read_bind(bind)?;

            if !path.exists() {
                anyhow::bail!(
                    "the sandbox bind {} is not there: a bind Verkstead cannot make is one \
                     every session it applies to would fail to start on",
                    path.display()
                );
            }

            config.global.push(path);
        }

        Ok(config)
    }

    /// And what `config.yaml` asks for, resolved afresh for `conversation` at
    /// the moment its session spawns.
    ///
    /// The same grammar as [`SandboxConfig::resolve`] — one bind is one bind,
    /// however it was said — and the opposite answer to a bind that will not
    /// resolve. The two sets union: what is here is added to what the
    /// installation configured rather than standing in for it.
    ///
    /// **Nothing here is ever an error.** An entry that is not an absolute path,
    /// and one naming a directory the server cannot see — never made, or outside
    /// what a hardened unit's namespace holds — is skipped with a line in the log
    /// naming it, and the session starts without it. That is the settings side of
    /// the line the whole of [`crate::settings`] is on: the file is edited from a
    /// phone, a save lands whatever it was told, and a typo in it is a bind that
    /// is missing rather than every session failing to start. The flag keeps the
    /// other answer, because a flag is the installation's own word and nobody is
    /// watching when it is wrong.
    ///
    /// An entry in the retired `name=path` grammar is the one thing dropped
    /// without a word — see [`scoped`]. It was never a typo: it is configuration
    /// somebody wrote when Verkstead read it, and a log line per session about a
    /// setting that no longer exists would be noise on every spawn forever.
    pub fn settings_binds(binds: &[String], conversation: &store::Conversation) -> Vec<Bind> {
        let mut paths = Vec::new();

        for bind in binds {
            if scoped(bind) {
                continue;
            }

            match read_bind(bind) {
                Ok(path) => paths.push(path),
                Err(error) => tracing::warn!(
                    conversation_id = conversation.id,
                    bind,
                    error = ?error,
                    "a sandbox bind in the settings could not be read, so the session was \
                     started without it"
                ),
            }
        }

        paths
            .into_iter()
            .filter(|path| {
                let there = path.exists();

                if !there {
                    tracing::warn!(
                        conversation_id = conversation.id,
                        bind = %path.display(),
                        "a sandbox bind in the settings is not there, so the session was \
                         started without it"
                    );
                }

                there
            })
            .map(Bind::writable)
            .collect()
    }

    /// What a sandbox binds beyond the decided surface, which is the whole of
    /// this set.
    ///
    /// The same list for every session, its companions included: a companion
    /// brings its checkout and the git directory behind it, and the binds it
    /// builds with are the ones the machine gives everybody.
    ///
    /// Writable, every one of them. A configured bind is a build cache or a
    /// package registry — somewhere a build writes — and whoever configured it
    /// opened the hole on purpose. They sit outside every repository besides, so
    /// a read-only companion whose cache could not be written to would fail on a
    /// cold cache for nothing gained.
    pub fn binds(&self) -> Vec<Bind> {
        self.global.iter().cloned().map(Bind::writable).collect()
    }

    /// Every bind configured, for the line the server logs about what it will
    /// hand out.
    pub fn count(&self) -> usize {
        self.global.len()
    }

    /// And every one of them as the directory it binds: what the settings page
    /// draws the installation's half of its list from.
    ///
    /// In the order they were configured, which is the order they are composed
    /// in and the order the page reads them in. The parsed path rather than the
    /// entry as it was written, because what was written is gone by here.
    pub fn entries(&self) -> Vec<&Path> {
        self.global.iter().map(PathBuf::as_path).collect()
    }
}

/// One `--sandbox-bind`, as the directory it binds.
pub(crate) fn read_bind(bind: &str) -> anyhow::Result<PathBuf> {
    match absolute(bind) {
        true => Ok(PathBuf::from(bind)),
        false => anyhow::bail!(
            "the sandbox bind {bind:?} is not an absolute path: a bind is one directory, \
             whichever directory the server was started in"
        ),
    }
}

/// Whether `bind` is written in the retired `name=path` grammar, which gave a
/// directory to the Repo registered under that name and to nobody else.
///
/// Read in the settings alone, and only to drop the entry: it reaches no
/// session, draws no row, and says nothing in the log — see
/// [`SandboxConfig::settings_binds`]. The shape asked for is exactly what used
/// to parse, so an entry that was never a scoped bind is still the unreadable
/// entry it always was and still draws its row.
pub(crate) fn scoped(bind: &str) -> bool {
    !absolute(bind)
        && bind
            .split_once('=')
            .is_some_and(|(repo, path)| !repo.is_empty() && absolute(path))
}

/// Whether `path` says where it is rather than where it is from here.
///
/// **Both platforms' spellings, on both platforms**, which is what makes this a
/// function rather than the `starts_with('/')` it was. A Windows bind is
/// `C:\cache` or a share as `\\host\share`, and neither begins with the one
/// character this used to look for — so a Sandbox Configuration on that machine
/// could name nothing at all, which went unnoticed while its rendering had
/// nothing to do with a bind. It has now: the third rendering grants each
/// configured directory to the session's identity like any other path in the
/// description.
///
/// Read as a string rather than through [`Path::is_absolute`], for the reason
/// [`separator`] is a `match`: that call answers for the platform the *server*
/// was compiled for, and what is being read here is what a human typed for the
/// machine they are running on.
fn absolute(path: &str) -> bool {
    if path.starts_with('/') || path.starts_with(r"\\") {
        return true;
    }

    // A drive letter, its colon, and then a separator: `C:\cache` is a place and
    // `C:cache` is a path relative to whatever directory that drive is sitting
    // in, which is not one directory and so is not a bind.
    let mut spelled = path.chars();

    matches!(spelled.next(), Some(letter) if letter.is_ascii_alphabetic())
        && spelled.next() == Some(':')
        && matches!(spelled.next(), Some('\\' | '/'))
}

/// One session's sandbox: everything that decides what a command run inside can
/// see.
///
/// Built rather than run — [`Sandbox::command`] hands back a [`Command`] for the
/// caller to spawn, because what a session needs around it (a pty, a Capture
/// being written) is the next stage's business and none of it belongs in a
/// mount table.
#[derive(Debug, Clone)]
pub struct Sandbox {
    /// The Conversation's worktree, read-write, and the directory the command
    /// starts in.
    worktree: PathBuf,

    /// The Repo's common `.git` directory, read-write.
    ///
    /// Read-write because a session commits, and read *common* because a
    /// worktree's own git directory lives inside the repository's rather than
    /// beside the checkout: the `.git` in the worktree is a file pointing back
    /// into this one. The Repo's working files are not bound, so the checkout
    /// the worktree was made from stays invisible — what is shared is the object
    /// database and the refs, which is what a commit and a push need.
    git_dir: PathBuf,

    /// The Profile's account, in the shape its agent type keeps one — what is
    /// mounted into HOME, and where.
    ///
    /// Claude's pair is `~/.claude` and `~/.claude.json`, and travels together
    /// or not at all: the pair is what keeps accounts apart. A session is given
    /// a root built out of the first and a copy of the second. A plugin harness
    /// and Grok Build each keep a whole account under one directory, and OpenCode under
    /// two in one home, and a session is given a root built out of that. Which
    /// arm this is also says which backend a session is running, which is what
    /// [`AGENT_TYPE`] carries inside.
    account: store::Account,

    /// What a session is given of that account in place of the whole of
    /// `~/.claude`, `~/.grok`, a plugin harness's mounted directory or OpenCode's two directories — see
    /// [`root`].
    root: root::Root,

    /// And the model this session's Pairing named, where it is said in the
    /// configuration written into that root rather than on the launch line.
    ///
    /// **One backend's, and on the sandbox because that is where the file is
    /// written.** Four of the five are told their model as an argument, and for
    /// those this changes nothing; opencode 2 rejects every spelling of the
    /// flag, so the model is written into the `opencode.json` a root is given,
    /// under its own `model` key — see [`root::opencode_config`], and
    /// [`crate::sessions::Agents::sandboxed`], which is what hands it here.
    ///
    /// `None` is a Pairing naming no model — a Profile row somebody edited by
    /// hand — and a Profile's login, which runs no model at all. The key is
    /// then left out rather than written empty, and opencode picks for itself.
    model: Option<String>,

    /// And where a session reaches the device keeping this one, on an Annex:
    /// the address half of its `kept_by`, with the Keeper's peer port taken off.
    ///
    /// **One backend's, and on the sandbox for the reason the model above is.**
    /// opencode looks for a local model server on a loopback address written
    /// into its own binary, and inside the box that loopback is the box's rather
    /// than the Keeper's — so the origin goes into the `opencode.json` a root is
    /// given, beside the model. See [`root::OPENCODE_LOCAL`], and
    /// [`keeper_reached_at`], which is what takes the port off.
    ///
    /// `None` on a device that is nobody's Annex, and on an Annex whose Keeper
    /// named no address to dial it at — one its Annex reaches at what it
    /// advertises, which is not an address this could write down.
    keeper: Option<String>,

    /// The bundled skills, read-only where a session is told to read them —
    /// see [`crate::skills`] for why they are Verkstead's rather than the
    /// account's, why they are read-only, and why the path is nobody's.
    skills: Skills,

    /// The executable a session runs as `verkstead`, read-only where a session
    /// finds it and first on `PATH`.
    ///
    /// The server's own — see [`Executable`] — and read-only for the reason the
    /// skills are: what a session asks with is the product's, and not a file the
    /// session can rewrite mid-run.
    verkstead: Executable,

    /// The Conversation's own directory outside the worktree, read-write, at
    /// [`handoffs::INSIDE`].
    ///
    /// Where the handoff document is written, and the one writable place a
    /// session has that git will never see — see [`crate::handoffs`]. Every
    /// session of the Conversation gets it, not only the grilling one that
    /// writes the handoff: it is somewhere to put what is Verkstead's rather
    /// than the project's, and which session is doing that does not change what
    /// the surface is.
    ///
    /// `None` for a Profile's login, which is no Conversation's and hands
    /// nothing off — see [`Sandbox::for_login`].
    handoff_dir: Option<PathBuf>,

    /// And the Conversation's attached files, **read-only** at
    /// [`attachments::INSIDE`] — every session, whether or not anything has
    /// been attached yet, because one blocked on an ask has to be able to read
    /// a file put on an Answer while it waits. `None` is the directory failing
    /// to be made, which is a session that is not started.
    ///
    /// Beside the handoff directory because it is the other half of one thing:
    /// both are the Conversation's own directory outside the worktree, and what
    /// separates them is the direction. The handoff is what a session writes for
    /// Verkstead; this is what the human wrote for the session. Read-only is the
    /// decision — the copy is the record, and an agent that wants to work on a
    /// file copies it into the Worktree.
    attachments: Option<attachments::Bound>,

    home: Home,

    /// What `gh` inside authenticates as, or `None` where nothing is configured.
    ///
    /// Taken as the sandbox is built rather than held from startup, so a token
    /// the human rotates applies from the next session — and a session already
    /// running keeps the one it started with, which is the only thing an
    /// environment variable could mean.
    github_token: Option<String>,

    /// And who it commits as, taken at the same moment and for the same reason.
    ///
    /// Either half may be missing, and a missing half is left unsaid rather than
    /// filled in: git's own "tell me who you are" is the failure worth having,
    /// because it says what to go and configure.
    git_author: GitAuthor,

    /// And the one text every session is given, taken at the same moment and
    /// for the same reason — the settings page's Instructions.
    ///
    /// Written into the root as the file that harness reads as its global
    /// instructions, which a root otherwise carries none of — see
    /// [`root::Root::instructed`]. Empty is the setting nobody typed, and no
    /// file at all.
    instructions: String,

    /// And the MCP servers this Conversation attached, each as its name, the
    /// URL it is reached at and the headers it is spoken to with, read at the
    /// same moment and for the same reason.
    ///
    /// Written into the Built Root, which is the whole of how a session is
    /// launched with one — into a Claude root's `.claude.json` copy (see
    /// [`root::config`]) and into the configuration file Verkstead writes for
    /// each of the other three (see [`root::Root::written`]). One declaration,
    /// in whichever form that harness reads. Which servers comes off the
    /// Conversation and what each of them *is* comes off the settings, so a URL
    /// corrected there reaches the next session and a name nothing declares any
    /// more is simply not in this list — see
    /// [`crate::settings::Config::attached_among`].
    ///
    /// **The header values are in it**, which is why it is built where the
    /// token beside it is: they are in `secrets.yaml`, kept from the page and
    /// the wire rather than from the agent, and a session cannot send a header
    /// it was not handed.
    ///
    /// Empty is the ordinary Conversation, and the root it built before there
    /// were any.
    mcp_servers: Vec<crate::settings::AttachedServer>,

    /// And the Skill Packs this Conversation attached that are loaded on this
    /// device, by name, read at the same moment — each bound read-only beside
    /// the shipped ones, and no other pack written out beside them. See
    /// [`Skills::bound`].
    ///
    /// Empty is the ordinary Conversation, and a Profile's login.
    packs: Vec<String>,

    /// Where the session inside reaches Verkstead: this Conversation's own base
    /// URL, which is what `verkstead ask` puts its Sets to.
    ///
    /// `None` for a Profile's login, which has no Conversation to ask from and
    /// so is told of no server at all — see [`Sandbox::for_login`].
    server: Option<String>,

    /// Everything bound beyond that surface: the Conversation's companion repos
    /// first, each by its own mode, then what the installation's Sandbox
    /// Configuration asked for, and then what the settings file adds to it.
    ///
    /// The companions first because a bind is applied in the order it is given,
    /// so a configured cache inside a read-only companion's tree lands over the
    /// read-only bind rather than under it — and a cache that could not be
    /// written to is no cache. The settings-held set last for no stronger reason
    /// than that the two sets compose and one of them has to be second; what
    /// says it is this one is that the other was resolved at startup and this
    /// one is read here.
    binds: Vec<Bind>,

    /// The shell this sandbox was built to run, where it was built to run one.
    ///
    /// `None` is a session: it runs an agent, and `SHELL` is there for whatever
    /// that agent shells out with, so [`SHELL`] is the answer. `Some` is a
    /// Conversation's own terminal, where the shell *is* the command — so
    /// `SHELL` names it, and the machine is told its own environment has already
    /// been said. See [`Sandbox::shelled`].
    shell: Option<String>,

    /// The shared Rust build cache this session gets, or `None` where the human
    /// switched it off or this server has none to give.
    ///
    /// Decided as the sandbox is built rather than held from startup, for the
    /// reason the token and the author are: the switch is in `config.yaml`, the
    /// file is read at every spawn, so flipping it in the workbench applies to
    /// the next session and a running one keeps what it started with.
    build_cache: Option<build_cache::Shared>,

    /// The **Memory Ceiling** a session of this sandbox runs under, or `None`
    /// where this platform bounds what a session reaches and not what it takes
    /// (ADR-0032).
    ///
    /// **A figure rather than a cgroup**, which is why it is here beside the
    /// description rather than inside [`ceiling`]: it is read twice at a launch
    /// — once as the size of the session's `/tmp`, which is part of what the
    /// session may reach, and once as `memory.max` on the cgroup it is placed in
    /// — and two readings of it would be two answers to one question.
    ///
    /// Decided as the sandbox is built rather than held from startup, for the
    /// reason the build cache above is: the figure is a key in `config.yaml`,
    /// the file is read at every spawn, so a ceiling changed in the workbench
    /// applies to the next session and a running one keeps what it started
    /// with. See [`ceiling::in_force`], which is where the file and the
    /// device's own default are put together.
    ceiling: Option<u64>,

    /// The harness on this machine that lends an OpenCode account's login into
    /// a root of its own and takes it back as the session ends — see
    /// [`Sandbox::lending_through`] and [`crate::opencode`]. `None` is every
    /// other harness, and a launch nothing told which binary to run.
    lending: Option<PathBuf>,

    /// And which of the three renderings this description is turned into, and
    /// which platform's names its environment holds.
    ///
    /// Taken off the [`Homes`] the sandbox was built against rather than read
    /// from a `cfg`, for the reason that type carries one: the arm this machine
    /// will never run is still an arm a test can build a sandbox on. Everything
    /// outside a test hands over a `Homes` made with [`Platform::HERE`].
    platform: Platform,

    /// Which Conversation this is, and the Data Directory it is running under.
    ///
    /// What a Windows boundary is written and written down against: the
    /// Conversation, because the entries are its and come off with its Worktree
    /// — see [`entries::Entries::of_conversation`] — and the Data Directory,
    /// because that is where the record of them goes and what the account's own
    /// name is arithmetic over.
    ///
    /// For a Profile's login, which is no Conversation's, it is the id its
    /// boundary is kept under instead — see [`login_boundary`].
    conversation: Option<i64>,
    data_dir: PathBuf,

    /// And the account a session of this Conversation is started as, where this
    /// description is for the platform that has one.
    ///
    /// **The name and the password, worked out where every platform can** — see
    /// [`account::named`], which is arithmetic over the Data Directory, and
    /// `secrets.yaml`, which is where the password is. What is *not* here is
    /// the SID, which only the machine can answer for and which is asked for at
    /// the moment a session starts — see [`Sandbox::command`].
    ///
    /// `None` on the two platforms whose boundary is a wrapper. `Some` with an
    /// empty password on a Windows machine where nothing holds one, which is
    /// what refuses the session in words rather than with a number.
    ///
    /// Said on every platform and read on one, which is what the `allow` is
    /// for: a description is portable — see [`Rendering::as_account`] — so a
    /// Windows sandbox is a thing a test on a Unix builds, and only the
    /// *starting* of one is a call that platform has.
    #[cfg_attr(not(windows), allow(dead_code))]
    session_account: Option<account::Logon>,

    /// And the home of whoever is running the server, which is the human's own
    /// profile on the platform that has one.
    ///
    /// What the `PATH` rule is measured against on all three — see [`per_user`]
    /// for the two whose description carries the grant and
    /// [`granting::entries`] for the one whose boundary writes it: a per-user
    /// tool install is reachable only where it has been granted, and which of a
    /// session's `PATH` entries are per-user is which of them are under this.
    servers_home: PathBuf,

    /// And this launch's hold on the Compile Server, where the spawn took one —
    /// see [`crate::build_cache::Compiles`]. Handed on to what every rendering
    /// leaves to see to, which is held until what it started has been reaped,
    /// so the Compile Server is not started again under it.
    ///
    /// Shared rather than owned, because a sandbox is cloned onto the thread
    /// that renders it: the hold is one, however many copies say it.
    compiles: Option<Arc<Compiles>>,
}

/// What a description comes to on the platform whose boundary is an identity
/// rather than a wrapper — see [`Sandbox::boundary`], which is where the whole
/// of it is.
#[derive(Debug)]
struct Boundary<'a> {
    /// Whose entries these are, and where the record of them goes: the
    /// Conversation, so that what one Conversation's session may reach comes
    /// off when its work stops, and the Data Directory it is running under —
    /// see [`entries::Entries::of_conversation`], which is what puts them
    /// together.
    data_dir: &'a Path,
    conversation: i64,

    /// And what has to be written for the account, in the order the description
    /// said it.
    entries: Vec<granting::Entry>,

    /// Of the paths those entries are on, the ones whose grant is the
    /// installation's — see [`Surface::standing`]. Carried beside the entries
    /// because it is what decides which of them go in the record: everything
    /// here is written, and everything but these is written *down* — see
    /// [`granting::written_down`].
    ///
    /// Said on every platform and read on one, for [`Sandbox::session_account`]'s
    /// reason: what a description comes to is a fact about the description, and
    /// only the writing of an entry is a call one platform has.
    #[cfg_attr(not(windows), allow(dead_code))]
    standing: Vec<PathBuf>,
}

/// What a session's Capture is told as its boundary starts being written, and
/// how many entries there are to write.
///
/// **In the Capture rather than only in the log**, which is where the human
/// already is: the Timeline's row for a session that has started and printed
/// nothing reads the same whether it is writing a boundary or sitting idle, and
/// the one place both are visible from a phone is the session's own record. See
/// [`Sandbox::command_saying`], which says it, and CONTEXT.md's **Capture**,
/// which is where a line of Verkstead's own among a session's terminal bytes is
/// allowed for.
///
/// Worded for somebody who has pressed a button and is waiting: what is
/// happening, how much of it there is, and that the agent comes after it.
fn writing_a_boundary(entries: usize) -> String {
    format!(
        "Verkstead is writing this session's boundary: {entries} access-control entries on \
         this machine's own directories. The agent starts once they are written."
    )
}

/// And what it is told when they are on: how long the whole of it took.
///
/// **The whole of it**, which is the profile emptied and the junctions made as
/// well as the entries themselves — the human waited through all of it, and a
/// number that covered only the writing would be one they could not reconcile
/// with what they sat through. Which stretch of it took the time is the log's
/// business — see [`granting::writing::stretch`].
///
/// Seconds to a decimal place, the way every other span a person reads here is
/// said: a boundary is tenths of a second on a machine doing what it should and
/// minutes on one that is not, and both read plainly this way.
fn wrote_the_boundary(took: std::time::Duration) -> String {
    format!(
        "Verkstead wrote this session's boundary in {:.1} s.",
        took.as_secs_f64()
    )
}

impl Sandbox {
    /// The sandbox a session for `conversation` runs in, under the account
    /// `profile` names.
    ///
    /// Which Profile is the caller's to choose: a Conversation fixes two, and
    /// which of them a session runs under is what the session is for rather than
    /// anything the sandbox can tell.
    ///
    /// `None` where the Conversation has nowhere to run yet — no worktree, or
    /// one git will not own — which is every Conversation before grilling starts
    /// and every one that has been closed. Its handoff directory is made here
    /// where it is not already there, and failing to make one is the same
    /// answer: a bind with nothing behind it is a sandbox that will not start.
    /// A companion whose checkout git will not own is that answer too: it was
    /// made at grill start and the session was told about it, so a sandbox
    /// missing it is not a smaller sandbox but a wrong one. And on the platform
    /// that joins an account in by hard link, an account on another volume from
    /// the Data Directory is the same answer for the same reason — see
    /// [`across_volumes`].
    ///
    /// Git is asked here and the filesystem is written to, so this blocks.
    ///
    /// `model` is the Pairing's, beside the Profile rather than read off it,
    /// because a Pairing is the pair and the model is the half the Profile does
    /// not decide. It is here at all because one backend is told its model by
    /// the configuration this writes rather than on its launch line — see
    /// [`Sandbox::model`], which is where that is said, and where `None` means
    /// what it means.
    ///
    /// `extra` is what the installation's Sandbox Configuration asked for,
    /// resolved once at startup. What the settings file asks for is not a
    /// parameter beside it: `config` is already here, it is already the thing
    /// read afresh at this moment, and a caller passing binds it read out of the
    /// same file would be a second way to say one thing.
    ///
    /// The parameter list is the surface: every one of these is something the
    /// session gets, and spelling them out is what lets a reader of a call site
    /// see the whole of what one is given. A struct grouping them would hide
    /// exactly the thing worth reading. The companions are the one thing not in
    /// it — they come off the Conversation, as its own worktree does, and by the
    /// same rule: the mode on the row decides the bind, and no caller is in a
    /// position to decide otherwise.
    #[allow(clippy::too_many_arguments)]
    pub fn for_conversation(
        conversation: &store::Conversation,
        profile: &store::Profile,
        model: Option<&str>,
        homes: &Homes,
        reachable: &Reachable,
        skills: &Skills,
        verkstead: &Executable,
        handoffs: &Handoffs,
        attachments: &Attachments,
        secrets: &Secrets,
        config: &Config,
        cache: &BuildCache,
        extra: Vec<Bind>,
    ) -> Option<Sandbox> {
        let worktree = conversation.worktree.clone()?;
        let git_dir = crate::worktrees::common_git_dir(&worktree)?;
        let handoff_dir = handoffs.directory(conversation.id)?;
        let home = homes.for_conversation(conversation.id);

        // And whether the account can be joined into that profile at all, which
        // is a question one platform asks — see [`across_volumes`]. Refused
        // here rather than found out as the session is rendered: a hard link
        // that will not be made is a session started into a profile with no
        // account in it, logged out with nothing saying why.
        if let Some(elsewhere) = across_volumes(homes.platform(), home.path(), &profile.account) {
            tracing::error!(
                conversation_id = conversation.id,
                account = %elsewhere.display(),
                profile = %home.path().display(),
                "the Profile's account is on a different volume from the profile a session is \
                 given, and a file is joined into that profile by a hard link, which one volume \
                 is the whole of what it needs — so this session was not started. Move the \
                 account onto the Data Directory's volume, or the Data Directory onto the \
                 account's"
            );

            return None;
        }

        // And the session's root, whose memory
        // store is made in the account here where it is not there yet: each
        // directory of it is a join, and a join of nothing is a session that will
        // not start. Nothing is made where the Profile shares no memory, there
        // being no join to make. Refused the way a handoff directory that cannot
        // be made is.
        let root = root::Root::of(&profile.account, homes.platform(), &git_dir, &worktree)?
            .remembering(profile.memory);

        if let Err(error) = root.made_in_account() {
            tracing::error!(
                conversation_id = conversation.id,
                account = %root.account().display(),
                error = ?error,
                "the account's memory store could not be made in its directory, so a session's \
                 memory and transcript would have nowhere to go and none was started"
            );

            return None;
        }

        let mut binds = companion_binds(conversation)?;
        binds.extend(extra);

        // And what `config.yaml` asks for on top of it, read here for the reason
        // the author and the build cache below are read here: the settings side
        // of Sandbox Configuration is the human's to change from a phone, so a
        // bind added there reaches the next session without the server being
        // restarted. See [`SandboxConfig::settings_binds`] for why an entry that
        // will not resolve is dropped rather than refused.
        binds.extend(SandboxConfig::settings_binds(
            config.sandbox_binds(),
            conversation,
        ));

        Some(Sandbox {
            worktree,
            git_dir,
            account: profile.account.clone(),
            root,
            model: model.map(str::to_owned),
            // Off the config rather than handed in: whether this device is kept
            // by another is a fact about the install, the way the session
            // account below is, and no caller is in a position to say otherwise.
            keeper: keeper_reached_at(config),
            skills: skills.clone(),
            verkstead: verkstead.clone(),
            handoff_dir: Some(handoff_dir),
            // Resolved here rather than handed in, for the reason the handoff
            // directory above is: which directory is this Conversation's is its
            // id, and no caller is in a position to decide otherwise. Made as it
            // is resolved, so every session has it — see [`Attachments::bound`].
            attachments: attachments.bound(Platform::HERE, conversation.id),
            // Read above rather than here: the volume check a Windows profile
            // needs is made before a session is rendered — see [`across_volumes`].
            home,
            // The Conversation's Repo's Author's — see [`Config::author_of`],
            // and [`Config::token_of`] for a mirror's copy — and nothing of any
            // other Author's: a companion contributes none of its own, a
            // sandbox having the one environment. Neither half where there is
            // none: git's own "tell me who you are" and `gh`'s own "not logged
            // in" are the failures worth having.
            github_token: config
                .author_of(conversation.repo.author.as_deref())
                .and_then(|author| config.token_of(author, secrets))
                .map(str::to_owned),
            git_author: config
                .author_of(conversation.repo.author.as_deref())
                .map(Author::git_author)
                .unwrap_or_default(),
            instructions: config.instructions().to_owned(),
            // Resolved here rather than carried as names, so that the one
            // reading of the settings a launch makes is the one every part of
            // it works off — and so that a name the settings no longer declare
            // is gone before anything can be built around it.
            mcp_servers: config.attached_among(&conversation.mcp_servers, secrets),
            // The same way: a pack disabled or removed since it was attached is
            // not loaded, and so is neither bound nor listed.
            packs: skills
                .among(&conversation.skill_packs)
                .into_iter()
                .map(|pack| pack.name)
                .collect(),
            server: Some(reachable.asking_from(homes.platform(), conversation.id)),
            binds,
            shell: None,
            // The descriptors' own, filled in against this machine: which
            // sccache there is, and where a session on this platform reaches it
            // — see [`sccache_inside`], which is read off the same executable
            // the `PATH` above leads with.
            build_cache: cache.shared(config, homes.platform(), verkstead.bin()),
            // And the figure this session is bounded at, where this platform
            // bounds what one takes at all: what `config.yaml` says, and the
            // device's own default where it says nothing — see
            // [`ceiling::in_force`]. Read here for the reason the build cache
            // above is read here: it is the file, read afresh at this moment.
            ceiling: ceiling::in_force(homes.platform(), config),
            platform: homes.platform(),
            conversation: Some(conversation.id),
            data_dir: homes.data.clone(),
            // Both halves off files rather than off the machine, for the reason
            // the token and the author above are: the name comes off the Data
            // Directory — see [`Homes::session_account`] — and the password is
            // in `secrets.yaml`, which is read afresh at every spawn, so an
            // account made an hour after the server started is one the next
            // session runs as.
            session_account: (homes.platform() == Platform::Windows).then(|| {
                account::Logon::of(
                    homes.session_account(),
                    secrets.session_account_password().unwrap_or_default(),
                )
            }),

            servers_home: homes.servers.clone(),
            // Taken by whoever spawns, which is the one that knows it is about
            // to run something — see [`Sandbox::compiling_through`].
            compiles: None,
            lending: None,
        })
    }

    /// The sandbox a Profile's login is run in: the account's root, built the
    /// way a session's is, and nothing of any Conversation's.
    ///
    /// **The same root a session gets, which is the whole point.** A login
    /// written into it is written back to the account by what a session's
    /// ending already does — see [`Sandbox::credentials_closing`] — on each
    /// platform by that platform's own means, so there is no second way for a
    /// login to reach an account to keep in step with the first.
    ///
    /// **No Worktree, no handoff, no server.** It is started in an empty
    /// directory of its own — see [`Home::place`] — and is told of no
    /// Conversation to ask from, because it has none. Nothing the installation
    /// binds is bound either: those are for working on code, and nothing here
    /// does. **No Author either**: a login has no Repo to have one, and
    /// commits nothing — so no `GH_TOKEN` and no `GIT_CONFIG_*` author pairs.
    ///
    /// **On Windows it runs as the session account**, as a session does, behind
    /// a boundary of its own kept under [`login_boundary`] — there being no
    /// Conversation to keep it under — and taken back when the login ends: see
    /// [`login_taken_back`].
    ///
    /// **And bounded the way a session is**, off the same `config.yaml` key read
    /// at this same moment: a login is a harness run in a sandbox, and what the
    /// device says one of those may take is the one figure there is — which is the
    /// whole of what `config` is here for.
    ///
    /// `None` wherever the directory cannot be made or the account cannot be
    /// joined, for [`Sandbox::for_conversation`]'s reasons.
    pub fn for_login(
        profile: &store::Profile,
        homes: &Homes,
        skills: &Skills,
        verkstead: &Executable,
        secrets: &Secrets,
        config: &Config,
    ) -> Option<Sandbox> {
        let home = homes.for_login(&profile.id);
        let place = home.place();

        if let Err(error) = std::fs::create_dir_all(&place) {
            tracing::error!(
                profile_id = profile.id,
                path = %place.display(),
                error = ?error,
                "the directory a Profile's login is started in could not be made, so no login \
                 was started"
            );

            return None;
        }

        if across_volumes(homes.platform(), home.path(), &profile.account).is_some() {
            return None;
        }

        // Started in the place and named after it: Claude names a `projects/`
        // entry for the directory it was started in and trusts it, and a login
        // has the one directory to name, which is said as both halves.
        let root = root::Root::of(&profile.account, homes.platform(), &place, &place)?
            .remembering(profile.memory);

        if root.made_in_account().is_err() {
            return None;
        }

        Some(Sandbox {
            worktree: place.clone(),
            git_dir: place,
            account: profile.account.clone(),
            root,
            // A login runs no model: the human is signing an account in, and the
            // configuration written for it names none — see [`Sandbox::model`].
            model: None,
            // And reaches no model server either, for the same reason: what a
            // login is for is the account's own credentials, and a provider
            // found on a loopback wants none — see [`Sandbox::keeper`].
            keeper: None,
            skills: skills.clone(),
            verkstead: verkstead.clone(),
            handoff_dir: None,
            attachments: None,
            home,
            // No token and no author: a login has no Repo, so it has no Author
            // to be, and it commits nothing.
            github_token: None,
            git_author: GitAuthor::default(),
            instructions: String::new(),
            mcp_servers: Vec::new(),
            packs: Vec::new(),
            server: None,
            binds: Vec::new(),
            shell: None,
            build_cache: None,
            // Bounded the way a session is, off the same key: a login is a harness
            // run in a sandbox of its own, and the one figure the device has for
            // what one of those may take is this — see [`ceiling::in_force`].
            ceiling: ceiling::in_force(homes.platform(), config),
            platform: homes.platform(),
            conversation: Some(login_boundary(&profile.id)),
            data_dir: homes.data.clone(),
            // Off the same two files a session's is, and for its reason — see
            // [`Sandbox::for_conversation`].
            session_account: (homes.platform() == Platform::Windows).then(|| {
                account::Logon::of(
                    homes.session_account(),
                    secrets.session_account_password().unwrap_or_default(),
                )
            }),
            servers_home: homes.servers.clone(),
            compiles: None,
            lending: None,
        })
    }

    /// The same sandbox, holding `compiles` for as long as what it starts runs
    /// — see [`crate::build_cache::BuildCache::compiling`], which handed it out.
    pub fn compiling_through(mut self, compiles: Compiles) -> Sandbox {
        self.compiles = Some(Arc::new(compiles));
        self
    }

    /// The same sandbox, with the harness on this machine that lends the
    /// account's login into the root and takes it back again — see
    /// [`Sandbox::lending`].
    ///
    /// **Only OpenCode has anything to do with it**, its login being rows in a
    /// store rather than a file: every other harness's is joined in, and a
    /// sandbox given no harness here lends nothing. Said by the caller rather
    /// than looked for here, because what a launch runs is the caller's answer —
    /// a Profile's own binary, or whatever stands where every type's goes for a
    /// suite to prove this without an install.
    pub fn lending_through(mut self, program: PathBuf) -> Sandbox {
        self.lending = Some(program);
        self
    }

    /// The same sandbox, built to run `shell`: `SHELL` names it inside, where a
    /// session's says [`SHELL`].
    ///
    /// Which shell is said by the caller rather than worked out here, because
    /// which one a human gets is the terminals' business and not the sandbox's —
    /// see [`crate::terminals`], the one caller, which runs that shell as the
    /// command as well as naming it here.
    pub fn shelled(mut self, shell: &str) -> Sandbox {
        self.shell = Some(shell.to_owned());
        self
    }

    /// Where a session finds the sccache it compiles through — see
    /// [`sccache_inside`], which is the whole of the answer and is shared with
    /// the compile server.
    ///
    /// Read off the executable rather than said again, so that the one answer
    /// about where a directory of Verkstead's own is on this machine serves
    /// both of the things in it.
    fn sccache_inside(&self, sccache: &Path) -> PathBuf {
        sccache_inside(self.platform, self.verkstead.bin(), sccache)
    }

    /// `argv` as it will be run inside the sandbox, by whichever mechanism this
    /// machine has one — and what is left to see to once it has gone.
    ///
    /// The command is not put through a shell: what runs inside is an argument
    /// vector the orchestrator built, and a shell between it and the sandbox
    /// would be one more thing to quote for.
    ///
    /// **The second half is held for as long as the first one runs**, and asked
    /// to close when it has gone: a rendering that joined the account into a
    /// session's profile by hard link is one whose ending has something left to
    /// do about a file the session replaced rather than wrote. Whoever started
    /// the process is who holds it — a session's relay and a Conversation
    /// Terminal's follow loop, the two things that know when what they started
    /// is over. On the two platforms whose links follow their own target it is
    /// at most a Claude session's login — see [`Sandbox::credentials_closing`]
    /// and [`Closing`].
    ///
    /// **And it can refuse**, on the platform whose boundary is an identity: an
    /// account this machine has never heard of, an account nothing holds a
    /// password for, a boundary that cannot be written down and a grant that
    /// will not be written are all a session that would otherwise run behind no
    /// boundary at all, or behind one nothing could ever take back — which is
    /// the one thing ADR-0014 refuses (Q18). What comes back says which, and the
    /// caller starts nothing — the same answer a missing `bwrap` gets on Linux,
    /// and there is no unsandboxed session to fall back to. The two platforms
    /// with a wrapper never refuse here.
    pub fn command<S: AsRef<OsStr>>(&self, argv: &[S]) -> std::io::Result<(Rendering, Closing)> {
        self.command_saying(argv, &|_| {})
    }

    /// The same, with somewhere to put what this launch says about itself while
    /// it is happening.
    ///
    /// **Which on one platform is the reason a session takes so long to
    /// start.** A boundary is access-control entries written on real
    /// directories, and a first one took 112 s with a Conversation showing a
    /// session starting and nothing whatever to say why — the log said it, and
    /// nobody opens a log from a phone. So a line goes out as the writing
    /// starts and another as it ends, and what the caller does with them is put
    /// them where the human is already looking: the session's own Capture — see
    /// [`writing_a_boundary`] and [`wrote_the_boundary`], which is where the
    /// words are.
    ///
    /// **Said as they happen rather than handed back at the end**, which is the
    /// whole point: a line that arrives once the 112 s is over says nothing
    /// anybody needed during it. So this blocks and `saying` is called from
    /// inside it, and a caller that wants the first line readable while the
    /// second is still coming runs this where blocking costs nothing and reads
    /// them off as they arrive — see [`crate::sessions::Sessions::start`].
    ///
    /// Nothing is said at all on the two platforms whose sandbox is a wrapper:
    /// there are no entries to write, so there is nothing happening that a
    /// session start does not already account for.
    pub fn command_saying<S: AsRef<OsStr>>(
        &self,
        argv: &[S],
        saying: &dyn Fn(&str),
    ) -> std::io::Result<(Rendering, Closing)> {
        // The root, which the next launch into it shares for as long as
        // something is running in it rather than build again from under it,
        // and the HOME it is in, which is emptied only while nothing of the
        // Conversation is running in any root of it — see [`sharing`]. Held by
        // what is left to see to, so it is running until that has been seen
        // to.
        let ((rendering, closing), share) =
            self.home
                .sharing
                .launched(self.home.built(), self.root.named(), |launch| {
                    self.launched(argv, launch, saying)
                })?;

        let closing = closing.sharing(share);

        Ok((
            rendering,
            match &self.compiles {
                Some(compiles) => closing.compiling(compiles.clone()),
                None => closing,
            },
        ))
    }

    /// The same, told whether this launch builds its root or shares one that
    /// is already running, and the baseline its `.claude.json` copy is merged
    /// against.
    fn launched<S: AsRef<OsStr>>(
        &self,
        argv: &[S],
        launch: sharing::Launch,
        saying: &dyn Fn(&str),
    ) -> std::io::Result<(Rendering, Closing)> {
        let surface = self.surface(argv, &launch);

        // Worked out before the rendering and used after it, so that a build
        // for a machine with no identity to make still says what one would be
        // — see [`Sandbox::boundary`].
        let boundary = self.boundary(&surface);

        // And said in the log wherever there is one, which is where somebody
        // reading why a Windows session reached what it reached starts. *Asks
        // for* rather than *was given*: this is the description, and whether
        // the machine wrote any of it is the arm below.
        if let Some(boundary) = &boundary {
            tracing::debug!(
                conversation_id = boundary.conversation,
                data_dir = %boundary.data_dir.display(),
                entries = boundary.entries.len(),
                "this session's description asks to run as this installation's own local \
                 account with this many access-control entries on real directories"
            );

            // And the same thing where the human is looking rather than in a
            // log: from here to the end of this is the stretch a session spends
            // starting with nothing on its Timeline to say why, and the line
            // has to be out before a word of the boundary is written for it to
            // be readable while it is being written — see
            // [`Sandbox::command_saying`].
            saying(&writing_a_boundary(boundary.entries.len()));
        }

        // The process first, because it is what makes the description true on
        // the filesystem: the profile is emptied, the account junctioned in and
        // the temporary directory made here, and an entry cannot be written on
        // a path nothing has put there yet.
        //
        // Timed where a boundary follows it: emptying a profile and making the
        // junctions is the first stretch of a slow Windows start, and it is
        // outside every clock the writing keeps — see
        // [`granting::writing::stretch`], which is what says so in the log.
        //
        // And the same instant is where the Capture's own reckoning starts,
        // because what it reports is what the human waited through rather than
        // what one half of the work cost — see [`wrote_the_boundary`].
        let began = std::time::Instant::now();

        #[allow(unused_mut)]
        let (mut rendering, mut closing) = rendered(self.platform, &surface);

        #[cfg(windows)]
        if boundary.is_some() {
            granting::writing::stretch(
                "profile emptied and junctions made for its entries to go on",
                began,
            );
        }

        // And the cgroup this session runs under its Memory Ceiling in, where
        // the machine has a subtree to make one in — see [`ceiling`].
        //
        // **After the rendering and before the process.** The three keys are
        // written into a cgroup that is still empty, so there is no moment at
        // which something of the session is inside an unbounded one; and the
        // rendering carries the directory rather than the pid being written
        // from out here, so the session joins between its own fork and its exec
        // — see [`Rendering::under_a_ceiling`].
        //
        // **A ceiling that could not be made does not refuse the session.** It
        // is a bound on what a session may *take* rather than on what it may
        // reach, so a session without one reaches nothing it would not have
        // reached anyway — which is the whole of the difference from the
        // boundary below, where a session that cannot be bounded is a session
        // that does not start. Said in the log naming the Conversation, which
        // is the one thing the subtree cannot say for itself.
        if let Some(bytes) = self.ceiling()
            && let Some(subtree) = ceiling::held()
        {
            match subtree.opening(bytes) {
                Ok(opened) => {
                    rendering.under_a_ceiling(opened.dir());
                    closing = closing.bounded_by(opened);
                }
                Err(error) => tracing::error!(
                    error = ?error,
                    conversation_id = self.conversation,
                    "a cgroup for this session to run under a memory ceiling in could not be \
                     made, so it runs with none and a runaway inside it grows against the \
                     whole machine"
                ),
            }
        }

        // And an OpenCode session's login, which is no file and so is lent
        // rather than joined: into the root the rendering has just built, and
        // back out of it as the session ends — see [`Sandbox::lent_a_login`].
        if let Some((program, root, account)) = self.lent_a_login(launch.builds) {
            closing = closing.lending(program, root, account);
        }

        // And a Claude session's login, where the root it is in cannot be
        // trusted to have written it to the account by itself — see
        // [`Sandbox::credentials_closing`].
        if let Some((host, inside, rejoin)) = self.credentials_closing(&self.root, &surface) {
            closing = closing.and(host, inside, rejoin);
        }

        // And its `.claude.json`, which is a copy on every platform — see
        // [`Sandbox::config_closing`]. Or a Grok Build login on Linux, which is
        // a copy too — see [`Sandbox::login_closing`]. Never both, a root being
        // one harness's.
        if let Some((host, copy)) = self
            .config_closing(&surface, &launch.baseline)
            .or_else(|| self.login_closing(&surface, &launch.baseline))
        {
            closing = closing.merging(host, copy, launch.baseline);
        }

        #[cfg(windows)]
        if let Some(boundary) = &boundary {
            // What the machine says about the paths this description refuses,
            // read before a word of it is written: a refusal cuts the
            // inheritance on the path it refuses, so this is the last moment at
            // which anything can tell whether that path was inheriting to begin
            // with — see [`granting::writing::inheriting`].
            //
            // **After the rendering and before a word of the boundary**, which
            // is the one window in which the answer is the machine's own. It
            // cannot be read any earlier: what a description refuses is a path
            // *inside* the profile, reached through the junction the rendering
            // has just made, and there is nothing at that name until then. And
            // it cannot be read any later, because anything Verkstead writes to
            // an access-control list in the meantime is something this reading
            // would then be answering about rather than about the machine as
            // the session found it.
            //
            // And timed, like each of the four below it: every one of them is
            // work a boundary does before an entry is written, and a slow start
            // that went into one of them said nothing about which — see
            // [`granting::writing::stretch`].
            let began = std::time::Instant::now();
            let cut = granting::writing::inheriting(&boundary.entries);
            granting::writing::stretch("paths read for which of them were inheriting", began);

            // The identity, resolved rather than made: there is one account for
            // the whole installation — see [`account`] — so what a session start
            // does here is ask the machine about a name it worked out and read
            // back the SID every entry below is written for. A machine with no
            // such account, or nothing holding its password, refuses the session
            // in words that name the verb to run.
            let began = std::time::Instant::now();
            let account = self.session_account()?;
            granting::writing::stretch("session account resolved on the machine", began);

            let began = std::time::Instant::now();
            let entries = entries::Entries::of_conversation(
                boundary.data_dir,
                boundary.conversation,
                account.name(),
                account.sid().text(),
            )?;
            granting::writing::stretch("Conversation's record of its entries opened", began);

            // Remembered before it is written, and remembered by the
            // Conversation's entries rather than by the session: an entry is
            // this Conversation's and comes off when its work stops — see
            // [`entries::Entries::wrote`], which is also where the order is.
            let began = std::time::Instant::now();
            entries.wrote(
                granting::written_down(&boundary.entries, &boundary.standing),
                cut.clone(),
            )?;
            granting::writing::stretch("entries written down before they were written", began);

            // And the other half of the same list, in the machine's own record
            // rather than this Conversation's: nothing sweeps a standing entry,
            // so removing the account is the one thing that ever takes one off
            // and this is what it reads — see
            // [`granting::remembering::standing_wrote`].
            let began = std::time::Instant::now();
            granting::remembering::standing_wrote(
                boundary.data_dir,
                account.name(),
                account.sid().text(),
                &granting::standing_among(&boundary.entries, &boundary.standing),
            )?;
            granting::writing::stretch("machine's record of the standing entries written", began);

            granting::writing::write(&boundary.entries, account.sid().text(), &cut)?;

            rendering.as_account(account::Logon::of(account.name(), account.password()));

            // And the image a launcher verb is run out of, which is what makes
            // a console on the far side of the boundary — see
            // [`Rendering::launched_by`]. Said whether or not this rendering is
            // headed for a console: a description says what it is, and the arm
            // that puts a process on one is what reads it.
            rendering.launched_by(self.verkstead.inside());

            closing = closing.behind(entries);
        }

        // And the other end of the line said above: how long the human waited,
        // said once the last entry is on. Outside the arm that writes them so
        // that the two are one pair — a description with a boundary in it says
        // both or neither, and a boundary that refused says neither, the
        // refusal itself being what the caller puts in front of the human
        // instead.
        if boundary.is_some() {
            saying(&wrote_the_boundary(began.elapsed()));
        }

        Ok((rendering, closing))
    }

    /// The boundary this description asks for on the platform whose boundary is
    /// an identity: whose identity it is, and every access-control entry that
    /// has to be written for it.
    ///
    /// `None` on the two platforms that hide behind a wrapper, where what a
    /// session may reach is said to `bwrap` or to a policy and there is no
    /// identity in it at all.
    ///
    /// **Worked out here rather than inside the Windows arm**, for the reason
    /// [`rendered`] renders on every machine: what a description comes to is a
    /// fact about the description, and only the *writing* of an entry is a call
    /// one platform has. So what a session would be granted is readable
    /// wherever these are read — see [`granting::entries`], whose own tests ask
    /// it on a machine that has never had an access-control list, the way the
    /// bwrap tests read flags nothing runs.
    fn boundary(&self, surface: &Surface) -> Option<Boundary<'_>> {
        (self.platform == Platform::Windows).then(|| Boundary {
            data_dir: &self.data_dir,
            conversation: self
                .conversation
                .expect("a sandbox for the Windows platform is a Conversation's or a login's"),
            entries: granting::entries(surface, Some(&self.servers_home)),
            standing: granting::standing_of(surface, Some(&self.servers_home)),
        })
    }

    /// The account this session is started as, resolved on the machine — or a
    /// refusal saying which half of it is not there.
    ///
    /// **The one thing about the boundary this description cannot say on its
    /// own.** The name and the password came off a Data Directory and a
    /// settings file when the sandbox was built and travel with it anywhere;
    /// the SID is the machine's answer about that name, and it is asked for
    /// here, at the moment a session starts, so that an account made since the
    /// server came up is one this session can run as.
    ///
    /// **And it refuses in words.** A machine with no such account and a
    /// machine whose `secrets.yaml` holds no password for one are two different
    /// things to do about, so [`account::Missing`] says which and names the
    /// elevated verb — and what the caller does with either is start nothing.
    #[cfg(windows)]
    fn session_account(&self) -> std::io::Result<account::machine::Account> {
        let logon = self
            .session_account
            .as_ref()
            .expect("a sandbox for the Windows platform names the account its sessions run as");

        let (what, which) = match self.conversation {
            Some(key) if key < 0 => (format!("the login of Profile {}", -key), "login"),
            key => (
                format!("a session of Conversation {}", key.unwrap_or_default()),
                "session",
            ),
        };

        account::machine::Account::resolving(logon).map_err(|missing| {
            std::io::Error::other(format!(
                "{what} runs as this installation's own local account and there is not one, so \
                 no {which} was started: {missing}",
            ))
        })
    }

    /// The **Memory Ceiling** a session of this sandbox runs under — see the
    /// field, which is where the whole of it is.
    fn ceiling(&self) -> Option<u64> {
        self.ceiling
    }

    /// And what that mechanism is given: everything a session may reach, said
    /// once.
    ///
    /// **The order is the description**, because a path said twice is the
    /// second one — see [`surface`]. Which is why the account lands after the
    /// directory it goes inside, and why the handoff directory is after the
    /// temporary filesystem that would otherwise be over it.
    fn surface<S: AsRef<OsStr>>(&self, argv: &[S], launch: &sharing::Launch) -> Surface {
        // What a session searches for a program in, said once: Verkstead's own
        // directory and then the machine's own half of it — see [`path`]. Read
        // twice below, and both readings are of this one value: what a session
        // is granted has to be the directories a session is told about, and two
        // composings would be two answers to the one question.
        let session_path = path(self.platform, self.verkstead.bin());

        // The floor every sandbox of Verkstead's stands on — see
        // [`on_the_machine`], which is where the compile server outside every
        // session gets the same one.
        //
        // With the ceiling as the size of the `/tmp` in it, which is the one
        // thing a session's floor and the compile server's differ in: a session
        // runs under a Memory Ceiling and its `/tmp` is memory, so an unsized
        // one would be the same runaway by a path the ceiling does not see
        // (ADR-0032). A platform with no ceiling says no figure, which is what
        // [`Sandbox::ceiling`] answers there.
        let mut surface = on_the_machine(self.platform, self.worktree.clone(), self.ceiling());

        // HOME before anything that goes inside it: the directory has to be
        // there for the account to land in, and everything else about it stays
        // absent.
        //
        // **Emptied only where nothing of the Conversation is still running in
        // it** — see [`sharing`]. On Linux it is a directory made inside the
        // namespace, so nothing of the host's goes with it and every launch
        // says the same thing; on the other two it is the Conversation's own
        // directory on the host, holding the root of every launch there, and a
        // terminal starting beside a session would empty that session's root
        // out from under it.
        surface.made(self.emptied_or_kept(self.home.path().to_owned(), launch));

        // And the rest of the profile on the platform that has one: its two
        // halves, and the temporary directory inside the second — where a
        // Windows session writes what it throws away rather than into the one
        // everybody on the box shares. After the profile, because all three are
        // under it and what emptied that would take them with it. See
        // [`windows_profile`], and [`on_the_machine`] for the two platforms
        // that say the temporary one before ever reaching here.
        //
        // Kept rather than emptied where the profile above it is, and for its
        // reason: they are inside it, so what the running launch has in them is
        // its own.
        if self.platform == Platform::Windows {
            for made in windows_profile(self.home.path()) {
                surface.made(match made {
                    Access::Empty(path) => self.emptied_or_kept(path, launch),
                    made => made,
                });
            }
        }

        // And everything that `PATH` names which a session has to be granted as
        // well as told about: the per-user directories it is to look for a
        // program in, and the installs the programs in them link into — see
        // [`reaching`], which is where the rule and its bounds are and which the
        // compile server outside every session goes through too. What is on this
        // `PATH` is the human's own order, so what a session finds is the
        // harness they actually installed rather than whichever one the
        // machine's packages hold.
        //
        // **The `PATH` a session gets rather than one composed again beside
        // it**, which is what makes this the entries a session really searches:
        // the value said below is the value read here.
        //
        // **After the empty HOME**, because on Linux that HOME *is* the
        // server's own home and these are inside it: a bind said before it is
        // one the directory made over it takes away again. And ahead of the
        // account, so that what is said later still stands over them.
        reaching(
            self.platform,
            &session_path,
            &self.servers_home,
            &mut surface,
        );

        surface
            .own(&self.worktree, Reach::ReadWrite)
            .own(&self.git_dir, Reach::ReadWrite);

        // And the account, as a root built in its place — see
        // [`Sandbox::root_described`], which is what a session is given of its
        // account's directories — and for Claude a copy of the file half beside
        // it — see [`Sandbox::config_described`].
        self.root_described(&self.root, launch.builds, &mut surface);

        if let Some(config_file) = crate::harness::of(self.account.agent_type())
            .and_then(|harness| harness.copied(&self.account))
        {
            self.config_described(&self.root, config_file, launch.builds, &mut surface);
        }

        // After the temporary filesystem and the empty HOME alike, because on
        // one platform or the other it is inside each of them: a tmpfs would
        // otherwise land over it and leave the session writing its handoff into
        // memory nothing outside will ever read, and an emptied HOME would take
        // the link away again. Which of the two it is under is
        // [`handoffs::inside`]'s, and this is the one place a session reaches
        // it.
        if let Some(handoff_dir) = &self.handoff_dir {
            surface.elsewhere(handoff_dir, self.home.handoffs(), Reach::ReadWrite);
        }

        // The skills, at a path of Verkstead's own outside HOME entirely — what
        // a session reads there is what this binary ships. Read-only, because
        // what a session is grilled by is the product's and not a file the
        // session can rewrite mid-run.
        //
        // Where a bind can make that path, this is one; where none can, the
        // path a session is told to read is the one they are really written at
        // and the two sides of this are the same directory — see
        // [`crate::skills::Skills::inside`].
        //
        // A pack at a time — the shipped ones, and those this Conversation
        // attached — so a session reaches the packs it was given and none of
        // the others written out beside them.
        for (host, inside) in self.skills.bound(&self.packs) {
            surface.elsewhere(host, inside, Reach::ReadOnly);
        }

        // And the files the human attached to this Conversation, beside them in
        // that same directory — read-only, because the copy is the record and an
        // agent that wants to work on a file copies it into the Worktree.
        //
        // After the temporary filesystem and the empty HOME for the handoff
        // directory's reason, and after the skills because both are in the one
        // directory of Verkstead's own: neither covers the other, and the two
        // read as one thing where a reader looks for them. A Conversation with
        // nothing attached is bound over an empty directory rather than left
        // without one — see [`crate::attachments::Attachments::bound`], which is
        // where the whole of that is — and is told nothing about it either way.
        if let Some(attached) = &self.attachments {
            surface.elsewhere(attached.host(), attached.inside(), Reach::ReadOnly);
        }

        // **And nothing covers the account's own skills any more.** Claude's
        // were hidden under an empty directory, or refused where no mount can
        // make one, while a session was joined to the whole account. A built
        // root has none of the account's skills in it to hide — see [`root`].
        //
        // A plugin harness's, a Grok Build or an OpenCode root has none of them either.
        // OpenCode's two global paths — `~/.claude/skills` and
        // `~/.agents/skills` — sit under a HOME that is fresh inside, so there is
        // nothing at either to hide.

        // And the binary the session asks with, in a directory of its own that
        // goes first on `PATH` — see [`Executable`]. One file: what is on that
        // `PATH` entry is the image and nothing the host put beside it.
        //
        // **And deliberately not standing**, unlike the directory it is inside —
        // see [`Surface::standing`], and [`granting::on_the_path`] for that
        // directory, which is a `PATH` entry and is granted as one. What is here
        // is the image *file*, and a file has no tree beneath it for an entry to
        // be propagated through: writing one costs what writing one ought to
        // cost, so there is nothing to buy by leaving it and a mark on the
        // human's own binary to be paid for by leaving it. It comes off with the
        // Conversation, which is what `sandbox_windows` asserts of every path a
        // description grants.
        surface.elsewhere(
            self.verkstead.path(),
            self.verkstead.inside(),
            Reach::ReadOnly,
        );

        // And what the languages this session is set up for are given: each
        // directory a loaded descriptor's variables point into, writable at its
        // own place, and the sccache that compiles into one of them read-only in
        // the directory the binary above just made. After the empty HOME, so
        // that a cache under the server's own home — which is where it is when
        // nobody has configured one — is inside it rather than wiped by it. See
        // [`crate::languages`], and [`crate::build_cache`].
        if let Some(cache) = &self.build_cache {
            for dir in cache.dirs() {
                // Standing, for [`Surface::standing`]'s reason: one store for
                // the machine, written for the one account every session runs
                // as, and the same grant whichever Conversation is behind it.
                surface.own(dir, Reach::ReadWrite).standing(dir);
            }

            if let Some(sccache) = cache.sccache() {
                surface.elsewhere(sccache, self.sccache_inside(sccache), Reach::ReadOnly);
            }
        }

        // And the `gh` extension a stack is synced with, at the one path `gh`
        // looks for an extension in — see [`stack_extension`], which is what
        // resolves it off the `PATH` above, and [`gh_stack_inside`], which is
        // the place. A session is *placed* this rather than told it, `gh`
        // having no variable that names where an extension is.
        //
        // **The file and not the data directory it is under.** Everything else
        // beneath `~/.local/share` stays a session's own to write, which is
        // what `XDG_DATA_HOME` pointing at a read-only tree would have taken
        // away from every XDG tool a session runs.
        //
        // **After the empty HOME**, which is the directory this is inside: a
        // bind said before it is one the directory made over it takes away
        // again. The parents are bwrap's to make, as they are for every other
        // bind landing inside that HOME.
        //
        // **And deliberately not standing**, for the reason the image above is
        // not — see [`Surface::standing`]. It is one file, so there is no tree
        // beneath it for an entry to be propagated through and nothing to buy
        // by leaving one on it; and the file is the machine's own, which on the
        // platform where standing means anything is a mark left on somebody
        // else's install. The grant is Linux's alone for now either way.
        if let Some(extension) = stack_extension(self.platform, &session_path) {
            surface.elsewhere(
                extension,
                gh_stack_inside(&self.home.path().join(DATA_INSIDE_HOME)),
                Reach::ReadOnly,
            );
        }

        for bind in &self.binds {
            surface.own(&bind.path, bind.reach);
        }

        surface
            .set("HOME", self.home.path())
            .set(PATH, &session_path)
            // Which shell is inside, for the same reason `PATH` is said here:
            // the environment is cleared, so a tool that shells out reaches for
            // whatever this holds — and with nothing in it, it would fall back
            // to whatever login shell the passwd file gives the user the server
            // happens to run as. A terminal says the shell the human is actually
            // typing into — see [`Sandbox::shelled`].
            .set("SHELL", self.shell.as_deref().unwrap_or(SHELL))
            // And what kind of terminal a session is on, which is a fact about
            // the pseudo-terminal Verkstead opened for it rather than about the
            // sandbox — see [`crate::terminal`]. Said because nothing else
            // would: the environment is cleared, and an interface told nothing
            // draws for the dumbest terminal it knows about.
            .set("TERM", terminal::TERM)
            // And which backend this session is, which is what tailors the
            // Guide it reads — see [`AGENT_TYPE`]. Off the account's own shape,
            // so nothing has to be plumbed through to say which agent is being
            // launched.
            .set(AGENT_TYPE, self.account.agent_type().word());

        // What makes a session's Question Sets its own Conversation's. The
        // variable the bundled CLI reads, scoped to one Conversation, so nothing
        // is inferred from the project or the branch — two Conversations against
        // one Repo would be indistinguishable by either.
        if let Some(server) = &self.server {
            surface.set("VERKSTEAD_SERVER", server);
        }

        // And the names nothing on Windows runs without, which the two Unixes
        // have no equivalent of — see [`windows_names`].
        if self.platform == Platform::Windows {
            for (name, value) in windows_names(self.home.path()) {
                surface.set(name, value);
            }
        }

        // And that this machine's own environment has already been said — see
        // [`NIXOS_ENVIRONMENT_DONE`], which is what stops a shell rebuilding
        // the `PATH` above out of the host's profile the moment it starts.
        //
        // **Every sandbox, rather than only one built to run a shell.** A
        // terminal *is* a shell and a session *runs* them, one per command the
        // agent gives — so a session's rendering saying nothing was a session
        // whose composed `PATH` was rebuilt in front of it on this kind of
        // host, which is the half ADR-0013 did not reach.
        surface.set(NIXOS_ENVIRONMENT_DONE, "1");

        // And what this session's harness is told about itself, which no
        // other harness reads — see [`crate::harness::Harness::environment`] —
        // and what it is told about the model it runs, which is one harness's
        // again and is asked of the same place for that reason: see
        // [`crate::harness::Harness::environment_on`].
        if let Some(harness) = crate::harness::of(self.account.agent_type()) {
            for (name, value) in harness
                .environment(self.platform)
                .into_iter()
                .chain(harness.environment_on(self.model.as_deref()))
            {
                surface.set(name, value);
            }
        }

        // And where the toolchain that build runs is, on a machine whose Rust
        // is rustup's — see [`toolchains`], which is where the rule is and
        // which granted the directory a moment ago as part of what the `PATH`
        // above implies. Said because it cannot be found: a sandbox has a
        // profile of its own, and rustup resolving its default against that one
        // is a `rustc` that will not choose a version to run.
        if let Some(rustup) = toolchains(self.platform, &session_path, &self.servers_home) {
            surface.set(RUSTUP_HOME, rustup);
        }

        // Where a build inside puts what it downloads and what it compiles, for
        // every language that is switched on — see [`crate::languages`], which
        // is where the names and the values are said and this is where they are
        // set. Nothing but a build of that language ever reads any of them,
        // which is what makes them safe to set for every session whatever the
        // repository holds.
        //
        // `CARGO_INCREMENTAL` is deliberately not among them. Cargo compiles
        // dependencies non-incrementally already, which is exactly what sccache
        // can cache; the workspace's own crates stay incremental in the
        // worktree's `target/`, and turning that off to feed the cache would
        // trade the fast half of every build for the slow half of one.
        //
        // Two things this loses to, both on purpose. A project that sets
        // `build.rustc-wrapper` in its own `.cargo/config.toml` is overridden,
        // because cargo gives the environment precedence — rare, and accepted. A
        // project whose dev shell exports these itself wins instead, because
        // `nix develop` layers its environment over this one — which is a
        // project saying what its own build needs, and is working as intended.
        //
        // A capability's own variables are among them only where this server
        // can offer it: without an sccache what is left is a cache of downloads
        // and nothing else — see [`crate::languages`] — and a `RUSTC_WRAPPER`
        // naming a path that is not inside would be every Rust build inside
        // failing rather than one running uncached.
        //
        // Which used to be the whole of what a Windows session got, there never
        // being one to point at there — see
        // [`crate::build_cache::compiles_through_an_sccache`], which is where
        // that is decided and where the history of it is. A session on that
        // platform is pointed at one like any other now, at the path the sccache
        // really is, granted read-only to the account the session runs as.
        //
        // What that wrapper reaches is the compile server Verkstead is running
        // outside, over the host's network — see
        // [`crate::build_cache::BuildCache::compiling`], which is what puts one
        // up before a session that compiles starts. The `SCCACHE_DIR` beside it
        // is not redundant: it is what the client would start a server of its
        // own into if Verkstead's were somehow missing, and that server should
        // write into the machine's one cache like every other.
        if let Some(cache) = &self.build_cache {
            for (name, value) in cache.env() {
                surface.set(name, value);
            }
        }

        // What `gh` inside authenticates as, which it reads from here without
        // being told to and without a file anywhere. Set only where there is one
        // to set: `GH_TOKEN` present and empty is a login `gh` fails on obscurely
        // where its absence is a login it says plainly it does not have.
        if let Some(token) = &self.github_token {
            surface.set("GH_TOKEN", token);
        }

        // And the whole of git's configuration, in the environment for the same
        // reason: there is no file inside for it to be in.
        let git_config = self.git_config();

        for (n, (key, value)) in git_config.iter().enumerate() {
            surface
                .set(&format!("GIT_CONFIG_KEY_{n}"), key)
                .set(&format!("GIT_CONFIG_VALUE_{n}"), value);
        }

        surface
            .set("GIT_CONFIG_COUNT", git_config.len().to_string())
            // And nothing git cannot answer for itself is asked of anybody.
            // Nobody is at this terminal: a push with no usable credentials has
            // to come back saying so, where a prompt for a username would be a
            // session sitting on a pty until something noticed.
            .set("GIT_TERMINAL_PROMPT", "0");

        surface.running(argv);

        surface
    }

    /// What a session is given of its account where a root is built for it:
    /// the root, and what is joined into it — see [`root`].
    ///
    /// **Built on the host and joined in.** Each directory the root is made of
    /// is emptied and made in the Conversation's own directory under the Data
    /// Directory: one for Claude, a plugin harness and Grok Build, and up to two for
    /// OpenCode — see [`root::Root::built`]. Each is then put where the harness
    /// looks, which is a bind on Linux and on a Mac is where it already is, and
    /// the account's login and memory store are joined into them — the store
    /// only where the Profile shares its memory, and empty directories of the
    /// root's own where it does not. Nothing else of the account is said, so
    /// nothing else of it is there.
    ///
    /// **Except a Grok Build login on Linux, which is a copy** written into the
    /// root rather than a bind — see [`root::Root::login_copied`] — and merged
    /// back as the session ends — see [`Sandbox::login_closing`].
    ///
    /// **Only the root is emptied on Linux**, and not the Conversation's
    /// directory it is in, where HOME is made inside the namespace instead. A
    /// Conversation's terminal can run under another harness's account than
    /// the session beside it, and each has a root of its own in that directory
    /// — see [`sharing`].
    ///
    /// **And a configuration file of Verkstead's own is written into it**, out
    /// of the account's — see [`root::Root::written`]. Written rather than
    /// joined, so it is never the account's file and nothing of it is written
    /// back.
    ///
    /// **Which is where a plugin harness's, a Grok Build or an OpenCode session is
    /// launched with the Conversation's MCP servers**, each in the form that
    /// harness reads: the account's own are still left out of it, and
    /// Verkstead's go in beside what it carries — see [`Sandbox::mcp_servers`],
    /// read as the sandbox was built. A Claude session's go in its
    /// `.claude.json` copy instead — see [`Sandbox::config_described`].
    ///
    /// **And where an OpenCode session is told which model to run**, which no
    /// other backend's file says anything about: opencode 2 takes no model on
    /// its line, so the Pairing's goes in here — see [`Sandbox::model`].
    ///
    /// **And the settings page's instructions text beside it**, as the file
    /// that harness reads for global instructions — see
    /// [`root::Root::instructed`]. Written on the same terms and for the same
    /// reason, and not written at all where nobody has typed a text.
    ///
    /// **Neither emptied nor written where `builds` is false**, which is a
    /// root something of the Conversation is still running in, on any
    /// platform: this launch is given it as that one has it, with only a
    /// directory of it that is missing made — see [`sharing`].
    fn root_described(&self, root: &root::Root, builds: bool, surface: &mut Surface) {
        let (built, inside) = (self.home.built(), self.home.path());
        let copied = self.login_copy(root);

        if builds {
            for directory in root.built() {
                surface.made(Access::Built(built.join(directory)));
            }

            // And the directories inside it the files below go into, where
            // the harness writes them deeper than the root itself.
            for furnished in root.furnished_in(built) {
                surface.made(Access::Built(furnished));
            }

            for (path, contents) in root.written(
                built,
                &self.mcp_servers,
                self.model.as_deref(),
                self.keeper.as_deref(),
            ) {
                surface.made(Access::Written { path, contents });
            }

            // And the settings page's one text, as the file this harness reads
            // for global instructions — where there is a text to give.
            if let Some((path, contents)) = root.instructed(built, &self.instructions) {
                surface.made(Access::Written { path, contents });
            }

            // A root that shares no memory has directories of its own, empty,
            // for the session's memory and transcript to be written into.
            for unshared in root.unshared_in(built) {
                surface.made(Access::Built(unshared));
            }

            // A login given as a copy is written as the account has it now.
            // One that cannot be read is not given at all, and the session is
            // logged out rather than handed half a file.
            if let Some(copy) = &copied {
                match std::fs::read(root.credentials()) {
                    Ok(contents) => {
                        surface.made(Access::Written {
                            path: copy.clone(),
                            contents,
                        });
                    }
                    Err(error) => tracing::error!(
                        error = ?error,
                        account = %root.credentials().display(),
                        "the account's login could not be read to copy into a session's root, \
                         so the session starts without one"
                    ),
                }
            }
        } else {
            // Or the root as the launch running in it has it, with any
            // directory of it that is not there made. Which is not the
            // ordinary case — that launch built them — but is what a Profile
            // whose memory switch has been turned off since leaves: an
            // OpenCode root sharing its memory is its config directory alone,
            // and one sharing none wants a data directory beside it that
            // nothing has yet made, and a join out of a directory that is not
            // there is a session that will not start. Made rather than
            // emptied, everything else in the root being the running launch's.
            for directory in root.built() {
                surface.made(Access::Kept(built.join(directory)));
            }
        }

        for directory in root.built() {
            surface.elsewhere(
                built.join(directory),
                inside.join(directory),
                Reach::ReadWrite,
            );
        }

        for (host, joined) in root.joined(inside) {
            if copied.is_some() && host == root.credentials() {
                continue;
            }

            surface.elsewhere(host, joined, Reach::ReadWrite);
        }

        // A directory `PATH` reaches that sits inside one of the root's own
        // directories was said before the root, and on Linux the root's bind would hide it:
        // HOME inside is the server's own home there, and xAI's installer puts
        // `grok` in `~/.grok/bin`. So each is said again, over the root. A
        // bind inside the root makes its mount point in the root on the host,
        // which is Verkstead's own directory and emptied with it.
        if self.platform == Platform::Linux {
            let covered: Vec<PathBuf> = surface
                .reaches()
                .iter()
                .filter_map(|access| match access {
                    Access::Own {
                        path,
                        reach: Reach::ReadOnly,
                    } if root
                        .built()
                        .iter()
                        .any(|directory| path.starts_with(inside.join(directory))) =>
                    {
                        Some(path.clone())
                    }
                    _ => None,
                })
                .collect();

            for path in covered {
                surface.own(path, Reach::ReadOnly);
            }
        }
    }

    /// A directory of the session's own at `path`, emptied as this launch
    /// starts or left exactly as it is.
    ///
    /// **Left as it is where something of the Conversation is still running
    /// inside it** — see [`sharing`], which is what `launch` was told. That is
    /// the HOME on the two platforms that make a real one, and the halves of a
    /// Windows profile under it: one directory per Conversation, holding the
    /// root of every launch there, so emptying it as a terminal starts would
    /// take a running session's transcript, its memory and its login with it.
    ///
    /// **On Linux it is always emptied**, which is to say always made: HOME
    /// there is a directory inside the namespace and nothing of the host's is
    /// under it, so there is nothing for a launch to lose and nothing for the
    /// next one to keep — see [`Homes`].
    fn emptied_or_kept(&self, path: PathBuf, launch: &sharing::Launch) -> Access {
        match launch.empties || self.home.built() != self.home.path() {
            true => Access::Empty(path),
            false => Access::Kept(path),
        }
    }

    /// And what a Claude session is given of `~/.claude.json`: a copy of the
    /// account's own, written as the session starts — see
    /// [`root::Root::config`].
    ///
    /// **And the Conversation's MCP servers in it**, which is the whole of how
    /// a session is launched with one: the account's are taken out of the copy
    /// and Verkstead's own are written in their place — see
    /// [`Sandbox::mcp_servers`], read as the sandbox was built.
    ///
    /// **Copied rather than linked**, so the trust seeded into it is written
    /// into the session's copy and not into the account's file. What the
    /// session changes in it is merged back as it ends — see
    /// [`Sandbox::config_closing`].
    ///
    /// Written into the directory the root is built in. On a Mac and on Windows
    /// that is the profile itself, so the copy is already where Claude looks.
    /// On Linux it is bound over `$HOME/.claude.json`: Claude saves the file by
    /// renaming a temporary file over it, and where a bind refuses that it
    /// writes in place, which is into the copy on the host.
    ///
    /// Not written where `builds` is false, for [`Sandbox::root_described`]'s
    /// reason: the copy is the one already running.
    fn config_described(
        &self,
        root: &root::Root,
        config_file: &Path,
        builds: bool,
        surface: &mut Surface,
    ) {
        let copy = self.config_copy();
        let inside = self.home.path().join(CLAUDE_CONFIG_INSIDE_HOME);

        if builds {
            surface.made(Access::Written {
                path: copy.clone(),
                contents: root.config(config_file, &self.mcp_servers),
            });
        }

        // Only where it is somewhere else: a profile is reached whole already,
        // and a grant on the file inside it would be one more entry to write.
        if copy != inside {
            surface.elsewhere(copy, inside, Reach::ReadWrite);
        }
    }

    /// And where a Claude session's copy of `.claude.json` is on the host.
    fn config_copy(&self) -> PathBuf {
        self.home.built().join(CLAUDE_CONFIG_INSIDE_HOME)
    }

    /// And where a session's copy of its login is on the host, where it is
    /// given one: a root whose login is copied on this platform, for an account
    /// that has a login to copy — see [`root::Root::login_copied`].
    ///
    /// An account with none is given nothing, and the login a session makes is
    /// handed back as any root's own file is — see
    /// [`Sandbox::credentials_closing`].
    ///
    /// Blocking: one `stat`.
    fn login_copy(&self, root: &root::Root) -> Option<PathBuf> {
        (root.login_copied(self.platform) && root.credentials().is_file())
            .then(|| root.credentials_in(self.home.built()))
    }

    /// Lend the account's login into the root this launch has just built, and
    /// say what the ending has to give back: the harness, the root's own home
    /// and the account's.
    ///
    /// **An OpenCode root sharing no memory, and nothing else** — see
    /// [`root::Root::lends_a_login`]. opencode 2 keeps its credentials in its
    /// store, so a root with a store of its own starts signed out and the login
    /// goes in through `auth export` / `auth import` rather than through a link.
    ///
    /// **Here, right after the rendering**, because that is the first moment
    /// the root's data directory is really there: the renderer empties and makes
    /// it, so an import run any earlier would be thrown away with what it wrote.
    /// And only where this launch *built* the root: one sharing a root something
    /// of the Conversation is still running in is sharing its store too, login
    /// and all.
    ///
    /// **A lend that fails starts the session anyway.** OpenCode needs no login
    /// to start, and what a session with none does is say so on its own screen —
    /// which is a better answer than a session refused for a login the human may
    /// not have made yet. What went wrong is in the log, with nothing of the
    /// credentials in it — see [`crate::opencode::lent`].
    ///
    /// `None` is every other root, and a launch nothing told which harness to
    /// run — see [`Sandbox::lending_through`].
    ///
    /// Blocking: two runs of opencode, each bounded.
    fn lent_a_login(&self, builds: bool) -> Option<(PathBuf, PathBuf, PathBuf)> {
        if !builds || !self.root.lends_a_login() {
            return None;
        }

        let program = self.lending.clone()?;
        let root = self.home.built().to_owned();
        let account = self.root.account().to_owned();

        crate::opencode::lent(&program, &account, &root);

        Some((program, root, account))
    }

    /// What a session's ending has to see to about a login it was given a copy
    /// of: the copy, merged into the account's own file — the way a Claude
    /// session's `.claude.json` is, and for its reason.
    ///
    /// **The copy as it was given is read off the description**, for
    /// [`Sandbox::config_closing`]'s reason. The two never share a baseline:
    /// a Claude root has no login copy and a Grok Build root no `.claude.json`,
    /// and each root is registered apart — see [`sharing`].
    fn login_closing(
        &self,
        surface: &Surface,
        baseline: &sharing::Baseline,
    ) -> Option<(PathBuf, PathBuf)> {
        let root = &self.root;
        let copy = self.login_copy(root)?;

        let written = surface.reaches().iter().find_map(|access| match access {
            Access::Written { path, contents } if *path == copy => Some(contents.clone()),
            _ => None,
        });

        if let Some(contents) = written {
            *baseline
                .lock()
                .expect("a baseline nothing has panicked holding") = contents;
        }

        Some((root.credentials(), copy))
    }

    /// What a Claude session's ending has to see to about its `.claude.json`:
    /// the copy it was given, merged into the account's own file — on every
    /// platform, a copy following nothing on any of them.
    ///
    /// **The copy as it was given is read off the description** rather than
    /// read again off the account, which may have changed since, and is what
    /// `baseline` starts from. A launch sharing a root whose copy is already
    /// written describes none, and merges against the baseline of the launch
    /// that wrote it — see [`sharing`].
    fn config_closing(
        &self,
        surface: &Surface,
        baseline: &sharing::Baseline,
    ) -> Option<(PathBuf, PathBuf)> {
        let config_file = crate::harness::of(self.account.agent_type())?.copied(&self.account)?;

        let copy = self.config_copy();

        let written = surface.reaches().iter().find_map(|access| match access {
            Access::Written { path, contents } if *path == copy => Some(contents.clone()),
            _ => None,
        });

        if let Some(contents) = written {
            *baseline
                .lock()
                .expect("a baseline nothing has panicked holding") = contents;
        }

        Some((config_file.to_owned(), copy))
    }

    /// What a session's ending has to see to about its login, on top of
    /// whatever the rendering left: the login file in its root, where what the
    /// session writes there is not already the account's.
    ///
    /// **Whether a file is still the account's is asked of the file** — see
    /// [`closing`] — so a login written through the link is left alone, and
    /// only one the session replaced, or made where there was none, is written
    /// back. Claude saves its login by writing a temporary file and renaming it
    /// over the top, and so does Grok Build 1.0.13. A harness that writes
    /// its login in place leaves a link of it the account's file — see
    /// [`root`].
    ///
    /// **A Mac always.** A symbolic link is written through, and replaced by a
    /// rename — so a login saved by one inside is on the account only once it
    /// has been written back. And where the account had no file to link, the
    /// one a session makes is the account's from then on.
    ///
    /// **Linux only where the account had no file to bind.** A bind takes a
    /// write in place, and refuses a rename, which is when Claude falls back to
    /// writing the file where it is. What is left is an account with no login,
    /// whose first session logs in and writes a file into the root itself.
    /// Where a bind was made, the file in the root on the host is the empty name
    /// the bind was made over, and is nothing to write back.
    ///
    /// **And never where the login was given as a copy**, which is merged back
    /// rather than written back whole — see [`Sandbox::login_closing`]. A copy is
    /// never the account's file, so the identity question would write it over
    /// the account at every ending.
    ///
    /// **Windows likewise only where the account had no file to link.** A file
    /// that was linked is already handed back by the rendering, as every file
    /// it joins by hard link is — see [`open`]. What is left is the login a
    /// session makes where there was none, which is then linked back into the
    /// root the way the rendering would have linked it.
    ///
    /// **And never where the login is not joined as a file of its own**, which
    /// is an OpenCode root sharing its memory: the login is inside the data
    /// directory joined whole, so whatever the session does to it is done to
    /// the account — see [`root::Root::login_alone`].
    fn credentials_closing(
        &self,
        root: &root::Root,
        surface: &Surface,
    ) -> Option<(PathBuf, PathBuf, Rejoin)> {
        if self.login_copy(root).is_some() || !root.login_alone() {
            return None;
        }

        let credentials = root.credentials();
        let inside = root.credentials_in(self.home.built());

        let bound = surface
            .reaches()
            .iter()
            .any(|access| matches!(access, Access::Elsewhere { host, .. } if *host == credentials));

        match self.platform {
            Platform::MacOs => Some((credentials, inside, Rejoin::Symbolic)),
            Platform::Linux if !bound => Some((credentials, inside, Rejoin::Not)),
            Platform::Windows if !bound => Some((credentials, inside, Rejoin::Hard)),
            Platform::Linux | Platform::Windows => None,
        }
    }

    /// Every `key = value` git is configured with inside, in the order the
    /// environment will number them.
    ///
    /// Three things, and the last two are the same thing said twice over: who
    /// the commits are by, how a push proves who it is, and which URLs that
    /// proof is any use for.
    ///
    /// The credential helper is `gh`'s own, which answers out of `GH_TOKEN` — so
    /// a `git push` over HTTPS authenticates as whoever the settings file says,
    /// with nothing stored anywhere and nothing to log in to. It is scoped to
    /// `https://github.com` rather than left open: a helper on every host is one
    /// asked about hosts it has no business being asked about.
    ///
    /// And the rewrites are what make that reachable at all. A repository cloned
    /// over SSH has an SSH remote, and there are no keys inside a sandbox for it
    /// to offer — so a push would fail on a missing key rather than fall back to
    /// anything. `insteadOf` turns the two spellings of a GitHub SSH remote into
    /// the HTTPS one as git resolves the URL, leaving what the repository has
    /// written down untouched: a session pushes, and `.git/config` still says
    /// what the human cloned.
    fn git_config(&self) -> Vec<(String, String)> {
        let mut config = Vec::new();

        // Each half on its own: a name configured and no address is a name
        // configured, and git says for itself what is still missing.
        if let Some(name) = self.git_author.name() {
            config.push(("user.name".to_owned(), name.to_owned()));
        }

        if let Some(email) = self.git_author.email() {
            config.push(("user.email".to_owned(), email.to_owned()));
        }

        config.extend(github_credentials());

        config
    }
}

/// How git proves who it is to GitHub, and which URLs that proof is any use for:
/// `gh`'s credential helper answering out of `GH_TOKEN`, and the two SSH
/// spellings of github.com rewritten to HTTPS — see [`Sandbox::git_config`],
/// which says why each is there.
///
/// Its own function because a session is not the only git that needs it: a
/// clone onto this device (see [`crate::repos::clone`]) is git run with this
/// device's token, and set up any other way it would be one more way of
/// authenticating to keep in step with this one.
pub(crate) fn github_credentials() -> Vec<(String, String)> {
    let mut config = vec![(
        format!("credential.{GITHUB}.helper"),
        // The `!` is what makes git run it as a command rather than look for
        // a `git-credential-` binary of that name.
        "!gh auth git-credential".to_owned(),
    )];

    // Both spellings of the same remote, as two values of the one
    // multi-valued key — which is what repeating it in the environment
    // means, the counted pairs being read as one more configuration file.
    for ssh in ["git@github.com:", "ssh://git@github.com/"] {
        config.push((format!("url.{GITHUB}/.insteadOf"), ssh.to_owned()));
    }

    config
}

/// What a Conversation's companion repos put inside the sandbox: each one's
/// worktree and the git directory behind it, both at the companion's own mode.
///
/// Both of them, for the reason the Conversation's own repository needs both: a
/// worktree's git directory lives inside the repository's rather than beside the
/// checkout, so a checkout bound without it has no object database behind it and
/// git inside would not call it a repository at all.
///
/// The mode is the row's, and it is the whole of the difference: a read-write
/// companion is somewhere the work is done, and a read-only one is somewhere to
/// read. Read-only reaches the git directory too — the checkout alone would
/// leave the history writable through the back door.
///
/// A companion with no checkout is skipped rather than refused: that is a
/// Conversation still drafting, which has no session to build a sandbox for
/// anyway. One with a checkout git will not own is `None`, which is no sandbox
/// and so no session — see [`Sandbox::for_conversation`].
fn companion_binds(conversation: &store::Conversation) -> Option<Vec<Bind>> {
    let mut binds = Vec::new();

    for companion in &conversation.companions {
        let Some(worktree) = companion.worktree.clone() else {
            continue;
        };

        let git_dir = crate::worktrees::common_git_dir(&worktree)?;

        let bind = match companion.mode {
            store::CompanionMode::ReadOnly => Bind::readable,
            store::CompanionMode::ReadWrite => Bind::writable,
        };

        binds.push(bind(worktree));
        binds.push(bind(git_dir));
    }

    Some(binds)
}

/// `argv` wrapped in `nix develop` where the worktree's flake actually provides
/// a shell, and `argv` as it stands where it does not.
///
/// A `flake.nix` alone is not enough, which is the whole reason this asks rather
/// than looking for the file: `nix develop` falls through a list of attributes
/// and errors out when the flake defines none of them, so a repository with a
/// flake that only builds a package would have every session in it fail to
/// start.
///
/// Asked on the host, before the sandbox exists, because the answer decides what
/// the sandbox is told to run. It is a `nix eval` per attribute and it is asked
/// once per session.
///
/// One worktree, and only the Conversation's own. A companion repo with a flake
/// of its own is not wrapped in a second shell — there is nowhere for one to go,
/// a session being one command — and it does not need to be: `nix` is on the
/// sandbox's `PATH`, so an agent that has to build in a companion enters its
/// shell there the way it would in any checkout it had walked into.
///
/// **And nothing is asked at all on Windows**, which is why the platform is a
/// parameter. There is no `nix` on that machine to answer with, so the question
/// has one answer whatever the worktree holds — and asking it anyway would be a
/// process started, failed and read per session for a result already known.
/// Said as the first half of the condition, so that the arm the answer is known
/// on never reaches the arm that shells out.
pub fn under_dev_shell(platform: Platform, worktree: &Path, argv: &[String]) -> Vec<String> {
    if platform == Platform::Windows || !dev_shell(worktree) {
        return argv.to_vec();
    }

    let mut wrapped = vec!["nix".to_owned()];
    wrapped.extend(NIX_FEATURES.iter().map(|&arg| arg.to_owned()));
    wrapped.extend(["develop".to_owned(), "--command".to_owned()]);
    wrapped.extend_from_slice(argv);
    wrapped
}

/// Whether `nix develop` in `worktree` would find a shell to enter.
fn dev_shell(worktree: &Path) -> bool {
    if !worktree.join("flake.nix").is_file() {
        return false;
    }

    let Some(system) = nix(
        worktree,
        &[
            "eval",
            "--impure",
            "--raw",
            "--expr",
            "builtins.currentSystem",
        ],
    ) else {
        return false;
    };

    let system = system.trim();

    // The attributes `nix develop` itself falls through, in its own order.
    [
        format!("devShells.{system}.default"),
        format!("devShell.{system}"),
        format!("packages.{system}.default"),
        format!("defaultPackage.{system}"),
    ]
    .iter()
    .any(|attr| {
        // `--apply` forces the attribute enough to say whether it is there,
        // without building whatever it evaluates to.
        nix(
            worktree,
            &["eval", &format!(".#{attr}"), "--apply", "x: true"],
        )
        .is_some()
    })
}

/// The experimental features every `nix` this module starts is given.
///
/// Named rather than assumed, for the question and for the shell alike: they run
/// as whichever user the server does, and the session's `nix` runs inside the
/// sandbox besides, where the `nix.conf` that turns them on in the human's own
/// shell may not be there to read. A probe that names them and a wrapper that
/// does not is a repository whose dev shell is found and then refused.
const NIX_FEATURES: [&str; 2] = ["--extra-experimental-features", "nix-command flakes"];

/// Run nix in `dir` and take its stdout, or `None` if it failed.
fn nix(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("nix")
        .args(NIX_FEATURES)
        .args(args)
        .unseen()
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine Verkstead has installed nothing on: no `session_path` at all,
    /// which is every machine until somebody ticks a row in the wizard.
    ///
    /// What the composing tests below are about is the server's own `PATH`, and
    /// this is that question asked with the other half empty — see
    /// `what_verkstead_installed_leads_a_sessions_path`, which is the other
    /// half.
    const NOTHING_INSTALLED: &[PathBuf] = &[];

    /// The file a session would run `program` from, or nothing at all.
    ///
    /// The last of what [`opened`] walks, which is the half of that answer
    /// these read by: what a grant is made of is the whole chain, and what a
    /// row says and a session starts is the file at the end of it.
    fn install(
        platform: Platform,
        program: &str,
        path: Option<&OsStr>,
        pathext: Option<&OsStr>,
        home: Option<&Path>,
    ) -> Option<PathBuf> {
        opened(platform, program, path, pathext, home)
            .last()
            .cloned()
    }

    /// An executable that is really there, wherever a test's temporary
    /// directory is.
    fn executable(bin: &Path, name: &str, data_dir: &Path) -> Option<Executable> {
        std::fs::write(bin.join(name), "an ELF\n").unwrap();

        Executable::at(Platform::HERE, bin.join(name), data_dir)
    }

    /// WSL's resolver is a link out of `/etc` to a file it writes under
    /// `/mnt/wsl`, and systemd-resolved's is one into `/run`: neither is
    /// anywhere the floor binds, so each is bound where it really is. NixOS's
    /// own, through `/etc/static` into the store, is reached already.
    #[test]
    fn a_resolver_linked_off_the_floor_is_bound_where_it_really_is() {
        for (real, bound) in [
            ("/mnt/wsl/resolv.conf", true),
            ("/run/systemd/resolve/stub-resolv.conf", true),
            ("/nix/store/abc-etc-resolv.conf/resolv.conf", false),
            ("/etc/resolv.conf", false),
        ] {
            assert_eq!(
                off_the_floor(Path::new(real), LINUX_SYSTEM),
                bound.then(|| PathBuf::from(real)),
                "{real}"
            );
        }
    }

    /// A made-up machine for [`off_the_floor_hops`] to walk: a temporary
    /// directory, spelled the way the kernel spells it, with a `floor` inside it
    /// that stands for the system paths.
    #[cfg(unix)]
    fn machine() -> (tempfile::TempDir, PathBuf, String) {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let floor = root.join("floor");
        std::fs::create_dir_all(floor.join("etc")).unwrap();
        let floor = floor.to_str().unwrap().to_owned();

        (dir, root, floor)
    }

    #[cfg(unix)]
    fn link(target: impl AsRef<Path>, at: impl AsRef<Path>) {
        std::os::unix::fs::symlink(target, at).unwrap();
    }

    #[cfg(unix)]
    fn hops(entries: &[PathBuf], floor: &str) -> Vec<PathBuf> {
        let entries: Vec<&str> = entries.iter().map(|e| e.to_str().unwrap()).collect();

        off_the_floor_hops(&entries, &[floor])
    }

    /// An FHS env's `/etc`: a directory of links into `/.host-etc`, where the
    /// certificate directory's bundle links back through `/etc/static`, which
    /// is itself a link off the floor into a store that is on it. Both
    /// off-floor directories are bound, once each and in the order met; the
    /// store is not, and neither is anything for an entry not there.
    #[cfg(unix)]
    #[test]
    fn every_hop_off_the_floor_is_bound_once_and_in_order() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");
        let host = root.join("host-etc");
        let store = Path::new(&floor).join("store/etc");

        std::fs::create_dir_all(etc.join("ssl")).unwrap();
        std::fs::create_dir_all(host.join("ssl/certs")).unwrap();
        std::fs::create_dir_all(store.join("ssl/certs")).unwrap();
        std::fs::write(store.join("ssl/certs/ca.crt"), "roots\n").unwrap();

        link(host.join("ssl/certs"), etc.join("ssl/certs"));
        link(
            etc.join("static/ssl/certs/ca.crt"),
            host.join("ssl/certs/ca.crt"),
        );
        link(host.join("static"), etc.join("static"));
        link(&store, host.join("static"));

        assert_eq!(
            hops(
                &[
                    etc.join("ssl/certs"),
                    etc.join("static"),
                    etc.join("ssl/certs/ca.crt"),
                    etc.join("pki/tls/certs"),
                ],
                &floor
            ),
            [host.join("ssl/certs"), host.join("static")]
        );
    }

    /// An FHS env's hosts file and name-service switch: one link each into
    /// `/.host-etc`, and both bound.
    #[cfg(unix)]
    #[test]
    fn the_hosts_file_and_the_name_service_switch_are_bound() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");
        let host = root.join("host-etc");

        std::fs::create_dir_all(&host).unwrap();
        std::fs::write(host.join("hosts"), "127.0.0.1 localhost\n").unwrap();
        std::fs::write(host.join("nsswitch.conf"), "hosts: files dns\n").unwrap();
        link(host.join("hosts"), etc.join("hosts"));
        link(host.join("nsswitch.conf"), etc.join("nsswitch.conf"));

        assert_eq!(
            hops(&[etc.join("hosts"), etc.join("nsswitch.conf")], &floor),
            [host.join("hosts"), host.join("nsswitch.conf")]
        );
    }

    /// NixOS's time zone under an FHS env: `localtime` links into
    /// `/.host-etc`, whose copy names a zone under `/etc/zoneinfo`, which is
    /// itself a link into `/.host-etc` and from there into a store on the
    /// floor. Both hops off the floor are bound, once each and in that order.
    #[cfg(unix)]
    #[test]
    fn the_time_zone_is_followed_through_both_hops() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");
        let host = root.join("host-etc");
        let zoneinfo = Path::new(&floor).join("store/zoneinfo");

        std::fs::create_dir_all(&host).unwrap();
        std::fs::create_dir_all(zoneinfo.join("Australia")).unwrap();
        std::fs::write(zoneinfo.join("Australia/Melbourne"), "TZif\n").unwrap();

        link(host.join("localtime"), etc.join("localtime"));
        link(
            etc.join("zoneinfo/Australia/Melbourne"),
            host.join("localtime"),
        );
        link(host.join("zoneinfo"), etc.join("zoneinfo"));
        link(&zoneinfo, host.join("zoneinfo"));

        assert_eq!(
            hops(&[etc.join("localtime")], &floor),
            [host.join("localtime"), host.join("zoneinfo")]
        );
    }

    /// The entries an FHS env leaves dangling inside are on the list, so it
    /// cannot lose one without a test saying so.
    #[test]
    fn the_hosts_file_the_switch_and_the_time_zone_are_followed() {
        for entry in ["/etc/hosts", "/etc/nsswitch.conf", "/etc/localtime"] {
            assert!(FOLLOWED.contains(&entry), "{entry}");
        }
    }

    /// Today's resolver on WSL: one link, to a file off the floor.
    #[cfg(unix)]
    #[test]
    fn a_single_hop_is_bound_where_it_leads() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");
        let wsl = root.join("mnt/wsl");

        std::fs::create_dir_all(&wsl).unwrap();
        std::fs::write(wsl.join("resolv.conf"), "nameserver 10.0.0.1\n").unwrap();
        link(wsl.join("resolv.conf"), etc.join("resolv.conf"));

        assert_eq!(
            hops(&[etc.join("resolv.conf")], &floor),
            [wsl.join("resolv.conf")]
        );
    }

    /// A relative target is read against the link's own directory, and its
    /// `..` taken out before the floor is asked about it.
    #[cfg(unix)]
    #[test]
    fn a_relative_hop_is_read_against_the_links_directory() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");

        std::fs::create_dir_all(root.join("host-etc")).unwrap();
        std::fs::write(
            root.join("host-etc/passwd"),
            "infi:x:1000:100::/home/infi:/bin/sh\n",
        )
        .unwrap();
        link("../../host-etc/passwd", etc.join("passwd"));

        assert_eq!(
            hops(&[etc.join("passwd")], &floor),
            [root.join("host-etc/passwd")]
        );
    }

    /// A loop ends the walk rather than the server, and binds nothing: what
    /// is at the end of it is nothing a session could open either.
    #[cfg(unix)]
    #[test]
    fn a_loop_of_links_is_given_up_on() {
        let (_dir, root, floor) = machine();
        let etc = Path::new(&floor).join("etc");
        let off = root.join("off");

        std::fs::create_dir_all(&off).unwrap();
        link(off.join("a"), etc.join("group"));
        link(off.join("b"), off.join("a"));
        link(off.join("a"), off.join("b"));

        assert_eq!(hops(&[etc.join("group")], &floor), Vec::<PathBuf>::new());
    }

    /// The bind puts the executable in one directory and `PATH` sends a session
    /// looking in another, and the two have to be the same place — a `verkstead`
    /// mounted somewhere nothing searches is a session back on the machine's
    /// install without anything saying so.
    #[test]
    fn the_directory_the_binary_is_found_in_is_the_first_on_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let equipped = executable(dir.path(), "verkstead", dir.path()).expect("it is there");

        assert_eq!(
            equipped.inside.file_name().and_then(OsStr::to_str),
            Some("verkstead"),
            "the name on `PATH` is the name the skills and the Guide tell a session to run"
        );
        // Read as *what it begins with* rather than by splitting on the
        // separator: the directory is this machine's own whichever platform is
        // being rendered for, and a Windows path split on a colon comes apart
        // at the drive letter.
        for platform in [Platform::Linux, Platform::MacOs, Platform::Windows] {
            let inside = path(platform, equipped.bin());
            let leads = {
                let mut leads = equipped.bin().as_os_str().to_owned();
                leads.push(separator(platform));

                leads
            };

            assert!(
                inside
                    .as_encoded_bytes()
                    .starts_with(leads.as_encoded_bytes()),
                "on {platform:?} the server's own build has to be found before the \
                 machine's install, and the `PATH` is {inside:?}"
            );
        }
    }

    /// What each of the three renderings leaves to be seen to once what it
    /// started has gone — see [`Closing`].
    ///
    /// The one that joins a file into a session's profile by hard link leaves
    /// that file, because a link stops being one file the moment something
    /// renames over it; the two whose links follow their own target leave
    /// nothing at all.
    ///
    /// **Of whichever renderings this build carries**, which is the one thing
    /// here that is not a value. A renderer is compiled where there is a
    /// machine to run it or a test to ask it — see the modules at the top of
    /// this file — and the seatbelt one is neither on a Windows build: what it
    /// renders is a policy about a filesystem where every path is a Unix path.
    /// So a Mac's rendering is asked for from a Unix, which is where the whole
    /// of that arm is asked about anyway.
    #[test]
    fn only_the_rendering_that_links_a_file_by_hand_leaves_anything_to_close() {
        let account = tempfile::tempdir().unwrap();
        let profile = tempfile::tempdir().unwrap();

        let host = account.path().join("config.json");
        let inside = profile.path().join("config.json");

        std::fs::write(&host, "the account's own\n").unwrap();

        let described = || {
            let mut surface = Surface::starting_in(profile.path().to_owned());

            surface.elsewhere(&host, &inside, Reach::ReadWrite);
            surface.running(&["the-agent"]);

            surface
        };

        let following: &[Platform] = if cfg!(unix) {
            &[Platform::Linux, Platform::MacOs]
        } else {
            &[Platform::Linux]
        };

        for platform in following {
            let (_, closing) = rendered(*platform, &described());

            assert_eq!(
                closing.linked().count(),
                0,
                "a bind and a symbolic link both follow whatever happens at the \
                 far end of them, so {platform:?} has nothing left to do"
            );
        }

        let (_, closing) = rendered(Platform::Windows, &described());

        assert_eq!(
            closing.linked().collect::<Vec<_>>(),
            [inside.as_path()],
            "and the file joined in by hard link is what a session's ending is \
             asked about"
        );
    }

    /// And what a session finds it under is a directory a mount can make, or
    /// the Data Directory where none can — see [`own_directory`].
    #[test]
    fn a_platform_with_no_mounts_finds_the_product_in_the_data_directory() {
        let data = Path::new("/Users/you/Library/Application Support/Verkstead");

        assert_eq!(
            own_directory(Platform::MacOs, data),
            data,
            "a Mac can make nothing at `/`, so what a session reads is where the \
             file really is"
        );
        assert_eq!(
            own_directory(Platform::Windows, data),
            data,
            "and neither can Windows, having no binds at all yet"
        );
        assert_eq!(
            own_directory(Platform::Linux, data),
            Path::new(OWN_DIRECTORY),
            "and a bind makes a directory that is nobody's on the host"
        );
    }

    /// What a session's `PATH` holds after the directory of Verkstead's own,
    /// which is where a Windows machine differs from the other two in kind:
    /// the two Unixes compose the server's own `PATH` and Windows is handed it
    /// as it stands — see [`composed`], and [`started_with`] for the one read
    /// both of them are of.
    #[test]
    fn a_windows_session_is_given_the_machines_own_path_rather_than_a_list() {
        let ours = Path::new("C:/verkstead/bin");
        let inside = path(Platform::Windows, ours);
        let inside = inside.to_string_lossy();
        let servers = &started_with().path;

        assert_eq!(
            inside.split_once(';'),
            Some((
                ours.to_str().expect("a name this test wrote"),
                &*servers.to_string_lossy()
            )),
            "the whole of it is Verkstead's own directory, a semicolon because a \
             colon on this platform is a drive letter's own, and then the `PATH` \
             the server itself was started with — nothing is composed on this \
             platform and nothing is written down for it"
        );
    }

    /// And what a Windows session is handed is that `PATH` entry for entry,
    /// whatever is on it: an entry under nothing this machine would call a
    /// system directory is still an entry, because what a session there may
    /// read is a grant written on the directory rather than a mount table — see
    /// [`granting::entries`].
    #[test]
    fn a_windows_session_loses_no_entry_of_the_servers_own_path() {
        let servers =
            OsString::from(r"C:\Users\you\AppData\Roaming\npm;C:\Windows\System32;D:\odd");

        assert_eq!(
            composed(
                Platform::Windows,
                NOTHING_INSTALLED,
                &servers,
                Some(Path::new(r"C:\Users\you"))
            ),
            servers,
            "the composing is the two Unixes', and this platform's answer is the \
             one it has always been"
        );
    }

    /// The composing the other two do: what the server was started with, in the
    /// order it was written, and the platform's own list under it as a floor.
    ///
    /// The whole of the shape in one case — a per-user directory first, a
    /// system one after it, an entry a session could not reach at all, that
    /// system one again, and then the two an entry may not be.
    #[test]
    fn a_session_leads_with_the_servers_own_path_and_stands_on_the_platforms() {
        let home = Path::new("/home/you");
        let servers = OsString::from("/home/you/.local/bin:/usr/bin:/mnt/c/Windows:/usr/bin::.");

        let composed = composed(Platform::Linux, NOTHING_INSTALLED, &servers, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        let floor: Vec<&OsStr> = apart(OsStr::new(LINUX_PATH))
            .filter(|entry| *entry != OsStr::new("/usr/bin"))
            .collect();

        assert_eq!(
            entries,
            ["/home/you/.local/bin", "/usr/bin"]
                .iter()
                .map(OsStr::new)
                .chain(floor)
                .collect::<Vec<_>>(),
            "the human's own directory first because that is where they wrote \
             it, `/usr/bin` once however many times it was written, the floor \
             under both — and nothing of `/mnt/c/Windows`, the empty entry or \
             the relative one, none of which a session could look in"
        );
    }

    /// And what a Mac composes, which is the same rules over the other two
    /// lists: Homebrew's prefix is under the Apple floor and reachable, and
    /// `/opt/anything-else` is under nothing and is not.
    #[test]
    fn a_mac_keeps_what_its_own_floor_reaches_and_drops_what_it_does_not() {
        let home = Path::new("/Users/you");
        let servers =
            OsString::from("/Users/you/.local/bin:/opt/homebrew/bin:/opt/elsewhere/bin:/usr/bin");

        let composed = composed(Platform::MacOs, NOTHING_INSTALLED, &servers, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries.first(),
            Some(&OsStr::new("/Users/you/.local/bin")),
            "the human's own install leads, as on Linux"
        );
        assert!(
            entries.contains(&OsStr::new("/opt/homebrew/bin")),
            "and Homebrew's prefix is under the Apple floor, so a session \
             reaches it: {entries:?}"
        );
        assert!(
            !entries.contains(&OsStr::new("/opt/elsewhere/bin")),
            "and `/opt` itself is not, so nothing else under it is: {entries:?}"
        );

        for entry in apart(OsStr::new(APPLE_INSTALLS)).chain(apart(OsStr::new(APPLE_SYSTEM_PATH))) {
            assert!(
                entries.contains(&entry),
                "and the whole of the Apple floor is still there, {entry:?} \
                 among the rest: {entries:?}"
            );
        }
    }

    /// And the order a Mac composes them in, which is ADR-0016's *Macs*: what
    /// Verkstead installed, then whatever of the server's own entries is
    /// nobody's system directory, then the installs half of the floor with the
    /// home's own `.local/bin` at its head, then the system directories — the
    /// server's own among them.
    ///
    /// Asked of launchd's `PATH`, which is the case it is about: an app started
    /// from the Dock is handed those four directories and nothing else, every
    /// one of them a system directory, so there the installs lead the whole of
    /// what it was started with. A session composed the other way round found
    /// Apple's `/usr/bin/git` ahead of Homebrew's and no `~/.local/bin` at all.
    #[test]
    fn a_mac_composes_the_local_installs_ahead_of_what_the_server_was_started_with() {
        let home = Path::new("/Users/you");
        let installed = [PathBuf::from("/Users/you/.verkstead/bin")];
        let launchd = OsString::from("/usr/bin:/bin:/usr/sbin:/sbin");

        let composed = composed(Platform::MacOs, &installed, &launchd, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries,
            [
                "/Users/you/.verkstead/bin",
                "/Users/you/.local/bin",
                "/Users/you/.cargo/bin",
                "/opt/homebrew/bin",
                "/opt/homebrew/sbin",
                "/usr/local/bin",
                "/usr/bin",
                "/bin",
                "/usr/sbin",
                "/sbin",
                "/run/current-system/sw/bin",
                "/nix/var/nix/profiles/default/bin",
            ]
            .map(OsStr::new),
            "`session_path` leads everything, the local installs are next — \
             `~/.local/bin` at their head — and launchd's own directories are \
             the system half, which they were already part of"
        );
    }

    /// And a terminal's own `PATH` keeps the order the human wrote it in: what
    /// they put in front of a system directory is still in front of the floor.
    ///
    /// Which is what says this costs a terminal nothing. A profile that
    /// prepends a version manager's shims meant those to be found first, and a
    /// floor that led them would hand a session Homebrew's `node` instead of
    /// the one the human selected — the installs lead the *system* half of that
    /// `PATH`, which is the half the Dock is made of and the only half nobody
    /// chose. See [`composed`].
    #[test]
    fn a_mac_terminals_own_path_composes_as_it_always_did() {
        let home = Path::new("/Users/you");
        let terminals =
            OsString::from("/Users/you/.nvm/versions/node/v22/bin:/opt/homebrew/bin:/usr/bin:/bin");

        let composed = composed(Platform::MacOs, NOTHING_INSTALLED, &terminals, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries,
            [
                "/Users/you/.nvm/versions/node/v22/bin",
                "/opt/homebrew/bin",
                "/Users/you/.local/bin",
                "/Users/you/.cargo/bin",
                "/opt/homebrew/sbin",
                "/usr/local/bin",
                "/usr/bin",
                "/bin",
                "/usr/sbin",
                "/sbin",
                "/run/current-system/sw/bin",
                "/nix/var/nix/profiles/default/bin",
            ]
            .map(OsStr::new),
            "the two entries the human wrote in front of a system directory are \
             still in front of everything, the installs lead `/usr/bin` and the \
             system half is under the lot"
        );
    }

    /// And the shims stay in front however far down the human's own `PATH` the
    /// first system directory is: it is that directory the installs lead rather
    /// than the entry before it.
    #[test]
    fn a_mac_leads_the_system_half_of_a_path_rather_than_the_whole_of_it() {
        let home = Path::new("/Users/you");
        let terminals = OsString::from("/usr/bin:/Users/you/bin:/bin");

        let composed = composed(Platform::MacOs, NOTHING_INSTALLED, &terminals, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries.first(),
            Some(&OsStr::new("/Users/you/bin")),
            "the one entry of theirs that is nobody's system directory: {entries:?}"
        );
        assert!(
            entries
                .iter()
                .position(|entry| *entry == OsStr::new("/Users/you/.local/bin"))
                < entries
                    .iter()
                    .position(|entry| *entry == OsStr::new("/usr/bin")),
            "and the floor's installs are ahead of the `/usr/bin` they wrote \
             first, which is the shadowing this is here to stop: {entries:?}"
        );
    }

    /// And Linux composes as it always has: the floor under everything, with
    /// nothing of it in front of the server's own entries.
    ///
    /// The half of the amendment that is *not* general — see ADR-0016's *Macs*.
    /// A Linux server is started from a session whose `PATH` the human's own
    /// profile wrote, so what it names is the authority and a directory it does
    /// not name is one nothing adds.
    #[test]
    fn a_linux_session_still_stands_on_its_floor_rather_than_leading_with_it() {
        let home = Path::new("/home/you");
        let servers = OsString::from("/home/you/bin");

        let composed = composed(Platform::Linux, NOTHING_INSTALLED, &servers, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries,
            ["/home/you/bin"]
                .iter()
                .map(|entry| OsStr::new(*entry))
                .chain(apart(OsStr::new(LINUX_PATH)))
                .collect::<Vec<_>>(),
            "the server's own entry and then the whole floor under it, and no \
             `~/.local/bin` the `PATH` did not name"
        );
    }

    /// What Verkstead installed leads a session's `PATH`: ahead of the server's
    /// own entries, which are ahead of the floor.
    ///
    /// Which is the whole point of the key. A distribution's `claude` in
    /// `/usr/bin` and one the wizard installed into `~/.local/bin` are two
    /// programs of one name, and the row ticks on whichever a session would
    /// find first.
    #[test]
    fn what_verkstead_installed_leads_a_sessions_path() {
        let home = Path::new("/home/you");
        let installed = [PathBuf::from("/home/you/.local/bin")];
        let servers = OsString::from("/home/you/bin:/usr/bin");

        let composed = composed(Platform::Linux, &installed, &servers, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries.first(),
            Some(&OsStr::new("/home/you/.local/bin")),
            "the directory Verkstead installed into is the first place a session \
             looks: {entries:?}",
        );
        assert_eq!(
            entries.get(1),
            Some(&OsStr::new("/home/you/bin")),
            "and what the server was started with is under it, in the order it \
             was written: {entries:?}",
        );
        assert!(
            entries.contains(&OsStr::new("/usr/bin")),
            "with the machine's own floor under that: {entries:?}",
        );
    }

    /// And the same three rules, read of that half too: a directory written on
    /// both lists is searched once, and one a session could not reach is on
    /// neither.
    #[test]
    fn an_installed_directory_is_read_by_the_rules_every_entry_is() {
        let home = Path::new("/home/you");
        let installed = [
            PathBuf::from("/home/you/.local/bin"),
            PathBuf::from("/opt/foo/bin"),
            PathBuf::from("relative/bin"),
        ];
        let servers = OsString::from("/usr/bin:/home/you/.local/bin");

        let composed = composed(Platform::Linux, &installed, &servers, Some(home));
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries
                .iter()
                .filter(|entry| same(entry, OsStr::new("/home/you/.local/bin")))
                .count(),
            1,
            "first occurrence wins, whichever list it was written on: {entries:?}",
        );
        assert!(
            !entries.contains(&OsStr::new("/opt/foo/bin")),
            "and a directory under neither the home nor the floor is one no \
             session could reach: {entries:?}",
        );
        assert!(
            !entries
                .iter()
                .any(|entry| ending(entry).ends_with(b"relative/bin")),
            "as is one measured from wherever a session happens to be standing: \
             {entries:?}",
        );
    }

    /// The two Unixes drop what a session could not reach as the list is read,
    /// and say so — because that is the human's configuration being wrong
    /// rather than a fact about the machine.
    ///
    /// Windows keeps whatever was written: there is no floor to be under there
    /// and no mount table to be outside of, so the rule has nothing to ask.
    #[test]
    fn what_is_kept_of_a_configured_list_is_what_a_session_could_reach() {
        let configured = [
            "/home/you/.local/bin".to_owned(),
            "/opt/foo/bin".to_owned(),
            "not/rooted".to_owned(),
        ];
        let home = Some(Path::new("/home/you"));

        assert_eq!(
            kept_entries(Platform::Linux, &configured, home),
            [PathBuf::from("/home/you/.local/bin")],
        );
        assert_eq!(
            kept_entries(Platform::MacOs, &configured, home),
            [PathBuf::from("/home/you/.local/bin")],
        );
        assert_eq!(
            kept_entries(Platform::Windows, &configured, home).len(),
            configured.len(),
            "and that platform keeps every one of them, reach there being a \
             grant written on the directory rather than a mount table",
        );
    }

    /// And on Windows the list leads the `PATH` the server was started with,
    /// which is otherwise exactly what it has always been.
    #[test]
    fn a_windows_session_leads_with_what_verkstead_installed() {
        let installed = [PathBuf::from(r"C:\Users\you\.local\bin")];
        let servers = OsString::from(r"C:\Windows\System32");

        assert_eq!(
            composed(
                Platform::Windows,
                &installed,
                &servers,
                Some(Path::new(r"C:\Users\you"))
            ),
            OsString::from(r"C:\Users\you\.local\bin;C:\Windows\System32"),
        );
    }

    /// A machine that names no home keeps what the floor reaches and nothing
    /// else — there being nowhere for a per-user entry to be under.
    #[test]
    fn a_server_with_no_home_keeps_the_floor_alone() {
        let servers = OsString::from("/home/you/.local/bin:/usr/local/bin");

        let composed = composed(Platform::Linux, NOTHING_INSTALLED, &servers, None);
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert!(
            !entries.contains(&OsStr::new("/home/you/.local/bin")),
            "there is no home for that to be under, so a session could not reach \
             it: {entries:?}"
        );
        assert_eq!(
            entries
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>(),
            apart(OsStr::new(LINUX_PATH)).collect::<std::collections::BTreeSet<_>>(),
            "and what is left is the floor and nothing beside it — `/usr/local/bin` \
             is on that floor, so naming it moved it up rather than added it"
        );
    }

    /// And a `PATH` that named nothing at all is still the machine's own
    /// toolchain: the floor is what a session stands on however the unit that
    /// started the server was launched.
    ///
    /// The Mac's floor is the two halves with the home's own `.local/bin` and
    /// `.cargo/bin` at the head of them, which are the entries of it that are
    /// composed rather than written — see [`HOME_INSTALLS`].
    #[test]
    fn a_server_started_with_no_path_still_reaches_the_machines_own() {
        let home = Path::new("/home/you");

        let floors = [
            (Platform::Linux, LINUX_PATH.to_owned()),
            (
                Platform::MacOs,
                format!(
                    "/home/you/.local/bin:/home/you/.cargo/bin:\
                     {APPLE_INSTALLS}:{APPLE_SYSTEM_PATH}"
                ),
            ),
        ];

        for (platform, floor) in floors {
            assert_eq!(
                composed(platform, NOTHING_INSTALLED, OsStr::new(""), Some(home)),
                OsString::from(floor),
                "on {platform:?} an empty `PATH` composes to the floor and to \
                 nothing else"
            );
        }
    }

    /// And a Mac whose environment names no home composes that floor without
    /// the one entry it is measured against, rather than refusing to compose
    /// one at all.
    ///
    /// A server that cannot say where the home is is a server that could grant
    /// nothing under one either — see [`per_user`], which is what would have
    /// made the entry worth having.
    #[test]
    fn a_mac_with_no_home_composes_its_floor_without_the_local_install() {
        let composed = composed(
            Platform::MacOs,
            NOTHING_INSTALLED,
            OsStr::new("/usr/bin"),
            None,
        );

        assert_eq!(
            composed,
            OsString::from(format!("{APPLE_INSTALLS}:{APPLE_SYSTEM_PATH}")),
            "the two halves and nothing in front of them, `/usr/bin` being on \
             the second of them already"
        );
        assert!(
            !apart(&composed).any(|entry| {
                ending(entry).ends_with(b".local/bin") || ending(entry).ends_with(b".cargo/bin")
            }),
            "and no home's own directory, there being no home to join one \
             onto: {composed:?}"
        );
    }

    /// An entry written with a trailing separator and one written without are
    /// the one directory, on the way in and against the floor alike.
    #[test]
    fn an_entry_is_one_directory_however_it_was_written() {
        let composed = composed(
            Platform::Linux,
            NOTHING_INSTALLED,
            OsStr::new("/usr/bin/:/home/you/bin//:/home/you/bin"),
            Some(Path::new("/home/you/")),
        );
        let entries: Vec<&OsStr> = apart(&composed).collect();

        assert_eq!(
            entries
                .iter()
                .filter(|entry| within(entry, OsStr::new("/usr/bin")))
                .count(),
            1,
            "`/usr/bin/` and the floor's `/usr/bin` are the one entry: {entries:?}"
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| within(entry, OsStr::new("/home/you/bin")))
                .count(),
            1,
            "and so are the two spellings of the human's own: {entries:?}"
        );
    }

    /// The directories a session is *granted* out of the `PATH` it is told
    /// about: the human's own, in the order they were written, and nothing of
    /// the machine's — which needs no grant, being the system every session
    /// already reaches.
    ///
    /// **Unix alone, as every test here that stands a home on the disk is.**
    /// This arm reads a Unix `PATH` wherever the suite runs — see [`apart`] —
    /// and what it keeps are entries naming directories that are really there,
    /// so the home has to be one the machine really has. A Windows machine
    /// spells that `C:\Users\…`, which a split on colons takes apart at the
    /// drive letter: a fixture this arm cannot be handed rather than an answer
    /// it gives differently.
    #[cfg(unix)]
    #[test]
    fn what_a_session_is_granted_is_the_path_entries_under_the_servers_home() {
        let home = tempfile::tempdir().unwrap();
        let (local, npm) = (home.path().join(".local/bin"), home.path().join("npm/bin"));
        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&npm).unwrap();

        let path = joined(&[
            OsStr::new("/verkstead/bin"),
            local.as_os_str(),
            OsStr::new("/usr/local/bin"),
            npm.as_os_str(),
            OsStr::new("/usr/bin"),
        ]);

        for platform in [Platform::Linux, Platform::MacOs] {
            assert_eq!(
                per_user(platform, &path, home.path()),
                vec![local.clone(), npm.clone()],
                "the human's own installs are what a session cannot reach \
                 without being granted them, and the order is the one they \
                 were written in",
            );
        }
    }

    /// And an entry naming a directory that is not there is skipped rather than
    /// refused: a line left in somebody's shell profile is not a reason a
    /// session cannot start, and on Linux a bind of one would be exactly that.
    #[cfg(unix)]
    #[test]
    fn a_path_entry_that_is_not_there_is_no_grant_and_no_refusal() {
        let home = tempfile::tempdir().unwrap();
        let there = home.path().join("bin");
        std::fs::create_dir_all(&there).unwrap();

        let path = joined(&[home.path().join("gone/bin").as_os_str(), there.as_os_str()]);

        assert_eq!(
            per_user(Platform::Linux, &path, home.path()),
            vec![there],
            "what is not on the machine is nothing to grant: {path:?}",
        );
    }

    /// And an entry that *is* the home is not what any of this is for: granting
    /// it would hand a session the whole of the human's account, which is the
    /// one thing a boundary is about.
    ///
    /// So the composing does not keep one either, and a program in it is a name
    /// no session has. The three readings are one rule: an entry kept and never
    /// bound would be a row that ticked and a session that could not start.
    #[cfg(unix)]
    #[test]
    fn the_servers_home_itself_is_never_what_a_path_entry_grants() {
        let home = tempfile::tempdir().unwrap();

        assert!(
            per_user(Platform::Linux, home.path().as_os_str(), home.path()).is_empty(),
            "a `PATH` entry that is the home is a whole account read-only",
        );

        let composed = composed(
            Platform::Linux,
            NOTHING_INSTALLED,
            home.path().as_os_str(),
            Some(home.path()),
        );

        assert!(
            !apart(&composed).any(|entry| same(entry, home.path().as_os_str())),
            "so it is nowhere on the `PATH` a session is given either: {composed:?}",
        );

        // And a program sitting in it is a program no session can run, the
        // entry it is in being one no session was given — which is what the row
        // has to say rather than a tick. Under a name nothing on the machine
        // this is running on could answer to, the floor under that composed
        // `PATH` being the real one.
        let only_here = "the-harness-nobody-elses-machine-has";
        std::fs::write(home.path().join(only_here), "#!/bin/sh\n").unwrap();

        assert_eq!(
            install(
                Platform::Linux,
                only_here,
                Some(&composed),
                None,
                Some(home.path()),
            ),
            None,
            "a name in a directory nothing binds is one a session opens and \
             finds absent",
        );
    }

    /// And on Windows the description says none of it, the same rule being the
    /// boundary's own there — an entry written on each per-user directory as
    /// the boundary is written, out of this same `PATH` and against this same
    /// home. See [`granting::entries`].
    #[test]
    fn a_windows_session_is_granted_its_path_entries_by_its_boundary_instead() {
        let home = tempfile::tempdir().unwrap();
        let local = home.path().join("AppData/Roaming/npm");
        std::fs::create_dir_all(&local).unwrap();

        assert!(
            per_user(Platform::Windows, local.as_os_str(), home.path()).is_empty(),
            "what a Windows session reaches is an access-control entry rather \
             than a bind, and the description carries none of it",
        );
    }

    /// And a `PATH` with no rustup on it is a machine whose Rust is somewhere
    /// else, so nothing is granted on rustup's account — see [`toolchains`].
    ///
    /// The half of that rule a test can ask on any machine. What the other half
    /// answers turns on the environment the suite is running in — a `cargo
    /// test` is itself started by a rustup shim, which sets `RUSTUP_HOME` for
    /// everything under it — so the directory it lands on is asked of a real
    /// session instead, in `tests/suite/sessions_windows.rs`.
    #[test]
    fn a_path_with_no_rustup_on_it_is_granted_no_toolchains() {
        let home = tempfile::tempdir().unwrap();
        let empty = home.path().join("bin");
        std::fs::create_dir_all(&empty).unwrap();

        assert_eq!(
            toolchains(Platform::HERE, empty.as_os_str(), home.path()),
            None,
            "a machine whose toolchain is on the platform's own floor has no \
             rustup for this to be about",
        );
    }

    /// The `gh` extension a stack is synced with is answered as the real file
    /// behind whatever the `PATH` holds, and as nothing where the list has
    /// none — see [`stack_extension`].
    ///
    /// The link is the case a nix machine really has: the entry on the system
    /// profile is a symbolic link into the store, and a read-only bind of a
    /// link would leave a session pointing at a path it was never granted.
    #[cfg(unix)]
    #[test]
    fn the_stack_extension_is_answered_as_the_file_the_path_leads_to() {
        let home = tempfile::tempdir().unwrap();
        let (store, profile) = (home.path().join("store/bin"), home.path().join("sw/bin"));
        std::fs::create_dir_all(&store).unwrap();
        std::fs::create_dir_all(&profile).unwrap();

        assert_eq!(
            stack_extension(Platform::Linux, profile.as_os_str()),
            None,
            "a machine with no gh-stack on the list it hands a session is one \
             where nothing is placed and the check stops the run",
        );

        let real = store.join("gh-stack");
        std::fs::write(&real, "#!/bin/sh\nexit 0\n").unwrap();
        std::os::unix::fs::symlink(&real, profile.join("gh-stack")).unwrap();

        assert_eq!(
            stack_extension(Platform::Linux, profile.as_os_str()),
            Some(real.canonicalize().unwrap()),
            "and one that has it answers the file the link lands on rather than \
             the link, which is what a bind can carry inside",
        );

        // And the two platforms a session is not given one on yet, whose
        // sessions have the same empty profile and want the follow-up this
        // function's doc names.
        for elsewhere in [Platform::MacOs, Platform::Windows] {
            assert_eq!(
                stack_extension(elsewhere, profile.as_os_str()),
                None,
                "{elsewhere:?} is a follow-up rather than half an answer here",
            );
        }
    }

    /// And where it is placed is the one path `gh` looks for an extension in,
    /// composed once for the session that is given it and the check that asks
    /// about it — see [`gh_stack_inside`].
    #[test]
    fn the_stack_extension_is_placed_where_gh_looks_for_one() {
        let home = Path::new("/homes/7");

        assert_eq!(
            gh_stack_inside(&home.join(DATA_INSIDE_HOME)),
            home.join(".local/share/gh/extensions/gh-stack/gh-stack"),
            "the default place under a home, which is what a session gets",
        );
        assert_eq!(
            gh_stack_inside(Path::new("/elsewhere")),
            Path::new("/elsewhere/gh/extensions/gh-stack/gh-stack"),
            "and the same arithmetic under whatever `XDG_DATA_HOME` says, \
             which is how the check lays one out to ask `gh` about",
        );
    }

    /// A harness the vendor's own installer left is a link into a versions
    /// directory no `PATH` names, and that directory is what a session is
    /// granted on the program's account.
    ///
    /// The install this whole feature is about: `~/.local/bin/claude` linking
    /// into `~/.local/share/claude/versions/`, which the `PATH` grant alone
    /// leaves a session a dangling link at.
    #[cfg(unix)]
    #[test]
    fn a_link_into_an_install_under_the_home_is_granted_the_directory_it_lands_in() {
        let home = tempfile::tempdir().unwrap();
        let (local, version) = (
            home.path().join(".local/bin"),
            home.path().join(".local/share/claude/versions/0.0.0"),
        );

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("claude"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(version.join("claude"), local.join("claude")).unwrap();

        let path = joined(&[local.as_os_str(), OsStr::new("/usr/bin")]);

        for platform in [Platform::Linux, Platform::MacOs] {
            assert_eq!(
                install(platform, "claude", Some(&path), None, Some(home.path()),).as_deref(),
                Some(version.join("claude").as_path()),
                "what a session runs is the file the link lands on",
            );
            assert_eq!(
                installs(platform, &path, home.path()),
                vec![version.clone()],
                "so the directory holding it is granted, and nothing above it",
            );
        }
    }

    /// And a program that is a file where it stands grants nothing further: the
    /// directory it is in is the `PATH` entry [`per_user`] already granted, and
    /// a description that said it twice would say it once.
    #[cfg(unix)]
    #[test]
    fn a_program_that_is_no_link_is_granted_nothing_beyond_its_path_entry() {
        let home = tempfile::tempdir().unwrap();
        let local = home.path().join(".local/bin");

        std::fs::create_dir_all(&local).unwrap();
        std::fs::write(local.join("claude"), "#!/bin/sh\n").unwrap();

        let path = joined(&[local.as_os_str()]);

        assert_eq!(
            install(
                Platform::Linux,
                "claude",
                Some(&path),
                None,
                Some(home.path())
            )
            .as_deref(),
            Some(local.join("claude").as_path()),
            "the file is found where it stands",
        );
        assert!(
            installs(Platform::Linux, &path, home.path()).is_empty(),
            "and the directory it is in is the entry itself, which is \
             `per_user`'s to grant",
        );
    }

    /// Both halves of the hole are put on a description by the one call, so a
    /// sandbox that hands out a composed `PATH` cannot come to have one and not
    /// the other.
    ///
    /// Which is what the compile server outside every session was given wrong:
    /// it takes the same `PATH` a session does — see
    /// [`crate::build_cache::BuildCache::compiling`] — and had neither grant, so
    /// it was told to look in directories of the human's own that were not
    /// inside it.
    #[cfg(unix)]
    #[test]
    fn what_a_composed_path_names_is_granted_by_the_one_call() {
        let home = tempfile::tempdir().unwrap();
        let (local, version) = (
            home.path().join(".local/bin"),
            home.path().join(".local/share/claude/versions/0.0.0"),
        );

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("claude"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(version.join("claude"), local.join("claude")).unwrap();

        let path = joined(&[local.as_os_str(), OsStr::new("/usr/bin")]);
        let mut surface = Surface::starting_in(home.path().to_owned());

        reaching(Platform::Linux, &path, home.path(), &mut surface);

        let granted: Vec<(&Path, Reach)> = surface
            .reaches()
            .iter()
            .filter_map(|access| match access {
                Access::Own { path, reach } => Some((path.as_path(), *reach)),
                _ => None,
            })
            .collect();

        assert_eq!(
            granted,
            vec![
                (local.as_path(), Reach::ReadOnly),
                (version.as_path(), Reach::ReadOnly),
            ],
            "the entry the `PATH` named and the install its program links into, \
             both read-only and neither of them without the other",
        );
    }

    /// And on a Mac the `PATH` need not have named it: a server started from
    /// the Dock composes the home's own `.local/bin` onto the floor, and what
    /// is granted is that directory and the version its `claude` links into.
    ///
    /// The whole of ADR-0016's *Macs* in one case, and the one a bundle in
    /// `/Applications` really is: launchd hands the app four system
    /// directories, Anthropic's installer left a link under the home, and both
    /// halves of the hole have to close on the floor's account alone for that
    /// harness to start inside a session.
    #[cfg(unix)]
    #[test]
    fn a_mac_grants_the_local_install_its_own_floor_named() {
        let home = tempfile::tempdir().unwrap();
        let (local, version) = (
            home.path().join(".local/bin"),
            home.path().join(".local/share/claude/versions/0.0.0"),
        );

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("claude"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(version.join("claude"), local.join("claude")).unwrap();

        // What an app started from the Dock is handed, and the whole of it.
        let path = composed(
            Platform::MacOs,
            NOTHING_INSTALLED,
            OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin"),
            Some(home.path()),
        );

        assert_eq!(
            apart(&path).next(),
            Some(local.as_os_str()),
            "the floor puts it in front of everything launchd said: {path:?}",
        );

        let mut surface = Surface::starting_in(home.path().to_owned());

        reaching(Platform::MacOs, &path, home.path(), &mut surface);

        let granted: Vec<(&Path, Reach)> = surface
            .reaches()
            .iter()
            .filter_map(|access| match access {
                Access::Own { path, reach } => Some((path.as_path(), *reach)),
                _ => None,
            })
            .collect();

        assert_eq!(
            granted,
            vec![
                (local.as_path(), Reach::ReadOnly),
                (version.as_path(), Reach::ReadOnly),
            ],
            "and a directory the floor named is granted exactly as one the \
             human's own `PATH` named, the link in it followed the same way",
        );
    }

    /// A chain of more than one link is granted every directory it goes
    /// through, and not only the one it ends in.
    ///
    /// A link is resolved by whoever runs the program, so a session handed the
    /// two ends of a chain and not its middle finds an `ENOENT` where a harness
    /// is — a row that ticked out here, where the whole chain is there, and a
    /// session that could not start.
    #[cfg(unix)]
    #[test]
    fn a_chain_of_links_is_granted_every_directory_it_goes_through() {
        let home = tempfile::tempdir().unwrap();
        let (local, current, version) = (
            home.path().join(".local/bin"),
            home.path().join(".local/state/claude"),
            home.path().join(".local/share/claude/versions/0.0.0"),
        );

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&current).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("claude"), "#!/bin/sh\n").unwrap();

        // Two hops: the name, a link naming whichever version is current, and
        // the version's own directory at the end of it.
        std::os::unix::fs::symlink(version.join("claude"), current.join("claude")).unwrap();
        std::os::unix::fs::symlink(current.join("claude"), local.join("claude")).unwrap();

        let path = joined(&[local.as_os_str()]);

        assert_eq!(
            opened(
                Platform::Linux,
                "claude",
                Some(&path),
                None,
                Some(home.path())
            ),
            vec![current.join("claude"), version.join("claude")],
            "what a session opens to run it is the middle link and the file, in \
             the order it opens them",
        );
        assert_eq!(
            installs(Platform::Linux, &path, home.path()),
            vec![current.clone(), version.clone()],
            "so both of their directories are granted, the middle one being as \
             much a path a session opens as the last",
        );
    }

    /// And a chain whose middle leaves the home is a name a session does not
    /// have, however plainly the file at the end of it is under one: what says
    /// so is the hop that left, that being where the trail goes cold.
    #[cfg(unix)]
    #[test]
    fn a_chain_that_leaves_the_home_partway_is_a_name_not_found() {
        let home = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let (local, version) = (
            home.path().join(".local/bin"),
            home.path().join(".local/share/claude/versions/0.0.0"),
        );

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("claude"), "#!/bin/sh\n").unwrap();

        // Out of the home and back into it: both ends are the human's own and
        // the middle is somewhere no sandbox binds.
        std::os::unix::fs::symlink(version.join("claude"), elsewhere.path().join("claude"))
            .unwrap();
        std::os::unix::fs::symlink(elsewhere.path().join("claude"), local.join("claude")).unwrap();

        let path = joined(&[local.as_os_str()]);

        assert_eq!(
            standing(
                Platform::Linux,
                "claude",
                Some(&path),
                None,
                None,
                Some(home.path()),
            ),
            Standing::Leading {
                at: local.join("claude"),
                target: elsewhere.path().join("claude"),
            },
            "the hop a session could not open is what the row has to name",
        );
        assert!(
            installs(Platform::Linux, &path, home.path()).is_empty(),
            "and nothing of either end is bound on the chain's account",
        );
    }

    /// A link into somewhere outside the home, and one that leads nowhere at
    /// all, are both a name a session does not have: the row reads absent, and
    /// neither directory is bound on the link's account.
    ///
    /// Which is what keeps the hole where [`per_user`] left it — nothing
    /// outside the home becomes reachable because a program pointed at it — and
    /// what keeps a session from being handed a name that would fail to exec.
    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_home_and_a_link_to_nothing_are_both_a_name_not_found() {
        let home = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let local = home.path().join(".local/bin");

        std::fs::create_dir_all(&local).unwrap();

        // An install of the machine's own, somewhere no sandbox binds: an
        // `/opt/claude` is what this stands for, and a temporary directory is
        // under neither the home nor the floor the same way.
        std::fs::write(elsewhere.path().join("claude"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(elsewhere.path().join("claude"), local.join("claude")).unwrap();

        // And a link whose target was taken away, which is what an uninstall
        // leaves behind.
        std::os::unix::fs::symlink(home.path().join("gone/codex"), local.join("codex")).unwrap();

        let path = joined(&[local.as_os_str()]);

        for program in ["claude", "codex"] {
            assert_eq!(
                install(
                    Platform::Linux,
                    program,
                    Some(&path),
                    None,
                    Some(home.path())
                ),
                None,
                "a session given `{program}` would find a path with nothing \
                 behind it, so the name is not found at all",
            );
        }

        assert!(
            installs(Platform::Linux, &path, home.path()).is_empty(),
            "and nothing is bound on either link's account",
        );
    }

    /// A relative target is read as the place it lands rather than as the name
    /// the join spells: a `..` climbing out of the home is a link out of the
    /// home, and nothing outside it is bound because a program pointed at it.
    ///
    /// The way `npm` writes a target — `../lib/node_modules/…` — is the reason
    /// this is the ordinary case rather than a corner. One of them stays inside
    /// the home and is granted; the other climbs past it and is not found at
    /// all.
    #[cfg(unix)]
    #[test]
    fn a_relative_target_is_read_as_where_it_lands_rather_than_how_it_is_spelled() {
        let holding = tempfile::tempdir().unwrap();
        let (home, elsewhere) = (holding.path().join("you"), holding.path().join("opt"));
        let (local, lib) = (home.join(".npm-global/bin"), home.join(".npm-global/lib"));

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();

        // The install `npm` leaves: a link out of `bin` and back down into the
        // `lib` beside it, which is under the home however it is spelled.
        std::fs::write(lib.join("codex"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink("../lib/codex", local.join("codex")).unwrap();

        // And one climbing past the home altogether, which is the same spelling
        // and a different place.
        std::fs::write(elsewhere.join("claude"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink("../../../opt/claude", local.join("claude")).unwrap();

        let path = joined(&[local.as_os_str()]);

        assert_eq!(
            install(Platform::Linux, "codex", Some(&path), None, Some(&home)).as_deref(),
            Some(lib.join("codex").as_path()),
            "the `..` is taken out of the name, so what a row says is the file \
             a session runs",
        );
        assert_eq!(
            install(Platform::Linux, "claude", Some(&path), None, Some(&home)),
            None,
            "and a target that climbs out of the home is a link out of the \
             home, whatever the name it is spelled with begins with",
        );
        assert_eq!(
            installs(Platform::Linux, &path, &home),
            vec![lib.clone()],
            "so the one inside is granted and the one outside is bound by \
             nothing at all",
        );
    }

    /// And a link that lands nowhere a session reaches does not end the search:
    /// the entry after it is where a session's own `execvp` would go next, an
    /// `ENOENT` being what makes a `PATH` search a search.
    ///
    /// Which is the case a machine really has: a `~/.local/bin/claude` left over
    /// from an install that has gone, and the distribution's own further down
    /// the list.
    #[cfg(unix)]
    #[test]
    fn a_link_landing_nowhere_leaves_the_entry_after_it_still_found() {
        let home = tempfile::tempdir().unwrap();
        let (local, system) = (home.path().join(".local/bin"), home.path().join("system"));

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&system).unwrap();
        std::os::unix::fs::symlink(home.path().join("gone/claude"), local.join("claude")).unwrap();
        std::fs::write(system.join("claude"), "#!/bin/sh\n").unwrap();

        let path = joined(&[local.as_os_str(), system.as_os_str()]);

        assert_eq!(
            install(
                Platform::Linux,
                "claude",
                Some(&path),
                None,
                Some(home.path())
            )
            .as_deref(),
            Some(system.join("claude").as_path()),
            "the stale link is passed over rather than answered with",
        );
        assert_eq!(
            installs(Platform::Linux, &path, home.path()),
            Vec::<std::path::PathBuf>::new(),
            "and what was found is a `PATH` entry's own file, which grants \
             nothing further",
        );
    }

    /// A link into the machine's own toolchain is found all the same, and
    /// nothing is granted for it: the floor is a directory every session holds
    /// already.
    #[cfg(unix)]
    #[test]
    fn a_link_into_the_machines_own_floor_is_found_and_granted_nothing() {
        assert!(
            reachable(Platform::Linux, OsStr::new("/usr/lib/git/git"), None),
            "what a `/usr/bin/git` linking into the machine's own lands on is \
             under the floor, which is bound in every sandbox there is",
        );
        assert!(
            !reachable(Platform::Linux, OsStr::new("/opt/claude/claude"), None),
            "and an install nothing binds is somewhere a session opens and \
             finds absent",
        );
        assert!(
            reachable(
                Platform::Linux,
                OsStr::new("/home/you/.local/bin/claude"),
                Some(Path::new("/home/you"))
            ),
            "while the human's own home is reachable because Verkstead grants \
             it — see `per_user` and `installs`",
        );
    }

    /// And on Windows nothing is followed and nothing is granted: what a
    /// session reaches there is written on the real path as the boundary is,
    /// and what a name means is `%PATHEXT%`'s.
    #[test]
    fn a_windows_name_is_resolved_and_left_where_it_was_found() {
        let home = tempfile::tempdir().unwrap();
        let local = home.path().join("AppData/Roaming/npm");

        std::fs::create_dir_all(&local).unwrap();
        std::fs::write(local.join("claude.CMD"), "@echo off\n").unwrap();

        assert_eq!(
            install(
                Platform::Windows,
                "claude",
                Some(local.as_os_str()),
                Some(OsStr::new(".COM;.EXE;.BAT;.CMD")),
                Some(home.path()),
            )
            .as_deref(),
            Some(local.join("claude.CMD").as_path()),
            "the name resolves by that platform's rules and nothing more is \
             asked of it",
        );
        assert!(
            installs(Platform::Windows, local.as_os_str(), home.path()).is_empty(),
            "and the description carries none of it, the rule being the \
             boundary's own there",
        );
    }

    /// A `claude` that is the Claude Code desktop app is said to be that rather
    /// than found: it is a program that really runs, and a session handed it
    /// prints nothing and exits.
    ///
    /// The two shapes, each on its own — the app a person downloads under
    /// `%LOCALAPPDATA%`, and Squirrel's updater standing beside it. Both are
    /// `stat`s and path reading, so both are a test on a machine that is not
    /// Windows: what decides it is [`Platform`] as a value.
    ///
    /// **And the directory every Windows `PATH` already has is not one of
    /// them**, which is the other half of this: `WindowsApps` is where an
    /// app-execution alias stands, nobody here has seen Claude's there, and
    /// this answer refuses a session rather than drawing a sentence. A shape
    /// nobody has seen is a shape that stops the product on a machine it
    /// guessed wrong about.
    ///
    /// The extension is spelled the way `%PATHEXT%` spells it, as the resolving
    /// test above spells it: a Windows filesystem has no case where the one the
    /// suite is running on does.
    #[test]
    fn a_claude_that_is_the_desktop_app_is_said_to_be_the_desktop_app() {
        let machine = tempfile::tempdir().unwrap();
        let local = machine.path().join("AppData/Local");

        // The downloaded app, which runs out of a versioned directory under the
        // one it installed into.
        let app = local.join("AnthropicClaude/app-1.2.3");

        // An install of the same shape somewhere else, known by the updater
        // standing beside what it updates.
        let squirrel = machine.path().join("Vendor");

        // And the directory app-execution aliases stand in, which is on every
        // Windows `PATH` and says nothing about what is standing there.
        let alias = local.join("Microsoft/WindowsApps");

        for directory in [&app, &squirrel, &alias] {
            std::fs::create_dir_all(directory).unwrap();
            std::fs::write(directory.join("claude.EXE"), "an Electron app\n").unwrap();
        }

        std::fs::write(squirrel.join("Update.exe"), "Squirrel\n").unwrap();

        let said = |directory: &Path, program| {
            standing(
                Platform::Windows,
                program,
                Some(directory.as_os_str()),
                None,
                Some(OsStr::new(".COM;.EXE;.BAT;.CMD")),
                None,
            )
        };

        for (directory, why) in [
            (
                &app,
                "the directory the app a person downloads installs into",
            ),
            (&squirrel, "the updater standing beside the app it updates"),
        ] {
            assert_eq!(
                said(directory, "claude"),
                Standing::Desktop {
                    at: directory.join("claude.EXE"),
                },
                "{why} says what this file is, and no process was run to find \
                 out",
            );
        }

        assert_eq!(
            said(&alias, "claude"),
            Standing::Found {
                at: alias.join("claude.EXE"),
                landed: alias.join("claude.EXE"),
                through: Vec::new(),
            },
            "while a `claude` standing where the aliases do is taken at its \
             word: refusing it would stop every session on a machine whose \
             CLI happens to be reached that way",
        );

        // A `git.EXE` is somebody's git rather than an Electron app: the only
        // name this is ever asked about is Claude's own.
        std::fs::write(squirrel.join("git.EXE"), "git\n").unwrap();

        assert_eq!(
            said(&squirrel, GIT),
            Standing::Found {
                at: squirrel.join("git.EXE"),
                landed: squirrel.join("git.EXE"),
                through: Vec::new(),
            },
            "and a name that is not Claude's is never the Claude Code desktop \
             app, wherever it stands",
        );
    }

    /// While a `claude` installed any of the ordinary ways is found as it always
    /// was: the npm shim under `%APPDATA%`, and the native installer's own under
    /// the profile.
    #[test]
    fn a_claude_that_is_the_cli_is_found_the_way_it_always_was() {
        let home = tempfile::tempdir().unwrap();

        for directory in ["AppData/Roaming/npm", ".local/bin"] {
            let directory = home.path().join(directory);

            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join("claude.EXE"), "the CLI\n").unwrap();

            assert_eq!(
                standing(
                    Platform::Windows,
                    "claude",
                    Some(directory.as_os_str()),
                    None,
                    Some(OsStr::new(".COM;.EXE;.BAT;.CMD")),
                    None,
                ),
                Standing::Found {
                    at: directory.join("claude.EXE"),
                    landed: directory.join("claude.EXE"),
                    through: Vec::new(),
                },
                "a harness in a directory of neither shape is the \
                 command-line tool, and the row ticks",
            );
        }
    }

    /// A name a session cannot run is not simply absent: where it *was* seen is
    /// what says whether somebody has an install to do or a `PATH` to fix.
    ///
    /// The four answers in one machine's worth of fixture — a program on an
    /// entry the composing dropped, a link into somewhere no sandbox binds, a
    /// link with nothing at the end of it, and a name nothing on the machine
    /// has.
    #[cfg(unix)]
    #[test]
    fn a_name_a_session_cannot_run_says_where_it_was_seen() {
        let home = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let (local, dropped) = (home.path().join(".local/bin"), home.path().join("opt/bin"));

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&dropped).unwrap();

        // A `claude` the human really has, in a directory no session's `PATH`
        // holds — an `/opt/foo/bin`, which is the case this is written for.
        std::fs::write(dropped.join("claude"), "#!/bin/sh\n").unwrap();

        // A `codex` linking into an install nothing binds, and a `grok` left
        // behind by an install that has gone.
        std::fs::write(elsewhere.path().join("codex"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink(elsewhere.path().join("codex"), local.join("codex")).unwrap();
        std::os::unix::fs::symlink(home.path().join("gone/grok"), local.join("grok")).unwrap();

        // What a session gets is the entry under the home; what the server was
        // started with is that and the one the composing dropped.
        let path = joined(&[local.as_os_str()]);
        let servers = joined(&[local.as_os_str(), dropped.as_os_str()]);

        let said = |program| {
            standing(
                Platform::Linux,
                program,
                Some(&path),
                Some(&servers),
                None,
                Some(home.path()),
            )
        };

        assert_eq!(
            said("claude"),
            Standing::Beyond {
                at: dropped.join("claude"),
            },
            "the program is on this machine and no session is told about the \
             directory it is in",
        );
        assert_eq!(
            said("codex"),
            Standing::Leading {
                at: local.join("codex"),
                target: elsewhere.path().join("codex"),
            },
            "and a link into somewhere no sandbox binds says where it leads, \
             that being the install to move",
        );
        assert_eq!(
            said("grok"),
            Standing::Dangling {
                at: local.join("grok"),
            },
            "while a link with nothing at the end of it is an uninstall left \
             behind rather than a harness never installed",
        );
        assert_eq!(
            said("opencode"),
            Standing::Nowhere,
            "and a name on neither list was seen nowhere at all",
        );
    }

    /// Where a session looks answers first: a name that is both found and seen
    /// somewhere out of reach is found.
    ///
    /// Which is the ordinary machine, rather than a corner: a distribution's
    /// `claude` on a `PATH` entry every session has, and another one under an
    /// `/opt` nothing composes in.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_both_found_and_seen_beyond_is_found() {
        let home = tempfile::tempdir().unwrap();
        let (local, dropped) = (home.path().join(".local/bin"), home.path().join("opt/bin"));

        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&dropped).unwrap();
        std::fs::write(local.join("claude"), "#!/bin/sh\n").unwrap();
        std::fs::write(dropped.join("claude"), "#!/bin/sh\n").unwrap();

        assert_eq!(
            standing(
                Platform::Linux,
                "claude",
                Some(&joined(&[local.as_os_str()])),
                Some(&joined(&[local.as_os_str(), dropped.as_os_str()])),
                None,
                Some(home.path()),
            ),
            Standing::Found {
                at: local.join("claude"),
                landed: local.join("claude"),
                through: Vec::new(),
            },
            "the `PATH` a session gets is searched first and answers, the other \
             list being asked only where nothing did",
        );
    }

    /// And a `PATH` is taken apart the way the platform it belongs to writes
    /// one, which is the wizard putting a session's own list in front of
    /// somebody.
    #[test]
    fn a_path_is_listed_with_the_separator_its_platform_writes() {
        assert_eq!(
            entries(Platform::Linux, OsStr::new("/usr/bin:/bin")),
            vec![PathBuf::from("/usr/bin"), PathBuf::from("/bin")],
        );
        assert_eq!(
            entries(Platform::MacOs, OsStr::new("/opt/homebrew/bin:/usr/bin")),
            vec![
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/bin"),
            ],
        );
        assert_eq!(
            entries(
                Platform::Windows,
                OsStr::new(r"C:\Program Files\Git\cmd;C:\Windows\system32"),
            ),
            vec![
                PathBuf::from(r"C:\Program Files\Git\cmd"),
                PathBuf::from(r"C:\Windows\system32"),
            ],
            "a drive letter's own colon is not a separator, so this one is read \
             with semicolons wherever the suite is running",
        );
    }

    /// The names followed are one list, and it is every name the wizard has a
    /// row for: a backend that lands adds one arm to
    /// [`crate::sessions::binary`] and appears here with it.
    #[test]
    fn the_names_a_session_is_followed_into_are_the_harnesses_and_the_two_tools() {
        assert_eq!(
            programs(),
            &["claude", "codex", "grok", "opencode", "agy", "git", "gh"],
            "the five harnesses, then the one every session works with and the \
             one it opens a pull request with",
        );
    }

    /// And every directory a Windows session is told its profile has is one the
    /// description really makes.
    ///
    /// The half that was told and not made was the roaming one, and what fell
    /// over it was not a program looking for `APPDATA`: it was a program asking
    /// the shell where the profile's halves are, which resolves them against
    /// `USERPROFILE` and then refuses to answer for a directory that is not
    /// really there. So the compile server's sccache died looking for a config
    /// file it would not have found anyway. See [`windows_profile`].
    #[test]
    fn every_half_of_a_windows_profile_is_a_directory_the_description_makes() {
        let home = Path::new("C:/data/homes/7");
        let profile = windows_profile(home);

        let made: Vec<&Path> = profile
            .iter()
            .map(|access| match access {
                Access::Empty(path) | Access::Temporary { path, .. } => path.as_path(),
                other => panic!("a profile is directories and nothing else, not {other:?}"),
            })
            .collect();

        for (name, value) in windows_names(home) {
            if !["APPDATA", "LOCALAPPDATA", "TEMP", "TMP"].contains(&name) {
                continue;
            }

            assert!(
                made.contains(&Path::new(&value)),
                "{name} names {value:?}, which nothing makes: a Windows program \
                 that asks the shell for the profile's halves is told there are \
                 none"
            );
        }
    }

    /// And the names a Windows session is told about the machine are the
    /// machine's own facts, with the two that name somewhere shared left out.
    ///
    /// Written out again rather than read off the list: what is being asserted
    /// is the decision — the whole width of *facts about the machine* in one
    /// list, and `PUBLIC` and `DriverData` out of it because a session's
    /// directories are its own — and a decision asserted against its own
    /// implementation is nothing asserted at all. See [`MACHINE_NAMES`].
    #[test]
    fn the_machine_names_a_windows_session_is_told_name_no_shared_directory() {
        assert_eq!(
            MACHINE_NAMES,
            [
                "SystemRoot",
                "SystemDrive",
                "ComSpec",
                "PATHEXT",
                "ProgramFiles",
                "ProgramFiles(x86)",
                "ProgramW6432",
                "ProgramData",
                "ALLUSERSPROFILE",
                "CommonProgramFiles",
                "CommonProgramFiles(x86)",
                "CommonProgramW6432",
                "windir",
                "OS",
                "NUMBER_OF_PROCESSORS",
                "PROCESSOR_ARCHITECTURE",
                "PROCESSOR_IDENTIFIER",
                "PROCESSOR_LEVEL",
                "PROCESSOR_REVISION",
            ],
            "the machine facts a Windows session is told, whole: where the \
             programs are, which Windows directory, and which processor"
        );

        for shared in ["PUBLIC", "DriverData"] {
            assert!(
                !MACHINE_NAMES.contains(&shared),
                "{shared} names a directory the whole machine shares, and a \
                 session's directories are its own"
            );
        }
    }

    /// And every one of them is a name a language descriptor is refused for
    /// setting, however it is spelled.
    ///
    /// Which follows from `sets_itself` reading the one list rather than a copy
    /// of it, and is asserted because the case-folding is the part that could
    /// be wrong: `ProgramFiles(x86)`'s parentheses are not letters, so a fold
    /// that went through anything but `eq_ignore_ascii_case` could lose them.
    #[test]
    fn a_descriptor_is_refused_every_machine_name_however_it_is_written() {
        for name in MACHINE_NAMES {
            assert!(sets_itself(name), "{name} is the sandbox's own to say");
            assert!(
                sets_itself(&name.to_ascii_lowercase()),
                "{name} written in lower case is the same variable on this platform"
            );
            assert!(
                sets_itself(&name.to_ascii_uppercase()),
                "{name} written in upper case is the same variable on this platform"
            );
        }

        assert!(
            sets_itself("programfiles(x86)"),
            "the one name whose spelling is not all letters is refused too"
        );
    }

    /// And what a session is really told of them is what the server's own
    /// environment has, with a name the server has not got left unsaid.
    ///
    /// Asked of whatever machine this runs on, which is the whole of the claim:
    /// on Windows that is all nineteen, and on a Linux runner it is next to
    /// none of them — and either way nothing is invented, which is the stance
    /// [`MACHINE_NAMES`] is written under.
    #[test]
    fn a_machine_name_the_server_has_not_got_is_left_unsaid_rather_than_invented() {
        let named = windows_names(Path::new("C:/data/homes/7"));

        for name in MACHINE_NAMES {
            let said = named.iter().find(|(said, _)| *said == name);

            match std::env::var_os(name) {
                Some(value) => assert_eq!(
                    said.map(|(_, said)| said),
                    Some(&value),
                    "{name} is a fact about this machine, said as this machine says it"
                ),
                None => assert!(
                    said.is_none(),
                    "{name} is not set here, and a value guessed would stand where \
                     a missing one would have said which"
                ),
            }
        }
    }

    /// A Windows session is told the pipe and every other session the URL, and
    /// the Conversation goes on the end of whichever it was — so the base a
    /// session composes `{base}/api/v1/sets` onto is a base either way.
    ///
    /// Asked of all three platforms from the one this runs on, which is what
    /// [`Platform`] being a value rather than a `cfg` is for: what a Windows
    /// session is given is settled here rather than only on the runner that has
    /// one.
    #[test]
    fn a_windows_session_asks_through_the_pipe_and_every_other_one_through_the_url() {
        let reachable = Reachable::at("127.0.0.1:8422".parse().unwrap())
            .piped("pipe://verkstead-0123456789abcdef");

        assert_eq!(
            reachable.asking_from(Platform::Windows, 7),
            "pipe://verkstead-0123456789abcdef/conversations/7",
            "a Windows session asks through the pipe, scoped to its own Conversation"
        );

        for elsewhere in [Platform::Linux, Platform::MacOs] {
            assert_eq!(
                reachable.asking_from(elsewhere, 7),
                "http://127.0.0.1:8422/conversations/7",
                "and a {elsewhere:?} session through the URL, exactly as before"
            );
        }

        assert_eq!(
            Reachable::at("127.0.0.1:8422".parse().unwrap()).asking_from(Platform::Windows, 7),
            "http://127.0.0.1:8422/conversations/7",
            "and a Windows server that opened no pipe is the URL as well: a session \
             given no server at all could ask nothing"
        );
    }

    /// Every path on a session's `PATH` is one the policy also lets it reach,
    /// which is what says a Mac with nix-darwin gets nix's tools and one
    /// without gets Homebrew's and the system's.
    ///
    /// Whole directories rather than the paths themselves: `/usr/bin` is on the
    /// `PATH` and `/usr` is what the system list holds.
    ///
    /// **With one carve-out, which is the floor's own entry under the home.**
    /// `~/.local/bin` is in no system directory and is not meant to be: it is
    /// reached through the per-user grant every `PATH` entry under the home is
    /// reached through — see [`per_user`] — which is the other half of
    /// [`reachable`] and is why this asks that question rather than the system
    /// list alone.
    #[test]
    fn nothing_on_a_macs_path_is_a_directory_its_policy_refuses() {
        let home = Path::new("/Users/you");
        let floor = composed(
            Platform::MacOs,
            NOTHING_INSTALLED,
            OsStr::new(""),
            Some(home),
        );

        for entry in apart(&floor) {
            assert!(
                reachable(Platform::MacOs, entry, Some(home)),
                "{entry:?} is on a session's PATH and neither the system list \
                 nor a grant under the home makes it reachable"
            );
        }

        let local = OsStr::new("/Users/you/.local/bin");

        assert!(
            apart(&floor).any(|entry| entry == local),
            "the home's own install directory is on that floor: {floor:?}"
        );
        assert!(
            !APPLE_SYSTEM
                .iter()
                .any(|system| Path::new(local).starts_with(system)),
            "and it is the one entry no system directory holds — the per-user \
             grant is what a session reaches it through"
        );

        for entry in apart(OsStr::new(APPLE_INSTALLS)).chain(apart(OsStr::new(APPLE_SYSTEM_PATH))) {
            assert!(
                APPLE_SYSTEM
                    .iter()
                    .any(|system| Path::new(entry).starts_with(system)),
                "{entry:?} is written on a session's PATH and nothing in the \
                 system list makes it reachable"
            );
        }

        assert!(
            APPLE_INSTALLS
                .split(':')
                .any(|entry| entry == "/opt/homebrew/bin"),
            "a Mac with Homebrew has its actual toolchain there"
        );
        assert!(
            APPLE_SYSTEM_PATH
                .split(':')
                .any(|entry| entry == "/run/current-system/sw/bin"),
            "and a Mac running nix-darwin is not made to do without nix's"
        );
    }

    /// What a Windows path says about the volume it is on, which is what a hard
    /// link into a session's profile turns on.
    ///
    /// Read here rather than asked of the machine, which is the half of
    /// [`volume`] a test anywhere can ask: the machine's own answer is only
    /// ever the same answer said more exactly.
    #[test]
    fn a_windows_path_says_which_volume_it_is_on_whoever_is_reading_it() {
        let read = |name: &str| {
            written(Path::new(name)).map(|volume| String::from_utf8(volume).expect("ascii"))
        };

        assert_eq!(read(r"C:\Users\someone\.claude"), Some("C:".to_owned()));
        assert_eq!(
            read(r"c:/users/someone/.claude.json"),
            Some("C:".to_owned()),
            "one drive however it is written: the case is nothing and either \
             separator is the separator"
        );
        assert_eq!(
            read(r"\\?\D:\accounts\.claude"),
            Some("D:".to_owned()),
            "and the spelling that says only that what follows goes to the \
             filesystem unchanged"
        );

        assert_ne!(
            read(r"C:\data"),
            read(r"D:\accounts"),
            "two drives are two volumes, which is what refuses a session"
        );

        assert_eq!(
            read(r"\\workshop\accounts\someone\.claude"),
            Some(r"\\WORKSHOP\ACCOUNTS".to_owned()),
            "a UNC name is on the share rather than on the server"
        );
        assert_eq!(
            read(r"\\?\UNC\workshop\accounts\someone\.claude"),
            read(r"\\workshop\accounts\someone\.claude"),
            "however that name is spelled"
        );
        assert_ne!(
            read(r"\\workshop\accounts"),
            read(r"\\workshop\backups"),
            "and two shares on one server are two volumes"
        );

        assert_eq!(
            read("/home/someone/.claude"),
            None,
            "a POSIX name says nothing about a Windows volume, and every path \
             on the machine running this test is one"
        );
    }

    /// And the spelling `canonicalize` writes is the plain name it is a
    /// spelling of.
    ///
    /// Which is the whole of what refused every session on Windows: a Profile's
    /// account is resolved through a `canonicalize` and carries `\\?\`, a
    /// session's own profile is names joined together and carries none, and the
    /// machine answers *which volume* in whichever namespace it was asked in.
    /// So `\\?\C:\` and `C:\` came back for one drive and the two compared as
    /// two volumes. Asked of the prefix here rather than of the volume, because
    /// [`asked`] is the arm the machine running this test has not got.
    #[test]
    fn a_verbatim_name_is_the_plain_name_it_is_a_spelling_of() {
        let plain = |name: &str| plainly(Path::new(name)).display().to_string();

        assert_eq!(
            plain(r"\\?\C:\Users\someone\.claude.json"),
            r"C:\Users\someone\.claude.json",
        );
        assert_eq!(
            plain(r"\\.\D:\accounts\someone"),
            r"D:\accounts\someone",
            "either of the two prefixes that say the same thing"
        );
        assert_eq!(
            plain(r"\\?\UNC\workshop\accounts\someone"),
            r"\\workshop\accounts\someone",
            "and a verbatim UNC name is the UNC name, two separators and all"
        );

        assert_eq!(
            plain(r"C:\Users\someone"),
            r"C:\Users\someone",
            "a name carrying no such prefix is itself"
        );
        assert_eq!(
            plain("/home/someone/.claude"),
            "/home/someone/.claude",
            "and so is every path on the machine running this test"
        );
    }

    /// And what that comes to for a Profile: an account this platform cannot
    /// hard-link into a session's profile, and one it can.
    #[test]
    fn an_account_with_a_file_on_another_volume_is_one_that_cannot_be_joined_in() {
        // A directory that is really one, because that is the question this
        // asks of each of an account's paths: a directory is joined in by a
        // junction and everything else by a hard link.
        let account = tempfile::tempdir().unwrap();

        // A Claude account named by its paths alone: the login inside the
        // directory half is a file a hard link is asked for too, so the
        // directory has to be on a volume this test can say.
        let claude_in = |dir: &str, config: &str| {
            store::Account::claude(PathBuf::from(dir), PathBuf::from(config))
        };
        let claude = |config: &str| claude_in(r"C:\Users\someone\.claude", config);

        let profile = Path::new(r"C:\ProgramData\Verkstead\homes\7");
        let elsewhere = r"D:\accounts\someone\.claude.json";

        assert_eq!(
            across_volumes(Platform::Windows, profile, &claude(elsewhere)),
            Some(PathBuf::from(elsewhere)),
            "the file half is what a hard link is asked for, and it is on \
             another drive"
        );

        assert_eq!(
            across_volumes(
                Platform::Windows,
                profile,
                &claude(r"C:\Users\someone\.claude.json"),
            ),
            None,
            "and one volume is the whole of what it needed"
        );

        // On the machine this is for, the directory is a real one and so is
        // left out, and what is found is the login inside it. Here neither is
        // there, so either name will do: what is asked is the drive.
        let found = across_volumes(
            Platform::Windows,
            profile,
            &claude_in(
                r"D:\accounts\someone\.claude",
                r"C:\Users\someone\.claude.json",
            ),
        )
        .expect("a login on another drive is one a hard link cannot join in");

        assert_eq!(written(&found), Some(b"D:".to_vec()));

        // OpenCode's account is two directories inside the one its Profile names.
        for inside in [OPENCODE_CONFIG_INSIDE_HOME, OPENCODE_DATA_INSIDE_HOME] {
            std::fs::create_dir_all(account.path().join(inside)).unwrap();
        }

        // On either memory switch, and that is the whole of what changed on the
        // 2.x line: there is no login file to ask a hard link for, so what is
        // left of an OpenCode account here is its two directories, and
        // directories are junctioned in — which crosses volumes and asks
        // nothing of either. Where memory is off, the login is lent into the
        // root's own store by a command rather than linked, and a command has
        // no volume to be on.
        assert_eq!(
            across_volumes(
                Platform::Windows,
                profile,
                &store::Account::home(store::AgentType::OPENCODE, account.path().to_owned()),
            ),
            None,
            "an OpenCode account is joined in by junctions alone"
        );

        // And a Codex account, whose root is given its login by hard link.
        let codex = across_volumes(
            Platform::Windows,
            profile,
            &store::Account::home(
                store::AgentType::CODEX,
                PathBuf::from(r"D:\accounts\someone\.codex"),
            ),
        )
        .expect("a Codex login on another drive is one a hard link cannot join in");

        assert_eq!(written(&codex), Some(b"D:".to_vec()));
        assert_eq!(
            across_volumes(
                Platform::Windows,
                profile,
                &store::Account::home(
                    store::AgentType::CODEX,
                    PathBuf::from(r"C:\Users\someone\.codex")
                ),
            ),
            None,
            "and one on the profile's drive joins in"
        );

        // And a Grok Build account, whose root is given its login the same way.
        let grok = across_volumes(
            Platform::Windows,
            profile,
            &store::Account::home(
                store::AgentType::GROK,
                PathBuf::from(r"D:\accounts\someone\.grok"),
            ),
        )
        .expect("a Grok login on another drive is one a hard link cannot join in");

        assert_eq!(written(&grok), Some(b"D:".to_vec()));

        assert_eq!(
            across_volumes(
                Platform::Linux,
                Path::new("/home/verkstead"),
                &claude(elsewhere),
            ),
            None,
            "and the two platforms that mount or symlink a path in ask this of \
             nobody"
        );
    }

    /// Where a session reaches the device keeping this one is the `kept_by`
    /// address with the Keeper's **peer port** taken off: what goes back on is a
    /// provider's own port, not the one Verkstead is dialled on.
    ///
    /// A device with no `kept_by` is nobody's Annex and has nothing to say here;
    /// one whose Keeper named no address is reached at what it advertises, which
    /// is read off the roster rather than written down, so there is likewise
    /// nothing to take a port off.
    #[test]
    fn a_kept_device_reaches_its_keeper_at_the_address_without_the_peer_port() {
        let kept = |at: &str| {
            keeper_reached_at(
                &crate::settings::Config::read(&format!(
                    "kept_by:\n  device: 86f1933fecb070cbee865fbb84819d14\n  \
                     fingerprint: \"3F:0A\"\n  at: {at}\n"
                ))
                .unwrap(),
            )
        };

        assert_eq!(
            kept("172.18.96.1:8423"),
            Some("172.18.96.1".to_owned()),
            "the Windows side of WSL's NAT, which is where a model server the \
             human runs answers"
        );

        assert_eq!(
            kept("127.0.0.1:8423"),
            Some("127.0.0.1".to_owned()),
            "and under mirrored networking it is the loopback, which is what \
             opencode would have looked at anyway"
        );

        assert_eq!(
            kept("\"[fd00::1]:8423\""),
            Some("[fd00::1]".to_owned()),
            "an IPv6 literal keeps the brackets a URL wants"
        );

        assert_eq!(
            kept("keeper.example:8423"),
            Some("keeper.example".to_owned()),
            "and a name is read the way a reader of the line would read it"
        );

        assert_eq!(
            keeper_reached_at(&crate::settings::Config::read("").unwrap()),
            None,
            "a device that is nobody's Annex names nothing",
        );

        assert_eq!(
            keeper_reached_at(
                &crate::settings::Config::read(
                    "kept_by:\n  device: 86f1933fecb070cbee865fbb84819d14\n  \
                     fingerprint: \"3F:0A\"\n"
                )
                .unwrap()
            ),
            None,
            "and nor does an Annex whose Keeper wrote no address to dial it at",
        );
    }

    /// And a **mirror** of a member's account is never the account elsewhere,
    /// whatever drive that member keeps its own on: the mirror is under the Data
    /// Directory, which is the directory a session's profile is under too, so the
    /// hard link that joins the login in never leaves the volume and this cannot
    /// fire for one — see [`Homes::account_mirror`], where that is the point.
    #[test]
    fn a_mirrored_account_is_on_the_data_directorys_volume() {
        let data = Path::new(r"C:\ProgramData\Verkstead");
        let homes = Homes::on(Platform::Windows, PathBuf::from(r"C:\Users\someone"), data);

        // Whatever the Profile's binding on the device it is bound on names, which is a
        // path on that machine and may be any drive at all — the thing a mirror exists
        // so that this device never has to join in.
        for elsewhere in [store::AgentType::CLAUDE, store::AgentType::CODEX] {
            let at_home = kept_in(elsewhere, Path::new(r"Z:\accounts\someone")).unwrap();

            assert!(
                across_volumes(
                    Platform::Windows,
                    homes.for_conversation(7).path(),
                    &at_home,
                )
                .is_some(),
                "the account as the device it is bound on keeps it is on another drive",
            );

            let mirrored = kept_in(
                elsewhere,
                &homes.account_mirror("0b0e4c1a-5d2f-4e7b-9a3c-6f1d2e3b4a5c"),
            )
            .unwrap();

            assert_eq!(
                across_volumes(
                    Platform::Windows,
                    homes.for_conversation(7).path(),
                    &mirrored,
                ),
                None,
                "and the mirror of it is under the Data Directory, with the \
                 profile it is joined into",
            );
        }
    }

    /// A Conversation's HOME is the server's own where a mount can be made
    /// empty over it, and a real directory of Verkstead's own where none can.
    #[test]
    fn a_platform_with_no_mounts_gives_each_conversation_a_home_of_its_own() {
        let data = Path::new("/data");
        let servers = PathBuf::from("/home/verkstead");

        let linux = Homes::on(Platform::Linux, servers.clone(), data);
        assert_eq!(
            linux.for_conversation(7).path(),
            servers,
            "a tmpfs over the server's own home is what makes it empty"
        );

        for platform in [Platform::MacOs, Platform::Windows] {
            let homes = Homes::on(platform, servers.clone(), data);

            assert_eq!(
                homes.for_conversation(7).path(),
                Path::new("/data/homes/7"),
                "{platform:?} has nothing to mount, so the directory is really made"
            );
            assert_ne!(
                homes.for_conversation(8).path(),
                homes.for_conversation(7).path(),
                "and one Conversation's HOME is not another's"
            );
        }
    }

    /// And its handoff directory comes with it, which is what keeps two
    /// Conversations running at once out of each other's document.
    ///
    /// `/tmp` is a filesystem of the session's own where a mount makes one and
    /// the machine's one real directory where none does — so the handoff is
    /// reached under HOME on the second, and a HOME is already one directory
    /// per Conversation there. See [`handoffs`].
    #[test]
    fn the_handoff_directory_is_reached_wherever_that_home_makes_it_the_conversations_own() {
        let data = Path::new("/data");
        let servers = PathBuf::from("/home/verkstead");

        let linux = Homes::on(Platform::Linux, servers.clone(), data);
        assert_eq!(
            linux.for_conversation(7).handoffs(),
            Path::new(handoffs::INSIDE),
            "a tmpfs makes that one path a directory per session already"
        );

        for platform in [Platform::MacOs, Platform::Windows] {
            let homes = Homes::on(platform, servers.clone(), data);

            assert_eq!(
                homes.for_conversation(7).handoffs(),
                Path::new("/data/homes/7/verkstead"),
                "{platform:?} reaches it under the HOME it was given"
            );
            assert_ne!(
                homes.for_conversation(8).handoffs(),
                homes.for_conversation(7).handoffs(),
                "and the Conversation beside it is writing somewhere else entirely"
            );
        }
    }

    /// A packaged binary is a wrapper and a dotted file beside it, and a
    /// packaged server is the second of the two — see [`unwrapped`].
    #[test]
    fn a_wrapped_executable_resolves_to_the_wrapper_beside_it() {
        let bin = tempfile::tempdir().unwrap();

        std::fs::write(bin.path().join("verkstead"), "#!/bin/sh\n").unwrap();
        std::fs::write(bin.path().join(".verkstead-wrapped"), "an ELF\n").unwrap();

        let executable = Executable::at(
            Platform::HERE,
            bin.path().join(".verkstead-wrapped"),
            bin.path(),
        )
        .expect("the file is there to be equipped with");

        assert_eq!(
            executable.path(),
            bin.path().join("verkstead"),
            "the wrapper is what puts git on the CLI's PATH, so it is what a session gets"
        );
    }

    /// And an unpackaged one is itself: a `cargo build` leaves no wrapper, and
    /// neither does a dotted name with nothing beside it.
    #[test]
    fn an_unwrapped_executable_is_the_one_that_was_named() {
        let bin = tempfile::tempdir().unwrap();
        let path = bin.path().join("verkstead");
        std::fs::write(&path, "an ELF\n").unwrap();

        let executable =
            Executable::at(Platform::HERE, path.clone(), bin.path()).expect("the file is there");

        assert_eq!(executable.path(), path);
    }

    /// A binary replaced under a running server, which is what an upgrade is:
    /// there is nothing left to bind, and saying so is what stops a session
    /// being equipped with the machine's install instead.
    #[test]
    fn an_executable_that_is_not_there_equips_nobody() {
        let bin = tempfile::tempdir().unwrap();

        assert!(Executable::at(Platform::HERE, bin.path().join("verkstead"), bin.path()).is_none());
    }

    /// An image that runs `script` as the whole of whatever verb it is given.
    ///
    /// A script rather than a binary because what the probe asks of an image is
    /// whether the machine will run the file at all — and a shell script that
    /// exits 127 with a loader's complaint on stderr is the same answer to that
    /// question as an ELF whose libraries are missing. Unix alone: the mode bit
    /// is what makes it an image, and Windows has no such thing.
    #[cfg(unix)]
    fn image(dir: &Path, script: &str) -> Executable {
        let path = dir.join(VERKSTEAD);
        crate::stand_ins::program(&path, &format!("#!/bin/sh\n{script}\n"));

        Executable::at(Platform::HERE, path, dir).expect("the file was just written")
    }

    /// The probe is a run of the image, and the verb is the one that reaches
    /// for nothing — see [`Executable::probe`].
    ///
    /// Once, and at startup: the count is what says a session's spawn asks the
    /// image nothing, because a probe per spawn would be a process started for
    /// every session to answer what was already known.
    #[test]
    #[cfg(unix)]
    fn an_image_that_answers_the_guide_equips_every_session_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        let image = image(dir.path(), &format!("echo \"$@\" >> {}", ran.display()));

        assert!(
            image.probed().is_some(),
            "an image that runs is one every session can ask with"
        );

        let runs = std::fs::read_to_string(&ran).unwrap();
        assert_eq!(
            runs.lines().collect::<Vec<_>>(),
            [GUIDE],
            "the image is run once, with the verb that opens nothing"
        );
    }

    /// And one that will not run equips nobody, the same as one that is not
    /// there — with what the machine said about it carried out for the startup
    /// log, which is the only place a human finds out what to replace.
    #[test]
    #[cfg(unix)]
    fn an_image_that_will_not_run_equips_nobody() {
        let dir = tempfile::tempdir().unwrap();
        let image = image(
            dir.path(),
            "echo 'libgtk-3.so.0: cannot open shared object file' >&2\nexit 127",
        );

        let refused = format!("{:?}", image.probe().expect_err("it exits 127"));

        assert!(
            refused.contains("libgtk-3.so.0"),
            "the log line has to say what would not load, got {refused:?}"
        );
        assert!(
            image.probed().is_none(),
            "an image that will not run is one no session can ask with"
        );
    }

    /// And it is run in the environment a session would get rather than in this
    /// process's own, which is the whole of what the probe is worth.
    ///
    /// `HOME` stands for the environment here: it is set for anything a human
    /// or a service manager started, a shell that inherits nothing does not
    /// invent one, and it is not a variable a sandbox passes through — see
    /// [`Sandbox::surface`], which sets a home of the session's own. An image
    /// that saw this process's would have seen its `LD_LIBRARY_PATH` too, which
    /// is the variable that makes a bundled AppImage pass a probe it should
    /// fail.
    #[test]
    #[cfg(unix)]
    fn the_probe_runs_the_image_in_a_session_environment_rather_than_the_servers() {
        assert!(
            std::env::var_os("HOME").is_some(),
            "this process has to have a HOME for its absence inside to mean anything"
        );

        let dir = tempfile::tempdir().unwrap();
        let saw = dir.path().join("saw");
        let image = image(
            dir.path(),
            &format!("echo \"${{HOME-nothing}}\" > {}", saw.display()),
        );

        image.probe().expect("the image runs");

        assert_eq!(
            std::fs::read_to_string(&saw).unwrap().trim(),
            "nothing",
            "the server's own environment is not what a session runs the image in"
        );
    }
}

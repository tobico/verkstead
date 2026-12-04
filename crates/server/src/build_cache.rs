//! The shared Rust build cache: one directory on the host that every sandbox
//! writes its cargo downloads and its compiled dependencies into, so a crate is
//! fetched once and compiled once for the machine rather than once per
//! Conversation.
//!
//! Every session used to start cold. A Conversation's `target/` is inside its
//! Worktree, which is deleted when the Conversation closes, and the cargo
//! registry landed in a HOME that is a fresh empty directory per sandbox — so
//! two Conversations against one repository downloaded and compiled the same
//! dependency tree twice, and the same Conversation did it again after a
//! wrap-up. Nothing about that is the human's to configure their way out of:
//! it is a fact about how a sandbox is built, so the fix is one the server
//! hands out.
//!
//! What a sandbox gets is a writable bind of this directory and three or four
//! environment variables — see [`Shared`]. Both are composed in
//! [`crate::sandbox`], because that is where the whole of what a session can
//! reach is decided; what is here is where the directory is, whether there is
//! an sccache to point at, and what the human left the switch on.
//!
//! And **one sccache server for the machine**, which is this module's other
//! half — see [`BuildCache::compiling`]. An sccache is a client and a server,
//! and the server is what actually runs `rustc`: the client in a sandbox only
//! hands it a command line. Left to itself each session's client starts a
//! server of its own, and because every sandbox shares the host's network they
//! all reach for one port — so the second Conversation to build Rust has its
//! compiles executed inside the *first* one's sandbox, which holds no bind for
//! the second one's Worktree, and the build fails outright. So Verkstead runs
//! the server itself, in a sandbox of its own that holds the Worktrees
//! directory and this cache and nothing else of the Data Directory.
//!
//! **On every platform**, which it was not always — see
//! [`compiles_through_an_sccache`]. The half of this that is directories has
//! always worked everywhere; the half that is a client talking to a server over
//! the loopback was off on Windows for as long as a session there ran inside an
//! AppContainer, which is refused the local machine. A session runs as a local
//! account of Verkstead's own now and an ordinary local account is refused
//! nothing of the sort, so the arm is a `true` with a history rather than a
//! difference between platforms.
//!
//! **And the server itself runs behind the boundary its platform has**, which
//! on Windows is the same account a session runs as, with entries of its own
//! written for the directories it compiles in — see [`compile_server`]. A
//! compile server on the host would be every Rust dependency's proc macro
//! running as whoever Verkstead runs as, which is the one thing this
//! arrangement exists not to be, whichever of the three renderings is making
//! the boundary.
//!
//! **What a session is told is no longer named here.** Which variables a
//! language gets is a descriptor — data, in the grammar an installer writes —
//! and Rust is one descriptor among however many the machine has: see
//! [`crate::languages`], which is where `CARGO_HOME` and the sccache's three
//! are now written down, and ADR-0021 for why. What is left in this module is
//! the half that could never be data: where the cache directory is, whether
//! there is an sccache to point at, and the Compile Server itself.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::languages;
use crate::languages::Languages;
use crate::platform::Platform;
use crate::sandbox::account::Logon;
use crate::sandbox::outliving;
use crate::sandbox::{self, Access, Reach, Rendering};
use crate::settings::Config;

/// What is looked for on the server's own `PATH`, and the name it is found
/// under inside a sandbox: in the directory of Verkstead's own that the binary
/// a session asks with is in — see [`crate::sandbox::own_bin`].
///
/// The same trick as that binary, for the same reason: which sccache a session
/// compiles through is the server's to choose rather than the machine's to
/// have installed, and an absolute `RUSTC_WRAPPER` is one that works whatever a
/// project's dev shell does to `PATH`. Made by a bind on Linux, where the
/// directory is nowhere on the host at all, and a link really written on a Mac,
/// where it is under the Data Directory.
pub(crate) const SCCACHE: &str = "sccache";

/// What `SCCACHE_DIR` is inside the cache directory: the compiled objects,
/// keyed by the hash of everything that went into producing them.
///
/// Here rather than in the descriptor beside the one a session is told, because
/// what reads this is the **Compile Server**, which is what actually writes
/// them — see [`compile_server`]. A session's own `SCCACHE_DIR` says the same
/// thing and is the descriptor's to say: it is what a client would start a
/// server of its own into if Verkstead's were somehow missing.
///
/// The registry half is the descriptor's outright. Cargo has locked it properly
/// since 1.68, so every session at once is two sessions queueing on the registry
/// lock rather than tearing it up between them, and nothing on this side of the
/// machine has to know where it is.
const SCCACHE_DIR: &str = "sccache";

/// How big the compiled half is allowed to get before sccache starts evicting,
/// where the human has not said. sccache's own default is 10G, which a few
/// Rust workspaces fill; this is a machine's own disk being spent on not
/// compiling things twice.
///
/// The cargo half has no eviction at all and no size to give it: what is in
/// there is what the projects on this machine depend on.
pub(crate) const SIZE: &str = "30G";

/// The `HOME` the compile server is given, which is a directory of Verkstead's
/// own holding nothing.
///
/// It has one because sccache looks for a config file under it, and a process
/// with no `HOME` at all looks for one under `/`. Beside the `bin` the sccache
/// itself is in, for the reason that is where it is: a directory of Verkstead's
/// own rather than a name inside one of the host's — `/verkstead/home` where a
/// bind makes it, and under the Data Directory where nothing can, which is why
/// it is a function of where that is. See [`crate::sandbox::own_directory`].
const COMPILING_HOME: &str = "home";

/// Where that is, for a server keeping its things under `data_dir`.
fn compiling_home(data_dir: &Path) -> PathBuf {
    sandbox::under(
        &sandbox::own_directory(Platform::HERE, data_dir),
        COMPILING_HOME,
    )
}

/// Whether a session on `platform` compiles through an sccache at all — which
/// is the whole of the difference between a cache of downloads and a cache of
/// compiled objects, and the one place it is decided.
///
/// **All three do**, and the third one did not for a while. An sccache is a
/// client and a server that talk over the loopback, and while a Windows session
/// ran inside an AppContainer there was no talking to be done: the probe's
/// connections to `127.0.0.1` and to the machine's own address both timed out
/// from inside one, and its client failed before the network at all, unable to
/// find a configuration directory in a profile the container was refused
/// (ADR-0014, *What the probe answered*). A session runs as a **local account
/// of Verkstead's own** now. An ordinary local account reaches the loopback
/// like anything else, and the profile a Windows session is handed is a real
/// one made under the Data Directory — both halves of it, because a program
/// asking the shell where its settings go is refused for a directory that is
/// not there (see [`crate::sandbox::windows_profile`]). So the arm falls the
/// other way from the container's answer, exactly as ADR-0014 said it would.
///
/// Kept as a function rather than dissolved into the `true` it now is, because
/// what it says is not *nothing here varies by platform*: it is where a
/// platform that cannot reach a compile server would be said, and it is what
/// every caller downstream is written against — the `PATH` walk below, the
/// `RUSTC_WRAPPER` in a session's environment, and the workbench's own answer
/// about whether compiles are cached.
///
/// **Read before the server's own `PATH` is walked**, which is what a platform
/// answering `false` here would come to: a [`BuildCache`] with no sccache is
/// the right answer to everything downstream already, whatever the machine has
/// installed.
///
/// A function of the platform rather than a `cfg!`, for the reason
/// [`crate::platform::Platform`] is a value: an arm this machine will never run
/// is still an arm its tests call.
pub fn compiles_through_an_sccache(platform: Platform) -> bool {
    match platform {
        Platform::Linux | Platform::MacOs | Platform::Windows => true,
    }
}

/// The build cache this server hands out: where it is, and what it can offer.
///
/// Resolved once at startup, like the Sandbox Configuration, and for the reason
/// that is: a cache directory that cannot be made is a misconfiguration to
/// report at startup rather than a session that fails to start weeks later with
/// nobody watching.
///
/// The switch that turns it off is *not* here. It is in `config.yaml` and is
/// read at every session spawn — see [`BuildCache::shared`] — so flipping it in
/// the workbench applies to the next session without a restart, which is what
/// every other setting does.
#[derive(Debug, Clone, Default)]
pub struct BuildCache {
    /// Where it is on the host, and the same path inside every sandbox.
    ///
    /// `None` is a server with no build cache to give, which the served router
    /// never is: [`BuildCache::resolve`] always produces a directory or refuses
    /// to start. It is what a router stood up for a test about something else
    /// carries — see [`BuildCache::none`].
    dir: Option<PathBuf>,

    /// The sccache binary this server found on its own `PATH`, or `None` where
    /// there is none — see [`BuildCache::resolve`] for why that is a smaller
    /// cache rather than a failure.
    sccache: Option<PathBuf>,

    /// The Data Directory, which the compile server's sandbox is read off two
    /// ways — see [`BuildCache::compiling`].
    ///
    /// The Worktrees directory under it is the whole of what that sandbox is
    /// *shown* of it: every Conversation's checkout is under that one directory
    /// and nothing else Verkstead keeps is, so one entry covers every
    /// Conversation there will ever be while leaving the database and the
    /// settings files outside. And where the sccache and the compile server's
    /// own HOME are found inside is read off it too, because on a Mac a
    /// directory of Verkstead's own is one under here rather than a name a bind
    /// invents — see [`crate::sandbox::own_directory`].
    data_dir: Option<PathBuf>,

    /// The one sccache server this machine compiles through, once something has
    /// asked for it.
    ///
    /// Behind a handle every clone of this shares, because every clone is the
    /// same machine's: [`BuildCache`] is cloned into the blocking thread each
    /// session is built on, and a server per clone would be a server per
    /// session, which is the thing this whole arrangement exists to stop.
    compiling: Arc<Mutex<Option<Compiling>>>,

    /// How many sessions and terminals are running that could be compiling
    /// through it — see [`Compiles`], which is what one of them holds.
    ///
    /// Counted because the one reason the Compile Server is started again that
    /// is not a size or a death is a Worktree it was not told about, and that
    /// restart is held back while anything could be mid-compile — see
    /// [`deciding`].
    ///
    /// **And it is what says nothing is running**, which is the one thing the
    /// sweep waits on — see [`crate::eviction`]. Every session and every
    /// Conversation Terminal is a launch through here, so a count of nought is
    /// a machine with nothing of either alive.
    using: Arc<AtomicUsize>,

    /// Held by the sweep for the moment it moves one unit out of a store, and by
    /// a launch for the moment it is counted in `using` — see
    /// [`BuildCache::moving`]. So a launch waits for the unit being moved, and
    /// the sweep, finding it counted, moves nothing more.
    moving: Arc<Mutex<()>>,

    /// Told when `using` comes down to nought — see [`BuildCache::idle`].
    idle: Arc<tokio::sync::Notify>,
}

/// One session or terminal that could be compiling through the Compile Server,
/// held for as long as what it started is running.
///
/// Handed out by [`BuildCache::compiling`] and carried by the sandbox into what
/// its rendering leaves to see to — see [`crate::sandbox::Closing`] — which is
/// what is held until the process has been reaped. Letting go of it is the
/// session being over as far as the Compile Server is concerned — and, the last
/// one going, the machine being idle as far as the sweep of the stores is — see
/// [`BuildCache::idle`].
#[derive(Debug)]
pub struct Compiles {
    using: Arc<AtomicUsize>,
    idle: Arc<tokio::sync::Notify>,
}

impl Drop for Compiles {
    fn drop(&mut self) {
        // The last one going is the machine falling idle, which a sweep that
        // came due while it ran is waiting for.
        if self.using.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.idle.notify_waiters();
        }
    }
}

/// The compile server as it is running: the process, and the size and the
/// Worktrees it was started with.
///
/// The size is kept because sccache reads `SCCACHE_CACHE_SIZE` once, when the
/// server starts. The human changing it in the workbench would otherwise be a
/// setting that saves and does nothing — so a size that no longer matches is
/// what makes the next session start the server again.
#[derive(Debug)]
struct Compiling {
    server: Started,
    size: String,

    /// And the Worktrees it was told as `SCCACHE_BASEDIRS`, which it reads once
    /// as well — see [`BASEDIRS`], and [`deciding`] for when a Worktree missing
    /// from here is worth starting it again over.
    worktrees: Vec<PathBuf>,

    /// And what holds it to this server's life on the platform whose answer is
    /// something to hold: the Job Object it is in — see
    /// [`crate::sandbox::outliving::held`]. Nothing at all on the two whose
    /// answer is said elsewhere, and held rather than read either way: letting
    /// go of it is what ends the tree.
    _held: outliving::Held,
}

/// The Compile Server as a process this machine really started, whichever of
/// the two ways it was started.
///
/// **Because the standard library cannot start it on every platform.** A
/// rendering that names no account is an ordinary `Command` and hands back a
/// `Child`; a Windows one names the session account, which is
/// `CreateProcessWithLogonW` — see `sandbox::starting::left_running`, and
/// [`Rendering`], whose conversion into a `Command` refuses rather than
/// quietly starting a compile server as the human.
///
/// What [`Compiling`] does with one is the three things anybody does with a
/// child: ask whether it is still up, end it, and wait for it to go.
#[derive(Debug)]
enum Started {
    /// Started by the standard library, which is both of the platforms whose
    /// boundary is a wrapper in front of the process.
    Ordinarily(Child),

    /// And started as the local account of Verkstead's own that is the boundary
    /// on the third — see `sandbox::starting::Running`.
    #[cfg(windows)]
    AsTheAccount(sandbox::starting::Running),
}

impl Started {
    /// Whether it has stopped, without waiting to find out.
    fn stopped(&mut self) -> bool {
        match self {
            Started::Ordinarily(child) => !matches!(child.try_wait(), Ok(None)),

            #[cfg(windows)]
            Started::AsTheAccount(running) => !matches!(running.try_wait(), Ok(None)),
        }
    }

    /// Ended, and waited for: what [`Compiling::drop`] is.
    fn ended(&mut self) {
        match self {
            Started::Ordinarily(child) => {
                let _ = child.kill();
                let _ = child.wait();
            }

            #[cfg(windows)]
            Started::AsTheAccount(running) => {
                let _ = running.kill();
                let _ = running.wait();
            }
        }
    }
}

impl outliving::InAJob for Started {
    fn id(&self) -> u32 {
        match self {
            Started::Ordinarily(child) => outliving::InAJob::id(child),

            #[cfg(windows)]
            Started::AsTheAccount(running) => outliving::InAJob::id(running),
        }
    }

    #[cfg(windows)]
    fn handle(&self) -> std::os::windows::io::RawHandle {
        match self {
            Started::Ordinarily(child) => outliving::InAJob::handle(child),
            Started::AsTheAccount(running) => outliving::InAJob::handle(running),
        }
    }
}

impl Drop for Compiling {
    /// Stopping it is letting go of it.
    ///
    /// What makes the server Verkstead's rather than something left running on
    /// the machine is the platform's own answer to the case that matters — the
    /// server exiting: `--die-with-parent` on Linux, a keeper of Verkstead's
    /// own on a Mac, which has no such flag to be started with, and on Windows
    /// the Job Object above, whose promise is kept by the handle closing
    /// however this process ends (see [`crate::sandbox::outliving`]). This
    /// covers the other case: a size the human changed, where the old server is
    /// replaced while Verkstead carries on, and where nothing else would ever
    /// tell it to go.
    ///
    /// **And waited for until its port is free**, because the process waited
    /// for is the wrapper the server was started in rather than the server: on
    /// Linux it goes when bwrap goes, by `--die-with-parent`, but a moment
    /// later than that. A server started again inside that moment — a new
    /// Worktree, a Clear — finds the port held, says "Address in use" and
    /// exits, and every session after it starts one of its own.
    fn drop(&mut self) {
        self.server.ended();

        let began = std::time::Instant::now();

        while std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, SCCACHE_PORT)).is_err()
            && began.elapsed() < LETTING_GO
        {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

/// The port the Compile Server listens on, which is sccache's own default:
/// nothing tells it another, and nothing tells a session's client one either.
const SCCACHE_PORT: u16 = 4226;

/// How long a stopped Compile Server is given to let go of [`SCCACHE_PORT`]
/// before the next is started regardless. Bounded because the port held by
/// something else entirely is no reason for a session to wait forever: that
/// next server then fails to start, which is said, and sessions fall back.
const LETTING_GO: std::time::Duration = std::time::Duration::from_secs(5);

impl BuildCache {
    /// The cache at `configured`, or at the XDG cache directory where nothing
    /// was configured — `$XDG_CACHE_HOME/verkstead`, or `~/.cache/verkstead`
    /// where the machine leaves the XDG variable unset, which is the
    /// specification's own fallback and what most machines have.
    ///
    /// That reading is [`crate::platform::cache_dir`]'s rather than this
    /// module's: one place reads the environment for every directory of
    /// Verkstead's own, so a relative `XDG_CACHE_HOME` — or a relative `HOME`
    /// — is ignored here exactly as it is ignored for the Data Directory,
    /// because either would otherwise resolve against whatever directory the
    /// unit happened to start the server in. Nowhere to resolve to is a service
    /// unit that said nothing about either variable, and it refuses startup
    /// rather than picking somewhere: a cache in a directory nobody chose is
    /// one nobody will find to clear.
    ///
    /// The directory is **made** where it is not there, which is the one place
    /// Verkstead makes a directory outside its own Data Directory. Sandbox
    /// Configuration refuses a bind that is missing rather than creating one —
    /// a configured bind that is not there is a typo, and guessing at it would
    /// hand a session an empty directory where the human meant a full one. This
    /// is the other case: the path is Verkstead's own choice on a fresh install,
    /// there is nothing in it for a typo to hide, and a feature that is on by
    /// default cannot ask the human to `mkdir` first. Creation that fails
    /// refuses startup, because a bind of nothing is every session failing to
    /// start.
    ///
    /// The sccache underneath is looked for and not insisted on. Without one,
    /// what is left is still worth having — the downloads are still shared —
    /// so this says so in the log and carries on: a machine without sccache
    /// installed is a slower machine, never a broken one.
    pub fn resolve(
        configured: Option<&Path>,
        data_dir: &Path,
        languages: &Languages,
    ) -> anyhow::Result<BuildCache> {
        let dir = match configured {
            Some(dir) => dir.to_owned(),
            None => crate::platform::cache_dir().ok_or_else(|| {
                anyhow::anyhow!(
                    "there is nowhere to put the shared Rust build cache: {}, so say \
                     where it goes with --build-cache-dir",
                    crate::platform::nothing_says_where_to_cache(crate::platform::Platform::HERE),
                )
            })?,
        };

        std::fs::create_dir_all(&dir).map_err(|error| {
            anyhow::anyhow!(
                "the shared Rust build cache at {} could not be made ({error}): a bind \
                 Verkstead cannot make is every session failing to start",
                dir.display()
            )
        })?;

        let through_one = compiles_through_an_sccache(Platform::HERE);

        // Not looked for at all where a session does not compile through one,
        // rather than found and then ignored: the honest answer is that this
        // server has none — see [`compiles_through_an_sccache`].

        let sccache = through_one.then(|| on_the_path(SCCACHE)).flatten();

        match (&sccache, through_one) {
            (Some(_), _) => {}
            (None, true) => tracing::info!(
                cache = %dir.display(),
                "no sccache on the server's PATH, so compile caching is off: crate \
                 downloads are still shared between sessions, and dependencies are \
                 compiled once per session. Install sccache where the server can see \
                 it to cache the compiling too",
            ),
            (None, false) => tracing::info!(
                cache = %dir.display(),
                "compile caching is off on this platform, so nothing installed here is \
                 looked for. Crate downloads are still shared between sessions",
            ),
        }

        // Made rather than waited for, because the compile server binds it and
        // a bind of nothing will not start: on a fresh install nobody has
        // grilled anything yet, so there are no Worktrees and no directory to
        // hold them. It is inside the Data Directory, which is Verkstead's own
        // to fill.
        let worktrees = crate::worktrees::directory(data_dir);

        std::fs::create_dir_all(&worktrees).map_err(|error| {
            anyhow::anyhow!(
                "the worktrees directory at {} could not be made ({error}): it is what \
                 the shared compile server is given, and a bind of nothing will not start",
                worktrees.display()
            )
        })?;

        // And the directory beside it, **only where a loaded descriptor names
        // it** — see [`crate::languages`], and the `{stores}` placeholder in
        // the descriptors. Node's pnpm, deno and bun stores and Python's uv one
        // are what name it among the languages Verkstead ships; an installation
        // with every one of those switched off makes nothing here and is opened
        // onto nothing.
        //
        // Asked of every descriptor rather than of the enabled ones, because
        // this is startup and the switch is a session's: a language turned off
        // this morning is one turned on again this afternoon without the server
        // being restarted. `languages` is therefore the configured set rather
        // than the built-in one — an installer whose own descriptor hardlinks
        // out of a store wants the directory made.
        //
        // **Said here to refuse startup over, and not to be the only place it
        // is made.** A descriptor is read afresh at every spawn, so one
        // hand-edited in after this ran names a directory this never saw — see
        // [`BuildCache::opening`], which is this again at every spawn. What this
        // adds is the refusal: a path that cannot be made at all is better said
        // once at startup than by every session that tries.
        if languages.names_stores() {
            let stores = languages::stores(data_dir);

            std::fs::create_dir_all(&stores).map_err(|error| {
                anyhow::anyhow!(
                    "the language store directory at {} could not be made ({error}): a \
                     bind Verkstead cannot make is every session failing to start",
                    stores.display()
                )
            })?;
        }

        Ok(BuildCache {
            dir: Some(dir),
            sccache,
            data_dir: Some(data_dir.to_owned()),
            compiling: Arc::default(),
            using: Arc::default(),
            moving: Arc::default(),
            idle: Arc::default(),
        })
    }

    /// One at `dir`, with `sccache` where the machine has one, compiling in a
    /// sandbox holding the Worktrees under `data_dir` — which is what a test
    /// builds when the cache is the thing under test.
    ///
    /// The platform's own answer is applied here as it is in
    /// [`BuildCache::resolve`], so a test that hands one in on a machine that
    /// cannot compile through it gets the cache that machine really has. There
    /// is one answer to *does a session compile through an sccache* rather than
    /// one per constructor.
    pub fn at(dir: PathBuf, sccache: Option<PathBuf>, data_dir: PathBuf) -> BuildCache {
        BuildCache {
            dir: Some(dir),
            sccache: sccache.filter(|_| compiles_through_an_sccache(Platform::HERE)),
            data_dir: Some(data_dir),
            compiling: Arc::default(),
            using: Arc::default(),
            moving: Arc::default(),
            idle: Arc::default(),
        }
    }

    /// And no cache at all: no bind, no variables, every session cold.
    ///
    /// Never what the served router carries. It is for the routers a test
    /// stands up that are about something else entirely, the way
    /// [`crate::sandbox::SandboxConfig::default`] is an empty configuration.
    pub fn none() -> BuildCache {
        BuildCache::default()
    }

    /// Where it is, or `None` for a server that has none.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Whether compiling is cached as well as downloading — which is whether an
    /// sccache was found.
    ///
    /// What the workbench warns about when a repository is a Cargo workspace
    /// and this is false: the session will build, and it will build every
    /// dependency itself.
    ///
    /// **The same question on all three platforms.** It was false on Windows
    /// whatever was installed for as long as no session there could reach a
    /// compile server; now what it turns on is the machine — see
    /// [`compiles_through_an_sccache`], which is where a platform that could
    /// not would still be said.
    pub fn caches_compiles(&self) -> bool {
        self.dir.is_some() && self.sccache.is_some()
    }

    /// Make whatever directory the descriptors this installation has **now**
    /// name, which is what [`BuildCache::resolve`] did at startup off the
    /// descriptors it read then.
    ///
    /// Said again here because a descriptor is read afresh at every spawn — see
    /// [`BuildCache::shared`], and [`crate::languages::configured`]. An
    /// installer who wrote one into `config.yaml` an hour ago names a directory
    /// startup never heard of, and a bind of a path that is not there is a
    /// session that will not start: *settings are read at every session spawn*
    /// has to hold for the placeholder that was put in for installers to point
    /// at, or it holds for the variables and not for the store they name.
    ///
    /// The Build Cache itself is not here. That one is [`BuildCache::resolve`]'s
    /// and is the one directory whose absence refuses startup outright, there
    /// being no session worth starting without it.
    ///
    /// Made rather than refused, and the ordinary case is a directory that is
    /// already there. A failure is logged and the session goes on to fail its
    /// own bind naming the path, which is what a rendering does about every
    /// other directory of Verkstead's own it could not make.
    pub fn opening(&self, config: &Config) {
        let Some(data_dir) = &self.data_dir else {
            return;
        };

        if !languages::configured(config).names_stores() {
            return;
        }

        let stores = languages::stores(data_dir);

        if let Err(error) = std::fs::create_dir_all(&stores) {
            tracing::error!(
                error = ?error,
                directory = %stores.display(),
                "the language store directory could not be made, so a session opened onto \
                 it will not start",
            );
        }
    }

    /// Make sure the one sccache server this machine compiles through is
    /// running, which is what a session about to compile needs before it
    /// starts.
    ///
    /// **Verkstead runs it rather than the sessions.** An sccache server is
    /// what executes `rustc`, and every sandbox shares the host's network, so
    /// clients left to start their own all reach for one port and whichever
    /// session lost the race has its compiles run inside the winner's sandbox —
    /// where its Worktree is not bound, and where the build therefore fails
    /// rather than merely missing the cache.
    ///
    /// **In a sandbox of its own**, holding the Worktrees directory, this cache
    /// and the system. That is the whole of what compiling needs: sources are
    /// under `worktrees/`, dependency sources are under `CARGO_HOME` inside the
    /// cache, and toolchains are under `/nix`. It is not a session's own
    /// sandbox — a compile server serves every session, so it cannot be inside
    /// any one of them — but neither is it the host: `rustc` runs proc macros
    /// while it compiles, so a server on the host would be every Rust
    /// dependency running as whoever Verkstead runs as, with the database and
    /// the settings files in reach. Those sit in the Data Directory's root,
    /// outside the one bind this gets.
    ///
    /// **Started here rather than at startup, and on the switch rather than on
    /// detection.** It comes up wherever a language naming the
    /// [`crate::languages::SCCACHE`] capability is enabled and there is an
    /// sccache to run, whatever the Repo holds — see
    /// [`crate::languages::Languages::wanting`]. A Repo whose manifest is not at
    /// its root is handed the wrapper variable all the same, and with no server
    /// of Verkstead's up the client inside starts one in its own Sandbox, on the
    /// loopback every Sandbox shares: the next such session's compiles then run
    /// inside the first one's, where its Worktree is not bound, and the build
    /// fails outright. That is the hazard this exists to remove, reached by the
    /// ordinary case of a manifest one directory down. What it costs instead is
    /// one idle server on a machine that compiles nothing, and the switch and
    /// the size are still the human's, read at this moment like everything else
    /// a session is built from.
    ///
    /// **And on Windows it is started as the session account**, which is what a
    /// boundary is on that platform: `session_account` is the local account of
    /// Verkstead's own that every session there runs as, and a compile server
    /// started as anybody else would be every Rust dependency's proc macro
    /// running as the human. The two Unixes pass `None` and read it nowhere —
    /// what makes their boundary is a wrapper in the vector.
    ///
    /// **And told every Worktree there is**, as `SCCACHE_BASEDIRS` — see
    /// [`BASEDIRS`] — which is what lets a second Conversation's build of the
    /// same project hit what the first one compiled. sccache reads that once, at
    /// its start, so a Worktree made since is one more reason to start it again;
    /// but only while nothing else is running — see [`deciding`].
    ///
    /// **What comes back is this caller's hold** on the server — see
    /// [`Compiles`]. It is counted here, under the same lock the decision is
    /// made under, so two spawns at once cannot both find the machine quiet.
    /// Kept for as long as what the caller starts is running, and a caller that
    /// drops it at once is one that restarts under nobody.
    ///
    /// Nothing waits on it and nothing fails if it will not start: a session
    /// whose compile server is missing falls back to starting one of its own,
    /// which is what every session did before this existed.
    pub fn compiling(&self, config: &Config, session_account: Option<&Logon>) -> Compiles {
        let mut running = self.held();

        // Everybody already holding one, read before this caller is counted
        // among them: what a restart would be under. Counted under the sweep's
        // lock as well, so a launch arriving while a unit is moved out of a
        // store waits for it to be gone, and the sweep moves nothing after it —
        // see [`BuildCache::moving`].
        let others = {
            let _moving = self.moving.lock().unwrap_or_else(|held| held.into_inner());

            self.using.fetch_add(1, Ordering::AcqRel)
        };

        let compiles = Compiles {
            using: self.using.clone(),
            idle: self.idle.clone(),
        };

        let (Some(dir), Some(sccache), Some(data_dir)) = (&self.dir, &self.sccache, &self.data_dir)
        else {
            return compiles;
        };

        // Wanted by somebody, which is a language that is on and names the
        // capability rather than a Repo that holds a manifest — and the size
        // it asks its store to be, which is what the server is started with.
        let languages = languages::configured(config);

        let Some(size) = languages.wanting(languages::SCCACHE) else {
            return compiles;
        };

        // Every Worktree on the machine as of now, which is what a server
        // started here is told.
        let worktrees = worktrees(data_dir);

        let up = running.as_mut().map(|one| Up {
            // `try_wait` rather than a signal: a server that died is one to
            // start again, and asking is also what reaps it.
            stopped: one.server.stopped(),
            size: one.size.clone(),
            worktrees: one.worktrees.clone(),
        });

        if deciding(up.as_ref(), size, &worktrees, others > 0) == Deciding::Leave {
            return compiles;
        }

        // Dropped, which stops it where it is still up — see [`Compiling`].
        *running = None;

        // Timed because a session waits on it and says nothing while it does:
        // the Compile Server is started before the first session that compiles
        // Rust, so every second here is a second of a start that looks stuck —
        // see [`crate::sandbox::granting::writing`], which is where the seconds
        // have been.
        let began = std::time::Instant::now();

        let started = compile_server(dir, sccache, data_dir, size, &worktrees, session_account)
            .and_then(|rendering| left_running(&rendering));

        let took = began.elapsed();

        match started {
            Ok(server) => {
                // A keeper beside it, where the sandbox it was started in has
                // nothing to say about outliving anybody — see
                // [`crate::sandbox::outliving`], and [`compile_server`] for the
                // process group of its own this is the other half of. Nothing
                // at all on Linux, where `--die-with-parent` is the whole of
                // it, and nothing on Windows either, where what says it is the
                // Job the [`Compiling`] below is holding.
                outliving::keep(
                    Platform::HERE,
                    outliving::InAJob::id(&server),
                    std::process::id(),
                );

                tracing::info!(
                    cache = %dir.display(),
                    size,
                    worktrees = worktrees.len(),
                    ?took,
                    "the shared compile server is up: every session's rustc goes through \
                     this one, in a sandbox holding the worktrees and the cache",
                );

                *running = Some(Compiling {
                    _held: outliving::held(Platform::HERE, &server),
                    server,
                    size: size.to_owned(),
                    worktrees,
                });
            }
            Err(error) => {
                // Said and carried on. What a session does without one is start
                // a server inside its own sandbox, which builds perfectly well
                // — it is only *concurrent* Rust sessions that this is holding
                // together.
                tracing::warn!(
                    %error,
                    "the shared compile server would not start, so sessions will each \
                     start one of their own and two building Rust at once may fail",
                );
            }
        }

        compiles
    }

    /// How many sessions and terminals hold the Compile Server right now — see
    /// [`Compiles`] — which is what a restart for a new Worktree waits on, and
    /// what the sweep waits to see come down to nought.
    ///
    /// The decision counts under its lock instead, and the sweep under its own
    /// — see [`BuildCache::moving`]; out here so a test of whoever carries a
    /// hold can see it is still held.
    pub fn holding(&self) -> usize {
        self.using.load(Ordering::Acquire)
    }

    /// Run `aside` — the sweep moving one unit out of a store — where nothing
    /// is running, and `None` without running it where something is.
    ///
    /// **Under the lock a launch is counted under**, so the two cannot cross: a
    /// launch arriving while `aside` runs waits for it to finish, and is then
    /// counted, and the next unit finds it and is left. Which is what makes a
    /// unit never half-moved for anything that runs, and what stops a sweep
    /// between units the moment anything starts. See [`crate::eviction`].
    pub fn moving<T>(&self, aside: impl FnOnce() -> T) -> Option<T> {
        let _moving = self.moving.lock().unwrap_or_else(|held| held.into_inner());

        (self.using.load(Ordering::Acquire) == 0).then(aside)
    }

    /// Run `aside` — a Clear moving everything out of a language's stores —
    /// where nothing is running, and `None` without running it where something
    /// is: [`BuildCache::moving`] for a whole Clear at once, so a launch waits
    /// for every store of it to be empty rather than finding one half emptied.
    ///
    /// **And the Compile Server stopped first where `compiler` says** — a
    /// language whose stores hold sccache's — so its index does not go on
    /// describing files that are gone. Nothing is compiling through it, nothing
    /// running, and the next launch that wants it starts it again. Locked in
    /// the order [`BuildCache::compiling`] locks, the server and then the
    /// sweep's lock, so the two never wait on each other.
    pub fn clearing<T>(&self, compiler: bool, aside: impl FnOnce() -> T) -> Option<T> {
        let mut running = self.held();
        let _moving = self.moving.lock().unwrap_or_else(|held| held.into_inner());

        if self.using.load(Ordering::Acquire) != 0 {
            return None;
        }

        if compiler {
            // Dropped, which ends it and waits for it to go — see [`Compiling`].
            *running = None;
        }

        Some(aside())
    }

    /// Wait until nothing is running: at once where nothing is, and otherwise
    /// at the moment the last session or terminal lets go of its hold.
    ///
    /// A moment rather than a promise. Something may start straight after,
    /// which [`BuildCache::moving`] is what answers.
    pub async fn idle(&self) {
        loop {
            let idle = self.idle.notified();
            tokio::pin!(idle);

            // Listening before looking, so a hold let go of between the two is
            // still heard.
            idle.as_mut().enable();

            if self.holding() == 0 {
                return;
            }

            idle.await;
        }
    }

    /// The compile server, locked.
    fn held(&self) -> std::sync::MutexGuard<'_, Option<Compiling>> {
        self.compiling
            .lock()
            .unwrap_or_else(|held| held.into_inner())
    }

    /// What the placeholders a language's store is named by stand for on this
    /// server, or `None` where it has no cache — see
    /// [`languages::Descriptor::stores`]. No sccache in it: a store is a
    /// directory, and the binary is nothing a store is named by.
    pub fn machine(&self) -> Option<languages::Machine> {
        Some(languages::Machine::of(
            self.dir.as_deref()?,
            self.data_dir.as_deref()?,
            None,
        ))
    }

    /// What one sandbox is given of every language that is switched on, or
    /// `None` where there is nothing to give: no cache on this server, or every
    /// language off.
    ///
    /// The variables are the descriptors' — see [`crate::languages`] — and what
    /// is added here is the machine behind their placeholders: where the cache
    /// is, where the Worktrees are, and the sccache this server found, at the
    /// path a session on `platform` reaches it by. `ours` is the directory of
    /// Verkstead's own that a session's binary is in, which is where that
    /// sccache is joined in on the platforms that join it in at all — see
    /// [`sandbox::sccache_inside`].
    ///
    /// `config` is read at every session spawn rather than held from startup,
    /// so a switch flipped in the workbench applies to the next session — and
    /// so does a descriptor an installer wrote into `config.yaml` this morning.
    /// Which is why [`BuildCache::opening`] is said before this: what this hands
    /// out a bind of has to be there for the bind to be made.
    ///
    /// **Nothing here touches a disk.** It is a description of a sandbox, and
    /// the two things that make what it describes are that call and
    /// [`BuildCache::resolve`].
    pub fn shared(&self, config: &Config, platform: Platform, ours: &Path) -> Option<Shared> {
        let (dir, data_dir) = (self.dir.as_deref()?, self.data_dir.as_deref()?);

        let machine = languages::Machine::of(
            dir,
            data_dir,
            self.sccache
                .as_deref()
                .map(|sccache| sandbox::sccache_inside(platform, ours, sccache)),
        );

        let given = languages::configured(config).given(&machine);

        if given.is_empty() {
            return None;
        }

        Some(Shared {
            // Only where something asked for it: the file is bound in beside a
            // session's `verkstead` so that a `RUSTC_WRAPPER` can name it, and
            // with no language naming the capability there is nothing to name.
            sccache: self.sccache.clone().filter(|_| given.sccache()),
            given,
        })
    }
}

/// What one sandbox is given of the languages it is set up for: the variables,
/// the directories they name, and an sccache to bind beside the `verkstead`
/// binary where something named the capability.
///
/// Decided as the sandbox is built rather than held from startup, because half
/// of it is the human's switch and their size — see [`BuildCache::shared`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shared {
    given: languages::Given,
    sccache: Option<PathBuf>,
}

impl Shared {
    /// Every variable a session is set, in the order the descriptors name them.
    pub fn env(&self) -> &[(String, String)] {
        self.given.env()
    }

    /// The directories bound writable into the sandbox, each at the same path
    /// inside: the ones a loaded descriptor's variables point into, and nothing
    /// else.
    ///
    /// Whole rather than a bind per store underneath: cargo makes what it needs
    /// under `CARGO_HOME` and sccache makes its own, and a bind per subdirectory
    /// would be several holes where one says the same thing.
    pub fn dirs(&self) -> &[PathBuf] {
        self.given.dirs()
    }

    /// The sccache binary on the host, or `None` where the server found none or
    /// no language asked for one — which is the whole of the difference between
    /// a cache that shares downloads and one that shares compiled objects too.
    pub fn sccache(&self) -> Option<&Path> {
        self.sccache.as_deref()
    }
}

/// Whether a Repo at `path` is one a session would compile through an sccache
/// in: a switched-on language naming [`languages::SCCACHE`] detects it — Rust
/// by a manifest at the root, C/C++ by a CMake or Meson build file where a
/// checkout ordinarily keeps one.
///
/// **The setup card's warning and nothing else**, now that the Compile Server
/// starts on the switch rather than on what a checkout holds — see
/// [`BuildCache::compiling`], and [`crate::languages::Descriptor::detected`],
/// which is the question itself.
///
/// Asked of the capability rather than of a language's name, so a descriptor
/// that names the Compile Server is one this warns for without anything here
/// knowing which language it is — and asked of the switch in the same breath,
/// because a language that is off compiles nothing to warn about.
pub fn repo_builds_through_sccache(loaded: &Languages, repo: &Path) -> bool {
    loaded.iter().any(|(_, descriptor)| {
        descriptor.enabled() && descriptor.names(languages::SCCACHE) && descriptor.detected(repo)
    })
}

/// The variable the Compile Server is told every Worktree in: the directories
/// sccache strips off the front of every path before it hashes a compile.
///
/// **Which is what a C or C++ compile needs to hit from a second
/// Conversation.** sccache hashes such a compile's absolute paths — the source,
/// every `-I`, and the line markers the preprocessor writes — and every
/// Conversation's Worktree is a directory of its own, so the same project built
/// in two of them was two sets of misses. Rust's did not miss this way because
/// what it shares is its dependencies, compiled out of the one `CARGO_HOME` at
/// the same path from every Worktree.
///
/// **Read by the server, once, as it starts**: a client's own is ignored, and
/// a Worktree made since is one the server does not know. Exact directories
/// rather than a parent of them, because the Worktree's own name would still
/// be left in the path. Honoured since sccache 0.14; an older one ignores it,
/// and a C/C++ build in a second Conversation misses as it always did.
const BASEDIRS: &str = "SCCACHE_BASEDIRS";

/// Every Worktree under `data_dir`, in a stable order, which is what the
/// Compile Server is told as [`BASEDIRS`].
///
/// The directories the Worktrees directory holds, one per checkout — see
/// [`crate::worktrees::worktree_path`] — whether or not a Conversation still
/// claims one: one that is gone is only missing from the next list.
fn worktrees(data_dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(crate::worktrees::directory(data_dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        // sccache refuses to start at all on a relative one, and a directory
        // that cannot be told apart from two when the list is split is not
        // one to hand it either — see [`basedirs`].
        .filter(|path| path.is_absolute())
        .collect();

    found.sort();
    found
}

/// Those Worktrees as the one value [`BASEDIRS`] is, separated the way sccache
/// splits it on `platform`: a `;` on Windows and a `:` on the two Unixes, which
/// is how each writes a `PATH`.
///
/// A Worktree whose own path holds the separator is left out rather than
/// handed over in two halves — which on the Unixes is a name nothing Verkstead
/// makes, and on Windows is a character no path can hold.
fn basedirs(platform: Platform, worktrees: &[PathBuf]) -> OsString {
    let separator = match platform {
        Platform::Windows => ";",
        Platform::Linux | Platform::MacOs => ":",
    };

    let mut joined = OsString::new();

    for worktree in worktrees {
        if worktree.to_string_lossy().contains(separator) {
            continue;
        }

        if !joined.is_empty() {
            joined.push(separator);
        }

        joined.push(worktree);
    }

    joined
}

/// The Compile Server as it is, as far as whether to start it again goes.
#[derive(Debug, Clone)]
struct Up {
    /// Whether it has exited, which is a server to start again whatever else.
    stopped: bool,
    size: String,
    worktrees: Vec<PathBuf>,
}

/// What a spawn does about the Compile Server — see [`deciding`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Deciding {
    /// Leave it running as it is.
    Leave,

    /// Start one, ending the one there is first where there is one.
    Start,
}

/// Whether a spawn starts the Compile Server (again), given the one `up` there
/// is, the `size` and `worktrees` it would be started with now, and whether
/// any other session or terminal is running — which is the whole of the
/// decision, and nothing about timing.
///
/// - **None running, or one that has exited**, is one to start.
/// - **A size the human changed** is one to start again at once, as it always
///   was: that setting is theirs, and it saves to do something.
/// - **A Worktree it was not told about** is one to start again **only while
///   nothing else is running**. A restart under a session mid-compile can leave
///   that session's client starting a server of its own inside its Sandbox,
///   which is the hazard the Compile Server exists to remove — so on a busy
///   machine the new Conversation's compiles miss until the next quiet spawn. A
///   miss is a slow build, never a failed one.
/// - **A Worktree that has gone** is nothing to start again over: it is left out
///   of the list the next time there is a reason.
fn deciding(up: Option<&Up>, size: &str, worktrees: &[PathBuf], others: bool) -> Deciding {
    let Some(up) = up else {
        return Deciding::Start;
    };

    if up.stopped || up.size != size {
        return Deciding::Start;
    }

    let told = worktrees
        .iter()
        .all(|worktree| up.worktrees.contains(worktree));

    if told || others {
        Deciding::Leave
    } else {
        Deciding::Start
    }
}

/// The compile server as a command: one sccache, in the foreground, in a
/// sandbox that holds the Worktrees, the cache and the system.
///
/// **In the foreground on purpose.** `sccache --start-server` daemonises and
/// returns, which would leave Verkstead with nothing to hold — no way to know
/// whether it is still up, and no pid for either platform's answer to outliving
/// the server to be about. `SCCACHE_START_SERVER` with `SCCACHE_NO_DAEMON` is the server
/// *as* the process, so it is a child like any other: it dies when Verkstead
/// does, and [`BuildCache::compiling`] can ask whether it is alive.
///
/// `SCCACHE_IDLE_TIMEOUT` is nothing, because the default is ten minutes and
/// this one is meant to be there whenever a session wants it — an unattended
/// Conversation may go a long time between builds.
///
/// Not a [`crate::sandbox::Sandbox`], deliberately. That type is a
/// Conversation's — a Worktree, a Profile, a handoff directory, the
/// credentials a session commits with — and none of it applies to a process
/// that serves every Conversation and belongs to none. **It is a
/// [`crate::sandbox::Surface`] all the same**, and rendered by the renderer a
/// session's is: what a sandbox holds is one description on every platform, so
/// this is bubblewrap's flags on Linux and a deny-by-default policy on a Mac
/// without a word here saying which — see [`crate::sandbox::rendered`].
///
/// **And Windows is among them, which is the third rendering and is not a
/// wrapper at all**: what a description comes to there is an access-control
/// entry on each real path it names, written for the local account of
/// Verkstead's own that the process is then started as — see
/// [`crate::sandbox::granting`]. So this writes a boundary as well as
/// describing one, the way [`crate::sandbox::Sandbox::command`] does and for
/// the same reason: the entries have to be on the machine before the process
/// that runs behind them is started.
///
/// **The boundary is the Compile Server's own rather than any Conversation's.**
/// It is held for as long as the server runs and it is written under a record
/// of its own — see `sandbox::entries::Entries::of_the_compile_server` —
/// because the thing it belongs to is this process rather than a piece of work:
/// a compile server serves every Conversation and outlives each of them.
/// Most of what it names is granted by every session's own description anyway
/// — the cache, the sccache, the toolchain on the `PATH` — and an entry already
/// there is left alone, so what this really adds is its own profile and the
/// Worktrees directory whole.
///
/// What it gave up to be a [`crate::sandbox::Surface`] is the hostname it used
/// to be given inside. A name for the machine is something one of the
/// mechanisms can say and the others cannot, so it is no part of a description
/// any of them answers — and what it was worth was telling this sandbox apart
/// from a session's in a process listing.
fn compile_server(
    dir: &Path,
    sccache: &Path,
    data_dir: &Path,
    size: &str,
    checkouts: &[PathBuf],
    session_account: Option<&Logon>,
) -> std::io::Result<Rendering> {
    let worktrees = crate::worktrees::directory(data_dir);
    let home = compiling_home(data_dir);

    // The directory of Verkstead's own inside, which is what leads the `PATH`
    // here as it leads a session's — and where the sccache below is found on
    // the platforms that join one in. See [`crate::sandbox::sccache_inside`],
    // which is the one place that difference is written.
    let ours = sandbox::own_bin(Platform::HERE, data_dir);
    let inside = sandbox::sccache_inside(Platform::HERE, &ours, sccache);

    // Started in its own HOME, which is a directory of Verkstead's own holding
    // nothing: a compile server has no checkout of its own to stand in, and
    // every path it is handed is absolute.
    // What this searches for a program in, said once: the same value the
    // environment below is set to, and the same one the grants beneath it are
    // read out of — see [`crate::sandbox::path`].
    let searches = sandbox::path(Platform::HERE, &ours);

    // And no figure on the `/tmp` in it, unlike a session's: the Compile Server
    // runs under no Memory Ceiling — it serves every Conversation and belongs
    // to none, so there is no session's figure for its filesystem to be the
    // size of, and `OOMPolicy=continue` on the unit is what makes a kill here
    // one that nothing else goes down with (ADR-0032).
    let mut surface = sandbox::on_the_machine(Platform::HERE, home.clone(), None);

    surface.made(Access::Empty(home.clone()));

    // And the rest of the profile on the platform that has one, after the HOME
    // that would otherwise empty them: a Windows program keeps its settings
    // under `%APPDATA%` rather than in a dotfile, and asks the shell where that
    // is — which refuses to answer at all for a directory that is not really
    // there. Which is a thing an sccache does at its first instruction, and the
    // second half of why compile caching was ever off on that platform: the
    // probe's client failed before it reached the network, unable to find a
    // configuration directory in a profile it was refused (ADR-0014). See
    // [`crate::sandbox::windows_profile`], and the names beside it below.
    if Platform::HERE == Platform::Windows {
        for made in sandbox::windows_profile(&home) {
            surface.made(made);
        }
    }

    // And everything that `PATH` names which this has to be granted as well as
    // told about — see [`crate::sandbox::reaching`], which is the same rule a
    // session's own description goes through. That list leads with the `PATH`
    // the server was started with, so without this a compile server would be
    // told to look in directories of the human's own that are not inside it.
    //
    // After the empty HOME for that description's reason: on a machine whose
    // Data Directory is under the server's home, a bind said before it is one
    // the directory made over it takes away again.
    if let Some(servers_home) = sandbox::servers_home() {
        sandbox::reaching(Platform::HERE, &searches, servers_home, &mut surface);
    }

    // And where the toolchain it is about to run is, on a machine whose Rust is
    // rustup's — see [`crate::sandbox::toolchains`]. **This is the process that
    // really needs it**: an sccache client hands the server a command line, and
    // what is on the front of that line is the human's `rustc`, which is a shim
    // that has to find its own install. Granted a line above as part of what
    // the `PATH` implies, and said here because a compile server has a profile
    // of its own exactly as a session does.
    let toolchains = sandbox::servers_home()
        .and_then(|servers_home| sandbox::toolchains(Platform::HERE, &searches, servers_home));

    surface
        // Every Conversation's checkout, writable: a compile writes its output
        // into the Worktree's own `target/`. One entry rather than one per
        // Conversation, because a Worktree made after this started would
        // otherwise be one this cannot see.
        .own(&worktrees, Reach::ReadWrite)
        // Both of these stand for the installation rather than for this
        // process — see [`sandbox::Surface::standing`]. The Worktrees directory
        // and the cache are Verkstead's own, granted to Verkstead's own
        // account, and a compile server that came and went taking them apart
        // and putting them back is minutes of propagation for a grant that
        // never differs.
        .standing(&worktrees)
        .standing(dir)
        // And the cache, which holds both what it reads — the dependency
        // sources under `CARGO_HOME` — and what it writes.
        .own(dir, Reach::ReadWrite)
        .elsewhere(sccache, &inside, Reach::ReadOnly);

    surface
        .set("HOME", &home)
        // The same `PATH` a session gets, off the same directory: the sccache
        // this runs is beside where a session's `verkstead` goes, and what is
        // in front of the machine's own paths is that directory either way —
        // see [`crate::sandbox::path`]. The value the grants above were read
        // out of, so what this is told to search is what it can open.
        .set("PATH", &searches)
        .set("SCCACHE_DIR", dir.join(SCCACHE_DIR))
        .set("SCCACHE_CACHE_SIZE", size)
        .set("SCCACHE_START_SERVER", "1")
        .set("SCCACHE_NO_DAEMON", "1")
        .set("SCCACHE_IDLE_TIMEOUT", "0")
        .running(&[&inside]);

    if let Some(rustup) = &toolchains {
        surface.set(sandbox::RUSTUP_HOME, rustup);
    }

    // And every Worktree there is, so that a C or C++ compile hashes the same in
    // any of them — see [`BASEDIRS`]. Left out rather than set empty on a
    // machine with none yet.
    let told = basedirs(Platform::HERE, checkouts);

    if !told.is_empty() {
        surface.set(BASEDIRS, told);
    }

    // And the names nothing on Windows runs without, which the two Unixes have
    // no equivalent of: `USERPROFILE` and the two halves of the profile made
    // above, and somewhere to write what it throws away. The whole point of
    // saying them is that they point at the profile this description just made
    // rather than at whatever the account the logon loaded happens to have
    // under `C:\Users` — see [`crate::sandbox::windows_names`].
    if Platform::HERE == Platform::Windows {
        for (name, value) in sandbox::windows_names(&home) {
            surface.set(name, value);
        }
    }

    // And nothing to close after it, which is the one caller of a rendering
    // that has none: what a closing sees to is a file a session replaced rather
    // than wrote in place — see [`crate::sandbox::Closing`] — and the one file
    // this joins in is the sccache it is running, read-only. A compile server
    // outlives every session anyway, so there is no ending here to hang one on.
    //
    // Timed where a boundary follows it, for the reason a session's rendering
    // is — see [`crate::sandbox::Sandbox::command`].
    #[cfg(windows)]
    let rendering_began = std::time::Instant::now();

    #[allow(unused_mut)]
    let (mut rendering, _) = sandbox::rendered(Platform::HERE, &surface);

    // And on the platform whose rendering is a description and nothing else,
    // the boundary itself: the entries that make it true and the identity they
    // are written for — see [`crate::sandbox::Sandbox::command`], which does
    // the same three things in the same order for a session.
    //
    // **Which is where this can refuse.** On the two platforms with a wrapper
    // there is nothing here to refuse; on the third, an account this machine
    // has not got is a compile server that cannot be started at all, and it is
    // carried the way every other failure to start one is — said in the log,
    // with each session starting a server of its own.
    #[cfg(windows)]
    {
        sandbox::granting::writing::stretch(
            "profile emptied and junctions made for its entries to go on",
            rendering_began,
        );

        let entries = sandbox::granting::entries(&surface, sandbox::servers_home());

        // Read before a word of it is written, for the reason a session's is:
        // a refusal cuts the inheritance on the path it refuses, so this is the
        // last moment at which the answer is the machine's own. The Compile
        // Server refuses nothing — it has no agent account to cover — so what
        // this comes back with is empty, and it is asked all the same rather
        // than assumed.
        //
        // And timed, like each of the four below it: see
        // [`sandbox::granting::writing::stretch`], which is where a slow
        // boundary says which stretch of itself took the time.
        let began = std::time::Instant::now();
        let cut = sandbox::granting::writing::inheriting(&entries);
        sandbox::granting::writing::stretch("paths read for which of them were inheriting", began);

        let began = std::time::Instant::now();
        let account = the_session_account(session_account)?;
        sandbox::granting::writing::stretch("session account resolved on the machine", began);

        // Under a record of its own rather than a Conversation's: this boundary
        // belongs to the process rather than to a piece of work, and it is held
        // for as long as the server is up. The hold goes in the map that keeps
        // one boundary per name, so a compile server started again for a size
        // the human changed finds the entries it already has rather than
        // writing them afresh.
        let began = std::time::Instant::now();
        let held = sandbox::entries::Entries::of_the_compile_server(
            data_dir,
            account.name(),
            account.sid().text(),
        )?;
        sandbox::granting::writing::stretch("compile server's record of its entries opened", began);

        let standing = sandbox::granting::standing_of(&surface, sandbox::servers_home());

        let began = std::time::Instant::now();
        held.wrote(
            sandbox::granting::written_down(&entries, &standing),
            cut.clone(),
        )?;
        sandbox::granting::writing::stretch("entries written down before they were written", began);

        // And the machine's own half — see this call in `sandbox::command`,
        // which is the same two records written for the same reason.
        let began = std::time::Instant::now();
        sandbox::granting::remembering::standing_wrote(
            data_dir,
            account.name(),
            account.sid().text(),
            &sandbox::granting::standing_among(&entries, &standing),
        )?;
        sandbox::granting::writing::stretch(
            "machine's record of the standing entries written",
            began,
        );

        sandbox::granting::writing::write(&entries, account.sid().text(), &cut)?;

        rendering.as_account(sandbox::account::Logon::of(
            account.name(),
            account.password(),
        ));
    }

    // Read by the block above and by nothing else, which the two platforms it
    // is not compiled on have to be told.
    let _ = session_account;

    Ok(rendering)
}

/// The account this machine really has, out of the name and password a caller
/// worked out — or a refusal saying which half of it is not there.
///
/// [`crate::sandbox::Sandbox::session_account`]'s question, asked for the
/// process that is nobody's session: the name and the password come off a Data
/// Directory and a settings file, and the SID every entry is written for is the
/// machine's own answer about that name.
#[cfg(windows)]
fn the_session_account(
    logon: Option<&Logon>,
) -> std::io::Result<sandbox::account::machine::Account> {
    let logon = logon.ok_or_else(|| {
        std::io::Error::other(
            "the shared compile server runs as this installation's own local account and \
             nothing said which account that is",
        )
    })?;

    sandbox::account::machine::Account::resolving(logon).map_err(|missing| {
        std::io::Error::other(format!(
            "the shared compile server runs as this installation's own local account and \
             there is not one: {missing}",
        ))
    })
}

/// `rendering` started, and left running for as long as this server is.
///
/// The one place the Compile Server crosses from a description into a process,
/// and it is two calls rather than one because the platforms start it two ways
/// — see [`Started`]. A rendering naming no account is the standard library's
/// own spawn, with the stdio and the process group a compile server wants said
/// here; one naming an account is `sandbox::starting::left_running`, which
/// says both for itself.
fn left_running(rendering: &Rendering) -> std::io::Result<Started> {
    #[cfg(windows)]
    if let Some(logon) = rendering.account() {
        return sandbox::starting::left_running(rendering, logon).map(Started::AsTheAccount);
    }

    let mut compiling = Command::try_from(rendering)?;

    // In a process group of its own where the platform needs one, which is what
    // a keeper ends when the server has gone — see
    // [`crate::sandbox::outliving`]. A session's sandbox has one already,
    // because it runs on a terminal; this runs on none, so it says so here.
    outliving::in_its_own_group(Platform::HERE, &mut compiling);

    // Nothing to read and nothing to say: what it prints in the ordinary case
    // is nothing at all. Its errors are left to the server's own, which is
    // where somebody would go looking for why compiling stopped being cached.
    compiling
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());

    compiling.spawn().map(Started::Ordinarily)
}

/// Where `program` is on the server's own `PATH`, or `None` where it is on none
/// of it.
///
/// The server's environment rather than the sandbox's fixed `PATH`: what is
/// bound into a sandbox has to be a file on the host, and the packaged unit
/// puts sccache on the service's path precisely so that this finds it.
///
/// **Read on the two platforms that compile through one.** Nothing calls this
/// on Windows any more — see [`compiles_through_an_sccache`] — and the arm it
/// resolves under is kept for the reason every platform arm here is: it is what
/// a name means on that machine, rather than a claim that anything asks.
///
/// The lookup itself is [`crate::sandbox::on_the_path`], which is where the
/// platform's own rules for reading a name are, and which the onboarding probes
/// ask the same question of against the `PATH` a *session* is given. What is
/// left here is which `PATH` this caller means, which is the whole of the
/// difference between the two.
fn on_the_path(program: &str) -> Option<PathBuf> {
    crate::sandbox::on_the_path(
        Platform::HERE,
        program,
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("PATHEXT").as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The directory of Verkstead's own a session's binary is in, which is
    /// where the sccache is joined in beside it.
    const OURS: &str = "/verkstead/bin";

    /// What a session is given, asked the way a sandbox asks it.
    fn shared(cache: &BuildCache, config: &Config) -> Option<Shared> {
        cache.shared(config, Platform::HERE, Path::new(OURS))
    }

    /// A `config.yaml` as somebody could have written it, read the way the
    /// server reads one.
    ///
    /// Through the file's own grammar rather than through a constructor,
    /// because what is under test here is what an installation *says*: the
    /// released version's `rust_build_cache` and the map that replaced it are
    /// two spellings of the same thing, and a test that built the struct
    /// directly could not tell them apart.
    fn configured(yaml: &str) -> Config {
        Config::read(yaml).expect("a config.yaml somebody could have written")
    }

    /// And nothing configured at all, which is every language on at its own
    /// default size.
    fn unconfigured() -> Config {
        Config::default()
    }

    /// A path under the Build Cache every test here is composed against, the
    /// way this platform composes one — which is what a descriptor's `{cache}/…`
    /// comes to, and what keeps these holding on the platform whose separator is
    /// not the grammar's.
    fn cached(rest: &str) -> String {
        rest.split('/')
            .fold(PathBuf::from("/var/cache/verkstead"), |path, segment| {
                path.join(segment)
            })
            .display()
            .to_string()
    }

    /// What a variable holds, or `None` where the session is not set it.
    fn variable<'a>(shared: &'a Shared, name: &str) -> Option<&'a str> {
        shared
            .env()
            .iter()
            .find_map(|(named, value)| (named == name).then_some(value.as_str()))
    }

    /// The switch is the human's and is read every time, so a cache that exists
    /// still hands out nothing while every language is off — and a language
    /// switched off takes its own variables out and leaves the rest.
    #[test]
    fn a_cache_that_is_switched_off_gives_a_sandbox_nothing() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            None,
            PathBuf::from("/var/lib/verkstead"),
        );

        let rust_off = shared(&cache, &configured("rust_build_cache:\n  enabled: false\n"))
            .expect("the language beside it is still on");

        assert_eq!(
            variable(&rust_off, "CARGO_HOME"),
            None,
            "nothing of the language that is off"
        );
        assert_eq!(
            variable(&rust_off, "GOMODCACHE"),
            Some(cached("go/mod").as_str()),
            "and the whole of the one that is on"
        );

        assert!(
            shared(
                &cache,
                &configured(
                    "rust_build_cache:\n  enabled: false\nlanguages:\n  go:\n    \
                     enabled: false\n  node:\n    enabled: false\n  python:\n    \
                     enabled: false\n  dotnet:\n    enabled: false\n  cpp:\n    \
                     enabled: false\n  jvm:\n    enabled: false\n"
                )
            )
            .is_none(),
            "and with every one of them off there is nothing to open the cache for",
        );
    }

    /// And a server with no cache at all hands out nothing whatever the
    /// settings say.
    #[test]
    fn a_server_without_one_gives_a_sandbox_nothing_either() {
        assert!(shared(&BuildCache::none(), &unconfigured()).is_none());
        assert!(!BuildCache::none().caches_compiles());
    }

    /// The two halves are under the one directory, so one bind reaches both —
    /// and what names them is Rust's descriptor rather than anything here.
    #[test]
    fn the_two_halves_are_named_inside_the_one_directory() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            Some(PathBuf::from("/nix/store/whatever/bin/sccache")),
            PathBuf::from("/var/lib/verkstead"),
        );
        let shared = shared(&cache, &unconfigured()).expect("nothing configured is the feature on");

        assert_eq!(
            shared.dirs(),
            [
                PathBuf::from("/var/cache/verkstead"),
                PathBuf::from("/var/lib/verkstead/stores"),
            ],
            "one bind of the cache, because both of Rust's halves are inside \
             it — and the directory beside the Worktrees, which pnpm's, deno's, \
             bun's and uv's stores are in"
        );
        assert_eq!(
            variable(&shared, "CARGO_HOME"),
            Some(cached("cargo").as_str()),
            "the registry every session downloads into"
        );
        assert_eq!(
            variable(&shared, "SCCACHE_DIR"),
            Some(cached("sccache").as_str()),
            "and the compiled objects beside it"
        );
        assert_eq!(
            variable(&shared, "SCCACHE_CACHE_SIZE"),
            Some(SIZE),
            "the default where nobody has said"
        );
        assert_eq!(
            variable(&shared, "RUSTC_WRAPPER").map(Path::new),
            Some(
                sandbox::sccache_inside(
                    Platform::HERE,
                    Path::new(OURS),
                    Path::new("/nix/store/whatever/bin/sccache"),
                )
                .as_path()
            ),
            "and where this platform's session reaches the one the server found",
        );
    }

    /// A cache with an sccache on it, which is what a session is composed
    /// against where the whole of the descriptors is the thing under test.
    fn compiling_cache() -> BuildCache {
        BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            Some(PathBuf::from("/nix/store/whatever/bin/sccache")),
            PathBuf::from("/var/lib/verkstead"),
        )
    }

    /// An override of one of Rust's variables changes that one and leaves the
    /// rest as the built-in says.
    ///
    /// Which is the whole reason the merge is key by key: an installer who
    /// moved the registry somewhere still gets every later fix to the three
    /// variables they did not write, rather than a copy of this release's
    /// descriptor frozen into their file.
    #[test]
    fn an_override_of_one_variable_leaves_the_rest_as_the_built_in_says() {
        let cache = compiling_cache();
        let config =
            configured("languages:\n  rust:\n    env:\n      CARGO_HOME: \"{cache}/crates\"\n");

        let shared = shared(&cache, &config).expect("a session is still given one");

        assert_eq!(
            variable(&shared, "CARGO_HOME"),
            Some(cached("crates").as_str()),
            "the one the file wrote",
        );
        assert_eq!(
            variable(&shared, "SCCACHE_DIR"),
            Some(cached("sccache").as_str()),
            "and the ones it did not, exactly as the built-in has them",
        );
        assert_eq!(variable(&shared, "SCCACHE_CACHE_SIZE"), Some(SIZE));
        assert!(variable(&shared, "RUSTC_WRAPPER").is_some());
    }

    /// And a `null` takes a variable **out** of the next session rather than
    /// setting it to nothing.
    #[test]
    fn a_null_takes_a_variable_out_of_the_next_session() {
        let cache = compiling_cache();
        let config = configured("languages:\n  rust:\n    env:\n      CARGO_HOME: null\n");

        let shared = shared(&cache, &config).expect("what is left is still worth having");

        assert_eq!(
            variable(&shared, "CARGO_HOME"),
            None,
            "taken out, rather than set to an empty string a cargo inside would \
             read as a directory called nothing",
        );
        assert_eq!(
            variable(&shared, "SCCACHE_DIR"),
            Some(cached("sccache").as_str()),
            "and nothing else went with it",
        );
    }

    /// A language with no built-in behind it is a descriptor of its own: on by
    /// default, and its variables in the next session.
    ///
    /// Which is the point of the whole arrangement — the people this is for
    /// build in languages Verkstead's maintainer does not, and adding one is a
    /// file rather than a build.
    #[test]
    fn a_language_verkstead_never_heard_of_is_in_the_next_session() {
        let cache = compiling_cache();
        let config = configured(
            "languages:\n  gleam:\n    label: Gleam\n    detect:\n      - gleam.toml\n    \
             env:\n      GLEAM_CACHE: \"{cache}/gleam\"\n      GLEAM_LIMIT: \"{size}\"\n",
        );

        let shared = shared(&cache, &config).expect("a session is given what it says");

        assert_eq!(
            variable(&shared, "GLEAM_CACHE"),
            Some(cached("gleam").as_str()),
            "the placeholders are filled for an installer's descriptor exactly \
             as they are for a built-in",
        );
        assert_eq!(
            variable(&shared, "GLEAM_LIMIT"),
            Some(languages::DEFAULT_SIZE),
            "and its store is its own default size until somebody says",
        );
        assert_eq!(
            variable(&shared, "CARGO_HOME"),
            Some(cached("cargo").as_str()),
            "beside Rust's, which is untouched by a language beside it",
        );
    }

    /// A directory a descriptor names is made where the bind is handed out, so
    /// an entry hand-edited in after the server came up is one the next session
    /// really starts with.
    ///
    /// The whole of what *settings are read at every session spawn* has to mean
    /// for the placeholder installers point at as well: a server that came up
    /// on descriptors naming none of it made nothing here, and a bind of a path
    /// that is not there is a session that will not start rather than a
    /// language that goes without.
    ///
    /// **Started on a Verkstead whose descriptors name none of it**, which is
    /// what Node's three `{stores}` stores and Python's one cost this test:
    /// taking those four variables out with a `null` each is the whole of the
    /// difference between the two halves below, and it is what an installer who
    /// wants none of that directory writes.
    #[test]
    fn a_directory_a_descriptor_names_is_made_where_the_bind_is_handed_out() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, data_dir) = (dir.path().join("cache"), dir.path().join("state"));

        let naming_none_of_it = languages::configured(&configured(
            "languages:\n  node:\n    env:\n      PNPM_CONFIG_STORE_DIR: null\n      \
             DENO_DIR: null\n      BUN_INSTALL_CACHE_DIR: null\n  python:\n    env:\n      \
             UV_CACHE_DIR: null\n",
        ));

        let resolved = BuildCache::resolve(Some(&cache), &data_dir, &naming_none_of_it)
            .expect("a cache the server came up on");

        let stores = languages::stores(&data_dir);
        assert!(
            !stores.exists(),
            "no descriptor it came up on named it, so startup made nothing"
        );

        // And then somebody puts it back, without restarting anything — which
        // is the built-ins as they stand.
        let config = unconfigured();

        let shared = shared(&resolved, &config).expect("the session is given it");

        assert!(
            shared.dirs().contains(&stores),
            "the next session is opened onto it, startup or no startup"
        );
        assert!(
            !stores.exists(),
            "and describing a sandbox makes nothing: that is what spawning does"
        );

        resolved.opening(&config);

        assert!(
            stores.is_dir(),
            "the directory the bind names is there for the bind to be made of"
        );
    }

    /// The released version's key is still the switch on Rust's variables, and
    /// the map is what wins where both are written.
    #[test]
    fn the_key_that_was_there_before_the_map_still_switches_rust() {
        let cache = compiling_cache();

        let off = shared(&cache, &configured("rust_build_cache:\n  enabled: false\n"))
            .expect("the language beside it is still on");

        assert_eq!(
            variable(&off, "CARGO_HOME"),
            None,
            "an install that turned it off before the map existed is still off",
        );

        let both = configured(
            "rust_build_cache:\n  enabled: false\n  size: 5G\nlanguages:\n  rust:\n    \
             enabled: true\n    size: 90G\n",
        );

        let shared = shared(&cache, &both).expect("the map turned it back on");

        assert_eq!(
            variable(&shared, "SCCACHE_CACHE_SIZE"),
            Some("90G"),
            "and the map's size is the one the store is given",
        );
    }

    /// An sccache the server never found is a cache that still shares the
    /// downloads — see [`BuildCache::resolve`].
    #[test]
    fn without_an_sccache_the_downloads_are_still_shared() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            None,
            PathBuf::from("/var/lib/verkstead"),
        );
        let shared = shared(&cache, &unconfigured()).unwrap();

        assert!(!cache.caches_compiles());
        assert_eq!(shared.sccache(), None);
        assert_eq!(
            variable(&shared, "CARGO_HOME"),
            Some(cached("cargo").as_str())
        );
        assert_eq!(
            variable(&shared, "RUSTC_WRAPPER"),
            None,
            "the capability's variables go with the capability"
        );
    }

    /// The directory is made rather than insisted on, which is what lets the
    /// feature be on with nothing configured on a fresh install.
    #[test]
    fn a_cache_directory_that_is_not_there_yet_is_made() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("never-made/verkstead");

        let resolved = BuildCache::resolve(Some(&cache), dir.path(), languages::built_in())
            .expect("it is made rather than refused");

        assert_eq!(resolved.dir(), Some(cache.as_path()));
        assert!(cache.is_dir());
        assert!(
            dir.path().join("worktrees").is_dir(),
            "and the worktrees directory with it, which the compile server binds"
        );
        assert!(
            languages::stores(dir.path()).is_dir(),
            "and the directory beside it, which pnpm's, deno's, bun's and uv's \
             stores are under: a descriptor built in names that placeholder, so \
             there is a bind for a session to be opened onto"
        );
    }

    /// And one that cannot be made refuses startup, because a bind of nothing
    /// is every session failing to start.
    #[test]
    fn a_cache_directory_that_cannot_be_made_refuses_to_resolve() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a-file");
        std::fs::write(&file, "not a directory\n").unwrap();

        assert!(
            BuildCache::resolve(Some(&file.join("cache")), dir.path(), languages::built_in())
                .is_err()
        );
    }

    /// The compile server is only ever the human's to have: switched off, there
    /// is nothing to serve and nothing is started.
    ///
    /// **Both languages naming it off**, because either one on is a session
    /// compiling through it: Rust off and C/C++ on is the server wanted, at
    /// Rust's size still — see `languages::tests`, where that is asked of the
    /// switch.
    #[test]
    fn a_cache_switched_off_starts_no_compile_server() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            Some(PathBuf::from("/nix/store/whatever/bin/sccache")),
            PathBuf::from("/var/lib/verkstead"),
        );

        cache.compiling(
            &configured(
                "rust_build_cache:\n  enabled: false\nlanguages:\n  cpp:\n    enabled: false\n",
            ),
            None,
        );

        assert!(cache.held().is_none());
    }

    /// And without an sccache there is nothing to start one *of* — which is the
    /// same machine the setup card warns on, still building and still sharing
    /// its downloads.
    #[test]
    fn without_an_sccache_there_is_no_compile_server_either() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            None,
            PathBuf::from("/var/lib/verkstead"),
        );

        cache.compiling(&unconfigured(), None);

        assert!(cache.held().is_none());
    }

    /// All three platforms compile through an sccache, which is the one place
    /// that is decided — see [`compiles_through_an_sccache`].
    ///
    /// The third is the one worth asserting: it answered `false` for as long as
    /// a session there ran inside an AppContainer, and what changed is the
    /// boundary rather than anything about sccache.
    #[test]
    fn every_platform_compiles_through_an_sccache() {
        assert!(compiles_through_an_sccache(Platform::Linux));
        assert!(compiles_through_an_sccache(Platform::MacOs));
        assert!(
            compiles_through_an_sccache(Platform::Windows),
            "a session there runs as a local account of Verkstead's own, which \
             reaches the loopback its sccache client talks to the Compile \
             Server over",
        );
    }

    /// And what a cache hands out follows that answer rather than what it was
    /// handed: an sccache given to a machine that cannot compile through one is
    /// an sccache the cache does not have.
    ///
    /// Asked of [`Platform::HERE`] rather than of a platform, because this is
    /// the arm the constructors take — so what it asserts is whatever the
    /// machine running the suite really answers, which is the whole point of
    /// running it on all three.
    #[test]
    fn an_sccache_is_only_kept_where_a_session_could_reach_one() {
        let cache = BuildCache::at(
            PathBuf::from("/var/cache/verkstead"),
            Some(PathBuf::from("/nix/store/whatever/bin/sccache")),
            PathBuf::from("/var/lib/verkstead"),
        );
        let here = compiles_through_an_sccache(Platform::HERE);

        assert_eq!(cache.caches_compiles(), here);
        assert_eq!(
            shared(&cache, &unconfigured())
                .expect("nothing configured is the feature on")
                .sccache()
                .is_some(),
            here,
            "which is what puts a RUSTC_WRAPPER in a session's environment, or \
             leaves it out",
        );
    }

    /// And on the platform whose boundary is an identity, a compile server with
    /// no account to be started as is refused rather than started as the human.
    ///
    /// The one thing about the Windows arm that can be asked without an account
    /// on the machine, and it is the thing that matters: what a refusal here
    /// costs is a session starting an sccache server of its own, and what
    /// starting it anyway would cost is every Rust dependency's proc macro
    /// running as whoever Verkstead runs as.
    #[test]
    #[cfg(windows)]
    fn a_compile_server_with_no_account_to_be_started_as_is_refused() {
        let dir = tempfile::tempdir().unwrap();

        let refused = compile_server(
            dir.path(),
            Path::new(r"C:\sccache\sccache.exe"),
            dir.path(),
            SIZE,
            &[],
            None,
        )
        .expect_err("a Windows compile server names the account it runs as");

        assert!(
            refused.to_string().contains("local account"),
            "the refusal says which half of it is not there: {refused}",
        );
    }

    /// The Compile Server as a spawn finds it: up, at the default size, told
    /// the Worktrees named.
    fn up(worktrees: &[&str]) -> Up {
        Up {
            stopped: false,
            size: SIZE.to_owned(),
            worktrees: worktrees.iter().map(PathBuf::from).collect(),
        }
    }

    fn paths(worktrees: &[&str]) -> Vec<PathBuf> {
        worktrees.iter().map(PathBuf::from).collect()
    }

    /// A Worktree the Compile Server was not told about starts it again only
    /// once nothing else is running — which is the decision itself, with the
    /// other session's being there a value rather than a race.
    #[test]
    fn a_new_worktree_restarts_the_compile_server_only_once_nothing_else_is_running() {
        let running = up(&["/data/worktrees/one"]);
        let now = paths(&["/data/worktrees/one", "/data/worktrees/two"]);

        assert_eq!(
            deciding(Some(&running), SIZE, &now, true),
            Deciding::Leave,
            "another session is running, so the new Worktree's compiles miss \
             rather than a restart landing under that session's",
        );
        assert_eq!(
            deciding(Some(&running), SIZE, &now, false),
            Deciding::Start,
            "and with nothing running the next spawn starts it again, told both",
        );
    }

    /// And nothing about the Worktrees is a reason to start it again where it
    /// was told every one of them already — including where one of them has
    /// gone since.
    #[test]
    fn worktrees_it_was_told_about_are_no_reason_to_start_it_again() {
        let running = up(&["/data/worktrees/one", "/data/worktrees/two"]);

        for now in [
            paths(&["/data/worktrees/one", "/data/worktrees/two"]),
            paths(&["/data/worktrees/two"]),
            paths(&[]),
        ] {
            assert_eq!(
                deciding(Some(&running), SIZE, &now, false),
                Deciding::Leave,
                "{now:?} is nothing it was not told",
            );
        }
    }

    /// A size the human changed and a server that died start it again as they
    /// always did — whatever else is running, because neither of those waits.
    #[test]
    fn a_changed_size_or_a_dead_server_starts_it_again_whatever_is_running() {
        let now = paths(&["/data/worktrees/one"]);

        assert_eq!(
            deciding(Some(&up(&["/data/worktrees/one"])), "90G", &now, true),
            Deciding::Start,
        );
        assert_eq!(
            deciding(
                Some(&Up {
                    stopped: true,
                    ..up(&["/data/worktrees/one"])
                }),
                SIZE,
                &now,
                true,
            ),
            Deciding::Start,
        );
        assert_eq!(deciding(None, SIZE, &now, true), Deciding::Start);
    }

    /// Every spawn is counted while it holds what `compiling` handed it, and
    /// only while — which is what "another session is running" is read off.
    #[test]
    fn a_spawn_is_counted_for_as_long_as_it_holds_its_compiles() {
        let cache = compiling_cache();

        let first = cache.compiling(
            &configured(
                "rust_build_cache:\n  enabled: false\nlanguages:\n  cpp:\n    enabled: false\n",
            ),
            None,
        );
        let second = cache.compiling(
            &configured(
                "rust_build_cache:\n  enabled: false\nlanguages:\n  cpp:\n    enabled: false\n",
            ),
            None,
        );

        assert_eq!(cache.using.load(Ordering::Acquire), 2);

        drop(first);
        assert_eq!(cache.using.load(Ordering::Acquire), 1);

        drop(second);
        assert_eq!(
            cache.using.load(Ordering::Acquire),
            0,
            "and with both gone the machine is quiet",
        );
    }

    /// The Worktrees are the directories under the Worktrees directory, in a
    /// stable order, and nothing else there.
    #[test]
    fn the_worktrees_are_the_directories_the_worktrees_directory_holds() {
        let data = tempfile::tempdir().unwrap();
        let under = crate::worktrees::directory(data.path());

        assert_eq!(
            worktrees(data.path()),
            Vec::<PathBuf>::new(),
            "none made yet"
        );

        std::fs::create_dir_all(under.join("verkstead-b")).unwrap();
        std::fs::create_dir_all(under.join("verkstead-a")).unwrap();
        std::fs::write(under.join("stray-file"), "").unwrap();

        assert_eq!(
            worktrees(data.path()),
            [under.join("verkstead-a"), under.join("verkstead-b")],
        );
    }

    /// Separated the way sccache splits the variable on each platform, which is
    /// how each writes a `PATH`.
    #[test]
    fn the_basedirs_are_separated_the_way_each_platform_splits_them() {
        let unix = paths(&["/data/worktrees/one", "/data/worktrees/two"]);

        assert_eq!(
            basedirs(Platform::Linux, &unix),
            "/data/worktrees/one:/data/worktrees/two"
        );
        assert_eq!(
            basedirs(Platform::MacOs, &unix),
            "/data/worktrees/one:/data/worktrees/two"
        );
        assert_eq!(
            basedirs(
                Platform::Windows,
                &paths(&[r"C:\data\worktrees\one", r"C:\data\worktrees\two"])
            ),
            r"C:\data\worktrees\one;C:\data\worktrees\two"
        );
        assert_eq!(
            basedirs(
                Platform::Linux,
                &paths(&["/data/worktrees/a:b", "/data/worktrees/two"])
            ),
            "/data/worktrees/two",
            "a Worktree the split would cut in two is left out rather than halved",
        );
    }

    /// And the Compile Server is started told them — on the two Unixes, where
    /// the rendering is a description a test can read without an account.
    #[test]
    #[cfg(unix)]
    fn the_compile_server_is_started_told_every_worktree() {
        let dir = tempfile::tempdir().unwrap();
        let told = paths(&["/data/worktrees/one", "/data/worktrees/two"]);

        let rendering = compile_server(
            dir.path(),
            Path::new("/nix/store/whatever/bin/sccache"),
            dir.path(),
            SIZE,
            &told,
            None,
        )
        .expect("a Unix compile server refuses nothing");

        let said: Vec<String> = rendering
            .argv()
            .iter()
            .chain(rendering.env().iter().flat_map(|(key, value)| [key, value]))
            .map(|word| word.to_string_lossy().into_owned())
            .collect();

        let at = said
            .iter()
            .position(|word| word == BASEDIRS)
            .unwrap_or_else(|| panic!("{BASEDIRS} is set for the server: {said:?}"));

        assert_eq!(
            said[at + 1],
            "/data/worktrees/one:/data/worktrees/two",
            "naming both Worktrees",
        );

        let none = compile_server(
            dir.path(),
            Path::new("/nix/store/whatever/bin/sccache"),
            dir.path(),
            SIZE,
            &[],
            None,
        )
        .unwrap();

        assert!(
            !none
                .argv()
                .iter()
                .chain(none.env().iter().map(|(key, _)| key))
                .any(|word| word == BASEDIRS),
            "and left out, rather than set empty, where there are none yet",
        );
    }

    /// A Repo builds Rust where it has a manifest at its root, which is the
    /// question the setup card's warning turns on — and the only one it is
    /// asked of now. The Compile Server comes up on the switch instead; see
    /// [`crate::languages::Languages::wanting`].
    #[test]
    fn a_cargo_workspace_compiles_through_sccache_where_its_manifest_is_at_the_root() {
        let dir = tempfile::tempdir().unwrap();

        assert!(
            !repo_builds_through_sccache(languages::built_in(), dir.path()),
            "an empty directory builds nothing"
        );

        std::fs::create_dir(dir.path().join("crates")).unwrap();
        std::fs::write(dir.path().join("crates/Cargo.toml"), "[package]\n").unwrap();

        assert!(
            !repo_builds_through_sccache(languages::built_in(), dir.path()),
            "a manifest somewhere underneath is not the root's"
        );

        std::fs::write(dir.path().join("Cargo.toml"), "[workspace]\n").unwrap();

        assert!(repo_builds_through_sccache(
            languages::built_in(),
            dir.path()
        ));
    }

    /// And a CMake project does too, with no Cargo manifest anywhere: C/C++
    /// names the same capability, and its build file is at the root or under
    /// the `native/` a project ordinarily keeps it in.
    #[test]
    fn a_cmake_project_compiles_through_sccache_while_cpp_is_on() {
        for build_file in ["CMakeLists.txt", "native/CMakeLists.txt"] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join(build_file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "project(p CXX)\n").unwrap();

            assert!(
                repo_builds_through_sccache(languages::built_in(), dir.path()),
                "{build_file} is a C/C++ build"
            );

            let off = languages::built_in()
                .merged(&Languages::read("languages:\n  cpp:\n    enabled: false\n").unwrap());
            assert!(
                !repo_builds_through_sccache(&off, dir.path()),
                "{build_file} compiles nothing to warn about with C/C++ off"
            );
        }
    }

    /// Whereas a Cargo workspace is Rust's to answer for, whatever C/C++'s
    /// switch says — and nothing to warn about once Rust is off.
    #[test]
    fn a_cargo_workspace_turns_on_rusts_switch_alone() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "[workspace]\n").unwrap();

        let without_cpp = languages::built_in()
            .merged(&Languages::read("languages:\n  cpp:\n    enabled: false\n").unwrap());
        assert!(repo_builds_through_sccache(&without_cpp, dir.path()));

        let without_rust = languages::built_in()
            .merged(&Languages::read("languages:\n  rust:\n    enabled: false\n").unwrap());
        assert!(!repo_builds_through_sccache(&without_rust, dir.path()));
    }
}

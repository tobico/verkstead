//! The **Memory Ceiling**: how much memory one session may take before the
//! kernel ends it, and the Linux Sandbox's second bound beside the filesystem
//! (ADR-0032).
//!
//! **A Sandbox bounds what a session may reach and said nothing about what it
//! may take.** An Annex proved what that costs: one Conversation's `bun test`
//! grew to 46 GB of a 47 GB box, the kernel OOM-killed it, and systemd's default
//! `OOMPolicy=stop` ended the whole unit over it — so one session's runaway took
//! the server, every other session and the machine with it, and the restart's own
//! carry-on resumed the agent that had run the test so it ran the test again.
//!
//! **So a session is launched into a cgroup of its own**, under the subtree
//! systemd delegates to the unit, with three things written into it before
//! anything is placed there: `memory.max` at the ceiling, `memory.swap.max` at
//! zero so nothing of a session ever reaches swap, and `memory.oom.group` so the
//! kernel kills every process in the cgroup together. That last one is what makes
//! *killed alone* true in both directions — the whole session dies rather than
//! whichever child was fattest at the moment, and nothing outside the cgroup is a
//! candidate at all.
//!
//! **The server moves itself out of the subtree's root first**, which is the one
//! thing here that is not about a session. A cgroup may hold processes or enable
//! controllers for its children, never both, so the delegated root cannot carry
//! the server's own process *and* be the parent of a cgroup with `memory.max` on
//! it. [`SERVER`] is where the server goes, said once as the server comes up and
//! before anything has been spawned to be left behind by the move.
//!
//! **Done by hand rather than through the bus.** A `systemd-run --scope` per
//! launch is the same cgroup with a dependency on the bus in front of it, and a
//! session's launch is a path where a bus that is not answering has to mean
//! something; a delegated subtree is a directory the server writes with the same
//! calls it uses for everything else under the Data Directory (ADR-0032).
//!
//! **Nothing here refuses a session.** A machine with no cgroup2, a unit with no
//! delegation, a dev shell: each is a session that runs with no ceiling, said
//! once in the log, rather than a session that does not run. What a Sandbox
//! refuses over is the *boundary* — a session outside one reaches the machine —
//! and a session with no ceiling reaches nothing it would not have reached
//! anyway. It is also every session on a Mac and on Windows, where there is no
//! such cgroup to make: see [`crate::sandbox::seatbelt`] and
//! [`crate::sandbox::granting`], neither of which has anything of this.

use std::io;
use std::path::{Path, PathBuf};

use crate::platform::Platform;
use crate::settings::Config;

/// The ceiling where nobody has said otherwise: 8 GB.
///
/// Big enough for the builds a coding agent really runs and small enough that
/// six of them together do not trouble a 47 GB Annex. A figure of the *device's*
/// own rather than a work setting mirrored across the cluster — what a session
/// may take is a fact about the machine it is taken from — and `config.yaml` is
/// where a machine says otherwise.
pub(crate) const DEFAULT: u64 = 8 * 1024 * 1024 * 1024;

/// The ceiling as a sentence names it: `8 GB`.
///
/// **Binary units under decimal names**, which is what every half of this
/// already says: `memory.max` takes bytes, [`DEFAULT`] is eight of 1024³, and
/// ADR-0032, `CONTEXT.md` and the module above all call that *8 GB*. The
/// decimal reading a file's size is said in — see [`crate::skills::sized`] —
/// would call the same figure 8.6 GB, which is a number nobody wrote about a
/// ceiling somebody did.
///
/// Rounded to a tenth, with the tenth dropped where it is nothing, because what
/// the number is for is a reader knowing what was passed rather than accounting.
/// Said in one place because two readers say it — the human's **Notice** and the
/// sentence the carried session is primed with — and a ceiling named two ways
/// would read as two ceilings.
pub(crate) fn said(bytes: u64) -> String {
    for (unit, scale) in [
        ("GB", 1024.0 * 1024.0 * 1024.0),
        ("MB", 1024.0 * 1024.0),
        ("kB", 1024.0),
    ] {
        if bytes as f64 >= scale {
            let figure = format!("{:.1}", bytes as f64 / scale);

            return format!("{} {unit}", figure.strip_suffix(".0").unwrap_or(&figure),);
        }
    }

    match bytes {
        1 => "1 byte".to_owned(),
        bytes => format!("{bytes} bytes"),
    }
}

/// The figure the installation passed, or [`DEFAULT`] where it passed none.
///
/// **The device's default rather than the ceiling in force** — see [`in_force`],
/// which is what lays `config.yaml` over this. A packaged install passes 8 GB
/// from the module, and the flake a Keeper generates for its Annex passes a
/// figure suited to that box's RAM; a dev shell and a hand-written unit pass
/// nothing and get the same 8 GB.
///
/// **Read once, at the first ask, and held for the rest of the run**, the way
/// [`held`] is and for a plainer reason: it is the one thing on this page that a
/// human cannot change without restarting the server, because what said it is
/// the unit. Which is also why a second [`installing`] is ignored rather than
/// taken — a suite that starts several servers in one process is still one
/// device.
pub(crate) fn installed() -> u64 {
    INSTALLED.get().copied().unwrap_or(DEFAULT)
}

/// Hold what the installation passed as this device's default, where it passed
/// one — said once as the server comes up, beside [`held`].
///
/// `None` is an installation that said nothing, which leaves [`DEFAULT`]
/// standing: there is nothing to hold, and holding the default would be
/// indistinguishable from it anyway.
pub(crate) fn installing(bytes: Option<u64>) {
    if let Some(bytes) = bytes {
        let _ = INSTALLED.set(bytes);
    }
}

/// Where [`installed`] keeps it.
static INSTALLED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

/// The ceiling one session is launched under: what `config.yaml` says where it
/// says a figure, this device's own default where it does not, and `None` on a
/// platform that bounds what a session *reaches* and not what it takes.
///
/// **Read at every spawn**, which is the whole of what makes the key worth
/// having: the file is read as each session starts — see [`crate::settings`] —
/// so a figure changed from a phone is in force for the next session with
/// nothing restarted, and whatever is running keeps what it started with.
///
/// Read twice at one launch — once as the size of the session's `/tmp` and once
/// as `memory.max` on the cgroup it is placed in — so it is read into the
/// description once and both halves work off that: see
/// [`crate::sandbox::Sandbox::ceiling`].
pub(crate) fn in_force(platform: Platform, config: &Config) -> Option<u64> {
    (platform == Platform::Linux).then(|| config.session_memory_ceiling().unwrap_or_else(installed))
}

/// The figure a human wrote, in bytes — or `None` where what they wrote is not
/// one.
///
/// **One grammar for the two places a ceiling is written**: the key in
/// `config.yaml` and the field on the settings page. A number, optionally a
/// space, and a unit of `k`, `M`, `G` or `T` with an optional `i` and an
/// optional `B` after it, case ignored — so `8G`, `8 GB`, `8 GiB`, `8192M` and
/// `8.5G` are each a ceiling, and the figure [`said`] prints is one somebody can
/// type straight back in. A number with no unit at all is bytes, which is what
/// `memory.max` itself takes.
///
/// Binary multiples under decimal names, for [`said`]'s reason: `8 GB` here is
/// the 8 of 1024³ that ADR-0032 and the module both call 8 GB.
///
/// `None` for everything else, and for a figure of nothing: what `0` asks for is
/// a session that cannot allocate a byte, which is not a state worth
/// configuring. A ceiling nothing can read is read as a ceiling nobody set — see
/// [`in_force`] — the way every other unreadable value in that file is.
pub(crate) fn read(spelled: &str) -> Option<u64> {
    let spelled = spelled.trim();
    let digits = spelled
        .find(|letter: char| !letter.is_ascii_digit() && letter != '.')
        .unwrap_or(spelled.len());

    let (figure, unit) = spelled.split_at(digits);
    let figure: f64 = figure.parse().ok()?;

    let scale = match unit
        .trim()
        .trim_end_matches(['b', 'B'])
        .trim_end_matches(['i', 'I'])
    {
        "" => 1.0,
        "k" | "K" => 1024.0,
        "m" | "M" => 1024.0 * 1024.0,
        "g" | "G" => 1024.0 * 1024.0 * 1024.0,
        "t" | "T" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };

    let bytes = figure * scale;

    (bytes >= 1.0 && bytes < u64::MAX as f64).then_some(bytes as u64)
}

/// And the same reading as the installation's own flag takes it, which refuses
/// rather than falling back — see [`crate::Config::session_memory_ceiling`].
///
/// **The one place a ceiling nobody can read is an error.** A key in
/// `config.yaml` is the human's, changed from a phone, and a save that refused
/// every session its start over a typo would be the worse failure; a flag is the
/// installer's word, said once, and a server that quietly bounded every session
/// at 8 GB because the unit's figure was spelled wrong is a server nothing on it
/// says so. The same rule the installation's own binds are read by — see
/// [`crate::sandbox::SandboxConfig::resolve`].
pub fn typed(spelled: &str) -> Result<u64, String> {
    read(spelled).ok_or_else(|| {
        format!(
            "{spelled} is not a size: a memory ceiling is a number of bytes, or a figure with k, \
             M, G or T after it — 8G, 8 GB and 8192M are each eight gigabytes"
        )
    })
}

/// The subgroup the server's own processes live in, under the delegated root.
///
/// Named rather than left to systemd's `DelegateSubgroup=`, which would do the
/// same thing one systemd version later and only for a unit spelled that way: an
/// Annex's flake, a hand-written unit and a `systemd-run` all delegate, and the
/// server arranges its own subtree the same under each of them.
const SERVER: &str = "server";

/// The subtree this process may make a session's cgroup in.
#[derive(Debug)]
pub(crate) struct Subtree {
    /// The delegated root: the directory a session's cgroup is made inside, and
    /// the one whose `cgroup.subtree_control` says `memory`.
    root: PathBuf,
}

/// One session's cgroup, under the ceiling it was made with.
///
/// Held by what the launch leaves to see to — see [`super::Closing`] — so that
/// the cgroup lives exactly as long as the session does, and is torn down when
/// the session ends however it ends.
#[derive(Debug)]
pub struct Ceiling {
    /// The cgroup directory itself. What a session is placed in — see
    /// [`joining`] — and what the kill is read off at the reap.
    dir: PathBuf,

    /// And the figure that was in force, which is what the session that follows
    /// a Memory Kill is told.
    bytes: u64,
}

/// The subtree this server was delegated, or `None` on a machine or a unit that
/// delegates none.
///
/// **Read once, at the first ask, and held for the rest of the run** — the way
/// [`super::started_with`] is, and for a sharper reason: the ask *moves this
/// process* into [`SERVER`], and a second move would be a second answer to a
/// question that has already been settled. So the first ask is the one that
/// arranges the subtree and every one after it reads what that arranged.
///
/// **Asked as the server comes up**, before the Compile Server or a session has
/// been spawned — see [`crate::run`]. The move takes this process and not its
/// children, so a child spawned into the root before the move is one left sitting
/// in it, and a root with a process in it is a root nothing can enable a
/// controller in.
///
/// Blocks: a couple of reads under `/proc` and two writes under the cgroup
/// hierarchy.
pub fn held() -> Option<&'static Subtree> {
    static HELD: std::sync::OnceLock<Option<Subtree>> = std::sync::OnceLock::new();

    HELD.get_or_init(arranged).as_ref()
}

/// The subtree, arranged: found, moved out of, and told to offer `memory` to its
/// children — see [`held`], the one thing that calls this.
fn arranged() -> Option<Subtree> {
    if !cfg!(target_os = "linux") {
        return None;
    }

    let root = own_cgroup()?;

    match arranging(&root) {
        Ok(()) => {
            tracing::debug!(
                subtree = %root.display(),
                "this server was delegated a cgroup subtree, so each session it starts runs \
                 under a memory ceiling of its own"
            );

            Some(Subtree { root })
        }
        Err(error) => {
            tracing::warn!(
                error = ?error,
                subtree = %root.display(),
                "this server's own cgroup subtree could not be arranged to hold a session's \
                 memory ceiling, so sessions on this machine run with none — a unit with no \
                 `Delegate=memory` is the ordinary reason, and a dev shell is another"
            );

            None
        }
    }
}

/// A `mkdir` and the two writes [`arranged`] is made of, the first of them being
/// the move.
fn arranging(root: &Path) -> io::Result<()> {
    std::fs::create_dir_all(root.join(SERVER))?;

    // This process, and every thread of it, into the subgroup — so that the root
    // holds no process and the write below is one the kernel will take. Already
    // there is no reason to do it again, which a repeated write would not be
    // anyway: a pid written to the cgroup it is already in is accepted and moves
    // nothing.
    into_existing(
        &root.join(SERVER).join("cgroup.procs"),
        &format!("{}\n", std::process::id()),
    )?;

    // And `memory` offered to the children of the root, which is what puts a
    // `memory.max` in a session's cgroup for the server to write.
    into_existing(&root.join("cgroup.subtree_control"), "+memory\n")
}

/// This process's own cgroup as a directory, or `None` where there is no cgroup2
/// hierarchy or nothing says which cgroup this is.
///
/// **The mount point composed with what `/proc/self/cgroup` says**, which is the
/// one reading that answers on both shapes of unit. Under
/// `ProtectControlGroups = "private"` the server is in a cgroup namespace whose
/// root is its own cgroup: the path reads `/`, the mount point *is* the delegated
/// root, and composing the two lands on it. Without the namespace the path is the
/// unit's own — `/system.slice/verkstead.service` — and composing the two lands
/// on it again.
fn own_cgroup() -> Option<PathBuf> {
    let mount = mounted(&std::fs::read_to_string("/proc/self/mountinfo").ok()?)?;
    let under = named(&std::fs::read_to_string("/proc/self/cgroup").ok()?)?;

    let dir = mount.join(under);

    dir.is_dir().then_some(dir)
}

/// Where cgroup2 is mounted, out of the contents of `/proc/self/mountinfo`.
///
/// A line there is `id parent major:minor root mount-point options... - type
/// source super-options`, and what is wanted is the mount point of the one whose
/// type is `cgroup2`. The fields before the `-` are fixed in number and the
/// optional ones after them are not, so the type is found by walking from the
/// separator rather than by counting from the start.
///
/// `None` on a machine with no cgroup2 at all, which is cgroup v1 and a kernel
/// nothing here has anything to say to.
fn mounted(mountinfo: &str) -> Option<PathBuf> {
    for line in mountinfo.lines() {
        let mut fields = line.split(' ');

        // A line too short to hold one is a line this is not about, rather than
        // the end of the search: what is being looked for may be the line after
        // it.
        let Some(point) = fields.clone().nth(4) else {
            continue;
        };

        if fields.any(|field| field == "-") && fields.next() == Some("cgroup2") {
            return Some(PathBuf::from(unescaped(point)));
        }
    }

    None
}

/// And which cgroup this process is in, out of the contents of
/// `/proc/self/cgroup`.
///
/// One line on a cgroup2 machine, `0::<path>`, whose path is absolute — and what
/// it is joined to is a mount point, so the leading slash comes off: joining an
/// absolute path replaces the mount point rather than going under it.
fn named(cgroup: &str) -> Option<String> {
    cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .map(|path| path.trim().trim_start_matches('/').to_owned())
}

/// A mount point as mountinfo writes it: a space, a tab, a newline or a
/// backslash in a path is there as its octal escape.
///
/// Said because a Data Directory with a space in it is somebody's, and a mount
/// point read a character short is a cgroup directory that is not there.
fn unescaped(point: &str) -> String {
    let mut said = String::with_capacity(point.len());
    let mut left = point;

    while let Some(at) = left.find('\\') {
        said.push_str(&left[..at]);

        match left
            .get(at + 1..at + 4)
            .and_then(|octal| u8::from_str_radix(octal, 8).ok())
        {
            Some(byte) => {
                said.push(char::from(byte));
                left = &left[at + 4..];
            }
            None => {
                said.push('\\');
                left = &left[at + 1..];
            }
        }
    }

    said.push_str(left);

    said
}

impl Subtree {
    /// A cgroup for the session about to start, under a ceiling of `bytes`.
    ///
    /// The name is this subtree's own to invent, which is why no caller passes
    /// one: it is counted from the server's start, so two sessions of one
    /// Conversation running at once are two cgroups rather than one they share.
    /// Which Conversation a cgroup belongs to is said in the log beside it
    /// instead — a Conversation key is negative for a login, and a directory
    /// named `session--12` is a directory nobody reads twice.
    pub(crate) fn opening(&self, bytes: u64) -> io::Result<Ceiling> {
        static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        self.opened(&format!("session-{count}"), bytes)
    }

    /// A cgroup of this subtree's, named `name`, under a ceiling of `bytes`.
    ///
    /// The three keys are written here, before the session is placed in it and so
    /// before a byte of the session has been allocated: a ceiling written
    /// afterwards is one a runaway can start before.
    ///
    /// **A cgroup that is already there is emptied of whatever is in it and
    /// used.** The names are a counter's, so the only way to meet one is a server
    /// that came up into a subtree a previous server left behind — and what is
    /// left in such a cgroup is a process of a server that has gone.
    ///
    /// Blocks: a `mkdir` and four small writes.
    pub(crate) fn opened(&self, name: &str, bytes: u64) -> io::Result<Ceiling> {
        let dir = self.root.join(name);

        std::fs::create_dir_all(&dir)?;

        let ceiling = Ceiling { dir, bytes };

        ceiling.emptied();

        // Swap first, so that there is no moment at which a ceiling is in force
        // and swap is the way past it. The group kill last, it being the only one
        // of the three that is about what happens *at* the ceiling.
        into_existing(&ceiling.dir.join("memory.swap.max"), "0\n")?;
        into_existing(&ceiling.dir.join("memory.max"), &format!("{bytes}\n"))?;
        into_existing(&ceiling.dir.join("memory.oom.group"), "1\n")?;

        Ok(ceiling)
    }
}

impl Ceiling {
    /// The cgroup a session is placed in — see [`joining`], which is what places
    /// it there.
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// And the figure in force, which is what the session carried on after a
    /// **Memory Kill** is told it passed.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The ceiling this session was killed for passing, and `None` where it was
    /// not killed for passing one at all — which is the whole of what tells a
    /// **Memory Kill** from every other way a session dies (ADR-0032).
    ///
    /// **Because an exit status cannot say it.** A process the kernel killed for
    /// memory exits by signal with no code, and so does one somebody sent a
    /// `SIGTERM` to and one that was killed for anything else: the status is the
    /// same shape for all of them. What is different is the cgroup it was in —
    /// `oom_kill` in its `memory.events` counts the processes of that cgroup any
    /// OOM killer has killed — so the question is asked of the cgroup rather
    /// than of the status.
    ///
    /// **Asked at the reap, and before this is let go of**, which is the one
    /// moment both halves are true: the process has gone, so the count is final,
    /// and the cgroup is still there to be read, because what holds it is held
    /// for as long as the session runs — see [`super::Closing::ceiling`], which
    /// is where the one caller reaches this.
    ///
    /// **And the figure comes back with it** rather than the answer being a bare
    /// yes: the sentence a carried session is told names the ceiling it passed,
    /// and the ceiling in force is a fact about *this* cgroup rather than about
    /// whatever `config.yaml` says by the time anybody reads the record.
    ///
    /// **Best effort, and never in the way.** A read that fails and a cgroup
    /// already gone both answer *no*: this is one fact about an ending rather
    /// than the ending itself, and a reap held up over it would be the incident
    /// again by a shorter route. It blocks as far as a read of `memory.events`
    /// does, which is a few bytes out of the kernel's own memory and no I/O at
    /// all.
    pub(crate) fn passed(&self) -> Option<u64> {
        let events = std::fs::read_to_string(self.dir.join("memory.events")).ok()?;

        (counted(&events, "oom_kill")? > 0).then(|| self.bytes())
    }

    /// Everything in this cgroup killed, which is what empties one.
    ///
    /// `cgroup.kill` rather than a walk of `cgroup.procs` and a signal each: one
    /// write kills every process in the cgroup and its descendants, with nothing
    /// in between for a process to fork into. A kernel without it (before 5.14),
    /// or a cgroup already gone, is a write that fails and is not worth saying
    /// anything about — a session's processes are gone by the time this is reached
    /// anyway, this being what makes *however it ends* true rather than what
    /// ordinarily ends anything.
    fn emptied(&self) {
        let _ = into_existing(&self.dir.join("cgroup.kill"), "1\n");
    }
}

/// The cgroup goes with the session, however the session ended.
///
/// **A `Drop` rather than a call at the reap**, because *however it ends* has to
/// include the ways nobody wrote down: a relay that panicked, a task dropped at
/// shutdown, a launch given up on between the cgroup being made and the process
/// being started. What holds one is [`super::Closing`], which is held for exactly
/// as long as the session runs.
///
/// Emptied before it is removed, and removed on a short retry while the answer
/// is *busy*: a cgroup is removable once no process is in it, and the moment a
/// session's processes are killed is a little before the moment they are reaped
/// out of it. Every other answer is taken at the first ask — a cgroup already
/// gone is nothing to do, and anything else is nothing waiting will mend.
impl Drop for Ceiling {
    fn drop(&mut self) {
        self.emptied();

        for _ in 0..20 {
            match std::fs::remove_dir(&self.dir) {
                Ok(()) => return,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return,
                Err(error) if error.kind() == io::ErrorKind::ResourceBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(error) => {
                    tracing::warn!(
                        error = ?error,
                        cgroup = %self.dir.display(),
                        "a session's own cgroup could not be removed once the session had \
                         ended, so it is left behind under this server's subtree"
                    );

                    return;
                }
            }
        }

        tracing::warn!(
            cgroup = %self.dir.display(),
            "a session's own cgroup still held a process a fifth of a second after the session \
             ended, so it is left behind under this server's subtree"
        );
    }
}

/// `dir` joined between a fork and an exec: the file is opened out here, where
/// allocating and failing are both allowed, and what is left for the child is one
/// `write`.
///
/// **Before the exec rather than after the spawn**, which is the whole of why
/// this is a closure and not a call. What the server starts is `bwrap`, which
/// forks before it is anything else; a pid written from out here lands on
/// whichever of those the server was handed, and the session itself would be in
/// the cgroup or not depending on how far the wrapper had got. A process that
/// joins before it execs takes everything it goes on to fork in with it.
///
/// **And nothing in the closure allocates or locks**, which is the whole of what
/// is allowed between a fork and an exec: the descriptor is already open and the
/// pid is written into a buffer on the stack.
///
/// The one thing in this module that is a Unix's alone — a `pre_exec` is a fork
/// the other platform does not have — where everything else here is arithmetic
/// over `/proc` and a directory.
#[cfg(unix)]
pub(crate) fn joining(
    dir: &Path,
) -> io::Result<impl FnMut() -> io::Result<()> + Send + Sync + 'static> {
    use std::os::fd::AsFd;

    let procs = std::fs::OpenOptions::new()
        .write(true)
        .open(dir.join("cgroup.procs"))?;

    Ok(move || {
        let mut digits = [0u8; 20];
        let said = decimal(
            u32::try_from(rustix::process::getpid().as_raw_nonzero().get()).unwrap_or_default(),
            &mut digits,
        );

        rustix::io::write(procs.as_fd(), said)?;

        Ok(())
    })
}

/// What `memory.events` says `key` stands at, or `None` where it says nothing
/// about one.
///
/// A file of `name count` lines, one key to a line. The ones nobody asked about
/// are skipped rather than read, because the file grows a key a kernel version
/// at a time: a reader that counted fields or expected an order would be one
/// that stopped working on an upgrade. And a count that is not a number is
/// nothing said about that key either — see [`Ceiling::passed`], where nothing
/// said is *no*.
fn counted(events: &str, key: &str) -> Option<u64> {
    for line in events.lines() {
        let Some((named, count)) = line.split_once(' ') else {
            continue;
        };

        if named == key {
            return count.trim().parse().ok();
        }
    }

    None
}

/// `contents` written to `path`, which has to be there already.
///
/// **Every file this module writes is the kernel's own.** A cgroup directory
/// holds what the controllers put in it and nothing anybody may add, so a
/// create is never the right answer — and a `memory.max` that is not there is
/// worth failing on rather than making, that being how a subtree whose parent
/// never offered the controller says so.
///
/// It is also the one call made just before a `rmdir`: a `cgroup.kill` of this
/// module's own making would be an entry that stopped the directory being
/// empty, which is a cgroup that could not be torn down.
fn into_existing(path: &Path, contents: &str) -> io::Result<()> {
    use std::io::Write;

    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .write_all(contents.as_bytes())
}

/// `value` as decimal digits in `into`, and the slice of it they filled.
///
/// By hand because the one caller is a closure that runs between a fork and an
/// exec, where formatting — which allocates — is not allowed. Written from the
/// right, a digit at a time.
fn decimal(mut value: u32, into: &mut [u8; 20]) -> &[u8] {
    let mut at = into.len();

    loop {
        at -= 1;
        into[at] = b'0' + u8::try_from(value % 10).unwrap_or_default();
        value /= 10;

        if value == 0 || at == 0 {
            break;
        }
    }

    &into[at..]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one line a cgroup2 machine's `/proc/self/cgroup` holds, and the path
    /// out of it without the leading slash — because what it is joined to is a
    /// mount point, and an absolute path joined to one replaces it.
    #[test]
    fn the_cgroup_this_process_is_in_is_read_off_the_v2_line() {
        assert_eq!(
            named("0::/system.slice/verkstead.service\n").as_deref(),
            Some("system.slice/verkstead.service"),
        );
    }

    /// And a unit in a cgroup namespace of its own, which is what
    /// `ProtectControlGroups = "private"` makes: the path is the root, so what it
    /// composes with the mount point to is the mount point.
    #[test]
    fn a_namespaced_unit_reads_its_own_cgroup_as_the_root() {
        assert_eq!(named("0::/\n").as_deref(), Some(""));
        assert_eq!(
            Path::new("/sys/fs/cgroup").join(""),
            Path::new("/sys/fs/cgroup"),
            "so composing it with the mount point lands on the mount point, \
             which under that namespace is the delegated root itself",
        );
    }

    /// A cgroup v1 machine says `11:memory:/...` and nothing with a `0::` on it,
    /// which is a machine with no ceiling to offer rather than a line to
    /// misread.
    #[test]
    fn a_cgroup_v1_machine_names_no_v2_cgroup() {
        assert_eq!(named("11:memory:/user.slice\n4:cpu:/user.slice\n"), None);
    }

    /// The mount point is found by the type after the separator rather than by
    /// counting fields, because the optional fields before it are not fixed in
    /// number — the second line here has one and the first has none.
    #[test]
    fn the_cgroup2_mount_point_is_found_by_its_type() {
        let mountinfo = "\
25 30 0:22 / /proc rw,nosuid - proc proc rw
31 30 0:26 / /sys/fs/cgroup rw,nosuid shared:9 - cgroup2 cgroup2 rw,nsdelegate
";

        assert_eq!(
            mounted(mountinfo).as_deref(),
            Some(Path::new("/sys/fs/cgroup")),
        );
    }

    /// And a machine with no cgroup2 mounted answers nothing, rather than the
    /// first mount point it saw.
    #[test]
    fn a_machine_with_no_cgroup2_has_no_mount_point() {
        assert_eq!(
            mounted("25 30 0:22 / /proc rw,nosuid - proc proc rw\n"),
            None
        );
    }

    /// A mount point with a space in it is escaped in mountinfo, and a path read
    /// a character short is a cgroup directory that is not there.
    #[test]
    fn an_escaped_mount_point_is_read_back_whole() {
        assert_eq!(unescaped(r"/sys/fs/cgroup"), "/sys/fs/cgroup");
        assert_eq!(unescaped(r"/mnt/a\040dir/cgroup"), "/mnt/a dir/cgroup");
        assert_eq!(unescaped(r"/mnt/a\011tab"), "/mnt/a\ttab");
        assert_eq!(
            unescaped(r"/mnt/back\134slash"),
            "/mnt/back\\slash",
            "a backslash is escaped as one too",
        );
        assert_eq!(
            unescaped(r"/mnt/not\escaped"),
            r"/mnt/not\escaped",
            "and what is not an escape is left exactly as it was",
        );
    }

    /// The pid a process writes into `cgroup.procs` between a fork and an exec,
    /// rendered without allocating — see [`decimal`].
    #[test]
    fn a_pid_is_written_as_its_decimal_digits() {
        let mut digits = [0u8; 20];

        assert_eq!(decimal(27602, &mut digits), b"27602");
        assert_eq!(decimal(0, &mut digits), b"0");
        assert_eq!(decimal(1, &mut digits), b"1");
        assert_eq!(decimal(u32::MAX, &mut digits), b"4294967295");
    }

    /// What a session's cgroup is opened with: the ceiling, swap denied outright,
    /// and the kernel told to kill the cgroup together.
    ///
    /// Asked of a directory rather than of a real hierarchy, which is what makes
    /// it a question the suite can ask on any machine: every one of these is a
    /// file written by name, and what a kernel does with them is the VM test's to
    /// ask — see `nix/vm-test.nix`.
    /// A cgroup directory as a kernel leaves one: the files the controllers put
    /// in it, empty, there to be written rather than created — see
    /// [`into_existing`], which is why a test has to put them there.
    ///
    /// Made *before* the cgroup is opened, which `create_dir_all` takes in its
    /// stride, so that the writes have somewhere to land.
    fn as_the_kernel_leaves_one(dir: &Path) {
        std::fs::create_dir_all(dir).expect("the cgroup directory");

        for file in [
            "cgroup.procs",
            "cgroup.kill",
            "memory.max",
            "memory.swap.max",
            "memory.oom.group",
            "memory.events",
        ] {
            std::fs::write(dir.join(file), "").expect("a file a cgroup directory holds");
        }
    }

    #[test]
    fn a_sessions_cgroup_is_opened_under_the_ceiling_with_swap_denied() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let subtree = Subtree {
            root: dir.path().to_owned(),
        };
        as_the_kernel_leaves_one(&dir.path().join("session-1"));

        let ceiling = subtree.opened("session-1", DEFAULT).expect("a ceiling");

        assert_eq!(ceiling.dir(), dir.path().join("session-1"));
        assert_eq!(ceiling.bytes(), DEFAULT);
        assert_eq!(
            std::fs::read_to_string(ceiling.dir().join("memory.max")).unwrap(),
            format!("{DEFAULT}\n"),
        );
        assert_eq!(
            std::fs::read_to_string(ceiling.dir().join("memory.swap.max")).unwrap(),
            "0\n",
            "nothing of a session ever reaches swap",
        );
        assert_eq!(
            std::fs::read_to_string(ceiling.dir().join("memory.oom.group")).unwrap(),
            "1\n",
            "the kernel kills the whole session rather than whichever child was fattest",
        );
    }

    /// And a cgroup with no `memory.max` in it is refused rather than made to
    /// have one: that is how a subtree whose parent never offered the memory
    /// controller says so, and a session is better off with a ceiling that was
    /// reported missing than with a directory that looks like one.
    #[test]
    fn a_cgroup_the_memory_controller_never_reached_refuses_the_ceiling() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let subtree = Subtree {
            root: dir.path().to_owned(),
        };

        assert!(subtree.opened("session-1", DEFAULT).is_err());
    }

    /// And the cgroup goes when the thing holding it does, however that happened
    /// — which is what [`Drop`] is for.
    ///
    /// An empty directory rather than [`as_the_kernel_leaves_one`], because the
    /// removal is a `rmdir`: the control files a real cgroup holds are no
    /// entries of its directory and a kernel removes one with all of them in
    /// it, where a temporary directory with real files in it is a directory that
    /// is not empty. So this is what a cgroup looks like to the one call the
    /// teardown makes.
    #[test]
    fn a_sessions_cgroup_is_removed_when_what_held_it_is_dropped() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let made = dir.path().join("session-1");
        std::fs::create_dir(&made).expect("the cgroup directory");

        drop(Ceiling {
            dir: made.clone(),
            bytes: DEFAULT,
        });

        assert!(
            !made.exists(),
            "a cgroup nothing holds any more is one nothing is in"
        );
    }

    /// What `memory.events` says about a cgroup nothing was ever killed in, as
    /// the kernel writes it: every key on a line of its own, in an order
    /// nothing here depends on.
    const QUIET: &str = "\
low 0
high 0
max 0
oom 0
oom_kill 0
oom_group_kill 0
";

    /// And the same file after the kernel has killed the session in it for
    /// passing the ceiling: `max` counts the times allocation was refused at
    /// the ceiling, and the two kill counts are what came of it.
    const KILLED: &str = "\
low 0
high 0
max 118
oom 1
oom_kill 3
oom_group_kill 1
";

    /// **The default is said the way everything written about it says it**, and
    /// that is the whole of why [`said`] exists: the figure is binary and the
    /// name is decimal, so eight of 1024³ reads as *8 GB* rather than as the
    /// 8.6 GB a decimal scale would make of it.
    #[test]
    fn the_ceiling_is_said_the_way_it_is_written_down() {
        assert_eq!(said(DEFAULT), "8 GB");
        assert_eq!(said(20 * 1024 * 1024 * 1024), "20 GB");
        assert_eq!(said(1024 * 1024 * 1024), "1 GB");
    }

    /// And a figure nobody rounded reads to a tenth, in whichever unit keeps it
    /// to a few digits: the number is for a reader knowing what was passed
    /// rather than for accounting.
    #[test]
    fn a_ceiling_nobody_rounded_is_said_to_a_tenth() {
        assert_eq!(said(1_500_000_000), "1.4 GB");
        assert_eq!(said(512 * 1024 * 1024), "512 MB");
        assert_eq!(said(4_096), "4 kB");
        assert_eq!(said(900), "900 bytes");
        assert_eq!(said(1), "1 byte");
        assert_eq!(said(0), "0 bytes");
    }

    /// And what [`said`] prints is a figure somebody can type straight back in,
    /// which is what makes the field and the Notice one spelling rather than
    /// two.
    #[test]
    fn every_way_of_writing_a_ceiling_down_reads_as_the_same_figure() {
        for spelled in ["8G", "8g", "8 GB", "8 gb", "8GiB", "8192M", " 8G "] {
            assert_eq!(read(spelled), Some(DEFAULT), "{spelled:?}");
        }

        assert_eq!(read(&said(DEFAULT)), Some(DEFAULT));
        assert_eq!(read("20G"), Some(20 * 1024 * 1024 * 1024));
        assert_eq!(read("8.5G"), Some(8_589_934_592 + 536_870_912));
        assert_eq!(read("512M"), Some(512 * 1024 * 1024));
        assert_eq!(read("4k"), Some(4096));
        assert_eq!(read("1T"), Some(1024 * 1024 * 1024 * 1024));

        // And a bare number is bytes, which is what `memory.max` itself takes.
        assert_eq!(read("4096"), Some(4096));
    }

    /// And a figure nothing can read is nobody having said, which is the
    /// device's own default — the way every unreadable value in `config.yaml`
    /// is read. A ceiling of nothing is one of them: what `0` asks for is a
    /// session that cannot allocate a byte.
    #[test]
    fn a_ceiling_that_is_not_a_size_is_nobody_having_said() {
        for spelled in [
            "",
            " ",
            "lots",
            "8X",
            "G",
            "-1G",
            "0",
            "0G",
            "eight gigabytes",
        ] {
            assert_eq!(read(spelled), None, "{spelled:?}");
        }
    }

    /// And the installation's own flag refuses what the key falls back over,
    /// which is the one place the two part company: a flag is said once by an
    /// installer, and a server that quietly bounded every session at the default
    /// over a typo in a unit is one that nothing on it says so.
    #[test]
    fn the_installations_own_figure_is_refused_rather_than_fallen_back_over() {
        assert_eq!(typed("8G"), Ok(DEFAULT));

        let refused = typed("lots").expect_err("a flag that is not a size is refused");

        assert!(
            refused.contains("lots") && refused.contains("8G"),
            "the refusal names what was passed and what one looks like: {refused:?}",
        );
    }

    /// The ceiling one session is launched under: the file where the file says a
    /// figure, and this device's own default where it says nothing.
    ///
    /// Read at every spawn rather than held, which is what the key is for — see
    /// [`in_force`].
    #[test]
    fn the_ceiling_in_force_is_the_files_figure_over_the_devices_default() {
        let said_nothing = Config::read("").expect("an empty file configures nothing");
        let said_20g =
            Config::read("session_memory_ceiling: 20G\n").expect("a figure somebody wrote");

        assert_eq!(
            in_force(Platform::Linux, &said_nothing),
            Some(installed()),
            "a file that says nothing is this device's own default",
        );
        assert_eq!(
            in_force(Platform::Linux, &said_20g),
            Some(20 * 1024 * 1024 * 1024),
            "and a file that says a figure is that figure",
        );
    }

    /// And the ways of saying nothing in that file are all the default again: an
    /// absent key, a key written empty, and a figure nothing can read.
    #[test]
    fn a_key_written_badly_is_the_devices_default_rather_than_a_refusal() {
        for text in [
            "",
            "session_memory_ceiling:\n",
            "session_memory_ceiling: \"\"\n",
            "session_memory_ceiling: lots\n",
            "session_memory_ceiling: 0\n",
        ] {
            let config = Config::read(text).expect("nothing in that file is ever an error");

            assert_eq!(
                in_force(Platform::Linux, &config),
                Some(installed()),
                "{text:?}",
            );
        }
    }

    /// And neither of the other two platforms has a ceiling at all: a seatbelt
    /// and a Windows local account bound what a session *reaches* and not what
    /// it takes, so a session on either is never a Memory Kill — whatever the
    /// file on that machine happens to say.
    #[test]
    fn a_platform_that_bounds_what_a_session_reaches_has_no_ceiling() {
        let said_20g =
            Config::read("session_memory_ceiling: 20G\n").expect("a figure somebody wrote");

        assert_eq!(in_force(Platform::MacOs, &said_20g), None);
        assert_eq!(in_force(Platform::Windows, &said_20g), None);
    }

    /// And the figure the installation passed is this device's default, held for
    /// the run because what said it is the unit — with a second one ignored,
    /// one device having one figure.
    ///
    /// **The one test in here that moves what [`installed`] answers**, which is
    /// why every assertion above about a default asks [`installed`] rather than
    /// naming [`DEFAULT`]: the holder is the process's, and a test that pinned
    /// the constant would be a test that depended on running first.
    #[test]
    fn the_installations_figure_is_held_as_this_devices_default() {
        installing(Some(20 * 1024 * 1024 * 1024));

        assert_eq!(installed(), 20 * 1024 * 1024 * 1024);

        installing(Some(512 * 1024 * 1024));

        assert_eq!(
            installed(),
            20 * 1024 * 1024 * 1024,
            "a second installation is ignored rather than taken",
        );
    }

    /// The one key [`Ceiling::passed`] asks about, found by its name rather
    /// than by where it sits — the file grows a key a kernel version at a time.
    #[test]
    fn a_count_in_the_events_is_read_by_its_own_name() {
        assert_eq!(counted(KILLED, "oom_kill"), Some(3));
        assert_eq!(counted(KILLED, "oom_group_kill"), Some(1));
        assert_eq!(counted(QUIET, "oom_kill"), Some(0));
    }

    /// And a key the file does not hold is nothing said rather than a zero, as
    /// is a count that is not a number and a line with no count on it at all —
    /// each of which is *not a memory kill* where it is read.
    #[test]
    fn a_key_the_events_do_not_hold_is_nothing_said() {
        assert_eq!(counted(QUIET, "oom_group_kill_total"), None);
        assert_eq!(counted("", "oom_kill"), None);
        assert_eq!(counted("oom_kill\n", "oom_kill"), None);
        assert_eq!(counted("oom_kill plenty\n", "oom_kill"), None);
    }

    /// A ceiling over a cgroup the kernel killed something in: the figure that
    /// was in force comes back with the fact, because that is what the session
    /// carried on after it is told.
    #[test]
    fn a_cgroup_the_kernel_killed_something_in_is_a_memory_kill() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let ceiling = Ceiling {
            dir: dir.path().to_owned(),
            bytes: DEFAULT,
        };

        std::fs::write(dir.path().join("memory.events"), KILLED).expect("the events");

        assert_eq!(ceiling.passed(), Some(DEFAULT));
    }

    /// And a session that ended any other way is not one, however it ended: the
    /// cgroup it ran in says nothing was killed in it, which is as true of a
    /// clean exit as it is of a crash or a signal somebody else sent.
    #[test]
    fn a_cgroup_nothing_was_killed_in_is_not_a_memory_kill() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let ceiling = Ceiling {
            dir: dir.path().to_owned(),
            bytes: DEFAULT,
        };

        std::fs::write(dir.path().join("memory.events"), QUIET).expect("the events");

        assert_eq!(ceiling.passed(), None);
    }

    /// And a read that cannot be made answers *no* rather than holding anything
    /// up: a cgroup already gone, and a `memory.events` that is not there or
    /// says nothing this understands. The reading is one fact about an ending
    /// rather than the ending itself.
    #[test]
    fn a_reading_that_cannot_be_made_is_not_a_memory_kill() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let ceiling = Ceiling {
            dir: dir.path().join("session-gone"),
            bytes: DEFAULT,
        };

        assert_eq!(ceiling.passed(), None, "a cgroup that is not there");

        std::fs::create_dir(ceiling.dir()).expect("the cgroup directory");

        assert_eq!(ceiling.passed(), None, "and one with no events in it");

        std::fs::write(ceiling.dir().join("memory.events"), "low 0\n").expect("the events");

        assert_eq!(
            ceiling.passed(),
            None,
            "and one whose events say nothing about an OOM kill",
        );
    }

    /// And the one route the reap has to it: the cgroup travels on what the
    /// launch left to see to, which holds it for exactly as long as the session
    /// runs — so the reap asks *that* and is answered while the cgroup is still
    /// there. See [`crate::sandbox::Closing::ceiling`], and the relay, which is
    /// the one caller.
    #[test]
    fn the_reap_reaches_the_cgroup_through_what_holds_it() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let subtree = Subtree {
            root: dir.path().to_owned(),
        };
        let made = dir.path().join("session-1");
        as_the_kernel_leaves_one(&made);

        let ceiling = subtree.opened("session-1", DEFAULT).expect("a ceiling");
        std::fs::write(made.join("memory.events"), KILLED).expect("the events");

        let closing = crate::sandbox::Closing::nothing().bounded_by(ceiling);

        assert_eq!(
            closing.ceiling().and_then(Ceiling::passed),
            Some(DEFAULT),
            "the ceiling the session passed, read off the cgroup the thing that \
             tears it down is still holding",
        );

        assert!(
            crate::sandbox::Closing::nothing().ceiling().is_none(),
            "and nothing where the session ran under no ceiling at all, which is \
             a Mac, a Windows box and a Linux whose unit delegates no subtree",
        );

        // As a kernel's own `rmdir` leaves one, so that the teardown this holds
        // is the one call it would make rather than a fifth of a second of
        // retries over a temporary directory with real files in it.
        std::fs::remove_dir_all(&made).expect("the cgroup directory");
    }

    /// And the reading leaves the teardown exactly where it was: a cgroup is
    /// read at the reap and removed when whatever holds it lets go, and asking
    /// it the question is not a hold on it.
    #[test]
    fn asking_whether_it_was_a_memory_kill_leaves_the_cgroup_to_be_torn_down() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let made = dir.path().join("session-1");
        std::fs::create_dir(&made).expect("the cgroup directory");
        std::fs::write(made.join("memory.events"), KILLED).expect("the events");

        let ceiling = Ceiling {
            dir: made.clone(),
            bytes: DEFAULT,
        };

        assert_eq!(ceiling.passed(), Some(DEFAULT));

        // As the relay does it: the question at the reap, and the close after
        // it — see `crate::sessions::relay`.
        std::fs::remove_file(made.join("memory.events")).expect("as a kernel's own rmdir does");
        drop(ceiling);

        assert!(!made.exists(), "the cgroup goes however the session ended");
    }

    /// The join a session makes before it execs: the descriptor is opened out
    /// here and what the child does is write its own pid into it.
    #[cfg(unix)]
    #[test]
    fn a_session_joins_its_cgroup_by_writing_its_own_pid() {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let subtree = Subtree {
            root: dir.path().to_owned(),
        };

        as_the_kernel_leaves_one(&dir.path().join("session-1"));

        let ceiling = subtree.opened("session-1", DEFAULT).expect("a ceiling");
        let mut join = joining(ceiling.dir()).expect("the descriptor opened before the fork");
        join().expect("the write a child makes between the fork and the exec");

        assert_eq!(
            std::fs::read_to_string(ceiling.dir().join("cgroup.procs")).unwrap(),
            std::process::id().to_string(),
            "the pid of whoever ran the closure, which is the process about to exec",
        );
    }

    /// And a cgroup that is not there is a join that fails out here, where
    /// failing is allowed — rather than between a fork and an exec, where it is
    /// a session started outside its own ceiling with nothing saying so.
    #[cfg(unix)]
    #[test]
    fn a_join_of_a_cgroup_that_is_not_there_fails_before_the_fork() {
        let dir = tempfile::tempdir().expect("a temporary directory");

        assert!(joining(&dir.path().join("session-gone")).is_err());
    }
}

//! The pseudo-terminal itself, on the platforms that have one: opening the
//! pair, sizing it, giving the session a controlling terminal, and the two
//! directions of reading and writing it. See [`super`] for what it is all for.

use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::process::{ExitStatus, Stdio};

use rustix::fs::{Mode, OFlags};
use rustix::pty::OpenptFlags;
use rustix::termios::Winsize;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use tokio::process::Command;

use super::{COLUMNS, ROWS};
use crate::sandbox::Rendering;

/// The child a session is: the runtime's own, reaped by the runtime, and ended
/// as the process group it leads rather than as the one process.
///
/// **The group, because the process is only what the session is wrapped in.** A
/// sandbox on Linux is two of `bwrap` with the session under the second, and
/// what ties the second to the first is `--die-with-parent` — which the second
/// asks for some way into its own start. The first killed before then leaves
/// the second running with nobody waiting for it, holding this terminal open,
/// and the relay reading a terminal that never closes. What was started here
/// took a session of its own before it ran anything — see [`Terminal::spawn`] —
/// so everything the sandbox is made of is in the one group from its first
/// instruction, and a signal to it misses nothing that is part way through
/// starting. The namespace's first process goes with it, and so everything
/// inside goes too, whatever group it has moved itself to.
///
/// The Windows arm ends a Job for the same reason, and what the two have in
/// common is what is asked of them: see [`super`].
pub struct Child(tokio::process::Child);

impl Child {
    /// The process id, which is the group's too — or `None` once it has been
    /// reaped.
    pub fn id(&self) -> Option<u32> {
        self.0.id()
    }

    /// Wait for the session to end, and say how it did.
    pub async fn wait(&mut self) -> io::Result<ExitStatus> {
        self.0.wait().await
    }

    /// End the session and everything it is wrapped in. Asked for rather than
    /// waited on: what says it is over is [`Child::wait`].
    ///
    /// One that has been reaped is already ended, and its number may be somebody
    /// else's by now, so there is nothing to signal. Until it is reaped the
    /// number is held for it, exited or not.
    pub fn start_kill(&mut self) -> io::Result<()> {
        let group = self
            .id()
            .and_then(|id| i32::try_from(id).ok())
            .and_then(rustix::process::Pid::from_raw);

        let Some(group) = group else {
            return Ok(());
        };

        match rustix::process::kill_process_group(group, rustix::process::Signal::KILL) {
            // A Mac refuses a group holding nothing but a zombie, which is one
            // that has already gone.
            Ok(()) | Err(rustix::io::Errno::SRCH | rustix::io::Errno::PERM) => {}
            Err(error) => return Err(error.into()),
        }

        // And the process itself, which reports what the group's answer above
        // was read past.
        self.0.start_kill()
    }
}

/// And ended where it is let go of unreaped — see [`Terminal::spawn`]. The
/// runtime reaps what is left.
impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.start_kill();
    }
}

/// One session's terminal: the end Verkstead holds.
///
/// Opened before the session is spawned and held for as long as it runs. The
/// far end goes into the sandbox as its stdio and is let go of here the moment
/// it has — see [`Terminal::spawn`].
pub struct Terminal {
    /// What the session prints arrives here, and what is written here arrives
    /// at the session. Non-blocking and registered with the runtime, so reading
    /// it costs no thread.
    held: AsyncFd<OwnedFd>,

    /// The end the session gets, kept only until it has one.
    ///
    /// The reason it is let go of: reading [`Terminal::held`] reports
    /// end-of-file when the last of these is closed, and a copy left open here
    /// is one that never would be — so a session that had long since exited
    /// would read as one still running.
    inside: Option<OwnedFd>,
}

impl Terminal {
    /// Open a terminal, [`COLUMNS`] by [`ROWS`], for a session about to start.
    pub fn open() -> io::Result<Terminal> {
        let held = openpt()?;

        // Read without waiting, which is what the runtime below requires of
        // anything it is asked to watch.
        rustix::io::ioctl_fionbio(&held, true)?;

        rustix::pty::grantpt(&held)?;
        rustix::pty::unlockpt(&held)?;

        let name = rustix::pty::ptsname(&held, Vec::new())?;
        let inside = rustix::fs::open(
            name.as_c_str(),
            OFlags::RDWR | OFlags::NOCTTY,
            Mode::empty(),
        )?;

        let terminal = Terminal {
            held: AsyncFd::new(held)?,
            inside: Some(inside),
        };

        terminal.resize(COLUMNS, ROWS)?;

        Ok(terminal)
    }

    /// Start `rendering` on this terminal, and let go of the end it now has.
    ///
    /// The three streams are the one terminal, which is what puts the sandbox's
    /// own complaints in among what the session printed. Before the sandbox is
    /// replaced by what it runs it takes a session of its own and makes this its
    /// controlling terminal — a terminal application asks its controlling
    /// terminal about itself, and one whose window nothing owns is one that
    /// hears about no resize.
    ///
    /// Killed on drop, said here rather than by either caller: a child left
    /// behind by a panicking task is one nothing would ever reap, and it is the
    /// same promise the Windows arm keeps with the Job its child is in. By
    /// [`Child`] for the whole group, and by the runtime for the moment before
    /// there is one.
    pub fn spawn(&mut self, rendering: &Rendering) -> io::Result<Child> {
        let Some(inside) = self.inside.take() else {
            return Err(io::Error::other(
                "this terminal has already had a session started on it",
            ));
        };

        // Which cannot refuse on this arm: what a conversion to a command
        // refuses is a rendering that names an account to be started as, and
        // there are none on a platform whose boundary is a wrapper the vector
        // already carries — see [`Rendering::as_account`].

        let mut command = Command::from(std::process::Command::try_from(rendering)?);

        command
            .kill_on_drop(true)
            .stdin(Stdio::from(inside.try_clone()?))
            .stdout(Stdio::from(inside.try_clone()?))
            .stderr(Stdio::from(inside.try_clone()?));

        // Between the fork and the exec, where the three streams above are
        // already in place: file descriptor 0 is this terminal, and both calls
        // are a syscall and nothing else, which is the whole of what is allowed
        // in here.
        //
        // After whatever the conversion above registered, which is the join
        // that puts this session inside its own **Memory Ceiling** — closures
        // registered this way run in the order they were added, so the session
        // is in its cgroup before it takes a session of its own and long before
        // it is anything that could allocate. See
        // [`crate::sandbox::ceiling::joining`].
        unsafe {
            command.pre_exec(|| {
                rustix::process::setsid()?;
                rustix::process::ioctl_tiocsctty(BorrowedFd::borrow_raw(0))?;
                Ok(())
            });
        }

        let child = command.spawn();

        // Whether it started or not: the copy that was to be handed over has
        // been, or there is nothing to hand it to.
        drop(inside);

        child.map(Child)
    }

    /// Which process group is in the foreground of this terminal, as this
    /// process numbers it — or `None` where the terminal will not say.
    ///
    /// What the kernel keeps for the terminal itself, asked of the end Verkstead
    /// holds rather than of anything running on the other one: a master answers
    /// `TIOCGPGRP` for its slave's foreground group, which is what lets the
    /// server read a shell it is not the parent of and has no controlling
    /// terminal in common with.
    ///
    /// **Numbered as the server numbers processes**, whatever namespace the
    /// group is really in. The shell in a Conversation's terminal is inside the
    /// Sandbox's own pid namespace, and the kernel translates a pid into the
    /// namespace of whoever is asking on its way out — so what comes back here
    /// is a number `/proc` on this side answers about. See
    /// [`crate::terminals::busy`], the one caller and the whole of what it is
    /// for.
    pub fn foreground(&self) -> Option<u32> {
        let group = rustix::termios::tcgetpgrp(self.held.get_ref()).ok()?;

        u32::try_from(group.as_raw_nonzero().get()).ok()
    }

    /// Make the window `columns` by `rows`, and tell whatever is running on it.
    ///
    /// The kernel's own notification rather than anything of Verkstead's: a
    /// terminal application asks its terminal how big it is when it is told the
    /// size changed, and this is what tells it.
    pub fn resize(&self, columns: u16, rows: u16) -> io::Result<()> {
        rustix::termios::tcsetwinsize(
            self.held.get_ref(),
            Winsize {
                ws_row: rows,
                ws_col: columns,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )?;

        Ok(())
    }

    /// Put `keys` in at this end, where the session reads them as typing.
    ///
    /// The other direction of the same terminal, and the whole of what a Hold
    /// does to one: a keystroke from a watcher is written here, and the session
    /// cannot tell it from a human at a keyboard of its own — which is the
    /// point, an agent that behaved differently for being driven from elsewhere
    /// being no use to drive.
    ///
    /// Written to the end rather than once, because a terminal takes what fits
    /// in its buffer and says how much that was. Nothing is echoed back from
    /// here: what the session makes of a keystroke comes round the ordinary
    /// way, off [`Terminal::read`], which is what keeps the Screen and the
    /// Capture the one account of what happened.
    pub async fn write(&self, keys: &[u8]) -> io::Result<()> {
        let mut left = keys;

        while !left.is_empty() {
            let chunk = left;

            let put = self
                .held
                .async_io(Interest::WRITABLE, move |held| {
                    rustix::io::write(held.as_fd(), chunk).map_err(io::Error::from)
                })
                .await?;

            // A terminal that has said it is writable and then taken nothing is
            // one there is no progress to be made against.
            if put == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "this terminal would take no more",
                ));
            }

            left = &left[put..];
        }

        Ok(())
    }

    /// Take what the session has printed, waiting until there is some.
    ///
    /// `Ok(0)` is the session gone. A terminal whose far end has closed answers
    /// a read with `EIO` rather than with nothing — there is no end-of-file on
    /// one — and the two mean the same thing to whoever is reading.
    pub async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        self.held
            .async_io(Interest::READABLE, |held| take(held.as_fd(), buffer))
            .await
    }
}

/// One read of the terminal, with the far end having closed reported as the
/// end of what there is to read — see [`Terminal::read`].
fn take(held: BorrowedFd<'_>, buffer: &mut [u8]) -> io::Result<usize> {
    match rustix::io::read(held, buffer) {
        Ok(read) => Ok(read),
        Err(rustix::io::Errno::IO) => Ok(0),
        Err(error) => Err(error.into()),
    }
}

/// Open the end Verkstead holds, close-on-exec, for [`Terminal::open`].
///
/// `NOCTTY` on both ends because neither is the server's: the process that
/// will take this as its controlling terminal is the sandbox, and it says so
/// for itself in [`Terminal::spawn`].
///
/// Close-on-exec is the half that is not the same on both platforms.
/// `posix_openpt` is POSIX and POSIX has no such flag; Linux takes one anyway
/// — where rustix opens `/dev/ptmx` itself so that the descriptor is never
/// briefly inheritable — and a Mac's does not, so there it is set on the
/// descriptor the moment it is open. Either way nothing the server spawns
/// afterwards inherits this end, which is what stops a copy of it in some
/// unrelated child holding the terminal open long after the session that owned
/// it exited.
#[cfg(not(target_os = "macos"))]
fn openpt() -> io::Result<OwnedFd> {
    Ok(rustix::pty::openpt(
        OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC,
    )?)
}

/// And where the flag cannot be asked for — see the arm above.
#[cfg(target_os = "macos")]
fn openpt() -> io::Result<OwnedFd> {
    let held = rustix::pty::openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;

    rustix::io::fcntl_setfd(&held, rustix::io::FdFlags::CLOEXEC)?;

    Ok(held)
}

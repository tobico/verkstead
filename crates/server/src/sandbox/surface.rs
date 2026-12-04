//! What a session may reach, said once.
//!
//! One description, and three renderings of it: bubblewrap's flags on Linux —
//! see [`super::bwrap`] — a deny-by-default policy on macOS — see
//! [`super::seatbelt`] — and an identity on Windows, whose reach is an
//! access-control entry on each real path this names — see [`super::granting`],
//! and [`super::open`] for the process that identity is carried on. No
//! rendering is the description, and nothing above [`super::Sandbox`] learns
//! which one it got.
//!
//! **The order is part of it.** A bind is applied in the order bwrap is given
//! it, so a directory said twice is the second one, and a temporary filesystem
//! made over a path is what a bind said before it lands under. So this is one
//! ordered list rather than a set of lists by kind, and a renderer walks it as
//! it was written.
//!
//! **The vocabulary is what the mechanisms can answer to**, which is narrower
//! than any of their own. A path is reachable at its own place or somewhere
//! else, and a session may read it or write it; a few things are made rather
//! than reached, being nobody's on the host. Everything a mechanism does about
//! *how* — a mount namespace, a policy expression, a directory really made and
//! a link really written — is the renderer's own business and none of this
//! file's. **Answering none of it is a renderer's own business too**: the open
//! rendering makes no path be anywhere, and what it leaves unmade is written
//! there rather than left out of the vocabulary here.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// How far into a path a session may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reach {
    ReadOnly,
    ReadWrite,
}

/// One thing about what a session may reach, in the order it was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Access {
    /// A path of the host's, reachable at its own place: the Worktree, the git
    /// directory behind it, a companion's checkout, a configured bind, the
    /// system directories.
    Own { path: PathBuf, reach: Reach },

    /// A path of the host's that a session finds somewhere else — a fresh HOME
    /// with the Profile's account inside it, the skills and the binary a
    /// session asks with under a directory of Verkstead's own.
    ///
    /// The one part of the vocabulary the two mechanisms answer differently in
    /// kind rather than in spelling: a bind is a path being somewhere it is
    /// not, and Apple's sandbox has no such thing to offer.
    Elsewhere {
        host: PathBuf,
        inside: PathBuf,
        reach: Reach,
    },

    /// The process table, which is the sandbox's own where the platform keeps
    /// one in the filesystem.
    ProcessTable,

    /// The device nodes a program expects to be able to open: the null, the
    /// random, the terminal it is on.
    Devices,

    /// Somewhere to put a temporary file, holding nothing of the host's — and
    /// how big it may get, where there is a figure and a mechanism that takes
    /// one.
    ///
    /// **The size is what keeps a `/tmp` out of the Memory Ceiling's blind
    /// spot.** It is a filesystem in memory, so what is written to it is the
    /// machine's memory under another name, and an unsized one is the same
    /// runaway by a path no ceiling would have seen (ADR-0032). The figure is
    /// the ceiling's own rather than one of its own: two numbers to hold in mind
    /// where one does the job, and the question either answers is the same one.
    ///
    /// `None` is a filesystem as big as the mechanism makes one by itself,
    /// which is what the Compile Server's own gets — it is bounded by no
    /// ceiling, so there is no figure for this to be.
    Temporary { path: PathBuf, size: Option<u64> },

    /// A directory that is really there and really empty, which is what a
    /// session's HOME is before the account lands in it — and what each half
    /// of a Windows profile inside that HOME is before anything writes there.
    Empty(PathBuf),

    /// A directory that is really there and left exactly as it is: made where
    /// it is missing, and emptied never.
    ///
    /// What [`Access::Empty`] and [`Access::Built`] become where something of
    /// the Conversation is still running in what they would empty — see
    /// [`super::sharing`]. It grants what [`Access::Empty`] grants, so a HOME
    /// said this way is as reachable as one emptied, and what is inside it is
    /// the running launch's.
    Kept(PathBuf),

    /// A directory of Verkstead's own **on the host**, emptied and made again
    /// as a session starts, and reached by nothing for having been said: what
    /// is built in it is reached through what the description says after it.
    ///
    /// Apart from [`Access::Empty`] for Linux's sake, where an empty HOME is a
    /// directory made inside the namespace and nowhere on the host. A root a
    /// session is given has to be somewhere a bind can be made *from*, which
    /// is a real directory under the Data Directory — see
    /// [`super::root`]. The other two platforms really make an empty
    /// directory anyway, and make this one the same way.
    Built(PathBuf),

    /// A file of Verkstead's own **on the host**, written with `contents` as a
    /// session starts, inside a directory said [`Access::Built`] before it.
    ///
    /// Reached by nothing for having been said, for that directory's reason:
    /// a session finds it through whatever reaches the directory it is in. It
    /// is never read back — what a session does to it is thrown away with the
    /// rest of what was built.
    Written { path: PathBuf, contents: Vec<u8> },
}

/// The whole of what a command run inside a sandbox is given: what it may
/// reach, the environment it is handed, where it starts and what it runs.
#[derive(Debug, Clone)]
pub(crate) struct Surface {
    reaches: Vec<Access>,

    /// The environment in full. Nothing of the server's own comes through — a
    /// renderer clears it — so what is here is what a session has.
    env: Vec<(String, OsString)>,

    /// The directory the command starts in, which is the Conversation's
    /// Worktree.
    chdir: PathBuf,

    /// And the command itself, as an argument vector rather than a line: what
    /// runs inside is what the orchestrator built, and a shell between the two
    /// would be one more thing to quote for.
    argv: Vec<OsString>,

    /// Of the paths above, the ones whose grant belongs to the installation
    /// rather than to this boundary — see [`Surface::standing`].
    standing: Vec<PathBuf>,
}

impl Surface {
    /// An empty surface, for a command that starts in `chdir`.
    pub(crate) fn starting_in(chdir: PathBuf) -> Surface {
        Surface {
            reaches: Vec::new(),
            env: Vec::new(),
            chdir,
            argv: Vec::new(),
            standing: Vec::new(),
        }
    }

    /// Of a path this surface already names, that its grant is the
    /// **installation's** rather than this boundary's.
    ///
    /// **Which is a thing about the grant rather than about the path.** Three
    /// of the directories every description names are the same grant for the
    /// same account whichever Conversation is running: the Worktrees directory,
    /// the shared build cache, and the rustup home a toolchain is found under.
    /// They say nothing about which piece of work is behind the boundary — and
    /// what a boundary *is* on this platform is exactly the entries that do say
    /// that (see [`super::granting`]). So they are written once for the machine
    /// and never taken off, rather than written and taken off again by every
    /// session, terminal and compile server that comes and goes.
    ///
    /// **Because propagation is what it costs.** A grant that inherits makes
    /// Windows walk every path beneath it, and those three trees are the big
    /// ones — a rustup home alone is tens of thousands of files. Written per
    /// boundary they were walked on the way up and again on the way down, many
    /// times over for one restart, which is minutes of a session start where
    /// nothing at all is happening.
    ///
    /// A grant already on a directory is left alone — see
    /// [`super::granting::writing`] — so saying this costs one read of the
    /// directory's own list at every start after the first.
    ///
    /// **It is not a widening of what the account may reach**, only of *when*:
    /// the same three directories, at the same reach, for the same account that
    /// no session-less machine is running anything as. What it gives up is the
    /// tidiness of a machine with nothing granted while nothing runs — see
    /// [`super::account::machine::remove`], which is what takes them off when
    /// the account itself goes.
    ///
    /// Said beside the grant rather than instead of it: the path is still an
    /// ordinary reach, and the two platforms with a wrapper read it as one and
    /// this as nothing at all.
    pub(crate) fn standing(&mut self, path: impl Into<PathBuf>) -> &mut Surface {
        self.standing.push(path.into());

        self
    }

    /// The paths [`Surface::standing`] was said of.
    pub(crate) fn stands(&self) -> &[PathBuf] {
        &self.standing
    }

    /// A path of the host's, at its own place.
    pub(crate) fn own(&mut self, path: impl Into<PathBuf>, reach: Reach) -> &mut Surface {
        self.reaches.push(Access::Own {
            path: path.into(),
            reach,
        });

        self
    }

    /// And one a session finds somewhere else.
    ///
    /// A path already where it is wanted is [`Access::Own`] rather than a bind
    /// of itself onto itself. Which is not a tidying: it is what becomes of
    /// these on the platform with no mounts to offer, where what a session
    /// finds is where the thing already is — and saying it here is what keeps
    /// both renderers from having to notice.
    pub(crate) fn elsewhere(
        &mut self,
        host: impl Into<PathBuf>,
        inside: impl Into<PathBuf>,
        reach: Reach,
    ) -> &mut Surface {
        let (host, inside) = (host.into(), inside.into());

        if host == inside {
            return self.own(host, reach);
        }

        self.reaches.push(Access::Elsewhere {
            host,
            inside,
            reach,
        });

        self
    }

    /// Something that is inside without being anybody's on the host.
    pub(crate) fn made(&mut self, made: Access) -> &mut Surface {
        self.reaches.push(made);

        self
    }

    /// One variable of the environment a session is handed.
    pub(crate) fn set(&mut self, key: &str, value: impl AsRef<OsStr>) -> &mut Surface {
        self.env
            .push((key.to_owned(), value.as_ref().to_os_string()));

        self
    }

    /// What the command is.
    pub(crate) fn running<S: AsRef<OsStr>>(&mut self, argv: &[S]) -> &mut Surface {
        self.argv
            .extend(argv.iter().map(|word| word.as_ref().to_os_string()));

        self
    }

    pub(crate) fn reaches(&self) -> &[Access] {
        &self.reaches
    }

    pub(crate) fn env(&self) -> &[(String, OsString)] {
        &self.env
    }

    pub(crate) fn chdir(&self) -> &Path {
        &self.chdir
    }

    pub(crate) fn argv(&self) -> &[OsString] {
        &self.argv
    }
}

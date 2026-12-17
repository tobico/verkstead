//! The terminals a Conversation holds of its own: a human's shell inside its
//! Sandbox, with its Worktree as the working directory.
//!
//! For the moment the agent's work is done and somebody wants to try it, make a
//! small change or work with git — without leaving the workbench, and without
//! the run noticing
//! ([ADR 0013](../../../docs/adr/0013-conversation-terminals.md)).
//!
//! **The Screen's own machinery pointed at a shell.** A terminal here is the
//! same pseudo-terminal Verkstead opens for a session, feeding the same
//! server-held virtual terminal, watched over the same socket by the same xterm
//! in the browser — see [`crate::terminal`] and [`crate::screen`]. What runs on
//! it is a shell rather than an agent, and that is the whole of the difference
//! at this layer.
//!
//! **Inside the Sandbox, with everything a session gets.** It is built by
//! [`Agents::sandboxed`], which is the one builder both come through: the
//! Worktree, the git directory, the handoff directory, the build cache, the
//! Sandbox Configuration binds, the GitHub token, the git author and a
//! `VERKSTEAD_SERVER` scoped to this Conversation, wrapped in the worktree's dev
//! shell where its flake has one. Under the implementation Pairing's Profile —
//! the grilling Pairing's where the implementation role has none — because a
//! terminal has no role of its own and that is the account the work is done
//! under. Running one outside the Sandbox is not a choice this module makes:
//! the filesystem boundary is what makes a shell in a Conversation safe to
//! offer at all, and it takes whatever the platform has.
//!
//! **Which on Windows is nothing yet**, until the sandbox stage lands: the same
//! builder renders the same description as a plain process there, so the shell
//! comes up with the human's own account's reach. Nothing here is gated on it —
//! a shell in a Conversation's Worktree is the same thing to open either way —
//! and what a human gets instead is the pane saying so before they type into
//! it, off the one value the Conversation view carries (see
//! [ADR 0014](../../../docs/adr/0014-windows-sessions.md)).
//!
//! **Running the shell the machine's own human would get.** The server user's
//! login shell out of passwd, where that is a shell a Sandbox can run, and
//! `/bin/sh` where it is not; and Windows PowerShell where the machine keeps no
//! such database — see [`shell`], which is the whole of that choosing and which
//! says why PowerShell 7 is not it. There is no setting for it: on a packaged

//! install the nix module gives the service user a shell, which is where a
//! machine's shells are said already.
//!
//! **A register of its own.** A Conversation has one session and may have any
//! number of terminals, so these are kept apart from the sessions' map rather
//! than bent into it, keyed by a number this server issues in order and never
//! reuses for that Conversation — a reload comes back to the number it left, and
//! a number that came round again would put it on somebody else's shell.
//!
//! **Four ways one ends, and no others.** The shell exits, which is the human
//! typing `exit`; the tab is closed, which is [`close`]; the Conversation
//! closes, which is [`Terminals::end_every`], before its Worktree is removed;
//! or the server stops, which nothing here does anything about — a terminal's
//! Sandbox is a `bwrap --die-with-parent` child like a session's, with the
//! keeper beside it on the platform whose sandbox has no such flag and a Job
//! Object holding it on the platform whose child is one (see [`outliving`] and
//! [`crate::terminal`]). No idle reaper and no ending on leaving the pane: the
//! server holds the terminal so that closing the pane, switching devices or
//! losing a connection loses nothing, and a reaper would take back with one
//! hand what that gives with the other.
//!
//! The three this module *does* do are one ending, in [`follow`]: the shell is
//! hung up, killed after [`LINGERING`] where it is still standing, and the
//! terminal comes off the register — after which every watcher's socket closes,
//! which is the one thing a tab is ever told about a terminal ending.
//!
//! **And one of the four asks first.** A tab's × is the only ending a human
//! makes about one terminal on purpose, and a shell with something other than
//! itself in the foreground is one somebody is in the middle of working in —
//! so that close is refused, with nothing done, until the press comes back
//! saying they were asked (ADR 0019, *Tabs and groups*). Whether anybody is
//! working in one is read off the pseudo-terminal this module holds: see
//! [`busy`], which is the whole of that reading and why it is by name. The
//! other three ask nobody — a shell that exited has ended itself, and a
//! Conversation closing and a server stopping are endings of everything at
//! once.
//!
//! **Not a record.** Nothing here writes to the store, puts anything on a
//! Timeline or reaches a Share: a session's bytes are kept because they are the
//! record of what an agent did, and a human's shell is the human doing
//! something. It is memory only, and it goes with the server.
//!
//! **And not a hold on the run**, exactly as typing into a Screen is not: a
//! terminal opened beside a running session is somebody looking, and somebody
//! who means to take the work on by hand presses **Stop** first.
//!
//! **And what one is listening on, for the devices looking at it from
//! elsewhere.** A server started in a terminal on this device is one a member
//! of the cluster attached to it would forward to its own `localhost`, so the
//! register remembers, per terminal, every member that has attached it — the
//! devices it is **offered** to, from the first attach until the terminal ends
//! (ADR-0019, *Forwards*, as amended). A Forward is held rather than attached:
//! the tab closing, there, is nobody saying the server is done with.
//!
//! From that first attach the terminal is read for the TCP ports something
//! inside it is listening on — see [`ports`] — every [`READING`] while a member
//! holds an attach socket open on it and every [`UNWATCHED`] while none does,
//! and a `ports` Nudge is announced whenever that set moves, or the members
//! attached to it do. So the register counts those sockets too — up on the
//! attach and down when the socket ends, as the file watchers' register counts
//! panes — and what the count decides is the cadence and nothing else. The read
//! stops with the terminal. A terminal attached only from this device's own
//! browser is offered to nobody and is not read: there is nothing to forward to
//! a browser on the machine the port is on.
//!
//! A turn is hurried by the terminal printing an address on this machine with a
//! port, which is a server saying it is up: the read happens then rather than
//! on the turn, and what it finds is still what is forwarded — see [`printed`].
//!
//! What a member reads back is its own and no other's — the terminals offered
//! to *it*, over the link and nowhere else. See [`ports_of`].
//!
//! **And a port in that reading is one the member may connect to**, one
//! upgrade per connection, joined to this device's loopback byte for byte — and
//! no other port, terminal or caller is. See [`connect`].

/// Which shell a terminal comes up in: the server user's own where the machine
/// has given it a usable one, and PowerShell where the machine keeps no such
/// answer — see [`shell`], which is the whole of the choosing.
pub mod shell;

/// And whether somebody is working in one, which is what a × on its tab asks
/// before it ends the shell — see [`busy`].
pub mod busy;

/// And what one is listening on, which is read from the first time a member of
/// the cluster attaches it until it ends — see [`ports`], and
/// [`Terminals::attach`].
pub mod ports;

/// And a server printing its address, which hurries that read along — see
/// [`printed`].
mod printed;

/// And what is in front of one opened for a Preview — its run, its shell or
/// something else — which is what a press on the Preview is decided by. See
/// [`run`].
pub(crate) mod run;

/// And whether anything is running in a Conversation's terminals as the
/// sidebar's card draws it, which is that reading held for a second turn — see
/// [`settled`], and [`settling`].
mod settled;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response as HttpResponse};
use axum::{Extension, Json};
use tokio::sync::oneshot;
use verkstead_render::{
    ConversationPorts, InFront, OfferedView, PortsView, TerminalClosed, TerminalOpened,
    TerminalPorts, TerminalView,
};
use verkstead_schema::{ApiError, Nudge};

use crate::AppState;
use crate::capture::Reading;
use crate::nudge::Nudges;
use crate::peer::Caller;
use crate::peer::workbench::OverTheLink;
use crate::platform::Platform;
use crate::sandbox::ceiling::Ceiling;
use crate::sandbox::{Closing, outliving};
use crate::screen::Live;
use crate::sessions::CHUNK;
use crate::store;
use crate::terminal::{Child, Terminal};
use crate::worktrees::{Standing, Wanting};

/// How that shell is started on the platforms whose shell wants telling.
///
/// Interactive, because what is at the other end of it is a human at a keyboard.
/// And not a login shell, because a login shell reads the system's profile,
/// which rebuilds `PATH` — the Sandbox's invariant that the running server's own
/// `verkstead` is first on it has to hold in a terminal as it does in a session.
///
/// That is not the whole of holding it, and the rest is the Sandbox's: on NixOS
/// every shell rebuilds the environment as it starts whether it is a login shell
/// or not, and what stops it is said in the environment — see
/// [`crate::sandbox::Sandbox::shelled`].
///
/// **Not said to a PowerShell**, which is why the vector is built by Platform
/// rather than written down once. A PowerShell started with no arguments at all
/// is already the interactive one — being interactive there is a fact about
/// there being a console in front of it rather than a switch — and `-i` is not
/// the word for it either way: Windows PowerShell reads a leading `-i` as the
/// start of `-InputFormat` and refuses a line that gives it nothing to format.
const INTERACTIVE: &str = "-i";

/// How long a shell is given to go on its own after it has been hung up, before
/// it is killed where it stands.
///
/// A hangup is what a terminal being taken away sends and what a shell answers
/// by exiting, so what this is measuring is whatever it runs on the way out —
/// milliseconds, in every ordinary case. The deadline is there for the shell
/// that will not take it: a Conversation closing waits for its terminals before
/// the Worktree they are standing in is removed, and a wait with no end on it
/// would be a close nothing could ever finish.
const LINGERING: Duration = Duration::from_secs(2);

/// How often a terminal a member is attached to is read for its ports.
///
/// A server somebody has just started is one they are about to open, so the
/// read has to be quick to notice it; and a read is a walk of `/proc`, which is
/// nothing to do every couple of seconds for the few terminals anybody is
/// looking at from another machine.
const READING: Duration = Duration::from_secs(2);

/// And how often one is read that is offered to a member but that no member
/// holds an attach on: nobody is looking at it start a server, so there is no
/// hurry but the one a printed address brings — see [`printed`] — and a port
/// closing here is a Forward ending there a turn and a grace later.
const UNWATCHED: Duration = Duration::from_secs(10);
/// How often a terminal opened for a Preview is read for its shell having come
/// up, before the command is typed into it.
///
/// A read is one lookup of the process table, and what is waited on is a shell starting —
/// half a second at best, ten where a login shell takes its time — so a tenth
/// of a second is a line typed as soon as anybody would have typed it.
const COMING_UP: Duration = Duration::from_millis(100);

/// The terminals this server is holding, by the Conversation each belongs to.
#[derive(Clone, Default)]
pub(crate) struct Terminals {
    open: Arc<Mutex<HashMap<i64, Held>>>,

    /// And how many are being opened and are not on the register yet — see
    /// [`Terminals::opening`].
    opening: Arc<AtomicUsize>,

    /// Whether [`settling`] is running, which it is for as long as any terminal
    /// is live. Read and written under the register's own lock, so that the
    /// turn finding the register empty and stopping and a terminal going onto
    /// it cannot pass each other.
    settling: Arc<AtomicBool>,
}

/// One terminal being opened, counted for as long as it is held — see
/// [`Terminals::opening`].
pub(crate) struct Opening(Arc<AtomicUsize>);

impl Drop for Opening {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// One Conversation's terminals, and the count that names them.
#[derive(Default)]
struct Held {
    /// How many have been opened here, which is what the next one is called.
    ///
    /// Counting up and never going back, so a number is one shell's name for as
    /// long as this server is up: a tab reattaches by number after a reload, and
    /// a number handed out twice would reattach it to a stranger.
    issued: i64,

    /// The ones still running, by that number.
    live: HashMap<i64, Watched>,

    /// And whether anything is running in them, as the sidebar's card draws it
    /// — the reading of every turn of [`settling`], held for a second turn
    /// before it lights. See [`settled`].
    settled: settled::Settled,
}

/// One live terminal, as the register holds it: what it is drawing, what it is
/// running on, what is running on it, and the two words that end it.
///
/// They travel together for the reason a session's [`Launched`] does: a Screen
/// nothing can end is a shell nobody can close, and a word to end one with
/// nothing to wait on would be a Conversation closing over a Worktree its shell
/// is still standing in.
///
/// [`Launched`]: crate::sessions
struct Watched {
    /// What it is drawing, for anybody who wants to watch — see [`Live`].
    screen: Live,

    /// The pseudo-terminal it is running on, which is where whether anybody is
    /// working in it is read from — see [`busy`].
    ///
    /// The Screen is holding the same one and the relay a third time: it is an
    /// [`Arc`] shared three ways rather than three terminals, so the register
    /// keeping one costs a clone and is what gives the close something to read.
    terminal: Arc<Terminal>,

    /// And what the shell in it is called, which is the other half of that
    /// reading: busy is the foreground being something other than *this*.
    ///
    /// The name rather than the path, taken as the kernel takes a `comm` — see
    /// [`busy::named`], and [`busy`] for why a name and not a pid.
    shell: String,

    /// Word to the relay that this terminal is to end, which it answers with a
    /// hangup and then a kill — see [`follow`].
    ///
    /// Dropped rather than sent where the shell ended by itself, and read as the
    /// same word either way: this is the register's own end of it, so a sender
    /// that has gone is a terminal nothing is holding any more.
    closing: oneshot::Sender<()>,

    /// And the relay's word back that it is over, which is its holding the other
    /// end of this for as long as it runs. Awaited rather than read: what it
    /// says is *when*, and there is nothing in it to say.
    ended: oneshot::Receiver<()>,

    /// The process the shell was started as, which is what its ports are read
    /// from — see [`ports`]. `None` where the platform handed back no id.
    leader: Option<ports::Tree>,

    /// The members of the cluster holding an attach on it, by Device Id, each
    /// with how many sockets it has open — see [`Attached`]. What it decides is
    /// how often the ports are read, and nothing about whom they are offered to.
    members: HashMap<String, usize>,

    /// The members it is offered to: every one that has attached it, from its
    /// first attach until the terminal ends. Grown and never shrunk, so that a
    /// tab closing on another device keeps what that device forwards — this is
    /// what the reading and the connect gate answer on.
    offered: HashSet<String>,

    /// What it was listening on at the last read, which is nothing until a
    /// member has attached it.
    ports: BTreeSet<u16>,

    /// Whether the read is running, so that a second attach does not start a
    /// second one — see [`reading`] — and the word that hurries it, which the
    /// relay following the output holds too. See [`printed`].
    hurry: Arc<printed::Hurry>,

    /// The title of the Preview it was opened for, where it was and is still
    /// standing — see [`TerminalView::preview`].
    preview: Option<String>,

    /// And what is in front of it, which is what its tab is called by and what
    /// a press on the Preview is decided by — see [`run`]. `None` exactly
    /// where `preview` is.
    run: Option<run::Run>,
}

impl Watched {
    /// Whether something other than its shell is in the foreground of it, which
    /// is what a × on its tab asks before it ends anything — see [`busy`].
    fn busy(&self) -> bool {
        busy::of(&self.terminal, &self.shell)
    }

    /// Read what is in front of it, where it was opened for a Preview, and say
    /// whether that moved.
    fn read_run(&mut self) -> bool {
        let front = busy::front(&self.terminal, &self.shell);

        self.run
            .as_mut()
            .is_some_and(|run| run.read(front, tokio::time::Instant::now()))
    }

    /// What its tab is called, where the server holds a name for it: the
    /// Preview's title while its run stands, or while nothing can be said
    /// about whether it does — see [`TerminalView::title`].
    fn title(&self) -> Option<String> {
        match self.run.as_ref()?.in_front() {
            InFront::Run | InFront::Unknown => self.preview.clone(),
            InFront::Shell | InFront::Other => None,
        }
    }

    /// Tell the relay this terminal is to end, and hand back what says it has.
    ///
    /// Split from the waiting so that a Conversation with several can hang them
    /// all up and then wait once, rather than waiting out each in turn.
    fn hung_up(self) -> oneshot::Receiver<()> {
        // A relay that has already finished has dropped its end of this, which
        // is the same instruction arriving too late to be needed.
        let _ = self.closing.send(());

        self.ended
    }
}

impl Terminals {
    /// A server holding none, which is every server as it starts: a terminal is
    /// memory only and nothing survives a restart.
    pub(crate) fn new() -> Terminals {
        Terminals::default()
    }

    /// The terminals still live on this Conversation, oldest first — which is
    /// the order they were opened in — each with whether anybody is working in
    /// it.
    ///
    /// The flag is read here rather than kept: it is a fact about what the shell
    /// is doing this moment, and a pane that loaded an hour ago is holding an
    /// hour-old answer whatever this side does. What it is for is the tab bar
    /// having something to say at all; the reading a close acts on is the
    /// close's own — see [`Terminals::end`].
    pub(crate) fn live(&self, conversation_id: i64) -> Vec<TerminalView> {
        let open = self.held();

        let Some(held) = open.get(&conversation_id) else {
            return Vec::new();
        };

        let mut live: Vec<TerminalView> = held
            .live
            .iter()
            .map(|(&number, watched)| TerminalView {
                number,
                busy: watched.busy(),
                preview: watched.preview.clone(),
                title: watched.title(),
                in_front: watched.run.as_ref().map(run::Run::in_front),
            })
            .collect();

        live.sort_unstable_by_key(|terminal| terminal.number);
        live
    }

    /// How many are live across every Conversation, or on their way to it,
    /// which is what a Clear of a language's stores is refused over — a
    /// terminal's shell is sandboxed with them, as a session is.
    ///
    /// **The ones being opened as well.** A terminal holds the stores from the
    /// moment its sandbox is described, well before it is on the register, and
    /// a Clear pressed in between is refused for it — so a count that left it
    /// out would refuse a Clear while saying nothing was running.
    pub(crate) fn running(&self) -> usize {
        self.held()
            .values()
            .map(|held| held.live.len())
            .sum::<usize>()
            + self.opening.load(Ordering::Acquire)
    }

    /// Count one terminal as being opened until what comes back is dropped,
    /// which [`open`] does once it is on the register or has failed to get
    /// there.
    pub(crate) fn opening(&self) -> Opening {
        self.opening.fetch_add(1, Ordering::AcqRel);

        Opening(self.opening.clone())
    }

    /// The Screen of one of them, or `None` where it is not live.
    ///
    /// What [`crate::screen::follow`] asks for every message it carries, which
    /// is why it is a lookup rather than a handle: a shell exits while somebody
    /// is watching, and the register is what knows.
    pub(crate) fn screen(&self, conversation_id: i64, number: i64) -> Option<Live> {
        Some(
            self.held()
                .get(&conversation_id)?
                .live
                .get(&number)?
                .screen
                .clone(),
        )
    }

    /// Put one on the register under this Conversation's next number, and hand
    /// that number back — starting [`settling`] where nothing was live for it
    /// to read until now.
    fn register(&self, conversation_id: i64, watched: Watched, nudges: &Nudges) -> i64 {
        let (number, start) = {
            let mut open = self.held();
            let held = open.entry(conversation_id).or_default();

            held.issued += 1;
            let number = held.issued;
            held.live.insert(number, watched);

            (number, !self.settling.swap(true, Ordering::AcqRel))
        };

        if start {
            tokio::spawn(settling(self.clone(), nudges.clone()));
        }

        number
    }

    /// Which Conversations have something running in their terminals, as the
    /// sidebar's card draws it: the last turn's settled reading, and only where
    /// a terminal is still live — so a Conversation closed a moment ago, its
    /// terminals ended with it, says nothing is running before the next turn
    /// has noticed. See [`settled`].
    ///
    /// Read off the register rather than off the terminals themselves, because
    /// the turn is what holds a reading for a second turn before it lights.
    pub(crate) fn busy(&self) -> HashSet<i64> {
        self.held()
            .iter()
            .filter(|(_, held)| held.settled.busy() && !held.live.is_empty())
            .map(|(&conversation_id, _)| conversation_id)
            .collect()
    }

    /// One turn of [`settling`]: every Conversation's terminals read for
    /// anything running, the readings settled, and the Conversations whose
    /// card moved handed back — with whether any terminal is still live, which
    /// is whether there is to be another turn.
    ///
    /// Where none is, the turn stops the reading in the same hold, so that a
    /// terminal registered after it starts another.
    fn settle(&self) -> (Vec<i64>, bool) {
        let mut open = self.held();

        let moved = open
            .iter_mut()
            .filter_map(|(&conversation_id, held)| {
                let busy = held.live.values().any(Watched::busy);

                held.settled.read(busy).then_some(conversation_id)
            })
            .collect();

        let live = open.values().any(|held| !held.live.is_empty());

        if !live {
            self.settling.store(false, Ordering::Release);
        }

        (moved, live)
    }

    /// End one of them: the shell hung up and then killed where it lingers, and
    /// the terminal off the register.
    ///
    /// Waited for rather than asked, because both callers have something to do
    /// after it: a tab closing wants the socket under it closed, and a
    /// Conversation closing takes away the Worktree the shell was standing in.
    ///
    /// **Unless somebody is working in it and nobody has said to go ahead.**
    /// `asked` is the human having been asked and having said yes, which is
    /// what the second press of a × on a busy tab carries; without it, a
    /// terminal with something other than its shell in the foreground is left
    /// exactly as it was and [`TerminalClosed::Busy`] is what comes back. The
    /// reading is taken here, at the moment of the press, rather than off the
    /// list the pane loaded with — see [`busy`].
    ///
    /// Nothing else is refused for. A number nothing is holding is a terminal
    /// that has already ended, which is this asked for and already done, and is
    /// [`TerminalClosed::Closed`] whether or not anybody was asked.
    pub(crate) async fn end(
        &self,
        conversation_id: i64,
        number: i64,
        asked: bool,
    ) -> TerminalClosed {
        let taken = {
            let mut open = self.held();

            let Some(held) = open.get_mut(&conversation_id) else {
                return TerminalClosed::Closed;
            };

            // Read while it is still on the register and taken off in the same
            // hold, so that nothing can come between the judgement and the
            // ending it is the judgement about.
            if !asked && held.live.get(&number).is_some_and(Watched::busy) {
                tracing::info!(
                    conversation_id,
                    number,
                    "a terminal was not closed: something other than its shell is running in it"
                );

                return TerminalClosed::Busy;
            }

            held.live.remove(&number)
        };

        let Some(watched) = taken else {
            return TerminalClosed::Closed;
        };

        watched.hurry.hurry();

        let _ = watched.hung_up().await;

        tracing::info!(conversation_id, number, "a terminal was closed");

        TerminalClosed::Closed
    }

    /// And every one this Conversation has, which is what its close does — see
    /// [`crate::conversations`], where it happens before the Worktree goes.
    ///
    /// Hung up together and waited for after, so a Conversation with several
    /// waits out one shell's going rather than each of them in turn. The count
    /// that names them stays where it is: a number is one shell's name for as
    /// long as this server is up, whatever became of the shell.
    pub(crate) async fn end_every(&self, conversation_id: i64) {
        let taken: Vec<(i64, Watched)> = match self.held().get_mut(&conversation_id) {
            Some(held) => held.live.drain().collect(),
            None => return,
        };

        let going: Vec<oneshot::Receiver<()>> = taken
            .into_iter()
            .map(|(number, watched)| {
                tracing::info!(
                    conversation_id,
                    number,
                    "a terminal is ending with its Conversation"
                );

                watched.hurry.hurry();
                watched.hung_up()
            })
            .collect();

        for over in going {
            let _ = over.await;
        }
    }

    /// And take it off, its shell having ended.
    ///
    /// The Conversation's own entry goes with the last of them, but its count
    /// does not come back: a Conversation whose terminals have all ended goes on
    /// issuing numbers from where it left off, because the tabs that held those
    /// numbers may still be open.
    fn forget(&self, conversation_id: i64, number: i64) {
        let mut open = self.held();

        let Some(held) = open.get_mut(&conversation_id) else {
            return;
        };

        if let Some(watched) = held.live.remove(&number) {
            watched.hurry.hurry();
        }
    }

    /// Count `member` as attached to one of them for as long as what comes back
    /// is held, offer it the terminal from now until the terminal ends, and
    /// start reading the terminal's ports if nothing is yet.
    ///
    /// `None` where the terminal is not live, which is a socket about to be
    /// refused anyway. A member's first socket on a terminal is a `ports` Nudge,
    /// as its last one closing is — the hub reconciles on it — and a read that
    /// is already running is hurried, so that its turns quicken to [`READING`]
    /// now rather than at the end of an [`UNWATCHED`] one.
    pub(crate) fn attach(
        &self,
        conversation_id: i64,
        number: i64,
        member: String,
        nudges: Nudges,
    ) -> Option<Attached> {
        let (first, start) = {
            let mut open = self.held();
            let watched = open.get_mut(&conversation_id)?.live.get_mut(&number)?;

            let count = watched.members.entry(member.clone()).or_default();
            *count += 1;

            watched.offered.insert(member.clone());

            let start = watched.hurry.start().then(|| watched.hurry.clone());

            if start.is_none() {
                watched.hurry.hurry();
            }

            (*count == 1, start)
        };

        if first {
            nudges.announce(Nudge::Ports {
                conversation: conversation_id,
            });
        }

        if let Some(hurry) = start {
            tokio::spawn(reading(
                self.clone(),
                conversation_id,
                number,
                hurry,
                nudges.clone(),
            ));
        }

        Some(Attached {
            terminals: self.clone(),
            conversation_id,
            number,
            member,
            nudges,
        })
    }

    /// What is offered to `member` on this Conversation, and what each is
    /// listening on — the terminals it has attached, whether or not it holds an
    /// attach on them now, and no others.
    pub(crate) fn ports(&self, conversation_id: i64, member: &str) -> Vec<TerminalPorts> {
        let open = self.held();

        let Some(held) = open.get(&conversation_id) else {
            return Vec::new();
        };

        let mut theirs: Vec<TerminalPorts> = held
            .live
            .iter()
            .filter(|(_, watched)| watched.offered.contains(member))
            .map(|(&number, watched)| TerminalPorts {
                number,
                ports: watched.ports.iter().copied().collect(),
            })
            .collect();

        theirs.sort_unstable_by_key(|terminal| terminal.number);
        theirs
    }

    /// What is offered to `member` on every Conversation at once — [`Self::ports`]
    /// of each one with at least one terminal offered to it, lowest id first.
    pub(crate) fn offered(&self, member: &str) -> Vec<ConversationPorts> {
        let conversations: Vec<i64> = self.held().keys().copied().collect();

        let mut offered: Vec<ConversationPorts> = conversations
            .into_iter()
            .map(|conversation| ConversationPorts {
                conversation,
                terminals: self.ports(conversation, member),
            })
            .filter(|conversation| !conversation.terminals.is_empty())
            .collect();

        offered.sort_unstable_by_key(|conversation| conversation.conversation);
        offered
    }

    /// Whether `member` may be connected to `port` on one of them: the terminal
    /// offered to it, and the port in the terminal's reading as it stands.
    ///
    /// **The reading is the gate**, rather than whether something happens to
    /// answer on the loopback: a port the terminal never opened is not one it
    /// offered anybody, whatever else on this machine is listening on it, and a
    /// port that closed a moment ago is out of the reading on the next turn.
    fn forwardable(
        &self,
        conversation_id: i64,
        number: i64,
        member: &str,
        port: u16,
    ) -> Result<(), Unforwardable> {
        let open = self.held();

        let watched = open
            .get(&conversation_id)
            .and_then(|held| held.live.get(&number))
            .ok_or(Unforwardable::NoSuchTerminal)?;

        if !watched.offered.contains(member) {
            return Err(Unforwardable::NotOffered);
        }

        match watched.ports.contains(&port) {
            true => Ok(()),
            false => Err(Unforwardable::NotListening),
        }
    }

    /// Whether a member holds an attach on one of them now, which is how often
    /// its ports are read — see [`reading`]. `None` where it is not live.
    fn watched_from_elsewhere(&self, conversation_id: i64, number: i64) -> Option<bool> {
        let open = self.held();
        let watched = open.get(&conversation_id)?.live.get(&number)?;

        Some(!watched.members.is_empty())
    }

    /// A press on the Preview titled `preview`, decided against the newest of
    /// its live terminals by what is in front of it now — see [`Pressed`].
    ///
    /// Read here, at the press, rather than taken from the last turn's reading:
    /// a run somebody stopped a moment ago is a shell to type into, and the
    /// reading that would have said so may be a turn away. Where the shell is
    /// in front the run is marked typed in the same hold, so that a second
    /// press arriving before the line is written finds the run on its way
    /// rather than typing it twice.
    fn pressed(&self, conversation_id: i64, preview: &str) -> Pressed {
        let mut open = self.held();

        let Some(held) = open.get_mut(&conversation_id) else {
            return Pressed::Nothing;
        };

        let newest = held
            .live
            .iter_mut()
            .filter(|(_, watched)| watched.preview.as_deref() == Some(preview))
            .max_by_key(|(number, _)| **number);

        let Some((&number, watched)) = newest else {
            return Pressed::Nothing;
        };

        let moved = watched.read_run();

        let Some(run) = watched.run.as_mut() else {
            return Pressed::Nothing;
        };

        match run.in_front() {
            InFront::Run | InFront::Unknown => Pressed::Refocus { number, moved },
            InFront::Other => Pressed::Nothing,
            InFront::Shell => {
                run.typed(tokio::time::Instant::now());

                Pressed::Retype {
                    number,
                    terminal: watched.terminal.clone(),
                }
            }
        }
    }

    /// Mark one terminal's run as typed, now, ahead of the line being written
    /// into it — `false` where it has ended or its Preview has been retired,
    /// which is a line nobody is waiting for any more.
    fn typing(&self, conversation_id: i64, number: i64) -> bool {
        let mut open = self.held();

        let Some(run) = open
            .get_mut(&conversation_id)
            .and_then(|held| held.live.get_mut(&number))
            .and_then(|watched| watched.run.as_mut())
        else {
            return false;
        };

        run.typed(tokio::time::Instant::now());

        true
    }

    /// One turn of a Preview terminal's reading — see [`previewing`].
    ///
    /// Read where a Code pane is attached, which is somebody able to see the
    /// row and the tab follow it, and wherever the run is still to be seen
    /// start, or has the shell back in front and not yet settled there,
    /// whether or not anybody is: the group in front just after typing, and
    /// whether the shell is between two steps or back for good, are the things
    /// about a run that cannot be read later.
    fn turn(&self, conversation_id: i64, number: i64, attached: bool) -> Turn {
        let mut open = self.held();

        let Some(watched) = open
            .get_mut(&conversation_id)
            .and_then(|held| held.live.get_mut(&number))
        else {
            return Turn::Over;
        };

        let Some(starting) = watched.run.as_ref().map(run::Run::starting) else {
            return Turn::Over;
        };

        if !attached && !starting {
            return Turn::Read {
                moved: false,
                starting,
            };
        }

        let moved = watched.read_run();
        let starting = watched.run.as_ref().is_some_and(run::Run::starting);

        Turn::Read { moved, starting }
    }

    /// The Preview titled `preview` retired: each of its terminals is an
    /// ordinary one from here, called as any tab is and read for nothing.
    ///
    /// Whether any was, which is a `terminals` Nudge for the caller to say.
    pub(crate) fn retired(&self, conversation_id: i64, preview: &str) -> bool {
        let mut open = self.held();

        let Some(held) = open.get_mut(&conversation_id) else {
            return false;
        };

        let mut any = false;

        for watched in held.live.values_mut() {
            if watched.preview.as_deref() == Some(preview) {
                watched.preview = None;
                watched.run = None;
                any = true;
            }
        }

        any
    }

    /// The register, locked.
    fn held(&self) -> std::sync::MutexGuard<'_, HashMap<i64, Held>> {
        self.open
            .lock()
            .expect("the terminals register is not poisoned")
    }
}

/// What a press on a Preview comes to, against its newest live terminal.
enum Pressed {
    /// No live terminal of the Preview's, or something else in front of the
    /// newest: a new one is opened, and the human's command left alone.
    Nothing,

    /// The run in front, or nothing to be said about it: shown, and nothing
    /// typed. `moved` is whether the reading the press took moved it.
    Refocus { number: i64, moved: bool },

    /// The shell in front: shown, and the command typed again into it.
    Retype {
        number: i64,
        terminal: Arc<Terminal>,
    },
}

/// What one turn of a Preview terminal's reading came to.
enum Turn {
    /// The terminal has ended, or its Preview was retired: nothing more to
    /// read.
    Over,

    /// Read, or passed over with nobody looking. `moved` is what is in front
    /// having changed, and `starting` is the run to be read quickly — still to
    /// be seen start, or the shell not yet settled back in front.
    Read { moved: bool, starting: bool },
}

/// One member's attach on one terminal, counted for as long as this is held —
/// which is as long as the socket is open.
pub(crate) struct Attached {
    terminals: Terminals,
    conversation_id: i64,
    number: i64,
    member: String,
    nudges: Nudges,
}

impl Drop for Attached {
    /// Counted down, and the member taken off with its last socket — which is a
    /// `ports` Nudge, as its first was. The terminal stays offered to it: the
    /// read carries on, at [`UNWATCHED`] once nobody holds an attach.
    fn drop(&mut self) {
        let last = {
            let mut open = self.terminals.held();

            let Some(watched) = open
                .get_mut(&self.conversation_id)
                .and_then(|held| held.live.get_mut(&self.number))
            else {
                // The terminal ended under the socket, and the read said so.
                return;
            };

            match watched.members.get_mut(&self.member) {
                Some(count) if *count > 1 => {
                    *count -= 1;
                    false
                }
                Some(_) => {
                    watched.members.remove(&self.member);
                    true
                }
                None => false,
            }
        };

        if last {
            self.nudges.announce(Nudge::Ports {
                conversation: self.conversation_id,
            });
        }
    }
}

/// Read one terminal's ports from its first attach until it ends — every
/// [`READING`] while a member holds an attach on it and every [`UNWATCHED`]
/// while none does — announcing a `ports` Nudge whenever they move.
///
/// Read at once and then on every turn, so that a port somebody opened is in the
/// reading within one turn of it opening and a port that closed is out of it
/// within one turn of closing. The walk is on a blocking thread, being a walk of
/// `/proc`.
///
/// **And sooner where the terminal says so**: an address printed while this is
/// waiting for its turn is the turn — see [`printed`].
///
/// **Ends with the terminal and nothing else**, which is a Nudge of its own:
/// whoever it was offered to was reading ports of a terminal that has gone.
/// Taking it off the register hurries this, so that ending is said at once
/// rather than a turn later. The last attach closing is not an ending: a
/// Forward is held, not attached.
async fn reading(
    terminals: Terminals,
    conversation_id: i64,
    number: i64,
    hurry: Arc<printed::Hurry>,
    nudges: Nudges,
) {
    let moved = || {
        nudges.announce(Nudge::Ports {
            conversation: conversation_id,
        })
    };

    loop {
        let leader = {
            let open = terminals.held();

            let Some(watched) = open
                .get(&conversation_id)
                .and_then(|held| held.live.get(&number))
            else {
                drop(open);
                moved();
                return;
            };

            watched.leader.clone()
        };

        let read = match leader {
            Some(leader) => tokio::task::spawn_blocking(move || leader.listening())
                .await
                .unwrap_or_default(),
            None => BTreeSet::new(),
        };

        let changed = {
            let mut open = terminals.held();

            match open
                .get_mut(&conversation_id)
                .and_then(|held| held.live.get_mut(&number))
            {
                Some(watched) if watched.ports != read => {
                    watched.ports = read;
                    true
                }
                _ => false,
            }
        };

        if changed {
            moved();
        }

        // Listened for before the register is looked at, so that an attach or
        // an ending that comes after the look is heard as the turn itself.
        let hurried = hurry.hurried();
        tokio::pin!(hurried);
        hurried.as_mut().enable();

        let turn = match terminals.watched_from_elsewhere(conversation_id, number) {
            Some(true) => READING,
            Some(false) => UNWATCHED,
            None => Duration::ZERO,
        };

        tokio::select! {
            () = tokio::time::sleep(turn) => {}
            () = hurried => {}
        }
    }
}

/// Read whether anything is running in each Conversation's terminals every
/// [`READING`], for as long as any terminal is live, announcing a
/// `conversation` Nudge for every Conversation whose card moved (ADR-0025).
///
/// **The `conversation` Nudge rather than `terminals`**, because what moved is
/// the sidebar's row: the viewer re-reads its list on it, and so does a hub
/// holding this device's rows for its merged one — neither of which listens
/// for the other. A build finishing in a shell is news nothing else would
/// carry, so without this the card would say it runs until the list was next
/// read for some other reason.
///
/// **Started by the first terminal to open and stopped by the turn that finds
/// none live**, so that nothing ticks on a server nobody has opened a shell on.
/// That last turn reads every Conversation as quiet, so whatever was lit goes
/// out with it. A terminal opened or closed needs nothing of its own: the next
/// turn reads the register as it now stands.
async fn settling(terminals: Terminals, nudges: Nudges) {
    loop {
        tokio::time::sleep(READING).await;

        let (moved, live) = terminals.settle();

        for conversation in moved {
            nudges.announce(Nudge::Conversation { conversation });
        }

        if !live {
            return;
        }
    }
}

/// Open a terminal on `conversation`: a shell running in its Sandbox, with its
/// Worktree as the working directory.
///
/// The Sandbox is built and the flake is asked about on a blocking thread, the
/// way a session's is; the pseudo-terminal is opened here, the shell is started
/// on it, and a relay follows what it prints until it exits.
///
/// What comes back is the number the terminal answers to, or the named reason
/// there is none — see [`TerminalOpened`], whose refusals are the ones a
/// session's start refuses by, asked about a shell.
///
/// **And a press on a Preview where `preview` names one** (ADR-0024), decided
/// here against the newest of its live terminals by what is in front of it —
/// see [`Terminals::pressed`]. The run in front, or nothing to be said, is that
/// terminal refocused; the shell in front is the command typed into it again;
/// and something else in front, or no terminal at all, is a new one opened: the
/// same shell, holding the Preview's title as the name its tab is called by,
/// with the command typed into it as the human would have typed it — see
/// [`previewing`]. A title no standing Preview has is refused by name, with
/// nothing started.
pub(crate) async fn open(
    state: &AppState,
    conversation_id: i64,
    preview: Option<&str>,
) -> anyhow::Result<TerminalOpened> {
    let Some(agents) = state.sessions.agents() else {
        tracing::warn!(
            conversation_id,
            "this server has no way to run anything in a Sandbox, so no terminal was opened"
        );
        return Ok(TerminalOpened::Refused);
    };

    let Some(conversation) = store::load_conversation(&state.pool, conversation_id).await? else {
        return Ok(TerminalOpened::NoSuchConversation);
    };

    if conversation.worktree.is_none() {
        return Ok(TerminalOpened::NoWorktree);
    }

    // The Preview as it stands at the press, read off the record rather than
    // taken from the page: what is typed is what the agent last suggested, and
    // a title retired since the page loaded is refused rather than run.
    let preview = match preview {
        None => None,
        Some(title) => {
            let standing = store::standing_previews(&state.pool, conversation_id).await?;

            match standing.into_iter().find(|preview| preview.title == title) {
                Some(preview) => Some(preview),
                None => return Ok(TerminalOpened::NoSuchPreview),
            }
        }
    };

    if let Some(preview) = &preview {
        let moved = || {
            state.nudges.announce(Nudge::Terminals {
                conversation: conversation_id,
            })
        };

        match state.terminals.pressed(conversation_id, &preview.title) {
            Pressed::Nothing => {}

            Pressed::Refocus {
                number,
                moved: read,
            } => {
                if read {
                    moved();
                }

                return Ok(TerminalOpened::Refocused { number });
            }

            Pressed::Retype { number, terminal } => {
                moved();

                // From the worktree root, which the run before may have left:
                // `cd web && pnpm dev` leaves the shell in `web/`, and the line
                // typed again there fails on its own first step. A shell that
                // cannot be read is sent back too, the line being harmless at
                // the root — see [`homeward`].
                let root = conversation
                    .worktree
                    .as_deref()
                    .and_then(|root| homeward(busy::directory(&terminal).as_deref(), root));

                if let Some(back) = root {
                    typed(&terminal, &back, conversation_id, number).await;
                }

                typed(&terminal, &preview.command, conversation_id, number).await;

                return Ok(TerminalOpened::Retyped { number });
            }
        }
    }

    // A terminal has no role of its own: it is the human working where the agent
    // worked, so it runs under the account the work is done under. The grilling
    // Pairing's stands in where the implementation role has none, which is the
    // only way a Conversation with a Worktree can have got this far.
    let paired = conversation
        .pairings
        .under(&store::Role::implementation())
        .or_else(|| conversation.pairings.under(&store::Role::grilling()));

    let Some(pairing) = paired else {
        return Ok(TerminalOpened::NoProfile);
    };

    // What the record names may be nowhere: a directory deleted, hollowed out,
    // or dropped from the repository's list of worktrees — and a Conversation
    // stays Done for as long as nobody merges its pull request. A shell has
    // nowhere to stand in that, and the sandbox below would be refused for it
    // with nothing on the screen saying why. So it is made again from the
    // branch, as Resume makes it and for Resume's reason — see
    // [`crate::worktrees::standing`].
    //
    // **Only where it is not there at all**, though, which is less than Resume
    // asks: a terminal is pressed while a session may be mid-rebase, or while
    // the human is part-way through one by hand in the terminal beside it, and
    // a checkout off its branch is where that work is. See
    // [`Wanting::Readable`].
    if let Some(worktree) = conversation.worktree.clone() {
        match crate::worktrees::standing(&state.pool, &conversation, &worktree, Wanting::Readable)
            .await?
        {
            Standing::Healthy | Standing::Elsewhere => {}

            // And the tree beside it is told, which drew the Worktree as it was
            // a moment ago: nothing there.
            Standing::Remade => state.nudges.announce(Nudge::Files {
                conversation: conversation_id,
            }),

            Standing::Gone => {
                tracing::error!(
                    conversation_id,
                    worktree = %worktree.display(),
                    "the Conversation's worktree has gone and could not be made again from its \
                     branch, so no terminal was opened"
                );

                return Ok(TerminalOpened::WorktreeGone);
            }
        }
    }

    // And where that Profile is not bound here, the account it names is on a
    // machine it is bound on: a mirror of it is fetched here before the shell is
    // built out of it, exactly as a session's launch fetches one — see
    // [`crate::mirroring::account`]. A terminal is the human working where the
    // agent worked, so what it is given of the account is what the agent was given.
    //
    // No bound device answering refuses the press, the way a sandbox that
    // cannot be built does: a shell opened around a bound machine's own paths
    // would be one writing this account's store wherever those paths happen to
    // land here.
    //
    // And what its ending puts back the same way a session's does: the login is the
    // one file of a root that is changed by being *used*, and a human who typed a
    // login into this shell typed it into somebody else's account — see
    // [`crate::mirroring::account::Lending`].
    let (pairing, lending) = match crate::mirroring::account::fetched(
        state.devices.as_ref(),
        agents.homes(),
        &pairing.profile,
    )
    .await
    {
        Ok(None) => (pairing, None),

        Ok(Some(crate::mirroring::account::Mirrored { profile, lent })) => (
            store::Pairing { profile, ..pairing },
            Some(crate::mirroring::account::Lending::of(
                &state.pool,
                state.devices.as_ref(),
                lent,
            )),
        ),

        Err(why) => {
            tracing::error!(
                conversation_id,
                profile = pairing.profile.id,
                "the account this terminal would run under is on another device and could not \
                 be fetched, so none was opened: {}",
                why.saying,
            );

            return Ok(TerminalOpened::Refused);
        }
    };

    // Counted as running from here, ahead of the sandbox that holds the stores,
    // until it is on the register or has failed — see [`Terminals::running`].
    let _opening = state.terminals.opening();

    let built = tokio::task::spawn_blocking({
        let agents = agents.clone();
        let conversation = conversation.clone();
        let profile = pairing.profile.clone();
        // Handed on for the reason [`Sessions::sandboxed`] takes it: one builder,
        // and one backend writes its model into the configuration a sandbox
        // carries. A terminal runs a shell rather than an agent, so nothing here
        // reads it — and passing the Pairing's keeps a terminal's sandbox the
        // session's.
        let model = pairing.runs_on().map(str::to_owned);

        move || {
            // What this machine's own human gets at a keyboard, which is what a
            // terminal is for. Asked here rather than above because it is the
            // machine that answers — the passwd database and the filesystem on
            // one platform, the `PATH` on the other — and this is the thread
            // that is allowed to wait on any of them.
            let chosen = shell::of_the_server();

            // And how it is told there is somebody in front of it, which is a
            // switch on one platform and nothing at all on the other — see
            // [`INTERACTIVE`].
            let argv = match Platform::HERE {
                Platform::Windows => vec![chosen.clone()],
                Platform::Linux | Platform::MacOs => {
                    vec![chosen.clone(), INTERACTIVE.to_owned()]
                }
            };

            // Said twice: it is the command the Sandbox runs, and it is what
            // `SHELL` names inside — so what the human is typing into and what
            // anything they start reads out of the environment are one shell.
            //
            // Three times, counting what comes back beside the sandbox: the
            // register keeps what the shell is *called*, because that is what
            // the busy check has to compare a foreground process against — see
            // [`busy`].
            agents
                .sandboxed(&conversation, &profile, model.as_deref(), &argv)
                .map(|(sandbox, argv)| (sandbox.shelled(&chosen), argv, busy::named(&chosen)))
        }
    })
    .await?;

    let Some((sandbox, argv, named)) = built else {
        tracing::error!(
            conversation_id,
            "there is no sandbox to open a terminal in, so none was opened"
        );
        return Ok(TerminalOpened::Refused);
    };

    // The terminal before the shell, because the shell is started *on* it.
    let mut terminal = match Terminal::open() {
        Ok(terminal) => terminal,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "a terminal's pseudo-terminal could not be opened, so none was opened"
            );
            return Ok(TerminalOpened::Refused);
        }
    };

    // And what is left to see to once this shell has gone, which a terminal
    // holds for the reason a session holds one: it runs in the same profile
    // under the same account, so a file it replaced rather than wrote in place
    // is a file the account should end up with. See [`Closing`], and
    // [`crate::sessions`], where the same value is held by the relay. Named for
    // what it is rather than for its type, `closing` in this module already
    // being the word down that a terminal is to end.
    //
    // And this is where a boundary that cannot be made refuses a terminal, for
    // the reason it refuses a session: a shell in the Conversation's own
    // profile with no boundary around it is exactly what the sandbox exists to
    // stop. See [`crate::sandbox::Sandbox::command`].
    let (command, afterwards) = match sandbox.command(&argv) {
        Ok(rendered) => rendered,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "a terminal's sandbox could not be made, so none was opened"
            );
            return Ok(TerminalOpened::Refused);
        }
    };

    let child = match terminal.spawn(&command) {
        Ok(child) => child,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "a terminal's shell could not be started: {}",
                command.not_started(&error, Some(&crate::sandbox::machine_path(Platform::HERE))),
            );
            return Ok(TerminalOpened::Refused);
        }
    };

    // And a keeper beside it where the platform's sandbox has nothing to say
    // about how long what it started lives — see [`crate::sandbox::outliving`],
    // which is the same thing a session gets and for the same reason.
    if let Some(running) = child.id() {
        outliving::keep(Platform::HERE, running, std::process::id());
    }

    let terminal = Arc::new(terminal);
    let screen = Live::on(terminal.clone());

    // The two words between the register and the relay: one down, saying this
    // terminal is to end, and one back, saying it has — see [`Watched`].
    let (closing, closed) = oneshot::channel();
    let (over, ended) = oneshot::channel();
    let hurry = Arc::new(printed::Hurry::default());

    // On the register before the relay, so that a browser attaching with the
    // shell's first prompt has a Screen to attach to — and so that a shell that
    // dies on its first line is taken off a register it is already on, rather
    // than put on one it has just been taken off.
    let number = state.terminals.register(
        conversation_id,
        Watched {
            screen: screen.clone(),
            terminal: terminal.clone(),
            shell: named.clone(),
            closing,
            ended,
            leader: ports::Tree::of(&child),
            members: HashMap::new(),
            offered: HashSet::new(),
            ports: BTreeSet::new(),
            hurry: hurry.clone(),
            preview: preview.as_ref().map(|preview| preview.title.clone()),
            run: preview.as_ref().map(|_| run::Run::new()),
        },
        &state.nudges,
    );

    if let Some(preview) = preview {
        tokio::spawn(previewing(
            state.clone(),
            conversation_id,
            number,
            terminal.clone(),
            named,
            preview.command,
        ));

        // The row's icon follows the run from here, so the pane reads it.
        state.nudges.announce(Nudge::Terminals {
            conversation: conversation_id,
        });
    }

    tokio::spawn(follow(
        state.terminals.clone(),
        conversation_id,
        number,
        terminal,
        child,
        afterwards,
        lending,
        screen,
        hurry,
        closed,
        over,
    ));

    tracing::info!(conversation_id, number, "a terminal is running");

    Ok(TerminalOpened::Opened { number })
}

/// Type a Preview's command into the terminal opened for it, followed by a
/// return, as the human would have typed it (ADR-0024) — and then read what is
/// in front of it on a turn for as long as it lives.
///
/// **Once the shell is at the foreground, and never before.** The first moments
/// of a terminal read as the sandbox wrapper that started it, and a line typed
/// then is a line typed at whatever is in front — so the terminal is read every
/// [`COMING_UP`] until it reads *not busy* for the first time, which is the
/// shell having come up and taken the terminal for itself (see [`busy`]). A
/// shell that ends before then, or a tab closed, ends the wait with nothing
/// typed.
///
/// **And at once where the platform cannot read a foreground** — Windows, whose
/// pseudoconsole has none — the terminal holding the line until the shell
/// reads it. Linux and macOS both read one, and name it (see [`busy`]).
///
/// **Then the reading** — see [`run`], and [`Terminals::turn`] for when a turn
/// reads anything. Every [`COMING_UP`] while the run is still to be seen start,
/// so the group the command started is caught in front, and while the shell is
/// back in front and not yet settled there, so a chain's next step is told from
/// the run's end within [`run::SETTLING`]; and every [`READING`] otherwise, as
/// ports are; a `terminals` Nudge whenever what is in front moves. It
/// ends with the terminal, or with its Preview retired.
async fn previewing(
    state: AppState,
    conversation_id: i64,
    number: i64,
    terminal: Arc<Terminal>,
    shell: String,
    command: String,
) {
    let terminals = &state.terminals;

    if busy::TELLS {
        loop {
            if terminals.screen(conversation_id, number).is_none() {
                return;
            }

            if !busy::of(&terminal, &shell) {
                break;
            }

            tokio::time::sleep(COMING_UP).await;
        }
    }

    if !terminals.typing(conversation_id, number) {
        return;
    }

    typed(&terminal, &command, conversation_id, number).await;

    let mut starting = true;

    loop {
        tokio::time::sleep(if starting { COMING_UP } else { READING }).await;

        let attached = state.watchers.attached(conversation_id);

        match terminals.turn(conversation_id, number, attached) {
            Turn::Over => return,
            Turn::Read {
                moved,
                starting: still,
            } => {
                starting = still;

                if moved {
                    state.nudges.announce(Nudge::Terminals {
                        conversation: conversation_id,
                    });
                }
            }
        }
    }
}

/// The line that takes a retyped Preview's shell back to the worktree `root`,
/// where `standing` — the shell's working directory, as the kernel reports it —
/// says it has moved off it, or nothing says where it is. `None` where it is
/// still at the root, and the command is typed alone.
///
/// Compared as paths rather than strings, so a trailing separator is not a
/// move — and against the root with its symlinks resolved too, since that is
/// how the kernel reports where the shell stands: a worktree under a symlinked
/// home, `/home` → `/var/home`, would otherwise never be at its own root. The
/// line itself names the root as recorded, and is quoted in single quotes,
/// which bash, zsh, fish and PowerShell all read as a literal. A root holding a
/// single quote is not handled.
fn homeward(standing: Option<&std::path::Path>, root: &std::path::Path) -> Option<String> {
    match standing {
        Some(standing)
            if standing == root
                || std::fs::canonicalize(root).is_ok_and(|resolved| resolved == standing) =>
        {
            None
        }
        _ => Some(format!("cd '{}'", root.display())),
    }
}

/// Write a Preview's command into `terminal`, followed by a return.
async fn typed(terminal: &Terminal, command: &str, conversation_id: i64, number: i64) {
    let mut line = command.as_bytes().to_vec();
    line.push(b'\r');

    match terminal.write(&line).await {
        Ok(()) => tracing::info!(
            conversation_id,
            number,
            "a preview's command was typed into its terminal"
        ),
        Err(error) => tracing::warn!(
            error = ?error,
            conversation_id,
            number,
            "a preview's command could not be typed into its terminal"
        ),
    }
}

/// Follow one terminal's shell until it exits, putting what it prints on its
/// Screen as it arrives.
///
/// Straight onto the Screen and nowhere else: there is no Capture to write, no
/// Timeline to nudge and no summary to keep, which is the whole of what *not a
/// record* costs here.
///
/// The terminal is held for as long as this runs, because the last thing a shell
/// says is said on its way out.
///
/// **And this is where a terminal is ended from**, whoever asked for it: a tab
/// closed, or the Conversation closing around it. The word arrives on `closing`
/// and is answered the way a terminal going away is answered anywhere — the
/// shell hung up, and killed after [`LINGERING`] where it is still there. `over`
/// is the word back, and it is the holding of it rather than anything said down
/// it: whoever is waiting hears when this returns, which is after the shell has
/// been reaped.
///
/// **And `afterwards` is what the rendering left to see to**, held here for the
/// same reason the terminal is: it is asked once the shell has gone, and the
/// shell is what it is about — a file it replaced rather than wrote in place,
/// in the profile it shared with the Conversation's sessions. See [`Closing`].
///
/// **And `lending` beside it where the account was a mirror**, which is the same
/// ending reaching one hop further: the login this shell leaves goes into the
/// account on the device it was fetched from — see
/// [`crate::mirroring::account::Lending`]. Nothing at all for a Profile bound
/// here, which is every terminal on a Verkstead linked to nothing.
#[expect(
    clippy::too_many_arguments,
    reason = "\
    one terminal's whole self: what it runs on, what runs on it, what it leaves \
    to see to here and away, what it draws on, what hurries its reading, and a \
    word each way about its ending"
)]
async fn follow(
    terminals: Terminals,
    conversation_id: i64,
    number: i64,
    terminal: Arc<Terminal>,
    mut child: Child,
    afterwards: Closing,
    lending: Option<crate::mirroring::account::Lending>,
    screen: Live,
    hurry: Arc<printed::Hurry>,
    mut closing: oneshot::Receiver<()>,
    over: oneshot::Sender<()>,
) {
    let mut reading = Reading::default();
    let mut sniffing = printed::Sniffing::default();
    let mut buffer = vec![0u8; CHUNK];

    // Whether the shell has been hung up, and the moment it has to be gone by —
    // which is nothing at all until it has, the branch that reads it being off
    // until then.
    let mut hung_up = false;
    let mut going_by: Option<tokio::time::Instant> = None;

    loop {
        let killing = going_by.unwrap_or_else(|| tokio::time::Instant::now() + LINGERING);

        tokio::select! {
            read = terminal.read(&mut buffer) => match read {
                // The far end of the terminal is closed, which is the shell gone.
                Ok(0) => break,
                Ok(taken) => {
                    if hurry.reading() && sniffing.names_here(&buffer[..taken]) {
                        hurry.hurry();
                    }

                    screen.printed(&reading.take(&buffer[..taken]));
                }
                Err(error) => {
                    tracing::error!(
                        error = ?error,
                        conversation_id,
                        number,
                        "reading a terminal's output failed"
                    );
                    break;
                }
            },

            // The word that this terminal is to end. A sender dropped rather
            // than sent says the same thing by the same hand: the register has
            // let go of this terminal, and nothing is coming back for it.
            _ = &mut closing, if !hung_up => {
                hung_up = true;
                going_by = Some(tokio::time::Instant::now() + LINGERING);

                hang_up(&child, conversation_id, number);
            }

            // And the shell that would not take it, which is a shell with
            // nothing left to be polite about.
            _ = tokio::time::sleep_until(killing), if going_by.is_some() => {
                going_by = None;

                tracing::warn!(
                    conversation_id,
                    number,
                    "a terminal's shell did not go when it was hung up, so it was killed"
                );

                if let Err(error) = child.start_kill() {
                    tracing::error!(
                        error = ?error,
                        conversation_id,
                        number,
                        "a terminal's shell would not be killed"
                    );
                }
            }
        }
    }

    // Whatever was left of a character that never finished arriving, the shell
    // having gone.
    screen.printed(&reading.finish());

    // And why it went, where the kernel is what ended it. A terminal runs under
    // the same **Memory Ceiling** a session does — a cgroup of its own, the
    // ceiling written on it, and the whole of it killed together — so a
    // `bun test` typed in here is ended at the figure this device's tab names, and
    // a tab that simply went would be the one place a human was watching and was
    // told nothing (ADR-0032).
    //
    // **Before the register lets go of this terminal**, which is the whole of
    // what makes it a line anybody reads: a Screen off the register feeds
    // nobody, and every watcher hears its channel close the moment
    // [`Terminals::forget`] below runs. Both halves of the reading are true
    // here — the kernel writes the count as it kills, so it is final from the
    // moment the far end of the terminal closed, and the cgroup is still there
    // because `afterwards` holds it until the close further down.
    //
    // **And not for a terminal that was hung up**, which is this one ending
    // because somebody asked it to: a tab going when it was closed needs nothing
    // said about it. The same rule a session's ending is read under — see
    // [`crate::sessions::relay`], which asks its own cgroup nothing about a
    // session Verkstead ended itself.
    if !hung_up && let Some(bytes) = afterwards.ceiling().and_then(Ceiling::passed) {
        tracing::warn!(
            conversation_id,
            number,
            bytes,
            "a terminal's shell was killed by the kernel for passing its memory ceiling"
        );

        // Straight onto the Screen rather than through `reading`: that is there
        // to carry a character across two chunks of the shell's own bytes, and
        // this is Verkstead's own sentence rather than anything the shell
        // printed.
        screen.printed(&ran_out_of_memory(bytes));
    }

    // Off the register before it is reaped, so that a page reading the list back
    // reads a terminal that has ended — and so that every watcher hears the
    // channel close rather than waiting on a Screen nothing will feed again.
    terminals.forget(conversation_id, number);

    if let Err(error) = child.wait().await {
        tracing::error!(
            error = ?error,
            conversation_id,
            number,
            "a terminal's shell could not be reaped"
        );
    }

    // And the profile that shell was in, seen to the way a session's is: a file
    // it replaced rather than wrote in place goes back over the account's own,
    // and the link is made fresh — see [`Closing`]. After the shell has been
    // reaped, because until then there is something that may still be writing
    // it. Off the runtime, being a file copy at worst; nothing at all on either
    // Unix.
    if let Err(error) = tokio::task::spawn_blocking(move || afterwards.close()).await {
        tracing::error!(
            error = ?error,
            conversation_id,
            number,
            "seeing to what a terminal wrote to its account ended badly"
        );
    }

    // And where that account was a mirror, the login it now holds goes into the
    // account on the device it was fetched from — the way a session's ending writes
    // one back, and after the close for its reason. A human who logged in at this
    // shell logged in to somebody else's account, and an account lent out and never
    // written back is one signing itself out a session at a time.
    if let Some(lending) = lending {
        lending.written_home(conversation_id).await;
    }

    tracing::info!(conversation_id, number, "a terminal has ended");

    // And whoever asked for this to end hears that it has, which is this going
    // rather than anything said down it — see [`Watched::ended`]. Said here
    // rather than left to the end of the function so that what it promises is
    // plain: the shell has been reaped by the time it goes.
    drop(over);
}

/// What a terminal whose shell the kernel killed for passing its **Memory
/// Ceiling** says on its own Screen (ADR-0032).
///
/// Two facts and no more, the way the **Notice** about a session has three: what
/// happened to the shell, and the figure it passed. What to do about it is not
/// said, and deliberately — narrowing the command, running it on another device
/// and raising this one's figure are all open, and a line that picked one of them
/// would be guessing at a decision nobody asked it to make. There is nothing
/// waiting on anybody either way: a terminal is the human's own hand rather than
/// a run of Verkstead's, so there is no carry-on to promise and no count against
/// the Conversation.
///
/// On lines of its own, because what is above it is wherever the shell's last
/// byte left the cursor — and `\r\n` rather than `\n`, a terminal being what
/// reads this.
///
/// Parted from the writing so that what the human reads can be read by a test.
fn ran_out_of_memory(bytes: u64) -> String {
    format!(
        "\r\n\r\nThis terminal ran out of memory and the kernel ended it. It passed this \
         device's memory ceiling of {ceiling}.\r\n",
        ceiling = crate::sandbox::ceiling::said(bytes),
    )
}

/// Hang the shell up: the signal a terminal being taken away sends, and the one
/// a shell answers by exiting.
///
/// To the whole process group rather than to the process the Sandbox was started
/// as, so that the shell hears it rather than only what is wrapped around it.
/// The group is this terminal's and nobody else's: what was started on it took a
/// session of its own before it ran anything — see
/// [`crate::terminal::Terminal::spawn`] — so it leads a group holding the
/// sandbox, the shell and whatever the shell started.
///
/// Nothing is refused for. A child with no id has been reaped already, and a
/// group nothing is left in is a shell that has gone by itself — both of which
/// are this arriving too late to be needed, which is the same as it having
/// worked.
#[cfg(unix)]
fn hang_up(child: &Child, conversation_id: i64, number: i64) {
    let running = child
        .id()
        .and_then(|running| i32::try_from(running).ok())
        .and_then(rustix::process::Pid::from_raw);

    let Some(running) = running else {
        return;
    };

    if let Err(error) = rustix::process::kill_process_group(running, rustix::process::Signal::HUP) {
        tracing::debug!(
            %error,
            conversation_id,
            number,
            "a terminal's shell could not be hung up, so it is waited out instead"
        );
    }
}

/// And where there are no process groups to hang up — which is Windows, where
/// what a shell started is held by a Job instead — see [`crate::terminal`].
///
/// The kill after [`LINGERING`] is the whole of the ending there, which is what
/// a session gets on every platform.
#[cfg(not(unix))]
fn hang_up(_child: &Child, _conversation_id: i64, _number: i64) {}

/// `GET /api/ui/conversations/{id}/terminals/{n}/attach` — one of a
/// Conversation's terminals, watched as it is drawn.
///
/// The Screen's own socket pointed at a shell: a repaint on connect, what the
/// shell prints after it, and a resize or what was typed coming back up — see
/// [`crate::screen::follow`], which is the whole of both directions.
///
/// A number that is not live is refused as a session's Screen is: there is
/// nothing to relay, and no read-only grid to fall back to either, a terminal
/// being memory only.
///
/// **And a member's attach is counted**, for as long as its socket is open, and
/// the terminal offered to that member until it ends: that is what has the
/// terminal read for its ports — see [`Terminals::attach`]. The member is the
/// one whose certificate the connection was made with, over the Peer Listener;
/// this device's own browser is nobody's attach and counts for nothing.
pub(crate) async fn attach(
    State(state): State<AppState>,
    Path((id, number)): Path<(String, String)>,
    over_the_link: Option<Extension<OverTheLink>>,
    caller: Option<Extension<ConnectInfo<Caller>>>,
    watcher: WebSocketUpgrade,
) -> HttpResponse {
    // Read as permissively as every other pair of ids here: neither of them
    // naming a number cannot name a terminal.
    let (Ok(id), Ok(number)) = (id.parse::<i64>(), number.parse::<i64>()) else {
        return crate::ui::no_such_terminal();
    };

    if state.terminals.screen(id, number).is_none() {
        return crate::ui::no_such_terminal();
    }

    let member = match over_the_link {
        Some(_) => calling(&state, caller).await,
        None => None,
    };

    watcher.on_upgrade(move |socket: WebSocket| async move {
        // Held for as long as the socket is followed, and let go of as this
        // returns, whichever way it returned.
        let _attached = member.and_then(|member| {
            state
                .terminals
                .attach(id, number, member, state.nudges.clone())
        });

        crate::screen::follow(
            socket,
            || state.terminals.screen(id, number),
            format!("conversation {id} terminal #{number}"),
        )
        .await
    })
}

/// `GET /api/ui/conversations/{id}/ports` — what the terminals on this
/// Conversation that are offered to the calling member are listening on.
///
/// **Over the link alone.** What it is for is a device forwarding a port on this
/// machine to its own `localhost`, and this device's own browser is on this
/// machine already: there is nothing to forward to it. So a browser here is
/// refused, by name, and a member is answered with the terminals *it* has
/// attached — none at all where it has attached none, and never one only
/// another device attached. See [`Terminals::ports`].
pub(crate) async fn ports_of(
    State(state): State<AppState>,
    Path(id): Path<String>,
    over_the_link: Option<Extension<OverTheLink>>,
    caller: Option<Extension<ConnectInfo<Caller>>>,
) -> HttpResponse {
    if over_the_link.is_none() {
        return crate::ui::refused(
            StatusCode::FORBIDDEN,
            ApiError::new(
                "A terminal's ports are read over the link by a device of the cluster \
                 attached to it, not by a browser on this machine.",
            ),
        );
    }

    let terminals = match (id.parse::<i64>(), calling(&state, caller).await) {
        (Ok(id), Some(member)) => state.terminals.ports(id, &member),
        _ => Vec::new(),
    };

    Json(PortsView { terminals }).into_response()
}

/// `GET /api/ui/ports` — what every Conversation's terminals offered to the
/// calling member are listening on, in one reading.
///
/// What a device reads of a member whenever what it knows of it may be stale:
/// its Nudge stream to the member taken up — the device's own start among those
/// — and the member answering again after a turn found it not. A `ports` Nudge
/// said while nobody was listening is one this reading makes up for. **Over the
/// link alone**, for [`ports_of`]'s reason, and refused by name to a browser
/// here. See [`Terminals::offered`].
pub(crate) async fn offered_to(
    State(state): State<AppState>,
    over_the_link: Option<Extension<OverTheLink>>,
    caller: Option<Extension<ConnectInfo<Caller>>>,
) -> HttpResponse {
    if over_the_link.is_none() {
        return crate::ui::refused(
            StatusCode::FORBIDDEN,
            ApiError::new(
                "What the terminals here are listening on is read over the link by a device \
                 of the cluster attached to them, not by a browser on this machine.",
            ),
        );
    }

    let conversations = match calling(&state, caller).await {
        Some(member) => state.terminals.offered(&member),
        None => Vec::new(),
    };

    Json(OfferedView { conversations }).into_response()
}

/// What a forwarded connection's upgrade names, and what its `101` answers with.
///
/// Not a WebSocket: what crosses is a TCP connection's bytes as they are, with
/// no frames around them, and a name of its own is what says so to anything
/// reading the handshake.
pub(crate) const FORWARD: &str = "verkstead-forward";

/// How long the dial to a port on this device's loopback is given. A loopback
/// either answers or refuses at once, so this is only ever reached by a server
/// too wedged to accept — which is a refusal too.
const DIALLING: Duration = Duration::from_secs(5);

/// Why a member cannot be connected to a port — see [`Terminals::forwardable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unforwardable {
    NoSuchTerminal,
    NotOffered,
    NotListening,
}

/// `GET /api/ui/conversations/{id}/terminals/{number}/ports/{port}`, as an
/// upgrade — one connection to a port a terminal here is listening on, for a
/// member forwarding it to its own `localhost`.
///
/// **One upgrade per connection.** The member dials this device's loopback at
/// `port` and, once that has answered, switches protocols and joins the two —
/// see [`crate::relaying::bridging::crossing`], which is the Relay's own bridge:
/// bytes crossed both ways, and whichever end goes ending both with a shutdown.
///
/// **Refused by name before anything is dialled** unless the caller may have
/// it: over the link alone, from a member that terminal is offered to,
/// for a port in the terminal's current reading — see
/// [`Terminals::forwardable`]. And a port that is in the reading but whose
/// server went between the read and the dial is refused too, rather than
/// answered with a socket that would carry nothing.
pub(crate) async fn connect(
    State(state): State<AppState>,
    Path((id, number, port)): Path<(String, String, String)>,
    over_the_link: Option<Extension<OverTheLink>>,
    caller: Option<Extension<ConnectInfo<Caller>>>,
    mut request: axum::extract::Request,
) -> HttpResponse {
    if over_the_link.is_none() {
        return crate::ui::refused(
            StatusCode::FORBIDDEN,
            ApiError::new(
                "A terminal's port is connected to over the link for a device of the \
                 cluster attached to it, not for a browser on this machine.",
            ),
        );
    }

    let (Ok(id), Ok(number)) = (id.parse::<i64>(), number.parse::<i64>()) else {
        return crate::ui::no_such_terminal();
    };

    let Ok(port) = port.parse::<u16>() else {
        return not_listening(&port);
    };

    if !crate::relaying::bridging::upgrading(request.headers()) {
        return crate::ui::refused(
            StatusCode::BAD_REQUEST,
            ApiError::new(format!(
                "A connection to a terminal's port is an upgrade to {FORWARD}, and this \
                 request asked for none.",
            )),
        );
    }

    let Some(member) = calling(&state, caller).await else {
        return not_offered();
    };

    match state.terminals.forwardable(id, number, &member, port) {
        Ok(()) => {}
        Err(Unforwardable::NoSuchTerminal) => return crate::ui::no_such_terminal(),
        Err(Unforwardable::NotOffered) => return not_offered(),
        Err(Unforwardable::NotListening) => return not_listening(&port.to_string()),
    }

    let Some(taking) = request
        .extensions_mut()
        .remove::<hyper::upgrade::OnUpgrade>()
    else {
        return crate::ui::refused(
            StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::new("This connection can't be upgraded, so no port can be joined to it."),
        );
    };

    let Some(dialled) = dialled(port).await else {
        return crate::ui::refused(
            StatusCode::BAD_GATEWAY,
            ApiError::new(format!(
                "Nothing answered on port {port} here. The server in the terminal has \
                 stopped since it was read.",
            )),
        );
    };

    // A task rather than an await, for the reason the Relay's own bridge gives:
    // the caller's half is only handed over once the `101` below has been
    // written, which this return is what does.
    tokio::spawn(async move {
        match taking.await {
            Ok(upgraded) => {
                crate::relaying::bridging::crossing(
                    hyper_util::rt::TokioIo::new(upgraded),
                    dialled,
                )
                .await;
            }
            Err(why) => {
                tracing::debug!(
                    %why,
                    "a member's half of a forwarded connection could not be taken, so \
                     the port's is let go of",
                );
            }
        }
    });

    (
        StatusCode::SWITCHING_PROTOCOLS,
        [
            (axum::http::header::CONNECTION, "upgrade"),
            (axum::http::header::UPGRADE, FORWARD),
        ],
    )
        .into_response()
}

/// A connection to `port` on this device's loopback, IPv4 first and IPv6 after —
/// a server in a terminal may have bound either, and the reading does not say
/// which. `None` where neither answered.
async fn dialled(port: u16) -> Option<tokio::net::TcpStream> {
    for loopback in [
        std::net::IpAddr::from(std::net::Ipv4Addr::LOCALHOST),
        std::net::IpAddr::from(std::net::Ipv6Addr::LOCALHOST),
    ] {
        if let Ok(Ok(stream)) =
            tokio::time::timeout(DIALLING, tokio::net::TcpStream::connect((loopback, port))).await
        {
            return Some(stream);
        }
    }

    None
}

/// The refusal for a caller the terminal it named is not offered to.
fn not_offered() -> HttpResponse {
    crate::ui::refused(
        StatusCode::FORBIDDEN,
        ApiError::new(
            "A terminal's ports are connected to only for a device that has attached it.",
        ),
    )
}

/// And for a port the terminal is not listening on, as the reading stands.
fn not_listening(port: &str) -> HttpResponse {
    crate::ui::refused(
        StatusCode::NOT_FOUND,
        ApiError::new(format!("The terminal isn't listening on port {port}.",)),
    )
}

/// Which member of the cluster is on the far end of a request over the link, by
/// its Device Id — off the certificate its connection was made with.
///
/// `None` where there is no saying: no connection to read a certificate off,
/// which is a namespace stood up in process, or a certificate the membership no
/// longer holds, which is an unlink between the gate and here.
async fn calling(
    state: &AppState,
    caller: Option<Extension<ConnectInfo<Caller>>>,
) -> Option<String> {
    let presented = caller?.0.0.fingerprint()?;

    match state
        .devices
        .as_ref()?
        .membership()
        .presenting(&presented)
        .await
    {
        Ok(member) => member.map(|member| member.device),
        Err(why) => {
            tracing::error!(%why, "the member attached to a terminal could not be read");
            None
        }
    }
}

/// Whether the human has been asked about a busy shell and said to go ahead.
///
/// `?asked=true` on the close, and nothing at all on the first press — which is
/// what makes asking the default rather than something a careless caller has to
/// remember to want. Read off the query rather than a body because a delete
/// carries none.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct Asked {
    /// Said by the press that comes back after the confirm. Absent is no, and
    /// so is a value that is not a yes.
    asked: Option<bool>,
}

/// `DELETE /api/ui/conversations/{id}/terminals/{n}` — close one, which is what
/// the × at the end of its tab asks for.
///
/// The shell is hung up and then killed where it lingers, and the terminal comes
/// off the register — after which every watcher's socket closes under them,
/// exactly as a shell that exited by itself closes them. Which is how the tab
/// goes: the pane hears one thing about a terminal ending, whichever end asked
/// for it.
///
/// Answered once it has, rather than once it has been asked for, so that a
/// Conversation closed the moment after a tab was is a Worktree with nothing
/// standing in it.
///
/// **And refused while somebody is working in it**, until the press comes back
/// saying they were asked: a shell with something other than itself in the
/// foreground answers [`TerminalClosed::Busy`] and goes on running, and
/// `?asked=true` is the human having said yes to the card the pane drew
/// (ADR 0019, *Tabs and groups*). A platform that cannot tell reads busy, so
/// every close there asks — see [`busy`].
///
/// Nothing else is refused for. A number nothing is holding is a shell that has
/// already ended, which is a close that has already happened — and a
/// Conversation this server never opened one for is the same answer for the same
/// reason.
pub(crate) async fn close(
    State(state): State<AppState>,
    Path((id, number)): Path<(String, String)>,
    Query(asked): Query<Asked>,
) -> HttpResponse {
    // Read as permissively as the attach above, and for the same reason: a pair
    // of ids that name no numbers name no terminal.
    let (Ok(id), Ok(number)) = (id.parse::<i64>(), number.parse::<i64>()) else {
        return Json(TerminalClosed::Closed).into_response();
    };

    Json(
        state
            .terminals
            .end(id, number, asked.asked == Some(true))
            .await,
    )
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A terminal being opened is counted as running until it is on the
    /// register or has failed, so a Clear refused over it names it.
    #[test]
    fn a_terminal_being_opened_is_counted_as_running() {
        let terminals = Terminals::new();

        assert_eq!(terminals.running(), 0);

        let opening = terminals.opening();

        assert_eq!(terminals.running(), 1);

        drop(opening);

        assert_eq!(terminals.running(), 0);
    }

    /// **What a terminal killed for passing the ceiling says on its own
    /// Screen**: what happened to the shell, and the figure it passed
    /// (ADR-0032).
    ///
    /// A terminal is bounded the way a session is, and it is the one place a
    /// human is watching when it happens — so this is the sentence that keeps a
    /// tab from simply going. It is screen copy, held to `docs/copy.md` the way
    /// the Notice about a session is: no em-dash, the vocabulary lowercase, and
    /// none of the words a kill is told from.
    #[test]
    fn a_terminal_killed_for_its_memory_says_so_and_names_the_figure() {
        let said = ran_out_of_memory(8 * 1024 * 1024 * 1024);

        assert!(
            said.contains("This terminal ran out of memory and the kernel ended it."),
            "what happened to the shell: {said:?}",
        );
        assert!(
            said.contains("memory ceiling of 8 GB"),
            "and the figure it passed, in the figure everything written about the \
             ceiling uses: {said:?}",
        );
        assert!(
            said.starts_with("\r\n\r\n") && said.ends_with("\r\n"),
            "on lines of its own, wherever the shell's last byte left the cursor, \
             and in the line endings a terminal reads: {said:?}",
        );
        assert!(!said.contains('—'), "no em-dash on a screen: {said:?}");
        assert!(
            !said.contains("OOM") && !said.contains("crash") && !said.contains("Memory"),
            "and none of the words this one is told from, with the vocabulary \
             lowercase there being nothing on a screen to point at: {said:?}",
        );

        // And the device's own figure rather than the default, the ceiling
        // travelling from the cgroup the shell ran in.
        assert!(ran_out_of_memory(512 * 1024 * 1024).contains("ceiling of 512 MB"));
    }

    /// A retyped Preview's shell is sent back to the root where it stands
    /// elsewhere or cannot be read, and left alone at the root — a trailing
    /// separator being no move.
    #[test]
    fn a_retype_goes_home_only_from_somewhere_else() {
        use std::path::Path;

        let root = Path::new("/work/tree");

        assert_eq!(homeward(Some(Path::new("/work/tree")), root), None);
        assert_eq!(homeward(Some(Path::new("/work/tree/")), root), None);
        assert_eq!(
            homeward(Some(Path::new("/work/tree/web")), root).as_deref(),
            Some("cd '/work/tree'"),
        );
        assert_eq!(homeward(None, root).as_deref(), Some("cd '/work/tree'"));
    }

    /// A root recorded through a symlink is the root the kernel reports with
    /// the link resolved, so a shell standing there is not sent back to it.
    #[cfg(unix)]
    #[test]
    fn a_root_reached_through_a_symlink_is_still_the_root() {
        let held = tempfile::tempdir().unwrap();
        let real = held.path().join("real");
        std::fs::create_dir_all(real.join("web")).unwrap();
        let linked = held.path().join("linked");
        std::os::unix::fs::symlink(&real, &linked).unwrap();

        let resolved = std::fs::canonicalize(&real).unwrap();

        assert_eq!(homeward(Some(&resolved), &linked), None);
        assert_eq!(
            homeward(Some(&resolved.join("web")), &linked),
            Some(format!("cd '{}'", linked.display())),
            "and one standing off it is sent back by the path as recorded",
        );
    }
}

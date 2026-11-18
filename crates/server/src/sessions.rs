//! The sessions a Conversation's work is actually done by: an agent running
//! inside its sandbox, and everything it prints on its way to the Timeline.
//!
//! The technique is roadrunner's `session.ts`, and only the technique — that is
//! TypeScript on Bun and this is Rust, so nothing is carried over but the shape
//! and the reasons for it. The session runs on a pseudo-terminal of its own,
//! because claude needs a terminal to behave like itself. Verkstead opens the
//! pair and hands the sandbox the far end as its stdin, stdout and stderr — see
//! [`crate::terminal`] — and relays what arrives at this one, kept whole and
//! summarised.
//!
//! One terminal and nothing beside it. The sandbox's own complaints come back
//! among what the session printed rather than on a pipe of their own, in the
//! order they happened, which is what a real terminal does: a sandbox that
//! refuses to start says so in the Capture of the session that failed.
//!
//! The session is interactive and never `-p`: it idles when it has nothing to
//! do, which is what a blocking ask depends on (ADR 0001 in tobico-skills).
//!
//! **And one session is not a session of its own**: the one launched for a
//! Conversation that has just been moved onto this device carries on the
//! conversation the agent was having on the other machine, where its harness has
//! a resume of its own and the log the memory sync brought over is really here
//! (ADR-0020, *Transfer*). Which is the same launch throughout but for three
//! things — the line says *resume* where it would have said the session's name,
//! the prompt is the note and nothing else, and the Transcript opens at the end
//! of what crossed. See [`continuing`], where the decision is made and where each
//! way of answering no leaves Verkstead's own Resume exactly as it was — and
//! [`crate::carrying`], which is what both answers are said with, the human having
//! pressed one thing and being able to see two outcomes from it. The one answer
//! that is not [`continuing`]'s is the harness refusing a resume it was given,
//! which is read off the ending instead — see [`Resuming`].
//!
//! Whether a session is running is held here and nowhere else. A running session
//! is a process, and no table can hold one — a restarted server has no sessions
//! at all, and that is exactly what a Conversation should then say rather than
//! reading back a live one out of a database.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use anyhow::Result;
use sqlx::SqlitePool;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use verkstead_schema::Nudge;

use crate::attachments::Attachments;
use crate::build_cache::BuildCache;
use crate::capture::{Reading, Told};
use crate::handoffs::Handoffs;
use crate::nudge::Nudges;
use crate::platform::Platform;
use crate::runner::Pace;
use crate::sandbox::account;
use crate::sandbox::ceiling::Ceiling;
use crate::sandbox::outliving;
use crate::sandbox::{self, Executable, Homes, Reachable, Sandbox, SandboxConfig, under_dev_shell};
use crate::screen::Live;
use crate::settings::Settings;
use crate::skills::{self, Skills};
use crate::store;
use crate::terminal::{Child, Terminal};
use crate::transcript::Tail;

/// How much of what is running on a pseudo-terminal to take off it at once.
///
/// A session's, and a Terminal's too — see [`crate::terminals`], which reads
/// its shell's output the same way and has no reason to read it in different
/// mouthfuls.
pub(crate) const CHUNK: usize = 8 * 1024;

/// How often what a session has printed reaches the store and the open pages.
///
/// A terminal application redraws many times a second, and a store written and
/// a page nudged on every one of those would be a cost that scaled with how
/// busy the agent's spinner was. Half a second is under what a human reads as a
/// delay and two orders of magnitude off what a redraw costs.
const FLUSH_EVERY: Duration = Duration::from_millis(500);

/// How long a session judged on what it prints has to print nothing before it
/// is called idle.
///
/// Short, because what it measures is a terminal rather than an agent: claude
/// repaints its spinner many times a second while it is working, so a session
/// that has printed nothing for this long is one that has stopped — sitting on
/// a Blocking Ask, or waiting for the human. Three seconds is clear
/// of the longest gap a working session leaves, and short enough that the mark
/// says so while it still matters.
///
/// Claude's, and calibrated on what claude draws. A backend that repaints a
/// full screen for ever is never silent for three seconds while it works and
/// need not be silent at all when it stops, so this says nothing about one —
/// see [`Judged`], which is where a session's backend decides how it is read.
const IDLE_AFTER: Duration = Duration::from_secs(3);

/// How a Conversation's agents are run: the home a sandbox reads the machine's
/// identity out of, where Verkstead itself is reachable from inside one, the
/// extra binds Sandbox Configuration asks for, the shared Rust build cache every
/// sandbox builds into, the skills every sandbox is given, the executable every
/// sandbox asks with, where a Conversation's handoff directory is made, where
/// the settings files are read from, and what an agent is on the command line.
///
/// Resolved once at startup and shared by every session, because each of them is
/// a fact about the machine rather than about any one Conversation — including
/// the address and the handoff root, which are scoped to a Conversation only as
/// a session is started.
///
/// The settings are a *where* rather than a *what*, and deliberately: the files
/// are read as each session is spawned, so a token the human rotates through the
/// settings page reaches the next session without the server being restarted.
#[derive(Debug, Clone)]
pub struct Agents {
    homes: Homes,
    reachable: Reachable,
    config: SandboxConfig,

    /// Where every session's Rust build goes — see [`BuildCache`]. Resolved at
    /// startup like the rest of this; whether a session gets it is the human's
    /// switch in `config.yaml`, read at every spawn.
    cache: BuildCache,

    skills: Skills,

    /// The executable every sandbox is given as `verkstead`: this server's own
    /// image — see [`Executable`].
    ///
    /// `None` where the server has none — one it could not find, or one it
    /// found and could not run — which is not a fallback to the machine's
    /// install but a session that does not start. Resolved *and probed* at
    /// startup like everything else here, so nothing is asked of the image
    /// again per spawn; which session a missing one costs is reported per
    /// session all the same, because that is the half of it startup cannot
    /// name — see [`Sessions::start`].
    verkstead: Option<Executable>,

    handoffs: Handoffs,

    /// And where the files the human attached to a Conversation are kept, which
    /// is a root under the same directory again — one directory per
    /// Conversation, read-only inside every one of its sandboxes and listed at
    /// the end of every one of its prompts. See [`crate::attachments`].
    attachments: Attachments,

    settings: Settings,

    /// Something to run where a Profile's own binary goes, or `None` to run the
    /// one its agent type names — see [`binary`].
    ///
    /// An override rather than the answer itself, and the reason is that what
    /// this module has to be able to prove is that a session's output reaches
    /// the Timeline while it is still running. Proving it against the real
    /// claude would be a test that needed an account, a network and a model's
    /// patience — so a test stands its own program where the agent goes, and
    /// everything from the sandbox outwards is the same code the server runs.
    ///
    /// One override for every type rather than one per type: what a stub stands
    /// in for is *an agent*, and which line it is handed is still its Profile's
    /// type's own — see [`Agents::argv`] — so a backend's launch line stays
    /// provable without an account and the stubs go on reading what they read.
    ///
    /// `None` in a server, which runs the binary the Profile's type names.
    agent: Option<Vec<String>>,

    /// What a TUI backend's session has on its Screen, where anything is
    /// standing where that backend's binary goes — see [`Agents::signature`],
    /// whose answer this stands in for.
    ///
    /// A field for [`Agents::agent`]'s reason. What this module has to be able
    /// to prove is that a session drawing a full screen is judged idle off the
    /// frame rather than off its silence, and the backends that draw one are
    /// exactly the ones no test can launch — so a test stands a program that
    /// draws one where the backend goes, and hands its signature in here.
    ///
    /// `None` in a server, which is every signature a backend ships with — see
    /// [`Agents::signature`], where they are kept. Claude is judged on its
    /// silence whatever this holds: three seconds is its answer, and it draws no
    /// screen to read a prompt off.
    signature: Option<Signature>,

    /// How fast the runner works the backlog these sessions are launched for.
    ///
    /// A field for the reason [`Agents::agent`] is one: what the runner has to
    /// prove is that a session is ended once its step has landed and it has gone
    /// quiet, and the grace period that makes that safe is measured in seconds —
    /// several of them, several times over, is a test that spends most of its
    /// life asleep. The pace a server runs at is [`Pace::default`] and nothing
    /// sets it otherwise.
    pace: Pace,

    /// How long a Profile's login is left waiting for its code before it is
    /// killed — see [`crate::logins`]. [`crate::logins::LIMIT`] in a server,
    /// and a field for [`Agents::pace`]'s reason: ten minutes is a test that
    /// spends ten minutes asleep.
    login_limit: Duration,

    /// Whether a press asks `claude auth status` of a Profile's account before
    /// it starts a session under it — see [`crate::logins::asked`].
    ///
    /// On for the real thing and off where something stands where every
    /// type's binary goes, for the reason [`Agents::desktop_app`] asks nothing
    /// there: what the suite stands there is a session, and most of what it
    /// stands there does not answer `auth status` at all. A test that is about
    /// the asking turns it on — see [`Agents::checking_logins`].
    checks_logins: bool,
}

impl Agents {
    /// The real thing: each Profile's own binary — see [`binary`] — under
    /// whichever account it names.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        homes: Homes,
        reachable: Reachable,
        config: SandboxConfig,
        cache: BuildCache,
        skills: Skills,
        verkstead: Option<Executable>,
        handoffs: Handoffs,
        attachments: Attachments,
        settings: Settings,
    ) -> Agents {
        Agents {
            homes,
            reachable,
            config,
            cache,
            skills,
            verkstead,
            handoffs,
            attachments,
            settings,
            agent: None,
            signature: None,
            pace: Pace::default(),
            login_limit: crate::logins::LIMIT,
            checks_logins: true,
        }
    }

    /// The same, with something else where every type's binary goes — see
    /// [`Agents::agent`].
    #[allow(clippy::too_many_arguments)]
    pub fn running(
        agent: Vec<String>,
        homes: Homes,
        reachable: Reachable,
        config: SandboxConfig,
        cache: BuildCache,
        skills: Skills,
        verkstead: Option<Executable>,
        handoffs: Handoffs,
        attachments: Attachments,
        settings: Settings,
    ) -> Agents {
        Agents {
            agent: Some(agent),
            checks_logins: false,
            ..Agents::new(
                homes,
                reachable,
                config,
                cache,
                skills,
                verkstead,
                handoffs,
                attachments,
                settings,
            )
        }
    }

    /// The same, working the backlog at `pace` — see [`Agents::pace`].
    pub fn at_pace(self, pace: Pace) -> Agents {
        Agents { pace, ..self }
    }

    /// The same, killing a login left waiting longer than `limit` — see
    /// [`Agents::login_limit`].
    pub fn logging_in_within(self, limit: Duration) -> Agents {
        Agents {
            login_limit: limit,
            ..self
        }
    }

    /// The same, asking the stand-in `auth status` before a press starts a
    /// session — see [`Agents::checks_logins`].
    pub fn checking_logins(self) -> Agents {
        Agents {
            checks_logins: true,
            ..self
        }
    }

    /// What a harness of `agent_type` is run as: its own binary's name, or the
    /// first word of whatever stands in for every type's — see
    /// [`Agents::agent`].
    pub(crate) fn harness(&self, agent_type: store::AgentType) -> String {
        self.agent
            .as_ref()
            .and_then(|standing| standing.first().cloned())
            .unwrap_or_else(|| binary(agent_type).to_owned())
    }

    /// And where that harness is on this machine, which is what Verkstead runs
    /// something of out here rather than inside. Two things do: the lend of an
    /// OpenCode login, which is the harness's own `auth export` and `auth
    /// import` — see [`crate::opencode`] — and the probe that reads which
    /// release the install is, which is its `--version` — see
    /// [`crate::releases`].
    ///
    /// **Whatever stands where every type's binary goes, where something
    /// does** — see [`Agents::agent`] — and taken as written where it names a
    /// path, which is what a suite stands there: a lend has to run the same
    /// program the session will. A bare name is looked for on a session's own
    /// `PATH` rather than the server's, the way every other question about an
    /// install is asked (see [`crate::onboarding::Machine::found`]).
    ///
    /// `None` is a harness this box has not got, which is a launch the
    /// dependencies step has already named — and a lend that is not tried
    /// rather than one that fails. And `None` for the four harnesses that
    /// neither lend a login nor have two lines to tell apart, which have
    /// nothing out here to run: a walk per launch to answer a question nobody
    /// asks is a walk per launch.
    ///
    /// Blocks: a `PATH` walk and a handful of `stat`s.
    pub(crate) fn harness_program(&self, agent_type: store::AgentType) -> Option<PathBuf> {
        if agent_type != store::AgentType::OpenCode {
            return None;
        }

        let harness = self.harness(agent_type);
        let named = Path::new(&harness);

        if named.components().count() > 1 {
            return Some(named.to_owned());
        }

        let platform = self.homes.platform();

        sandbox::on_the_path(
            platform,
            &harness,
            Some(&sandbox::machine_path(platform)),
            std::env::var_os("PATHEXT").as_deref(),
        )
    }

    /// Whether a press asks — see [`Agents::checks_logins`].
    pub(crate) fn checks_logins(&self) -> bool {
        self.checks_logins
    }

    /// And the home a harness asked which release it is runs against — see
    /// [`Homes::probing`] and [`crate::releases`].
    pub(crate) fn probing(&self) -> PathBuf {
        self.homes.probing()
    }

    /// How long a login is left waiting — see [`Agents::login_limit`].
    pub(crate) fn login_limit(&self) -> Duration {
        self.login_limit
    }

    /// The sandbox a Profile's login is run in, and the line that runs `words`
    /// of its harness inside it — `auth login --claudeai`, `auth status` — or
    /// `None` where there is none to build: see [`Sandbox::for_login`].
    ///
    /// The harness is whatever stands where every type's binary goes, for
    /// [`Agents::agent`]'s reason: a test stands a stub there, and the words
    /// follow it as they would follow `claude`.
    ///
    /// Blocks: the account's memory store may be made.
    pub(crate) fn logging_in(
        &self,
        profile: &store::Profile,
        words: &[&str],
    ) -> Option<(Sandbox, Vec<String>)> {
        let sandbox = Sandbox::for_login(
            profile,
            &self.homes,
            &self.skills,
            self.verkstead.as_ref()?,
            &self.settings.secrets(),
            // And the settings, for the one thing a login reads out of them: the
            // ceiling it is bounded at — see [`Sandbox::for_login`]. Read at this
            // moment the way a session's is.
            &self.settings.config(),
        )?;

        let mut argv = match &self.agent {
            Some(standing) => standing.clone(),
            None => vec![binary(profile.agent_type()).to_owned()],
        };
        argv.extend(words.iter().map(|word| (*word).to_owned()));

        Some((sandbox, argv))
    }

    /// And the boundary those ran behind, taken back once the login of
    /// `profile_id` is over — see [`crate::sandbox::login_taken_back`].
    ///
    /// Blocks.
    pub(crate) fn login_over(&self, profile_id: &str) {
        crate::sandbox::login_taken_back(&self.homes, profile_id);
    }

    /// The same, with the prompt `signature` draws where a TUI backend's own
    /// goes — see [`Agents::signature`].
    pub fn drawing(self, signature: &str) -> Agents {
        Agents {
            signature: Some(Signature::AtThePrompt(signature.to_owned())),
            ..self
        }
    }

    /// What the installation configured as Sandbox Configuration, for the
    /// settings page rather than for a session: the page draws every bind there
    /// is and says which of the two places said each one, and these are the ones
    /// it may only show — see [`crate::paths`].
    pub fn binds(&self) -> &SandboxConfig {
        &self.config
    }

    /// And the homes it hands out, for the one thing that has to be settled
    /// before a sandbox is built rather than while it is: where the mirror of a
    /// member's account goes, which is under the Data Directory these are named
    /// off — see [`crate::mirroring::account`].
    pub(crate) fn homes(&self) -> &Homes {
        &self.homes
    }

    /// The Sandbox a Conversation's work runs in, under the account `profile`
    /// names, with `argv` as it will be run inside it.
    ///
    /// Every sandboxed thing Verkstead starts in a Conversation comes through
    /// here: a session's agent, and the human's own shell in a Terminal
    /// ([ADR 0013](../../../docs/adr/0013-conversation-terminals.md)). What one
    /// gets is what the other gets — the Worktree as the working directory, the
    /// git directory, the handoff directory, the files the human attached, the
    /// build cache, the Sandbox Configuration binds, the token, the git author
    /// and a `VERKSTEAD_SERVER` scoped to this Conversation — and one builder is
    /// what keeps that true as the surface moves.
    ///
    /// `argv` comes back wrapped in `nix develop --command` where the worktree's
    /// flake provides a dev shell, which is part of the same answer: what a
    /// session is run under is what a shell in the same worktree should be run
    /// under.
    ///
    /// **This blocks.** Git is asked where the worktree's object database is,
    /// the settings files are read, the handoff directory is made, and the
    /// dev-shell question is a `nix eval` or two — so callers hand it to a
    /// blocking thread.
    ///
    /// `None` where there is nothing to build one for: a Conversation with no
    /// Worktree, a checkout git will not own, a companion in the same state, a
    /// handoff directory that could not be made, or a server with no image of
    /// its own to equip a sandbox with.
    ///
    /// `model` is the Pairing's — [`store::Pairing::runs_on`] — and it is here
    /// because one backend is told its model by the configuration a sandbox
    /// writes rather than on the line: see [`Line::model`], and
    /// [`Sandbox::for_conversation`], which is where it lands. Every other
    /// backend's sandbox is the same whatever is passed, and a terminal — which
    /// runs a shell rather than an agent — passes its Pairing's all the same,
    /// one surface being the point of this builder.
    pub(crate) fn sandboxed(
        &self,
        conversation: &store::Conversation,
        profile: &store::Profile,
        model: Option<&str>,
        argv: &[String],
    ) -> Option<(Sandbox, Vec<String>)> {
        // Read here rather than held from startup: this is the moment a
        // session's credentials and identity are decided, and it is already on
        // a blocking thread because git is asked about the worktree below.
        let secrets = self.settings.secrets();
        let config = self.settings.config();

        // The local account of Verkstead's own that everything behind a
        // boundary on this platform runs as — a session, and the compile server
        // below. Both halves off files rather than off the machine, and read
        // here for the reason [`Sandbox::for_conversation`] reads them at every
        // spawn: an account made an hour after the server started is one the
        // next session runs as.
        let session_account = (self.homes.platform() == Platform::Windows).then(|| {
            account::Logon::of(
                self.homes.session_account(),
                secrets.session_account_password().unwrap_or_default(),
            )
        });

        // And the directories the languages this session is set up for are to
        // be opened onto, made before the sandbox that binds them is described
        // — see [`BuildCache::opening`]. Here rather than at startup alone for
        // the reason the server below is: a descriptor is read at this moment,
        // so one an installer hand-edited in an hour ago names a directory
        // startup never heard of, and a bind of a path that is not there is a
        // session that will not start.
        self.cache.opening(&config);

        // And the one sccache server this machine compiles through, up before
        // whatever will reach for it — see [`BuildCache::compiling`]. Here
        // rather than at startup, and asked of every session rather than of the
        // Repo: what decides is whether a language naming the sccache capability
        // is switched on, because the session is handed the wrapper variable
        // whatever its checkout holds and a client with no server of Verkstead's
        // to reach starts one inside its own sandbox. Every time rather than
        // once, because the switch, the size and whether the server is still
        // alive are all read at this moment.
        //
        // And the hold that comes back is this launch's, carried by the sandbox
        // into what its rendering leaves to see to, which is held until the
        // process has been reaped: the Compile Server is not started again for
        // a new Worktree while it is — see [`crate::build_cache::Compiles`].
        let compiles = self.cache.compiling(&config, session_account.as_ref());

        let sandbox = Sandbox::for_conversation(
            conversation,
            profile,
            model,
            &self.homes,
            &self.reachable,
            &self.skills,
            self.verkstead.as_ref()?,
            &self.handoffs,
            &self.attachments,
            &secrets,
            &config,
            &self.cache,
            self.config.binds(),
        )?
        .compiling_through(compiles);

        // And the harness on this machine that lends an OpenCode account's
        // login into a root of its own: the login is rows in a store rather
        // than a file, so it goes in through the harness itself — see
        // [`Sandbox::lending_through`] and [`crate::opencode`]. Nothing for
        // every other Profile, and nothing where the harness is not on this box
        // at all, which is a launch the dependencies step has already named.
        let sandbox = match self.harness_program(profile.agent_type()) {
            Some(program) => sandbox.lending_through(program),
            None => sandbox,
        };

        let worktree = conversation.worktree.clone()?;

        Some((
            sandbox,
            under_dev_shell(self.homes.platform(), &worktree, argv),
        ))
    }

    /// The Claude Code **desktop app** standing where a Profile of `agent_type`
    /// would find its harness, and `None` for every other answer a name has —
    /// see [`sandbox::desktop_app`], which is the shape it is recognised by and
    /// is reads rather than a run.
    ///
    /// **Asked before a session is started rather than read off one that
    /// stopped.** The desktop app is a real program that really runs: a session
    /// launched on it printed nothing, exited, and left a Timeline row saying
    /// nothing whatever and a log saying no more. So the launch is refused with
    /// the file named, the way one with no sandbox to run in is — see
    /// [`Sessions::start`], which is where that is said.
    ///
    /// **Nothing at all where something stands where every type's binary
    /// goes** — see [`Agents::agent`]. What the suite puts there is an agent by
    /// construction, and asking the machine about the name it stands in for
    /// would be asking about a program that is not the one being run.
    ///
    /// Blocks: a `PATH` walk and a handful of `stat`s.
    fn desktop_app(&self, agent_type: store::AgentType) -> Option<PathBuf> {
        if self.agent.is_some() {
            return None;
        }

        let platform = self.homes.platform();

        match sandbox::standing(
            platform,
            binary(agent_type),
            Some(&sandbox::machine_path(platform)),
            None,
            std::env::var_os("PATHEXT").as_deref(),
            None,
        ) {
            sandbox::Standing::Desktop { at } => Some(at),
            _ => None,
        }
    }

    /// What a session of `conversation_id` under `pairing` on `prompt`, named
    /// `session`, working in `worktree`, runs.
    ///
    /// The binary is the Profile's agent type's — see [`binary`] — or whatever
    /// is standing where every type's goes, which is how a test proves this
    /// without an account.
    ///
    /// The model is the Pairing's, said on the command line rather than left to
    /// whatever the account's own settings hold: which model a session runs is
    /// the half of the choice the Profile does not make. A Conversation that
    /// chose its Profile before there was a model to choose beside it runs on
    /// the one that Profile carried — see [`store::Pairing::runs_on`]. What the
    /// flag is spelled is the backend's — see [`Line::model`]. The prompt
    /// follows it: as the one positional argument for the three backends that
    /// take it that way, and under the flag its own line names where a backend
    /// takes it flagged instead — see [`Line::prompt`].
    ///
    /// A Profile listing no models is refused when it is saved, so the flag is
    /// only ever left off for a row somebody edited by hand — and left off
    /// rather than passed empty, for the reason the name below is.
    ///
    /// **And one backend takes no model here at all**, OpenCode, whose 2.x TUI
    /// rejects every spelling of the flag: the Pairing's model is written into
    /// the configuration that session is given instead — see [`Line::model`]
    /// and [`Agents::sandboxed`]. Nothing of that is visible on this line,
    /// which is the point: a model this could not say is one said somewhere
    /// else rather than one dropped.
    ///
    /// The name comes after the prompt rather than before it, and claude reads
    /// its options on either side of the positional one. What is on the other
    /// side of that choice is everything that already reads this line: an agent
    /// is run as its model and then its Brief, and a flag pushed in between the
    /// two would move the Brief under every stub agent the test suite stands
    /// where an agent goes. Options added here go on the end, so nothing that
    /// was already there moves — which holds for every type but the one that
    /// asks for its prompt flagged, whose Brief the stub reads one place later
    /// and which is not a type the suite stands a stub in front of.
    ///
    /// `None` is a session Verkstead could not name — see [`session_name`] —
    /// and the flag is then left off entirely rather than passed empty: an agent
    /// told to run under no name at all would refuse to start, where one not
    /// told anything picks its own. A backend that takes no session id at all is
    /// told none whatever Verkstead named it — see [`Line::names_the_session`].
    ///
    /// **And in that same place, where `named` says the session is being
    /// continued rather than opened, goes the backend's resume instead** — see
    /// [`Line::resume`]. The two are mutually exclusive by construction: a
    /// session cannot be both named and resumed, so a resumed launch names none
    /// and the conversation keeps the id it already had. Which is the id
    /// `session` carries here, this launch running under the name of the session
    /// it is carrying on from.
    ///
    /// Last of all comes the tail the backend itself needs — see [`Line::tail`]
    /// — which with the two above is the whole of what reads differently for one
    /// agent type than for another.
    ///
    /// **And on one platform the prompt is not on the line at all.** Windows
    /// caps a command line at 32,767 characters and an implementing session's
    /// prompt carries the whole handoff document inlined, so there the prompt is
    /// written into the Conversation's handoff directory and what goes in its
    /// place is one line naming the file — see [`Handoffs::wrote_prompt`].
    /// *Always* there rather than only where it would not fit, so a Windows
    /// session has one shape rather than two and nothing turns on a length
    /// nobody measured; and only there, because nothing on the other two
    /// platforms is the worse for the argument.
    ///
    /// The choice is off [`Platform`] as a value rather than a `cfg!`, for the
    /// reason every other choice here is: the arm this machine will never run
    /// is still an arm a test on it can ask for.
    ///
    /// `None` is a prompt that could not be written down, which is a session
    /// with nothing to be started on — the caller starts none, the way it
    /// starts none for a sandbox it could not build. Nothing else here can fail,
    /// so the platform that keeps its prompt on the line is always `Some`.
    ///
    /// **This blocks on the platform that writes the file**, which is why it is
    /// asked from the same blocking thread the sandbox is built on.
    ///
    /// `companions` is the Worktree of each Companion Repo, which only the
    /// Antigravity CLI's line says anything about — see [`line`].
    #[allow(clippy::too_many_arguments)]
    fn argv(
        &self,
        conversation_id: i64,
        pairing: &store::Pairing,
        prompt: &str,
        session: Option<&str>,
        named: Named,
        worktree: Option<&Path>,
        companions: &[PathBuf],
    ) -> Option<Vec<String>> {
        let agent_type = pairing.profile.agent_type();
        let line = line(agent_type, worktree, companions);

        let mut argv = match &self.agent {
            Some(standing) => standing.clone(),
            None => vec![binary(agent_type).to_owned()],
        };

        // Which resume this launch is, where it is one at all: `None` is every
        // ordinary launch and every backend Verkstead does not carry a conversation
        // on from. Read before anything is written, because the shape of the whole
        // line turns on it — see [`Resume`].
        let resuming = match named {
            Named::Continuing => line.resume.as_ref().zip(session),
            Named::Opening => None,
        };

        // A resume that is a subcommand is the first word after the binary, ahead
        // of the options it takes: what follows is that subcommand's line rather
        // than the ordinary one.
        if let Some((Resume::Subcommand { word, .. }, _)) = resuming {
            argv.push((*word).to_owned());
        }

        // The model, where this backend takes one on its line at all: a
        // backend that does not is told it in the configuration written for
        // the session instead — see [`Line::model`].
        if let (Some(flag), Some(model)) = (line.model, pairing.runs_on()) {
            argv.push(flag.to_owned());
            argv.push(model.to_owned());
        }

        // And the session it is resuming, where that subcommand takes it as the
        // positional in front of the prompt. Here rather than in the one slot
        // below, because a positional's place on the line is the whole of what
        // says which argument it is.
        if let Some((Resume::Subcommand { .. }, session)) = resuming {
            argv.push(session.to_owned());
        }

        if let Some(flag) = line.prompt {
            argv.push(flag.to_owned());
        }

        argv.push(match self.homes.platform() {
            Platform::Windows => self.handoffs.wrote_prompt(
                conversation_id,
                self.homes.for_conversation(conversation_id).handoffs(),
                prompt,
            )?,
            Platform::Linux | Platform::MacOs => prompt.to_owned(),
        });

        // The session's name, or the resume that stands in its place: one slot,
        // because a session cannot be both named and resumed. A launch that is
        // continuing a conversation is told to resume the name it carries, and a
        // launch opening one is told to run under it. The subcommand shape has
        // said both of its halves already, and says neither again.
        match resuming {
            Some((Resume::Flag(flag), session)) => {
                argv.push((*flag).to_owned());
                argv.push(session.to_owned());
            }

            Some((Resume::Subcommand { .. }, _)) => {}

            // Either an ordinary launch, which names the session it is opening, or
            // a continuation with no resume to say — and that one is told nothing
            // at all: the name belongs to a session it is not opening.
            None => {
                if let (Named::Opening, Some(session)) =
                    (named, session.filter(|_| line.names_the_session))
                {
                    argv.push("--session-id".to_owned());
                    argv.push(session.to_owned());
                }
            }
        }

        argv.extend(line.tail);

        // And what the continuation itself needs said, which the ordinary line has
        // no business carrying: a setting about how a resume is resolved means
        // nothing to a launch that is opening a conversation.
        if let Some((Resume::Subcommand { also, .. }, _)) = resuming {
            argv.extend(also.iter().cloned());
        }

        Some(argv)
    }

    /// What a session of `agent_type` has on its Screen that says whether it has
    /// stopped, and `None` where what says so is not a frame at all.
    ///
    /// **One constant per backend**, the same bargain the usage-limit phrase
    /// makes — see [`crate::limits`]: the wording is the backend's and it will
    /// move, so it is kept in one place and costs one edit when it does. What
    /// puts a signature that has drifted in front of the human rather than
    /// leaving a session nothing ever catches is the long-stop behind it — see
    /// [`Judged::Drawing`].
    ///
    /// Claude has none, and none rather than an unknown one: it draws inline
    /// rather than repainting a screen, so there is no frame to read a prompt
    /// off, and three seconds of silence is an answer that works. OpenCode has
    /// none either, and for the opposite reason: it says what it is doing
    /// outright — see [`crate::escapes`] — so there is nothing to read off its
    /// frames that it has not already said.
    ///
    /// Codex's is [`CODEX_AT_WORK`], Grok Build's is [`GROK_AT_WORK`] and the
    /// Antigravity CLI's is [`AGY_AT_WORK`], and all three are the same one of
    /// the two readings — see [`Signature`]. Every backend that is read off its
    /// screen has now been measured and every one of them came out that way
    /// round, so the at-the-prompt reading stands unused: what it is there for
    /// is the backend that turns out to differ, and none has. What stands where
    /// any of the three goes instead is whatever the suite handed in, which is
    /// the prompt drawn by the stub it stands where an agent goes: no backend
    /// here draws a prompt of its own, so that reading is proved against a stub
    /// rather than against an account.
    fn signature(&self, agent_type: store::AgentType) -> Option<Signature> {
        match agent_type {
            store::AgentType::Claude | store::AgentType::OpenCode => None,
            store::AgentType::Codex => Some(
                self.signature
                    .clone()
                    .unwrap_or_else(|| Signature::AtWork(CODEX_AT_WORK.to_owned())),
            ),
            store::AgentType::Grok => Some(
                self.signature
                    .clone()
                    .unwrap_or_else(|| Signature::AtWork(GROK_AT_WORK.to_owned())),
            ),
            store::AgentType::Agy => Some(
                self.signature
                    .clone()
                    .unwrap_or_else(|| Signature::AtWork(AGY_AT_WORK.to_owned())),
            ),
        }
    }

    /// And how a session of that type is judged idle — see [`Judged`].
    ///
    /// Three answers for five backends, and which one a backend gets is a fact
    /// about what it leaves behind: the state it reports where it reports one,
    /// the frame it draws where it draws one, and the silence otherwise.
    fn judged(&self, agent_type: store::AgentType) -> Judged {
        // What a backend says about itself beats what it draws, where it says
        // anything: a report is the agent's own word about its own turn, and a
        // frame is a guess at one made from the furniture around it.
        if crate::escapes::reports(agent_type) {
            return Judged::Reported {
                long_stop: self.pace.long_stop,
            };
        }

        match self.signature(agent_type) {
            Some(signature) => Judged::Drawing {
                signature,
                long_stop: self.pace.long_stop,
            },
            None => Judged::Printing,
        }
    }
}

/// The program a Profile of each agent type is run as.
///
/// The host provides them, as it provides `claude` (ADR-0011): the installer
/// puts each backend's binary on the system profile the sandbox already reads,
/// and a Profile whose binary is missing fails at session start, named in the
/// Capture of the session that could not run.
///
/// A later backend adds one arm here and nothing else, which is the whole
/// reason this is a mapping rather than a name written into the line. The type
/// comes off the Pairing's Profile, so nothing has to be plumbed through to say
/// which agent is being launched.
///
/// `const` so that the one list of the names a session is followed into can be
/// built out of it rather than write them again — see
/// [`crate::sandbox::PROGRAMS`].
pub(crate) const fn binary(agent_type: store::AgentType) -> &'static str {
    match agent_type {
        store::AgentType::Claude => "claude",
        store::AgentType::Codex => "codex",
        store::AgentType::Grok => "grok",
        store::AgentType::OpenCode => "opencode",
        store::AgentType::Agy => "agy",
    }
}

/// What a backend writes inside the Worktree it runs in, as the line of
/// `info/exclude` that keeps it out of git — see [`crate::worktrees::excluded`].
///
/// The Antigravity CLI's `.gemini/`, where agy 1.4.12 keeps its transcript of
/// the session and whatever else it files under the workspace; and nothing for
/// the four before it, which write nothing there.
fn written_in_worktree(agent_type: store::AgentType) -> Option<&'static str> {
    match agent_type {
        store::AgentType::Agy => Some(".gemini/"),
        store::AgentType::Claude
        | store::AgentType::Codex
        | store::AgentType::Grok
        | store::AgentType::OpenCode => None,
    }
}

/// The rest of a backend's launch line: how it is told its model, how it is
/// given the Brief, whether it takes the session id Verkstead named, and what
/// goes on the end.
///
/// One value rather than a mapping apiece, because they are one fact — what
/// this backend's command line looks like — and a stage that lands a backend
/// writes it once here.
struct Line {
    /// What the model is said with, and `None` where this backend takes no
    /// model on its line at all.
    ///
    /// `--model` reads as claude's own; codex and grok take `-m`.
    ///
    /// **OpenCode takes none, which is a refusal rather than a choice.**
    /// opencode 2 rejects both spellings on the TUI outright — driven against
    /// 2.3.0, which printed its help and exited — and the one subcommand that
    /// does take `--model` refuses `--auto`, which is the whole approvals
    /// bypass this launch stands on. So the model moves off the line and into
    /// the configuration Verkstead already writes for the session, under its
    /// own `model` key — see [`crate::sandbox`], and
    /// [`Agents::sandboxed`], which is where the Pairing's model is handed to
    /// it.
    model: Option<&'static str>,

    /// The flag the Brief goes under, or `None` where it is the one positional
    /// argument.
    ///
    /// The positional is what every backend up to this one takes, and opencode
    /// is the first that does not: its positional is the project to start in,
    /// and the prompt is `--prompt`. Said here rather than assumed, so that a
    /// backend taking either shape is one arm of the mapping below rather than
    /// a branch in the builder.
    prompt: Option<&'static str>,

    /// Whether the session Verkstead named is named on the line.
    ///
    /// False for a backend that takes no session id at all, whose log is
    /// therefore found rather than named — see [`crate::transcript`].
    names_the_session: bool,

    /// And the other line this same backend has: the one that **continues** a
    /// conversation instead of opening one, under the id of the session that was
    /// having it.
    ///
    /// Mutually exclusive with [`Line::names_the_session`] wherever both could
    /// be said, and that is a fact about what a session is rather than a
    /// convention: a conversation carried on keeps the id it already had, so
    /// there is nothing left to name it.
    ///
    /// And it is not always a flag — see [`Resume`]: codex's is a subcommand, and
    /// what a subcommand changes is the shape of the whole line rather than what
    /// is on the end of it.
    ///
    /// `None` where Verkstead does not carry a conversation on from a session of
    /// this backend, which is now no backend at all: all five have a resume, and
    /// what separated them was never that but whether Verkstead knew the id to
    /// resume by and whether their store had to be put right first. It stays an
    /// `Option` because a sixth backend lands here before either of those is
    /// answered for it, and until they are a launch under it opens a session of
    /// its own, which is Verkstead's own Resume and nothing lost.
    resume: Option<Resume>,

    /// The flags and configuration overrides that go last, after the prompt.
    ///
    /// Owned rather than borrowed, because the trust pre-seed below names the
    /// Worktree this session is being launched in.
    tail: Vec<String>,
}

/// How a backend is told to carry a conversation on rather than open one — see
/// [`Line::resume`].
///
/// **Two shapes rather than one spelling**, because the backends do not agree on
/// what a resume *is*. For three of them it is another option on the same line,
/// and the id goes where the id would have gone. For codex it is a subcommand:
/// the line is `codex resume <session-id> <prompt>`, so the word comes ahead of
/// everything the ordinary line says and the id is a positional in front of the
/// prompt rather than a value after a flag.
///
/// What does *not* change with the shape is the rest of the line. A resumed
/// session is the same session under the same account in the same Worktree, so the
/// model, the approval bypass and every configuration override the ordinary line
/// carries come across onto the subcommand — a resume that dropped them would come
/// up logged out and sitting on a trust prompt.
enum Resume {
    /// A flag and the id, written where the session id it is mutually exclusive
    /// with would have gone. Claude's and Grok Build's, both spelled `--resume`,
    /// and OpenCode's, spelled `--session`.
    Flag(&'static str),

    /// A subcommand and the id, written in front of the line rather than on the
    /// end of it. Codex's.
    Subcommand {
        /// The word itself, straight after the binary.
        word: &'static str,

        /// And what the continuation needs said that the ordinary line does not,
        /// which goes on the end with the tail.
        ///
        /// Here rather than in [`Line::tail`] because it is about resuming: a
        /// launch opening a conversation would be carrying a setting for a
        /// question it is not asking.
        also: Vec<String>,
    },
}

/// Whether the session Verkstead named is one this launch is **opening** or one
/// it is **continuing** — see [`Line::resume`], which is what a continuation is
/// said with.
///
/// A value rather than an `Option` of the id, because the id is the same either
/// way: what differs is whether the harness is being told to start a conversation
/// under that name or to pick up the one already under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    /// A conversation of its own, under a name Verkstead has just chosen. Every
    /// launch but the one after an arrival.
    Opening,

    /// The conversation an earlier session of this Conversation was having,
    /// under the name that session ran under — which is what a Conversation that
    /// has just been moved onto this device is started with (ADR-0020,
    /// *Transfer*).
    Continuing,
}

/// Which line `agent_type` takes, for a session working in `worktree` beside
/// the Worktrees of its Companion Repos, `companions`.
///
/// **Every backend is launched with its approval bypass on.** Running
/// unattended is what Verkstead promises rather than something the account's
/// own configuration is trusted to have been left holding: a session that
/// stopped to ask for approval would be asking it in front of nobody, with the
/// whole backlog behind it waiting on an answer that is not coming. What stops
/// a session doing harm is the Sandbox, which this does not touch and which is
/// still the boundary — and codex's own sandbox is off rather than nested,
/// because it will not start inside bwrap and bwrap is already the boundary.
///
/// Codex and grok both draw a full-screen TUI, and `--no-alt-screen` keeps each
/// drawing inline instead: the Capture and the Screen are the record of what a
/// session did, and an alternate screen is a record that is thrown away as the
/// program leaves it.
///
/// **opencode has no such flag and takes the alternate screen**, which is a
/// finding rather than an oversight (ADR-0011): its Screen reads either way,
/// since the screen model tracks which buffer is in front, and what its Capture
/// then replays to is the farewell banner opencode leaves on the ordinary
/// buffer as it exits rather than anything the session did. The record this
/// backend is read back from is its session store, which is what the Timeline
/// draws from. `opencode mini` — the minimal interface, a subcommand of its own
/// on 2.x — is what to reach for the day the Capture has to be that record
/// instead, and it costs the approvals bypass to get there: 2.3.0's `mini`
/// takes `--model`, `--prompt` and `--session` and no `--auto`.
///
/// **And every one of the four is a backend Verkstead continues a conversation
/// on.** Claude's resume is `--resume <session-id>`, written where the session id it
/// is mutually exclusive with would have gone — after the prompt, which stays
/// exactly where it already is, and which claude takes alongside the flag as the
/// first message of the conversation it picks up (checked against claude 2.1.278:
/// the log it resumed carries the prompt as its own last one, under the same session
/// id and in the same file). A session id it holds no log for is refused by name
/// rather than opened, which is why the log is proved to be there before the line is
/// built at all — see [`crate::transcript::carried`].
///
/// **Grok Build's is the same shape under the same spelling**, and the exclusion is
/// the backend's own rather than Verkstead's reading of it: grok 1.0.34 says of
/// `--session-id` that it names a **new** conversation, that it must not already
/// exist, and that with `--resume` it is only valid alongside `--fork-session` —
/// which a conversation carried on is the opposite of. So `--resume <session-id>`
/// stands where the name would have been, the prompt stays positional, and a
/// UUID-shaped value is always read as an id rather than matched against session
/// titles. Its log is proved to be there for Claude's reason and one more: grok
/// resolves a resume against the directory it was started in, so the log has to have
/// been moved under this device's own name for this Worktree first — see
/// [`crate::transcript::relocated`], and the one left on [`Line::resume`]'s `None`.
///
/// **Codex's is a subcommand rather than a flag**, which is the one line in this
/// table whose shape changes rather than growing an argument: `codex resume
/// <session-id> <prompt>`, the word straight after the binary and both of the
/// others its positionals (codex 0.155.1's own help, and driven to prove it). The
/// model flag and every override the ordinary line carries come across onto it —
/// a resume without them comes up logged out and sitting on the trust prompt —
/// and one more goes on that the ordinary line has no business with:
/// [`CODEX_RESUME_CWD`].
///
/// **And nothing of codex's store has to be put right, which is why it is asked
/// this way.** Codex files its rollouts by the date they were written rather than
/// by the directory they were written in, so what the memory sync carries lands at
/// the same relative path it left. A resume by an explicit id is resolved against
/// the whole store and not against the directory codex was started in — driven
/// against 0.155.1, which resumed a rollout recording a directory that machine
/// never had — so where Grok needs its log moved, Codex needs nothing moved at
/// all. Which is the answer worth having: the relocation writes into somebody
/// else's store, and this does not.
///
/// **What it has instead is a prompt about which directory to resume in.** Where a
/// rollout records a directory other than the one codex is started in — which a
/// carried one always does — 0.155.1 asks the human to choose between them, and a
/// session stopped at a prompt is a run waiting on nobody. [`CODEX_RESUME_CWD`] is
/// that choice made: this device's Worktree, which is where the work now is.
///
/// **Its id is the one Verkstead did not pick.** Codex takes no session id at
/// launch, so what goes after the subcommand is the id the rollout gives itself —
/// read out of the log as the Transcript search finds it and written onto the
/// record there, which is what leaves a device that never ran the session able to
/// resume it. See [`crate::transcript::names_itself`] and
/// [`crate::transcript::in_the_store`].
///
/// **Grok Build is the one backend after Claude that takes the session id.** It
/// takes it under the spelling [`Agents::argv`] writes, it insists on a valid
/// UUID and it refuses one it already has a session for — all three of which
/// Verkstead's own names satisfy, being version-4 UUIDs drawn fresh per session.
/// So its log is named at launch rather than found afterwards, which is
/// Claude's shape and the opposite of Codex's. Its own sandbox is off for the
/// reason codex's is, and nothing about its account is said on the line: grok
/// reads its whole configuration out of the home the Profile named.
///
/// **What its account needs is said on the line rather than written into it.**
/// Codex takes `-c key=value` overrides, which is how the home is configured
/// without Verkstead writing into a directory that belongs to the human's
/// account: the credential store file-backed, since there is no keyring inside
/// the sandbox and a login that reached for one would find nothing; and the
/// Worktree pre-seeded as trusted, since some versions still put the trust
/// prompt up despite the bypass and a session stopped at a prompt is a run
/// waiting on nobody.
///
/// **OpenCode's is the shortest line here, and it carries no model at all.**
/// The Brief under `--prompt`, `--auto` for the approvals, where the other
/// three backends' bypasses sit, and `--standalone` in front of it.
/// `--prompt` submits rather than only prefilling (measured on 2.3.0, which
/// answered the Brief with nothing typed at the terminal), so nothing is typed
/// in to start the session working. It has no sandbox of its own to
/// switch off, and it takes no session id at launch: `--session` means
/// *continue this one, or create it if it does not exist*, so a fresh name
/// would be a session opencode opened under a name Verkstead cannot find its
/// store row by — which is why its log is found rather than named, as codex's
/// is. Everything else about the account is in the directories the Profile
/// named — see [`crate::sandbox`].
///
/// **`--standalone` is what keeps a sandboxed session whole in itself.**
/// opencode 2 talks to a background service by default — one process per
/// machine, outside any sandbox, holding every session's state — so a session
/// left to the default would be reaching through the boundary for the thing
/// the boundary is around. The flag runs a private server inside the session
/// instead: opencode 2.3.0's own help, *run with a private server instead of
/// the background service*. Read off that release and driven under a
/// pseudo-terminal, which took the line whole and started the TUI on it.
///
/// **And the model is not on this line because 2.x will not take one** — see
/// [`Line::model`], which is where that is said. It goes into the
/// configuration written for the session instead, which is the one backend
/// here whose model is a file rather than an argument.
///
/// **And `--session` is its resume**, the shortest line here staying the
/// shortest: `--session <session-id>` where the name a session that took one
/// would have gone, the prompt under its own flag exactly where it already is,
/// and the approvals unchanged. Nothing is added and nothing comes
/// off — opencode has no equivalent of codex's question about which directory to
/// resume in, because it does not ask: it resumes in the directory the session's
/// own row records, which is why that row is what has to be put right. And
/// there is nothing beside the flag to branch the conversation rather than
/// carry it on: 2.3.0's `--fork` is `mini`'s alone, and the TUI's own flags do
/// not include it.
///
/// **Driven on 2.3.0, twice over.** A session ended and started again under its
/// own id came up in the same conversation — the turns before it still its
/// record, the new turn written after them under the same id and nothing
/// begun again. And one whose row had been rewritten to another directory,
/// resumed from a third, came up in the directory the row named rather than
/// either of the others. Which is the whole of what the write below is for.
///
/// **Its id is the store's own, as Codex's is.** opencode names no session on the
/// line, so what goes after the flag is the id the row in its store turned out to
/// be under — read as the records reader finds that row and written onto the
/// record there, which is what leaves a device that never ran the session able to
/// resume it. See [`crate::transcript::found_in_the_store`].
///
/// **And its store is the one that has to be written into rather than moved
/// about.** opencode keeps a row per session in one database and the memory sync
/// carries the file whole, so the row of a carried session lands still recording
/// the *sending* device's Worktree — and a resume against it would open in a
/// directory this machine has not got, the row's own directory being where
/// opencode resumes. So that one column is brought onto this device's Worktree
/// before the line is built at all, and a store this build cannot write leaves
/// the row alone and falls through to Verkstead's own Resume. See
/// [`crate::records::carried`].
///
/// **The Antigravity CLI's says what a session needs of agy's settings on the
/// line**, as a session-only `--settings` JSON that agy never saves — see
/// [`agy_settings`] — so nothing of it is written into the account (ADR-0011).
/// The model under `--model`, the Brief under `--prompt-interactive`, which
/// runs it as the first turn and stays interactive, `--dangerously-skip-
/// permissions` for the approvals, and an `--add-dir` per Companion Repo, which
/// is how agy is told a directory beyond the one it was started in is part of
/// the workspace. It takes no session id at launch, so its conversation is
/// found rather than named. Read off agy 1.4.12's own help.
///
/// **Its resume is `--conversation <id>`**, written where the session id would
/// have gone, after the Brief — which agy takes alongside it as the next turn
/// of the conversation it picks up (checked against agy 1.4.12, which appended
/// that turn to the same conversation's transcript). The id is the one its
/// summaries index gave the conversation, put on the record as the session was
/// followed — see [`crate::transcript`] — and the record is proved to be here
/// before the line is built, see [`crate::transcript::carried`].
fn line(agent_type: store::AgentType, worktree: Option<&Path>, companions: &[PathBuf]) -> Line {
    match agent_type {
        store::AgentType::Claude => Line {
            model: Some("--model"),
            prompt: None,
            names_the_session: true,
            resume: Some(Resume::Flag("--resume")),
            tail: vec!["--dangerously-skip-permissions".to_owned()],
        },
        store::AgentType::Codex => {
            let mut tail = vec![
                "--dangerously-bypass-approvals-and-sandbox".to_owned(),
                "--no-alt-screen".to_owned(),
                "-c".to_owned(),
                format!("{CODEX_CREDENTIAL_STORE}=\"file\""),
            ];

            // A session with no Worktree is one that never starts — see
            // [`Sessions::start`] — so what this leaves off is the trust of a
            // directory there is none of, rather than a prompt let through.
            //
            // The whole table rather than the one key under it, because codex
            // splits a `-c` key on every dot it finds and does not stop at the
            // quotes: a Worktree named for a Repo or a branch with a dot in it
            // — and either may have one — is a path
            // `projects."…".trust_level` addresses some other way, and the
            // session then sits on the trust prompt for ever. A table on the
            // right-hand side is read as the TOML it is.
            if let Some(worktree) = worktree {
                tail.push("-c".to_owned());
                tail.push(format!(
                    "projects={{\"{}\"={{trust_level=\"trusted\"}}}}",
                    worktree.display()
                ));
            }

            Line {
                model: Some("-m"),
                prompt: None,
                names_the_session: false,
                resume: Some(Resume::Subcommand {
                    word: "resume",
                    also: vec!["-c".to_owned(), format!("{CODEX_RESUME_CWD}=\"current\"")],
                }),
                tail,
            }
        }
        store::AgentType::Grok => Line {
            model: Some("-m"),
            prompt: None,
            names_the_session: true,
            resume: Some(Resume::Flag("--resume")),
            tail: vec![
                "--always-approve".to_owned(),
                "--sandbox".to_owned(),
                "off".to_owned(),
                "--no-alt-screen".to_owned(),
            ],
        },
        store::AgentType::OpenCode => Line {
            model: None,
            prompt: Some("--prompt"),
            names_the_session: false,
            resume: Some(Resume::Flag("--session")),
            tail: vec!["--standalone".to_owned(), "--auto".to_owned()],
        },
        store::AgentType::Agy => {
            let mut tail = vec!["--dangerously-skip-permissions".to_owned()];

            for companion in companions {
                tail.push("--add-dir".to_owned());
                tail.push(companion.display().to_string());
            }

            tail.push("--settings".to_owned());
            tail.push(agy_settings(
                worktree
                    .into_iter()
                    .chain(companions.iter().map(PathBuf::as_path)),
            ));

            Line {
                model: Some("--model"),
                prompt: Some("--prompt-interactive"),
                names_the_session: false,
                resume: Some(Resume::Flag("--conversation")),
                tail,
            }
        }
    }
}

/// The session-only settings an Antigravity CLI session is launched with, as
/// the JSON `--settings` takes: what running unattended in a Worktree needs of
/// agy, said for this session and never saved into the account.
///
/// - `toolPermission: always-proceed`, so no tool call waits on an approval
///   nobody is there to give — the setting beside the flag that says the same.
/// - `allowNonWorkspaceAccess`, because the skills a session reads and the
///   handoff it writes to are outside the Worktree.
/// - `trustedWorkspaces`, the Worktree and every companion, so none of them
///   stops the session on a question about trusting it.
/// - `altScreenMode: never`, so agy draws inline and the Capture is the record
///   of what the session did, as `--no-alt-screen` is for codex and grok.
/// - `runningLightSpeed: off`, the light agy runs along its at-work line, which
///   would repaint the Screen for nothing every few frames.
/// - `enableTerminalSandbox: false`: agy's own sandbox for its shell tool,
///   nested inside bwrap, which is already the boundary.
///
/// The mode is left as agy's default — `auto` turns that same sandbox on — and
/// effort and telemetry are left as the account has them. Key names read off
/// agy 1.4.12.
fn agy_settings<'a>(trusted: impl Iterator<Item = &'a Path>) -> String {
    serde_json::json!({
        "toolPermission": "always-proceed",
        "allowNonWorkspaceAccess": true,
        "trustedWorkspaces": trusted
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>(),
        "altScreenMode": "never",
        "runningLightSpeed": "off",
        "enableTerminalSandbox": false,
    })
    .to_string()
}

/// Where codex keeps the credentials a login writes, which inside the sandbox
/// has to be the file beside the configuration rather than a keyring.
///
/// Named because it is somebody else's spelling, the same bargain the
/// usage-limit phrase and the idle signature make: one place to edit when it
/// moves.
const CODEX_CREDENTIAL_STORE: &str = "cli_auth_credentials_store";

/// And which directory codex resumes a session **in**, which for a conversation
/// carried across a cluster is this device's rather than the one the rollout
/// records.
///
/// A rollout records the directory its session ran in, and a carried one records
/// the *sending* device's Worktree — a path that does not exist here. Codex
/// 0.155.1 puts the two side by side and asks the human to pick, which is a
/// session stopped in front of nobody; this setting is that choice made once, and
/// the choice is the directory codex was started in, which is where the work now
/// is. Its other value would resume into the path the work has left.
///
/// Said on the line rather than written into the account's configuration, for the
/// reason [`CODEX_CREDENTIAL_STORE`] is: the home belongs to the human's account.
/// And on the resume alone — see [`Resume::Subcommand`] — because an ordinary
/// launch resumes nothing.
///
/// Named for the reason the spelling above it is, and it is the same bargain: the
/// key is codex's and it will move, and moving it costs one edit here.
const CODEX_RESUME_CWD: &str = "tui.resume_cwd";

/// What codex has on its Screen while it is working, and nothing of what it has
/// there when it is waiting for a human — see [`Signature::AtWork`].
///
/// Read off codex 0.149.0 rather than guessed at, and the reading is the whole
/// reason this backend's answer is an at-work line rather than a prompt: the
/// frame codex leaves when its turn is over and the frame it draws mid-turn are
/// the same screen but for this one line. The composer, its placeholder — `Ask
/// Codex to do anything` — and the bar under it stand in both, so none of them
/// says anything about whether the session has stopped.
///
/// The fragment rather than the whole line, because the rest of it moves while
/// this does not: the spinner glyph in front changes every frame, and the
/// seconds count up.
///
/// Named for the same reason the spelling above is, and it is the same bargain
/// the usage-limit phrase makes: the wording is codex's and it will move, and
/// moving it costs one edit here.
const CODEX_AT_WORK: &str = "esc to interrupt";

/// What grok has on its Screen while it is working, and nothing of what it has
/// there when it is waiting for a human — see [`Signature::AtWork`].
///
/// Read off grok 1.0.13 driven on a hundred-column terminal rather than guessed
/// at, and it comes out where codex came out: the frame grok leaves when its
/// turn is over and the frame it draws mid-turn are the same screen but for the
/// live status line — `⠧ Responding… 5.7s … [stop]` — and this hint on the row
/// under the composer. The composer itself, its `❯`, the `grok-4.6 ·
/// always-approve` label on its border and the `Shift+Tab:mode` and
/// `Ctrl+x:shortcuts` hints beside this one stand in both, so none of them says
/// whether the session has stopped.
///
/// The hint rather than the `[stop]` chip, which goes and comes with it: the
/// hints are the row grok draws at the foot of every frame, where the status
/// line is there only while a turn runs, and a keybinding label is a harder
/// thing to find by accident in what the session printed than a bracketed word
/// is.
///
/// The fragment rather than the whole row, because the rest of it moves while
/// this does not: a turn that has backgrounded something adds `Ctrl+b:send to
/// bg` beside it, and the hints at rest change with what the composer is
/// offering.
///
/// Named for the same reason [`CODEX_AT_WORK`] is, and it is the same bargain
/// the usage-limit phrase makes: the wording is grok's and it will move, and
/// moving it costs one edit here.
const GROK_AT_WORK: &str = "Esc:cancel";

/// What the Antigravity CLI has on its Screen while it is working, and nothing
/// of what it has there when it is waiting for a human — see
/// [`Signature::AtWork`].
///
/// Read off agy 1.4.12, signed in and launched on the line a session is, with
/// the running light off, sampled once a second across three sessions: a reply
/// of one word, a call to an MCP server, and a shell command held for four
/// minutes as a background task. agy draws inline, but it repaints the foot of
/// what it drew — the composer between two rules and a hint row under it — and
/// that row is where the two states differ. Mid-turn its left end is this
/// label; at rest it is `? for shortcuts`. The model's name on the right of the
/// row, and the `1 task(s) · /tasks` beside it while a background task runs,
/// stand in both. The label was in every working frame and in none of the
/// resting ones, a turn that had handed its command to the background included.
///
/// **Silence would have read it too**: a resting agy sends not a byte, and a
/// working one never went a second without repainting its spinner. The label
/// rather than the silence because it is the reading every backend that
/// repaints a screen takes, and because a turn waiting on a slow model would
/// otherwise rest on a spinner nobody has promised to keep turning.
///
/// Three words, as codex's are, and a different three — `esc to cancel` against
/// `esc to interrupt` — so neither backend's constant reads the other's frame.
///
/// Named for the same reason [`CODEX_AT_WORK`] is, and it is the same bargain
/// the usage-limit phrase makes: the wording is agy's and it will move, and
/// moving it costs one edit here.
const AGY_AT_WORK: &str = "esc to cancel";

/// The sessions this server has running, by the Conversation each belongs to.
///
/// One per Conversation: a Conversation is one piece of work, and two agents in
/// one worktree would be two agents editing each other's files.
#[derive(Clone)]
pub(crate) struct Sessions {
    /// How to run one, or `None` where this server cannot run any — which is
    /// every router but the one the binary serves, and is why starting a
    /// grilling makes the worktree either way.
    agents: Option<Arc<Agents>>,

    running: Arc<Mutex<HashMap<i64, Running>>>,

    /// And the session each Conversation is *launching*, held from before its
    /// Capture exists until it is on the register above — see
    /// [`Sessions::launching`].
    ///
    /// The register cannot answer for that stretch, and there are two things
    /// that have to be answered in it. **How a session asks**: a process is
    /// running before it is written down, and a Set it sends in that window
    /// would be read as one from outside a session and waited on, on a backend
    /// whose sessions cannot wait — see [`Sessions::channel`]. And **which
    /// Event is being written into**: the Capture opens before the sandbox is
    /// built, which on the platform whose boundary is written is minutes, and
    /// an Event nothing claims is one the Timeline draws as a session that
    /// finished without saying anything — see [`Sessions::writing`].
    launching: Arc<Mutex<HashMap<i64, Launch>>>,

    /// Whose turn it is in each Conversation's Worktree — see [`Sessions::turn`].
    turns: Arc<Mutex<HashMap<i64, Arc<tokio::sync::Mutex<()>>>>>,

    /// And the runs a session stopped by signing out on a login that had
    /// already been replaced, to be started again once it has gone — see
    /// [`crate::signouts::Late`].
    late: crate::signouts::Late,

    /// And which release each harness on this machine last said it was — see
    /// [`crate::releases`]. Here beside the harnesses themselves, which is
    /// what it is a reading of: a press puts the answer down and a launch
    /// reads it off, and both have this in hand where neither has the whole of
    /// the server's state.
    releases: crate::releases::Releases,
}

/// The Worktree of one Conversation, held for as long as one thing is using it.
///
/// Dropping it is what hands it on, so it is held across the whole of a session
/// rather than taken to start one: what it is protecting is not the launching but
/// the working.
pub(crate) type Turn = tokio::sync::OwnedMutexGuard<()>;

/// What is known about a session while it is being launched, which is less than
/// the register holds and more than nothing.
#[derive(Debug, Clone, Copy)]
struct Launch {
    /// Which backend it will be, known before there is anything to launch.
    agent_type: store::AgentType,

    /// And the Timeline Event it is already being written into, from the
    /// moment the Capture is opened — `None` for the stretch before that, which
    /// is a launch with nothing to show yet.
    event_id: Option<i64>,
}

/// The note that a Conversation is launching a session, held for as long as the
/// launch takes — see [`Sessions::launching`].
///
/// A guard rather than a pair of calls, because what it is covering has three
/// ways out: a process that would not start, a Capture that could not be opened,
/// and the one that worked. Only the last of them leaves anything on the
/// register, and none of them should leave this behind.
struct Launching {
    launching: Arc<Mutex<HashMap<i64, Launch>>>,
    conversation_id: i64,
}

impl Launching {
    /// Say which Event this launch is writing into, as soon as there is one.
    ///
    /// **Which is well before there is a process.** The Capture opens ahead of
    /// the sandbox so that a launch has somewhere to say what it is doing — the
    /// boundary being written, the reason one failed — and until this was said
    /// the only thing that could name the Event was the register, which does
    /// not learn of the session until the relay is up. A whole launch apart,
    /// that left the Timeline drawing an Event being written into as a session
    /// that had finished and said nothing.
    fn printing_into(&self, event_id: i64) {
        if let Some(launch) = self
            .launching
            .lock()
            .expect("the launching registry is not poisoned")
            .get_mut(&self.conversation_id)
        {
            launch.event_id = Some(event_id);
        }
    }
}

impl Drop for Launching {
    fn drop(&mut self) {
        self.launching
            .lock()
            .expect("the launching registry is not poisoned")
            .remove(&self.conversation_id);
    }
}

/// A session that has been started, as whatever is driving it holds one.
///
/// Handed out rather than kept, because the two things a driver needs of a
/// session are things the register cannot answer: how long it has been quiet,
/// and when it is over. Both are about *this* session — a Conversation whose
/// session ended and was replaced would answer both questions about the wrong
/// one.
///
/// Handed out more than once, at that: a grilling session is started by the
/// button and driven later by whoever the human's pick arms — see
/// [`Sessions::following`] — so what a driver holds has to be a second view of
/// one session rather than the only one.
pub(crate) struct Session {
    /// The Timeline Event it is printing into.
    pub(crate) event_id: i64,

    /// Whether it has stopped, and how long ago — see [`Idle`].
    pub(crate) idle: Idle,

    /// Word that it is over, and how it ended.
    ///
    /// Sent as the last thing a relay does, and read through the *closing* of
    /// this as well as through the value arriving: a relay that panicked would
    /// drop its end without sending, and a driver waiting on a value alone would
    /// then wait on a session that had already gone. So the channel closing says
    /// *over* too — and the value, where there is one, is what says how.
    ended: watch::Receiver<Option<Ended>>,
}

/// How a session ended, as whoever was driving it hears.
///
/// The distinction a stop turns on: [`Ended::Stopped`] is a session Verkstead
/// put an end to because its step had landed, and every other variant is a
/// session that stopped without being asked to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    /// Ran to the end and exited cleanly. Which is not the same as *did the
    /// work*: an interactive agent that decides there is nothing to do exits
    /// zero, and what says the step landed is the Worktree.
    Well,

    /// Exited badly, said as what happened to it — "exited with status 1".
    Badly(String),

    /// Verkstead ended it, however it came to: it had said it was done and gone
    /// quiet since, it had asked for the work to be moved and gone quiet since,
    /// the human closed the Conversation or pressed Force stop out from under
    /// it, or the account it was spending ran out of window and the stop written
    /// for that ended it — see [`crate::limits`].
    Stopped,

    /// It is over and nothing can say how — the relay itself failed, or could not
    /// reap the process. Read as badly, because a session nothing can account for
    /// is not one to carry on from.
    Unknown,
}

impl Ended {
    /// The sentence a stop's Notice records, or `None` where the session ended
    /// the way it was meant to.
    ///
    /// One place decides what each way of ending is *called*, so the words the
    /// human reads on the Timeline and the words the log used are the same
    /// words.
    pub(crate) fn badly(&self) -> Option<String> {
        match self {
            Self::Stopped | Self::Well => None,
            Self::Badly(status) => Some(format!("The session {status}.")),
            Self::Unknown => Some("The session ended, and nothing could say how.".to_owned()),
        }
    }

    /// Whether Verkstead is what ended it.
    ///
    /// The one way of ending that never stops the run, whatever the Worktree
    /// then says. Everything else a driver sees is a session that stopped
    /// without being asked to, and the human is owed the telling about it; this
    /// is a session Verkstead meant to end, and stopping over one would either
    /// tell them driving had stopped about the thing they just stopped, or
    /// write a second stop behind one already on the record.
    ///
    /// Four ways in, and the driver treats them alike. The step landed and the
    /// session went quiet, so there is nothing to tell. The session asked for the
    /// work to be moved and its turn is over, so the work carries on at the far
    /// end and nothing here is to be launched after it — see
    /// [`crate::transfers`]. The human closed the Conversation or pressed Force
    /// stop, and the stop their press wrote is already there. Or the account ran out of window, and the stop
    /// [`crate::limits`] wrote before killing the sandbox is already there too —
    /// which is what this has to be read as for, because a driver reading it as
    /// the human's act alone would advance a run that has stopped.
    pub(crate) fn on_purpose(&self) -> bool {
        matches!(self, Self::Stopped)
    }
}

impl Session {
    /// Wait until the session is over, and say how it ended.
    pub(crate) async fn ended(&mut self) -> Ended {
        // A relay that dropped its end without sending is a relay that panicked,
        // and a session nothing can account for is exactly [`Ended::Unknown`].
        match self.ended.wait_for(Option::is_some).await {
            Ok(ended) => ended.clone().unwrap_or(Ended::Unknown),
            Err(_) => Ended::Unknown,
        }
    }
}

/// Whether a session is idle, and how long it has been.
///
/// **One judgement, read by everything that has ever asked**: the mark on the
/// sidebar and on the Conversation, every ender's grace, and Rescue — both the
/// span it waits out and the moment it proves a stir by. What makes it one
/// judgement rather than a rule per caller is that idle means different things
/// on different backends, and a caller keeping its own reading of the clock
/// would be a backend judged one way by the sidebar and another by the thing
/// that ends it. See [`Judged`].
///
/// **A Declared wait is the one thing read into it beside the backend's own
/// reading**: while one stands the session is at work, whatever it prints and
/// whatever its screen says, so every reader above takes it as at work without
/// being taught about waits. See [`Idle::waiting`] and ADR-0018.
///
/// Shared with the relay, which puts it back to now on everything that arrives.
/// That is what makes a grace period safe to end a session on: a session still
/// working is never one to end, however long it goes on for, and the work a
/// session does after its commit — a message, a summary, a push — runs to
/// completion rather than being cut off mid-sentence.
#[derive(Debug, Clone)]
pub(crate) struct Idle {
    /// How this session's backend is read — the same for the whole of its life,
    /// because it is a fact about which agent is running.
    judged: Judged,

    /// And what the relay has seen of it, which is what the judgement is made
    /// of.
    silence: Arc<Mutex<Silence>>,

    /// Word to the relay that a wait was declared or cleared: the one change to
    /// the judgement that nothing arriving on the terminal carries.
    rejudged: Arc<tokio::sync::Notify>,
}

/// How a session's backend says it has stopped.
///
/// Three readings of the one terminal, and which of them a session gets is its
/// agent type's — see [`Agents::judged`], which is where each backend's answer
/// is kept.
#[derive(Debug, Clone)]
enum Judged {
    /// By what it prints: [`IDLE_AFTER`] with nothing arriving. Claude's, and
    /// the rule every session was read by before there was a second backend.
    Printing,

    /// By what it draws: this backend's signature read off the Screen, with a
    /// long byte-quiet behind it.
    ///
    /// A full-screen interface is never reliably silent — it repaints while it
    /// works and may go on repainting its prompt after it has stopped — so
    /// silence says nothing about one either way, and what does is the frame it
    /// leaves on the terminal. Which of the two things a frame can say is this
    /// backend's — see [`Signature`].
    ///
    /// **The long-stop is what a drifted signature lands in.** The wording is
    /// the backend's and will move, and a signature that no longer matches
    /// reads as a session that never stops: Rescue's precondition is idle, the
    /// ending an accepted signal earns waits on the same judgement, and no
    /// session carries a cap on its life. So a session that has printed nothing
    /// for `long_stop` is idle whatever its screen says, and what follows is the
    /// ordinary course — the session ended if it had signalled, and spoken to by
    /// the Rescue if it had not. One slow round rather than never. See
    /// [`crate::runner::Pace::long_stop`].
    Drawing {
        signature: Signature,
        long_stop: Duration,
    },

    /// By what it says: the state the session reports on its own terminal, with
    /// the same long byte-quiet behind it.
    ///
    /// OpenCode's, and the one reading that is the agent's own word rather than
    /// Verkstead's reading of its furniture — see [`crate::escapes`], where the
    /// sequence it says it in is set out. What that word is worth is settled
    /// there; what is settled here is what is made of it.
    ///
    /// **Byte-quiet until the first report arrives**, which is the same rule a
    /// backend with no signature at all is read by. A build that stops
    /// reporting, or an interface of it that never did, would otherwise be a
    /// session nothing but the long-stop ever judged — and the quiet is an
    /// answer that works, Claude having been read by it alone since before
    /// there was a second backend.
    ///
    /// **And the three-second quiet stays in front of it once reports flow**,
    /// deliberately, which is the same bargain [`Signature::AtWork`] makes: the
    /// report says the agent believes its turn is over, and the quiet says the
    /// screen it was drawing has settled. A turn that ends and goes straight on
    /// is a report of `working` again inside the three seconds, and nothing
    /// above ever saw the session stop.
    Reported { long_stop: Duration },
}

impl Judged {
    /// How this reading turns a session's own word into a moment, and the
    /// long-stop behind it — and `None` where the silence is the whole of the
    /// judgement and there is no word to turn.
    ///
    /// One answer for the two readings that have one, because what the clock
    /// below does with them is the same: a session is at rest once what it says
    /// says so and [`Settled`] is satisfied, or once it has printed nothing for
    /// `long_stop` whatever it says.
    fn settling(&self) -> Option<(Settled, Duration)> {
        match self {
            Judged::Printing => None,
            Judged::Drawing {
                signature,
                long_stop,
            } => Some((signature.settles(), *long_stop)),
            Judged::Reported { long_stop } => Some((Settled::OnceQuiet, *long_stop)),
        }
    }
}

/// The one line a backend draws that says whether it has stopped, and which of
/// the two things it says.
///
/// A backend is read either way round, and which way is a fact about what it
/// draws rather than a choice:
///
/// - one that draws a prompt of its own when it is waiting says so by that line
///   *standing*, and
/// - one whose waiting frame is indistinguishable from its working frame says so
///   by its at-work line *going*.
///
/// Codex is the second, and it is the reason there are two — see
/// [`CODEX_AT_WORK`], where the frames it draws are set out.
///
/// **The two read the silence differently, and they have to.** A prompt standing
/// is a whole answer: the backend has drawn the thing it draws only when it is
/// waiting, and nothing else has to agree with it. An at-work line *gone* is
/// half of one — the line is missing from the frame before the first frame is
/// drawn, and it is missing again from every frame of a session drawing
/// something Verkstead has never seen — so the ordinary [`IDLE_AFTER`] quiet is
/// asked for beside it. That is what keeps a drifted at-work phrase from
/// stopping a session in the middle of its work: a working TUI repaints, and one
/// that is repainting is never quiet.
#[derive(Debug, Clone)]
pub(crate) enum Signature {
    /// The line this backend draws when it is sitting at its prompt: standing
    /// says the session has stopped, and it is the whole of the judgement.
    AtThePrompt(String),

    /// The line this backend draws while it is working, where it draws nothing
    /// of its own when it is waiting: gone says the session has stopped, once
    /// [`IDLE_AFTER`] of quiet says so too.
    AtWork(String),
}

impl Signature {
    /// Whether the frame on `screen` says the session has stopped.
    fn at_rest(&self, screen: &Live) -> bool {
        match self {
            Signature::AtThePrompt(line) => screen.showing(line),
            Signature::AtWork(line) => !screen.showing(line),
        }
    }

    /// Whether what this backend says about having stopped is a whole answer
    /// or half of one — see [`Settled`].
    fn settles(&self) -> Settled {
        match self {
            Signature::AtThePrompt(_) => Settled::AtOnce,
            Signature::AtWork(_) => Settled::OnceQuiet,
        }
    }
}

/// Whether a backend's own word that it has stopped settles the question on its
/// own, or wants the ordinary quiet beside it.
///
/// The arithmetic the two readings of a [`Signature`] differ by, lifted out of
/// it because a third thing is read the same way: a session's own report of its
/// state — see [`Judged::Reported`] — is half an answer for the reason an
/// at-work line gone is one, and wants the same three seconds in front of it.
#[derive(Debug, Clone, Copy)]
enum Settled {
    /// At once. The backend has said the one thing it says only when it is
    /// waiting, and nothing else has to agree with it.
    AtOnce,

    /// Once [`IDLE_AFTER`] of quiet says so too. What the backend said is
    /// equally what it was saying before it had started, and equally what it
    /// says while doing something Verkstead has never seen — so the quiet is
    /// what tells those apart from a turn that is over.
    OnceQuiet,
}

impl Settled {
    /// When a session that has said so since `at_rest` — having last printed at
    /// `printed` — is idle.
    fn settled(self, at_rest: Instant, printed: Instant) -> Instant {
        match self {
            Settled::AtOnce => at_rest,
            Settled::OnceQuiet => printed + IDLE_AFTER,
        }
    }

    /// And the moment it stopped, which is what every span of idle is measured
    /// from and what *last seen at work* answers with.
    ///
    /// When it first said so, where saying so is the whole answer — it has been
    /// sitting there since, whatever else its terminal has done. Its last byte
    /// where the quiet is asked for beside it, because a backend that says so
    /// and goes on printing was working right up to the moment it went quiet.
    fn stopped_at(self, at_rest: Instant, printed: Instant) -> Instant {
        match self {
            Settled::AtOnce => at_rest,
            Settled::OnceQuiet => printed,
        }
    }
}

/// What the clock holds: when the session last printed anything, whether that
/// was ever it saying anything rather than it starting, when the judgement
/// last turned to idle, and the wait it has declared, where it has.
#[derive(Debug)]
struct Silence {
    /// The moment it was last put back — the session's last word, or the moment
    /// it was launched where it has had none.
    at: Instant,

    /// Whether the session itself has said anything since it started.
    ///
    /// Set by what comes off the terminal and by nothing else, so a Capture
    /// Verkstead wrote a line of its own into does not read as a session that
    /// spoke — see [`Idle::said_anything`].
    spoke: bool,

    /// When the judgement last said the session had stopped, and `None` while it
    /// says the session is at work.
    ///
    /// Only ever moved by something arriving, because that is the only thing
    /// that changes what is drawn: a prompt redrawn is the same silence going
    /// on rather than a new one, so a signature already standing keeps the
    /// moment it first stood.
    ///
    /// Set from the launch under either reading that asks for the quiet beside
    /// it — see [`Settled::OnceQuiet`]: a session that has drawn nothing is a
    /// session not drawing that it is at work, and one that has reported
    /// nothing has not said it is. Which leaves the quiet as the whole of the
    /// judgement until it does, Claude's own rule standing in until the
    /// backend's own has anything to say.
    ///
    /// Never set at all under [`Judged::Printing`], where the silence itself is
    /// the judgement and [`Silence::at`] is the whole of it.
    idling_since: Option<Instant>,

    /// The Declared wait, where the session has said it is waiting on work of
    /// its own — see [`Idle::waiting`].
    ///
    /// Kept once its time has run out, until the session is next seen at work:
    /// an expired wait is what says the silence is counted from the moment it
    /// ran out rather than from the session's last word.
    wait: Option<Wait>,
}

/// A Declared wait: when it was declared, and when it runs out.
#[derive(Debug, Clone, Copy)]
struct Wait {
    declared: Instant,
    until: Instant,
}

impl Idle {
    fn started(judged: Judged) -> Idle {
        let now = Instant::now();
        let unsaid = matches!(judged.settling(), Some((Settled::OnceQuiet, _)));

        Idle {
            judged,
            silence: Arc::new(Mutex::new(Silence {
                at: now,
                spoke: false,
                idling_since: unsaid.then_some(now),
                wait: None,
            })),
            rejudged: Arc::new(tokio::sync::Notify::new()),
        }
    }

    /// The session printed, and `screen` has what it printed on it: put the
    /// clock back, and read the judgement off the frame it left — or off
    /// `said`, where this backend says what it is doing rather than drawing it.
    ///
    /// After the Screen has been fed rather than before it, which is the whole
    /// of what makes the reading exact — the frame a backend's prompt appears on
    /// is drawn by the very text this is being told about. And `said` is the
    /// last state the same text reported, where it reported any: see
    /// [`crate::escapes`], and [`relay`], which is where the two are read out
    /// of one chunk.
    fn printed(&self, screen: &Live, said: Option<crate::escapes::State>) {
        // Outside the lock, because it takes the Screen's: two locks held at
        // once are two locks that can be taken in two orders.
        let at_rest = match &self.judged {
            Judged::Printing => Some(false),
            Judged::Drawing { signature, .. } => Some(signature.at_rest(screen)),

            // Nothing on the screen says anything under this reading, and a
            // chunk that carried no report leaves the judgement exactly where
            // it was: what moves it is the session's own word, and what arrived
            // was the session going on drawing.
            Judged::Reported { .. } => said.map(crate::escapes::State::at_rest),
        };

        self.arrived(at_rest);
    }

    /// Something arrived, leaving the session at rest or not — the half of
    /// [`Idle::printed`] that is the clock's rather than the Screen's. `None`
    /// is what arrived saying neither, which leaves that half of the judgement
    /// as it stood.
    fn arrived(&self, at_rest: Option<bool>) {
        let mut silence = self.silence();

        // Whether it had gone quiet behind its wait before this arrived: stopped
        // by its backend's own reading, and stopped since the wait was declared.
        // The turn that declares a wait goes on printing for a moment, and that
        // is the declaring turn rather than the background work coming back.
        let quiet_behind = silence.wait.is_some_and(|wait| {
            self.stopped(&silence) && self.stopped_since(&silence) >= wait.declared
        });

        let now = Instant::now();

        silence.at = now;
        silence.spoke = true;

        match at_rest {
            Some(true) => {
                silence.idling_since.get_or_insert(now);
            }
            Some(false) => silence.idling_since = None,
            None => {}
        }

        // Seen at work once it would have been idle but for the wait, or at all
        // once the wait has run out: either way the wait is over, and what is
        // read from here is the backend's own judgement.
        if silence.wait.is_some() && !self.stopped(&silence) {
            let ran_out = silence.wait.is_some_and(|wait| wait.until <= now);

            if quiet_behind || ran_out {
                silence.wait = None;
            }
        }
    }

    /// The session has declared a wait on work of its own for `length`: it is
    /// at work, whatever it prints and whatever its screen says, until the
    /// length runs out or it is seen at work again after going quiet behind it.
    ///
    /// Replaces any wait already standing, which is how a wait is renewed.
    pub(crate) fn waiting(&self, length: Duration) {
        let now = Instant::now();

        self.silence().wait = Some(Wait {
            declared: now,
            until: now + length,
        });

        self.rejudged.notify_one();
    }

    /// And the wait is over, because the session said it is done.
    pub(crate) fn done_waiting(&self) {
        self.silence().wait = None;
        self.rejudged.notify_one();
    }

    /// Wait until a wait has been declared or cleared, which moves the
    /// judgement without anything arriving on the terminal — for the relay,
    /// which announces the crossings.
    async fn rejudged(&self) {
        self.rejudged.notified().await;
    }

    /// Whether the session is idle as of now.
    ///
    /// What the sidebar and the Conversation's own row are drawn from, and the
    /// mark the relay announces the crossing of.
    pub(crate) fn idling(&self) -> bool {
        let silence = self.silence();

        Self::standing(&silence).is_none() && self.stopped(&silence)
    }

    /// And how long it has been, which is what every grace is measured against.
    ///
    /// [`Duration::ZERO`] where it is not idle at all: a backend judged on its
    /// screen is at work however long it has been between frames, which is the
    /// point of judging it that way — a TUI that falls silent for a moment
    /// mid-turn would otherwise be reaped out from under its own work.
    ///
    /// Past the long-stop the whole silence counts, rather than the part of it
    /// after the long-stop: the session *was* stopped for all of it, and this is
    /// the moment Verkstead is willing to say so.
    ///
    /// Behind a wait that has run out, only the part of the silence since it
    /// ran out: the session was at work, by its own word, until then.
    pub(crate) fn for_how_long(&self) -> Duration {
        let silence = self.silence();

        if Self::standing(&silence).is_some() {
            return Duration::ZERO;
        }

        let stopped = self.stopped_for(&silence);

        match silence.wait {
            Some(wait) => stopped.min(wait.until.elapsed()),
            None => stopped,
        }
    }

    /// When it will be idle if nothing else arrives, for whoever wants to sleep
    /// until it is rather than to keep asking.
    ///
    /// A moment already past where it is idle now, which is a sleep that is over
    /// before it starts — exactly what a caller waiting for the crossing wants
    /// of a session that has already crossed.
    pub(crate) fn crossing(&self) -> Instant {
        let silence = self.silence();
        let crossing = self.crosses(&silence);

        match silence.wait {
            Some(wait) => crossing.max(wait.until),
            None => crossing,
        }
    }

    /// Whether the session itself ever printed a byte.
    ///
    /// What tells a session's own evidence from Verkstead's — see
    /// [`store::Ended::printed`], which is where the relay writes this down, and
    /// [`crate::stopping::evidence`], which reads it. A Capture is not the
    /// session's alone: Verkstead writes a line of its own into one before the
    /// agent has a terminal, on the platform whose boundary is written, so a
    /// full-looking Capture is no longer what says the session spoke.
    ///
    /// Every byte counts here, whatever the judgement makes of it: what this
    /// asks is whether the session ever got going, and a frame drawn is a
    /// session that did.
    pub(crate) fn said_anything(&self) -> bool {
        self.silence().spoke
    }

    /// When it was last seen at work, for whoever wants to know whether that was
    /// *after* something else — an answer handed to the session, a line typed
    /// into it — which is a question about the order of two moments rather than
    /// about a span. See [`crate::rescues::watched`], where a
    /// session seen working later than the stir is the proof that the stir
    /// reached it at all.
    ///
    /// The same judgement read as a moment rather than as a span, and it has to
    /// be: a byte is free on a backend that repaints, so a session's last *word*
    /// would prove nothing there.
    ///
    /// The moment it was launched, where it has done nothing yet: a session that
    /// never got going has been stopped since it started, which is exactly what
    /// this reader wants of one.
    ///
    /// Now, while a wait stands, and the moment it ran out where that is later
    /// than anything else: a waiting session is at work for as long as it is.
    pub(crate) fn since(&self) -> Instant {
        let silence = self.silence();

        match silence.wait {
            Some(_) if Self::standing(&silence).is_some() => Instant::now(),
            Some(wait) => self.stopped_since(&silence).max(wait.until),
            None => self.stopped_since(&silence),
        }
    }

    /// When the wait standing runs out, or `None` where none stands.
    fn standing(silence: &Silence) -> Option<Instant> {
        silence
            .wait
            .map(|wait| wait.until)
            .filter(|until| *until > Instant::now())
    }

    /// The backend's own judgement, with no wait in it: whether the session has
    /// stopped as of now.
    fn stopped(&self, silence: &Silence) -> bool {
        let Some((settles, long_stop)) = self.judged.settling() else {
            return silence.at.elapsed() >= IDLE_AFTER;
        };

        let settled = silence
            .idling_since
            .is_some_and(|since| settles.settled(since, silence.at) <= Instant::now());

        settled || silence.at.elapsed() >= long_stop
    }

    /// And for how long, by the same reading — see [`Idle::for_how_long`].
    fn stopped_for(&self, silence: &Silence) -> Duration {
        let Some((settles, long_stop)) = self.judged.settling() else {
            return silence.at.elapsed();
        };

        let said = silence
            .idling_since
            .filter(|since| settles.settled(*since, silence.at) <= Instant::now())
            .map(|since| settles.stopped_at(since, silence.at).elapsed())
            .unwrap_or_default();
        let printed = silence.at.elapsed();

        if printed >= long_stop {
            said.max(printed)
        } else {
            said
        }
    }

    /// And when it will have stopped — see [`Idle::crossing`].
    fn crosses(&self, silence: &Silence) -> Instant {
        let Some((settles, long_stop)) = self.judged.settling() else {
            return silence.at + IDLE_AFTER;
        };

        match silence.idling_since {
            Some(since) => settles.settled(since, silence.at),
            None => silence.at + long_stop,
        }
    }

    /// And when it was last at work — see [`Idle::since`].
    fn stopped_since(&self, silence: &Silence) -> Instant {
        let Some((settles, _)) = self.judged.settling() else {
            return silence.at;
        };

        silence
            .idling_since
            .filter(|since| settles.settled(*since, silence.at) <= Instant::now())
            .map(|since| settles.stopped_at(since, silence.at))
            .unwrap_or(silence.at)
    }

    fn silence(&self) -> std::sync::MutexGuard<'_, Silence> {
        self.silence
            .lock()
            .expect("a session's idle clock is not poisoned")
    }
}

/// A session that has been started, as its relay holds it.
///
/// The three travel together because none is any use without the others: what
/// the session says comes off the terminal, what ends the session is done to the
/// process, and the Screen is the terminal read as a grid. The terminal has to
/// outlive the process, because the last thing a session says is said on its way
/// out.
///
/// And the moment it started, which is the fourth and is only ever read once:
/// how long the session lived is a thing nothing can work out after the fact.
struct Launched {
    /// The terminal it was started on, which is where everything it prints
    /// arrives.
    ///
    /// Shared, because the relay is no longer the only thing that touches it: a
    /// watcher resizing its window resizes this, and what makes the session
    /// redraw to fit is the resize reaching the terminal it is on — see
    /// [`Live`].
    terminal: Arc<Terminal>,

    /// The sandbox around it, which is what killing it kills.
    child: Child,

    /// What it is drawing, fed the same text the Capture is written from — see
    /// [`Live`].
    screen: Live,

    /// When the process was spawned, so that how long it lived can be said once
    /// it has been reaped — see [`store::end_session`], which is where that
    /// goes.
    ///
    /// Taken at the spawn rather than at the top of the launch: a sandbox is
    /// built and a terminal opened before there is a process at all — on the
    /// platform that writes a boundary, minutes of it — and a lifetime that
    /// counted those in would say a session lived two minutes when it lived for
    /// none of them.
    spawned: Instant,
}

/// One running session, as whatever wants to stop it sees it.
struct Running {
    /// The Timeline Event its output is being written into.
    event_id: i64,

    /// Word to the relay that this session is to end. Dropped rather than sent
    /// where the session ended by itself.
    stop: oneshot::Sender<()>,

    /// The relay itself, so that ending a session can wait for it to be over
    /// rather than only ask.
    relay: JoinHandle<()>,

    /// What it is drawing, for anybody who wants to watch — see [`Live`].
    ///
    /// Held beside the session rather than under a register of its own, because
    /// it is the same fact: a Screen that is live is a session that is running,
    /// and the two would only ever be looked up together.
    screen: Live,

    /// The two halves a driver is handed, kept so that a session already running
    /// can be given one — see [`Sessions::following`].
    idle: Idle,
    ended: watch::Receiver<Option<Ended>>,

    /// Whether the process has gone, set the moment the relay reads
    /// end-of-file — see [`Sessions::alive`], which is the whole of what it is
    /// for.
    gone: Arc<AtomicBool>,

    /// Which backend it is, so that a Set it asks is stored the way that backend
    /// asks — see [`Sessions::channel`].
    agent_type: store::AgentType,

    /// How many times the Rescue has typed its line into it — see
    /// [`Sessions::spoken_to`].
    ///
    /// The count the rescue loop keeps anyway, kept here as well because the
    /// loop is a driver and a driver is not a thing a page can read. Beside the
    /// session rather than in the store, for the reason the idle clock is: it is
    /// a fact about a process this server is holding, and a server that came
    /// back up without the process has no count to keep.
    spoken_to: u32,
}

impl Running {
    /// The rescue's reading of this session, where it has gone quiet without
    /// asking: how long it has been idle, and how many times it has been told.
    ///
    /// **`None` until the Rescue has actually spoken to it**, and until it is
    /// idle past `grace` besides — which is the runner's own, see
    /// [`Pace::proposing`]. The short idle the sidebar's mark is drawn from is a
    /// different reading and a much quicker one: a session between two lines of
    /// its own output is idle by that and working by every other measure.
    ///
    /// **Spoken to first, because idle alone is not the rescue's reading of a
    /// session and reads worse than nothing.** The idle clock counts from the
    /// session's last byte and nothing resets it when a Set is answered — an
    /// answer comes back through the CLI's long poll rather than being typed,
    /// so nothing echoes — and the rescue holds off for that exact reason, up
    /// to [`Pace::waking`], until it has seen the session at work since it was
    /// last stirred. Drawn on idle alone, the condition would come up the
    /// moment the human picked and say *idle 12 min* about a session handed its
    /// answer a second ago, the twelve minutes being the human's own
    /// deliberation. The count is the register's proof that the hold-off is
    /// over: the rescue has looked at this session, decided it was sitting
    /// there, and said so — and the line it typed echoes, so the span from
    /// there on is the silence since Verkstead spoke rather than since the
    /// human did.
    ///
    /// Nothing else of the rescue's condition is asked here, because neither
    /// half of what is left is the register's. Whether anything is waiting on
    /// the human is the store's and is folded in by the caller — see
    /// `crate::ui` — and whether the work has landed is a sweep of a worktree,
    /// which is the driver's to run at its own pace rather than something a
    /// page read can afford per row. What the last of those leaves is a moment:
    /// a session that has landed its work and gone quiet wears the condition
    /// until the driver beside it ends the session, which is one poll of the
    /// runner's.
    fn parked(&self, grace: Duration) -> Option<Parked> {
        let idle_for = self.idle.for_how_long();

        (self.spoken_to > 0 && idle_for >= grace).then_some(Parked {
            idle_for,
            spoken_to: self.spoken_to,
        })
    }
}

/// A running session that has gone quiet without asking, as the page that draws
/// it sees it.
///
/// Both halves are read at the moment a page is drawn and neither is stored: the
/// idle clock is the session's own, and the count is the one the rescue keeps
/// beside it. What the words are is the viewer's — see `conditions.ts`, where
/// the same condition is said once for the card and the row alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Parked {
    /// How long it has been idle, by its backend's own judgement of idle.
    pub(crate) idle_for: Duration,

    /// And how many times the Rescue has typed its line into it, which is at
    /// least once wherever there is a [`Parked`] at all — see
    /// [`Running::parked`].
    pub(crate) spoken_to: u32,
}

impl Sessions {
    /// A server that can run sessions, under `agents`.
    ///
    /// Which is what the served router is built with: every platform it is
    /// built for has a Sandbox of its own — bubblewrap, the seatbelt, a local
    /// account and what it has been granted — so a session runs behind one
    /// wherever it runs at all.
    pub(crate) fn under(agents: Agents) -> Sessions {
        Sessions {
            agents: Some(Arc::new(agents)),
            running: Arc::new(Mutex::new(HashMap::new())),
            launching: Arc::new(Mutex::new(HashMap::new())),
            turns: Arc::new(Mutex::new(HashMap::new())),
            late: crate::signouts::Late::default(),
            releases: crate::releases::Releases::default(),
        }
    }

    /// The skills every session this server runs is given, or `None` where it
    /// runs none.
    ///
    /// Here because a prompt names them: what sends a session into a skill is
    /// the path it is told to read, and where that path is depends on where
    /// they were installed — see [`Skills::inside`]. A server with no agents
    /// has no skills to name and nothing to start, so the two are `None`
    /// together.
    pub(crate) fn skills(&self) -> Option<&Skills> {
        self.agents.as_deref().map(|agents| &agents.skills)
    }

    /// And what each harness on this machine last said its release was — see
    /// [`crate::releases`], which is what asks and what reads this.
    pub(crate) fn releases(&self) -> &crate::releases::Releases {
        &self.releases
    }

    /// How this server runs anything inside a Conversation's Sandbox, or `None`
    /// where it runs nothing at all.
    ///
    /// Here because a session is not the only thing that goes in one: a
    /// Terminal is the human's own shell in the same Sandbox, built by the same
    /// [`Agents::sandboxed`] — see [`crate::terminals`]. Held by the sessions
    /// register rather than beside it because this is what was resolved at
    /// startup and handed in, and two copies of it would be two answers about
    /// one machine.
    pub(crate) fn agents(&self) -> Option<Arc<Agents>> {
        self.agents.clone()
    }

    /// One that cannot: nothing is launched, and everything else about starting
    /// a grilling holds.
    ///
    /// Only a test stands one of these up, and what a test stands it up for is
    /// what a press leaves behind — the branch, the worktree, the record —
    /// rather than what platform it is running on.
    pub(crate) fn none() -> Sessions {
        Sessions {
            agents: None,
            running: Arc::new(Mutex::new(HashMap::new())),
            launching: Arc::new(Mutex::new(HashMap::new())),
            turns: Arc::new(Mutex::new(HashMap::new())),
            late: crate::signouts::Late::default(),
            releases: crate::releases::Releases::default(),
        }
    }

    /// Wait for this Conversation's Worktree, and take it.
    ///
    /// One agent in one Worktree, kept true by whoever is about to put one there
    /// asking first. Nothing in [`Sessions::start`] enforces it — starting a
    /// second session for a Conversation *ends the first*, which is exactly what
    /// a run relaunching a step wants and exactly what a wrap-up must never do:
    /// a red check arriving mid-review would otherwise kill the review, and the
    /// human answering the review would kill the fix session halfway through a
    /// commit.
    ///
    /// So the wrap-up's three dispatchers take turns. This is the one that waits
    /// — for the review, which nothing will start again on its behalf, and for
    /// the findings the human has just accepted, which would otherwise be work
    /// quietly dropped. The checks watcher uses [`Sessions::try_turn`] instead.
    ///
    /// The map keeps a lock per Conversation for the life of the server, which is
    /// a pointer per Conversation ever wrapped up.
    pub(crate) async fn turn(&self, conversation_id: i64) -> Turn {
        self.turn_of(conversation_id).lock_owned().await
    }

    /// Take it if it is free, and hand back nothing if somebody else has it.
    ///
    /// What a poller wants. The checks watcher looks again in half a minute
    /// anyway, and a fix session queued behind a review that takes ten minutes
    /// would be dispatched about checks nobody has looked at since.
    pub(crate) fn try_turn(&self, conversation_id: i64) -> Option<Turn> {
        self.turn_of(conversation_id).try_lock_owned().ok()
    }

    /// The lock for one Conversation, made the first time anyone asks for it.
    fn turn_of(&self, conversation_id: i64) -> Arc<tokio::sync::Mutex<()>> {
        self.turns
            .lock()
            .expect("the turns registry is not poisoned")
            .entry(conversation_id)
            .or_default()
            .clone()
    }

    /// Which Timeline Event a Conversation's running session is printing into,
    /// or `None` where it has none running.
    ///
    /// Asked per Event rather than per Conversation because that is what the
    /// answer is about: a Timeline holds every session a Conversation has ever
    /// had, and only one of them can still be talking.
    ///
    /// **Or the launch that has not reached the register yet**, for
    /// [`Sessions::channel`]'s reason one question along. A session's Capture is
    /// opened before its sandbox is built — which is where a launch says what it
    /// is doing, and on the platform whose boundary is written is minutes of it
    /// — and the register does not learn of the session until its relay is up.
    /// An Event neither of them names is one the Timeline draws as a session
    /// that finished without saying anything, which is the `0 lines` and nothing
    /// that every reading here exists to prevent. So the launch names it from
    /// the moment the Capture opens — see [`Launching::printing_into`].
    ///
    /// The register first where both have it, which is the window between the
    /// relay starting and [`Sessions::start`] returning: one Event either way,
    /// and the running session is the better answer about a running session.
    pub(crate) fn writing(&self, conversation_id: i64) -> Option<i64> {
        let running = self
            .running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .map(|running| running.event_id);

        running.or_else(|| {
            self.launching
                .lock()
                .expect("the launching registry is not poisoned")
                .get(&conversation_id)
                .and_then(|launch| launch.event_id)
        })
    }

    /// How a Conversation's running session asks: the channel its backend's
    /// agent type names — see [`store::AgentType::channel`].
    ///
    /// The register rather than the Conversation's Pairings, because what this
    /// decides is how *this* session's Set is stored and a Conversation runs its
    /// roles under Pairings that need not agree — a wrap-up's review may be on
    /// one backend and the work on another.
    ///
    /// The register **or the launch that has not reached it yet**, because a
    /// session is running before it is written down: [`Sessions::start`] spawns
    /// the process and only has it on the register once its relay is up, and an
    /// agent that asks in between would be asking from a Conversation the
    /// register says has nothing running. It is the fixture's stub that does
    /// that every time and a loaded machine that lets a real one, and the answer
    /// is wrong either way — so the backend is written down before there is a
    /// process to ask, and taken off again when the register has it. See
    /// [`Sessions::launching`].
    ///
    /// [`store::Channel::Blocking`] where neither has one, which is what a Set
    /// arriving from outside a session is: a router with no agents at all, and
    /// the human's own devices, which never post one here. It is also the safe
    /// way round — a wait opened on a Set nobody will nudge about ends when the
    /// CLI that opened it does, where a Set stored for a session that is not
    /// idling would be one nobody ever comes back for.
    pub(crate) fn channel(&self, conversation_id: i64) -> store::Channel {
        let running = self
            .running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .map(|running| running.agent_type);

        running
            .or_else(|| {
                self.launching
                    .lock()
                    .expect("the launching registry is not poisoned")
                    .get(&conversation_id)
                    .map(|launch| launch.agent_type)
            })
            .map(store::AgentType::channel)
            .unwrap_or(store::Channel::Blocking)
    }

    /// Write down that this Conversation is launching a session on `agent_type`,
    /// and hand back the note to hold while it does.
    ///
    /// Taken ahead of everything a launch does and dropped when
    /// [`Sessions::start`] returns, which is after the session is on the
    /// register — so the two answers meet rather than leaving a gap, and a
    /// launch that failed leaves nothing behind for the next Set to read.
    ///
    /// The Event it is writing into is not known yet and is said as soon as it
    /// is — see [`Launching::printing_into`].
    fn launching(&self, conversation_id: i64, agent_type: store::AgentType) -> Launching {
        self.launching
            .lock()
            .expect("the launching registry is not poisoned")
            .insert(
                conversation_id,
                Launch {
                    agent_type,
                    event_id: None,
                },
            );

        Launching {
            launching: self.launching.clone(),
            conversation_id,
        }
    }

    /// Whether a Conversation's running session has stopped — its backend's own
    /// judgement of that, see [`Idle`].
    ///
    /// `false` for a Conversation with nothing running, which is the answer
    /// that reads right wherever it is asked: idle is a thing a *running*
    /// session is, and a session that has ended is neither.
    ///
    /// Read at the moment a Conversation is drawn rather than stored, as
    /// [`Sessions::writing`] is and for the same reason — whether a process has
    /// stopped is a fact about a process. The crossing is announced as it
    /// happens too, because a session going idle is exactly when it stops
    /// producing the Nudges an open page re-reads on; see [`relay`].
    pub(crate) fn idling(&self, conversation_id: i64) -> bool {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .is_some_and(|running| running.idle.idling())
    }

    /// What a Conversation's running session is drawing, or `None` where the
    /// Event named is not one this Conversation has a session still running for.
    ///
    /// By the Event as well as by the Conversation, for the reason
    /// [`Sessions::forget`] is: a Timeline holds every session a Conversation
    /// has ever had, and a watcher who asked for one that has ended should be
    /// told so rather than handed the screen of whatever is running now.
    pub(crate) fn screen(&self, conversation_id: i64, event_id: i64) -> Option<Live> {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .filter(|running| running.event_id == event_id)
            .map(|running| running.screen.clone())
    }

    /// Whether the session named is a process that is still there.
    ///
    /// Narrower than [`Sessions::screen`], which answers about the register, and
    /// the difference between them is the whole reason this exists: a session
    /// stays on the register until its last sweep of the branch has finished,
    /// which happens well after the process it belongs to has gone. A watcher
    /// reading the final frame of a session that has just exited wants the
    /// register's answer. Anything about to *speak* to a session wants this one
    /// — see [`crate::rescues`], which would otherwise type into a terminal
    /// nothing is reading and count the silence against it.
    pub(crate) fn alive(&self, conversation_id: i64, event_id: i64) -> bool {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .filter(|running| running.event_id == event_id)
            .is_some_and(|running| !running.gone.load(Ordering::Acquire))
    }

    /// A driver's hold on the session a Conversation already has running, or
    /// `None` where it has none.
    ///
    /// What the grilling session is picked up by. It was started by the button
    /// and nothing was driving it, because until the human picks a Direction
    /// there is nothing to watch it for; the pick is what arms a driver, and by
    /// then the only place that session exists is this register.
    ///
    /// A second hold on one session rather than a transfer: the two halves it is
    /// made of — the relay's own quiet clock, and word that the relay has
    /// finished — are both shared, so a driver handed one here waits on exactly
    /// what a driver handed one at the start waits on.
    pub(crate) fn following(&self, conversation_id: i64) -> Option<Session> {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .map(|running| Session {
                event_id: running.event_id,
                idle: running.idle.clone(),
                ended: running.ended.clone(),
            })
    }

    /// Whether this Conversation has a session on its way up: one decided on and
    /// not yet on the register.
    ///
    /// **The one question about a launch that the register cannot answer.** A
    /// session is written down once its relay is up, and in front of that there
    /// is a prompt to build and a sandbox to make — on the platform whose
    /// boundary is written rather than wrapped, minutes of it. So a Conversation
    /// with nothing *running* may still be a Conversation about to have an agent
    /// in its Worktree, and something that has to know whether the Worktree is
    /// about to be busy asks this beside [`Sessions::following`].
    ///
    /// What asks is the mover: a move that ran while a session was starting
    /// would carry the work away from under it, and away from the write-back
    /// that session's ending owes the device its account was fetched from. See
    /// [`crate::transfers`].
    pub(crate) fn starting(&self, conversation_id: i64) -> bool {
        self.launching
            .lock()
            .expect("the launching registry is not poisoned")
            .contains_key(&conversation_id)
    }

    /// Which Conversations have a session running right now.
    ///
    /// The whole set at once rather than a question per Conversation, because
    /// the one thing that asks is the sidebar and the sidebar is a list: taking
    /// the lock once and reading it once is what keeps drawing a list of
    /// Conversations from being a list of lock acquisitions.
    pub(crate) fn working(&self) -> HashSet<i64> {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .keys()
            .copied()
            .collect()
    }

    /// How many sessions are running or being launched, across every
    /// Conversation — what a Clear of a language's stores is refused over.
    ///
    /// **The launching ones as well**, because a launch holds the stores from
    /// the moment its sandbox is described, and is on the register above only
    /// once its relay is up — on the platform whose boundary is written,
    /// minutes later. A count of the register alone would have a Clear refused
    /// for a launch while saying nothing was running.
    pub(crate) fn running_or_launching(&self) -> usize {
        let mut sessions = self.working();

        sessions.extend(
            self.launching
                .lock()
                .expect("the launching registry is not poisoned")
                .keys()
                .copied(),
        );

        sessions.len()
    }

    /// And which of those have stopped — [`Sessions::idling`] for the whole
    /// sidebar at once, and one lock rather than one per row for the same reason
    /// [`Sessions::working`] is.
    ///
    /// A subset of [`Sessions::working`] by construction, because both are the
    /// same register read: idle is a thing a running session is, and a
    /// Conversation with nothing in it is in neither set.
    pub(crate) fn idle(&self) -> HashSet<i64> {
        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .iter()
            .filter(|(_, running)| running.idle.idling())
            .map(|(conversation_id, _)| *conversation_id)
            .collect()
    }

    /// The rescue's reading of a Conversation's running session — see
    /// [`Running::parked`] — or `None` where it has none, or has one that is at
    /// work, not yet past the grace, or not yet spoken to.
    ///
    /// What the Conversation's own page draws the condition from, beside
    /// [`Sessions::idling`] and read the same way: a question about a process,
    /// answered as of the moment it was asked.
    pub(crate) fn parked(&self, conversation_id: i64) -> Option<Parked> {
        let grace = self.pace().proposing;

        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get(&conversation_id)
            .and_then(|running| running.parked(grace))
    }

    /// And the same for the whole sidebar at once, for the reason
    /// [`Sessions::working`] is read that way: one lock for the list rather than
    /// one per row.
    ///
    /// The Conversations with nothing sitting there are left out rather than
    /// carried as absences, which is what makes it a map: what the sidebar asks
    /// of each row is whether this one holds an answer for it.
    pub(crate) fn all_parked(&self) -> HashMap<i64, Parked> {
        let grace = self.pace().proposing;

        self.running
            .lock()
            .expect("the sessions registry is not poisoned")
            .iter()
            .filter_map(|(conversation_id, running)| {
                Some((*conversation_id, running.parked(grace)?))
            })
            .collect()
    }

    /// Count a line the Rescue has just typed into a session, so that the page
    /// can say how many times it has been spoken to.
    ///
    /// By the Event as well as by the Conversation, for the reason every other
    /// reader here is: a Timeline holds every session a Conversation has had,
    /// and a count belongs to the one that was told rather than to whatever is
    /// running now.
    ///
    /// A session that has ended in the meantime is counted against nothing,
    /// which is the same answer the rescue itself gets — see
    /// [`crate::rescues::rescue`], where a line typed into a session that is no
    /// longer there is a rescue that had nothing to rescue.
    pub(crate) fn spoken_to(&self, conversation_id: i64, event_id: i64) {
        if let Some(running) = self
            .running
            .lock()
            .expect("the sessions registry is not poisoned")
            .get_mut(&conversation_id)
            .filter(|running| running.event_id == event_id)
        {
            running.spoken_to += 1;
        }
    }

    /// Whether this server can launch an agent at all.
    ///
    /// The served router always can — see [`crate::routers_with_ui`] — so this
    /// is only ever false for a router built without [`Agents`], which is every
    /// test about something other than sessions. What such a server cannot do
    /// is take a Conversation up: nothing is driving one, nothing ever will,
    /// and there is no session for Resume to start.
    pub(crate) fn runs_sessions(&self) -> bool {
        self.agents.is_some()
    }

    /// Where a run stopped on a replaced login is sent to carry on — see
    /// [`crate::signouts::carrying_on`], the one reader.
    pub(crate) fn late(&self) -> &crate::signouts::Late {
        &self.late
    }

    /// The pace the runner works a backlog at — see [`Agents::pace`].
    ///
    /// [`Pace::default`] where this server runs no sessions at all, which is a
    /// pace nothing will ever keep: a server with no agents has no session to
    /// end.
    pub(crate) fn pace(&self) -> Pace {
        self.agents
            .as_ref()
            .map(|agents| agents.pace)
            .unwrap_or_default()
    }

    /// The environment a session of `conversation_id` would run a program in,
    /// as far as one that reads a home and a `PATH` can tell.
    ///
    /// What it is for is the one question the host cannot answer on a session's
    /// behalf: whether a `gh` extension is installed. An extension is a
    /// directory inside the home `gh` is run under, and a session's home is
    /// Verkstead's own rather than whoever started the server — so the answer
    /// has to be asked under that home or it is an answer about somebody else.
    /// See [`crate::github::Gh::extension`], which is the one caller.
    ///
    /// **Both halves are the ones a sandbox is built with** rather than read
    /// again beside it: the home is [`Homes::for_conversation`]'s, which is the
    /// directory the sandbox makes `~`, and the `PATH` is
    /// [`sandbox::machine_path`], which is the half of a session's own that a
    /// human installs anything into — the other half being Verkstead's own
    /// directory, which holds one file and is a path inside the sandbox rather
    /// than one on the host. Which is the same list the onboarding probes
    /// resolve a program on, and for the same reason.
    ///
    /// The profile's other names on the platform that has them, because there
    /// `gh` keeps its extensions under `LOCALAPPDATA` rather than under the
    /// home itself — see [`sandbox::windows_names`].
    ///
    /// **The home alone is no longer the whole answer**, and the caller sets
    /// one more name beside what this composes. A session's home has nothing in
    /// it that anybody installs into, so what puts the stack extension within a
    /// session's reach is Verkstead placing it there — see
    /// [`Sessions::stack_extension`], which is the other half of the question
    /// and is asked by the one caller too.
    ///
    /// `None` where this server runs no session at all, which is a server with
    /// no home to hand one.
    pub(crate) fn session_environment(
        &self,
        conversation_id: i64,
    ) -> Option<Vec<(String, OsString)>> {
        let agents = self.agents.as_ref()?;
        let platform = agents.homes.platform();
        let home = agents
            .homes
            .for_conversation(conversation_id)
            .path()
            .to_owned();

        let mut named = vec![("PATH".to_owned(), sandbox::machine_path(platform))];

        match platform {
            Platform::Linux | Platform::MacOs => {
                named.push(("HOME".to_owned(), home.into_os_string()));
            }
            Platform::Windows => named.extend(
                sandbox::windows_names(&home)
                    .into_iter()
                    .map(|(name, value)| (name.to_owned(), value)),
            ),
        }

        Some(named)
    }

    /// Where the `gh` extension a stack is synced with is on this machine, as a
    /// session of this server would be given it — `None` where a session would
    /// be given none.
    ///
    /// **[`Sessions::session_environment`]'s other half, and the reason either
    /// is worth asking.** A `gh` run under a session's home finds an extension
    /// only where Verkstead put one there, so what the check has to ask is not
    /// *is one installed* but *would a session be given one* — which is this.
    /// The resolution is [`sandbox::stack_extension`]'s, off the same two
    /// values a sandbox is built with: the platform a session runs on and
    /// [`sandbox::machine_path`].
    ///
    /// One reading for both, so that a check and a session cannot come to
    /// disagree about whether there is an extension on this machine. See
    /// [`crate::stacks::missing`], which lays what this answers out for the one
    /// `gh` it runs, and [`sandbox::Sandbox::surface`], which binds it into the
    /// session.
    ///
    /// Blocks: it is a handful of `stat` calls.
    pub(crate) fn stack_extension(&self) -> Option<PathBuf> {
        let platform = self.agents.as_ref()?.homes.platform();

        sandbox::stack_extension(platform, &sandbox::machine_path(platform))
    }

    /// Where every session's stores are — see [`BuildCache`] — and `None` on a
    /// server that runs no sessions.
    pub(crate) fn build_cache(&self) -> Option<&BuildCache> {
        self.agents.as_ref().map(|agents| &agents.cache)
    }

    /// Whether a session's Rust build would have its *compiling* cached and not
    /// only its downloads — which is whether this server found an sccache to
    /// hand out. See [`BuildCache::caches_compiles`].
    ///
    /// False for a server that runs no sessions at all, which is the same answer
    /// by another route: there is nothing to give a cache to.
    pub(crate) fn caches_compiles(&self) -> bool {
        self.agents
            .as_ref()
            .is_some_and(|agents| agents.cache.caches_compiles())
    }

    /// Run `pairing`'s agent on `prompt`, inside `conversation`'s sandbox, and
    /// put what it prints on the Timeline as it arrives.
    ///
    /// The session that was started, for whoever is driving it — see
    /// [`Session`]. A server with no way to run agents starts none, a server
    /// with no image of its own to equip one with starts none either, and a
    /// sandbox that cannot be built — a Conversation with no worktree, or one
    /// git will not own — is the same answer: there is nothing here to launch.
    /// All three are logged, because each of them means a Conversation that is
    /// grilling with nothing grilling it.
    ///
    /// **The Timeline Event is made before the sandbox is**, which is the other
    /// way round from how this used to run. What a launch does before there is
    /// a process is the long part of it on the platform whose boundary is
    /// written rather than wrapped, and an Event opened afterwards left that
    /// time with nothing on the Timeline to say what was happening. So the
    /// Event comes first and what a launch has to say goes into its Capture —
    /// the boundary being written, and the reason where a launch fails, which
    /// used to reach the log and nowhere else.
    ///
    /// **And where the Pairing's Profile is not bound here, the account is mirrored
    /// here first.** `devices` is the cluster handle a launch fetches it over —
    /// `None` on a Verkstead that is linked to nothing, which has no mirror to
    /// launch under either. An account that could not be fetched starts no session,
    /// for the reason a sandbox that could not be built starts none: a session under
    /// a Profile with no account is one that comes up logged out with nothing saying
    /// why. See [`crate::mirroring::account`].
    ///
    /// **And `retiring` is whether the session may retire a Memo**, which is
    /// whether its prompt says how — see [`skills::left`]. The caller's to say,
    /// because what the session is sent for is the caller's to know.
    ///
    /// **And `held` is the one thing a launch settles that is not about the
    /// launch**: the Question Sets the caller left open rather than locking,
    /// because a conversation was standing to be carried on here and a resume
    /// brings the reader that asked them back. Whether it really can be made is not
    /// known until this has run the memory sync, so where it cannot the Sets are
    /// locked here instead — see [`Held`] and [`continuing`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn start(
        &self,
        pool: &SqlitePool,
        nudges: &Nudges,
        devices: Option<&crate::device::Devices>,
        conversation: &store::Conversation,
        pairing: &store::Pairing,
        prompt: &str,
        retiring: bool,
        held: Held<'_>,
    ) -> Result<Option<Session>> {
        let Some(agents) = self.agents.clone() else {
            tracing::warn!(
                conversation_id = conversation.id,
                "this server has no way to run an agent, so no session was started"
            );
            return Ok(None);
        };

        // What the session would ask with, which is the server's own image. Said
        // here rather than let fall through to a machine's install: the two are
        // separate builds, and a session asking one binary's Question Sets of
        // another binary's server is the failure this refuses — see
        // [`Executable`]. Which session it cost is the whole of what is worth
        // logging, and this is where that is known.
        //
        // Either of the two ways there can be no image reaches this: one the
        // server could not find, and one it found and could not run. Which of
        // them it was is in the startup log — see [`Executable::probed`] — and
        // saying it again per session would be repeating at every refusal what
        // does not change between them.
        if agents.verkstead.is_none() {
            tracing::error!(
                conversation_id = conversation.id,
                "Verkstead has no image of its own to equip a session with — the startup log \
                 says which of the two it is — so this session was not started"
            );
            return Ok(None);
        }

        // Decided here rather than read back off the agent afterwards, which is
        // the whole of why the log it writes can be found at all — see
        // [`session_name`].
        let session = session_name();

        // A Conversation with Skill Packs attached waits for the installed
        // plugins' first load before anything reads them, so a launch just
        // after a start is not one that runs its whole life without them. One
        // with none has nothing to wait for. See [`skills::Skills::settled`].
        if !conversation.skill_packs.is_empty() {
            agents.skills.settled().await;
        }

        // What earlier sessions of the Conversation left for the ones after them,
        // under the kind's own sections and ahead of the listings below — here
        // for the companions' reason, and read off the record at every launch.
        // A carried conversation is primed with its note instead of this
        // prompt, so it is told none of it: it was launched after they were
        // left, and has read them. `retiring` is whether the session is one that
        // may retire a Memo, which the caller knows by what it was sent for.
        // See [`skills::left`].
        let prompt = skills::left(
            prompt,
            &store::standing_memos(pool, conversation.id).await?,
            retiring,
        );

        // And the Previews standing, for a building session alone — the same
        // `retiring`, the kinds that may suggest one being the kinds that may
        // retire a Memo — shown over a hint when none stands, and naming the
        // shell a terminal runs, which is asked of the machine the way a
        // terminal asks it and on the thread that may wait on it. See
        // [`skills::previewed`].
        let prompt = if retiring {
            let shell = tokio::task::spawn_blocking(crate::terminals::shell::of_the_server).await?;

            skills::previewed(
                &prompt,
                &store::standing_previews(pool, conversation.id).await?,
                &shell,
                retiring,
            )
        } else {
            prompt
        };

        // And the companion repos this Conversation was configured with, listed
        // under whatever prompt the caller built. Here rather than in each
        // builder because this is the one place every session is launched from
        // — the grilling one included, which is built nowhere near the rest —
        // so a prompt builder added later cannot forget it.
        let prompt = skills::alongside(&prompt, &conversation.branch, &conversation.companions);

        // And the files the human attached to it, listed under that again —
        // here for the listing above's reason, and naming each file at the path
        // the bind below puts it at. Both sides ask
        // [`crate::attachments::Attachments`] the same question, so a session
        // cannot be told about a directory other than the one it was given.
        //
        // The Sets beside the files, because a file put on an Answer is listed
        // under what its Set is called as well as under the Question — see
        // [`skills::attached`]. A second read rather than a column on the files:
        // what a Set is called is a fact about the Set.
        let prompt = skills::attached(
            &prompt,
            &store::attachments(pool, conversation.id).await?,
            &store::attached_sets(pool, conversation.id).await?,
            &agents.attachments.inside(Platform::HERE, conversation.id),
        );

        // And the MCP servers it attached, named under that again — here for
        // the two listings above's reason, and read against the settings as
        // they are at this moment, which is what the root below is built from
        // too: a name the settings no longer declare is neither configured nor
        // mentioned. See [`skills::served`], which is also where the harness
        // that is launched with none says nothing.
        let prompt = skills::served(
            &prompt,
            &agents
                .settings
                .config()
                .servers_among(&conversation.mcp_servers)
                .into_iter()
                .map(|(name, _)| name.to_owned())
                .collect::<Vec<_>>(),
            pairing.profile.agent_type(),
        );

        // And the Skill Packs it attached, listed beside them — read against
        // the packs loaded on this device, as the bind is: one gone since is
        // neither mounted nor named. See [`skills::packed`].
        let prompt = skills::packed(
            &prompt,
            &agents.skills.among(&conversation.skill_packs),
            &agents.skills,
        );

        // And, where the branch is still on the name Verkstead invented for it,
        // the instruction to pick a better one. Here for the reason the listing
        // above is here — it is not any one prompt's, and the three starts that
        // can be a Conversation's first session are built in three different
        // modules — and asked of the record rather than of the press, which is
        // what makes it the first session's alone: nothing sets that but the
        // work starting, and the first session to end puts it down. See
        // [`skills::naming`].
        let prompt = skills::naming(&prompt, conversation.naming);

        let conversation_id = conversation.id;

        // And which backend this Conversation is launching on, put down before
        // there is a process that could ask anything. It is off the register
        // that a Set is read for how the session that sent it asks, and the
        // register does not learn of this one until it is running — so a
        // process that starts talking in the meantime is a session asking as
        // some other backend would. Held until this returns, by which time the
        // register has it or there is no session to have. See
        // [`Sessions::channel`].
        //
        // **Ahead of everything a launch does**, rather than only ahead of the
        // spawn: the window it covers is the one that got longer when the Event
        // moved up, and a guard that started after the sandbox was built would
        // be one with a boundary's worth of launch in front of it.
        let launching = self.launching(conversation_id, pairing.profile.agent_type());

        // The Event this session prints into, stamped as it opens with the name
        // Verkstead gave the session and with the Pairing it is being launched
        // under — see [`store::start_capture`]. Both are in hand here, which is
        // what lets it open this early.
        //
        // **Before the sandbox rather than after the process**, which is the
        // whole of why anything below can be said to the human at all: on the
        // platform whose boundary is written rather than wrapped, building the
        // sandbox is the long part of a start — and a session that spent two
        // minutes there used to do it with no Event to write into and so with
        // nothing whatever on the Timeline. What that costs is an Event for a
        // launch that then fails, which is the point rather than the price: the
        // reason goes in its Capture — see [`verkstead_says`] — where until now
        // a refused launch left the log and nothing else.
        // And with the release of that Pairing's harness this machine is on,
        // which is the one thing on the record that is neither the press's nor
        // the Profile's: an install is upgraded under Verkstead's feet, so
        // what ran a session is knowable here and nowhere afterwards. The
        // press that started this will have put it down already; a session a
        // runner started unattended is where the read-through earns its keep.
        // See [`crate::releases::Releases::ran`].
        let release = self
            .releases
            .ran(&agents, nudges, pairing.profile.agent_type())
            .await;

        let event_id = store::start_capture(
            pool,
            conversation_id,
            session.as_deref(),
            Some(pairing),
            release.as_ref().map(|release| release.version.as_str()),
        )
        .await?;

        let printing = Printing {
            conversation_id,
            event_id,
        };

        // And on the launch note as well, which is what anything asking about
        // this Conversation reads until the register has the session — a whole
        // launch away, and on the platform whose boundary is written, minutes
        // of one. Without it the Timeline draws an Event being written into as
        // a session that finished and said nothing, which is the one reading
        // every reader of the register here is arranged to prevent. See
        // [`Launching::printing_into`].
        launching.printing_into(event_id);

        // What the Capture is read by, from its first line to its last: the
        // lines below and every byte the session goes on to print are counted
        // and summarised by the one reading, so a Timeline row does not start
        // over when the agent gets its terminal. See [`relay`], which is handed
        // this.
        let mut reading = Reading::default();

        // On the Timeline as of now, empty: whoever is watching should see the
        // session appear as it is being built rather than once it says
        // something.
        nudges.announce(Nudge::Conversation {
            conversation: conversation_id,
        });

        // And before anything is built or spawned: the name this Profile's
        // harness resolves to, where that name is the Claude Code desktop app
        // rather than the CLI. It is a program that runs, so nothing here would
        // fail — it would print nothing and exit, which is the launch this is
        // written for. A handful of `stat`s, which is why it is asked here
        // rather than handed to the blocking thread below.
        if let Some(desktop) = agents.desktop_app(pairing.profile.agent_type()) {
            let at = desktop.display();

            tracing::error!(
                conversation_id,
                desktop = %at,
                "the claude a session would run is the Claude Code desktop app rather than \
                 the command-line tool, so no session was started",
            );

            verkstead_says(
                pool,
                nudges,
                printing,
                &mut reading,
                &format!(
                    "Verkstead did not start a session: {at} is the Claude Code desktop app \
                     rather than the command-line tool. The desktop app includes Claude Code, \
                     and the CLI is installed separately — npm install -g \
                     @anthropic-ai/claude-code — to use claude from a terminal.",
                ),
            )
            .await;

            return Ok(None);
        }

        // And where the Profile is not bound here, the account it names is on a
        // machine it is bound on: the login and the configuration a root is made
        // from are fetched into this device's own mirror of that account before
        // anything is built out of it, fresh at every launch so that a login
        // refreshed there reaches this session. A Profile bound here is the
        // ordinary case and answers nothing, the Pairing standing as it is.
        //
        // Refused rather than launched around, for the reason the desktop app
        // above is: what a session under an account nothing fetched comes up as
        // is logged out, with a Timeline row saying nothing whatever. See
        // [`crate::mirroring::account`].
        let mirrored = match crate::mirroring::account::fetched(
            devices,
            &agents.homes,
            &pairing.profile,
        )
        .await
        {
            Ok(mirrored) => mirrored,

            Err(why) => {
                tracing::error!(
                    conversation_id,
                    profile = pairing.profile.id,
                    "the account of the Profile this session runs under is on another device \
                     and could not be fetched, so no session was started: {}",
                    why.saying,
                );

                verkstead_says(
                    pool,
                    nudges,
                    printing,
                    &mut reading,
                    &format!(
                        "Verkstead didn't start a session. This profile's account is on \
                         another device of the cluster, and it couldn't be fetched. {}",
                        crate::stopping::sentence(&why.saying),
                    ),
                )
                .await;

                return Ok(None);
            }
        };

        // Which the rest of the launch reads in the Profile's place: the same
        // Profile by the same uuid, naming the mirror as its account. So the root,
        // the Tail that follows the session's log and everything the ending
        // writes back are what they are for an account on this machine.
        //
        // And beside it what the *ending* writes back over the link: the login is the
        // one file of a root a session genuinely changes, so what it leaves in the
        // mirror's own goes into the account it was fetched from once the profile has
        // been seen to. Carried into the relay below, which is the thing that knows
        // when the session is over — with the store and the cluster handle it needs
        // there, this call's own being borrowed. See
        // [`crate::mirroring::account::Lending`].
        //
        // And the **memory store** with it, where the Profile's memory switch is on:
        // what that account remembers of this Repo, and of this Conversation, comes
        // over into the mirror before anything is built out of it and goes back as the
        // session ends — the switch holding on a copy exactly as it holds where the
        // Profile is bound. Best effort rather than a gate, unlike the account: a
        // session with no memory starts new, where a session with no login comes up
        // logged out, and only the second is worth refusing a launch over. See
        // [`crate::mirroring::memory`], which says on the Timeline what it did not
        // carry.
        let (launching_under, lending, syncing) = match mirrored {
            Some(crate::mirroring::account::Mirrored { profile, lent }) => {
                // From the device the account was fetched from, and back to it.
                let syncing = crate::mirroring::memory::pulled(
                    pool,
                    devices,
                    conversation,
                    lent.at(),
                    &profile,
                )
                .await;

                (
                    Some(store::Pairing {
                        profile,
                        model: pairing.model.clone(),
                    }),
                    Some(crate::mirroring::account::Lending::of(pool, devices, lent)),
                    syncing,
                )
            }

            None => (None, None, None),
        };

        let pairing = launching_under.as_ref().unwrap_or(pairing);

        // And whether this session **continues** the conversation an earlier one
        // was having rather than opening one of its own, which is what a
        // Conversation moved onto this device is started with — see
        // [`continuing`]. Asked here rather than before the Capture was opened
        // because the answer turns on the harness's own log being on this machine,
        // and for a Profile whose account is a member's that is what the memory
        // sync above has just carried over.
        let continuing = continuing(
            pool,
            nudges,
            conversation,
            pairing,
            &agents.homes.for_conversation(conversation_id),
            &agents.attachments,
            held,
        )
        .await;

        let occasion = continuing.as_ref().map(|continuing| continuing.occasion);

        let (session, named, prompt, carried) = match continuing {
            Some(continuing) => {
                // The Capture was opened under the name a fresh session would
                // have run under, this not having been knowable then; the name it
                // is really running under goes over it, before there is a process
                // for the row to be wrong about. See [`store::continued_as`].
                store::continued_as(pool, event_id, &continuing.session).await?;

                // And the Skill Packs listed under the note, as they are under
                // a fresh prompt: an answer that added one carried this session
                // on to mount it, and a move may have put it at another path.
                let note = skills::packed(
                    &continuing.note,
                    &agents.skills.among(&conversation.skill_packs),
                    &agents.skills,
                );

                (
                    Some(continuing.session),
                    Named::Continuing,
                    note,
                    Some(continuing.carried),
                )
            }

            None => (session, Named::Opening, prompt, None),
        };

        // And the devices of the cluster, with which it may move the work onto,
        // under whichever of the two it is primed with — the carried note too,
        // because a session carried on here is told where it may go from here
        // rather than from where it came. Here for the listings above's reason,
        // and read from this device's side: see [`crate::transfers::cluster`],
        // and [`skills::transferable`], which says nothing on a Verkstead of one
        // device.
        let prompt = skills::transferable(
            &prompt,
            crate::transfers::cluster(pool, devices, conversation_id)
                .await
                .as_ref(),
        );

        // And the one thing this machine will not do, where it will not: run an
        // executable the session builds, Smart App Control being enforcing here.
        // Under whichever of the two prompts it is, for the listing above's
        // reason — a session carried onto this machine is running here now — and
        // asked of the machine at this launch, the way every other reader of
        // this setting asks at its own moment: nothing anywhere holds an
        // answer to it. One registry read. See
        // [`crate::app_control`], and [`skills::app_controlled`], which says
        // nothing wherever the setting is not enforcing.
        let prompt = skills::app_controlled(&prompt, crate::app_control::of_this_machine());

        // The account's login as it is now, before the root is built from it: a
        // sign-out that finds it replaced since is one the run carries on from
        // by itself — see [`crate::signouts::Login`].
        let login = crate::signouts::Login::before_building(&pairing.profile);

        // The sandbox asks git where the worktree's object database is, and the
        // dev-shell question is a `nix eval` or two. The line itself blocks on
        // the platform that writes the prompt to a file — see [`Agents::argv`].
        // All of it blocks, and all of it is decided before anything is spawned.
        let built = tokio::task::spawn_blocking({
            let agents = agents.clone();
            let conversation = conversation.clone();
            let pairing = pairing.clone();
            let session = session.clone();

            move || {
                let argv = agents.argv(
                    conversation_id,
                    &pairing,
                    &prompt,
                    session.as_deref(),
                    named,
                    conversation.worktree.as_deref(),
                    &conversation
                        .companions
                        .iter()
                        .filter_map(|companion| companion.worktree.clone())
                        .collect::<Vec<_>>(),
                )?;

                // And what the harness writes inside the Worktree, kept out of
                // the Diff and every commit before it has written any of it.
                if let (Some(pattern), Some(worktree)) = (
                    written_in_worktree(pairing.profile.agent_type()),
                    conversation.worktree.as_deref(),
                ) && !crate::worktrees::excluded(worktree, pattern)
                {
                    tracing::warn!(
                        conversation_id,
                        pattern,
                        "what this session's harness writes inside the Worktree could not be \
                         excluded from git, so it will show in the Diff"
                    );
                }

                agents.sandboxed(&conversation, &pairing.profile, pairing.runs_on(), &argv)
            }
        })
        .await?;

        let Some((sandbox, argv)) = built else {
            tracing::error!(
                conversation_id,
                "there is nothing to run a session on — no sandbox to run it in, or no \
                 prompt it could be started on — so none was started"
            );

            verkstead_says(
                pool,
                nudges,
                printing,
                &mut reading,
                "Verkstead could not build a sandbox for this session — the Conversation has \
                 no worktree to run in, or no prompt could be written for it — so no session \
                 was started.",
            )
            .await;

            return Ok(None);
        };

        // The terminal before the session, because the session is started *on*
        // it: a machine that will not give Verkstead a pseudo-terminal is one
        // there is nothing to launch on, the same as a sandbox that cannot be
        // built.
        let mut terminal = match Terminal::open() {
            Ok(terminal) => terminal,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    conversation_id,
                    "a session's terminal could not be opened, so none was started"
                );

                verkstead_says(
                    pool,
                    nudges,
                    printing,
                    &mut reading,
                    &format!(
                        "Verkstead could not open a terminal for this session, so none was \
                         started: {error}"
                    ),
                )
                .await;

                return Ok(None);
            }
        };

        // The moment the session started, taken before it starts. A backend
        // whose log is found rather than named is looking for a file that
        // appeared after this — and a moment read afterwards could be later
        // than the log it is meant to be earlier than, which would be a session
        // that never found its own record. See [`crate::transcript`].
        let at_launch = SystemTime::now();

        // `argv` inside the sandbox with nothing between the two, and the three
        // streams left to the terminal — which is the whole of what says a
        // session runs on one.
        //
        // And beside it what is left to see to once this session has gone: on
        // the platform that joins the account into a session's profile by hard
        // link, a file the session replaced rather than wrote in place. Held by
        // the relay from here, which is the thing that knows when the session is
        // over. See [`crate::sandbox::Closing`], which on either Unix is at most
        // a Claude session's login.
        //
        // **And this is where a boundary that cannot be made refuses a
        // session** — a Windows machine with no session account to run as, or a
        // grant on one of the paths the description names that will not be
        // written. Refused rather than started anyway, which is the whole of
        // ADR-0014's Q18: there is no unsandboxed session to fall back to, the
        // way there is no session at all where `bwrap` is missing on Linux.
        //
        // **On a blocking thread, with what it says about itself read off as it
        // arrives.** On the platform whose boundary is written rather than
        // wrapped this is the long part of a start — a first one took 112 s —
        // and it says so as it begins and again as it ends, in lines meant to
        // be read while the human is waiting rather than afterwards. So the
        // writing goes where blocking costs nothing and the loop below carries
        // each line into the Capture the moment it is said. Nothing is said at
        // all on the two platforms with a wrapper, where the loop runs dry and
        // this is the call it always was. See
        // [`crate::sandbox::Sandbox::command_saying`].
        let (saying, mut said) = tokio::sync::mpsc::unbounded_channel::<String>();

        let rendered = tokio::task::spawn_blocking({
            let sandbox = sandbox.clone();

            move || {
                sandbox.command_saying(&argv, &|line| {
                    // A line nobody is listening for is a launch that has
                    // already been given up on, which is not this function's to
                    // do anything about.
                    let _ = saying.send(line.to_owned());
                })
            }
        });

        while let Some(line) = said.recv().await {
            verkstead_says(pool, nudges, printing, &mut reading, &line).await;
        }

        let (command, afterwards) = match rendered.await? {
            Ok(rendered) => rendered,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    conversation_id,
                    "a grilling session's sandbox could not be made, so none was started"
                );

                verkstead_says(
                    pool,
                    nudges,
                    printing,
                    &mut reading,
                    &format!(
                        "Verkstead could not make this session's sandbox, so none was \
                         started: {error}"
                    ),
                )
                .await;

                return Ok(None);
            }
        };

        // The moment the process starts, for the lifetime a stop's Notice says
        // where the session said nothing at all — see [`Launched::spawned`].
        let spawned = Instant::now();

        let child = match terminal.spawn(&command) {
            Ok(child) => child,
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    conversation_id,
                    "a grilling session could not be started"
                );

                verkstead_says(
                    pool,
                    nudges,
                    printing,
                    &mut reading,
                    &format!(
                        "Verkstead could not start this session: {}",
                        command.not_started(&error, Some(&sandbox::machine_path(Platform::HERE))),
                    ),
                )
                .await;

                return Ok(None);
            }
        };

        // And a keeper beside it where the platform's sandbox has nothing to
        // say about how long what it started lives — see
        // [`crate::sandbox::outliving`]. The terminal it was spawned on made it
        // a session of its own, so its pid is the process group everything it
        // goes on to start will be in. Nothing on Linux, where the flag it was
        // started with is what says this.
        if let Some(running) = child.id() {
            outliving::keep(Platform::HERE, running, std::process::id());
        }

        // Shared from here on: the relay reads it, and — once somebody is
        // watching — a resize from the browser reaches it.
        let terminal = Arc::new(terminal);

        // And the Screen it is drawing, empty and the size the terminal was
        // opened at. Made before the session is registered, so that a watcher
        // that arrives with the first line of output has a Screen to attach to.
        let screen = Live::on(terminal.clone());

        let mut launched = Launched {
            terminal,
            child,
            screen: screen.clone(),
            spawned,
        };

        // The log the agent keeps of itself is followed inside the directory of
        // the Profile it is running under, or the session's own root where that
        // Profile shares no memory — under the name Verkstead gave the
        // session on a backend that takes one, and by the Worktree it opened in
        // and the moment it started on a backend that does not. A session with
        // no name has no log to look for — see [`crate::transcript`].
        //
        // And a session that is carrying a conversation on is followed from where
        // the session on the other machine left off: the log is the one the launch
        // proved was there, and its length then is where this Event's Transcript
        // opens. Each Event holds its own session's words.
        let tail = session.as_deref().map(|session| {
            Tail::of(
                conversation_id,
                &pairing.profile,
                session,
                conversation.worktree.as_deref(),
                at_launch,
                &agents.homes.for_conversation(conversation_id),
                carried,
            )
        });

        // And, where this session *is* that resume, what the relay owes the
        // record if the harness turns out not to have it. Which is the one reason
        // a carried conversation can fail to be carried on that nothing knows
        // before the launch: the log was proved to be there and the line was
        // written, and the harness still said no. See [`relay`], which reads it
        // off the ending, and [`crate::carrying`].
        //
        // The channel travels with it for [`Held`]'s reason: the Sets this launch
        // left open were left open for a reader that then never came back, and
        // shutting one takes the channel besides the store.
        let resuming = match (named, session.as_deref(), occasion) {
            (Named::Continuing, Some(carrying), Some(occasion)) => Some(Resuming {
                why: crate::carrying::Instead::Refused {
                    harness: pairing.profile.agent_type(),
                    session: carrying.to_owned(),
                },
                occasion,
                settlements: held.settlements.clone(),
            }),

            _ => None,
        };

        // And, now that there is a process, the Timeline told that this session is
        // that conversation carried on rather than a session of its own. Which is
        // what the human has no other way to tell: they pressed one thing, and a
        // resumed agent picking up mid-sentence and a re-primed one starting the
        // state again from the record are both a session appearing. See
        // [`crate::carrying`], which says the other outcome too.
        //
        // **Here rather than where the decision was made**, which is a whole
        // launch earlier: everything between the two can still refuse a session,
        // and a Notice in front of them would claim a conversation picked up where
        // nothing ever ran.
        if let (Named::Continuing, Some(carrying), Some(occasion)) =
            (named, session.as_deref(), occasion)
        {
            crate::carrying::carried_on(
                pool,
                nudges,
                conversation_id,
                occasion,
                pairing.profile.agent_type(),
                carrying,
            )
            .await;
        }

        // And the same output watched for the one thing a session says that is
        // about the account rather than about the work: that its window is
        // spent. The Profile is taken now because that is what the stop names,
        // and its agent type because that is what says which sentence to read
        // for — one per backend, as the idle signature is. A Profile renamed
        // while a session runs was not the account this one is on — see
        // [`crate::limits`].
        //
        // And which conversation this session is having, because a backend that
        // draws the one it carries on puts the banner the run stopped on back on
        // this session's terminal: such a Watch opens with its latch raised, so
        // the redraw is the wait it has already been stopped on rather than a
        // fresh one — see [`crate::limits::Having`].
        let limits = crate::limits::Watch::on(
            conversation_id,
            event_id,
            crate::profiles::shown(pairing.profile.name.as_deref()).to_owned(),
            pairing.profile.agent_type(),
            match named {
                Named::Continuing => crate::limits::Having::Carried,
                Named::Opening => crate::limits::Having::ItsOwn,
            },
        );

        // And watched beside it for the other thing a session says about its
        // account: that the account has signed out. The Profile's id as well as
        // its name, because the stop records which login it is waiting on, and
        // where it is bound, because that decides whether the Notice offers
        // the login or names the device it is made on — see [`crate::signouts`].
        let signouts = crate::signouts::Watch::on(
            conversation_id,
            event_id,
            pairing.profile.id.clone(),
            crate::profiles::shown(pairing.profile.name.as_deref()).to_owned(),
            match &lending {
                None => crate::signouts::Home::Here,
                Some(lending) => crate::signouts::Home::Away(Box::new(lending.clone())),
            },
            pairing.profile.agent_type(),
            login,
            self.late.clone(),
        );

        // And the same output read for what the session says about itself, on
        // the one backend that says anything: the state it is in, which is how
        // it is judged, and the id its harness is keeping it under, which is
        // what a resume of it elsewhere is told. Nothing at all on the four
        // that say nothing — see [`crate::escapes`].
        let reporting = crate::escapes::Watch::of(pairing.profile.agent_type());

        let (stop, stopping) = oneshot::channel();

        // The two halves of what a driver holds a session by: the judgement the
        // relay keeps as it reads, and the word that the relay has finished. A
        // watch rather than a oneshot, because one session may be handed to more
        // than one driver over its life — see [`Sessions::following`].
        //
        // How this one is read is settled here and never again: it is the
        // backend's, and the backend is the Pairing's Profile.
        let idle = Idle::started(agents.judged(pairing.profile.agent_type()));
        let (over, ended) = watch::channel(None);

        // And the third: whether the process itself has gone. Set the moment the
        // relay reads end-of-file and long before `over` is sent — what is
        // between them is one last sweep of the branch, which may take a while
        // and which nothing typed into a terminal could reach. So this is what
        // says whether there is a session there to type into at all; see
        // [`Sessions::alive`] and [`crate::rescues`], which is what asks.
        let gone = Arc::new(AtomicBool::new(false));

        // What the session is about to commit, which is the other half of what
        // it leaves behind. Watched for as long as it runs and once more as it
        // ends — see [`crate::commits`].
        //
        // One branch per repository a commit can land in: the Conversation's
        // own, and one for each read-write companion it was configured with.
        let watched = crate::commits::watched(conversation);

        // Registered under the lock the relay will want in order to take itself
        // off again, and started while it is held. A session that ends the
        // instant it starts — an agent that is not installed, a prompt it
        // refuses — would otherwise be one that finished before it was written
        // down, and a Conversation left claiming a session nothing could stop.
        {
            let mut running = self
                .running
                .lock()
                .expect("the sessions registry is not poisoned");

            let relay = tokio::spawn({
                let sessions = self.clone();
                let pool = pool.clone();
                let nudges = nudges.clone();
                let idle = idle.clone();
                let gone = gone.clone();

                async move {
                    // One watcher per branch, each with the word that stops it.
                    // A record that cannot say what a branch was cut from
                    // contributes none — see [`crate::commits::watched`], which
                    // is also where a Conversation with no companions comes back
                    // as the one watcher it always had.
                    let watching: Vec<_> = watched
                        .into_iter()
                        .map(|branch| {
                            let (stop, stopping) = oneshot::channel();

                            let watcher = tokio::spawn(crate::commits::watch(
                                pool.clone(),
                                nudges.clone(),
                                conversation_id,
                                branch,
                                stopping,
                            ));

                            (stop, watcher)
                        })
                        .collect();

                    let ended = relay(
                        &pool,
                        &nudges,
                        printing,
                        &mut launched,
                        reading,
                        &idle,
                        tail,
                        resuming,
                        Watches { limits, signouts },
                        reporting,
                        stopping,
                        // And the cgroup this session ran under its Memory
                        // Ceiling in, borrowed for the one question that is
                        // asked of it: whether the kernel killed the session
                        // for passing the ceiling. Lent rather than handed
                        // over, because what owns it is what tears it down —
                        // see [`crate::sandbox::Closing::ceiling`], and the
                        // close below, which is where the cgroup goes.
                        afterwards.ceiling(),
                    )
                    .await;

                    // The process has gone, whatever is left to tidy up after
                    // it. Said here rather than with the rest of the tidying
                    // below, because what reads it is asking whether there is
                    // anything there to speak to — and from the moment the
                    // relay returns there is not, however long the sweep and
                    // the bookkeeping under it take.
                    gone.store(true, Ordering::Release);

                    // And the profile the session was given, seen to now that
                    // the process that had it has been reaped: a file it
                    // replaced rather than wrote in place goes back over the
                    // account's own, and the link is made fresh — see
                    // [`crate::sandbox::Closing`]. Before whoever is driving
                    // hears that the session is over, because the next thing
                    // that happens after that word is the next session being
                    // launched into the same profile. Off the runtime, being a
                    // file copy at worst.
                    if let Err(error) =
                        tokio::task::spawn_blocking(move || afterwards.close()).await
                    {
                        tracing::error!(
                            error = ?error,
                            conversation_id,
                            "seeing to what a session wrote to its account ended badly"
                        );
                    }

                    // And where that account was a **mirror**, the login it now
                    // holds goes into the account on the device it was fetched from:
                    // a harness refreshes its OAuth pair as it works, and an
                    // account lent out and never written back would be one
                    // signing itself out a session at a time. After the close
                    // rather than before it, because the close is what puts a
                    // login the session replaced rather than wrote through back
                    // over the mirror's own file — and before the word that the
                    // session is over, for the reason the close itself is: the
                    // next launch fetches the account again, and one made before
                    // this had landed would be given the login this session
                    // refreshed away from. See
                    // [`crate::mirroring::account::Lending::written_home`], which
                    // says nothing where the login is still what came down and
                    // puts a sentence on the Timeline where that device has gone
                    // away.
                    // What the session wrote to the account's **memory store**
                    // first: its memory of the Repo, and the transcript of this
                    // session, put back under the entries the bound device names
                    // for them — which is what makes a session run here readable
                    // there. Before the login, so that the login has the last word
                    // over the one file both of them can name: an OpenCode account
                    // keeps its login inside the data directory the memory sync
                    // carries whole. Only what the session changed travels, and
                    // nothing on the bound device is deleted — see
                    // [`crate::mirroring::memory::Syncing::written_home`].
                    if let Some(syncing) = syncing {
                        syncing.written_home(conversation_id).await;
                    }

                    if let Some(lending) = lending {
                        lending.written_home(conversation_id).await;
                    }

                    // The session is over, so the branches are finished moving.
                    // Waited on rather than only asked to stop, because what
                    // each does when told is one last sweep: a session's final
                    // act is usually a commit, and it lands a poll after the
                    // process that made it has gone.
                    //
                    // Every one of them, because a session may have been working
                    // in more than one repository and the last commit in each is
                    // the one most worth catching. Told to stop first and awaited
                    // after, so the final sweeps run alongside each other rather
                    // than one repository at a time.
                    let (stops, watchers): (Vec<_>, Vec<_>) = watching.into_iter().unzip();

                    for stop in stops {
                        let _ = stop.send(());
                    }

                    for watcher in watchers {
                        if let Err(error) = watcher.await {
                            tracing::error!(error = ?error, conversation_id, "a branch watcher ended badly");
                        }
                    }

                    // And the branch name is the Conversation's from here,
                    // whatever this session did about it. After the sweeps
                    // rather than before them, because the last of those is
                    // what follows a rename the session made on its way out —
                    // and a settle written over a followed rename would say
                    // nothing anyway. Only the first session of a Conversation
                    // nobody named ever finds anything to put down; see
                    // [`store::settle_naming`].
                    if let Err(error) = store::settle_naming(&pool, conversation_id).await {
                        tracing::error!(error = ?error, conversation_id, "settling for a branch name failed");
                    }

                    // Off the register before the last Nudge, so that a page
                    // reading the Conversation back reads a session that has
                    // ended.
                    sessions.forget(conversation_id, event_id);
                    nudges.announce(Nudge::Conversation {
                        conversation: conversation_id,
                    });

                    // Last of all, for the reason the drop it replaced was last:
                    // whoever is driving acts on this — it stops the run or
                    // launches the next step — and everything above has to
                    // have happened by then. Chief among them the final sweep of
                    // the branch, because a session's last act is usually a
                    // commit and a driver told *over* before it landed would be
                    // reading a Conversation that had not finished happening.
                    //
                    // A send that fails is a driver that has gone, which is every
                    // session nothing is following.
                    let _ = over.send(Some(ended));
                }
            });

            running.insert(
                conversation_id,
                Running {
                    event_id,
                    stop,
                    relay,
                    screen,
                    idle: idle.clone(),
                    ended: ended.clone(),
                    gone,
                    agent_type: pairing.profile.agent_type(),
                    spoken_to: 0,
                },
            );
        }

        // The session is running as of now, which is a different thing from the
        // Event appearing: that was announced as the Capture opened, and this
        // is the row saying *Running* rather than being built.
        nudges.announce(Nudge::Conversation {
            conversation: conversation_id,
        });

        tracing::info!(conversation_id, event_id, "a grilling session is running");

        Ok(Some(Session {
            event_id,
            idle,
            ended,
        }))
    }

    /// End a Conversation's session, and wait until it is over.
    ///
    /// Waited on rather than only asked for, because of what happens next: the
    /// worktree goes, and a session still writing in a directory being removed
    /// is the failure this is here to make impossible.
    ///
    /// A Conversation with no session running is nothing to do, which is every
    /// Conversation that was never started and every one whose session has
    /// already ended.
    pub(crate) async fn end(&self, conversation_id: i64) {
        let running = self
            .running
            .lock()
            .expect("the sessions registry is not poisoned")
            .remove(&conversation_id);

        let Some(running) = running else {
            return;
        };

        // A relay that has already finished has dropped its end of this, which
        // is the same instruction arriving too late to be needed.
        let _ = running.stop.send(());

        if let Err(error) = running.relay.await {
            tracing::error!(error = ?error, conversation_id, "a session's relay ended badly");
        }
    }

    /// Take a session off the register, where it is still the one registered.
    ///
    /// By the Event it was writing into as well as by its Conversation: a relay
    /// finishing is the last thing a session does, and by then another one may
    /// have been started against the same Conversation.
    fn forget(&self, conversation_id: i64, event_id: i64) {
        let mut running = self
            .running
            .lock()
            .expect("the sessions registry is not poisoned");

        if running
            .get(&conversation_id)
            .is_some_and(|running| running.event_id == event_id)
        {
            running.remove(&conversation_id);
        }
    }
}

/// What a relaunch has **held** for a resume that may not happen, handed to the
/// launch that makes the holding good (ADR-0020, *Transfer*).
///
/// A relaunch locks every Question Set it orphans, because the session that asked
/// has gone and the human would be answering into nothing — and it holds off where
/// a conversation is standing to be carried on here, a resume bringing that reader
/// back. Which of the two it is turns on things the relaunch cannot see: the log
/// having come across with the memory sync, where the work arrived, and the
/// harness's record being where it looks, where the session was cut off here. So
/// the holding is handed over and settled at the launch. See [`continuing`].
///
/// **Two relaunches hand one over**, and for the one reason: a grilling's, over a
/// conversation standing to be carried on, and a follow-up's or an
/// investigation's round, over the same — see [`crate::grillings::again`] and
/// [`crate::runner::held_open`].
///
/// **The channel travels with the Sets** because it is what shutting one takes
/// besides the store, and it has no other business in a launch: the one thing a
/// session's start settles is what somebody else held for it.
#[derive(Clone, Copy)]
pub(crate) struct Held<'a> {
    /// The Sets left open rather than locked. Empty from every caller that held
    /// nothing, which is every launch but the relaunches above — and a launch
    /// handed none locks none, whatever else it finds open.
    pub(crate) sets: &'a [i64],

    /// And a Set the human has **already answered**, whose Answers nothing is
    /// going to read where this resume cannot be made after all.
    ///
    /// The other half of the same promise, and the one with nothing to lock: an
    /// answered Set idles nobody, so what the fallback costs is not a question
    /// left standing but the decisions reaching no session at all. The caller
    /// knows the Set was answered and this is the moment the resume is settled,
    /// so the saying is handed over with the holding. See
    /// [`crate::carrying::stranded`], and [`crate::review::picked_up`], which is
    /// the one caller that passes one.
    ///
    /// `None` from every other launch, and from a carry-on over a Set still
    /// waiting on the human: that one is held above instead.
    pub(crate) stranded: Option<i64>,

    /// And the channel a settlement is announced on, so a wait held here on one of
    /// them ends rather than sitting out its window.
    pub(crate) settlements: &'a store::Settlements,
}

impl<'a> Held<'a> {
    /// Nothing held, which is what every launch but one hands over.
    pub(crate) fn nothing(settlements: &'a store::Settlements) -> Held<'a> {
        Held {
            sets: &[],
            stranded: None,
            settlements,
        }
    }
}

/// A session launched as the harness's own **resume** of an earlier one: what it
/// is told to carry on from, what it is primed with, and the record it is already
/// part way through.
struct Continuing {
    /// The session the harness is told to resume, which is the name the Capture of
    /// this one is written down under too — a conversation carried on keeps the id
    /// it already had.
    session: String,

    /// And the whole of what it is primed with, which is the note and nothing
    /// else — see [`skills::moved`].
    note: String,

    /// And the record it will go on adding to, with how much of it the session on
    /// the other machine wrote.
    carried: crate::transcript::Carried,

    /// And what left it standing to be carried on: a move, or an answer that
    /// widened the sandbox — which is what the Timeline says it with.
    occasion: crate::carrying::Occasion,
}

/// Whether a launch for `conversation` under `pairing` carries on the conversation
/// an earlier session was having, and what it takes to do so (ADR-0020,
/// *Transfer*).
///
/// **Five things have to hold, and each of them is a way this answers no** —
/// which is Verkstead's own Resume, unchanged, and nothing lost. **Each of them
/// but the first is said on the Timeline too**, because the human pressed one
/// thing and can see two outcomes from it and has no way to tell which happened:
/// see [`crate::carrying`], and [`Carrying`], which is what this answers in. The
/// *yes* is said by the launch once there is a process rather than here, there
/// being a whole launch between this and a session.
///
/// - **The record says a session is to be carried on from here.** A Conversation
///   that has just been moved onto this device is one whose agent was part way
///   through a turn somewhere else, and the arrival writes that down — see
///   [`store::take_up_the_conversation`], which is read and spent in one step. No
///   row is every ordinary launch, and the launch after this one is ordinary too:
///   the one answer here that is nothing to tell anybody about, nothing having
///   arrived for it to be a fallback from. A Conversation that arrived with no
///   session on its record is told about at the arrival instead, where that is
///   known — see [`crate::peer::transfers`].
/// - **The Pairing about to run is the harness that session ran on.** A
///   Conversation whose Profile was changed under it has a log no other backend
///   could read.
/// - **That harness has a resume line at all** — see [`Line::resume`], which is
///   now every one of the five, and is still asked because a sixth backend lands
///   without one.
/// - **The Profile shares its account's memory.** A session under one that does
///   not gets a store of its own and empty, bound here or run from a copy — so
///   nothing of the conversation travelled and there is nothing here to resume
///   against. Asked ahead of the looking so that the reason names the switch
///   rather than the record it is the reason for.
/// - **And the record is really on this machine, where the harness will look for
///   it.**
///   Claude's store crosses with the memory sync as a labelled part each machine
///   names its own path for, so it should land under this device's own encoding of
///   this device's Worktree path with nothing further to do — but a claude told to
///   resume a session it holds no log for refuses to start rather than opening one,
///   so it is proved rather than assumed. Grok's store crosses keyed by the
///   *sending* device's name for the sending device's Worktree, so the same call
///   files it under this one's first, and answers no where it cannot — a device
///   that has never run grok in this Worktree being the plain case of that. Codex's
///   crosses to the path it left and needs nothing moved, but nothing names it
///   either: the rollout the id belongs to is searched for in the store, and a
///   rollout that never crossed is a no like the rest. And OpenCode's crosses
///   as one database with a row per session, so the same call looks for the row
///   and brings the directory it records onto this device's Worktree — a store
///   that did not cross, a row of that id that is not in it and a shape this
///   build cannot write each being a no with nothing written. See
///   [`crate::transcript::carried`].
///
/// **And a sixth is known only after the launch**, so it is not here: a harness
/// that is asked to resume and will not. That is the relay's to read, off a
/// resumed session that ended badly having never added a line to the record it
/// was resuming — see [`relay`].
///
/// `home` is the Conversation's own, which is where the log of a session whose
/// Profile shares no memory is.
///
/// **Asked after the memory sync, and the sync asked for more than this session.**
/// The pull composes its question out of every name this Conversation's sessions
/// have had — see [`crate::mirroring::memory`] — which on this device is the crossed
/// Event's name as well as the one the Capture was just opened under. So a store
/// keyed by the session's own name is asked for the session being carried on
/// whatever this launch then turns out to run as: Grok Build's is, a directory per
/// session inside the directory per working directory, and what the name the Capture
/// opened with buys is nothing, there being no session of that name anywhere. Nothing
/// to Claude's either way, whose parts are the two `projects/` entries, and nothing
/// to Codex's, whose rollouts are picked out by the Worktree they name rather than
/// by any id at all — nor to OpenCode's, which crosses as the one database and has
/// no part narrower than that to ask for.
///
/// **And this is where a relaunch's holding off is made good**, which is the one
/// thing a launch does that is not about the launch. A relaunch locks every
/// Question Set it orphans, because the session that asked has gone and the human
/// would be answering into nothing — and it holds off where a conversation is
/// standing to be carried on, because a resume brings that very reader back on
/// another machine. Which of the two it turns out to be is not settled until the
/// memory sync above has run, so it is settled here: a resume names those Sets in
/// its note and leaves them open, and every way of answering no locks them exactly
/// as the relaunch would have. See [`crate::grillings`], where the holding off is.
///
/// `held` is what that caller held and nothing more. A relaunch that locks nothing
/// hands over nothing and nothing is locked here either — an arrival into
/// Implementing leaves an open Set exactly where its relaunch leaves one, and this
/// is not the moment to change that. The **note** is the other way about: it reads
/// what is open off the record, so a session resumed by any of the relaunches is
/// told about the questions it was idling on.
async fn continuing(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation: &store::Conversation,
    pairing: &store::Pairing,
    home: &crate::sandbox::Home,
    attachments: &crate::attachments::Attachments,
    held: Held<'_>,
) -> Option<Continuing> {
    match carried_on(pool, conversation, pairing, home, attachments).await {
        // Said on the Timeline by the launch rather than here — see
        // [`Sessions::start`], which writes it once there is a process. This is a
        // whole launch in front of that, and a sandbox that cannot be built, a
        // terminal that will not open and a spawn that fails each refuse a session
        // between the two: a Notice written here would have said a conversation
        // was picked up where nothing was ever started.
        Carrying::On(continuing) => Some(continuing),

        // The resume is not going to happen, so the reader really has gone, and
        // whatever the caller held for it goes the way a relaunch has always sent
        // it — a launch later than it would otherwise have gone. `held` rather
        // than the record's own reading of what is open: what is made good here
        // is exactly what somebody held off locking, and a relaunch that locks
        // nothing hands over nothing for this to lock.
        //
        // Every way of answering no, the two in front of the decision included: a
        // steer that spent the row between the caller's reading and this one is
        // the human replacing the session, which is the case the caller would
        // have locked for.
        carrying => {
            crate::sets::locking(
                pool,
                held.settlements,
                nudges,
                conversation.id,
                held.sets,
                "the session that asked it is on the machine the work has left",
            )
            .await;

            // And where there was a conversation standing to be carried on, why
            // it was not — which is the whole of what tells the two outcomes
            // apart. [`Carrying::Nothing`] is every ordinary launch and says
            // nothing: no Conversation arrived, so nothing about this session is
            // a fallback from anything.
            if let Carrying::Instead(why, occasion) = carrying {
                crate::carrying::instead(pool, nudges, conversation.id, occasion, &why).await;

                // And the other thing this fallback costs, where the caller
                // handed one over: a Set the human had already answered, whose
                // Answers the session not being carried on was the only thing
                // that was ever going to read. Said beside the reason rather
                // than folded into it — see [`crate::carrying::stranded`] — and
                // only under [`Carrying::Instead`], a launch that had nothing
                // standing being no fallback from anything.
                if let Some(set_id) = held.stranded {
                    crate::carrying::stranded(pool, nudges, conversation.id, set_id).await;
                }
            }

            None
        }
    }
}

/// What a launch made of the conversation that was standing to be carried on:
/// the three answers [`continuing`] has to tell apart.
///
/// Parted from the two things that hang off the answer — the holding a relaunch
/// left for it, and the Notice — so that each way of answering no is one return
/// rather than five each having to remember what the fallback owes.
enum Carrying {
    /// Nothing was standing, which is every ordinary launch there is: no
    /// Conversation arrived, or what arrived has already been carried on from.
    /// Nothing to say and nothing to make good.
    Nothing,

    /// It is being carried on, and this is what that takes.
    On(Continuing),

    /// One was standing and it cannot be, which is Verkstead's own Resume —
    /// unchanged, and nothing lost — with the reason to put on the Timeline and
    /// what left it standing.
    Instead(crate::carrying::Instead, crate::carrying::Occasion),
}

/// The decision itself — [`continuing`]'s middle, with nothing to say about what a
/// caller is holding or about what the Timeline is told.
///
/// What each of its answers means is written up there.
async fn carried_on(
    pool: &SqlitePool,
    conversation: &store::Conversation,
    pairing: &store::Pairing,
    home: &crate::sandbox::Home,
    attachments: &crate::attachments::Attachments,
) -> Carrying {
    // Spent whichever way this comes out, and that is the point of reading it
    // here: the session launched in the moment after an arrival is the one with a
    // conversation to carry on, and the next session of the work is not — so a
    // row left standing because the log had not come across would prime a task
    // session with a note about a move it had already been told about.
    let continued = match store::take_up_the_conversation(pool, conversation.id).await {
        Ok(Some(continued)) => continued,

        // Nothing arrived, or what arrived has been carried on from already.
        Ok(None) => return Carrying::Nothing,

        // And a row that could not be read is the same answer as one that is not
        // there, for want of anything better to say: what a Notice would name is
        // the reason, and the reason is that the reading failed. Said in the log,
        // which is where a store that will not answer belongs.
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = conversation.id, "reading whether this session carries an earlier one's conversation on failed, so it opens one of its own");
            return Carrying::Nothing;
        }
    };

    let running = pairing.profile.agent_type();
    let occasion = crate::carrying::Occasion::of(&continued);

    if continued.agent_type != running {
        return Carrying::Instead(
            crate::carrying::Instead::AnotherHarness {
                ran: continued.agent_type,
                running,
            },
            occasion,
        );
    }

    if line(continued.agent_type, conversation.worktree.as_deref(), &[])
        .resume
        .is_none()
    {
        return Carrying::Instead(
            crate::carrying::Instead::NoResumeLine(continued.agent_type),
            occasion,
        );
    }

    // The switch, ahead of the looking rather than left to come out as a record
    // that is not there. A Profile that shares no memory gives every session a
    // store of its own and empty — which is the rule bound or from a copy, so
    // an arrival under one is a session starting new exactly as the last one did,
    // and saying *the record is not here* about it would name the symptom.
    //
    // **A move's question alone.** A sandbox widened on this device keeps the
    // Conversation's own home, so the log of the session it ended is exactly
    // where the next one looks, shared memory or not.
    if occasion == crate::carrying::Occasion::Arrived && !pairing.profile.memory {
        return Carrying::Instead(
            crate::carrying::Instead::MemoryOff(continued.agent_type),
            occasion,
        );
    }

    // The Worktree is what the note says has moved, and what the harness whose
    // store is keyed by it has its log filed under. A Conversation with none never
    // reaches a launch at all — see [`Sessions::start`], whose sandbox cannot be
    // built without one — so this is a case that cannot happen rather than one
    // guessed at, and where it did happen it is a device with nowhere for the
    // record to be, which is what the reason beside it says.
    let Some(worktree) = conversation.worktree.as_deref() else {
        return Carrying::Instead(
            crate::carrying::Instead::NoRecord(continued.agent_type),
            occasion,
        );
    };

    // And the record itself, which is where the two ways of not having one part:
    // a record that is not there, and one that is there more than once with
    // nothing saying which copy is the conversation — see
    // [`crate::transcript::Missing`].
    let carried =
        match crate::transcript::carried(&pairing.profile, &continued.session_id, worktree, home)
            .await
        {
            Ok(carried) => carried,

            Err(crate::transcript::Missing::Nowhere) => {
                return Carrying::Instead(
                    crate::carrying::Instead::NoRecord(continued.agent_type),
                    occasion,
                );
            }

            Err(crate::transcript::Missing::Diverged) => {
                return Carrying::Instead(
                    crate::carrying::Instead::Diverged(continued.agent_type),
                    occasion,
                );
            }
        };

    // What it is primed with is the occasion's: a move says where the work sits
    // now, an answer says the sandbox changed and where its Answers are, and a
    // cut-off says only that something stopped it and this is it picked up.
    let note = match occasion {
        crate::carrying::Occasion::Arrived => skills::moved(
            &crate::platform::hostname(),
            worktree,
            attached(pool, conversation.id, attachments)
                .await
                .as_deref(),
            &idling_on(pool, conversation.id).await,
        ),
        crate::carrying::Occasion::Widened(set_id) => {
            let (title, added) = crate::answer_additions::widened_with(pool, set_id).await;

            skills::widened(set_id, title.as_deref(), &added)
        }
        crate::carrying::Occasion::Kept(set_id) => {
            let title = crate::answer_additions::titled(pool, set_id).await;

            skills::kept(set_id, title.as_deref())
        }

        // The ids as they stand, rather than [`idling_on`]'s pair: nothing moved
        // and nothing was renumbered, so the id the agent asked under is the id
        // the Set has, and a note saying it twice would be inventing a change.
        crate::carrying::Occasion::CutOff => {
            skills::cut_off(None, &idled_on_here(pool, conversation.id).await)
        }

        // And the one cut-off that is told what stopped it, with the ceiling
        // the row carries: a session mid-turn in the thing that killed it is
        // the one reader ADR-0030's silence is wrong for (ADR-0032).
        crate::carrying::Occasion::RanOutOfMemory(bytes) => {
            skills::cut_off(Some(bytes), &idled_on_here(pool, conversation.id).await)
        }
    };

    Carrying::On(Continuing {
        session: continued.session_id,
        note,
        carried,
        occasion,
    })
}

/// Where this device's sessions read the files the human attached, said only
/// where there are files to read (ADR-0020, *Transfer*).
///
/// **The other directory a landing moves.** A Conversation's attachments are at a
/// path made of the Data Directory and the Conversation's id, and a record that
/// lands takes an id of this device's inside a Data Directory of this device's —
/// so on the platforms that give a session that directory where it really is, the
/// path a resumed agent is carrying is the sending machine's. An ordinary session
/// is told the right one by [`skills::attached`], which is the listing a resumed
/// one is the single session never to get.
///
/// `None` for a Conversation with nothing attached, which is most of them and
/// which the note says nothing to at all — and for a read that failed, that being
/// a note without one line rather than a resume that did not happen. Said in the
/// log.
async fn attached(
    pool: &SqlitePool,
    conversation_id: i64,
    attachments: &crate::attachments::Attachments,
) -> Option<PathBuf> {
    match store::attachments(pool, conversation_id).await {
        Ok(files) if files.is_empty() => None,

        Ok(_) => Some(attachments.inside(Platform::HERE, conversation_id)),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether a carried conversation has files attached failed, so the note it is primed with says nothing about where they are now");
            None
        }
    }
}

/// The Question Sets a session cut off on this device was idling on, by the one
/// id each of them has.
///
/// [`idling_on`] without the map, and that is the whole difference: a cut-off
/// session asked its questions here, under these ids, and the Set it is coming
/// back for is the row it asked for. There is no landing to have renumbered
/// anything, so there is no second name to tell it about — and a note that
/// offered one would be describing a move that never happened.
///
/// The same narrow reading of what is open: a Set already answered is one the
/// agent has read, and a Deferred Ask never had anybody waiting on it. A Timeline
/// that cannot be read leaves the note without its Set lines, said in the log —
/// which is worth more than a resume that did not happen.
async fn idled_on_here(pool: &SqlitePool, conversation_id: i64) -> Vec<i64> {
    match store::timeline(pool, conversation_id).await {
        Ok(timeline) => crate::sets::open(&timeline, crate::sets::Open::Idled),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a cut-off session was idling on failed, so the note it is carried on with says nothing about its Question Sets");
            Vec::new()
        }
    }
}

/// And each of the Question Sets the resumed session was idling on, said the way
/// the note says it: by the id it has here, and by the id it was asked under
/// (ADR-0020, *Transfer*).
///
/// **Both, because each is a name in a different place.** The landing numbered
/// every Set of the arriving Conversation afresh, so the ids on this Timeline are
/// this device's; the ids the agent has in its own context are the other device's,
/// and they are the only names it knows its questions by. The landing wrote the map
/// between them down as it walked — see [`store::sets_as_they_landed`] — and this
/// reads it back.
///
/// **Which is read off the record rather than taken from what a relaunch held**,
/// unlike the locking: a relaunch that locks nothing still leaves an agent coming
/// back to a question with no wait in front of it, and that is a session to tell.
/// The reading is [`crate::sets::open`]'s narrow one — a Set the human answered
/// before the move is one the agent has already read, and a Deferred Ask never had
/// anybody waiting on it.
///
/// A map that cannot be read leaves every line naming the id the Set has here and
/// nothing else, which is the half that does the work: it is what `verkstead
/// answers` takes. A Timeline that cannot be read leaves the note without its Set
/// lines, which is worth more than a resume that did not happen — both said in the
/// log.
async fn idling_on(pool: &SqlitePool, conversation_id: i64) -> Vec<skills::CarriedSet> {
    let open = match store::timeline(pool, conversation_id).await {
        Ok(timeline) => crate::sets::open(&timeline, crate::sets::Open::Idled),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a carried conversation was idling on failed, so the note it is primed with says nothing about its Question Sets");
            return Vec::new();
        }
    };

    if open.is_empty() {
        return Vec::new();
    }

    let landed = match store::sets_as_they_landed(pool, conversation_id).await {
        Ok(landed) => landed,

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what the Question Sets of a carried conversation landed as failed, so the note names them by the ids they have here alone");
            HashMap::new()
        }
    };

    // Inverted, because the map is written the way the landing built it — what a
    // Set was, against what it became — and what is in hand here is what it
    // became.
    let was: HashMap<i64, i64> = landed.into_iter().map(|(was, now)| (now, was)).collect();

    open.into_iter()
        .map(|now| skills::CarriedSet {
            was: was.get(&now).copied(),
            now,
        })
        .collect()
}

/// A name for a session about to be started: a version 4 UUID, which is what
/// claude will take as a session id and nothing else is.
///
/// Verkstead picks it rather than reading back whatever the agent chose, because
/// what the name is *for* is finding the log the agent keeps of its own
/// conversation — see [`store::session_id`]. The alternative is working out the
/// name the backend would have picked, which is somebody else's private
/// algorithm and free to change under us; a name we chose ourselves cannot.
///
/// Sixteen bytes from the operating system's own generator and nothing around
/// it, for the reason a prefilled branch name is picked the same way: there is
/// no distribution to sample and no sequence to reproduce here either.
///
/// `None` where the generator would not answer, which is a machine in a state
/// nothing here can improve. The session then runs unnamed and picks its own id,
/// its Timeline Event records no name, and what it said is read back off the
/// Capture — the same as for every agent that keeps no log at all.
fn session_name() -> Option<String> {
    crate::settings::minted_uuid().ok()
}

/// Where a running session's output goes: the Timeline Event it is written into,
/// and the Conversation that Event is on.
///
/// The two travel together everywhere below, because both are needed at every
/// write: the store is written by the Event, and the Nudge saying so is scoped
/// by the Conversation (ADR-0009).
#[derive(Debug, Clone, Copy)]
struct Printing {
    conversation_id: i64,
    event_id: i64,
}

/// Follow a session until it is over, putting what it prints on the Timeline as
/// it arrives — and, where it keeps a log of its own conversation, following
/// that too.
///
/// The two are followed by the one loop because they move together and on the
/// same cadence: the loop is awake every [`FLUSH_EVERY`] to write down what the
/// session printed, and the log it is writing beside that has grown by the same
/// amount of the session's talking. `tail` is `None` where there is no log to
/// look for, which is every session Verkstead could not name.
///
/// `reading` arrives part-written rather than fresh, because the Capture is
/// older than the session: it may already hold a line of Verkstead's own about
/// the boundary that was written before the agent got its terminal — see
/// [`verkstead_says`]. Carried in rather than started here so that the count
/// and the last line the Timeline shows go on from what is there instead of
/// beginning again at the agent's first byte.
///
/// `idle` is told about everything read rather than everything written down:
/// what it is judging is whether the session is still working, and a redraw the
/// summariser throws away is a session working.
///
/// The session's Screen is fed the same text, and immediately rather than every
/// [`FLUSH_EVERY`]. The store is a record and half a second is nothing to one;
/// the Screen is a terminal somebody may be watching, and half a second is a
/// long time to watch a terminal not move.
///
/// And the Screen is fed *before* the judgement is told, because on a backend
/// judged by what it draws the two are one act: the frame that says a session is
/// back at its prompt is drawn by the very text that arrived.
///
/// And `watches` are fed the same text a third time, watching for the two
/// things a session says that are about the account rather than about the
/// work — see [`Watches`].
///
/// The one thing this loop announces that is not something it wrote down is the
/// session falling idle, and then waking: a page draws a session that has
/// stopped differently from one getting on with it, and going idle is
/// precisely when a session stops producing the Nudges that would carry the
/// news. So both crossings are announced on the Conversation's own kind, once
/// each — into idle when the judgement says so, and out of it on the first thing
/// read that says it is working again. The waking one is for the sidebar alone:
/// what a session prints is announced on the Screen's kind, which reaches the
/// Conversation being watched and not the list of them.
///
/// What comes back is how it ended, which is what whoever is driving decides
/// between carrying on and stopping by.
///
/// One parameter per thing the loop reads or writes, which is what makes the
/// list long: gathering them would be a struct built at one call site and taken
/// apart at the top of this, which is the same list said twice.
/// The two watchers a session's records are read by for news of its account:
/// its window spent — see [`crate::limits`] — and its login gone — see
/// [`crate::signouts`].
struct Watches {
    limits: crate::limits::Watch,
    signouts: crate::signouts::Watch,
}

impl Watches {
    fn printed(&mut self, text: &str) {
        self.limits.printed(text);
        self.signouts.printed(text);
    }

    /// Both looked at, every time, whatever the first finds: each holds what it
    /// has not yet read, and a look skipped is a line left to be read twice.
    /// `true` is *end the session*, from either.
    async fn look(
        &mut self,
        pool: &SqlitePool,
        nudges: &Nudges,
        drawn: &str,
        said: Option<&str>,
    ) -> bool {
        let out_of_window = self.limits.look(pool, nudges, drawn, said).await;
        let signed_out = self.signouts.look(pool, nudges, drawn, said).await;

        out_of_window || signed_out
    }
}

#[allow(clippy::too_many_arguments)]
async fn relay(
    pool: &SqlitePool,
    nudges: &Nudges,
    printing: Printing,
    session: &mut Launched,
    mut reading: Reading,
    idle: &Idle,
    mut tail: Option<Tail>,
    resuming: Option<Resuming>,
    mut watches: Watches,
    mut reporting: Option<crate::escapes::Watch>,
    mut stopping: oneshot::Receiver<()>,
    bounded: Option<&Ceiling>,
) -> Ended {
    // The Event alone here: what this loop says for itself it says in the log,
    // and everything it writes down is written by [`flush`] and [`summarise`],
    // which take the whole of `printing` because a Nudge needs the other half.
    let Printing { event_id, .. } = printing;

    let Launched {
        terminal,
        child,
        screen,
        spawned,
    } = session;

    let mut buffer = vec![0u8; CHUNK];
    let mut pending = String::new();
    let mut flushed = Instant::now();
    let mut tailed = Instant::now();
    let mut ending = false;

    // Whether the session has already been said to have stopped, so that it is
    // said once per silence rather than every time round the loop.
    let mut announced = false;

    loop {
        let deadline = tokio::time::Instant::from_std(flushed + FLUSH_EVERY);
        let following = tokio::time::Instant::from_std(tailed + FLUSH_EVERY);
        let idling = tokio::time::Instant::from_std(idle.crossing());

        tokio::select! {
            read = terminal.read(&mut buffer) => match read {
                // The far end of the terminal is closed, which is the session
                // gone.
                Ok(0) => break,
                Ok(taken) => {
                    let text = reading.take(&buffer[..taken]);

                    // What the session said about itself in it, where this
                    // backend says anything: nought, one or several reports,
                    // this being a read off a terminal rather than a message
                    // queue — see [`crate::escapes`].
                    let said = reporting
                        .as_mut()
                        .map(|reporting| reporting.printed(&text))
                        .unwrap_or_default();

                    // The grid first and the judgement off it, which on a
                    // backend read by what it draws is one act — see [`Idle`].
                    // The last state reported goes with it, that being where
                    // the session had got to by the end of what arrived.
                    screen.printed(&text);
                    idle.printed(screen, said.last().map(|said| said.state));

                    // And the id the first report that carried one named, which
                    // is the row this session turned out to be in its harness's
                    // store. Handed to whatever is following that store, which
                    // is what puts it on the record — the finder there answers
                    // the same question, and is what a session that never
                    // reports an id is left with. See
                    // [`crate::transcript::Tail::said_its_name`].
                    if let Some(tail) = tail.as_mut()
                        && let Some(session) = said.iter().find_map(|said| said.session.as_deref())
                    {
                        tail.said_its_name(session);
                    }

                    // Coming back out of the silence is a crossing too, and the
                    // sidebar hears about it on nothing else: what a session
                    // prints is announced on the Screen's kind, which reaches
                    // the Conversation being watched rather than the list of
                    // them. Said once, on the way out — and only where what
                    // arrived was the session going back to work, because a TUI
                    // repainting the prompt it is sitting at has printed
                    // without waking.
                    if announced && !idle.idling() {
                        announced = false;

                        nudges.announce(Nudge::Conversation {
                            conversation: printing.conversation_id,
                        });
                    }

                    watches.printed(&text);
                    pending.push_str(&text);
                }
                Err(error) => {
                    tracing::error!(error = ?error, event_id, "reading a session's output failed");
                    break;
                }
            },
            _ = tokio::time::sleep_until(deadline), if !pending.is_empty() => {
                flush(pool, nudges, printing, &mut pending, &reading, told(&tail)).await;
                // On the same cadence as the flush, and after it: what is being
                // looked for is in what was just written down, and a stop the
                // Timeline had no output under would be a wait with nothing
                // above it saying where the session had got to.
                //
                // A limit found there stops the run and ends this session, in
                // that order — see [`crate::limits`], which writes the stop and
                // leaves the ending here because this is the task it is running
                // inside.
                if watches
                    .look(
                        pool,
                        nudges,
                        &screen.drawn(),
                        tail.as_ref().and_then(Tail::latest),
                    )
                    .await
                    && !ending
                {
                    ending = true;
                    end_the_sandbox(child, event_id);
                }

                flushed = Instant::now();
            }
            _ = tokio::time::sleep_until(following), if tail.is_some() => {
                // Summarised on the poll that moved it rather than waiting for
                // the next flush: an agent that has stopped to think is one
                // whose terminal has gone quiet, and that is exactly when the
                // row saying what it last said is being read.
                if let Some(followed) = tail.as_mut()
                    && followed.poll(pool, nudges, event_id).await
                {
                    summarise(pool, nudges, printing, &reading, told(&tail)).await;

                    // The other record a session leaves behind, looked at the
                    // moment it moves: a backend that says its window is spent
                    // in its own log and not on its display would otherwise go
                    // unnoticed until the terminal happened to say something.
                    if watches
                        .look(
                            pool,
                            nudges,
                            &screen.drawn(),
                            tail.as_ref().and_then(Tail::latest),
                        )
                        .await
                        && !ending
                    {
                        ending = true;
                        end_the_sandbox(child, event_id);
                    }
                }

                tailed = Instant::now();
            }
            // A wait declared or cleared, which moves the judgement with nothing
            // arriving: a session sitting idle that has just declared one is at
            // work again, and the sidebar hears so. One declared by a session at
            // work changes nothing anybody sees, and going idle once a wait is
            // cleared or runs out is the arm below's, off a crossing read afresh.
            () = idle.rejudged() => {
                if announced && !idle.idling() {
                    announced = false;

                    nudges.announce(Nudge::Conversation {
                        conversation: printing.conversation_id,
                    });
                }
            }
            // Read again as it fires rather than taken on the deadline's word: a
            // wait declared since the deadline was read has moved the crossing,
            // and the next time round reads the new one.
            _ = tokio::time::sleep_until(idling), if !announced => {
                if !idle.idling() {
                    continue;
                }

                announced = true;

                // The row on the Timeline and the sidebar card alike, which is
                // what the Conversation's own kind reaches. Nothing was written
                // — this is the one Nudge that is about a session having done
                // nothing.
                nudges.announce(Nudge::Conversation {
                    conversation: printing.conversation_id,
                });
            }
            _ = &mut stopping, if !ending => {
                ending = true;
                end_the_sandbox(child, event_id);
            }
        }
    }

    let last = reading.finish();
    screen.printed(&last);
    pending.push_str(&last);

    flush(pool, nudges, printing, &mut pending, &reading, told(&tail)).await;

    // And no look at it, deliberately: everything from here down is a session
    // that has gone. A limit in a session's last words is one it did not come
    // back from, which is the stop whoever is driving is about to write — and a
    // stop written here would be the run stopped on two things at once, with
    // Resume launching nothing.

    // Reaped, and how long it lived read off the same moment: what the two
    // together are for is the session that printed nothing, where there is
    // nothing else to say what it did with its life.
    let reaped = child.wait().await;
    let lived = spawned.elapsed();

    // `ending` first, because a session Verkstead killed exits by a signal and
    // that is not a session that went wrong: it is the step having landed.
    let ended = match &reaped {
        Ok(_) if ending => Ended::Stopped,
        Ok(status) if status.success() => Ended::Well,
        Ok(status) => {
            tracing::warn!(event_id, %status, "a session ended badly");

            // Worded here rather than by whoever reads it, because this is where
            // the two ways of ending badly are still told apart: a status is a
            // number the agent chose, and no status at all is a process something
            // else killed.
            Ended::Badly(match status.code() {
                Some(code) => format!("exited with status {code}"),
                None => killed(*status),
            })
        }
        Err(error) => {
            tracing::error!(error = ?error, event_id, "a session could not be reaped");
            Ended::Unknown
        }
    };

    // And written down against the Event, for the stop somebody may be about to
    // write off it: a session that said nothing at all leaves its exit code and
    // its lifetime as the only evidence there is — see [`store::end_session`],
    // and [`crate::stopping`], which is what reads it.
    //
    // **And whether it ever printed a byte**, which is the half of it only this
    // can say. A Capture is not the session's alone — Verkstead writes a line of
    // its own into one before the agent has a terminal, on the platform whose
    // boundary is written — so an empty Capture is no longer what tells a
    // session with nothing to show. What is read here is the session's own
    // bytes and nothing else: [`Idle`] is told about what came off the terminal
    // and never about [`verkstead_says`].
    //
    // **And whether it was a Memory Kill**, which is the one of the four that
    // cannot be read off the process at all: a session the kernel killed for
    // memory exits by signal with no code, and so does one killed for anything
    // else. What tells them apart is a count in the cgroup the session ran in —
    // see [`Ceiling::passed`] — and that cgroup goes the moment the close below
    // lets go of it, so this is the one place the question can be asked.
    // Nothing acts on it here: a Memory Kill is carried on by the server itself,
    // off this row (ADR-0032).
    //
    // Not for a session Verkstead ended itself, which is the one ending that is
    // not a session going wrong: its step had landed, or the human pressed
    // something, and how it exited is no part of either — whatever its cgroup
    // says, a session that was stopped on purpose was not killed for what it
    // took.
    //
    // A store that will not take it costs the four facts rather than anything
    // else: what is happening here is a session ending, and the ending stands
    // whatever this row says.
    if !ended.on_purpose() {
        let code = reaped
            .as_ref()
            .ok()
            .and_then(std::process::ExitStatus::code);

        let memory_killed = bounded.and_then(Ceiling::passed);

        if let Some(bytes) = memory_killed {
            tracing::warn!(
                event_id,
                bytes,
                "a session was killed by the kernel for passing its memory ceiling"
            );
        }

        if let Err(error) = store::end_session(
            pool,
            event_id,
            code,
            lived,
            idle.said_anything(),
            memory_killed,
        )
        .await
        {
            tracing::error!(error = ?error, event_id, "recording how a session ended failed");
        }
    }

    // And the last of the log, after the process that was writing it has been
    // reaped rather than when its terminal closed: an agent's final lines are
    // written on its way out, and a poll that stopped at the terminal would
    // leave a Transcript ending before the session did.
    //
    // Which is also why the summary is written again here. Those final lines
    // are ordinarily the whole point of the row — an agent says what it did as
    // it goes — and by now there is no output left to carry them.
    if let Some(followed) = tail.as_mut()
        && followed.poll(pool, nudges, event_id).await
    {
        summarise(pool, nudges, printing, &reading, told(&tail)).await;
    }

    // And where this session was the harness's own resume and the harness would
    // not have it, the one reason a carried conversation falls through that
    // nothing could know before the launch — see [`Resuming`], where what says so
    // is argued.
    //
    // Last, and after the final poll above rather than before it: what it turns
    // on is whether anything was ever added to the record being resumed, and the
    // lines an agent writes on its way out arrive at exactly that poll.
    if let Some(resuming) = resuming
        && matches!(ended, Ended::Badly(_))
        && tail.as_ref().and_then(Tail::turns).is_none()
    {
        refused(pool, nudges, printing.conversation_id, resuming).await;
    }

    ended
}

/// A session launched as the harness's resume of an earlier one, as the relay
/// holds one: what to say if the harness would not have it, and what to settle.
///
/// **`None` is every session but one**, and the one is the launch after an
/// arrival that found everything it needed — see [`continuing`]. So the reading
/// below costs an ordinary session nothing at all.
struct Resuming {
    /// Which harness was asked and what it was asked to resume, already worded:
    /// the refusal is the one [`crate::carrying::Instead`] the launch cannot
    /// write for itself.
    why: crate::carrying::Instead,

    /// And what left the conversation standing to be carried on, which the
    /// Notice is worded by.
    occasion: crate::carrying::Occasion,

    /// And the channel a Set settled is announced on, so that a wait held on one
    /// of the Sets this launch left open ends rather than sitting out its window.
    /// [`Held`]'s own, carried this far for the same reason it was carried there.
    settlements: store::Settlements,
}

/// What a refused resume owes the record: the Notice saying the session in front
/// of the human is Verkstead's own Resume after all, and the Question Sets that
/// were held open for a reader who never came back.
///
/// **Read off the ending rather than off anything the harness said**, because
/// what a harness prints when it will not resume is that harness's wording and
/// free to change under us — see ADR 0006. What is read instead is the shape:
/// the session ended badly, and nothing was ever added to the record it was
/// launched to carry on. A resume that took would have written into that record
/// as it worked; one that never started wrote nothing, which is the same thing
/// said about the file rather than about the screen.
///
/// **The Sets are the reversal put back.** A relaunch locks every Set it orphans
/// and this launch held them open, the resume being about to bring that reader
/// back on this machine — and it did not, so they are locked exactly as the
/// relaunch would have locked them. Read off the record here rather than taken
/// from what was held: this is a moment later than the launch, and what is open
/// now is what is open now.
///
/// **And Verkstead's own Resume is what takes the work up from here**, by the
/// standing route rather than a new one: the row that said a conversation was to
/// be carried on was spent by the launch that has just failed, so the next
/// session started for this Conversation is a session of its own, primed from
/// the record. Which is what the Notice says has happened.
async fn refused(pool: &SqlitePool, nudges: &Nudges, conversation_id: i64, resuming: Resuming) {
    crate::carrying::instead(
        pool,
        nudges,
        conversation_id,
        resuming.occasion,
        &resuming.why,
    )
    .await;

    let open = match store::timeline(pool, conversation_id).await {
        Ok(timeline) => crate::sets::open(&timeline, crate::sets::Open::Idled),

        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading what a refused resume had been holding open failed, so nothing was locked");
            return;
        }
    };

    crate::sets::locking(
        pool,
        &resuming.settlements,
        nudges,
        conversation_id,
        &open,
        "the harness would not resume the session that asked it",
    )
    .await;
}

/// End the sandbox a session runs in, which is what reaches the session itself:
/// bwrap's child is the first process of a namespace of its own, and a namespace
/// whose first process is gone is a namespace with nothing left in it.
///
/// Asked for rather than waited on — the relay reads the terminal to its close
/// and reaps the child on its way out, which is the one place a session is ever
/// waited for. Its two callers are the word from outside that a session is to
/// end, and a stop the relay itself has just written for an exhausted window.
///
/// Nothing is refused for. A child that will not take the signal is one already
/// gone, which is the same instruction arriving too late to be needed.
fn end_the_sandbox(child: &mut Child, event_id: i64) {
    if let Err(error) = child.start_kill() {
        tracing::error!(error = ?error, event_id, "a session would not be ended");
    }
}

/// What the session's log says of it, for the summary the Timeline reads —
/// nothing at all where there is no log to follow.
fn told(tail: &Option<Tail>) -> Told<'_> {
    match tail {
        Some(tail) => Told {
            turns: tail.turns(),
            said: tail.latest(),
        },
        None => Told::default(),
    }
}

/// Put one line of Verkstead's own into a session's Capture.
///
/// **Which is a thing a Capture holds, and the only one** — see CONTEXT.md's
/// **Capture**, which allows for it. Everything else in one came off the
/// session's terminal, the Rescue's typed line included, and this is Verkstead
/// saying something *about* the session where the human is already looking: the
/// boundary being written before the agent has a terminal at all, and the
/// reason a launch that failed has nothing else to show for itself. Both are
/// things the log has always said and nobody opens a log from a phone.
///
/// Through the same [`Reading`] the terminal's bytes go through, so the line is
/// counted and summarised like anything else the Event holds and the row reads
/// it while there is nothing else to read. Ended the way a terminal ends a line,
/// because what the Capture is played back through is one.
///
/// A store that will not take it costs the line rather than the launch: what is
/// happening here is a session starting, and nothing about it turns on this.
async fn verkstead_says(
    pool: &SqlitePool,
    nudges: &Nudges,
    printing: Printing,
    reading: &mut Reading,
    line: &str,
) {
    let Printing {
        conversation_id,
        event_id,
    } = printing;

    let text = reading.take(format!("{line}\r\n").as_bytes());

    match store::append_capture(pool, event_id, &text, &reading.summary(Told::default())).await {
        Err(error) => {
            tracing::error!(error = ?error, event_id, "keeping Verkstead's own line about a session failed")
        }

        // The Conversation's own kind rather than the Screen's: there is no
        // Screen yet — this is said before the session has a terminal — and
        // what moved is the Timeline and the row over it.
        Ok(()) => nudges.announce(Nudge::Conversation {
            conversation: conversation_id,
        }),
    }
}

/// Put what has been printed since last time in the store, and tell whoever is
/// watching that it is there.
///
/// `told` is what the session's agent has said and how many turns it has taken,
/// off the log it keeps of its own conversation — which is what the Timeline row
/// is summarised by where there is one, see [`Reading::summary`].
async fn flush(
    pool: &SqlitePool,
    nudges: &Nudges,
    printing: Printing,
    pending: &mut String,
    reading: &Reading,
    told: Told<'_>,
) {
    if pending.is_empty() {
        return;
    }

    let Printing {
        conversation_id,
        event_id,
    } = printing;

    match store::append_capture(pool, event_id, pending, &reading.summary(told)).await {
        // Kept rather than dropped: the next flush carries it, and a store that
        // is briefly unwritable should cost latency rather than a hole in a
        // record nothing can go back and fill.
        Err(error) => {
            tracing::error!(error = ?error, event_id, "keeping a session's output failed")
        }
        Ok(()) => {
            pending.clear();
            // What the session printed, which is what both the Capture and the
            // Screen painted from it are read back off.
            nudges.announce(Nudge::Screen {
                conversation: conversation_id,
            });
        }
    }
}

/// Say again what the Timeline row reads, where the session said something
/// without printing anything to carry it.
///
/// The other half of [`flush`], and the two are the same write: what a session
/// says reaches the Transcript and what it prints reaches the Capture, and the
/// row is a line about both. A session that has stopped to think has moved one
/// and not the other.
async fn summarise(
    pool: &SqlitePool,
    nudges: &Nudges,
    printing: Printing,
    reading: &Reading,
    told: Told<'_>,
) {
    let Printing {
        conversation_id,
        event_id,
    } = printing;

    match store::summarise_capture(pool, event_id, &reading.summary(told)).await {
        Err(error) => {
            tracing::error!(error = ?error, event_id, "summarising a session failed")
        }
        // The row on the Timeline and nothing under it: what moved is the line
        // saying what the session is doing, which is the Conversation's own.
        Ok(()) => nudges.announce(Nudge::Conversation {
            conversation: conversation_id,
        }),
    }
}

/// How a session with no exit status ended, for [`Ended::Badly`]: the signal
/// that killed it, by number.
///
/// The number alone rather than the status's own words, which on Unix read as
/// `signal: 9 (SIGKILL)` and set inside a sentence's brackets of their own made
/// a line of nested ones.
#[cfg(unix)]
fn killed(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;

    match status.signal() {
        Some(signal) => format!("was killed by signal {signal}"),
        None => "was killed".to_owned(),
    }
}

/// And off Unix, where every exit carries a code and this is never reached.
#[cfg(not(unix))]
fn killed(_status: std::process::ExitStatus) -> String {
    "was killed".to_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// The Conversation every line below is built for.
    ///
    /// Any id does: what it names is the directory a prompt would be written
    /// into, and that is one platform's business — see [`Agents::argv`].
    const CONVERSATION: i64 = 7;

    impl Agents {
        /// [`Agents::argv`] for [`CONVERSATION`], with the line it always has.
        ///
        /// The `None` that method can answer is a prompt that could not be
        /// written down, which is a thing only the platform that writes one to
        /// a file can do. Every case here but that platform's own keeps its
        /// prompt on the command line, so every one of them has a line.
        fn launched(
            &self,
            pairing: &store::Pairing,
            prompt: &str,
            session: Option<&str>,
            worktree: Option<&Path>,
        ) -> Vec<String> {
            self.told(pairing, prompt, session, Named::Opening, worktree)
        }

        /// And the same line where the session named is one this launch is
        /// **continuing** rather than opening — see [`Named`].
        fn resumed(
            &self,
            pairing: &store::Pairing,
            prompt: &str,
            session: Option<&str>,
            worktree: Option<&Path>,
        ) -> Vec<String> {
            self.told(pairing, prompt, session, Named::Continuing, worktree)
        }

        /// Both of them, and the one thing that differs between them.
        fn told(
            &self,
            pairing: &store::Pairing,
            prompt: &str,
            session: Option<&str>,
            named: Named,
            worktree: Option<&Path>,
        ) -> Vec<String> {
            self.argv(CONVERSATION, pairing, prompt, session, named, worktree, &[])
                .expect("a prompt that stays on the command line is always a line")
        }
    }

    fn profile() -> store::Profile {
        store::Profile {
            id: "1".to_owned(),
            name: Some("fable".to_owned()),
            account: store::Account::Claude {
                claude_dir: PathBuf::from("/srv/accounts/fable/.claude"),
                config_file: PathBuf::from("/srv/accounts/fable/.claude.json"),
            },
            models: vec!["claude-fable-5".to_owned(), "claude-opus-5".to_owned()],
            memory: true,
            unbound: None,
            minted: None,
        }
    }

    /// That Profile, paired with the second of its models — so the argv below
    /// says the pick and not the list.
    fn pairing() -> store::Pairing {
        store::Pairing {
            profile: profile(),
            model: Some("claude-opus-5".to_owned()),
        }
    }

    /// And the same on the second backend: one home, and the model its account
    /// can launch.
    fn codex_pairing() -> store::Pairing {
        store::Pairing {
            profile: store::Profile {
                id: "2".to_owned(),
                name: Some("work".to_owned()),
                account: store::Account::Codex {
                    home: PathBuf::from("/srv/accounts/work/.codex"),
                },
                models: vec!["gpt-5-codex".to_owned()],
                memory: true,
                unbound: None,
                minted: None,
            },
            model: Some("gpt-5-codex".to_owned()),
        }
    }

    /// And on the third, whose account is one home as the second's is.
    fn grok_pairing() -> store::Pairing {
        store::Pairing {
            profile: store::Profile {
                id: "3".to_owned(),
                name: Some("xai".to_owned()),
                account: store::Account::Grok {
                    home: PathBuf::from("/srv/accounts/work/.grok"),
                },
                models: vec!["grok-4.6".to_owned()],
                memory: true,
                unbound: None,
                minted: None,
            },
            model: Some("grok-4.6".to_owned()),
        }
    }

    /// And on the fourth, whose model is the `provider/model` string the human
    /// typed on the Profile and whose home is the directory opencode's XDG
    /// paths resolve inside.
    fn opencode_pairing() -> store::Pairing {
        store::Pairing {
            profile: store::Profile {
                id: "4".to_owned(),
                name: Some("zen".to_owned()),
                account: store::Account::OpenCode {
                    home: PathBuf::from("/srv/accounts/zen/opencode"),
                },
                models: vec!["opencode/big-pickle".to_owned()],
                memory: true,
                unbound: None,
                minted: None,
            },
            model: Some("opencode/big-pickle".to_owned()),
        }
    }

    /// And an Antigravity CLI one, whose account is one `~/.gemini`.
    fn agy_pairing() -> store::Pairing {
        store::Pairing {
            profile: store::Profile {
                id: "5".to_owned(),
                name: None,
                account: store::Account::Agy {
                    home: PathBuf::from("/srv/accounts/gemini/.gemini"),
                },
                models: vec!["gemini-pro".to_owned()],
                memory: true,
                unbound: None,
                minted: None,
            },
            model: Some("gemini-pro".to_owned()),
        }
    }

    /// The Worktree a session of either fixture is launched in, which is the
    /// directory codex is told to trust.
    ///
    /// **With a dot in it**, and that is the point: a Worktree is named for its
    /// Repo and the branch it holds, and either may carry one. Codex splits a
    /// `-c` key on every dot and does not stop at the quotes, so a path like
    /// this one is what tells a trust pre-seed that lands from one that leaves
    /// the session sitting on the trust prompt for ever.
    const WORKTREE: &str = "/srv/worktrees/verkstead-rate-limiting-v1.2";

    fn worktree() -> Option<&'static Path> {
        Some(Path::new(WORKTREE))
    }

    /// A server's own: the binary is the Profile's agent type's, with nothing
    /// standing where it goes.
    ///
    /// **Told which platform it is on rather than reading the runner's.** What
    /// nearly every test below asks about is the line a backend takes, and one
    /// of the three platforms does not put the prompt on that line at all — see
    /// [`Agents::argv`]. Read off the machine, the same assertions would be
    /// about two different lines depending on which runner ran them; the arm
    /// that writes the prompt down is asked for by name, by [`on`].
    fn real(state: &std::path::Path) -> Agents {
        Agents::new(
            Homes::on(Platform::Linux, PathBuf::from("/home/verkstead"), state),
            Reachable::at("127.0.0.1:8422".parse().unwrap()),
            SandboxConfig::default(),
            // What the argv is built from is not the sandbox, so this asks for
            // no cache at all rather than making one somewhere.
            BuildCache::none(),
            Skills::installed(Platform::Linux, state).expect("this binary carries skills"),
            // A test harness is its own executable, and what a sandbox does with
            // one is bind it: any file that is really there will do where nothing
            // here runs it.
            Executable::of_the_server(state),
            Handoffs::under(state),
            Attachments::under(state),
            Settings::in_data_dir(state),
        )
    }

    /// And the same with `agent` standing where every type's binary goes.
    fn agents(agent: Vec<String>, state: &std::path::Path) -> Agents {
        Agents {
            agent: Some(agent),
            ..real(state)
        }
    }

    /// The prompt is what the grilling starts from, and an interactive claude
    /// takes what it is to start on as a positional argument.
    #[test]
    fn a_session_runs_the_pairings_model_on_the_prompt() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["claude".to_owned()], state.path()).launched(
            &pairing(),
            "# Rate limiting\n",
            None,
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "claude".to_owned(),
                "--model".to_owned(),
                "claude-opus-5".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--dangerously-skip-permissions".to_owned(),
            ]
        );
    }

    /// And a Conversation that chose its Profile before there was a model to
    /// choose beside it runs on the one that Profile carries, which is how
    /// everything chosen before pairings existed goes on working.
    #[test]
    fn an_unpaired_choice_runs_on_the_profiles_own_model() {
        let state = tempfile::tempdir().unwrap();
        let unpaired = store::Pairing {
            profile: profile(),
            model: None,
        };
        let argv = agents(vec!["claude".to_owned()], state.path()).launched(
            &unpaired,
            "# Rate limiting\n",
            None,
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "claude".to_owned(),
                "--model".to_owned(),
                "claude-fable-5".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--dangerously-skip-permissions".to_owned(),
            ]
        );
    }

    /// And a named session says so on the same line, after the prompt — see
    /// [`Agents::argv`] for why the end is where it goes.
    #[test]
    fn a_named_session_is_run_under_the_name_it_was_given() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["claude".to_owned()], state.path()).launched(
            &pairing(),
            "# Rate limiting\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "claude".to_owned(),
                "--model".to_owned(),
                "claude-opus-5".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--session-id".to_owned(),
                "d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12".to_owned(),
                "--dangerously-skip-permissions".to_owned(),
            ]
        );
    }

    /// And a session **continuing** that same conversation is told to resume it
    /// instead, in the very place the name would have gone — the two being
    /// mutually exclusive, a conversation carried on keeping the id it already
    /// had.
    ///
    /// The prompt stays exactly where it already was, which is what claude takes
    /// as the first message of the conversation it picks up.
    #[test]
    fn a_continued_session_is_told_to_resume_the_one_it_carries_on() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["claude".to_owned()], state.path()).resumed(
            &pairing(),
            "This Conversation has been moved onto another machine\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "claude".to_owned(),
                "--model".to_owned(),
                "claude-opus-5".to_owned(),
                "This Conversation has been moved onto another machine\n".to_owned(),
                "--resume".to_owned(),
                "d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12".to_owned(),
                "--dangerously-skip-permissions".to_owned(),
            ],
            "the resume stands where the session id would have: {argv:?}",
        );
        assert!(
            !argv.iter().any(|argument| argument == "--session-id"),
            "and the name is not said as well: {argv:?}",
        );
    }

    /// And a continued **Grok** session is told the same thing under the same
    /// spelling, its own line's shape being Claude's: the flag and the id where the
    /// name would have gone, and the prompt left positional in front of them.
    ///
    /// The exclusion is grok's own rather than Verkstead's reading of it — grok
    /// 1.0.34 takes `--session-id` for a *new* conversation, refuses one it already
    /// has a session for, and allows it alongside `--resume` only with
    /// `--fork-session`, which a conversation carried on is the opposite of.
    #[test]
    fn a_continued_grok_session_is_told_to_resume_the_one_it_carries_on() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["grok".to_owned()], state.path()).resumed(
            &grok_pairing(),
            "This Conversation has been moved onto another machine\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "grok".to_owned(),
                "-m".to_owned(),
                "grok-4.6".to_owned(),
                "This Conversation has been moved onto another machine\n".to_owned(),
                "--resume".to_owned(),
                "d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12".to_owned(),
                "--always-approve".to_owned(),
                "--sandbox".to_owned(),
                "off".to_owned(),
                "--no-alt-screen".to_owned(),
            ],
            "the resume stands where the session id would have: {argv:?}",
        );
        assert!(
            !argv.iter().any(|argument| argument == "--session-id"),
            "and the name is not said as well: {argv:?}",
        );
    }

    /// And a continued **Codex** session is told it by a **subcommand**, which is
    /// the one line in the table whose shape changes rather than growing an
    /// argument: `resume` straight after the binary, the session id and the prompt
    /// as its positionals in that order, and the ordinary line's whole tail after
    /// them.
    ///
    /// **The tail is the point of the assertion as much as the subcommand is.** A
    /// resumed session is the same session under the same account in the same
    /// Worktree, so the model, the bypass, the file-backed credential store and the
    /// trust pre-seed all come across — a resume without them would come up logged
    /// out and sitting on a trust prompt, which is a run waiting on nobody.
    ///
    /// And one override the ordinary line does not carry: which directory codex
    /// resumes *in*. A carried rollout records the sending device's Worktree, and
    /// codex 0.155.1 stops to ask which of the two directories to use — see
    /// [`CODEX_RESUME_CWD`], which is that question answered with the one the work
    /// is now in.
    #[test]
    fn a_continued_codex_session_is_told_to_resume_by_a_subcommand() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["codex".to_owned()], state.path()).resumed(
            &codex_pairing(),
            "This Conversation has been moved onto another machine\n",
            Some("01a0f0e9-3280-7900-9dda-c7d0920b0735"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "codex".to_owned(),
                "resume".to_owned(),
                "-m".to_owned(),
                "gpt-5-codex".to_owned(),
                "01a0f0e9-3280-7900-9dda-c7d0920b0735".to_owned(),
                "This Conversation has been moved onto another machine\n".to_owned(),
                "--dangerously-bypass-approvals-and-sandbox".to_owned(),
                "--no-alt-screen".to_owned(),
                "-c".to_owned(),
                "cli_auth_credentials_store=\"file\"".to_owned(),
                "-c".to_owned(),
                format!("projects={{\"{WORKTREE}\"={{trust_level=\"trusted\"}}}}"),
                "-c".to_owned(),
                "tui.resume_cwd=\"current\"".to_owned(),
            ],
            "the subcommand leads and the id is the positional in front of the \
             prompt: {argv:?}",
        );
    }

    /// And an ordinary Codex launch carries none of the resume's own half: the
    /// subcommand is not there, and neither is the setting that says which
    /// directory a resume resolves in.
    ///
    /// Which is the whole of why that setting is on the resume rather than in the
    /// line's tail: a launch opening a conversation would be answering a question
    /// nobody had asked it.
    #[test]
    fn an_opening_codex_session_carries_nothing_of_the_resume() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["codex".to_owned()], state.path()).launched(
            &codex_pairing(),
            "# Rate limiting\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert!(
            !argv.iter().any(|argument| argument == "resume"),
            "nothing on an opening line says resume: {argv:?}",
        );
        assert!(
            !argv.iter().any(|argument| argument.contains("resume_cwd")),
            "and nothing on it answers a question about resuming: {argv:?}",
        );
    }

    /// And a continued **OpenCode** session is told it by that backend's own
    /// spelling of the flag, on the shortest line here staying the shortest: the
    /// note under the prompt flag, the session flag with the id where the name
    /// would have gone, and `--standalone` and the approvals behind it.
    ///
    /// **Nothing is added and nothing comes off**, which is what separates this
    /// resume from Codex's. opencode does not ask which directory to resume in: it
    /// resumes in the one its own row records, so what is put right is that row
    /// rather than the line — see [`crate::records::carried`]. And nothing
    /// branches the conversation rather than carrying it on: 2.3.0's `--fork`
    /// belongs to `mini` and the TUI has no such flag.
    ///
    /// The id is the store's own here, as Codex's is: opencode names no session at
    /// launch, so what goes after the flag is what its row turned out to be under.
    #[test]
    fn a_continued_opencode_session_is_told_to_continue_the_one_it_carries_on() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["opencode".to_owned()], state.path()).resumed(
            &opencode_pairing(),
            "This Conversation has been moved onto another machine\n",
            Some("ses_f0ef23221ffeeSzlvZxHdDFSqE"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "opencode".to_owned(),
                "--prompt".to_owned(),
                "This Conversation has been moved onto another machine\n".to_owned(),
                "--session".to_owned(),
                "ses_f0ef23221ffeeSzlvZxHdDFSqE".to_owned(),
                "--standalone".to_owned(),
                "--auto".to_owned(),
            ],
            "the session flag stands where a name would have, and the rest of the \
             line is the one an opening launch gets: {argv:?}",
        );
        assert!(
            !argv.iter().any(|argument| argument == "--fork"),
            "and nothing branches the conversation rather than carrying it on: \
             {argv:?}",
        );
    }

    /// A Profile is launched on the binary its agent type names, so that a
    /// Codex Profile runs codex rather than whatever the first backend was.
    #[test]
    fn a_profile_is_run_on_its_own_agent_types_binary() {
        let state = tempfile::tempdir().unwrap();
        let agents = real(state.path());

        assert_eq!(
            agents
                .launched(&pairing(), "# Rate limiting\n", None, worktree())
                .first()
                .map(String::as_str),
            Some("claude")
        );
        assert_eq!(
            agents
                .launched(&codex_pairing(), "# Rate limiting\n", None, worktree())
                .first()
                .map(String::as_str),
            Some("codex")
        );
        assert_eq!(
            agents
                .launched(&grok_pairing(), "# Rate limiting\n", None, worktree())
                .first()
                .map(String::as_str),
            Some("grok")
        );
        assert_eq!(
            agents
                .launched(&opencode_pairing(), "# Rate limiting\n", None, worktree())
                .first()
                .map(String::as_str),
            Some("opencode")
        );
    }

    /// And the whole of codex's line: the model as `-m`, the prompt as the one
    /// positional, and everything the account and the sandbox need after it.
    ///
    /// No session id, because codex takes none — which is why its log is found
    /// rather than named. The credential store is file-backed because there is
    /// no keyring inside the sandbox, and the Worktree is trusted from the line
    /// rather than from anything written into the Profile's own directory —
    /// trusted as a whole table rather than as a key under one, which is what a
    /// Worktree with a dot in its name needs. See [`WORKTREE`].
    #[test]
    fn a_codex_session_takes_the_line_codex_takes() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["codex".to_owned()], state.path()).launched(
            &codex_pairing(),
            "# Rate limiting\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "codex".to_owned(),
                "-m".to_owned(),
                "gpt-5-codex".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--dangerously-bypass-approvals-and-sandbox".to_owned(),
                "--no-alt-screen".to_owned(),
                "-c".to_owned(),
                "cli_auth_credentials_store=\"file\"".to_owned(),
                "-c".to_owned(),
                format!("projects={{\"{WORKTREE}\"={{trust_level=\"trusted\"}}}}"),
            ]
        );
    }

    /// A Conversation with no worktree is one no session starts in, so what is
    /// left off is the trust of a directory there is none of — and the rest of
    /// the line, the account's own half included, stands.
    #[test]
    fn a_codex_session_with_no_worktree_trusts_nothing() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["codex".to_owned()], state.path()).launched(
            &codex_pairing(),
            "# Rate limiting\n",
            None,
            None,
        );

        assert!(
            !argv.iter().any(|arg| arg.contains("trust_level")),
            "there is no worktree to trust: {argv:?}"
        );
        assert!(
            argv.contains(&"cli_auth_credentials_store=\"file\"".to_owned()),
            "and the account still needs its credential store file-backed: {argv:?}"
        );
    }

    /// And the whole of grok's line: the model as `-m`, the prompt as the one
    /// positional, the session id it is named by after it, and the two bypasses
    /// and the inline screen last.
    ///
    /// The session id because grok is the one backend after Claude that takes
    /// one at launch — which is what makes its log named rather than found —
    /// and it takes it after the positional prompt, which is where this line
    /// builder puts it. Verified against grok 1.0.13, which parsed this line
    /// and got as far as wanting a terminal.
    #[test]
    fn a_grok_session_takes_the_line_grok_takes() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["grok".to_owned()], state.path()).launched(
            &grok_pairing(),
            "# Rate limiting\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "grok".to_owned(),
                "-m".to_owned(),
                "grok-4.6".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--session-id".to_owned(),
                "d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12".to_owned(),
                "--always-approve".to_owned(),
                "--sandbox".to_owned(),
                "off".to_owned(),
                "--no-alt-screen".to_owned(),
            ]
        );
    }

    /// And the whole of opencode's line: the Brief under `--prompt` rather than
    /// as a positional, `--standalone` so the session is whole in itself, and
    /// `--auto` for the approvals — **and no model at all**.
    ///
    /// The flagged prompt is what makes this line a shape of its own — the
    /// positional opencode takes is the project to start in, not the thing to
    /// start on. No session id, because `--session` continues a session or
    /// creates one under that name, so a fresh name would be a session
    /// Verkstead cannot find the store row of: opencode's log is found rather
    /// than named, as codex's is.
    ///
    /// **And the model is not on it**, which is what this backend's line turns
    /// on: opencode 2.3.0's TUI rejects `-m` and `--model` outright — it prints
    /// its help and exits, driven on this very line — so the Pairing's model is
    /// written into the configuration a session is given instead. See
    /// [`Line::model`], and the sandbox suite for the file it lands in.
    #[test]
    fn an_opencode_session_takes_the_line_opencode_takes() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["opencode".to_owned()], state.path()).launched(
            &opencode_pairing(),
            "# Rate limiting\n",
            Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
            worktree(),
        );

        assert_eq!(
            argv,
            vec![
                "opencode".to_owned(),
                "--prompt".to_owned(),
                "# Rate limiting\n".to_owned(),
                "--standalone".to_owned(),
                "--auto".to_owned(),
            ]
        );

        assert!(
            !argv.iter().any(|argument| argument == "-m"
                || argument == "--model"
                || argument == "opencode/big-pickle"),
            "and nothing on it names a model, by any spelling opencode 1.x took: \
             {argv:?}",
        );
    }

    /// An Antigravity CLI session takes agy's own line: the model, the Brief
    /// run as the first turn of an interactive session, the approvals
    /// bypassed, a directory added per Companion Repo, and what the session
    /// needs of agy's settings as a JSON said for this session alone — the
    /// Worktree and every companion trusted, the drawing inline, the running
    /// light and agy's own sandbox off. No session id: agy takes none.
    #[test]
    fn an_agy_session_takes_the_line_agy_takes() {
        let state = tempfile::tempdir().unwrap();
        let companions = [
            PathBuf::from("/state/worktrees/docs-x"),
            PathBuf::from("/state/worktrees/infra-x"),
        ];

        let argv = agents(vec!["agy".to_owned()], state.path())
            .argv(
                CONVERSATION,
                &agy_pairing(),
                "# Rate limiting\n",
                Some("d3b07384-d9a0-4c9b-8f2a-1b7c5e6f0a12"),
                Named::Opening,
                worktree(),
                &companions,
            )
            .unwrap();

        let (settings, line) = argv.split_last().unwrap();

        assert_eq!(
            line,
            [
                "agy",
                "--model",
                "gemini-pro",
                "--prompt-interactive",
                "# Rate limiting\n",
                "--dangerously-skip-permissions",
                "--add-dir",
                "/state/worktrees/docs-x",
                "--add-dir",
                "/state/worktrees/infra-x",
                "--settings",
            ]
        );
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(settings).unwrap(),
            serde_json::json!({
                "toolPermission": "always-proceed",
                "allowNonWorkspaceAccess": true,
                "trustedWorkspaces": [
                    WORKTREE,
                    "/state/worktrees/docs-x",
                    "/state/worktrees/infra-x",
                ],
                "altScreenMode": "never",
                "runningLightSpeed": "off",
                "enableTerminalSandbox": false,
            })
        );
    }

    /// And a launch continuing an agy conversation says `--conversation` and
    /// the id agy gave it, after the Brief, which agy runs as the next turn of
    /// that conversation.
    #[test]
    fn an_agy_session_continues_by_its_conversation() {
        let state = tempfile::tempdir().unwrap();
        let argv = agents(vec!["agy".to_owned()], state.path()).resumed(
            &agy_pairing(),
            "# Rate limiting\n",
            Some("f3bb0089-ec9c-4257-a7b9-41a29ba18dae"),
            worktree(),
        );

        assert_eq!(
            argv[..7],
            [
                "agy",
                "--model",
                "gemini-pro",
                "--prompt-interactive",
                "# Rate limiting\n",
                "--conversation",
                "f3bb0089-ec9c-4257-a7b9-41a29ba18dae",
            ]
        );
    }

    /// Only an agy session's Worktree has a directory of the harness's kept
    /// out of git.
    #[test]
    fn only_agy_writes_inside_the_worktree() {
        assert_eq!(written_in_worktree(store::AgentType::Agy), Some(".gemini/"));

        for agent_type in [
            store::AgentType::Claude,
            store::AgentType::Codex,
            store::AgentType::Grok,
            store::AgentType::OpenCode,
        ] {
            assert_eq!(written_in_worktree(agent_type), None);
        }
    }

    /// A server told it is running on `platform`, which is the whole of what
    /// decides whether a prompt goes on the command line or into a file.
    ///
    /// A value rather than a `cfg!`, so the runner this suite is on asks every
    /// arm — see [`Agents::argv`].
    fn on(platform: Platform, state: &std::path::Path) -> Agents {
        Agents {
            homes: Homes::on(platform, PathBuf::from("/home/verkstead"), state),
            ..agents(vec!["claude".to_owned()], state)
        }
    }

    /// Where the Conversation's prompt file is written, seen from outside the
    /// session — the handoff directory under the Data Directory.
    fn written_at(state: &std::path::Path) -> PathBuf {
        state
            .join("handoffs")
            .join(CONVERSATION.to_string())
            .join("prompt.md")
    }

    /// And where the session opens it: the same directory reached from inside,
    /// which is under the profile Windows gives a Conversation.
    ///
    /// Composed by asking [`crate::handoffs::inside`] rather than by spelling
    /// the directory out again here, so that a helper cannot agree with a
    /// server that has moved.
    ///
    /// **And what it cannot ask is the spelling.** A profile path is the
    /// host's, and both halves go onto it with the host's own separator — so a
    /// suite running on Linux writes the same characters whichever tool the
    /// server used, and could not tell a line spelled one way from a line
    /// spelled two. That claim is asserted where a Windows machine runs it; see
    /// `tests/suite/sessions_windows.rs`.
    fn opened_at(state: &std::path::Path) -> PathBuf {
        crate::handoffs::inside(
            Platform::Windows,
            &state.join("homes").join(CONVERSATION.to_string()),
        )
        .join("prompt.md")
    }

    /// A prompt with everything a real one carries: what the builders above put
    /// under the Brief, rather than a line invented here.
    fn built_prompt() -> String {
        skills::naming("# Rate limiting\n", true)
    }

    /// Windows caps a command line at 32,767 characters, so a session there is
    /// started on one line naming a file rather than on the prompt itself — and
    /// the file holds the whole of what the builders produced.
    #[test]
    fn a_windows_session_is_started_on_a_line_naming_its_prompt() {
        let state = tempfile::tempdir().unwrap();
        let prompt = built_prompt();

        let argv = on(Platform::Windows, state.path())
            .argv(
                CONVERSATION,
                &pairing(),
                &prompt,
                None,
                Named::Opening,
                worktree(),
                &[],
            )
            .expect("a prompt that could be written down");

        assert_eq!(
            argv.len(),
            5,
            "the line is the backend's own, with one argument where the prompt was: {argv:?}",
        );
        assert!(
            !argv
                .iter()
                .any(|argument| argument.contains("Rate limiting")),
            "nothing of the prompt itself is on the line: {argv:?}",
        );

        let started_on = &argv[3];

        assert!(
            !started_on.contains('\n'),
            "what is there instead is one line: {started_on:?}",
        );
        assert!(
            started_on.contains(&opened_at(state.path()).display().to_string()),
            "and it names the file by the path the session opens it at: {started_on:?}",
        );

        assert_eq!(
            std::fs::read_to_string(written_at(state.path())).expect("a prompt file"),
            prompt,
            "and the file holds the whole prompt, the naming instruction included",
        );
    }

    /// And a prompt no Windows command line could have carried starts a session
    /// all the same, which is what writing it down is for. An implementing
    /// session's prompt carries the whole handoff document inlined, and a
    /// grilling that settled a lot settles more than 32,767 characters of it.
    #[test]
    fn a_prompt_too_long_for_a_command_line_starts_a_session_all_the_same() {
        /// What Windows will take, as `CreateProcessW` documents it.
        const LIMIT: usize = 32_767;

        let state = tempfile::tempdir().unwrap();
        let prompt = format!(
            "# What we settled\n\n{}",
            "A paragraph of the handoff document. ".repeat(1_000),
        );
        assert!(prompt.len() > LIMIT, "the prompt is longer than a line");

        let argv = on(Platform::Windows, state.path())
            .argv(
                CONVERSATION,
                &pairing(),
                &prompt,
                None,
                Named::Opening,
                worktree(),
                &[],
            )
            .expect("a prompt that could be written down");

        // The line as the machine measures it: every argument, and a space and
        // a pair of quotes around each.
        let measured: usize = argv.iter().map(|argument| argument.len() + 3).sum();

        assert!(
            measured < LIMIT,
            "the line is {measured} characters, which is one Windows would refuse: {argv:?}",
        );
        assert_eq!(
            std::fs::read_to_string(written_at(state.path())).expect("a prompt file"),
            prompt,
            "and the whole of it is in the file",
        );
    }

    /// The two platforms whose command line is long enough keep the prompt on
    /// it, byte for byte as they always have — and write nothing down.
    #[test]
    fn the_platforms_with_a_long_enough_line_keep_the_prompt_on_it() {
        for platform in [Platform::Linux, Platform::MacOs] {
            let state = tempfile::tempdir().unwrap();

            let argv = on(platform, state.path())
                .argv(
                    CONVERSATION,
                    &pairing(),
                    "# Rate limiting\n",
                    None,
                    Named::Opening,
                    worktree(),
                    &[],
                )
                .expect("a prompt that stays on the command line");

            assert_eq!(
                argv,
                vec![
                    "claude".to_owned(),
                    "--model".to_owned(),
                    "claude-opus-5".to_owned(),
                    "# Rate limiting\n".to_owned(),
                    "--dangerously-skip-permissions".to_owned(),
                ],
                "{platform:?} runs the prompt itself",
            );
            assert!(
                !state.path().join("handoffs").exists(),
                "and nothing was written down for it on {platform:?}",
            );
        }
    }

    /// What a stand-in agent does with such a line: read the arguments it was
    /// started with, find the one naming a file, and print what is in it.
    ///
    /// Which is the whole of what the stand-in agent in the Windows suite does
    /// with the same line, written here in the shell this suite's machine has.
    #[cfg(unix)]
    const STAND_IN: &str = r#"
for word in "$@"; do
    file=$(printf '%s' "$word" | sed -n 's/.*`\(.*\)`.*/\1/p')
    if [ -n "$file" ]; then
        cat "$file"
        exit 0
    fi
done
exit 1
"#;

    /// And the line works: an agent that reads it finds the file and gets the
    /// Brief out of it.
    ///
    /// The two ends of the path are one directory on Windows because the open
    /// rendering joins the handoff directory into the session's profile by a
    /// directory junction — see [`crate::sandbox::open`]. There are no
    /// junctions on the machine this runs on, so a symbolic link stands where
    /// one goes: what is being asked is whether the *line* names the file, and
    /// a link makes the path it names the file it wrote.
    #[cfg(unix)]
    #[test]
    fn a_stand_in_agent_reads_the_brief_out_of_the_file() {
        let state = tempfile::tempdir().unwrap();
        let prompt = built_prompt();

        let argv = on(Platform::Windows, state.path())
            .argv(
                CONVERSATION,
                &pairing(),
                &prompt,
                None,
                Named::Opening,
                worktree(),
                &[],
            )
            .expect("a prompt that could be written down");

        let opened = opened_at(state.path());
        std::fs::create_dir_all(opened.parent().unwrap().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(
            written_at(state.path()).parent().unwrap(),
            opened.parent().unwrap(),
        )
        .unwrap();

        let read = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(STAND_IN)
            .args(&argv)
            .output()
            .expect("a shell to stand where the agent goes");

        assert!(
            read.status.success(),
            "the stand-in found no file to read in {argv:?}",
        );
        assert_eq!(
            String::from_utf8_lossy(&read.stdout),
            prompt,
            "and what it read is the Brief the session was started on",
        );
    }

    /// The stub the suite stands where an agent goes stands there for every
    /// type, and reads the line it reads today: the model first and the prompt
    /// after it, whichever backend's line that is.
    #[test]
    fn a_stub_stands_where_every_types_binary_goes() {
        let state = tempfile::tempdir().unwrap();
        let stub = vec!["/bin/sh".to_owned(), "-c".to_owned(), "printf x".to_owned()];
        let argv = agents(stub.clone(), state.path()).launched(
            &codex_pairing(),
            "# Rate limiting\n",
            None,
            worktree(),
        );

        assert_eq!(argv[..stub.len()], stub[..]);
        assert_eq!(argv[stub.len() + 1], "gpt-5-codex".to_owned());
        assert_eq!(argv[stub.len() + 2], "# Rate limiting\n".to_owned());
    }

    /// A name every backend that takes a session id will take, which is a
    /// version 4 UUID and nothing else — claude refuses a malformed one and so
    /// does grok, and the session then never starts. Fresh each time, which is
    /// grok's other condition: it refuses an id it already has a session for.
    #[test]
    fn a_session_is_named_something_a_backend_will_accept() {
        let mut seen = std::collections::HashSet::new();

        for _ in 0..64 {
            let name = session_name().expect("this machine has a random generator");

            let groups: Vec<&str> = name.split('-').collect();
            assert_eq!(
                groups.iter().map(|group| group.len()).collect::<Vec<_>>(),
                vec![8, 4, 4, 4, 12],
                "{name:?} is not shaped like a UUID"
            );
            assert!(
                name.chars().all(|c| c == '-' || c.is_ascii_hexdigit()),
                "{name:?} has something in it that is not a hex digit"
            );
            assert!(
                groups[2].starts_with('4'),
                "{name:?} does not say it is a version 4 UUID"
            );
            assert!(
                ['8', '9', 'a', 'b'].contains(&groups[3].chars().next().unwrap()),
                "{name:?} does not say which variant of UUID it is"
            );

            assert!(seen.insert(name.clone()), "{name:?} was handed out twice");
        }
    }

    /// Move everything `idle` remembers `by` into the past, which is the clock
    /// going on by that much with nothing arriving.
    ///
    /// **Which is why the waits below are written in seconds** where a real one
    /// is written in minutes: an [`Instant`] cannot be wound back past the
    /// moment the machine started, and a freshly booted CI runner has not been
    /// up for the three quarters of an hour a realistic wait would ask for. What
    /// every one of these is about is the ordering of a wait against a silence
    /// and against [`IDLE_AFTER`], so the spans are the smallest that keep the
    /// ordering plain.
    fn quiet_for(idle: &Idle, by: Duration) {
        let back = |at: Instant| {
            at.checked_sub(by)
                .expect("the clock is not wound back past the moment the machine started")
        };
        let mut silence = idle.silence();

        silence.at = back(silence.at);
        silence.idling_since = silence.idling_since.map(back);

        if let Some(wait) = silence.wait.as_mut() {
            wait.declared = back(wait.declared);
            wait.until = back(wait.until);
        }
    }

    /// A session judged by what it prints that has said a word, declared a wait
    /// and said a word after it, the way a declaring turn does.
    fn declared(length: Duration) -> Idle {
        let idle = Idle::started(Judged::Printing);

        idle.arrived(Some(false));
        idle.waiting(length);
        idle.arrived(Some(false));

        idle
    }

    #[test]
    fn a_session_with_a_wait_standing_is_at_work_however_quiet() {
        let idle = declared(Duration::from_secs(45));

        quiet_for(&idle, Duration::from_secs(40));

        assert!(!idle.idling());
        assert_eq!(idle.for_how_long(), Duration::ZERO);
        assert!(idle.since().elapsed() < Duration::from_secs(1));
        assert!(idle.crossing() > Instant::now());
    }

    #[test]
    fn the_declaring_turn_does_not_release_the_wait_but_work_after_the_quiet_does() {
        let idle = declared(Duration::from_secs(45));

        // Printing on straight after the declaration, before any quiet.
        idle.arrived(Some(false));
        quiet_for(&idle, IDLE_AFTER * 2);
        assert!(
            !idle.idling(),
            "the declaring turn's own words keep the wait"
        );

        // Then the background work comes back and the session takes a turn.
        idle.arrived(Some(false));
        quiet_for(&idle, IDLE_AFTER * 2);

        assert!(idle.idling(), "released by work seen after the quiet");
        assert!(idle.for_how_long() >= IDLE_AFTER * 2);
    }

    #[test]
    fn a_wait_that_runs_out_is_idle_counted_from_when_it_ran_out() {
        let idle = declared(Duration::from_secs(10));

        quiet_for(&idle, Duration::from_secs(16));

        assert!(idle.idling());

        let idle_for = idle.for_how_long();
        assert!(
            idle_for >= Duration::from_secs(6) && idle_for < Duration::from_secs(10),
            "the grace starts when the wait ran out, not at the last word: {idle_for:?}"
        );
        assert!(idle.since().elapsed() >= Duration::from_secs(6));
        assert!(idle.since().elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn declaring_again_replaces_the_wait_standing() {
        let idle = declared(Duration::from_secs(10));

        quiet_for(&idle, Duration::from_secs(9));
        idle.waiting(Duration::from_secs(10));
        quiet_for(&idle, Duration::from_secs(9));

        assert!(!idle.idling(), "renewed, so still standing");
    }

    #[test]
    fn being_done_clears_a_wait() {
        let idle = declared(Duration::from_secs(45));

        quiet_for(&idle, IDLE_AFTER * 2);
        idle.done_waiting();

        assert!(idle.idling());
        assert!(idle.for_how_long() >= IDLE_AFTER * 2);
    }

    /// A backend read by what it draws, repainting the prompt it sits at: a
    /// repaint is the same silence going on rather than work, and the long-stop
    /// does not call a waiting session stopped either.
    #[test]
    fn a_prompt_repainted_behind_a_wait_neither_releases_it_nor_is_a_long_stop() {
        let idle = Idle::started(Judged::Drawing {
            signature: Signature::AtThePrompt("> ".to_owned()),
            long_stop: Duration::from_secs(5),
        });

        idle.arrived(Some(false));
        idle.waiting(Duration::from_secs(60));
        idle.arrived(Some(true));
        quiet_for(&idle, IDLE_AFTER * 2);
        idle.arrived(Some(true));
        quiet_for(&idle, Duration::from_secs(30));

        assert!(!idle.idling());
        assert_eq!(idle.for_how_long(), Duration::ZERO);

        // And the work coming back does release it.
        idle.arrived(Some(false));
        idle.arrived(Some(true));

        assert!(idle.idling());
    }

    /// A backend that says what it is doing is read byte-quiet until it has
    /// said anything.
    ///
    /// Which is the whole of what keeps a build that reports nothing readable:
    /// without it a session would be at work from its launch to the long-stop,
    /// and every ender and the Rescue alike wait on this judgement.
    #[test]
    fn a_session_that_has_reported_nothing_is_read_by_its_silence() {
        let idle = Idle::started(Judged::Reported {
            long_stop: Duration::from_secs(300),
        });

        // Frames arriving and nothing said in any of them.
        idle.arrived(None);
        idle.arrived(None);

        assert!(!idle.idling(), "it has only just printed");

        quiet_for(&idle, IDLE_AFTER * 2);

        assert!(
            idle.idling(),
            "and three seconds of quiet is the answer, as it is for a backend \
             that says nothing at all",
        );
    }

    /// And once it has, what it says is what it is read by — through the
    /// three-second quiet, which is kept in front of it.
    #[test]
    fn a_reported_state_is_read_through_the_quiet_behind_it() {
        let idle = Idle::started(Judged::Reported {
            long_stop: Duration::from_secs(300),
        });

        idle.arrived(Some(false));
        quiet_for(&idle, IDLE_AFTER * 2);

        assert!(
            !idle.idling(),
            "working is at work however long it goes on saying so",
        );

        // A frame carrying no report of its own, which is most of them: the
        // state is where the session left it.
        idle.arrived(None);
        quiet_for(&idle, IDLE_AFTER * 2);

        assert!(
            !idle.idling(),
            "still at work, nothing having said otherwise"
        );

        // And the turn ends.
        idle.arrived(Some(true));

        assert!(
            !idle.idling(),
            "at rest by its own word, and not yet idle: the quiet in front of \
             it has not passed",
        );

        quiet_for(&idle, IDLE_AFTER * 2);

        assert!(idle.idling(), "and now it has");
        assert!(idle.for_how_long() >= IDLE_AFTER * 2);
    }

    /// And a session whose reported state never clears is caught by the
    /// long-stop, as a drifted signature is.
    #[test]
    fn a_working_state_that_never_clears_is_caught_by_the_long_stop() {
        let idle = Idle::started(Judged::Reported {
            long_stop: Duration::from_secs(5),
        });

        idle.arrived(Some(false));
        quiet_for(&idle, Duration::from_secs(4));

        assert!(!idle.idling(), "short of the long-stop, its word stands");

        quiet_for(&idle, Duration::from_secs(2));

        assert!(
            idle.idling(),
            "and past it the silence is the answer whatever the session said",
        );
    }

    /// And a launch in flight is one the register cannot answer for, so it is
    /// asked after in its own right.
    ///
    /// **What asks is the mover** (ADR-0020, *Transfer*): a Conversation with
    /// nothing *running* may still be one about to have an agent in its Worktree,
    /// and a move that ran in that window would carry the work away from under a
    /// session starting — and away from the write-back that session's ending owes
    /// the device its account was fetched from. From before the Capture is open,
    /// because that is where the window begins.
    #[test]
    fn a_launch_in_flight_is_a_session_on_its_way_up() {
        let sessions = Sessions::none();

        assert!(
            !sessions.starting(CONVERSATION),
            "nothing is starting before a launch has begun",
        );

        {
            let launching = sessions.launching(CONVERSATION, store::AgentType::Claude);

            assert!(
                sessions.starting(CONVERSATION),
                "a launch is in flight from before it has a Capture to write into",
            );

            launching.printing_into(31);

            assert!(
                sessions.starting(CONVERSATION),
                "and still, with one open and no session on the register yet",
            );
        }

        assert!(
            !sessions.starting(CONVERSATION),
            "and no launch is in flight once it is over, whatever it left",
        );
    }

    /// A launch is counted among the running sessions from before it is on the
    /// register — what a Clear is refused over, and what its refusal names.
    #[test]
    fn a_launch_in_flight_is_counted_as_running() {
        let sessions = Sessions::none();

        assert_eq!(sessions.running_or_launching(), 0);

        {
            let _launching = sessions.launching(CONVERSATION, store::AgentType::Claude);

            assert_eq!(
                sessions.running_or_launching(),
                1,
                "a launch holds the stores before the register has it",
            );
        }

        assert_eq!(sessions.running_or_launching(), 0);
    }

    /// A launch names the Event it is writing into from the moment the Capture
    /// is open, rather than leaving it to the register.
    ///
    /// **Because the two are a whole launch apart.** The Capture is opened
    /// before the sandbox is built, so that a launch has somewhere to say what
    /// it is doing, and the register does not learn of the session until its
    /// relay is up — which on the platform whose boundary is written is minutes
    /// later. An Event neither of them names is one the Timeline draws as a
    /// session that finished without saying anything, for the whole of the
    /// stretch its Capture is being written in.
    ///
    /// And it goes with the launch: a launch that left no session left a
    /// finished one on the Timeline, which is what it is.
    #[test]
    fn a_launch_names_the_event_it_is_writing_into_before_the_register_has_it() {
        let sessions = Sessions::none();

        assert_eq!(
            sessions.writing(CONVERSATION),
            None,
            "nothing is writing into anything before a launch has begun",
        );

        {
            let launching = sessions.launching(CONVERSATION, store::AgentType::Claude);

            assert_eq!(
                sessions.writing(CONVERSATION),
                None,
                "and nothing yet where the launch has no Capture open",
            );

            launching.printing_into(31);

            assert_eq!(
                sessions.writing(CONVERSATION),
                Some(31),
                "and the Event from the moment there is one, which is what keeps \
                 the Timeline from drawing it as a session that finished and said \
                 nothing",
            );
        }

        assert_eq!(
            sessions.writing(CONVERSATION),
            None,
            "and nothing again once the launch is over, a launch that left no \
             session having left a finished one",
        );
    }
}

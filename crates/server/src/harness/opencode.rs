//! OpenCode.

use std::path::{Path, PathBuf};

use std::time::SystemTime;

use verkstead_render::Broken;

use super::{
    Carrying, Declared, HOME_REFUSED, Harness, Line, PROMPT, Resume, SESSION, SignedOut, said,
};
use crate::platform::Platform;
use crate::sandbox::root::{self, Part, Place, Whose};
use crate::sandbox::{self, Home};
use crate::settings::AttachedServer;
use crate::store;
use crate::transcript::{self, Search};

/// The program an OpenCode session is run as.
pub(crate) const BINARY: &str = "opencode";

/// What opencode has on its Screen while it is working, and nothing of what it
/// has there when it is waiting for a human — see [`crate::sessions::Signature::AtWork`].
///
/// Read off opencode 1.18.25 driven on a hundred-column terminal rather than
/// guessed at, and it comes out where the two before it came out: the frame
/// opencode leaves when its turn is over and the frame it draws mid-turn are
/// the same screen but for the status bar at its foot. Mid-turn that bar is a
/// progress dial and this label — `⬝⬝⬝⬝⬝■■■  esc interrupt` — and at rest it is
/// the project's path instead. The composer above it, the `Build auto ·
/// <model>` label on its border and the `tab agents` and `ctrl+p commands`
/// hints beside this one stand in both, so none of them says whether the
/// session has stopped. Across two turns of one session sampled once a second —
/// a tool call and then a streamed reply, twice — the label was in every
/// working frame and in none of the resting ones.
///
/// The label rather than the dial in front of it, which goes and comes with it:
/// the dial's cells fill and empty every frame where this does not move, and a
/// keybinding label is a harder thing to find by accident in what the session
/// printed than a run of block characters is.
///
/// Two words where a built-in plugin's `idle.signature` is three — opencode
/// writes `esc interrupt` where that one is `esc to interrupt` — so neither
/// reading takes the other's frame, which is what the tests on this reading
/// turn on.
///
/// **And it is the same label in either interface opencode offers.** The
/// minimal one — `--mini`, which is what draws inline rather than taking the
/// alternate screen — puts it in a status bar of its own, and it goes there
/// when the turn is over exactly as it goes here. So the reading does not turn
/// on which of the two a session was started in, whatever a later stage
/// decides about the Capture (ADR-0011).
///
/// Named for the bargain the usage-limit phrase makes: the wording is
/// opencode's and it will move, and moving it costs one edit here.
const AT_WORK: &str = "esc interrupt";

/// OpenCode.
pub(crate) struct OpenCode;

impl Harness for OpenCode {
    fn binary(&self) -> &str {
        BINARY
    }

    fn named(&self) -> &str {
        "OpenCode"
    }

    fn mark(&self) -> &str {
        include_str!("marks/opencode.svg")
    }

    /// One home, and the two directories opencode keeps an account in judged
    /// inside it as well: they are what a session mounts, and a directory that
    /// has never had opencode run in it holds neither.
    fn paths(&self) -> Vec<Declared<'_>> {
        vec![Declared {
            key: store::HOME,
            label: "Home directory",
            purpose: "Its `.config/opencode` and `.local/share/opencode` are mounted where opencode looks for them.",
            placeholder: "/home/you/accounts/work/opencode",
            file: false,
            made: false,
            refused: HOME_REFUSED,
            within: &XDG,
        }]
    }

    fn found_at(&self) -> Vec<&str> {
        vec!["~/.config/opencode", "~/.local/share/opencode"]
    }

    /// Its login is a subcommand of its own.
    fn first_run(&self) -> &str {
        "opencode auth login"
    }

    /// **opencode has no such flag and takes the alternate screen**, which is a
    /// finding rather than an oversight (ADR-0011): its Screen reads either way,
    /// since the screen model tracks which buffer is in front, and what its Capture
    /// then replays to is the farewell banner opencode leaves on the ordinary
    /// buffer as it exits rather than anything the session did. The record this
    /// backend is read back from is its session store, which is what the Timeline
    /// draws from. `--mini` — the minimal interface, which draws inline and carries
    /// the same at-work label — is what to reach for the day the Capture has to be
    /// that record instead.
    ///
    /// **OpenCode's is the shortest line here.** The model as `-m provider/model`
    /// — the whole string is what the human typed on the Profile — the Brief under
    /// `--prompt`, and `--auto` for the approvals, which is where the other three
    /// backends' bypasses sit. `--prompt` submits rather than only prefilling
    /// (checked against opencode 1.18.25: the home screen fills the prompt in and
    /// sends it as soon as the model store is ready), so nothing is typed into the
    /// terminal to start the session working. It has no sandbox of its own to
    /// switch off, and it takes no session id at launch: `--session` means
    /// *continue this one* and is validated against the store before the TUI
    /// starts, so a fresh name would be a session that never starts rather than a
    /// session named — which is why its log is found rather than named, as a
    /// harness that names itself has its log found. Everything else about the account is in the directories the Profile
    /// named — see [`crate::sandbox`].
    ///
    /// **`--standalone` is what keeps a sandboxed session whole in itself.**
    /// opencode 2 talks to a background service by default — one process per
    /// machine, outside any sandbox, holding every session's state — so a
    /// session left to the default would be reaching through the boundary for
    /// the thing the boundary is around. The flag runs a private server inside
    /// the session instead: opencode 2.3.0's own help, *run with a private
    /// server instead of the background service*. Every launch gets it, opening
    /// or resuming. Read off that release and driven under a pseudo-terminal,
    /// which took the line whole and started the TUI on it.
    ///
    /// **And the model is not on this line because 2.x will not take one** — see
    /// [`Line::model`], which is where that is said.
    ///
    /// **And that same flag is its resume**, the shortest line here staying the
    /// shortest: `--session <session-id>` where the name a session that took one
    /// would have gone, the prompt under its own flag exactly where it already is,
    /// and the model and the approvals unchanged. Nothing is added and nothing comes
    /// off — opencode asks no question about which directory to resume in, for a
    /// manifest's `resume.also` to answer the way a plugin harness's does: it resumes in the directory the session's
    /// own row records, which is why that row is what has to be put right. `--fork`
    /// beside the flag is what would make it a conversation branched rather than
    /// carried on, and it is never passed (opencode 1.18.31's own help, and driven to
    /// prove the rest of this).
    ///
    /// **Its id is the store's own, as a harness's that names itself is.** opencode names no session on the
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
    fn line(&self, _worktree: Option<&Path>, _companions: &[PathBuf]) -> Line {
        Line {
            // Nothing: opencode 2's TUI rejects both `-m` and `--model`
            // outright, so its model goes into the `opencode.json` written for
            // the session instead — see [`Line::model`] and [`Harness::model`].
            model: Vec::new(),
            prompt: said(&["--prompt", PROMPT]),
            session: None,
            resume: Some(Resume::Flag(said(&["--session", SESSION]))),
            tail: said(&["--standalone", "--auto"]),
            worktree: Vec::new(),
        }
    }

    fn at_work(&self) -> Option<&str> {
        Some(AT_WORK)
    }

    /// None. It retries a provider's limit internally before anything reaches
    /// the screen (ADR-0011), so nobody has watched one surface and there is no
    /// wording to be read against — which leaves such a stop landing as the
    /// ordinary stall it would have been anyway.
    fn exhausted(&self) -> Option<&str> {
        None
    }

    /// None: Verkstead cannot run an OpenCode login.
    fn signed_out(&self) -> Option<SignedOut<'_>> {
        None
    }

    fn channel(&self) -> store::Channel {
        store::Channel::Blocking
    }

    /// `<server>_<tool>`, the two joined by one underscore, read off OpenCode
    /// 1.18.31.
    fn tools_named(&self) -> &str {
        "<server>_<tool>"
    }

    /// Where its store goes, because opencode names the file after the release
    /// channel the install came from and the reader that follows a Transcript
    /// opens the path this chose.
    ///
    /// **And not how long its shell tool holds a command.** The 1.x line took
    /// `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS`, which raised the default
    /// under a session that ignored its Guide and is what a blocking ask there
    /// stood on. opencode 2 honours no such variable: with it set to a day,
    /// 2.4.2 still killed a shell call at exactly 120 s, and 2.3.0's binary does
    /// not carry the name at all — what is left of the spelling in there is the
    /// passthrough list for Claude Code's own `BASH_DEFAULT_TIMEOUT_MS`. No
    /// config key replaces it either; the 2.3.0 schema's only timeouts are MCP's
    /// and a provider's. So what stands under a blocking ask here is the Guide's
    /// instruction alone — pass a timeout, which 2.x does honour, see the CLI's
    /// `running-opencode.md` — and the loss is taken in ADR-0011's amendment.
    /// The sandbox suite asserts that variable is *unset*, so one put back by
    /// habit fails a test.
    fn environment(&self, _platform: Platform) -> Vec<(&str, &str)> {
        vec![(
            crate::sandbox::OPENCODE_DB,
            crate::sandbox::OPENCODE_DB_FILE,
        )]
    }

    /// **A session on somebody else's model does without opencode's own**, so
    /// that the provider a swap lands on first is one provider it cannot land
    /// on — see [`crate::sandbox::OPENCODE_NO_FREE_MODELS`], which is what that
    /// costs and what it buys, and which is *not* a session refused: what
    /// refuses one is [`crate::models::serving_locally`], before it is
    /// launched.
    ///
    /// The rule is [`served_by_opencode`]: the provider half of the id. A model
    /// of opencode's own is the very thing the switch takes away, so a session
    /// running one is never given it — that would be a session refused for
    /// running exactly what it was told to. A Pairing naming no model, and a
    /// Profile's login, are likewise left alone: there is no model to protect
    /// and opencode's own pick is all either has.
    fn environment_on(&self, model: Option<&str>) -> Vec<(&str, &str)> {
        match model {
            Some(model) if !served_by_opencode(model) => {
                vec![(crate::sandbox::OPENCODE_NO_FREE_MODELS, "1")]
            }
            _ => Vec::new(),
        }
    }

    /// A home, which is the one the XDG defaults resolve inside.
    fn kept_in(&self, home: &Path) -> store::Account {
        store::Account::home(store::AgentType::OPENCODE, home)
    }

    /// Two rather than one, and the same relative path on both sides of
    /// each: an OpenCode Profile's home is an opencode home, and the XDG
    /// defaults resolve inside the fresh HOME — see
    /// [`sandbox::OPENCODE_CONFIG_INSIDE_HOME`].
    fn account_inside(&self, account: &store::Account, home: &Path) -> Vec<(PathBuf, PathBuf)> {
        XDG.into_iter()
            .map(|inside| (account.directory().join(inside), home.join(inside)))
            .collect()
    }

    /// An OpenCode home is judged by the two directories opencode keeps an
    /// account in rather than by the directory holding them: those are what
    /// is mounted, and a home that has never had opencode run in it has
    /// neither.
    fn judged(&self, account: &store::Account) -> Vec<(PathBuf, Broken)> {
        XDG.into_iter()
            .map(|inside| (account.directory().join(inside), Broken::HomeMissing))
            .collect()
    }

    fn root(&self) -> &str {
        "opencode"
    }

    /// HOME itself, the account being a home.
    fn landing(&self) -> &str {
        ""
    }

    /// Its config directory, and its data directory as well where memory is
    /// not shared — where it is, the data directory is the account's, joined
    /// whole.
    fn built(&self, memory: bool) -> Vec<&str> {
        match memory {
            true => vec![root::OPENCODE_CONFIG],
            false => vec![root::OPENCODE_CONFIG, root::OPENCODE_DATA],
        }
    }

    fn login(&self) -> &str {
        root::OPENCODE_STORE
    }

    /// The login is in the data directory, which a root sharing its memory
    /// joins whole.
    fn login_in_memory(&self) -> bool {
        true
    }

    /// Lent: opencode holds its store open and writes the login back into it as
    /// the session runs.
    fn lends_its_login(&self) -> bool {
        true
    }

    fn configuration(&self) -> Vec<PathBuf> {
        root::OPENCODE_CONFIGS
            .iter()
            .map(|file| Path::new(root::OPENCODE_CONFIG).join(file))
            .collect()
    }

    /// An `opencode.json` — see [`root::opencode_config`].
    ///
    /// **The one harness that reads `keeper`**, and the reason the parameter is
    /// on the trait at all: opencode looks for a local model server on a
    /// loopback address written into its own binary, which inside an Annex is
    /// the box's loopback rather than its Keeper's — see
    /// [`root::OPENCODE_LOCAL`].
    fn configured(
        &self,
        found: Vec<Option<Vec<u8>>>,
        servers: &[AttachedServer],
        model: Option<&str>,
        keeper: Option<&str>,
    ) -> Vec<(PathBuf, Vec<u8>)> {
        let found = <[_; 2]>::try_from(found)
            .expect("two files asked for")
            .map(|file| file.and_then(|bytes| String::from_utf8(bytes).ok()));

        vec![(
            Path::new(root::OPENCODE_CONFIG).join(root::OPENCODE_CONFIGS[0]),
            root::opencode_config(found, servers, model, keeper),
        )]
    }

    fn instructions(&self) -> PathBuf {
        Path::new(root::OPENCODE_CONFIG).join(root::AGENTS)
    }

    fn memory(&self, _place: Option<&Place>) -> Vec<PathBuf> {
        vec![PathBuf::from(root::OPENCODE_DATA)]
    }

    /// None: its data directory is then one of the root's own directories
    /// already — see [`Harness::built`].
    fn unshared(&self) -> Vec<&str> {
        Vec::new()
    }

    /// The one database Verkstead pins every session it runs onto, and the two
    /// siblings SQLite keeps beside it: the store runs in write-ahead-log mode,
    /// and a database carried mid-session without its `-wal` and `-shm` lands at
    /// whatever state was last folded into it — measured on 2.3.0 as a store two
    /// messages behind, saying nothing.
    ///
    /// Not the data directory whole, which on opencode 2.3.0 also holds whatever
    /// other channel of opencode the host has installed and three things of this
    /// machine's own, each left off deliberately: `log/`, which records every
    /// run's command line and so the Brief with it; `snapshot/`, a git repository
    /// per directory, keyed by the absolute path and borrowing that directory's
    /// own object store through `objects/info/alternates`, so a copy of one on
    /// another device points at nothing; and `shell/`, keyed the same way. What
    /// `snapshot/` is *for* — undoing an edit — is git's job in the Worktree here
    /// anyway. See [`crate::sandbox::OPENCODE_DB_FILE`] and
    /// [`crate::sandbox::OPENCODE_DATA_INSIDE_HOME`].
    fn synced(
        &self,
        _place: Option<&Place>,
        _worktree: Option<&str>,
        _sessions: &[String],
    ) -> Vec<Part> {
        vec![Part {
            label: root::DATA.into(),
            inside: PathBuf::from(root::OPENCODE_DATA),
            whose: Whose::Database(sandbox::OPENCODE_DB_FILE.to_owned()),
        }]
    }

    fn mirrored(&self) -> Vec<PathBuf> {
        vec![Path::new(root::OPENCODE_CONFIG).join(root::OPENCODE_CONFIGS[0])]
    }

    /// **And no origin for a local model server on what crosses a link**, neither
    /// composed here nor carried out of the account: a mirror is composed here
    /// and built into a root *there*, so where one of [`root::OPENCODE_LOCAL`]
    /// is reached is the receiving device's question, answered when its own
    /// root is written.
    ///
    /// No `keeper`, because an origin guessed from this end would be this
    /// machine's answer to the other machine's question — and
    /// [`root::without_local_origins`] for the same reason, because the
    /// account's *own* origin for one of them is that answer too. Its loopback
    /// is this box's loopback and nobody else's, and carried whole it would
    /// settle the far end's question here. What crosses names the provider and
    /// not where it is.
    fn mirroring(&self, account: &store::Account) -> Vec<Option<Vec<u8>>> {
        vec![Some(root::without_local_origins(root::opencode_config(
            root::opencode_account_config(account.directory()),
            &[],
            None,
            None,
        )))]
    }

    fn search(
        &self,
        account: &Path,
        memory: bool,
        home: &Home,
        session: &str,
        worktree: Option<&Path>,
        launched: SystemTime,
    ) -> Search {
        transcript::opencode_search(account, memory, home, session, worktree, launched)
    }

    fn carried<'a>(
        &'a self,
        account: &'a Path,
        memory: bool,
        session: &'a str,
        worktree: &'a Path,
        home: &'a Home,
    ) -> Carrying<'a> {
        Box::pin(transcript::opencode_carried(
            account, memory, session, worktree, home,
        ))
    }

    /// **It can.** `opencode models` prints every model the account reaches,
    /// one `provider/model` id to a line — see [`crate::models`], which runs it.
    fn lists_models(&self) -> bool {
        true
    }

    /// **None.** What an OpenCode account can run is whatever `opencode models`
    /// lists for it — the free models its own provider serves and which come and
    /// go, every provider it holds a key for, and the local servers it found
    /// running — so there is no model this harness could name that every such
    /// account has. Its Profile is saved with that list (see [`crate::models`])
    /// and its default is the first model the Profile lists.
    ///
    /// Which is the one harness that answers this way. A harness with nothing of
    /// its own to list says what it declares, and a plugged one says what its
    /// manifest declares — see [`super::plugged`].
    fn model(&self, _role: &store::Role) -> Option<&str> {
        None
    }

    fn models(&self) -> Vec<(&str, &str)> {
        vec![
            ("minimax/minimax-m2.1", "Minimax M2.1"),
            ("opencode/gpt-5.1-codex", "GPT-5.1 Codex"),
        ]
    }

    /// Holding the ask in a synchronous shell call given a long enough
    /// timeout — see [`sandbox`]'s bash timeout, which stands under it.
    fn running(&self) -> &str {
        include_str!("running/opencode.md")
    }
}

/// The two directories opencode keeps an account in, inside its home: its
/// config and its data — see [`sandbox::OPENCODE_CONFIG_INSIDE_HOME`].
const XDG: [&str; 2] = [
    sandbox::OPENCODE_CONFIG_INSIDE_HOME,
    sandbox::OPENCODE_DATA_INSIDE_HOME,
];

/// Whether `model` is one opencode's own provider serves, which is the provider
/// half of its id and nothing about the model half.
///
/// **Not whether the id ends in `-free`.** That is the half of the provider's
/// offering the human would call free, and the switch takes the whole of it:
/// with it set, `opencode/big-pickle` went from the list along with every
/// `-free` id. So what has to be asked is which provider serves the model, and
/// an id with no provider on it is nobody's — opencode takes one as
/// `provider/model` and a Profile lists them that way, so a bare word is not a
/// model of its own that this should read as opencode's.
fn served_by_opencode(model: &str) -> bool {
    model
        .split_once('/')
        .is_some_and(|(provider, _)| provider == PROVIDER)
}

/// The provider half of an id opencode's own models carry, and the name its
/// plugin is registered under — `opencode.provider.opencode`, read off 2.3.0.
const PROVIDER: &str = "opencode";

#[cfg(test)]
mod tests {
    use super::*;

    /// A session on somebody else's model is told to do without opencode's own,
    /// and a session on one of opencode's own is not.
    ///
    /// The second half is the one worth a test of its own: the switch takes
    /// that provider away whole, so giving it to a session running a model of
    /// that provider's would refuse the session for running exactly what it was
    /// told to run.
    #[test]
    fn a_session_on_somebody_elses_model_does_without_opencodes_own() {
        let without = vec![(crate::sandbox::OPENCODE_NO_FREE_MODELS, "1")];

        assert_eq!(
            OpenCode.environment_on(Some("lmstudio/qwen4-35b-a3b")),
            without,
            "a local model server's, which is the one that goes missing"
        );
        assert_eq!(
            OpenCode.environment_on(Some("minimax/minimax-m2.1")),
            without,
            "and any other provider's, reached with a key of the account's"
        );

        assert!(
            OpenCode
                .environment_on(Some("opencode/big-pickle"))
                .is_empty(),
            "a model of opencode's own is never told to do without the provider \
             serving it, free-looking id or not"
        );
        assert!(
            OpenCode
                .environment_on(Some("opencode/crux-alpha-free"))
                .is_empty(),
            "which is the model a swap lands on, and still its own to run when \
             it is what was picked"
        );

        assert!(
            OpenCode.environment_on(None).is_empty(),
            "and a Pairing naming no model, or a Profile's login, has nothing \
             to protect and opencode's own pick is all it has"
        );
    }

    /// Which provider serves a model is the half of the id before the slash,
    /// and a word with no slash in it is nobody's.
    #[test]
    fn what_opencodes_own_provider_serves_is_read_off_the_id() {
        assert!(served_by_opencode("opencode/big-pickle"));
        assert!(served_by_opencode("opencode/crux-alpha-free"));

        assert!(!served_by_opencode("lmstudio/qwen4-35b-a3b"));
        assert!(!served_by_opencode("ollama/qwen3-coder:30b"));

        assert!(
            !served_by_opencode("lmstudio/opencode/not-really"),
            "the provider is the first half and nothing later in the id"
        );
        assert!(
            !served_by_opencode("opencode"),
            "and a bare word is no model of anybody's"
        );
    }
}

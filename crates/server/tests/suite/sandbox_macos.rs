//! What a session on a Mac can reach, asked by running a probe inside a
//! Conversation's sandbox.
//!
//! The macOS half of `tests/suite/sandbox.rs`, and settled the same way: nothing here
//! reads the policy the sandbox was built with. The policy *is* what is being
//! tested, and a test that asserts it asserts itself — it would go on passing
//! while Apple changed what one of its rules meant, or while a later rule
//! quietly widened another. What settles whether the rest of the machine is
//! still reachable is a command inside the sandbox trying to reach it, and
//! reporting what happened.
//!
//! **The vocabulary is a word apart from the Linux suite's**, and that word is
//! the difference between the two boundaries (ADR-0012). A path a session may
//! not reach on Linux is `absent`, because the mount namespace it is in was
//! never given one; the same path here is `refused` — really there, its
//! metadata readable, and every open of it denied. So a probe that finds
//! `absent` on a Mac has found something odd, and one that finds `refused` has
//! found the boundary working.
//!
//! With two exceptions, and both of them are the boundary working rather than
//! odd. A session's HOME is a directory of Verkstead's own here, so what is
//! *not* in it — the machine's keys, somebody's shell history — is absent
//! rather than refused: those are in another directory entirely, and that one
//! is refused. And a path nobody ever made is absent inside because it is
//! absent outside — which is what a configured bind naming a directory that is
//! not there comes to: the entry is skipped, and what a session finds at that
//! name is nothing rather than a refusal.
//!
//! **A Claude session's `.claude` is a third, and it is absent in both
//! senses.** It is a root of Verkstead's own, built out of an allowlist, so
//! what the account keeps beside the allowlist — its settings, its plugins, its
//! own skills — is not at `~/.claude` at all. The account's own directory is
//! still on the machine, and reached by its real path it is refused like
//! anything else.
//!
//! **Built on both Unixes and run on one machine.** Every test here is compiled
//! on the Linux runner and *ignored* there rather than left out of the build:
//! what they run is `sandbox-exec` and what they assert is a policy only a Mac
//! enforces, but a test nobody compiles is one that rots against the types it
//! is written for. So the Linux job reports them ignored, and the `macos-15`
//! job runs them.
//!
//! Not on Windows, which is where "everywhere" stops. The rendering these are
//! about is not compiled there — see `sandbox`, which is where that is decided
//! — and the paths a probe reaches for are Unix paths that a Windows machine
//! could say nothing about either way.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use verkstead_server::attachments::Attachments;
use verkstead_server::build_cache::BuildCache;
use verkstead_server::handoffs::Handoffs;
use verkstead_server::platform::{Environment, Platform, home_dir};
use verkstead_server::sandbox::{
    Bind, Closing, Executable, Homes, Reachable, Rendering, Sandbox, SandboxConfig,
};
use verkstead_server::settings::Settings;
use verkstead_server::skills::Skills;
use verkstead_server::store;

use crate::opencode_login::{
    OPENCODE_CREDENTIALS, OPENCODE_LOGGED_IN, OPENCODE_STAND_IN_CREDENTIALS, opencode_stand_in,
};

/// The one Author a test's sessions commit as, keyed `work`.
const THE_AUTHOR: &str =
    "authors:\n  - id: work\n    name: Tobias Cohen\n    email: tobi@tobico.net\n";

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// Where the server this Conversation belongs to is listening — which is what a
/// session inside is told to put its Question Sets to.
const LISTENING: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8422);

/// What the settings page's Instructions card was given, as `config.yaml` holds
/// it — and what every root's global instructions file holds, byte for byte.
const THE_INSTRUCTIONS: &str = "Say what you changed.\n\n- And why.\n";

/// And the same text as the settings page saves it: one `config.yaml` key, in
/// the block scalar that keeps a paragraph's blank line and a list's indent.
const THE_INSTRUCTIONS_CONFIGURED: &str =
    "instructions: |\n  Say what you changed.\n\n  - And why.\n";

/// And the Repo's own instructions, in the Worktree, which are the Repo's.
const THE_REPOS_OWN: &str = "# what this repository says about itself\n";

/// What stands in for the server's own image: an executable that says which
/// build it is, as the Linux suite's does.
const SAYS_WHICH_BUILD: &str = "#!/bin/sh\nprintf 'verkstead 0.0.0-the-servers-own\\n'\n";

/// The shell the probe is written in, by its whole path.
///
/// Which is also the one path on a Mac that reads `/private/var/select/sh` on
/// its way up, and so the one that would fail if the system list forgot it.
const SH: &str = "/bin/sh";

/// And the one tool the probe reaches for that a shell has no builtin of.
///
/// Absolute, as everything the probe runs is: what a session's `PATH` holds is
/// one of the things being probed, so a probe that found its own tools through
/// it would be leaning on the answer.
const CURL: &str = "/usr/bin/curl";

/// And the one the companion probes read a file with. `git` is the other, and
/// it is looked for rather than written out — see [`on_the_host`].
const CAT: &str = "/bin/cat";

/// And the one thing here asked of the machine rather than of a sandbox: the
/// process table, which is where a lifetime is read off.
const PS: &str = "/bin/ps";

/// What the stub sccache says when it is asked to be a session's client, which
/// is the half a session runs — see [`Grilling::sccache`] for the other one.
const SAYS_WHICH_SCCACHE: &str = "printf 'sccache 0.0.0-the-one-resolved\\n'\n";

/// What the compile server's report is called inside the build cache, which is
/// the one directory both it and this test can write to and read.
const COMPILE_SERVER_REPORT: &str = "compile-server-report";

/// A Conversation part-way through its first grilling: a Repo in a directory of
/// its own, a Profile to run as, and a worktree under Verkstead's own state
/// directory.
///
/// Everything is real, for the reason the Linux fixture is: what the sandbox
/// describes is read off those, and a fixture that hand-built the paths would
/// prove the probe works rather than that the sandbox does.
struct Grilling {
    /// Kept alive for as long as the fixture is: the directories go when these
    /// drop, and a worktree that vanished mid-probe would fail obscurely.
    elsewhere: tempfile::TempDir,
    state: tempfile::TempDir,
    home: tempfile::TempDir,

    /// Where the Repo is, and the sibling checkout beside it that no session
    /// has any business seeing.
    repo: PathBuf,
    sibling: PathBuf,

    conversation: store::Conversation,
    profile: store::Profile,

    /// The store the Conversation and its Profiles were written into, for the
    /// tests that want a second account to run under.
    pool: sqlx::SqlitePool,

    skills: Skills,
    verkstead: Executable,
    handoffs: Handoffs,

    /// And where the files the human attached to it are, which is a root under
    /// that directory again — one directory per Conversation, and read-only
    /// inside every session the Conversation has.
    attachments: Attachments,
    settings: Settings,
}

impl Grilling {
    /// The sandbox this Conversation's session would run in.
    ///
    /// With no shared build cache and no configured binds, which is what every
    /// test that is not about one of those wants: a cache is one directory and
    /// four variables, and a test asking what else is inside should not have to
    /// know about them.
    fn sandbox(&self) -> Sandbox {
        self.sandbox_under(&self.profile)
    }

    /// And one around a Profile that is not the fixture's own, which is how
    /// each of the other account shapes gets a sandbox to be probed inside.
    fn sandbox_under(&self, profile: &store::Profile) -> Sandbox {
        self.composed(profile, &BuildCache::none(), vec![])
    }

    /// And one built off a `homes` the caller holds, which is how two
    /// sandboxes come to share a register of what is running in which root and
    /// in the HOME they are both in — the server has one `Homes` and starts
    /// every session and terminal off it, where a fixture asking twice would
    /// get two.
    fn sandbox_in(&self, homes: &Homes, profile: &store::Profile) -> Sandbox {
        Sandbox::for_conversation(
            &self.conversation,
            profile,
            // The model a Pairing on this Profile would fall back to, which is
            // what a sandbox built under it runs — see `Sandbox::model`.
            profile.model(),
            homes,
            &Reachable::at(LISTENING),
            &self.skills,
            &self.verkstead,
            &self.handoffs,
            &self.attachments,
            &self.settings.secrets(),
            &self.settings.config(),
            &BuildCache::none(),
            vec![],
        )
        .expect("a grilling Conversation has a worktree to build a sandbox around")
    }

    /// One with `extra` on top of it, which is whatever Sandbox Configuration
    /// asked for.
    fn sandbox_with(&self, extra: Vec<Bind>) -> Sandbox {
        self.composed(&self.profile, &BuildCache::none(), extra)
    }

    /// And one built around `cache`, which is what the tests about the shared
    /// build cache ask for. What is switched on and how big it may grow is read
    /// out of `config.yaml` as the sandbox is built, so a test says that by
    /// writing the file — see [`Grilling::configure`].
    fn sandbox_caching(&self, cache: &BuildCache) -> Sandbox {
        self.composed(&self.profile, cache, vec![])
    }

    fn composed(&self, profile: &store::Profile, cache: &BuildCache, extra: Vec<Bind>) -> Sandbox {
        Sandbox::for_conversation(
            &self.conversation,
            profile,
            // The model a Pairing on this Profile would fall back to, which is
            // what a sandbox built under it runs — see `Sandbox::model`.
            profile.model(),
            &self.homes(),
            &Reachable::at(LISTENING),
            &self.skills,
            &self.verkstead,
            &self.handoffs,
            &self.attachments,
            &self.settings.secrets(),
            &self.settings.config(),
            cache,
            extra,
        )
        .expect("a grilling Conversation has a worktree to build a sandbox around")
    }

    /// `config.yaml`, which is who a session commits as and how its shared
    /// build cache is set — read as each sandbox is built, so a test writes it
    /// before asking for one.
    fn configure(&self, yaml: &str) {
        std::fs::write(self.settings.config_path(), yaml).unwrap();
    }

    /// And the file the GitHub token is in, which the compile server has no
    /// business reaching.
    fn configure_github_token(&self, yaml: &str) {
        std::fs::write(self.settings.secrets_path(), yaml).unwrap();
    }

    /// Where the shared build cache is on the host, which is a directory of the
    /// fixture's own rather than the machine's XDG one.
    fn cache_dir(&self) -> PathBuf {
        self.state.path().join("build-cache")
    }

    /// And the directory beside the Worktrees, which is where a store goes
    /// that has to be on one filesystem with the project — named by the server
    /// rather than spelled here, for the reason every other path this fixture
    /// hands over is read off the record.
    fn stores_dir(&self) -> PathBuf {
        verkstead_server::languages::stores(self.state.path())
    }

    /// The Worktrees directory the compile server is shown of the Data
    /// Directory, which is where this fixture's own worktree already is.
    fn worktrees_dir(&self) -> PathBuf {
        self.state.path().join("worktrees")
    }

    /// A cache at that directory, with a stub sccache where `compiling` says
    /// so.
    ///
    /// The stub is a script that says which build it is, for the reason
    /// [`SAYS_WHICH_BUILD`] is one: what has to be shown is that the file the
    /// server resolved is the file a session finds beside its own `verkstead`,
    /// and a real sccache would answer that question with whatever the machine
    /// happened to have installed.
    fn cache(&self, compiling: bool) -> BuildCache {
        let dir = self.cache_dir();
        std::fs::create_dir_all(&dir).unwrap();

        let cache = BuildCache::at(
            dir,
            compiling.then(|| self.sccache()),
            self.state.path().to_owned(),
        );

        // And the directory beside the Worktrees, which a built-in descriptor
        // names now — see [`Grilling::stores_dir`]. Made by the server's own
        // call rather than here, because that is what a session spawn does.
        cache.opening(&self.settings.config());

        cache
    }

    /// The stub sccache, written where the server would have found a real one.
    ///
    /// Both halves of one, as the Linux suite's is. Asked to be the **compile
    /// server** it writes down what its own sandbox can reach and then sits
    /// there holding it, which is what a real sccache does and the only thing
    /// about it worth asserting: the paths it is checked against are this
    /// fixture's, so they are written into the script rather than looked for in
    /// an environment that is closed by the time it runs. Asked anything else
    /// it is a session's client, and says which build it is.
    fn sccache(&self) -> PathBuf {
        let path = self.state.path().join("sccache");
        let settings = Settings::in_data_dir(self.state.path());

        let script = format!(
            r#"#!/bin/sh
{PROBE}
if [ "${{SCCACHE_START_SERVER-}}" = "1" ]; then
    {{
        # Which is the pid the server holds, `sandbox-exec` having exec'd this
        # rather than started it beside itself — and so the process group
        # everything about this sandbox's lifetime is said about.
        say pid $$
        say home "$HOME"
        say no-daemon "${{SCCACHE_NO_DAEMON-unset}}"
        say idle "${{SCCACHE_IDLE_TIMEOUT-unset}}"
        say size "${{SCCACHE_CACHE_SIZE-unset}}"
        say sccache-dir "${{SCCACHE_DIR-unset}}"
        dir {worktrees} worktrees
        dir {cache} cache
        dir {handoffs} handoffs
        dir {attachments} attachments
        file {database} database
        file {config} config
        file {secrets} secrets
    }} > {report}
    # Held open, because what is being asserted is a server that is *there* —
    # and bounded, because nothing in the test stops it.
    sleep 30
    exit 0
fi
{SAYS_WHICH_SCCACHE}"#,
            worktrees = quoted(&self.worktrees_dir()),
            cache = quoted(&self.cache_dir()),
            handoffs = quoted(&self.state.path().join("handoffs")),
            attachments = quoted(&self.state.path().join("attachments")),
            database = quoted(&self.state.path().join("verkstead.db")),
            config = quoted(&settings.config_path()),
            secrets = quoted(&settings.secrets_path()),
            report = quoted(&self.cache_dir().join(COMPILE_SERVER_REPORT)),
        );

        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        path
    }

    /// Put a file in the Conversation's attachments directory, the way an upload
    /// does — see the Linux suite's own, which is the same fixture for the same
    /// reason: what is being probed is the reach, and a route and a row are the
    /// attaching tests' half.
    fn attach(&self, name: &str, body: &[u8]) -> PathBuf {
        let directory = self.attachments_dir();

        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join(name), body).unwrap();

        directory
    }

    /// Where that directory is, which on this platform is also the path a
    /// session reads it at: there is no bind to put it anywhere else, so the
    /// policy reaches the Conversation's own subdirectory of the attachments
    /// root and the prompt names that.
    fn attachments_dir(&self) -> PathBuf {
        self.state
            .path()
            .join("attachments")
            .join(self.conversation.id.to_string())
    }

    /// The companion of that name, as the Conversation now carries it — where
    /// it was checked out, and what it holds.
    fn companion(&self, name: &str) -> &store::Companion {
        self.conversation
            .companions
            .iter()
            .find(|companion| companion.repo.name == name)
            .unwrap_or_else(|| panic!("the fixture added {name} as a companion"))
    }

    /// And where it was checked out, which is what a session is given.
    fn companion_worktree(&self, name: &str) -> &Path {
        self.companion(name)
            .worktree
            .as_deref()
            .expect("a grilling Conversation's companions are checked out")
    }

    fn worktree(&self) -> &Path {
        self.conversation
            .worktree
            .as_deref()
            .expect("a grilling Conversation has a worktree")
    }

    /// The Repo's own git directory, which is what a commit inside writes to.
    fn git_dir(&self) -> PathBuf {
        self.repo.join(".git")
    }

    /// The directory the Codex Profile names.
    fn codex_dir(&self) -> PathBuf {
        self.elsewhere.path().join("codex-account/.codex")
    }

    /// And the one the Grok Build Profile names.
    fn grok_dir(&self) -> PathBuf {
        self.elsewhere.path().join("grok-account/.grok")
    }

    /// And the home the OpenCode Profile names.
    fn opencode_home(&self) -> PathBuf {
        self.elsewhere.path().join("opencode-account/opencode")
    }

    /// A Profile of the second agent type, whose whole account is one home,
    /// holding what a Codex account that has been used holds: a login, a
    /// configuration naming a provider of its own beside the human's MCP
    /// servers, a rollout and a memory, and the human's own rules, skills and
    /// instructions — so that what a session's root leaves out is a claim about
    /// files that are there.
    async fn codex_profile(&self) -> store::Profile {
        let home = self.codex_dir();

        for dir in ["sessions/2026/09/01", "memories", "rules", "skills"] {
            std::fs::create_dir_all(home.join(dir)).unwrap();
        }

        for (file, contents) in [
            ("auth.json", "{\"the\": \"login\"}\n"),
            (
                "config.toml",
                "model_provider = \"proxy\"\n\n[model_providers.proxy]\n\
                 base_url = \"https://proxy.example/v1\"\n\n\
                 [mcp_servers.the-humans]\ncommand = \"npx\"\n",
            ),
            ("sessions/2026/09/01/rollout-the-humans.jsonl", "{}\n"),
            ("memories/MEMORY.md", "remembered\n"),
            ("rules/default.rules", "# the human's\n"),
            ("AGENTS.md", "# the human's\n"),
        ] {
            std::fs::write(home.join(file), contents).unwrap();
        }

        self.profile_of(
            "codex",
            store::Account::home(store::AgentType::CODEX, home),
            "gpt-5-codex",
        )
        .await
    }

    /// And one of the third, whose account is one home as the second's is.
    ///
    /// Holding what a Grok Build 1.0.13 account that has been used holds: a
    /// login, a configuration reaching a model of its own beside the human's MCP
    /// servers, a session's log, a memory, and the human's own skills and
    /// interface settings.
    async fn grok_profile(&self) -> store::Profile {
        let home = self.grok_dir();

        for dir in ["sessions/%2Fsrc/019-the-humans", "memory", "skills"] {
            std::fs::create_dir_all(home.join(dir)).unwrap();
        }

        for (file, contents) in [
            (
                "auth.json",
                "{\"https://auth.x.ai::the-humans\": {\"key\": \"the login\"}}\n",
            ),
            (
                "config.toml",
                "[model.the-proxy]\nbase_url = \"https://proxy.example/v1\"\n\n\
                 [mcp_servers.the-humans]\ncommand = \"npx\"\n",
            ),
            ("sessions/%2Fsrc/019-the-humans/updates.jsonl", "{}\n"),
            ("memory/MEMORY.md", "remembered\n"),
            ("pager.toml", "# the human's\n"),
        ] {
            std::fs::write(home.join(file), contents).unwrap();
        }

        self.profile_of(
            "grok",
            store::Account::home(store::AgentType::GROK, home),
            "grok-4.6",
        )
        .await
    }

    /// And one of the fourth, whose account is one home holding the two
    /// directories opencode keeps an account in — made the way a human makes
    /// one, a `HOME=<it> opencode` run leaving exactly these.
    async fn opencode_profile(&self) -> store::Profile {
        let home = self.opencode_home();
        let config = home.join(".config/opencode");
        let data = home.join(".local/share/opencode");

        std::fs::create_dir_all(config.join("skills")).unwrap();
        std::fs::write(
            config.join("opencode.jsonc"),
            "{\n  // The human's own proxy.\n  \"provider\": { \"proxy\": { \"options\": { \"baseURL\": \"https://proxy.example/v1\" } } },\n  \"mcp\": { \"the-humans\": {} },\n}\n",
        )
        .unwrap();
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("opencode.db"), "the human's sessions\n").unwrap();
        // What a stand-in `opencode` exports as this account's credentials: on
        // the 2.x line a login is rows in that store rather than a file beside
        // it — see `OPENCODE_STAND_IN_CREDENTIALS`.
        std::fs::write(
            data.join(OPENCODE_STAND_IN_CREDENTIALS),
            OPENCODE_CREDENTIALS,
        )
        .unwrap();

        self.profile_of(
            "opencode",
            store::Account::home(store::AgentType::OPENCODE, home),
            "opencode/big-pickle",
        )
        .await
    }

    /// One of those, saved into the same store the fixture's own was.
    async fn profile_of(&self, name: &str, account: store::Account, model: &str) -> store::Profile {
        store::create_profile(
            &self.pool,
            &store::ProfileFacts {
                name: Some(name.to_owned()),
                account,
                models: vec![model.to_owned()],
                memory: true,
            },
        )
        .await
        .unwrap()
        .expect("nothing is called that yet")
    }

    /// The homes this server hands out: the fixture's own directory where the
    /// machine's is, and its state directory to make a session's own under.
    ///
    /// The two are not the same thing here, and that is what half of these
    /// tests turn on: the first is the host's home, which is refused, and a
    /// session's own HOME is a directory of Verkstead's made fresh under the
    /// second.
    fn homes(&self) -> Homes {
        Homes::on(
            Platform::HERE,
            self.home.path().to_owned(),
            self.state.path(),
        )
    }

    /// Where the machine's own home is, which is nobody inside's.
    fn home_path(&self) -> &Path {
        self.home.path()
    }

    /// And where this Conversation's own HOME is: under the state directory,
    /// named for the Conversation, which is the directory every root of it is
    /// built in — see `verkstead_server::sandbox::Homes`.
    fn session_home(&self) -> PathBuf {
        self.state
            .path()
            .join("homes")
            .join(self.conversation.id.to_string())
    }
}

/// Stand one up, with no companion repos — which is the ordinary Conversation
/// and what most of these tests are about.
async fn grilling() -> Grilling {
    grilling_alongside(&[]).await
}

/// And one configured with companion repos, each registered under the name
/// given and added in the mode given.
///
/// They are added while the Conversation is still drafting, which is the only
/// time they can be, and then checked out beside its own the way a grill start
/// checks them out: a read-write companion on a branch of its own, a read-only
/// one detached at the commit its base resolved to.
async fn grilling_alongside(companions: &[(&str, store::CompanionMode)]) -> Grilling {
    let elsewhere = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();

    // A gitconfig of the machine's and a private key beside it: neither is any
    // session's business, and both are here so that "the host's home is
    // refused" is a claim about a directory with something in it.
    std::fs::write(
        home.path().join(".gitconfig"),
        "[user]\n\tname = Whoever The Host Is\n\temail = host@verkstead.invalid\n",
    )
    .unwrap();
    std::fs::create_dir_all(home.path().join(".ssh")).unwrap();
    std::fs::write(home.path().join(".ssh/id_ed25519"), "a private key\n").unwrap();

    let repo = repository(elsewhere.path().join("verkstead"));
    let sibling = repository(elsewhere.path().join("something-else"));

    let pool = store::open_database(&state.path().join("verkstead.db"))
        .await
        .unwrap();

    let repo_row = store::register_repo(&pool, &repo, "verkstead", "main")
        .await
        .unwrap()
        .expect("the Repo registers");

    let claude_dir = elsewhere.path().join("account/.claude");
    let config_file = elsewhere.path().join("account/.claude.json");
    std::fs::create_dir_all(&claude_dir).unwrap();
    std::fs::write(claude_dir.join("settings.json"), "{}\n").unwrap();
    std::fs::write(&config_file, "{}\n").unwrap();

    // And skills of the account's own, which are what a session must not be
    // grilled by: a Profile is an account to run as rather than a second
    // opinion about how to work. Really there, so that a probe finding nothing
    // has found the rule covering them rather than an empty directory.
    std::fs::create_dir_all(claude_dir.join("skills/the-accounts-own")).unwrap();
    std::fs::write(
        claude_dir.join("skills/the-accounts-own/SKILL.md"),
        "# what the account would have been grilled by\n",
    )
    .unwrap();

    // And the rest of what a human's account holds: a login, which a session is
    // given, beside plugins, a global CLAUDE.md and another repository's
    // transcripts, which it is not.
    std::fs::write(
        claude_dir.join(".credentials.json"),
        "{\"the\": \"login\"}\n",
    )
    .unwrap();
    std::fs::create_dir_all(claude_dir.join("plugins/the-accounts-own")).unwrap();
    std::fs::write(claude_dir.join("CLAUDE.md"), "# the human's own\n").unwrap();
    std::fs::create_dir_all(claude_dir.join("projects/-Users-you-src-something-else")).unwrap();

    let profile = store::create_profile(
        &pool,
        &store::ProfileFacts {
            name: Some("work".to_owned()),
            account: store::Account::claude(claude_dir, config_file),
            models: vec!["claude-opus-5".to_owned()],
            memory: true,
        },
    )
    .await
    .unwrap()
    .expect("the Profile saves");

    let id = store::start_conversation(&pool, repo_row.id, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .expect("the Conversation starts");

    store::set_grilling_pairing(&pool, id, &profile.id, profile.model())
        .await
        .unwrap();

    // The worktree git itself made, where the server puts one.
    let worktree = state.path().join("worktrees/verkstead-rate-limiting");
    std::fs::create_dir_all(worktree.parent().unwrap()).unwrap();
    let commit = git(&repo, &["rev-parse", "HEAD"]).trim().to_owned();
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-b",
            "rate-limiting",
            &worktree.to_string_lossy(),
            &commit,
        ],
    );

    // And one beside it per companion the test asked for, in the shape its mode
    // gives it — see [`grilling_alongside`].
    let mut checkouts = Vec::new();

    for (name, mode) in companions {
        let path = repository(elsewhere.path().join(name));
        let registered = store::register_repo(&pool, &path, name, "main")
            .await
            .unwrap()
            .expect("the companion Repo registers");

        assert_eq!(
            store::add_companion(&pool, id, registered.id)
                .await
                .unwrap(),
            store::Adding::Added,
        );
        assert_eq!(
            store::configure_companion(&pool, id, registered.id, store::Change::Mode(*mode))
                .await
                .unwrap(),
            store::Configured::Saved,
        );

        let at = git(&path, &["rev-parse", "HEAD"]).trim().to_owned();

        // Named for the Repo and what the checkout holds, as the real one is:
        // the branch where there is one, and the base it stands at where there
        // is not.
        let checkout = match mode {
            store::CompanionMode::ReadOnly => {
                let checkout = state.path().join(format!("worktrees/{name}-main"));
                git(
                    &path,
                    &[
                        "worktree",
                        "add",
                        "--detach",
                        &checkout.to_string_lossy(),
                        &at,
                    ],
                );
                checkout
            }
            store::CompanionMode::ReadWrite => {
                let checkout = state.path().join(format!("worktrees/{name}-rate-limiting"));
                git(
                    &path,
                    &[
                        "worktree",
                        "add",
                        "-b",
                        "rate-limiting",
                        &checkout.to_string_lossy(),
                        &at,
                    ],
                );
                checkout
            }
        };

        checkouts.push(store::CompanionWorktree {
            repo_id: registered.id,
            path: checkout,
            base_commit: Some(at),
        });
    }

    store::start_in(
        &pool,
        id,
        &store::State::named("grilling"),
        &commit,
        &worktree,
        &checkouts,
    )
    .await
    .unwrap();

    let conversation = store::load_conversation(&pool, id)
        .await
        .unwrap()
        .expect("the Conversation is there");

    let skills =
        Skills::installed(Platform::HERE, state.path()).expect("this binary carries skills");
    let handoffs = Handoffs::under(state.path());
    let attachments = Attachments::under(state.path());
    let settings = Settings::in_data_dir(state.path());

    // Not under `bin/`, which is where this platform links what a session finds
    // — the image is the server's own file wherever it happens to be, and a
    // fixture that stood it where the link goes would be proving nothing about
    // the link.
    let image = state.path().join("image/verkstead");
    std::fs::create_dir_all(image.parent().unwrap()).unwrap();
    std::fs::write(&image, SAYS_WHICH_BUILD).unwrap();
    std::fs::set_permissions(&image, std::fs::Permissions::from_mode(0o755)).unwrap();
    let verkstead = Executable::at(Platform::HERE, image, state.path())
        .expect("the executable was just written");

    Grilling {
        elsewhere,
        state,
        home,
        repo,
        sibling,
        conversation,
        profile,
        pool,
        skills,
        verkstead,
        handoffs,
        attachments,
        settings,
    }
}

/// A git repository at `path`, with one commit on `main`.
fn repository(path: PathBuf) -> PathBuf {
    std::fs::create_dir_all(&path).unwrap();
    git(&path, &["init", "--initial-branch", "main"]);
    git(&path, &["config", "user.email", "local@verkstead.invalid"]);
    git(&path, &["config", "user.name", "Whatever The Repo Says"]);
    std::fs::write(path.join("README.md"), "# a repository\n").unwrap();
    git(&path, &["add", "README.md"]);
    git(&path, &["commit", "-m", "first"]);

    path
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .expect("git should be on the PATH for these tests");

    assert!(
        output.status.success(),
        "git {args:?} failed in {}",
        dir.display()
    );

    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// What the probe says about one path: `write`, `read`, `refused` or `absent`.
///
/// The three that are not `absent` are attempted rather than asked of the
/// metadata, for the reason the Linux probe attempts them: a read-only rule and
/// a directory somebody has no write permission on look identical to `test -w`,
/// and only one of them is the surface being described. And `absent` is asked
/// of the metadata, which on this platform a session may always read — so a
/// path that is really there and wholly denied comes back `refused` rather than
/// `absent`, and the difference is the whole of what makes this boundary
/// Apple's.
const PROBE: &str = r#"
say() { printf '%s=%s\n' "$1" "$2"; }

dir() {
    if [ ! -d "$1" ]; then say "$2" absent; return; fi
    if (exec 3> "$1/.verkstead-probe") 2>/dev/null; then
        rm -f "$1/.verkstead-probe"
        say "$2" write
    elif ls "$1" >/dev/null 2>&1; then
        say "$2" read
    else
        say "$2" refused
    fi
}

file() {
    if [ ! -f "$1" ]; then say "$2" absent; return; fi
    # Opening for append is the write, and it changes not a byte of what is
    # there. In a subshell, because a redirection that fails takes the shell
    # attempting it down with it.
    if (exec 3>> "$1") 2>/dev/null; then
        say "$2" write
    elif cat "$1" >/dev/null 2>&1; then
        say "$2" read
    else
        say "$2" refused
    fi
}
"#;

/// Run `script` inside `sandbox` and read back what it reported.
///
/// **A probe that did not run says everything it can about why.** There is no
/// Mac to reproduce one on for whoever reads this — the only machine that
/// enforces this boundary is the CI runner — so the whole of what a failure
/// here can ever be diagnosed from is what this prints. How the process ended
/// matters as much as what it said: `sandbox-exec` reports a policy it will not
/// compile and a command it cannot exec on stderr and exits, and a start-up
/// killed by the policy itself says nothing at all and dies on a signal. The
/// two look identical from an exit code alone, and the policy is what either of
/// them is about.
fn probe(sandbox: &Sandbox, script: &str) -> BTreeMap<String, String> {
    probe_closing(sandbox, script).0
}

/// The same, keeping what the session's ending is left to see to — which is
/// what the tests about a login written inside have to close themselves.
fn probe_closing(sandbox: &Sandbox, script: &str) -> (BTreeMap<String, String>, Closing) {
    let whole = format!("{PROBE}\n{script}\n");
    let (rendering, closing) = sandbox
        .command(&[SH, "-c", &whole])
        .expect("a rendering on a platform with no identity to make");

    let output = Command::try_from(&rendering)
        .expect("a rendering with no container")
        .stdin(Stdio::null())
        .output()
        .expect("sandbox-exec is part of macOS");

    assert!(
        output.status.success(),
        "the probe did not run inside the sandbox.\n\
         how it ended: {}\n\
         stdout: {:?}\n\
         stderr: {:?}\n\
         the policy it was given:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        policy_of(&rendering),
    );

    let reported = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();

    (reported, closing)
}

/// The policy `command` applies, read back off the argument it carries it in.
///
/// Off the command rather than asked of the server, because that is what was
/// actually handed to `sandbox-exec`: a reader of a failure wants the string
/// that failed rather than one built again beside it.
fn policy_of(rendering: &Rendering) -> String {
    let mut args = rendering.argv().iter();

    while let Some(arg) = args.next() {
        if arg == "-p" {
            return args
                .next()
                .map(|policy| policy.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
    }

    String::from("(there is no -p on this command at all)")
}

/// Where a program a session could run is on this host, absolute.
///
/// One tool the probe needs is looked for rather than named, because a Mac
/// keeps more than one `git` and which of them a machine has is its own
/// business: Homebrew's where somebody installed it, and Apple's under
/// `/usr/bin`, which is a shim into whichever developer tools are selected.
///
/// Looked for where a **session** would look rather than on the test's own
/// `PATH`, and that is the point of the list: the two are different, and a
/// probe running a copy the policy does not reach would be a test failing over
/// where this machine keeps its tools. So this is the reachable part of a
/// session's own `PATH`, in its order — Homebrew's prefix, the system, and
/// nix-darwin's — with `/usr/local` left out of it, which is on that `PATH`
/// and in none of the system list behind it.
fn on_the_host(program: &str) -> PathBuf {
    [
        "/opt/homebrew/bin",
        "/usr/bin",
        "/bin",
        "/run/current-system/sw/bin",
    ]
    .into_iter()
    .map(|dir| Path::new(dir).join(program))
    .find(|path| path.is_file())
    .unwrap_or_else(|| panic!("{program} should be somewhere a session could run it"))
}

/// A path as the probe's shell will read it: one word, whatever the directory
/// somebody's temporary files are under is called.
fn quoted(path: &Path) -> String {
    format!("'{}'", path.display())
}

/// And what a path really is, which is what a session inside sees.
///
/// A Mac is made of symlinks that matter — a temporary directory is under
/// `/private/var/folders` however it was handed over — so a test comparing what
/// the probe printed against a path this process is holding has to compare the
/// resolved ones.
fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).expect("the fixture's directories are all there")
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_worktree_and_the_git_directory_are_what_can_be_written() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {worktree} worktree
            dir {git_dir} git-dir
            "#,
            worktree = quoted(fixture.worktree()),
            git_dir = quoted(&fixture.git_dir()),
        ),
    );

    assert_eq!(
        reported["worktree"], "write",
        "the Worktree is where the work is done"
    );
    assert_eq!(
        reported["git-dir"], "write",
        "and the git directory behind it is what a commit writes to"
    );
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_system_comes_in_read_only() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        dir /usr/bin usr-bin
        file /bin/sh sh
        dir /usr/local no-writing-in-the-system
        "#,
    );

    assert_eq!(
        reported["usr-bin"], "read",
        "the tools a session runs are the machine's own"
    );
    assert_eq!(
        reported["sh"], "read",
        "and so is the shell it runs them from"
    );
    assert_ne!(
        reported["no-writing-in-the-system"], "write",
        "a session may run what the machine has and may not change it"
    );
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn no_other_checkout_on_the_machine_is_reachable() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {sibling} sibling
            dir {elsewhere} outside-path
            file {readme} repo-readme
            file {gitconfig} host-gitconfig
            file {key} host-key
            "#,
            sibling = quoted(&fixture.sibling),
            elsewhere = quoted(fixture.elsewhere.path()),
            readme = quoted(&fixture.repo.join("README.md")),
            gitconfig = quoted(&fixture.home_path().join(".gitconfig")),
            key = quoted(&fixture.home_path().join(".ssh/id_ed25519")),
        ),
    );

    assert_eq!(
        reported["sibling"], "refused",
        "another repository in the same directory is another \
         Conversation's business"
    );
    assert_eq!(
        reported["repo-readme"], "refused",
        "the checkout the worktree was made from is not the worktree"
    );
    assert_eq!(
        reported["host-gitconfig"], "refused",
        "who a session commits as is configured rather than found lying about \
         in a home directory"
    );
    assert_eq!(
        reported["host-key"], "refused",
        "and the machine's keys are nobody inside's"
    );
    assert_eq!(
        reported["outside-path"], "refused",
        "where the Repo happens to live is not where a session may work"
    );
}

/// And Verkstead's own Data Directory least of all: it holds every
/// Conversation's record and the settings files the human's credentials are in.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn verksteads_own_state_is_no_sessions_business() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {data} data-dir
            file {database} database
            "#,
            data = quoted(fixture.state.path()),
            database = quoted(&fixture.state.path().join("verkstead.db")),
        ),
    );

    assert_eq!(reported["data-dir"], "refused");
    assert_eq!(
        reported["database"], "refused",
        "the record of every Conversation is the server's and nobody else's"
    );
}

/// The difference between this boundary and bubblewrap's, proved rather than
/// argued (ADR-0012).
///
/// A session on a Mac can see that the machine has a home directory full of
/// somebody's work, and cannot read a byte of it. The Linux suite's own version
/// of this test asserts `absent` for the same paths, and both are right about
/// their own platform: what the two mechanisms share is what is *reachable*,
/// which is what the description says and the whole of what it says.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_machine_is_refused_rather_than_hidden() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            if [ -d {sibling} ]; then say seen yes; else say seen no; fi
            dir {sibling} sibling
            "#,
            sibling = quoted(&fixture.sibling),
        ),
    );

    assert_eq!(
        reported["seen"], "yes",
        "Apple's sandbox denies rather than hides, and a test that read \
         `absent` here would be reading a path that had gone rather than one \
         that is refused"
    );
    assert_eq!(reported["sibling"], "refused");
}

/// The data volume is firmlinked in under `/System`, so every home directory on
/// the machine has a second name — which is why the system list holds
/// `/System/Library` rather than `/System`.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_data_volume_is_no_way_round_the_system_being_readable() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    // The sibling's own path, under the volume it is really on: what a session
    // would reach for if `/System` were readable whole.
    let round_the_back =
        Path::new("/System/Volumes/Data").join(real(&fixture.sibling).strip_prefix("/").unwrap());

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {round_the_back} round-the-back
            "#,
            round_the_back = quoted(&round_the_back),
        ),
    );

    assert!(
        reported["round-the-back"] == "refused" || reported["round-the-back"] == "absent",
        "a checkout no session may read is one it may not read by its other \
         name either, got {}",
        reported["round-the-back"],
    );
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_network_is_the_hosts_own() {
    use std::io::Write;
    use std::net::TcpListener;

    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    // A listener in this process. Nothing here touches the internet: what is
    // being shown is that the loopback inside is the machine's, which is what
    // `--share-net` leaves on Linux and what a policy with `network*` in it
    // leaves here.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    let answering = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the probe connects");
        stream
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
            .unwrap();
    });

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            if {CURL} --silent --max-time 10 --output /dev/null "http://127.0.0.1:{port}/"; then
                say network reached
            else
                say network unreachable
            fi
            "#,
        ),
    );

    assert_eq!(
        reported["network"], "reached",
        "the filesystem is the boundary; the network is not"
    );

    answering.join().unwrap();
}

/// The Keychain is the one service a session is refused, and a keychain of
/// the session's own making is no way round it: what refuses is the lookup of
/// the service every keychain is read and written through, not the file.
///
/// A keychain made inside HOME rather than the human's own, so the probe holds
/// on a runner with no login keychain and touches nothing of anybody's — and
/// so that it fails without the narrowing, which a probe of the human's
/// keychain would not: a session's HOME has no search list to find one by.
/// Beside it, what the narrowing must leave alone: who the user is and what a
/// name resolves to, both of which are mach lookups too.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_keychain_is_refused_and_nothing_else_is() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        k="$HOME/probe.keychain"
        if /usr/bin/security create-keychain -p probe "$k" 2>/dev/null \
            && /usr/bin/security add-generic-password -s verkstead -a probe -w secret "$k" 2>/dev/null \
            && /usr/bin/security find-generic-password -s verkstead -a probe -w "$k" >/dev/null 2>&1; then
            say keychain reached
        else
            say keychain refused
        fi

        if /usr/bin/id -un >/dev/null 2>&1; then say user known; else say user unknown; fi

        if /usr/bin/dscacheutil -q host -a name localhost | grep -q ip_address; then
            say name resolved
        else
            say name unresolved
        fi
        "#,
    );

    assert_eq!(
        reported["keychain"], "refused",
        "a session that reaches the Keychain reaches the human's secrets, and a \
         harness keeps its login there rather than in the Profile's account"
    );
    assert_eq!(
        reported["user"], "known",
        "who the user is is not the Keychain"
    );
    assert_eq!(
        reported["name"], "resolved",
        "and nor is what a name resolves to"
    );
}

#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_session_starts_in_its_worktree_with_nothing_of_the_servers_environment() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        say cwd "$(pwd)"
        say server "${VERKSTEAD_SERVER-unset}"
        say cargo "${CARGO_MANIFEST_DIR-unset}"
        "#,
    );

    assert_eq!(
        Path::new(&reported["cwd"]),
        real(fixture.worktree()),
        "a session starts where the work is"
    );
    assert!(
        reported["server"].starts_with("http://127.0.0.1:8422/"),
        "and knows where to put a Question Set, got {}",
        reported["server"],
    );
    assert_eq!(
        reported["cargo"], "unset",
        "and carries nothing of whatever started the server: the environment \
         inside is the description's, whole"
    );
}

/// The Profile's account is where its backend looks for it, inside a HOME that
/// is the session's own and holds nothing but what Verkstead put there.
///
/// The Linux suite's claim with one thing added: there, HOME is an empty
/// filesystem with the account mounted into it; here it is a real directory of
/// Verkstead's own with the account linked into it, and what keeps the
/// machine's own home out of it is the policy rather than the directory never
/// having been there. And the Conversation's handoff directory is in it too,
/// which on Linux is under `/tmp` — a Mac has one real `/tmp` that every
/// Conversation would be sharing a link in, so the one directory that is
/// already this Conversation's own is where it goes instead.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_profiles_pair_is_the_whole_of_what_home_holds() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        dir "$HOME/.claude" claude-dir
        file "$HOME/.claude/settings.json" settings
        file "$HOME/.claude.json" claude-config
        file "$HOME/.ssh/id_ed25519" private-key
        say home "$(ls -A "$HOME" | sort | tr '\n' ' ')"
        "#,
    );

    assert_eq!(
        reported["claude-dir"], "write",
        "a session writes its own session logs and settings"
    );
    assert_eq!(
        reported["settings"], "write",
        "into a root of its own, whose settings are the ones Verkstead wrote"
    );
    assert_eq!(reported["claude-config"], "write");
    assert_eq!(
        reported["private-key"], "absent",
        "a session's HOME is its own, so the machine's is not even the same \
         directory to be refused in"
    );
    assert_eq!(
        reported["home"], ".claude .claude.json verkstead ",
        "and nothing else is in it: the pair, and the handoff directory that \
         is under HOME on this platform"
    );
}

/// And for each of the three backends whose whole account is one home or two,
/// that account is where *its* backend looks and nothing of Claude's is beside
/// it.
///
/// Two accounts of different shapes cannot both be right about `~`, so what is
/// linked in is the account's own type's and only that.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_home_account_is_where_its_backend_looks_for_it() {
    let fixture = grilling().await;

    for (profile, held) in [
        (fixture.codex_profile().await, ".codex verkstead "),
        (fixture.grok_profile().await, ".grok verkstead "),
        (
            fixture.opencode_profile().await,
            ".config .local verkstead ",
        ),
    ] {
        let sandbox = fixture.sandbox_under(&profile);

        let reported = probe(
            &sandbox,
            r#"
            dir "$HOME/.codex" codex-home
            file "$HOME/.codex/config.toml" codex-config
            dir "$HOME/.grok" grok-home
            dir "$HOME/.config/opencode" opencode-config
            file "$HOME/.local/share/opencode/opencode.db" opencode-db
            dir "$HOME/.claude" claude-dir
            say home "$(ls -A "$HOME" | sort | tr '\n' ' ')"
            "#,
        );

        assert_eq!(
            reported["home"], held,
            "the account this session runs under is the whole of what HOME \
             holds, beside the handoff directory every session gets there"
        );
        assert_eq!(
            reported["claude-dir"], "absent",
            "and no account of another shape is in it"
        );

        match held {
            ".codex verkstead " => {
                assert_eq!(reported["codex-home"], "write");
                assert_eq!(
                    reported["codex-config"], "write",
                    "with what the account already kept there"
                );
            }
            ".grok verkstead " => assert_eq!(reported["grok-home"], "write"),
            _ => {
                assert_eq!(reported["opencode-config"], "write");
                assert_eq!(
                    reported["opencode-db"], "write",
                    "which is the half of an opencode account that is the store, \
                     and the login is rows in it"
                );
            }
        }
    }
}

/// And one account's sessions cannot reach another's.
///
/// The thing the mount does for nothing on Linux, where an account nothing
/// bound in was never in the namespace at all. Here both accounts are real
/// directories on the machine and the session is running under one of them:
/// what makes the other one nobody's business is the policy, and this is the
/// probe that says so.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn one_accounts_sessions_cannot_reach_anothers() {
    let fixture = grilling().await;
    let other = fixture.codex_profile().await;
    let sandbox = fixture.sandbox();

    let theirs = other.account.directory();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {theirs} the-other-account
            file {config} the-other-config
            "#,
            theirs = quoted(theirs),
            config = quoted(&theirs.join("config.toml")),
        ),
    );

    assert_eq!(
        reported["the-other-account"], "refused",
        "a session runs as one account, and the rest are somebody else's"
    );
    assert_eq!(reported["the-other-config"], "refused");
}

/// The skills a session reads are the ones this binary ships, and only those.
///
/// At a path of Verkstead's own on both platforms, and the same path only on
/// one of them: nothing can be created at `/` on a Mac, so what a session is
/// told to read is the directory they were really written into — which is the
/// one part of the Data Directory a session may reach, and read-only at that.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_skills_inside_are_the_bundled_ones_and_only_those() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let inside = fixture.skills.inside().to_owned();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            file {grilling} grilling
            say installed "$(ls {inside}/verkstead | sort | tr '\n' ' ')"
            dir {data} data-dir
            file "$HOME/.claude/CLAUDE.md" claude-md
            dir "$HOME/.claude/skills" the-accounts-own
            "#,
            grilling = quoted(&inside.join("verkstead/grilling/SKILL.md")),
            inside = quoted(&inside),
            data = quoted(fixture.state.path()),
        ),
    );

    assert_eq!(
        reported["grilling"], "read",
        "the bundled grilling skill is installed, and is not a session's to rewrite"
    );
    assert_eq!(
        reported["installed"],
        installed_on_the_host(&fixture.skills),
        "and the whole of what this binary ships is there"
    );
    assert_eq!(
        reported["data-dir"], "refused",
        "while the directory holding them is otherwise no session's business"
    );
    assert_eq!(
        reported["claude-md"], "absent",
        "and no global CLAUDE.md is in here to say how to reach the human — this \
         fixture has no instructions text configured, and the one a root holds \
         where there is one is the human's own words rather than anywhere \
         Verkstead says how to ask"
    );
    assert_eq!(
        reported["the-accounts-own"], "absent",
        "and the account's own skills are not in the root a session is given — \
         which the fixture put a skill in to be able to say"
    );

    assert!(
        fixture
            .elsewhere
            .path()
            .join("account/.claude/skills/the-accounts-own/SKILL.md")
            .is_file(),
        "while nothing of the account's own was written over to do it",
    );
}

/// The one text on the settings page reaches every session, whatever harness
/// runs it: it is written into the root as the file that harness reads as its
/// global instructions, verbatim, with no heading over it and nothing saying
/// where it came from. And where nobody has typed one, no such file is in any
/// root at all.
///
/// The Repo's own `CLAUDE.md` in the Worktree is the Repo's, untouched and read
/// as it always was. This one stands above it, the way the human's own global
/// file used to.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_settings_text_is_the_global_instructions_file_in_every_root() {
    let fixture = grilling().await;

    // The Repo's own instructions, which are none of this setting's business.
    let repos_own = fixture.worktree().join("CLAUDE.md");
    std::fs::write(&repos_own, THE_REPOS_OWN).unwrap();

    let codex = fixture.codex_profile().await;
    let grok = fixture.grok_profile().await;
    let opencode = fixture.opencode_profile().await;

    let roots = [
        (&fixture.profile, ".claude/CLAUDE.md"),
        (&codex, ".codex/AGENTS.md"),
        (&grok, ".grok/AGENTS.md"),
        (&opencode, ".config/opencode/AGENTS.md"),
    ];

    // Nobody has been to the settings page, so no root holds a file for it and
    // each is exactly what it was before there was such a setting.
    for (profile, file) in roots {
        let reported = probe(
            &fixture.sandbox_under(profile),
            &format!(r#"file "$HOME/{file}" instructions"#),
        );

        assert_eq!(
            reported["instructions"], "absent",
            "nothing is written into a root for a setting nobody typed, and {file} is there"
        );
        assert!(!fixture.session_home().join(file).exists());
    }

    fixture.configure(THE_INSTRUCTIONS_CONFIGURED);

    for (profile, file) in roots {
        // And the session rewrites it, which is a root's file to rewrite: it is
        // Verkstead's own, nothing of it is the account's, and nothing of it
        // goes anywhere as the session ends.
        let (reported, closing) = probe_closing(
            &fixture.sandbox_under(profile),
            &format!(
                r#"
                file "$HOME/{file}" instructions
                say text "$(tr '\n' '~' < "$HOME/{file}")"
                say repos "$(cat {repo})"
                printf 'the session wrote this\n' > "$HOME/{file}"
                "#,
                repo = quoted(&repos_own),
            ),
        );
        closing.close();

        assert_eq!(
            reported["instructions"], "write",
            "a session under every harness finds {file} in its own root"
        );
        assert_eq!(
            reported["text"],
            THE_INSTRUCTIONS.replace('\n', "~"),
            "the text verbatim — the blank line between the paragraphs and the \
             indent of the list as they were typed — with no heading over it and \
             nothing saying where it came from"
        );
        assert_eq!(
            reported["repos"],
            THE_REPOS_OWN.trim_end(),
            "and the Repo's own instructions beside it, read as they always were"
        );

        assert_eq!(
            std::fs::read_to_string(fixture.session_home().join(file)).unwrap(),
            "the session wrote this\n",
            "and what the session wrote stayed in the root, which the next session \
             builds again"
        );
    }

    assert_eq!(
        std::fs::read_to_string(&repos_own).unwrap(),
        THE_REPOS_OWN,
        "and nothing of the Worktree's own file was written"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.elsewhere.path().join("account/.claude/CLAUDE.md"))
            .unwrap(),
        "# the human's own\n",
        "nor of the account's, which no session was given and none wrote back"
    );
}

/// A Claude session's `.claude` is a root of Verkstead's own, holding the
/// account's login and this Repo's and this Worktree's `projects/` entries and
/// nothing else of the account's — and the account itself, reached by its real
/// path, is refused like anything else on the machine.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_claude_session_is_given_a_root_of_the_allowlist_and_nothing_else() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();
    let account = fixture.elsewhere.path().join("account/.claude");

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            say root "$(ls -A "$HOME/.claude" | sort | tr '\n' ' ')"
            say projects "$(ls -A "$HOME/.claude/projects" | sort | tr '\n' ' ')"
            dir "$HOME/.claude/plugins" plugins
            file "$HOME/.claude/CLAUDE.md" claude-md
            dir "$HOME/.claude/projects/-Users-you-src-something-else" another-repository
            dir "$HOME/.claude/skills" skills
            file "$HOME/.claude/.credentials.json" credentials
            file {settings} the-accounts-settings
            dir {plugins} the-accounts-plugins
            "#,
            settings = quoted(&account.join("settings.json")),
            plugins = quoted(&account.join("plugins")),
        ),
    );

    assert_eq!(
        reported["root"],
        ".credentials.json projects settings.json "
    );

    let mut entries = [entry_named(&fixture.repo), entry_named(fixture.worktree())];
    entries.sort();

    assert_eq!(
        reported["projects"],
        format!("{} {} ", entries[0], entries[1]),
        "and under it, this Repo's entry and this Worktree's"
    );

    for absent in ["plugins", "claude-md", "another-repository", "skills"] {
        assert_eq!(
            reported[absent], "absent",
            "the account's {absent} is not in the root"
        );
    }

    assert_eq!(reported["credentials"], "write", "while the login is");
    assert_eq!(
        reported["the-accounts-settings"], "refused",
        "and the account's own directory is somebody else's on this machine"
    );
    assert_eq!(reported["the-accounts-plugins"], "refused");
}

/// A Claude session's root holds a `settings.json` of Verkstead's own, and an
/// account with none of its own still gets one — holding the key that stops a
/// session parking for ever at the bypass-permissions consent, with nobody at
/// its terminal to answer it.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_fresh_account_is_given_settings_that_skip_the_bypass_consent() {
    let fixture = grilling().await;
    let settings = fixture
        .elsewhere
        .path()
        .join("account/.claude/settings.json");
    std::fs::remove_file(&settings).unwrap();

    let (reported, closing) = probe_closing(
        &fixture.sandbox(),
        r#"
        file "$HOME/.claude/settings.json" settings
        say written "$(tr -d ' \n' < "$HOME/.claude/settings.json")"
        "#,
    );
    closing.close();

    assert_eq!(reported["settings"], "write");
    assert_eq!(
        reported["written"], r#"{"skipDangerousModePermissionPrompt":true}"#,
        "the bypass key, and nothing else where the account had nothing to carry"
    );
    assert!(
        !settings.exists(),
        "and the account is not given a settings file for it"
    );
}

/// Of the account's own settings, what an API-key login needs comes over and
/// nothing else does: the human's hooks are how *they* work. And what was
/// written into the root is Verkstead's, so the account's file is as it was
/// once the session has ended — even where the session changed its own.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn an_accounts_key_helper_and_environment_come_over_and_its_hooks_do_not() {
    let fixture = grilling().await;
    let settings = fixture
        .elsewhere
        .path()
        .join("account/.claude/settings.json");
    let own = concat!(
        "{\n",
        "  \"apiKeyHelper\": \"/usr/local/bin/print-key\",\n",
        "  \"env\": {\"ANTHROPIC_BASE_URL\": \"https://proxy.example\"},\n",
        "  \"hooks\": {\"Stop\": []}\n",
        "}\n",
    );
    std::fs::write(&settings, own).unwrap();

    let (reported, closing) = probe_closing(
        &fixture.sandbox(),
        r#"
        say written "$(tr -d ' \n' < "$HOME/.claude/settings.json")"
        printf '{"hooks": {"Stop": ["changed inside"]}}\n' > "$HOME/.claude/settings.json"
        "#,
    );
    closing.close();

    assert_eq!(
        reported["written"],
        concat!(
            r#"{"apiKeyHelper":"/usr/local/bin/print-key","#,
            r#""env":{"ANTHROPIC_BASE_URL":"https://proxy.example"},"#,
            r#""skipDangerousModePermissionPrompt":true}"#,
        ),
        "the key helper and the environment beside the bypass key, and no hooks"
    );
    assert_eq!(
        std::fs::read_to_string(&settings).unwrap(),
        own,
        "and the account's own settings are byte for byte what they were"
    );
}

/// What a session writes under the Repo's entry and the Worktree's lands in the
/// account, and an entry the account did not have yet is made there first.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn memory_and_a_transcript_written_inside_land_in_the_account() {
    let fixture = grilling().await;

    let projects = fixture.elsewhere.path().join("account/.claude/projects");
    let (repo, worktree) = (
        projects.join(entry_named(&fixture.repo)),
        projects.join(entry_named(fixture.worktree())),
    );

    assert!(!repo.exists() && !worktree.exists());

    let sandbox = fixture.sandbox();

    probe(
        &sandbox,
        &format!(
            r#"
            mkdir -p "$HOME/.claude/projects/{repo}/memory"
            printf 'remembered\n' > "$HOME/.claude/projects/{repo}/memory/MEMORY.md"
            printf '{{"turn": 1}}\n' > "$HOME/.claude/projects/{worktree}/the-session.jsonl"
            "#,
            repo = entry_named(&fixture.repo),
            worktree = entry_named(fixture.worktree()),
        ),
    );

    assert_eq!(
        std::fs::read_to_string(repo.join("memory/MEMORY.md")).unwrap(),
        "remembered\n",
        "the Repo's memory is the account's"
    );
    assert_eq!(
        std::fs::read_to_string(worktree.join("the-session.jsonl")).unwrap(),
        "{\"turn\": 1}\n",
        "and so is the transcript, one level under `projects/` where it is looked for"
    );
}

/// With the Profile's memory switched off, a Claude session's root holds a
/// `projects/` of its own and nothing in it: none of the account's entries is
/// linked in, none is made in the account, and the account's own `projects/`
/// reached by its real path is refused like the rest of the account.
///
/// What the session writes there is the root's, on the host, under the
/// Conversation's own directory — which is where its transcript is looked for.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_root_without_memory_has_an_empty_projects_of_its_own() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.profile.clone()
    };

    let account = fixture.elsewhere.path().join("account/.claude/projects");
    let (repo, worktree) = (
        account.join(entry_named(&fixture.repo)),
        account.join(entry_named(fixture.worktree())),
    );

    let sandbox = fixture.sandbox_under(&forgetting);

    assert!(
        !repo.exists() && !worktree.exists(),
        "nothing is made in the account's `projects/` for a root that joins none of it"
    );

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            say root "$(ls -A "$HOME/.claude" | sort | tr '\n' ' ')"
            say projects "$(ls -A "$HOME/.claude/projects" | tr '\n' ' ')"
            dir "$HOME/.claude/projects/-Users-you-src-something-else" another-repository
            file "$HOME/.claude/.credentials.json" credentials
            dir {account} the-accounts-projects
            mkdir -p "$HOME/.claude/projects/{worktree}"
            printf '{{"turn": 1}}\n' > "$HOME/.claude/projects/{worktree}/the-session.jsonl"
            "#,
            account = quoted(&account),
            worktree = entry_named(fixture.worktree()),
        ),
    );

    assert_eq!(
        reported["root"], ".credentials.json projects settings.json ",
        "the same root as with memory on"
    );
    assert_eq!(reported["projects"], "", "but its `projects/` starts empty");
    assert_eq!(
        reported["another-repository"], "absent",
        "and none of the account's transcripts are in it"
    );
    assert_eq!(
        reported["the-accounts-projects"], "refused",
        "nor reachable where the account keeps them"
    );
    assert_eq!(
        reported["credentials"], "write",
        "while the login is linked either way"
    );

    let home = fixture
        .state
        .path()
        .join("homes")
        .join(fixture.conversation.id.to_string());

    assert_eq!(
        std::fs::read_to_string(
            home.join(".claude/projects")
                .join(entry_named(fixture.worktree()))
                .join("the-session.jsonl")
        )
        .unwrap(),
        "{\"turn\": 1}\n",
        "the transcript is in the root on the host, one level under `projects/` \
         where it is looked for"
    );
    assert!(!worktree.exists(), "and not in the account");
}

/// A launch into a Conversation something is already running in is given the
/// HOME as it stands rather than emptying it — on this platform HOME is a real
/// directory of the Conversation's, holding the root of every launch there, and
/// emptying it as a terminal opens would delete what a running session is
/// writing. With the Profile's memory switched off that is the only copy of
/// its transcript and its memory there is.
///
/// The root of the harness that is starting is its own, and built: a terminal
/// under a Codex account beside a Claude session is a launch into a root
/// nothing is running in.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the HOME this is about is a real directory on a Mac and a \
              directory inside the namespace on Linux"
)]
async fn a_home_something_is_running_in_is_kept_rather_than_emptied() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.profile.clone()
    };
    let codex = fixture.codex_profile().await;

    let homes = fixture.homes();
    let home = fixture.session_home();

    let session = made(&fixture.sandbox_in(&homes, &forgetting));
    let transcript = home
        .join(".claude/projects")
        .join(entry_named(fixture.worktree()))
        .join("the-session.jsonl");

    std::fs::create_dir_all(transcript.parent().expect("a file in a directory")).unwrap();
    std::fs::write(&transcript, "{\"turn\": 1}\n").unwrap();

    let terminal = made(&fixture.sandbox_in(&homes, &codex));

    assert_eq!(
        std::fs::read_to_string(&transcript).unwrap(),
        "{\"turn\": 1}\n",
        "a terminal opened beside the session leaves what that session is writing"
    );
    assert!(
        home.join(".codex/config.toml").is_file(),
        "while the root it is starting in is its own, and built"
    );

    drop(session);
    drop(terminal);

    made(&fixture.sandbox_in(&homes, &forgetting));

    assert!(
        !transcript.exists(),
        "and once nothing is running in it, the next launch is given a HOME made fresh"
    );
}

/// Render `sandbox` and keep what its ending is left to see to, without running
/// anything inside it: what the test above is about is what the description
/// makes on the disk before a session starts — see `probe_closing`, which is
/// how everything else here asks.
fn made(sandbox: &Sandbox) -> Closing {
    sandbox
        .command(&[SH, "-c", "true"])
        .expect("a rendering on a platform with no identity to make")
        .1
}

/// A Codex session's `.codex` is a root of Verkstead's own too: the account's
/// login, its `sessions/` and `memories/`, and a `config.toml` Verkstead wrote
/// carrying the account's provider and none of its MCP servers. The human's
/// rules, skills and instructions are not in it, and the account itself,
/// reached by its real path, is refused like anything else on the machine.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_codex_session_is_given_a_root_of_the_allowlist_and_nothing_else() {
    let fixture = grilling().await;
    let profile = fixture.codex_profile().await;
    let account = fixture.codex_dir();

    let reported = probe(
        &fixture.sandbox_under(&profile),
        &format!(
            r#"
            say root "$(ls -A "$HOME/.codex" | sort | tr '\n' ' ')"
            say config "$(cat "$HOME/.codex/config.toml" | tr '\n' ' ')"
            file "$HOME/.codex/auth.json" login
            file "$HOME/.codex/sessions/2026/09/01/rollout-the-humans.jsonl" rollout
            file "$HOME/.codex/memories/MEMORY.md" memory
            dir "$HOME/.codex/rules" rules
            dir "$HOME/.codex/skills" skills
            file "$HOME/.codex/AGENTS.md" agents-md
            file {agents_md} the-accounts-agents-md
            printf '{{}}\n' > "$HOME/.codex/sessions/rollout-the-session.jsonl"
            "#,
            agents_md = quoted(&account.join("AGENTS.md")),
        ),
    );

    assert_eq!(reported["root"], "auth.json config.toml memories sessions ");

    for write in ["login", "rollout", "memory"] {
        assert_eq!(reported[write], "write", "the account's {write} is there");
    }

    for absent in ["rules", "skills", "agents-md"] {
        assert_eq!(
            reported[absent], "absent",
            "the account's {absent} is not in the root"
        );
    }

    assert_eq!(
        reported["the-accounts-agents-md"], "refused",
        "and the account's own directory is somebody else's on this machine"
    );
    assert!(
        reported["config"].contains("model_provider = \"proxy\"")
            && reported["config"].contains("[model_providers.proxy]")
            && !reported["config"].contains("mcp_servers"),
        "the written configuration carries the provider and nothing else: {}",
        reported["config"]
    );
    assert!(
        account.join("sessions/rollout-the-session.jsonl").is_file(),
        "and a rollout a session writes is on the account"
    );
}

/// With the Profile's memory switched off, a Codex session's `sessions/` and
/// `memories/` are the root's own and start empty, and the rollout it writes is
/// in the root on the host rather than in the account.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_codex_root_without_memory_has_a_store_of_its_own() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.codex_profile().await
    };
    let account = fixture.codex_dir();

    let reported = probe(
        &fixture.sandbox_under(&forgetting),
        &format!(
            r#"
            say root "$(ls -A "$HOME/.codex" | sort | tr '\n' ' ')"
            say sessions "$(ls -A "$HOME/.codex/sessions" | tr '\n' ' ')"
            say memories "$(ls -A "$HOME/.codex/memories" | tr '\n' ' ')"
            file "$HOME/.codex/auth.json" login
            dir {sessions} the-accounts-sessions
            printf '{{}}\n' > "$HOME/.codex/sessions/rollout-the-session.jsonl"
            "#,
            sessions = quoted(&account.join("sessions")),
        ),
    );

    assert_eq!(reported["root"], "auth.json config.toml memories sessions ");
    assert_eq!(reported["sessions"], "", "its `sessions/` starts empty");
    assert_eq!(reported["memories"], "", "and so do its `memories/`");
    assert_eq!(reported["the-accounts-sessions"], "refused");
    assert_eq!(reported["login"], "write", "while the login is linked");

    let home = fixture
        .state
        .path()
        .join("homes")
        .join(fixture.conversation.id.to_string());

    assert!(
        home.join(".codex/sessions/rollout-the-session.jsonl")
            .is_file(),
        "the rollout is in the root on the host, where it is looked for"
    );
    assert!(!account.join("sessions/rollout-the-session.jsonl").exists());
}

/// A Codex login is written in place, through the link, so it is the
/// account's as it is written and there is nothing to copy back; and a login
/// made in an account with none is the account's once the session has ended.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_codex_login_written_inside_is_the_accounts() {
    let fixture = grilling().await;
    let profile = fixture.codex_profile().await;
    let credentials = fixture.codex_dir().join("auth.json");

    let (_, afterwards) = probe_closing(
        &fixture.sandbox_under(&profile),
        r#"printf '{"in": "place"}\n' > "$HOME/.codex/auth.json""#,
    );

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"in\": \"place\"}\n"
    );

    std::fs::write(&credentials, "{\"the human\": \"logged in again\"}\n").unwrap();
    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"the human\": \"logged in again\"}\n",
        "nothing is copied over a file the session never stopped sharing"
    );

    std::fs::remove_file(&credentials).unwrap();

    let (_, afterwards) = probe_closing(
        &fixture.sandbox_under(&profile),
        r#"printf '{"logged": "in"}\n' > "$HOME/.codex/auth.json""#,
    );
    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"logged\": \"in\"}\n",
        "and a login made where there was none is the account's afterwards"
    );
}

/// A Grok Build session's `.grok` is a root of Verkstead's own too: the
/// account's login, its `sessions/` and `memory/`, and a `config.toml`
/// Verkstead wrote carrying what reaches the model and none of its MCP servers.
/// The human's skills and interface settings are not in it, and the account
/// itself, reached by its real path, is refused like anything else.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_grok_session_is_given_a_root_of_the_allowlist_and_nothing_else() {
    let fixture = grilling().await;
    let profile = fixture.grok_profile().await;
    let account = fixture.grok_dir();

    let reported = probe(
        &fixture.sandbox_under(&profile),
        &format!(
            r#"
            say root "$(ls -A "$HOME/.grok" | sort | tr '\n' ' ')"
            say config "$(cat "$HOME/.grok/config.toml" | tr '\n' ' ')"
            file "$HOME/.grok/auth.json" login
            file "$HOME/.grok/sessions/%2Fsrc/019-the-humans/updates.jsonl" log
            file "$HOME/.grok/memory/MEMORY.md" memory
            dir "$HOME/.grok/skills" skills
            file "$HOME/.grok/pager.toml" pager
            file {pager} the-accounts-pager
            mkdir -p "$HOME/.grok/sessions/%2Fwork/019-the-session"
            printf '{{}}\n' > "$HOME/.grok/sessions/%2Fwork/019-the-session/updates.jsonl"
            "#,
            pager = quoted(&account.join("pager.toml")),
        ),
    );

    assert_eq!(reported["root"], "auth.json config.toml memory sessions ");

    for write in ["login", "log", "memory"] {
        assert_eq!(reported[write], "write", "the account's {write} is there");
    }

    for absent in ["skills", "pager"] {
        assert_eq!(
            reported[absent], "absent",
            "the account's {absent} is not in the root"
        );
    }

    assert_eq!(
        reported["the-accounts-pager"], "refused",
        "and the account's own directory is somebody else's on this machine"
    );
    assert!(
        reported["config"].contains("[model.the-proxy]")
            && !reported["config"].contains("mcp_servers"),
        "the written configuration carries the model and nothing else: {}",
        reported["config"]
    );
    assert!(
        account
            .join("sessions/%2Fwork/019-the-session/updates.jsonl")
            .is_file(),
        "and a log a session writes is on the account"
    );
}

/// With the Profile's memory switched off, a Grok Build session's `sessions/`
/// and `memory/` are the root's own and start empty, and the log it writes is
/// in the root on the host rather than in the account.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_grok_root_without_memory_has_a_store_of_its_own() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.grok_profile().await
    };
    let account = fixture.grok_dir();

    let reported = probe(
        &fixture.sandbox_under(&forgetting),
        &format!(
            r#"
            say root "$(ls -A "$HOME/.grok" | sort | tr '\n' ' ')"
            say sessions "$(ls -A "$HOME/.grok/sessions" | tr '\n' ' ')"
            say memory "$(ls -A "$HOME/.grok/memory" | tr '\n' ' ')"
            file "$HOME/.grok/auth.json" login
            dir {sessions} the-accounts-sessions
            mkdir -p "$HOME/.grok/sessions/%2Fwork/019-the-session"
            printf '{{}}\n' > "$HOME/.grok/sessions/%2Fwork/019-the-session/updates.jsonl"
            "#,
            sessions = quoted(&account.join("sessions")),
        ),
    );

    assert_eq!(reported["root"], "auth.json config.toml memory sessions ");
    assert_eq!(reported["sessions"], "", "its `sessions/` starts empty");
    assert_eq!(reported["memory"], "", "and so does its `memory/`");
    assert_eq!(reported["the-accounts-sessions"], "refused");
    assert_eq!(reported["login"], "write", "while the login is linked");

    let home = fixture
        .state
        .path()
        .join("homes")
        .join(fixture.conversation.id.to_string());

    assert!(
        home.join(".grok/sessions/%2Fwork/019-the-session/updates.jsonl")
            .is_file(),
        "the log is in the root on the host, where it is looked for"
    );
    assert!(!account.join("sessions/%2Fwork").exists());
}

/// A login grok saves inside, by writing a temporary file and renaming it over
/// the link, replaces the link — so it is the account's once the session has
/// ended, and not before. A `MEMORY.md` saved the same way is inside a joined
/// directory, so it is the account's as it is saved.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_grok_login_saved_inside_by_rename_is_the_accounts_once_the_session_ends() {
    let fixture = grilling().await;
    let profile = fixture.grok_profile().await;
    let account = fixture.grok_dir();

    let (_, afterwards) = probe_closing(
        &fixture.sandbox_under(&profile),
        r#"
            printf '{"refreshed": "inside"}\n' > "$HOME/.grok/auth.json.saving"
            mv "$HOME/.grok/auth.json.saving" "$HOME/.grok/auth.json"
            printf 'remembered inside\n' > "$HOME/.grok/memory/MEMORY.md.saving"
            mv "$HOME/.grok/memory/MEMORY.md.saving" "$HOME/.grok/memory/MEMORY.md"
        "#,
    );

    assert_eq!(
        std::fs::read_to_string(account.join("memory/MEMORY.md")).unwrap(),
        "remembered inside\n",
        "the memory is the account's as it is saved"
    );
    assert_ne!(
        std::fs::read_to_string(account.join("auth.json")).unwrap(),
        "{\"refreshed\": \"inside\"}\n",
        "while the login is not, until the session ends"
    );

    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(account.join("auth.json")).unwrap(),
        "{\"refreshed\": \"inside\"}\n",
        "and then it is"
    );
}

/// An OpenCode session's config directory is Verkstead's own, holding only an
/// `opencode.json` carrying the account's provider, read out of its
/// `opencode.jsonc`, and the model this session runs — the one place a 2.x
/// session is told one, opencode 2 taking no model on its line. With memory on
/// its data directory is the account's, linked whole, so the store a session
/// writes is on the account. The account's own config directory, reached by its
/// real path, is refused like anything else.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn an_opencode_session_is_given_a_root_of_the_allowlist_and_nothing_else() {
    let fixture = grilling().await;
    let profile = fixture.opencode_profile().await;
    let account = fixture.opencode_home();

    let reported = probe(
        &fixture.sandbox_under(&profile),
        &format!(
            r#"
            say config "$(ls -A "$HOME/.config/opencode" | sort | tr '\n' ' ')"
            say written "$(cat "$HOME/.config/opencode/opencode.json" | tr -d ' \n')"
            file "$HOME/.local/share/opencode/auth.json" login
            file "$HOME/.local/share/opencode/opencode.db" db
            dir {skills} the-accounts-skills
            printf 'written inside\n' > "$HOME/.local/share/opencode/opencode.db"
            "#,
            skills = quoted(&account.join(".config/opencode/skills")),
        ),
    );

    assert_eq!(reported["config"], "opencode.json ");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&reported["written"]).unwrap(),
        serde_json::json!({
            "provider": { "proxy": { "options": { "baseURL": "https://proxy.example/v1" } } },
            "model": "opencode/big-pickle",
        }),
        "the written configuration carries the account's provider and the model \
         this session runs, and nothing else"
    );
    assert_eq!(
        reported["login"], "absent",
        "there is no login file on this line: the credentials are rows in the store"
    );
    assert_eq!(reported["db"], "write");
    assert_eq!(
        reported["the-accounts-skills"], "refused",
        "and the account's own config directory is somebody else's on this machine"
    );
    assert_eq!(
        std::fs::read_to_string(account.join(".local/share/opencode/opencode.db")).unwrap(),
        "written inside\n",
        "a store a session writes is on the account"
    );
}

/// With the Profile's memory switched off, an OpenCode session's data directory
/// is the root's own and starts empty, nothing of the account being a file a
/// session is given. Its store is written in the root on the host, and the
/// account's is untouched and refused.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn an_opencode_root_without_memory_has_a_data_directory_of_its_own() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.opencode_profile().await
    };
    let account = fixture.opencode_home().join(".local/share/opencode");

    let reported = probe(
        &fixture.sandbox_under(&forgetting),
        &format!(
            r#"
            say data "$(ls -A "$HOME/.local/share/opencode" | sort | tr '\n' ' ')"
            file "$HOME/.local/share/opencode/auth.json" login
            file {db} the-accounts-db
            printf 'the session'"'"'s own\n' > "$HOME/.local/share/opencode/opencode.db"
            "#,
            db = quoted(&account.join("opencode.db")),
        ),
    );

    assert_eq!(
        reported["data"], "",
        "a data directory of the root's own, empty: the login is lent into the \
         store rather than linked in beside it"
    );
    assert_eq!(reported["login"], "absent");
    assert_eq!(reported["the-accounts-db"], "refused");

    let home = fixture
        .state
        .path()
        .join("homes")
        .join(fixture.conversation.id.to_string());

    assert_eq!(
        std::fs::read_to_string(home.join(".local/share/opencode/opencode.db")).unwrap(),
        "the session's own\n",
        "the store is in the root on the host, where it is looked for"
    );
    assert_eq!(
        std::fs::read_to_string(account.join("opencode.db")).unwrap(),
        "the human's sessions\n",
        "and the account's is untouched"
    );
}

/// With memory off, the login is lent into the session's own store as the root
/// is built and given back as the session ends — the `auth export` /
/// `auth import` pair, which is a harness command and so reads the same on
/// every platform.
///
/// Here all the same, because the Mac is the platform whose links follow their
/// own target: what this says is that a login crossing by a command rather than
/// by a file has nothing to do with any of that, and that a rename nobody makes
/// any more cannot be what carries it.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn an_opencode_login_is_lent_into_the_session_store_and_comes_back_as_it_ends() {
    let fixture = grilling().await;
    let forgetting = store::Profile {
        memory: false,
        ..fixture.opencode_profile().await
    };

    let held = fixture
        .opencode_home()
        .join(".local/share/opencode")
        .join(OPENCODE_STAND_IN_CREDENTIALS);
    let stand_in = opencode_stand_in(fixture.elsewhere.path());

    let (reported, afterwards) = probe_closing(
        &fixture.sandbox_under(&forgetting).lending_through(stand_in),
        &format!(
            r#"
            say lent "$(cat "$HOME/.local/share/opencode/{kept}")"
            printf '%s\n' '{made}' > "$HOME/.local/share/opencode/{kept}"
            "#,
            kept = OPENCODE_STAND_IN_CREDENTIALS,
            made = OPENCODE_LOGGED_IN,
        ),
    );

    assert_eq!(
        reported["lent"], OPENCODE_CREDENTIALS,
        "the account's credentials are in the session's own store before it runs"
    );
    assert_eq!(
        std::fs::read_to_string(&held).unwrap(),
        OPENCODE_CREDENTIALS,
        "and the account holds what it held while the session runs"
    );

    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(&held).unwrap().trim_end(),
        OPENCODE_LOGGED_IN,
        "and the login the session made is the account's once it has ended"
    );
}

/// A login Claude saves inside, by writing a temporary file and renaming it
/// over the link, replaces the link rather than writing through it — so it is
/// the account's once the session has ended, and not before.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_login_saved_by_rename_inside_is_the_accounts_once_the_session_ends() {
    let fixture = grilling().await;
    let credentials = fixture
        .elsewhere
        .path()
        .join("account/.claude/.credentials.json");
    let sandbox = fixture.sandbox();

    let (_, afterwards) = probe_closing(
        &sandbox,
        r#"
        printf '{"refreshed": true}\n' > "$HOME/.claude/.credentials.json.tmp"
        mv -f "$HOME/.claude/.credentials.json.tmp" "$HOME/.claude/.credentials.json"
        "#,
    );

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"the\": \"login\"}\n",
        "the rename took the link away, so the account has not seen it yet"
    );

    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"refreshed\": true}\n",
        "and it has once the session has ended"
    );
}

/// And a file still one with the account's is left as it is: a login written
/// through the link is already the account's.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_login_written_through_the_link_is_left_alone_as_the_session_ends() {
    let fixture = grilling().await;
    let credentials = fixture
        .elsewhere
        .path()
        .join("account/.claude/.credentials.json");
    let sandbox = fixture.sandbox();

    let (_, afterwards) = probe_closing(
        &sandbox,
        r#"printf '{"in": "place"}\n' > "$HOME/.claude/.credentials.json""#,
    );

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"in\": \"place\"}\n"
    );

    std::fs::write(&credentials, "{\"the human\": \"logged in again\"}\n").unwrap();

    afterwards.close();

    assert_eq!(
        std::fs::read_to_string(&credentials).unwrap(),
        "{\"the human\": \"logged in again\"}\n",
        "nothing is copied over a file the session never stopped sharing"
    );
}

/// The `.claude.json` a Claude session reads is a copy of the account's, with
/// the Repo and the Worktree trusted in it and none of the human's own MCP
/// servers.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_claude_sessions_config_trusts_the_repo_and_the_worktree_and_holds_no_mcp_servers() {
    let fixture = grilling().await;
    let account = fixture.elsewhere.path().join("account/.claude.json");
    std::fs::write(
        &account,
        concat!(
            r#"{"numStartups": 7, "mcpServers": {"the-humans": {}}, "projects": "#,
            r#"{"/Users/you/src/something-else": {"mcpServers": {"its-own": {}}, "allowedTools": []}}}"#,
            "\n",
        ),
    )
    .unwrap();

    let reported = probe(
        &fixture.sandbox(),
        r#"say config "$(tr -d '\n' < "$HOME/.claude.json")""#,
    );
    let config: serde_json::Value = serde_json::from_str(&reported["config"]).unwrap();

    for trusted in [real(&fixture.repo), real(fixture.worktree())] {
        assert_eq!(
            config["projects"][trusted.to_string_lossy().as_ref()]["hasTrustDialogAccepted"],
            true,
            "{} reads as trusted inside: {config}",
            trusted.display()
        );
    }

    assert_eq!(
        config["numStartups"], 7,
        "the rest of the account's is there"
    );
    assert_eq!(config["mcpServers"], serde_json::Value::Null);
    assert_eq!(
        config["projects"]["/Users/you/src/something-else"],
        serde_json::json!({"allowedTools": []})
    );
}

/// What a Claude session changes in its `.claude.json`, saved by rename as
/// Claude saves it, reaches the account as the session ends — merged into the
/// account's file as it is by then, so a key the account changed meanwhile is
/// kept and the human's MCP servers survive.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn what_a_session_changed_in_its_config_is_merged_into_the_accounts_as_it_ends() {
    let fixture = grilling().await;
    let account = fixture.elsewhere.path().join("account/.claude.json");
    let own = r#"{"numStartups": 1, "theme": "dark", "mcpServers": {"the-humans": {}}}"#;
    std::fs::write(&account, own).unwrap();

    let (_, afterwards) = probe_closing(
        &fixture.sandbox(),
        r#"
        printf '{"numStartups": 2, "theme": "dark"}\n' > "$HOME/.claude.json.tmp"
        mv -f "$HOME/.claude.json.tmp" "$HOME/.claude.json"
        "#,
    );

    assert_eq!(
        std::fs::read_to_string(&account).unwrap(),
        own,
        "what the session wrote is its copy, not the account's file"
    );

    std::fs::write(
        &account,
        r#"{"numStartups": 1, "theme": "light", "mcpServers": {"the-humans": {}}}"#,
    )
    .unwrap();

    afterwards.close();

    let merged: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&account).unwrap()).unwrap();

    assert_eq!(
        merged,
        serde_json::json!({
            "numStartups": 2,
            "theme": "light",
            "mcpServers": {"the-humans": {}},
        })
    );
}

/// A session that changed nothing in its `.claude.json` leaves the account's
/// byte for byte as it was.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_session_that_changed_nothing_leaves_the_accounts_config_as_it_was() {
    let fixture = grilling().await;
    let account = fixture.elsewhere.path().join("account/.claude.json");
    let own = "{\"numStartups\":1,   \"mcpServers\": {\"the-humans\": {}}}\n";
    std::fs::write(&account, own).unwrap();

    let (reported, afterwards) =
        probe_closing(&fixture.sandbox(), r#"file "$HOME/.claude.json" config"#);

    assert_eq!(reported["config"], "write");

    afterwards.close();

    assert_eq!(std::fs::read_to_string(&account).unwrap(), own);
}

/// The name Claude Code gives a path's `projects/` entry, for the paths these
/// tests use — none long enough to be cut and hashed.
fn entry_named(path: &Path) -> String {
    real(path)
        .to_string_lossy()
        .chars()
        .map(|kept| {
            if kept.is_ascii_alphanumeric() {
                kept
            } else {
                '-'
            }
        })
        .collect()
}

/// The shipped pack's skill names as they sit on the host, in the shape the
/// probe reports them from inside — so the assertion above is "the installed
/// set, whatever it is this release" rather than a list to be edited every time
/// a skill lands.
fn installed_on_the_host(skills: &Skills) -> String {
    let mut names: Vec<String> = std::fs::read_dir(skills.path().join("verkstead"))
        .expect("the skills are installed")
        .map(|entry| entry.expect("a readable entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();

    names.sort();

    names.iter().map(|name| format!("{name} ")).collect()
}

/// `verkstead` inside is the executable serving the session, and it is what a
/// bare `verkstead` finds.
///
/// The two halves of an ask are the CLI a session runs and the server it puts a
/// Set to, and they have to be one build. So the server hands over its own
/// image — linked into a directory holding nothing else, ahead of every path
/// the machine could have installed a `verkstead` on.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_verkstead_a_session_asks_with_is_the_one_serving_it() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        found=$(command -v verkstead)
        say found "$found"
        say version "$(verkstead)"
        say beside "$(ls "$(dirname "$found")")"
        say first "${PATH%%:*}"
        file "$found" binary
        "#,
    );

    assert_eq!(
        reported["version"], "verkstead 0.0.0-the-servers-own",
        "running it runs the server's own build, not whatever the machine has"
    );
    assert_eq!(
        reported["beside"], "verkstead",
        "the directory holds the one executable the server put there and nothing else"
    );
    assert_eq!(
        Path::new(&reported["first"]),
        fixture.state.path().join("bin"),
        "which is looked in before every path an install could have landed on"
    );
    assert_eq!(
        reported["found"],
        format!("{}/verkstead", reported["first"]),
        "and a bare `verkstead` is what is in it"
    );
    assert_eq!(
        reported["binary"], "read",
        "and it is no more a session's to rewrite mid-run than the skills are"
    );
}

/// A session runs the machine's own tools, whichever of them this Mac has.
///
/// Homebrew's and the system's are what a Mac nobody has been to any trouble
/// over holds; nix's are what one running nix-darwin has and nothing else does.
/// Both are on the `PATH` and both are reachable, and the entries for whichever
/// of them is not installed resolve to nothing without costing a session
/// anything — which is what "neither is made to do without the other" comes to
/// from inside. What holds the two lists to each other is a unit test beside
/// the lists themselves.
///
/// **And the human's own `~/.local/bin` with them, ahead of Apple's `/usr/bin`
/// however this server was started.** That is ADR-0016's *Macs* from inside the
/// boundary: an app in the Dock has launchd's `PATH` and would otherwise find
/// Apple's older copy of a tool the machine has a current one of, and no
/// vendor-installed harness at all.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_session_runs_the_tools_this_mac_has_and_is_not_stopped_by_the_ones_it_has_not() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        say path "$PATH"
        say shell "$SHELL"
        say git "$(command -v git || echo none)"
        say sed "$(command -v sed || echo none)"
        "#,
    );

    for looked_in in [
        "/opt/homebrew/bin",
        "/usr/bin",
        "/run/current-system/sw/bin",
    ] {
        assert!(
            reported["path"].split(':').any(|entry| entry == looked_in),
            "{looked_in} is where one kind of Mac keeps its tools, and this \
             session would never look there: {}",
            reported["path"],
        );
    }

    // And where the human's own installs are, which is the third kind of Mac
    // and the one no `PATH` names from the Dock — see ADR-0016's *Macs*. Ahead
    // of Apple's own directory, so that a `claude` the vendor's installer left
    // is the one a session finds and Homebrew's `git` beats `/usr/bin`'s.
    let local = home_dir(Platform::HERE, &Environment::of_the_process())
        .expect("a Mac names a home")
        .join(".local/bin");

    let ahead: Vec<&str> = reported["path"]
        .split(':')
        .take_while(|entry| *entry != "/usr/bin")
        .collect();

    assert!(
        ahead.iter().any(|entry| Some(*entry) == local.to_str()),
        "{} is where a Mac's own installs land, and a session reaches it \
         before Apple's `/usr/bin`: {}",
        local.display(),
        reported["path"],
    );
    assert!(
        ahead.contains(&"/opt/homebrew/bin"),
        "as it does Homebrew's, which holds the current copy of half of what \
         `/usr/bin` has an older one of: {}",
        reported["path"],
    );

    assert_eq!(
        reported["shell"], "/bin/sh",
        "and the shell a tool shells out to is one this platform really has"
    );
    assert_ne!(
        reported["git"], "none",
        "a session that cannot find git cannot commit, whatever else is on the PATH"
    );
    assert_ne!(reported["sed"], "none");
}

/// What a session writes in its handoff directory is there when it has gone.
///
/// The directory is a link on this platform rather than a mount, and it is the
/// one thing inside a sandbox that outlives the session: a grilling writes the
/// handoff there and the Conversation reads it afterwards, so a link to the
/// wrong place would be a handoff nothing ever finds.
///
/// **Under HOME rather than at `/tmp/verkstead`**, which is the whole of what
/// this platform changes about it. There is one real `/tmp` on a Mac and every
/// Conversation would be sharing a link written in it — the second session to
/// start repointing it, and the first then writing its handoff into a directory
/// its own policy refuses. A HOME is already one directory per Conversation, so
/// the handoff goes under it and the skills are installed saying so. Written
/// here the way a session reads it: `$HOME`, expanded by the shell inside out of
/// the environment the sandbox handed it.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn what_a_session_writes_in_its_handoff_directory_is_there_when_it_has_gone() {
    let fixture = grilling().await;
    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        r#"
        printf '# What we settled\n' > "$HOME/verkstead/handoff.md"
        dir "$HOME/verkstead" handoff
        "#,
    );

    assert_eq!(reported["handoff"], "write");

    let written = fixture
        .handoffs
        .directory(fixture.conversation.id)
        .expect("the directory is made as the sandbox is built")
        .join("handoff.md");

    assert_eq!(
        std::fs::read_to_string(written).expect("the handoff is outside the sandbox"),
        "# What we settled\n",
        "which is the whole point of the directory being Verkstead's own",
    );
}

/// The other half of the Conversation's own directory outside the worktree: the
/// files the human attached, at the path the prompt names them at — which here
/// is where they really are, there being no mount to put them anywhere else.
///
/// **Read-only**, and read-only through a policy rather than through a mount:
/// what a Mac can say about the directory is that it may be read and not
/// written, which is what `read` is.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_attached_files_are_read_at_the_path_the_prompt_names_and_written_nowhere() {
    let fixture = grilling().await;
    let directory = fixture.attach("wireframe.png", b"PNG");

    let sandbox = fixture.sandbox();

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {directory} attachments
            file {file} attached
            "#,
            directory = quoted(&directory),
            file = quoted(&directory.join("wireframe.png")),
        ),
    );

    assert_eq!(
        reported["attachments"], "read",
        "a session reads what was attached and cannot add anything beside it"
    );
    assert_eq!(
        reported["attached"], "read",
        "nor write over the file the human handed over"
    );
}

/// And a Conversation nothing was attached to is given its own directory all
/// the same, so a file put on an Answer while it waits is one it can read —
/// and still no other Conversation's.
///
/// The sandbox is composed before the file exists, which is the whole of what
/// this asserts: the policy is written as a session is started, and a session
/// blocked on an ask was started hours before the human answered it.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_file_attached_after_a_session_started_is_read_at_that_path_too() {
    let fixture = grilling().await;

    // Really on disk, so that its being out of reach inside is the policy rather
    // than a directory nobody made: beside this Conversation's own is a root
    // holding somebody else's.
    let anothers = fixture.state.path().join("attachments/999");
    std::fs::create_dir_all(&anothers).unwrap();
    std::fs::write(anothers.join("theirs.md"), "not this Conversation's\n").unwrap();

    let sandbox = fixture.sandbox();

    // The human answering an hour into the ask this session is blocked on.
    let directory = fixture.attach("rates.csv", b"1,2,3");

    let reported = probe(
        &sandbox,
        &format!(
            r#"
            dir {mine} mine
            file {file} attached
            dir {anothers} anothers
            "#,
            mine = quoted(&directory),
            file = quoted(&directory.join("rates.csv")),
            anothers = quoted(&anothers),
        ),
    );

    assert_eq!(
        reported["mine"], "read",
        "the directory was given though it was empty when the session started"
    );
    assert_eq!(
        reported["attached"], "read",
        "and the file the Response names is there to be read"
    );
    assert_eq!(
        reported["anothers"], "refused",
        "and the attachments root is not what a session is given — one \
         Conversation's directory is, and this is not one"
    );
}

/// And the skills say that path rather than the mount, so a session told where
/// to write its handoff is told somewhere it can write.
///
/// The prompt and the skill text are two halves of one instruction — see the
/// server's `skills::said_at` — and this is the half that is a file on disk. Run
/// on whatever machine the suite is on: what it reads is what this build
/// installed, and where that is, is decided by the platform rather than probed.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the skills this reads are installed as a Mac's"
)]
async fn the_grilling_skill_names_the_handoff_where_a_session_would_find_it() {
    let fixture = grilling().await;

    let grilling_skill =
        std::fs::read_to_string(fixture.skills.path().join("verkstead/grilling/SKILL.md")).unwrap();

    assert!(
        grilling_skill.contains("$HOME/verkstead/handoff.md"),
        "the skill has to name a path a session on this platform can open",
    );
    assert!(
        !grilling_skill.contains("/tmp/verkstead"),
        "and not the one every Conversation would be sharing",
    );
}

/// What Sandbox Configuration asks for is inside and writable, composed the way
/// it is on Linux: one set, and every session gets every one of it.
///
/// And the one this boundary says differently: a directory nobody configured
/// really is on the machine and is simply not in the policy, so a session finds
/// it refused rather than absent.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_extra_binds_sandbox_configuration_asks_for_are_there_and_writable() {
    let fixture = grilling().await;

    // Two of them, read off the configuration as the orchestrator will read
    // them: every session gets every one.
    let cache = fixture.state.path().join("shared-cache");
    let cargo = fixture.state.path().join("shared-cargo-home");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::create_dir_all(&cargo).unwrap();

    let config =
        SandboxConfig::resolve(&[cache.display().to_string(), cargo.display().to_string()])
            .unwrap();

    let reported = probe(
        &fixture.sandbox_with(config.binds()),
        &format!(
            r#"
            dir {cache} cache
            dir {cargo} cargo
            dir {other} unconfigured
            "#,
            cache = quoted(&cache),
            cargo = quoted(&cargo),
            other = quoted(&fixture.sibling),
        ),
    );

    assert_eq!(
        reported["cache"], "write",
        "what the machine gives every session"
    );
    assert_eq!(reported["cargo"], "write", "and the one beside it");
    assert_eq!(
        reported["unconfigured"], "refused",
        "a directory nobody configured is no part of a sandbox — and on this \
         platform it is one a session can see and cannot open"
    );
}

/// The same configuration said in `config.yaml` instead: its entries are inside
/// and writable, they are added to what the installation configured rather than
/// standing in for it, and one naming a directory that is not there is skipped
/// with the session starting anyway.
///
/// Which is the whole of what a standalone install needs — a bare binary whose
/// sandbox is set up from the settings page, with no flag and no environment
/// variable in front of it.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_binds_the_settings_file_holds_are_inside_and_writable_too() {
    let fixture = grilling().await;

    let installed = fixture.state.path().join("the-installations-cache");
    let said = fixture.state.path().join("the-settings-cache");
    let scoped = fixture.state.path().join("the-settings-verkstead-cargo");
    for made in [&installed, &said, &scoped] {
        std::fs::create_dir_all(made).unwrap();
    }

    // And one nobody made, which is the opposite answer to the flag's: a file
    // edited from a phone is a file with typos in it, and a Conversation that
    // would not start because one of its binds was misspelled is a worse
    // failure than a build running without its cache.
    let missing = fixture.state.path().join("never-made");

    // And an entry in the retired `name=path` grammar, which reaches no session
    // however it is spelled: the directory is really there, and a session that
    // got it would be a session getting a setting nobody can see on the page.
    fixture.configure(&format!(
        "sandbox_binds:\n  - {said}\n  - verkstead={scoped}\n  - {missing}\n",
        said = said.display(),
        scoped = scoped.display(),
        missing = missing.display(),
    ));

    // And one on the command line beside them, which is the composition worth
    // asking about: neither set is the other's replacement.
    let installation = SandboxConfig::resolve(&[installed.display().to_string()]).unwrap();

    let reported = probe(
        &fixture.sandbox_with(installation.binds()),
        &format!(
            r#"
            dir {installed} installed
            dir {said} said
            dir {scoped} scoped
            dir {missing} missing
            "#,
            installed = quoted(&installed),
            said = quoted(&said),
            scoped = quoted(&scoped),
            missing = quoted(&missing),
        ),
    );

    assert_eq!(
        reported["installed"], "write",
        "what the installation configured is still there"
    );
    assert_eq!(
        reported["said"], "write",
        "and what the settings file adds to it"
    );
    assert_eq!(
        reported["scoped"], "refused",
        "an entry written for one Repo reaches nobody at all — and on this \
         platform a directory outside the policy is one a session can see and \
         cannot open"
    );
    assert_eq!(
        reported["missing"], "absent",
        "the entry that would not resolve is skipped, and the session starts \
         without it rather than not starting"
    );
}

/// A read-only companion is there to be read: the checkout and the history
/// behind it, and nothing a session does inside it changes either.
///
/// Both halves are asked of git rather than of the policy. A checkout made
/// readable with a writable git directory would still take a commit, and one
/// whose git directory is read-only refuses more than committing — the index
/// and its lock live in there too, so what has to be shown is that reading
/// really does work rather than that writing really does not.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_read_only_companion_is_there_to_read_and_a_commit_from_it_is_refused() {
    let fixture = grilling_alongside(&[("askance", store::CompanionMode::ReadOnly)]).await;
    fixture.configure(THE_AUTHOR);

    let companion = fixture.companion_worktree("askance").to_owned();

    let reported = probe(
        &fixture.sandbox(),
        &format!(
            r#"
            dir {companion} worktree
            dir {git_dir} git-dir
            say readme "$({CAT} {companion}/README.md)"
            say history "$({git} -C {companion} log --oneline | wc -l | tr -d ' ')"

            if {git} -C {companion} status --porcelain >/dev/null 2>&1; then
                say status yes
            else
                say status no
            fi

            if {git} -C {companion} commit --quiet --allow-empty -m 'from inside' 2>/dev/null; then
                say committed yes
            else
                say committed no
            fi

            if {git} -C {companion} branch verkstead-probe 2>/dev/null; then
                say branched yes
            else
                say branched no
            fi
            "#,
            companion = quoted(&companion),
            git_dir = quoted(&fixture.companion("askance").repo.path.join(".git")),
            git = quoted(&on_the_host("git")),
        ),
    );

    assert_eq!(
        reported["worktree"], "read",
        "a read-only companion is a checkout to read and leave alone"
    );
    assert_eq!(
        reported["git-dir"], "read",
        "and the object database behind it, which is what makes it a repository at all"
    );
    assert_eq!(
        reported["readme"], "# a repository",
        "reading a file in one really works"
    );
    assert_eq!(
        reported["history"], "1",
        "and so does asking git what the history is, which is the half worth \
         proving rather than assuming"
    );
    assert_eq!(
        reported["status"], "yes",
        "and so does the question an agent asks a checkout first of all, which \
         git answers without writing the index it would rather refresh"
    );
    assert_eq!(
        reported["committed"], "no",
        "there is nowhere for a commit to be written"
    );
    assert_eq!(
        reported["branched"], "no",
        "and no ref can be moved, which is what the last step of a push is"
    );
}

/// A read-write companion is somewhere the work is done: a commit lands on the
/// branch that was cut for it, and it is there when the session has gone.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn a_read_write_companion_takes_a_commit_on_its_own_branch() {
    let fixture = grilling_alongside(&[("askance", store::CompanionMode::ReadWrite)]).await;
    fixture.configure(THE_AUTHOR);

    let companion = fixture.companion_worktree("askance").to_owned();

    let reported = probe(
        &fixture.sandbox(),
        &format!(
            r#"
            printf 'from inside\n' > {companion}/NOTES.md
            {git} -C {companion} add NOTES.md

            if {git} -C {companion} commit --quiet -m 'from inside' 2>/tmp/git-said; then
                say committed yes
            else
                say committed "no: $({CAT} /tmp/git-said)"
            fi
            "#,
            companion = quoted(&companion),
            git = quoted(&on_the_host("git")),
        ),
    );

    assert_eq!(reported["committed"], "yes");

    // Read outside, where the branch the checkout was cut on is: what a session
    // committed in a companion is in that companion's repository, on the branch
    // the Conversation's own name was mirrored into.
    assert_eq!(
        git(&companion, &["log", "-1", "--format=%s"]).trim(),
        "from inside"
    );
    assert_eq!(
        git(&companion, &["rev-parse", "--abbrev-ref", "HEAD"]).trim(),
        "rate-limiting",
        "a read-write companion is cut a branch of its own, mirroring the \
         Conversation's where nothing else was typed"
    );
}

/// What Sandbox Configuration asks for is inside and writable beside a
/// read-only companion's checkout, whatever the companion's mode.
///
/// A configured bind is a hole somebody opened on purpose, and it sits outside
/// every repository: a read-only companion is a checkout not to be changed
/// rather than a repository whose builds should fail on a cold cache.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_configured_binds_beside_a_read_only_companion_are_still_writable() {
    let fixture = grilling_alongside(&[("askance", store::CompanionMode::ReadOnly)]).await;

    let cache = fixture.state.path().join("node-modules");
    std::fs::create_dir_all(&cache).unwrap();

    let config = SandboxConfig::resolve(&[cache.display().to_string()]).unwrap();

    let reported = probe(
        &fixture.sandbox_with(config.binds()),
        &format!(
            r#"
            dir {cache} cache
            dir {companion} worktree
            "#,
            cache = quoted(&cache),
            companion = quoted(fixture.companion_worktree("askance")),
        ),
    );

    assert_eq!(
        reported["cache"], "write",
        "a companion's builds need the machine's caches like any other repository's"
    );
    assert_eq!(
        reported["worktree"], "read",
        "and the checkout beside it is still only there to be read"
    );
}

/// The shared build cache, with nothing configured — which is the feature on,
/// because a human who has never opened the settings page should not be the one
/// paying for every dependency to be compiled twice.
///
/// The directory is writable at the same path inside, and the built-in
/// languages' stores point into it: `CARGO_HOME`, which is the half of Rust's
/// cache that works with no sccache anywhere, Go's two — the downloads and the
/// compiled objects, which for Go is a directory and nothing more — four of
/// Node's seven, three of Python's four — pip's, poetry's and pipenv's — and
/// all three of .NET's: NuGet's global packages folder, the http cache behind
/// it, and the directory it takes the lock on the first of those in.
///
/// That is what stops two Conversations downloading one crate, one module or
/// one package twice.
///
/// **Node's other three and uv's are somewhere else**, and they are the reason a
/// session now gets a second grant: pnpm's store, deno's cache, bun's and uv's
/// are under the directory beside the Worktrees, which is asserted here too —
/// this platform's policy is one description of what a session may reach, so
/// both directories belong in the one probe.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_build_cache_is_writable_inside_and_the_stores_are_in_it() {
    let fixture = grilling().await;
    let cache = fixture.cache(false);

    let reported = probe(
        &fixture.sandbox_caching(&cache),
        &format!(
            r#"
            dir {dir} cache
            say cargo-home "${{CARGO_HOME-unset}}"
            say wrapper "${{RUSTC_WRAPPER-unset}}"
            say sccache-dir "${{SCCACHE_DIR-unset}}"
            say c-launcher "${{CMAKE_C_COMPILER_LAUNCHER-unset}}"
            say cxx-launcher "${{CMAKE_CXX_COMPILER_LAUNCHER-unset}}"
            say cc "${{CC-unset}}"
            say cxx "${{CXX-unset}}"
            say gomodcache "${{GOMODCACHE-unset}}"
            say gocache "${{GOCACHE-unset}}"
            say npm-cache "${{NPM_CONFIG_CACHE-unset}}"
            say pnpm-store "${{PNPM_CONFIG_STORE_DIR-unset}}"
            say pnpm-metadata "${{PNPM_CONFIG_CACHE_DIR-unset}}"
            say yarn-cache "${{YARN_CACHE_FOLDER-unset}}"
            say yarn-global "${{YARN_GLOBAL_FOLDER-unset}}"
            say deno-dir "${{DENO_DIR-unset}}"
            say bun-cache "${{BUN_INSTALL_CACHE_DIR-unset}}"
            say pip-cache "${{PIP_CACHE_DIR-unset}}"
            say uv-cache "${{UV_CACHE_DIR-unset}}"
            say poetry-cache "${{POETRY_CACHE_DIR-unset}}"
            say pipenv-cache "${{PIPENV_CACHE_DIR-unset}}"
            say poetry-in-project "${{POETRY_VIRTUALENVS_IN_PROJECT-unset}}"
            say pipenv-in-project "${{PIPENV_VENV_IN_PROJECT-unset}}"
            say nuget-packages "${{NUGET_PACKAGES-unset}}"
            say nuget-http "${{NUGET_HTTP_CACHE_PATH-unset}}"
            say nuget-scratch "${{NUGET_SCRATCH-unset}}"
            say maven-opts "${{MAVEN_OPTS-unset}}"
            say gradle-home "${{GRADLE_USER_HOME-unset}}"
            say gradle-opts "${{GRADLE_OPTS-unset}}"
            dir {beside} stores
            "#,
            dir = quoted(&fixture.cache_dir()),
            beside = quoted(&fixture.stores_dir()),
        ),
    );

    assert_eq!(
        reported["cache"], "write",
        "a cache a session cannot write to is no cache"
    );
    assert_eq!(
        reported["cargo-home"],
        fixture.cache_dir().join("cargo").display().to_string(),
        "the registry every session downloads into is the one inside the policy"
    );
    assert_eq!(
        reported["wrapper"], "unset",
        "with no sccache resolved there is nothing to wrap rustc in, and a \
         RUSTC_WRAPPER naming a path that is not reachable would break every build"
    );
    assert_eq!(reported["sccache-dir"], "unset");
    assert_eq!(
        reported["c-launcher"], "unset",
        "and no CMake launcher either: C/C++'s whole capability is left out \
         where there is no sccache for it to name"
    );
    assert_eq!(reported["cxx-launcher"], "unset");
    assert_eq!(reported["cc"], "unset", "and CC and CXX are set in no case");
    assert_eq!(reported["cxx"], "unset");

    assert_eq!(
        reported["gomodcache"],
        fixture.cache_dir().join("go/mod").display().to_string(),
        "and the modules every session downloads are in the same bind",
    );
    assert_eq!(
        reported["gocache"],
        fixture.cache_dir().join("go/build").display().to_string(),
        "beside the compiled output Go shares, which needs no compile server: \
         it is a directory, and the one bind is what opens it",
    );

    // And Node's four under the cache, which are four tools rather than one:
    // npm's packages, pnpm's registry metadata, and a directory per yarn, the
    // two of them reading two different variables. And three of Python's four —
    // pip's, poetry's and pipenv's, which are here because pip unpacks a wheel
    // into `site-packages`, poetry unpacks one out of its artifacts, and pipenv
    // is pip: none of the three has anything to link out of its store. And both
    // of .NET's, for the same reason: a build reads a package's assemblies
    // where they lie in NuGet's global packages folder and copies what it needs
    // into `bin/`. The third of .NET's is the directory NuGet locks the first
    // in, which two sessions at once have to be taking the same lock out of.
    for (said, under) in [
        ("npm-cache", "npm"),
        ("pnpm-metadata", "pnpm/metadata"),
        ("yarn-cache", "yarn/cache"),
        ("yarn-global", "yarn/global"),
        ("pip-cache", "pip"),
        ("poetry-cache", "poetry"),
        ("pipenv-cache", "pipenv"),
        ("nuget-packages", "nuget/packages"),
        ("nuget-http", "nuget/http"),
        ("nuget-scratch", "nuget/scratch"),
    ] {
        assert_eq!(
            reported[said],
            fixture.cache_dir().join(under).display().to_string(),
            "{said} is {under} inside the same policy: one directory, and a \
             store of every tool this machine shares under it",
        );
    }

    // And the other four, beside the Worktrees, which this platform has to
    // grant as well — pnpm, deno, bun and uv each link a package out of their
    // store into the project rather than copying it, and a link does not cross
    // a filesystem.
    assert_eq!(
        reported["stores"], "write",
        "a store a session cannot write to is no store"
    );

    for (said, under) in [
        ("pnpm-store", "pnpm"),
        ("deno-dir", "deno"),
        ("bun-cache", "bun"),
        ("uv-cache", "uv"),
    ] {
        assert_eq!(
            reported[said],
            fixture.stores_dir().join(under).display().to_string(),
            "{said} is inside it rather than under the Build Cache, which is \
             the whole of what the second placeholder says",
        );
    }

    // And the two of Python's six that name no directory at all: poetry and
    // pipenv are each told to keep a virtual environment in the project, a venv
    // holding absolute paths and poetry's default place for one being the shared
    // cache directory itself.
    assert_eq!(reported["poetry-in-project"], "true");
    assert_eq!(reported["pipenv-in-project"], "1");

    // And the JVM's one, a line of flags with Maven's local repository inside
    // it, since Maven has no variable of its own for that.
    assert_eq!(
        reported["maven-opts"],
        format!(
            "-Dmaven.repo.local={} -Daether.syncContext.named.factory=file-lock \
             -Daether.syncContext.named.nameMapper=file-gav",
            fixture.cache_dir().join("maven/repository").display(),
        ),
        "Maven's local repository is inside the same policy, and locked with \
         files every session can see",
    );

    // And Gradle's two: one Gradle home for every session, and no daemon, since
    // a daemon registered in a shared home is one another session's build can
    // attach to over the loopback, and run inside the wrong boundary.
    assert_eq!(
        reported["gradle-home"],
        fixture.cache_dir().join("gradle").display().to_string(),
        "the Gradle home is inside the same policy",
    );
    assert_eq!(reported["gradle-opts"], "-Dorg.gradle.daemon=false");
}

/// And with an sccache the server resolved: a session finds it beside the
/// `verkstead` binary, it is *that* file rather than whatever the machine has
/// installed, and it is what `RUSTC_WRAPPER` names.
///
/// Which is what makes a Rust build inside a session compile through the one
/// sccache this machine has: the wrapper every `rustc` goes through is the
/// server's own file, and what it hands the command line to is the compile
/// server below.
///
/// The wrapper is named absolutely on purpose. A session's command may be
/// wrapped in `nix develop`, which puts the project's own shell in front of the
/// sandbox's `PATH` — so a bare `sccache` would resolve to whatever that shell
/// had, or to nothing.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_sccache_the_server_resolved_is_what_rustc_is_wrapped_in() {
    let fixture = grilling().await;
    let cache = fixture.cache(true);

    let reported = probe(
        &fixture.sandbox_caching(&cache),
        &format!(
            r#"
            say wrapper "${{RUSTC_WRAPPER-unset}}"
            say sccache-dir "${{SCCACHE_DIR-unset}}"
            say size "${{SCCACHE_CACHE_SIZE-unset}}"
            say which "$("${{RUSTC_WRAPPER}}")"
            say c-launcher "${{CMAKE_C_COMPILER_LAUNCHER-unset}}"
            say cxx-launcher "${{CMAKE_CXX_COMPILER_LAUNCHER-unset}}"
            say cc "${{CC-unset}}"
            say cxx "${{CXX-unset}}"
            dir {dir} cache
            "#,
            dir = quoted(&fixture.cache_dir()),
        ),
    );

    assert_eq!(
        reported["wrapper"],
        fixture
            .state
            .path()
            .join("bin/sccache")
            .display()
            .to_string(),
        "beside the binary a session asks with, in the directory of Verkstead's \
         own that leads the PATH — really there on this platform, because \
         nothing here can make a directory out of nothing"
    );
    assert_eq!(
        reported["c-launcher"], reported["wrapper"],
        "and CMake launches C through the same sccache, at the same path — one \
         Compile Server, whichever language asked"
    );
    assert_eq!(reported["cxx-launcher"], reported["wrapper"]);
    assert_eq!(
        reported["cc"], "unset",
        "and CC and CXX are left alone: they reach every build that compiles C, \
         not only a CMake project's"
    );
    assert_eq!(reported["cxx"], "unset");
    assert_eq!(
        reported["which"], "sccache 0.0.0-the-one-resolved",
        "and what a session compiles through is the binary the server resolved, \
         not whatever this Mac has installed"
    );
    assert_eq!(
        reported["sccache-dir"],
        fixture.cache_dir().join("sccache").display().to_string(),
        "which writes its objects inside the one directory, beside cargo's own"
    );
    assert_eq!(
        reported["size"], "30G",
        "the default where the human has configured no size"
    );
    assert_eq!(reported["cache"], "write");
}

/// The compile server: Verkstead's own, in a sandbox holding the Worktrees
/// directory and the cache and nothing else Verkstead keeps.
///
/// This is what stops two Conversations building Rust at once from breaking
/// each other. An sccache server is what executes `rustc` — the client in a
/// session only hands it a command line — and every sandbox shares the host's
/// network, so clients left to start their own all reach for one port and the
/// session that lost the race has its compiles run inside the winner's sandbox,
/// where its Worktree is not reachable and the build fails outright.
///
/// So the server has to see **every** Worktree, which is why it gets the
/// directory rather than any one of them — a Conversation grilled after it
/// started is one it can already compile for. And it must not see the rest of
/// the Data Directory: `rustc` runs proc macros while it compiles, so a server
/// with the database and the settings files in reach would be every Rust
/// dependency on the machine holding the GitHub token.
///
/// Its sandbox is composed by the code a session's is and rendered by the same
/// renderer, so this is the same claim the Linux suite makes, asked of the
/// other mechanism — and answered in this one's own word: what it may not reach
/// is refused rather than absent.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_compile_server_holds_the_worktrees_and_none_of_the_data_directory() {
    let fixture = grilling().await;

    // The four things it must not reach, really on disk so that their being
    // refused inside is the policy rather than the fixture.
    fixture.configure("authors:\n  - id: work\n    name: Tobias Cohen\n");
    fixture.configure_github_token("author_tokens:\n  work: ghp_thetoken\n");
    std::fs::write(fixture.state.path().join("verkstead.db"), "the database\n").unwrap();
    std::fs::create_dir_all(fixture.state.path().join("handoffs")).unwrap();
    fixture.attach("wireframe.png", b"PNG");

    let cache = fixture.cache(true);
    cache.compiling(&fixture.settings.config(), None);

    let reported = compile_server_report(&fixture);

    assert_eq!(
        reported["worktrees"], "write",
        "every Conversation's checkout, writable, because a compile writes its \
         output into the Worktree's own target/"
    );
    assert_eq!(
        reported["cache"], "write",
        "and the cache it reads its dependency sources out of and writes its \
         objects into"
    );

    assert_eq!(
        reported["database"], "refused",
        "the database is not the compile server's, and a proc macro compiles as \
         whoever Verkstead runs as"
    );
    assert_eq!(reported["config"], "refused");
    assert_eq!(
        reported["secrets"], "refused",
        "least of all the file the GitHub token is in"
    );
    assert_eq!(
        reported["handoffs"], "refused",
        "and nothing else of the Data Directory either — the Worktrees are the \
         whole of what it is shown"
    );
    assert_eq!(
        reported["attachments"], "refused",
        "the files the human attached are a session's to read, and the compile \
         server is not a session"
    );

    assert_eq!(
        reported["size"], "30G",
        "started with the size the human left, which sccache reads once"
    );
    assert_eq!(
        reported["no-daemon"], "1",
        "in the foreground, so it is a child Verkstead holds rather than a \
         daemon nothing can ask about"
    );
    assert_eq!(
        reported["idle"], "0",
        "and it does not time out: an unattended Conversation may go a long \
         while between builds"
    );
    assert_eq!(
        reported["sccache-dir"],
        fixture.cache_dir().join("sccache").display().to_string(),
        "writing into the same objects a session's own fallback server would"
    );
    assert_eq!(
        reported["home"],
        fixture.state.path().join("home").display().to_string(),
        "with a HOME of Verkstead's own for the config file sccache looks for \
         there — a real directory here, where a bind made one on Linux"
    );
}

/// And how long it lives, which on this platform is nothing the sandbox itself
/// can say.
///
/// `--die-with-parent` is bubblewrap's and Apple's has no equivalent, so a
/// compile server on a Mac would otherwise be an ordinary child left running
/// with the machine's build cache open when Verkstead has gone. What answers
/// that is a process group of its own and a keeper watching it — see the
/// server's `sandbox::outliving`, whose own tests are what prove that a keeper
/// ends the group. What is asked here is the half only this platform can
/// answer: that a compile server started by the real code path gets both.
#[tokio::test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "the boundary this probes is a Mac's"
)]
async fn the_compile_server_is_kept_from_outliving_verkstead() {
    let fixture = grilling().await;

    let cache = fixture.cache(true);
    cache.compiling(&fixture.settings.config(), None);

    let compiling = compile_server_report(&fixture)["pid"].clone();

    assert_eq!(
        group_of(&compiling),
        compiling,
        "a group of its own, so that ending it ends what it started rather \
         than whatever else Verkstead is in a group with",
    );
    assert!(
        keeper_watching(&compiling),
        "and a keeper of Verkstead's own watching that group, which is what \
         the platform has instead of a flag",
    );
}

/// What process group `pid` is in, off the machine's own process table.
fn group_of(pid: &str) -> String {
    let output = Command::new(PS)
        .args(["-o", "pgid=", "-p", pid])
        .output()
        .expect("ps is part of macOS");

    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Whether a keeper of Verkstead's is watching the group `pid` leads, waited
/// for the way the report above is waited for.
///
/// Read off the process table rather than out of anything Verkstead holds,
/// because a keeper is deliberately nobody's by the time it matters: it is in a
/// session of its own with no parent, and the process table is the only place
/// left that knows it is there. Which is also why it says what it is in its own
/// first line — see the server's `sandbox::outliving`.
fn keeper_watching(pid: &str) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);

    while std::time::Instant::now() < until {
        let output = Command::new(PS)
            .args(["-axww", "-o", "command="])
            .output()
            .expect("ps is part of macOS");

        if String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| line.contains("verkstead") && line.contains(pid))
        {
            return true;
        }

        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    false
}

/// What the compile server wrote down about its own sandbox, waited for.
///
/// Waited rather than read, because starting it is a `spawn` and what is being
/// read is a file the child writes: the alternative is a test that passes or
/// fails on how busy the machine was.
fn compile_server_report(fixture: &Grilling) -> BTreeMap<String, String> {
    let report = fixture.cache_dir().join(COMPILE_SERVER_REPORT);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);

    while std::time::Instant::now() < until {
        // Written whole and then read, so a report caught half-written is one
        // more go round rather than a missing key: the last line is the one
        // every caller asserts on.
        if let Ok(said) = std::fs::read_to_string(&report)
            && said.contains("secrets=")
        {
            return said
                .lines()
                .filter_map(|line| line.split_once('='))
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
                .collect();
        }

        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    panic!(
        "the compile server never wrote its report to {}",
        report.display()
    );
}

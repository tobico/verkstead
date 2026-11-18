//! A built root: the `.claude`, the `.codex` or the `.grok` a session is given in
//! place of the account's whole one — or the two XDG directories an OpenCode
//! session is given in place of its account's.
//!
//! **An allowlist, and nothing outside it.** What a session needs of its account
//! is its login and the store its memory and transcripts are kept in.
//! Everything else in the account's directory is the human's own way of
//! working: plugins, hooks, rules, skills, a global instructions file, the
//! history, and every other repository's transcripts. None of that is a
//! session's, so none of it is in the root, and whatever a harness adds next is
//! absent from it too without anybody having to notice.
//!
//! **One shape for every harness**, in four parts. Which files and directories
//! each part is, is the harness's own — see [`Allowlist`]:
//!
//! - **The login, linked**, where the account has one.
//! - **The memory store, joined only where the Profile's memory switch is on.**
//!   Off, each of its directories is the root's own and starts empty, so the
//!   session has fresh memory and none of the human's transcripts, and its own
//!   transcript is written into the root — see [`Root::remembering`].
//! - **A configuration file Verkstead writes**, carrying only what the
//!   account's own says about reaching a model — see [`Root::written`].
//! - **The settings page's instructions text, written as the file that
//!   harness reads as its global instructions** — see [`Root::instructed`].
//!   The account's own such file is left out with the rest of how the human
//!   works, and this is what stands in its place. A text nobody typed is no
//!   file.
//!
//! **The root is Verkstead's own directory**, under the Conversation's profile
//! in the Data Directory, emptied and made again as each session starts — see
//! [`super::Access::Built`]. What goes into it is joined rather than copied, so
//! a login from inside and a memory written inside both land in the account:
//! a bind on Linux, a symlink on a Mac, and on Windows a hard link for the login
//! and a junction for each directory. The one exception is a Grok Build login on
//! Linux, which is copied and merged back — see [`Root::login_copied`].
//!
//! **Every path a root says is said from HOME**, which is where it is put. The
//! account's own path is the same one with the account's directory in place of
//! HOME's `.claude`, `.codex` or `.grok`. An OpenCode account is a whole home,
//! so its paths are the same on both sides — see [`Root::built`].
//!
//! **Beside a Claude root, `.claude.json` is copied rather than joined**, so the
//! trust seeded into it is not written straight into the account, and what a
//! session changes in it is merged back as it ends — see [`merged_back`]. Codex
//! has no such file: its Worktree trust is said on the launch line (ADR-0011).
//! Nor has Grok Build.

use std::io;
use std::path::{Path, PathBuf};

use crate::platform::Platform;
use crate::settings::AttachedServer;

/// The file Claude keeps a login in, inside `~/.claude`.
///
/// Not there at all on a Mac whose login is in the Keychain, which is a root
/// with no credentials in it — see [`Root::joined`].
const CREDENTIALS: &str = ".credentials.json";

/// The directory of per-path entries Claude keeps memory and transcripts in.
const PROJECTS: &str = "projects";

/// The settings file Claude reads for the user, inside `~/.claude`.
const SETTINGS: &str = "settings.json";

/// The file Claude reads as its global instructions, inside `~/.claude`.
const CLAUDE_INSTRUCTIONS: &str = "CLAUDE.md";

/// The file the other three read as their global instructions: Codex's and
/// Grok Build's inside the account's own directory, and OpenCode's inside its
/// config directory.
const AGENTS: &str = "AGENTS.md";

/// Of the account's own settings, the keys a root's settings carry over.
///
/// **An allowlist rather than a denylist**, because a denylist drifts every time
/// Claude adds a key. These two are how an API-key login reaches the model:
/// `apiKeyHelper` is the command that prints the key, and `env` is where an
/// account keeps `ANTHROPIC_API_KEY` and the variables beside it. Everything
/// else is how the human works — `hooks`, `enabledPlugins`, `permissions`,
/// `statusLine` — and none of it is a session's.
const CARRIED: [&str; 2] = ["apiKeyHelper", "env"];

/// The file Codex keeps a login in, inside `~/.codex`.
///
/// **Written in place**, which is what makes a link of it the account's file
/// for a session's whole life: read off codex 0.154, whose `codex login` over
/// an `auth.json` already there leaves the same inode behind. The launch line
/// says `cli_auth_credentials_store=file`, so this file is where the login is.
const AUTH: &str = "auth.json";

/// The configuration file Codex reads for the user, inside `~/.codex`.
const CODEX_CONFIG: &str = "config.toml";

/// What Codex and Grok Build both call the directory their sessions write their
/// logs under, inside the account's directory.
const SESSIONS: &str = "sessions";

/// The configuration file Grok Build reads for the user, inside `~/.grok`.
const GROK_CONFIG: &str = "config.toml";

/// The two directories Codex's memory is kept in, inside `~/.codex`: the
/// rollouts every session writes, and the memory files — `MEMORY.md` and
/// `memory_summary.md` — its memories feature writes and reads.
///
/// **And not the rest of what is beside them.** `archived_sessions/` is the
/// human's, and so is every SQLite database at the top of `~/.codex` —
/// `state_5.sqlite`, `memories_1.sqlite`, `thread_history_1.sqlite`,
/// `logs_2.sqlite`, `goals_1.sqlite`, `queue_1.sqlite` in codex 0.154. A
/// database linked a file at a time loses its write-ahead-log siblings and
/// will not open, so each is the session's own and starts empty.
///
/// **A fresh state database beside shared `sessions/` does no paid work**,
/// checked on codex 0.154. Codex fills a fresh `state_5.sqlite` from the
/// rollouts under `sessions/` as it starts (its `backfill_state`), which reads
/// files and calls no model. What would summarise those rollouts is the
/// memories feature's two phases, and `codex features list` says `memories` is
/// off unless `[features]` in `config.toml` turns it on — which the file a root
/// is written never carries, see [`CODEX_CARRIED`].
const CODEX_MEMORY: [&str; 2] = [SESSIONS, "memories"];

/// Of the account's own `config.toml`, the keys a root's carries over.
///
/// **An allowlist**, for [`CARRIED`]'s reason. These two are how an account on
/// a provider of its own reaches the model: `model_provider` names it, and
/// `model_providers` says where it is. Everything else is how the human works —
/// `mcp_servers`, `profiles`, `projects`, hooks, `notify`, `[features]` — and
/// none of it is a session's.
const CODEX_CARRIED: [&str; 2] = ["model_provider", "model_providers"];

/// The two directories Grok Build's memory is kept in, inside `~/.grok`: the
/// sessions every run writes, and the memory files its memory feature writes
/// and searches.
///
/// **Directories rather than files, which is what grok 1.0.13 keeps.** Read off
/// a real run: `memory/` holds a global `MEMORY.md` and a directory per
/// repository, each with a `MEMORY.md` of its own and an `index.sqlite` beside
/// it; `sessions/` holds a directory per working directory, the session logs
/// inside them, and a `session_search.sqlite` at the top.
///
/// **Both databases are in write-ahead-log mode**: grok picks the mode by the
/// filesystem, and on a local disk a run leaves `index.sqlite-wal` and
/// `index.sqlite-shm` beside the file, and `session_search.sqlite` says version
/// 2 in its header. A database joined a file at a time would lose those
/// siblings and not open. Each is inside a directory joined whole, so it comes
/// with its siblings and is never linked on its own.
///
/// Not `skills/`, `plugins/`, `agents/`, `workflows/`, `logs/`, `docs/` or
/// `pager.toml`, which are the human's or grok's own furniture.
const GROK_MEMORY: [&str; 2] = [SESSIONS, "memory"];

/// Of the account's own `config.toml`, what a Grok root's carries over: each a
/// top-level key, or a `table.key` inside one.
///
/// **An allowlist**, for [`CARRIED`]'s reason. Grok has no one key that names a
/// provider, so these are the ones its configuration reference gives to
/// reaching a model and signing in to one: `model` holds custom model
/// definitions and overrides, with their endpoints and keys; `model_providers`
/// names providers a model points at; `auth_provider` names the credential
/// helpers a model mints its token with. `auth`, and `grok_com_config` which is
/// the same table under another name, say how the account signs in — an
/// enterprise identity provider or an external auth command — without which a
/// login from one cannot be refreshed. And of `endpoints`, only where models
/// are listed and reached; the rest of that table is feedback and trace upload.
///
/// Everything else is how the human works — `mcp_servers`, `hooks`, `skills`,
/// `plugins`, `permission`, `memory`, `ui` — and none of it is a session's.
const GROK_CARRIED: [&str; 7] = [
    "model",
    "model_providers",
    "auth_provider",
    "auth",
    "grok_com_config",
    "endpoints.models_base_url",
    "endpoints.models_list_url",
];

/// The directory OpenCode reads its configuration from, inside its home: built
/// either way, and holding nothing but the file Verkstead writes.
///
/// Not the account's `node_modules/`, `package.json`, agents, commands, themes
/// or skills, which are how the human works.
///
/// **And opencode puts nothing of its own here**, read off a real 2.3.0: a
/// fresh account that had run one session had this directory made and empty.
/// So everything in a human's is the human's, which is what makes the mirror's
/// allowlist one file — see [`mirrored_of`]. In particular the **background
/// service** does not register here, the Brief's reading of the 2.4.2 docs
/// notwithstanding: 2.3.0 resolves `service.json` out of the state directory,
/// and reads a copy here only as a legacy registration — see
/// [`super::OPENCODE_CONFIG_INSIDE_HOME`].
const OPENCODE_CONFIG: &str = super::OPENCODE_CONFIG_INSIDE_HOME;

/// The directory OpenCode keeps its login and its database in, inside its home.
///
/// **Joined whole where memory is shared, and never a file at a time.** Read
/// off opencode 2.3.0: `opencode.db` runs in write-ahead-log mode —
/// `pragma journal_mode` on a store a session wrote answers `wal` — so
/// `opencode.db-wal` and `opencode.db-shm` stand beside it while that session
/// runs, and a session given the one file alone would be writing a log the
/// account never sees.
///
/// **What an account at rest looks like is the platform's answer rather than
/// opencode's**, and it is why nothing here is conditional on the siblings.
/// Three platforms, three answers, each off one `opencode run` in a fresh
/// account that exited nought:
///
/// - **Linux**, 2.3.0: both gone. The log was folded back in and removed as it
///   exited, so an account at rest was the one file — watched, the three there
///   mid-turn and the one there a moment after.
/// - **macOS**, 2.4.1 off the Homebrew bottle and 2.4.2 off npm alike: both
///   there, and `opencode.db-wal` **nought bytes** — folded in, and the empty
///   file left behind.
/// - **Windows**, 2.4.2: both there, and `opencode.db-wal` **14.4 MB** beside
///   a 14.1 MB `opencode.db` — not folded in at all.
///
/// The same release, 2.4.2, gives the second and third answers, so it is the
/// platform that decides rather than the release. And the Windows one is why
/// this matters: there the log is not a mid-turn detail but most of the
/// conversation, sitting at rest, so a carry or a join that took the file alone
/// would land a store that comes up older and says nothing about it (see
/// [`crate::mirroring::memory`], which takes the three whichever of them are
/// there — a nought-byte log costs nothing to carry and a missing one is
/// nothing to carry).
///
/// **And the login is *in* that database on this line**, the credentials being
/// rows of it. What else 2.3.0 writes under here travels with it, all of it
/// this machine's own: `log/opencode.log`, which records every run's whole
/// command line, the Brief under `--prompt` included; `snapshot/<project
/// id>/<sha1 of the session's directory>`, a git repository per directory whose
/// `objects/info/alternates` borrows that directory's own `.git/objects`;
/// `shell/`, keyed the same way; and `repos/`, which `opencode debug paths
/// repos` names and which a local session leaves empty. **No
/// `mcp-auth.json`** — the 1.18.30 reading this replaces named one, and the
/// string is not in the 2.3.0 binary at all. Nor an `auth.json`: 2.3.0 reads
/// one only once, in a `import_legacy_credentials` migration that takes a 1.x
/// file into the `credential` table and writes none of its own.
///
/// Where memory is not shared, the directory is the root's own, the database in
/// it starts empty, and the login is lent into it rather than linked — see
/// [`crate::opencode::lent`].
const OPENCODE_DATA: &str = super::OPENCODE_DATA_INSIDE_HOME;

/// Where OpenCode keeps a login, inside its home: **the store, not a file of
/// its own.**
///
/// **The 1.x `auth.json` is gone with the 1.x line.** Read off opencode 2.3.0:
/// the credentials are rows of a `credential` table inside `opencode.db`, and a
/// fresh account that has logged in has no `auth.json` anywhere. So there is no
/// file to link into a root, none to hand back, and none to carry on an account
/// mirror; what stands in each of those places is a read-only `SELECT` or the
/// `auth export` / `auth import` pair — see [`crate::opencode`], which is the
/// whole of it.
///
/// Named all the same, because *where the login is* is still a question asked
/// of an account — see [`login_at`] — and for OpenCode the answer is this
/// database.
const OPENCODE_STORE: &str = ".local/share/opencode/opencode.db";

/// The configuration files OpenCode reads for the user, inside its config
/// directory, in the order it reads them: a later file's keys win.
const OPENCODE_CONFIGS: [&str; 2] = ["opencode.json", "opencode.jsonc"];

/// Of the account's own configuration, the keys a root's carries over: where a
/// custom provider is and how it is reached, under either of the two names
/// opencode reads that under.
///
/// **`providers` is opencode 2's own spelling and `provider` is 1.x's**, and
/// 2.3.0 reads both: the same entry under either name put its model in
/// `opencode models`, and under a third name put nothing there. What reads the
/// older one is a normaliser inside opencode that converts a 1.x entry into a
/// 2.x one before merging the two together — so both names are carried, each
/// under the name the account wrote it under. A root that moved the key would
/// be doing that conversion itself, on a shape it does not read, instead of
/// leaving it where opencode does it.
///
/// **An allowlist**, for [`CARRIED`]'s reason. Everything else is how the human
/// works — `mcp`, `plugins`, `agents`, `commands`, `instructions`, `theme` —
/// and none of it is a session's.
const OPENCODE_CARRIED: [&str; 2] = ["provider", "providers"];

/// The two directories of the Antigravity CLI's account a root is made of,
/// inside `~/.gemini`, each built empty for the files written into it: agy's own
/// directory, where its settings and its record of conversations are, and the
/// global customisation root.
///
/// **And nothing else of `~/.gemini`.** Read off agy 1.4.12 run in a fresh
/// HOME: `antigravity-cli/` holds `settings.json`, `conversations/`, `brain/`,
/// `conversation_summaries.db`, the logs, a `builtin/` of agy's own skills it
/// unpacks at every start, and `jetski_state.pbtxt`; `config/` holds
/// `mcp_config.json`, `hooks.json`, `skills/`, `plugins/` and `projects/`. A
/// root is given the first's memory and the settings Verkstead writes, and the
/// second's MCP servers Verkstead writes — none of the account's plugins,
/// hooks, skills, rules or servers. What agy makes for itself in either, it
/// makes fresh: a run with neither marks its own post-onboarding steps done in
/// `jetski_state.pbtxt` before it draws the sign-in screen.
const AGY_CLI: &str = "antigravity-cli";
const AGY_CUSTOMISATION: &str = "config";

/// The settings file agy reads for the user, inside `~/.gemini`.
const AGY_SETTINGS: &str = "antigravity-cli/settings.json";

/// Of the account's own `settings.json`, the keys a root's carries over.
///
/// **An allowlist**, for [`CARRIED`]'s reason. These three are how an account
/// reaches a model other than through its Google sign-in: `modelProvider`
/// names the provider, `customModelsConfig` lists models reached elsewhere, and
/// `gcp` names the Cloud project a Business sign-in bills. Everything else is
/// how the human works — the theme, the permissions, the trusted workspaces,
/// telemetry — and what a session needs of those goes on its line as a
/// session-only `--settings` instead (ADR-0011), never into this file.
const AGY_CARRIED: [&str; 3] = ["modelProvider", "customModelsConfig", "gcp"];

/// The file agy reads its MCP servers from, inside `~/.gemini`: the global
/// configuration its own documentation names, keyed `mcpServers`.
const AGY_MCP: &str = "config/mcp_config.json";

/// The file agy reads as its global rules, inside `~/.gemini`.
///
/// **`GEMINI.md` at the top of `~/.gemini`, beside the two directories rather
/// than inside `config/`.** agy 1.4.12's own `rules.md` documents only the
/// directory rules a Worktree's `GEMINI.md` or `AGENTS.md` are, walked up from
/// where it runs; the binary names `/.gemini/GEMINI.md` and `/.gemini/AGENTS.md`
/// as the global pair, which is the Antigravity family's own place for a
/// global rule. One of the two, and the first of them, written alone. Proved
/// on a signed-in agy 1.4.12: a rule written here alone reached the model,
/// which answered from it without reading a file.
const AGY_INSTRUCTIONS: &str = "GEMINI.md";

/// The memory agy keeps, inside `~/.gemini`: the record of each conversation,
/// what a conversation leaves behind it, and the database of summaries that
/// finds a conversation again — the three of them as one, since the record
/// is what `--conversation <id>` resumes from and the database is what names
/// it.
///
/// Read off agy 1.4.12, which makes all three at every start.
const AGY_MEMORY: [&str; 2] = ["antigravity-cli/conversations", "antigravity-cli/brain"];

/// And the database of the three, which is a file rather than a directory.
///
/// **In write-ahead-log mode**: a run leaves `conversation_summaries.db-wal`
/// and `-shm` beside it, and a database joined apart from those writes its log
/// into the root, which is emptied as the next session starts. So the two
/// siblings are joined with it — see [`AGY_SUMMARIES_JOINED`] — and each is
/// made in the account first, empty, where it is missing: SQLite reads an
/// empty log as one with nothing in it, and an empty index as one to build.
const AGY_SUMMARIES: &str = "antigravity-cli/conversation_summaries.db";

/// The database and its two siblings, which is what is joined of it.
///
/// **None of it on a Mac.** A join there is a symlink, and agy 1.4.12 will not
/// open its database through one: measured on cat.local, it says *unable to
/// open database file*, takes the link for a corrupt database, removes it and
/// makes one of its own in the root. So on a Mac the database is the root's,
/// made fresh by each session, and the Transcript finds the conversation in it
/// there — see `transcript::agy_index`. The record and the brain directory are
/// still joined, which is all `--conversation <id>` resumes from; what the
/// account's own index misses is the row of a session Verkstead ran, which agy
/// writes for itself the next time the human resumes that conversation.
const AGY_SUMMARIES_JOINED: &[&str] = if cfg!(target_os = "macos") {
    &[]
} else {
    &[
        AGY_SUMMARIES,
        "antigravity-cli/conversation_summaries.db-wal",
        "antigravity-cli/conversation_summaries.db-shm",
    ]
};

/// Where agy records that the account has been through its first run, inside
/// `~/.gemini`, and what a root writes there to say it has.
///
/// **A signed-in account's first TUI session parks on two screens** before it
/// reads anything: a colour-scheme picker, and then the terms of service with
/// the data-use opt-in under them. Read off agy 1.4.12 freshly signed in: what
/// getting past them changes is this file, from `false` to `true`, and nothing
/// else — the choice of colours left at its default writes nothing, and the
/// opt-in is not written to the account at all. A fresh account given only
/// this file starts at its composer with the Brief submitted.
///
/// Written rather than joined, as the settings beside it are, and written into
/// every root rather than only a fresh one's: a root is built fresh each time,
/// and agy keeps the file under `cache/`, so the account's own may be gone
/// whatever the account has seen. The telemetry the second screen offers is
/// left where agy's default leaves it, as ADR-0011 has it.
const AGY_ONBOARDED: &str = "antigravity-cli/cache/onboarding.json";
const AGY_ONBOARDED_AS: &str = "{\"onboardingComplete\":true}\n";

/// The file agy falls to for its login where its keyring is unreachable,
/// inside `~/.gemini`.
///
/// **Read off agy 1.4.12 signing in with no session bus**, which is what a
/// sandbox is: its log says *Using file-based token storage because no D-Bus
/// session bus detected*, and the token lands here as JSON — the OAuth token
/// with its refresh token, and the account's address — readable by its owner
/// alone. Nothing about it has to be asked for: the fallback is agy's own.
///
/// **Written in place**, opened for writing and truncated rather than renamed
/// over, so a bind of it on Linux takes the write the way a Codex login's does.
const AGY_LOGIN: &str = "antigravity-cli/antigravity-oauth-token";

/// Of the account's `.claude.json`, the key its MCP servers are under: at the top
/// level, and again under each `projects` entry.
///
/// **Never the account's own, and never written back.** Those are the human's
/// servers, the same leak as plugins — and a key a copy never had is not a key
/// a session removed.
///
/// **What a copy holds under it is Verkstead's own**, one entry per server the
/// Conversation attached that the settings still declare — see [`config`]. The
/// write-back is unchanged by that: the key is neither written nor removed at
/// either level, so a server Verkstead put in the copy reaches the account no
/// more than the human's reached the session.
const MCP_SERVERS: &str = "mcpServers";

/// What an entry Verkstead writes under it says about a transport.
///
/// Read off Claude Code 2.1.268, which refuses a `url` with no `type` beside
/// it. HTTP is the only transport a declaration can be — there is no command
/// and no arguments on the settings page, and stdio was turned down in the
/// grilling this was settled in, see ADR-0021 — so the value is a constant
/// rather than anything read.
const HTTP: &str = "http";

/// And the key its URL is under.
const URL: &str = "url";

/// And the key the transport is under.
const TYPE: &str = "type";

/// And the key the headers a server is spoken to with are under: the names the
/// declaration carries, each with the value `secrets.yaml` keeps for it.
///
/// Written only where there are any, so that a Conversation whose servers want
/// none builds the entry it built before there were headers at all.
///
/// **The values are in the root in the clear**, which is the limit of the
/// secrecy and was said out loud in the grilling: a header value is kept from
/// the page and the wire rather than from the agent, which can read its own
/// configuration whatever this file did — see ADR-0021. What keeps it is the
/// root, which is no more readable than the login beside it.
///
/// **Four of the five harnesses spell it this way** — Claude Code here, Grok
/// Build in its `config.toml`, OpenCode in its `opencode.json` and the
/// Antigravity CLI in its `mcp_config.json`. Codex alone
/// spells it something else, which is the whole of what its form differs in:
/// see [`CODEX_HEADERS`].
const HEADERS: &str = "headers";

/// Of a Codex or a Grok Build `config.toml`, the table the Conversation's
/// servers are written under: one sub-table apiece, `[mcp_servers.<name>]`,
/// holding the URL it is reached at and the headers it is spoken to with.
///
/// **The account's own key of the same name is still left out**, which is
/// [`MCP_SERVERS`]'s rule said about these two files: it is in neither
/// [`CODEX_CARRIED`] nor [`GROK_CARRIED`], so what a root holds under this is
/// Verkstead's own and nothing else.
///
/// The two harnesses agree on the spelling — read off codex 0.155.1 and grok
/// 1.0.34 — so the difference between their forms is the header key alone.
const MCP_SERVERS_TOML: &str = "mcp_servers";

/// What Codex calls the headers of a streamable-HTTP server, inside that table.
///
/// Read off codex 0.155.1, whose server configuration takes `http_headers` and
/// nothing else for a header typed once — and **proved on the wire**, against a
/// server that recorded what it received: `initialize`, `tools/list` and
/// `tools/call` each arrive carrying them.
///
/// **And nothing is said about approvals**, which was the other thing to find
/// out: codex has a per-server `default_tools_approval_mode`, and a session
/// launched the way Verkstead launches one — `--dangerously-bypass-approvals-
/// and-sandbox`, which is *YOLO mode* on its own header — called an attached
/// server's tool with no prompt and the key absent. A key that changes nothing
/// is a key not written.
const CODEX_HEADERS: &str = "http_headers";

/// Of an OpenCode `opencode.json`, the key the Conversation's servers are
/// written under, [`OPENCODE_MCP_SERVERS`] inside it.
///
/// **The account's own key of the same name is still left out**, for
/// [`MCP_SERVERS_TOML`]'s reason: it is not [`OPENCODE_CARRIED`].
const OPENCODE_MCP: &str = "mcp";

/// And inside it, the key the servers are entries of, one apiece:
/// `mcp.servers.<name>`, which is opencode 2's own shape.
///
/// **Read off opencode 2.3.0, which writes this itself.** `opencode mcp add
/// --url <url> --header <name>=<value> <name>` wrote
/// `{"mcp": {"servers": {"<name>": {"type": "remote", "url": …, "headers":
/// …}}}}`, its schema's `Config.MCP` is `{timeout, servers}`, and what the
/// session reads is `config.mcp.servers`.
///
/// The 1.x shape — an entry straight under `mcp` — is still read, by the same
/// normaliser [`OPENCODE_CARRIED`] describes: a key under `mcp` that is
/// neither `servers` nor `timeout` is taken as a legacy entry and moved in
/// beside these. So what is already on the record still launches, and a new
/// one is written the way opencode writes it.
const OPENCODE_MCP_SERVERS: &str = "servers";

/// What an entry under it says about a transport: OpenCode's own word for the
/// one transport a declaration can be, read off opencode 2.3.0, whose
/// `McpRemoteConfig` is this `type` beside the `url`, the `headers`, the
/// [`OAUTH`] and the [`CODEMODE`] below. [`HTTP`] is Claude's word for the same
/// thing.
const REMOTE: &str = "remote";

/// And the key that says which model a session runs, which is the one thing a
/// written configuration here says that the launch line used to.
///
/// **opencode 2 takes no model on its line at all**: the TUI rejects both `-m`
/// and `--model` — driven against 2.3.0, which printed its help and exited —
/// and the `mini` subcommand that does take `--model` has no `--auto`, which is
/// the approvals bypass the whole launch stands on. So the model is a key of
/// this file instead.
///
/// The value is the `provider/model` string the Pairing names, written whole:
/// 2.3.0's own schema takes the key as exactly that pattern, and
/// `opencode debug config` read one written here back as the provider and the
/// model it splits into. A model the account cannot reach is *silently*
/// dropped for the newest one available rather than refused, which is accepted:
/// what the Screen draws names the model that is really running, and the human
/// reads it there.
const OPENCODE_MODEL: &str = "model";

/// And the key that turns OpenCode's OAuth auto-detection off, which is written
/// `false`.
///
/// A declaration authenticates by header, and a session has no browser to
/// finish a login in. Left to itself, opencode treats a server that answers
/// `401` as one to register an OAuth client with — so the session would be
/// waiting on a redirect that cannot arrive rather than reporting a server it
/// could not reach. opencode 2.3.0's own schema still gives this key for
/// exactly that, in the same words it gave in 1.18.31: *set to false to
/// disable OAuth auto-detection*.
const OAUTH: &str = "oauth";

/// And the key that keeps a server's tools named after the server, which is
/// written `false`.
///
/// **The names a Conversation's skills write down hang on this.** A skill
/// addresses an OpenCode session's tools as `<server>_<tool>` — see
/// [`crate::skills::tools_named`] — and opencode 2 names them that way only
/// with this key off. Its default is on, which puts the server behind *Code
/// Mode* instead: the session is given one `execute` tool that takes
/// JavaScript, and the same tool is reached inside it as
/// `tools.<server>.<tool>()`, a name no skill can say.
///
/// Measured against opencode 2.3.0, the same server twice over, against a
/// session that recorded what it was asked: with the key absent the session
/// called `execute {"code": "return await tools.verkstead.ping()"}`, and with
/// it `false` it called `verkstead_ping`. Both reached the server and both
/// answered; only the second answers to the name.
const CODEMODE: &str = "codemode";

/// Of the account's `.claude.json`, the key its per-path entries are under.
const PROJECTS_CONFIG: &str = "projects";

/// Of the account's `.claude.json`, the key the signed-in account's profile is
/// under — what says the account is signed in.
const OAUTH_ACCOUNT: &str = "oauthAccount";

/// And of that profile, the keys that name the human, which a copy never
/// carries: the email, the two names and the organization's name.
///
/// **Probed against Claude Code 2.1.283**, with a copy missing each of them in
/// turn and all four together: every one launched, said it was signed in and
/// ran a turn. What that version does next is fetch the profile again and
/// write the email and the organization's name back into the copy, the names
/// staying out — so the strip keeps the two names away from a session, and
/// the other two only until its first turn. See ADR-0025's *What was reviewed
/// and left*.
///
/// What is left — the account's uuid, its billing and its limits — names an
/// account rather than a person.
const NAMING: [&str; 4] = [
    "emailAddress",
    "displayName",
    "fullName",
    "organizationName",
];

/// What a `projects` entry says to have the trust dialog answered.
const TRUSTED: &str = "hasTrustDialogAccepted";

/// How long an entry's name is before Claude cuts it and puts a hash on the end.
const LONGEST: usize = 200;

/// What a session is given of its account: the account's own directory, which
/// harness's root it is, and whether its memory is shared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Root {
    /// The account's own directory, which the Profile names: `~/.claude`,
    /// `~/.codex`, `~/.grok`, or the home an OpenCode account is kept in.
    account: PathBuf,

    /// Which harness's allowlist this is.
    harness: Allowlist,

    /// Whether the memory store is joined at all: the Profile's memory switch —
    /// see [`Root::remembering`].
    memory: bool,
}

/// Which harness a root is for, and what that harness's allowlist is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Allowlist {
    /// Claude Code: `.credentials.json` linked, two entries under `projects/`
    /// as its memory, and a `settings.json` written.
    Claude {
        /// The `projects/` entry of the Repo's main checkout, which holds
        /// Claude's memory of the Repo.
        repo: String,

        /// And the Worktree's, where the session's transcript is written — the
        /// same name as `repo` where the session works in the main checkout
        /// itself.
        ///
        /// **Two names rather than the joined list**, because the two are two
        /// different things wherever the machine at the other end of a link is
        /// concerned: the memory sync carries each to the entry *that* machine
        /// names for the same thing, and a list with the repeat already taken
        /// out would have nothing left to say which was which — see
        /// [`Root::synced`]. What is joined is [`Root::entries`], which is
        /// these two with a repeat taken out.
        worktree: String,

        /// The same two paths as `.claude.json` keys its `projects` entries:
        /// the plain path, with forward slashes on Windows. One where the two
        /// are the same path.
        trusted: Vec<String>,
    },

    /// Codex: `auth.json` linked, `sessions/` and `memories/` as its memory,
    /// and a `config.toml` written — see [`CODEX_MEMORY`].
    Codex,

    /// Grok Build: `auth.json` linked, `sessions/` and `memory/` as its memory,
    /// and a `config.toml` written — see [`GROK_MEMORY`].
    Grok,

    /// OpenCode: its data directory as its memory, joined whole, or built with
    /// `auth.json` alone linked into it — see [`OPENCODE_DATA`]. And its config
    /// directory built, with an `opencode.json` written.
    OpenCode,

    /// The Antigravity CLI: its conversations, `brain/` and summaries database
    /// as its memory, joined as one, and a `settings.json` written, with the
    /// MCP servers in `config/mcp_config.json` — see [`AGY_MEMORY`].
    Agy,
}

impl Root {
    /// The Claude root for a session in `worktree`, whose Repo's common git
    /// directory is `git_dir`, logged in as the account at `account`.
    ///
    /// **Each path as Claude will read it inside**, because the name is the
    /// path's. The main checkout is what Claude reads back out of the
    /// Worktree's own `.git` file, which git writes resolved — the same answer
    /// git gave for `git_dir`. The Worktree is the directory Claude was started
    /// in, as the machine reports it: resolved on a Mac and on Windows, where a
    /// session starts in the host's own path, and as stored on Linux, where a
    /// bind makes the Worktree at the path it was stored under and nothing on
    /// the way to it is a link.
    ///
    /// **And plain**, because resolving a path on Windows writes `\\?\` in
    /// front of it, and Claude names an entry from the path it was started in,
    /// which has no such prefix — see [`super::plainly`].
    pub(crate) fn claude(
        platform: Platform,
        account: &Path,
        git_dir: &Path,
        worktree: &Path,
    ) -> Root {
        let worktree = as_started_in(platform, worktree);

        let mut named = Vec::new();
        let mut trusted = Vec::new();

        for path in [main_checkout(git_dir), worktree] {
            let plain = super::plainly(&path);

            named.push(entry_named(&plain));

            let key = match platform {
                Platform::Windows => plain.to_string_lossy().replace('\\', "/"),
                Platform::Linux | Platform::MacOs => plain.to_string_lossy().into_owned(),
            };

            if !trusted.contains(&key) {
                trusted.push(key);
            }
        }

        let [repo, worktree] = named
            .try_into()
            .expect("one name apiece, and there are two paths");

        Root {
            account: account.to_owned(),
            harness: Allowlist::Claude {
                repo,
                worktree,
                trusted,
            },
            memory: true,
        }
    }

    /// The Codex root for a session logged in as the account at `account`.
    ///
    /// Nothing about the Worktree is in it: Codex keeps one `sessions/` for
    /// every directory it runs in, and its trust is said on the launch line.
    pub(crate) fn codex(account: &Path) -> Root {
        Root {
            account: account.to_owned(),
            harness: Allowlist::Codex,
            memory: true,
        }
    }

    /// The Grok Build root for a session logged in as the account at `account`.
    ///
    /// Nothing about the Worktree is in it, for Codex's reason: grok keeps one
    /// `sessions/` and one `memory/` for every directory it runs in.
    pub(crate) fn grok(account: &Path) -> Root {
        Root {
            account: account.to_owned(),
            harness: Allowlist::Grok,
            memory: true,
        }
    }

    /// The OpenCode root for a session logged in as the account whose home is
    /// `account`.
    ///
    /// Nothing about the Worktree is in it, for Codex's reason: opencode keeps
    /// one database for every directory it runs in.
    pub(crate) fn opencode(account: &Path) -> Root {
        Root {
            account: account.to_owned(),
            harness: Allowlist::OpenCode,
            memory: true,
        }
    }

    /// The Antigravity CLI root for a session logged in as the account at
    /// `account`.
    ///
    /// Nothing about the Worktree is in it, for Codex's reason: agy keeps one
    /// `conversations/` for every directory it runs in, and its trust is said
    /// on the launch line.
    pub(crate) fn agy(account: &Path) -> Root {
        Root {
            account: account.to_owned(),
            harness: Allowlist::Agy,
            memory: true,
        }
    }

    /// The same root, sharing the account's memory or not.
    ///
    /// **On**, which is what every constructor above makes: the
    /// memory store is made in the account and joined, so memory a session
    /// writes is the account's and its transcript is in the account's store.
    ///
    /// **Off**: nothing of the account's store is made or joined. Each of its
    /// directories is a directory of the root's own, empty as the session
    /// starts, and the harness writes the session's memory and transcript there
    /// — see [`Root::unshared_in`]. The login and the written configuration are
    /// the same either way.
    pub(crate) fn remembering(self, memory: bool) -> Root {
        Root { memory, ..self }
    }

    /// What this root is called among a Conversation's roots, which is what a
    /// launch into it is registered under — see [`super::sharing`].
    pub(crate) fn named(&self) -> &'static str {
        match self.harness {
            Allowlist::Claude { .. } => super::CLAUDE_DIR_INSIDE_HOME,
            Allowlist::Codex => super::CODEX_INSIDE_HOME,
            Allowlist::Grok => super::GROK_INSIDE_HOME,
            Allowlist::OpenCode => "opencode",
            Allowlist::Agy => super::AGY_INSIDE_HOME,
        }
    }

    /// Where the account's directory lands inside HOME, which is what every
    /// path of the account's is under there: `.claude`, `.codex` or `.grok`,
    /// and HOME itself for OpenCode, whose account is a home.
    fn landing(&self) -> &'static Path {
        Path::new(match self.harness {
            Allowlist::Claude { .. } | Allowlist::Codex | Allowlist::Grok | Allowlist::Agy => {
                self.named()
            }
            Allowlist::OpenCode => "",
        })
    }

    /// The directories of Verkstead's own this root is made of, each said from
    /// HOME. Each is emptied and made on the host as a session starts, in the
    /// Conversation's own directory, and is put at the same path inside.
    ///
    /// One for Claude, Codex, Grok Build and the Antigravity CLI: the account's
    /// directory, the last with two of its own inside it — see
    /// [`Root::furnished_in`]. Two for
    /// OpenCode where memory is not shared: its config directory and its data
    /// directory. And the config directory alone where memory is shared, the
    /// data directory then being the account's, joined whole.
    pub(crate) fn built(&self) -> Vec<&'static str> {
        match (&self.harness, self.memory) {
            (Allowlist::Claude { .. } | Allowlist::Codex | Allowlist::Grok | Allowlist::Agy, _) => {
                vec![self.named()]
            }
            (Allowlist::OpenCode, true) => vec![OPENCODE_CONFIG],
            (Allowlist::OpenCode, false) => vec![OPENCODE_CONFIG, OPENCODE_DATA],
        }
    }

    /// The directories inside a root built in the Conversation's own directory
    /// at `built` that are made empty in it as it is built, for what is written
    /// there and joined there to be put in: an Antigravity CLI root's two — see
    /// [`AGY_CLI`] — with the `cache/` inside the first that holds
    /// [`AGY_ONBOARDED`], and none for any other, whose files are written straight
    /// into a directory [`Root::built`] already names.
    pub(crate) fn furnished_in(&self, built: &Path) -> Vec<PathBuf> {
        let root = built.join(self.landing());

        match self.harness {
            Allowlist::Agy => vec![
                root.join(AGY_CLI),
                root.join(AGY_CUSTOMISATION),
                root.join(AGY_ONBOARDED).parent().unwrap().to_owned(),
            ],
            Allowlist::Claude { .. } | Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode => {
                Vec::new()
            }
        }
    }

    /// Where the directory of `projects/` entries is in a Claude root at `root`.
    pub(crate) fn projects_in(root: &Path) -> PathBuf {
        root.join(PROJECTS)
    }

    /// Where a Codex root at `root` keeps its rollouts, and a Grok Build root its
    /// sessions.
    pub(crate) fn sessions_in(root: &Path) -> PathBuf {
        root.join(SESSIONS)
    }

    /// The account's own directory.
    pub(crate) fn account(&self) -> &Path {
        &self.account
    }

    /// The account's login file, whether or not there is one.
    pub(crate) fn credentials(&self) -> PathBuf {
        self.account.join(self.login())
    }

    /// Where the login file is in this root, under the HOME at `home`: the
    /// Conversation's own directory on the host, or HOME inside.
    pub(crate) fn credentials_in(&self, home: &Path) -> PathBuf {
        home.join(self.landing()).join(self.login())
    }

    /// The login file `account` keeps, where a session is given it as a file
    /// of its own, whether or not the file is there.
    ///
    /// `None` for an OpenCode account, whose login is no file at all: with
    /// memory shared it is in the data directory joined whole, and with memory
    /// off it is lent into a store of the root's own — see [`Root::login_alone`]
    /// and [`crate::opencode::lent`]. **So the memory switch says nothing here
    /// any more**, and the argument that carried it is gone: the one harness it
    /// ever decided anything for is the one with no file either way.
    pub(crate) fn login_of(account: &crate::store::Account) -> Option<PathBuf> {
        match account {
            crate::store::Account::OpenCode { .. } => None,
            account => Some(login_at(account)),
        }
    }

    /// Whether the login is joined as a file of its own. It always is, except
    /// in an OpenCode root, on either memory switch: opencode 2 keeps its
    /// credentials in its store, so there is no file to join, none to copy and
    /// none to hand back. With memory shared the store is the account's and
    /// whatever a session does to the login is done to the account; with memory
    /// off the store is the root's own and the login crosses by
    /// `auth export` / `auth import` — see [`crate::opencode`].
    pub(crate) fn login_alone(&self) -> bool {
        !matches!(self.harness, Allowlist::OpenCode)
    }

    /// Whether the account's login has to be **lent** into this root and taken
    /// back out of it, which is an OpenCode root sharing no memory and no other.
    ///
    /// The store in such a root is its own and starts empty, so the credentials
    /// in the account's store have to be put in it — by `auth export` and
    /// `auth import`, the pair being the door opencode offers and the only one
    /// that survives the schema moving (see [`crate::opencode`]). A root sharing
    /// its memory has the account's store itself, credentials and all, so there
    /// is nothing to lend and nothing to take back; and every other harness
    /// keeps its login in a file, which is joined.
    ///
    /// **And lending has nothing to do with whether the account is this
    /// device's.** A Profile bound elsewhere runs from a mirror of its account,
    /// and this is asked of that mirror exactly as it is asked of a local
    /// account — which is what makes a login made inside a session reach the
    /// mirror the next session under that Profile runs from.
    pub(crate) fn lends_a_login(&self) -> bool {
        matches!(self.harness, Harness::OpenCode) && !self.memory
    }

    /// Where the login is, inside the account's directory — the store itself
    /// for OpenCode, which keeps no file of its own.
    fn login(&self) -> &'static str {
        match self.harness {
            Allowlist::Claude { .. } => CREDENTIALS,
            Allowlist::Codex | Allowlist::Grok => AUTH,
            Allowlist::OpenCode => OPENCODE_STORE,
            Allowlist::Agy => AGY_LOGIN,
        }
    }

    /// The configuration files a root is given: where each goes in a root built
    /// in the Conversation's own directory at `built`, and what it holds. Each
    /// is Verkstead's own, written as each session starts, and neither joined
    /// nor written back.
    ///
    /// Read off the account's own file as it is at this moment, so a key the
    /// human changes reaches the next session. Claude's is a `settings.json` —
    /// see [`settings`]. Codex's and Grok Build's is a `config.toml` — see
    /// [`toml_carrying`]. OpenCode's is an `opencode.json` — see
    /// [`opencode_config`]. The Antigravity CLI's is a `settings.json` — see
    /// [`agy_settings`] — and, where the Conversation attached any, an
    /// `mcp_config.json` beside it holding the servers — see [`agy_servers`].
    ///
    /// **And `servers` is where the other three harnesses are launched with the
    /// Conversation's MCP servers**, one entry apiece in the form that harness
    /// reads — which is what a Claude root's `.claude.json` copy carries
    /// instead, there being no such file for the other three. Empty is the
    /// ordinary Conversation and the file this wrote before there were any.
    ///
    /// A Claude root takes none of it here: its servers go in the copy rather
    /// than in the settings beside it — see [`Root::config`].
    ///
    /// **And `model` is where an OpenCode session is told which model to run**,
    /// this being the one harness whose written configuration says so: opencode
    /// 2 takes no model on its launch line, so the Pairing's is a key of its
    /// file — see [`opencode_config`]. Every other harness's file is the same
    /// whatever is passed, and `None` is a Pairing naming no model or a
    /// Profile's login, which runs none.
    ///
    /// Blocking: one read, or two for OpenCode.
    pub(crate) fn written(
        &self,
        built: &Path,
        servers: &[AttachedServer],
        model: Option<&str>,
    ) -> Vec<(PathBuf, Vec<u8>)> {
        let root = built.join(self.landing());

        let written = match self.harness {
            Allowlist::Claude { .. } => (
                root.join(SETTINGS),
                settings(std::fs::read(self.account.join(SETTINGS)).ok().as_deref()),
            ),
            Allowlist::Codex => (
                root.join(CODEX_CONFIG),
                toml_carrying(
                    std::fs::read_to_string(self.account.join(CODEX_CONFIG))
                        .ok()
                        .as_deref(),
                    &CODEX_CARRIED,
                    servers,
                    CODEX_HEADERS,
                ),
            ),
            Allowlist::Grok => (
                root.join(GROK_CONFIG),
                toml_carrying(
                    std::fs::read_to_string(self.account.join(GROK_CONFIG))
                        .ok()
                        .as_deref(),
                    &GROK_CARRIED,
                    servers,
                    HEADERS,
                ),
            ),
            Allowlist::OpenCode => {
                let config = Path::new(OPENCODE_CONFIG);

                (
                    root.join(config).join(OPENCODE_CONFIGS[0]),
                    opencode_config(
                        OPENCODE_CONFIGS.map(|file| {
                            std::fs::read_to_string(self.account.join(config).join(file)).ok()
                        }),
                        servers,
                        model,
                    ),
                )
            }
            Allowlist::Agy => {
                let settings = (
                    root.join(AGY_SETTINGS),
                    agy_settings(
                        std::fs::read(self.account.join(AGY_SETTINGS))
                            .ok()
                            .as_deref(),
                    ),
                );

                let onboarded = (root.join(AGY_ONBOARDED), AGY_ONBOARDED_AS.into());

                return match servers.is_empty() {
                    true => vec![settings, onboarded],
                    false => vec![
                        settings,
                        (root.join(AGY_MCP), agy_servers(servers)),
                        onboarded,
                    ],
                };
            }
        };

        vec![written]
    }

    /// The global instructions file a root is given: where it goes in a root
    /// built in the Conversation's own directory at `built`, and what it
    /// holds. `None` where there is no text to give.
    ///
    /// **The settings page's one text, verbatim.** No heading over it and no
    /// line saying where it came from: what the human typed is what the
    /// harness reads. It stands where the account's own global instructions
    /// file would have been, which a root carries none of — see this module's
    /// allowlist.
    ///
    /// Each harness names its own, and each is inside a directory the root
    /// already builds: `.claude/CLAUDE.md` for Claude, `.codex/AGENTS.md` for
    /// Codex, `.grok/AGENTS.md` for Grok Build, and the config directory's
    /// `AGENTS.md` for OpenCode, and `.gemini/GEMINI.md` for the Antigravity
    /// CLI — see [`AGY_INSTRUCTIONS`].
    ///
    /// **Written rather than joined**, exactly as the configuration file
    /// beside it is: it is Verkstead's own file, it is never the account's,
    /// and nothing of it is written back. Read off the settings at the moment
    /// the root is built, so a text saved on the settings page reaches the
    /// next session and a running one keeps what it started with.
    ///
    /// **A text of nothing is no file at all**, so a root then holds what it
    /// held before there was such a setting. Which text is nothing is the
    /// settings file's own answer — see [`crate::settings::Config`], where a
    /// text of only whitespace has already become none.
    ///
    /// The Repo's own `CLAUDE.md` or `AGENTS.md` is in the Worktree, is the
    /// Repo's, and is untouched by this: each harness reads both, this one
    /// above it.
    pub(crate) fn instructed(&self, built: &Path, text: &str) -> Option<(PathBuf, Vec<u8>)> {
        if text.is_empty() {
            return None;
        }

        let root = built.join(self.landing());

        let path = match self.harness {
            Allowlist::Claude { .. } => root.join(CLAUDE_INSTRUCTIONS),
            Allowlist::Codex | Allowlist::Grok => root.join(AGENTS),
            Allowlist::OpenCode => root.join(OPENCODE_CONFIG).join(AGENTS),
            Allowlist::Agy => root.join(AGY_INSTRUCTIONS),
        };

        Some((path, text.as_bytes().to_vec()))
    }

    /// Whether a session on `platform` is given a copy of the login rather
    /// than a link to it: a Grok Build root on Linux, and no other.
    ///
    /// **Grok saves its login by renaming a file over it, and nothing else.**
    /// Read off grok 1.0.13: a save writes a temporary file beside `auth.json`
    /// and renames it over the top, and falls back to writing in place only
    /// when the disk is full. A bind refuses the rename — `grok logout` inside
    /// bubblewrap over a bound `auth.json` fails with *Resource busy* — so a
    /// session given one could never save a login or a refreshed token. Claude
    /// falls back to writing in place whenever the rename is refused, and Codex
    /// writes in place to begin with, so a bind serves both of them.
    ///
    /// **A copy, merged back as the session ends**, the way Claude's
    /// `.claude.json` is — see [`merged_back`]. The top-level keys of Grok's
    /// `auth.json` are its login scopes, so a scope the session refreshed goes
    /// back and one it did not touch stays as the account has it, whatever the
    /// human's own `grok` wrote there meanwhile. On a Mac and on Windows the
    /// rename replaces the link instead, which is handed back as it ends — see
    /// [`super::closing`].
    pub(crate) fn login_copied(&self, platform: Platform) -> bool {
        matches!(
            (&self.harness, platform),
            (Allowlist::Grok, Platform::Linux)
        )
    }

    /// The `.claude.json` a Claude session is given: a copy of the account's own
    /// at `config_file` as it is at this moment, with its MCP servers taken out,
    /// the Repo and the Worktree trusted, and `servers` written in their place —
    /// see [`config`].
    ///
    /// Copied rather than linked, so what is seeded is written into the copy
    /// and not into the account. What the session changes goes back as it ends
    /// — see [`merged_back`].
    ///
    /// `servers` is what the Conversation attached, each as its name, its URL
    /// and the headers it is spoken to with, and empty is the ordinary
    /// Conversation — see [`crate::settings::Config::attached_among`].
    ///
    /// Blocking: one read.
    pub(crate) fn config(&self, config_file: &Path, servers: &[AttachedServer]) -> Vec<u8> {
        let trusted = match &self.harness {
            Allowlist::Claude { trusted, .. } => trusted.as_slice(),
            Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode | Allowlist::Agy => &[],
        };

        config(std::fs::read(config_file).ok().as_deref(), trusted, servers)
    }

    /// Make each directory of the memory store in the account where it is not
    /// there yet.
    ///
    /// **Made in the account rather than in the root**, because what is written
    /// under one is the account's: memory a later session reads, and the
    /// transcript Verkstead follows. A directory that is not there is the
    /// ordinary case — a Repo nobody has run Claude in yet, a Codex account
    /// that has never written a memory — and a join of nothing is a session
    /// that will not start.
    ///
    /// **Nothing at all where memory is off**: nothing is joined, so nothing of
    /// the account's is written to make a join of.
    ///
    /// **A file of it is made empty** rather than as a directory: the Antigravity
    /// CLI's summaries database and its two siblings — see [`AGY_SUMMARIES`].
    /// One already there is left exactly as it is.
    ///
    /// Blocking.
    pub(crate) fn made_in_account(&self) -> io::Result<()> {
        let files = self.joined_files();

        for store in self.joined_store() {
            let path = self.account.join(&store);

            if files.contains(&store) {
                if let Some(holding) = path.parent() {
                    std::fs::create_dir_all(holding)?;
                }

                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)?;
            } else {
                std::fs::create_dir_all(path)?;
            }
        }

        Ok(())
    }

    /// Everything joined into a root a session finds in the HOME at `inside`:
    /// each as the account's own path and the path a session finds it at.
    ///
    /// The login first, and only where the account has one. A join of a file
    /// that is not there is nothing on a Mac, a hard link that fails on Windows
    /// and a bind that will not start on Linux — so a root for an account with
    /// no file has none, and the file a session logs in and writes is handed
    /// back as it ends instead. See [`super::Sandbox::command`].
    ///
    /// Blocking: one `stat`.
    pub(crate) fn joined(&self, inside: &Path) -> Vec<(PathBuf, PathBuf)> {
        let mut joined = Vec::new();

        let credentials = self.credentials();

        if self.login_alone() && credentials.is_file() {
            joined.push((credentials, self.credentials_in(inside)));
        }

        for store in self.joined_store() {
            joined.push((
                self.account.join(&store),
                inside.join(self.landing()).join(&store),
            ));
        }

        joined
    }

    /// The directories inside a root built in the Conversation's own directory
    /// at `built` that are its own and made empty as it is built: the memory
    /// store's, where memory is not shared, and none where it is.
    ///
    /// Claude's is the whole of `projects/`, the entries being named inside it
    /// as the session writes them. Codex's are `sessions/` and `memories/`, and
    /// Grok Build's `sessions/` and `memory/`. OpenCode's is none: its data
    /// directory is then one of the root's own directories already — see
    /// [`Root::built`].
    pub(crate) fn unshared_in(&self, built: &Path) -> Vec<PathBuf> {
        if self.memory {
            return Vec::new();
        }

        let root = built.join(self.landing());

        match self.harness {
            Allowlist::Claude { .. } => vec![Root::projects_in(&root)],
            Allowlist::Codex => CODEX_MEMORY.iter().map(|store| root.join(store)).collect(),
            Allowlist::Grok => GROK_MEMORY.iter().map(|store| root.join(store)).collect(),
            Allowlist::OpenCode => Vec::new(),
            // The two directories, and not the database: agy makes its own
            // where there is none, and a database of nothing is no file.
            Allowlist::Agy => AGY_MEMORY.iter().map(|store| root.join(store)).collect(),
        }
    }

    /// The memory store joined from the account, each as a path relative to
    /// the account's directory: all of it where memory is shared, and none of
    /// it where it is not.
    fn joined_store(&self) -> Vec<PathBuf> {
        if !self.memory {
            return Vec::new();
        }

        match &self.harness {
            Allowlist::Claude { .. } => self
                .entries()
                .into_iter()
                .map(|entry| Path::new(PROJECTS).join(entry))
                .collect(),
            Allowlist::Codex => CODEX_MEMORY.iter().map(PathBuf::from).collect(),
            Allowlist::Grok => GROK_MEMORY.iter().map(PathBuf::from).collect(),
            Allowlist::OpenCode => vec![PathBuf::from(OPENCODE_DATA)],
            Allowlist::Agy => AGY_MEMORY
                .iter()
                .chain(AGY_SUMMARIES_JOINED)
                .map(PathBuf::from)
                .collect(),
        }
    }

    /// Which of [`Root::joined_store`] are files rather than directories: the
    /// Antigravity CLI's summaries database and its two siblings, and nothing
    /// of any other harness's.
    fn joined_files(&self) -> Vec<PathBuf> {
        match self.harness {
            Allowlist::Agy => AGY_SUMMARIES_JOINED.iter().map(PathBuf::from).collect(),
            Allowlist::Claude { .. } | Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode => {
                Vec::new()
            }
        }
    }

    /// The `projects/` entries a Claude root joins, in the order they are said
    /// and with a repeat taken out: the Repo's main checkout's first, which
    /// holds Claude's memory of the Repo, and the Worktree's after it, where
    /// the session's transcript is written. One where the session is working in
    /// the main checkout itself.
    ///
    /// None for every other harness, none of which keys its store by the
    /// directory a session runs in.
    fn entries(&self) -> Vec<&str> {
        match &self.harness {
            Allowlist::Claude { repo, worktree, .. } if repo == worktree => vec![repo],
            Allowlist::Claude { repo, worktree, .. } => vec![repo, worktree],
            Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode | Allowlist::Agy => Vec::new(),
        }
    }

    /// The **parts of the memory store** a session that runs from a copy syncs, each
    /// said from the account's directory as *this* machine names it — see
    /// [`Part`] and [`crate::mirroring::memory`].
    ///
    /// **A label apiece, and each machine names its own path for it.** Which
    /// directory holds Claude's memory of this Repo is a different name on
    /// every machine, the name being the path's; so what crosses the link is
    /// the label and the files under it, and the device that writes them down
    /// joins them onto the path *it* names. Which is the whole of the path
    /// rewrite, done twice rather than sent: a name computed any way but the
    /// harness's own is a second entry rather than the same memory.
    ///
    /// **The unit is the smallest one each harness's store has**, because only
    /// one of the four keys its store by path:
    ///
    /// - **Claude** — the two entries a root already names, one for the Repo and
    ///   one for the Worktree.
    /// - **Codex** — the memory files whole, and out of the one flat directory
    ///   of rollouts the ones this Conversation's sessions wrote, which is what
    ///   `worktree` picks out: the store is filed by date and holds every
    ///   repository the human has ever worked in, and none of the rest of it is
    ///   this Repo's anything.
    /// - **Grok Build** — the same, its sessions picked out by the ids Verkstead
    ///   named them with, which is what its store files a session's directory
    ///   under. Not `session_search.sqlite` at the top of it, which is the
    ///   human's index of the whole store: a copy of a mirror's partial one
    ///   written over it on the bound device would be a search that had lost the rest.
    /// - **OpenCode** — the one database Verkstead pins every session it runs
    ///   onto, and the two siblings SQLite keeps beside it: the store runs in
    ///   write-ahead-log mode, and a database carried mid-session without its
    ///   `-wal` and `-shm` lands at whatever state was last folded into it —
    ///   measured on 2.3.0 as a store two messages behind, saying nothing.
    ///   Not the data directory whole, which on
    ///   opencode 2.3.0 also holds whatever other channel of opencode the host
    ///   has installed and three things of this machine's own, each left off
    ///   deliberately: `log/`, which records every run's command line and so the
    ///   Brief with it; `snapshot/`, a git repository per directory, keyed by the
    ///   absolute path and borrowing that directory's own object store through
    ///   `objects/info/alternates`, so a copy of one on another device points at
    ///   nothing; and `shell/`, keyed the same way. What `snapshot/` is *for* —
    ///   undoing an edit — is git's job in the Worktree here anyway. See
    ///   [`super::OPENCODE_DB_FILE`] and [`super::OPENCODE_DATA_INSIDE_HOME`].
    ///
    ///   **And this is the one harness whose unit is not this Repo's.** opencode
    ///   keeps a row per session in that one database rather than a directory
    ///   per working directory, so the sessions of every repository the human
    ///   has run it in are inside the file, and the file is the smallest thing
    ///   there is to carry. Narrowing further means reading and writing rows of
    ///   a schema that is opencode's own and moves between releases — which is
    ///   the dependency [`crate::records`] deliberately does not take, it being
    ///   allowed to stop reading where this would have to keep writing. So what
    ///   crosses is narrower than it was and is still the whole store, and the
    ///   bound in [`crate::mirroring::memory::MOST_A_STORE_IS`] is what stands
    ///   in front of a big one.
    /// - **Antigravity CLI** — Grok's rule twice over, by the ids agy gave this
    ///   Conversation's sessions (see [`crate::transcript`]): the one database
    ///   per conversation under `conversations/`, and the conversation's own
    ///   directory under `brain/`, where its Transcript is. Not the summaries
    ///   database beside them, for the reason Grok's index stays: it is the
    ///   human's list of every conversation, and agy 1.4.12 resumes one it has no
    ///   row for, writing the row as it does.
    ///
    /// **Nothing at all where the memory switch is off**, which is the reading
    /// [`Root::joined_store`] makes of the same switch: a session that runs from a
    /// copy starts on an empty store exactly as it does where the Profile is bound,
    /// and neither direction carries anything.
    ///
    /// `worktree` is the name this Conversation's Worktree directory carries —
    /// the stem both machines name theirs with — and `sessions` is every session
    /// id Verkstead has given this Conversation. Each is what one harness's
    /// store is asked by, and nothing to the other three.
    pub(crate) fn synced(&self, worktree: Option<&str>, sessions: &[String]) -> Vec<Part> {
        if !self.memory {
            return Vec::new();
        }

        let part = |label: &'static str, inside: PathBuf, whose: Whose| Part {
            label,
            inside,
            whose,
        };

        match &self.harness {
            Allowlist::Claude {
                repo,
                worktree: written,
                ..
            } => vec![
                part(REPO, Path::new(PROJECTS).join(repo), Whose::Everything),
                part(
                    WORKTREE,
                    Path::new(PROJECTS).join(written),
                    Whose::Everything,
                ),
            ],

            Allowlist::Codex => vec![
                part(MEMORY, PathBuf::from(CODEX_MEMORY[1]), Whose::Everything),
                part(
                    SESSIONS_PART,
                    PathBuf::from(SESSIONS),
                    Whose::Naming(worktree.unwrap_or_default().to_owned()),
                ),
            ],

            Allowlist::Grok => vec![
                part(MEMORY, PathBuf::from(GROK_MEMORY[1]), Whose::Everything),
                part(
                    SESSIONS_PART,
                    PathBuf::from(SESSIONS),
                    Whose::Called(sessions.to_vec()),
                ),
            ],

            Allowlist::OpenCode => vec![part(
                DATA,
                PathBuf::from(OPENCODE_DATA),
                Whose::Database(super::OPENCODE_DB_FILE),
            )],

            // The record `--conversation` resumes from and the brain directory
            // the Transcript is followed in, each picked out by the ids agy
            // gave this Conversation's sessions. Not the summaries database,
            // which is the human's index of every conversation they have had:
            // agy 1.4.12 resumes a conversation that has no row in it and
            // writes the row itself.
            Allowlist::Agy => vec![
                part(
                    CONVERSATIONS,
                    PathBuf::from(AGY_MEMORY[0]),
                    Whose::Databases(sessions.to_vec()),
                ),
                part(
                    BRAIN,
                    PathBuf::from(AGY_MEMORY[1]),
                    Whose::Called(sessions.to_vec()),
                ),
            ],
        }
    }
}

/// What a part of a memory store is called on the link, which is the one thing
/// about it both machines hold to: each of them names a path of its own for it.
///
/// Spelled out rather than taken off the path, for the reason the account
/// mirror's allowlist is a list rather than whatever arrived: a device that
/// wrote down a name the other end chose would be writing wherever that end
/// said.
pub(crate) const REPO: &str = "repo";
pub(crate) const WORKTREE: &str = "worktree";
pub(crate) const SESSIONS_PART: &str = "sessions";
pub(crate) const MEMORY: &str = "memory";
pub(crate) const DATA: &str = "data";
pub(crate) const CONVERSATIONS: &str = "conversations";
pub(crate) const BRAIN: &str = "brain";

/// One part of a memory store, as the device it is on names it.
///
/// See [`Root::synced`], which is the list of them per harness, and
/// [`crate::mirroring::memory`], which carries what is under each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    /// What it is called on the link — [`REPO`] and the four beside it.
    pub(crate) label: &'static str,

    /// And where it is inside the account's own directory on this machine.
    pub(crate) inside: PathBuf,

    /// And which of the files under it are this Conversation's.
    pub(crate) whose: Whose,
}

/// Which files under a part of a store this Conversation's sync carries.
///
/// **A rule rather than a list**, because the two ends apply it to two different
/// stores: the device the Profile is bound on picks out what this Conversation
/// left there and the device running from a copy picks out what it is about to
/// send back, and each of them is looking at files the other has never seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Whose {
    /// Every file under it. What a part keyed by this Repo or this Worktree
    /// holds is this Conversation's by construction — and so is what an
    /// account's memory files hold, which is the account's rather than any
    /// Repo's and belongs on whichever machine the session is running on.
    Everything,

    /// The rollouts whose session was working in a Worktree of this name: the
    /// rule for the one store filed by date rather than by anything a
    /// Conversation could look itself up under.
    ///
    /// **The name rather than the path**, because the path is a different one on
    /// every machine and the name is the same on all of them — the Worktree
    /// directory is named for the Repo and the branch, and that is what makes it
    /// this Conversation's on both ends.
    Naming(String),

    /// And the session directories called one of these, which is what the store
    /// that files a session under the id Verkstead gave it is asked by.
    Called(Vec<String>),

    /// The database of this name directly under the part, and the two siblings
    /// SQLite keeps beside it — `-wal` and `-shm` — and nothing else there.
    ///
    /// **The one store that is a file rather than a tree.** opencode keeps a
    /// database per account, in write-ahead-log mode, and Verkstead pins the name
    /// every session it runs writes into it under — see
    /// [`super::OPENCODE_DB_FILE`]. So the three go together or the store comes
    /// up on the machine they land on at whatever state was last folded into
    /// the file — older, and silent about it — and nothing else in that
    /// directory goes at all: another channel's store is another channel's, and the logs,
    /// the snapshots and the shell history are this machine's — see
    /// [`Root::synced`], which says why each is left where it is.
    ///
    /// **And the login goes with the database rather than beside it**, this
    /// being a store whose `credential` rows are the account's login on the 2.x
    /// line. Which is the one thing here that is not narrower than it reads:
    /// see [`login_inside`].
    ///
    /// A sibling that is not there is nothing to carry rather than a failure,
    /// which is either a database whose log has been folded back into it or —
    /// on opencode 2.3.0, measured — an account whose last session has exited.
    Database(&'static str),

    /// And a database apiece directly under the part, `<id>.db` for each of
    /// these ids, with the two siblings SQLite keeps beside each.
    ///
    /// The Antigravity CLI's record of a conversation: agy 1.4.12 keeps one
    /// SQLite file per conversation under `conversations/`, named for the id it
    /// gave the conversation, and that file is what `--conversation` resumes.
    Databases(Vec<String>),
}

/// Where an account keeps its login, whatever else is true of it.
///
/// **The path rather than the file**, and asked of the account rather than of a
/// root: the login is the one file of an account a session genuinely changes, so
/// it is named in three places that are not a launch — the mirror a session that
/// runs from a copy is given, the write-back that puts what the session left
/// into the account on the device it was fetched from, and the reading that says
/// an account has no login to lend at all. See [`crate::mirroring::account`] and
/// [`login_inside`].
///
/// [`Root::login_of`] is the same path where a session is given the file as one of
/// its own, which is every root but an OpenCode one — opencode 2 keeps its
/// credentials in the store this names, so nothing of a session's is a file
/// there, and this is still where the login is.
///
/// **So for an OpenCode account this is the store**, and reading it means a
/// query rather than a `stat` — see [`crate::opencode::holds_a_login`], which
/// is what asks it, and [`OPENCODE_STORE`].
pub(crate) fn login_at(account: &crate::store::Account) -> PathBuf {
    match account {
        crate::store::Account::Claude { claude_dir, .. } => claude_dir.join(CREDENTIALS),
        crate::store::Account::Codex { home } | crate::store::Account::Grok { home } => {
            home.join(AUTH)
        }
        crate::store::Account::OpenCode { home } => home.join(OPENCODE_STORE),
        crate::store::Account::Agy { home } => home.join(AGY_LOGIN),
    }
}

/// And where a **mirror** of an account of `agent_type` keeps its login, said from
/// the home the mirror is — which is the first path of [`mirrored_of`].
///
/// What both ends of the write-back hold to: the device running from a copy reads
/// the login off its mirror at this path, and the device it was fetched from
/// writes what arrives into its own account's own — see [`login_at`], which is the
/// same file said of a real account.
///
/// **`None` for OpenCode, whose mirror carries no login.** A login there is
/// rows in a store, and a store is not a file a mirror can carry: it is the
/// memory channel's, whole and with its write-ahead-log siblings, and a login
/// may not ride on memory — memory is optional, capped and newest-whole. So an
/// OpenCode mirror holds its configuration alone — see [`mirrored_of`] — and
/// nothing of a login crosses *this* channel: a session that logs in gives its
/// login to the mirror it ran from, where the next session under that Profile
/// finds it, and the device the account is bound on is told nothing about the
/// account channel.
///
/// **But the memory channel carries the store, and the store holds the rows.**
/// A Profile sharing its memory syncs `opencode.db` whole — see
/// [`Root::synced`] — and on the 2.x line a login is rows inside that file, so
/// the credentials ride the memory carry as a side effect. Which is within one
/// **Account**: its own store moving between its own sessions and its own
/// devices, under a Profile the human bound and a switch the human turned on,
/// and not an account's credentials reaching another account. So nothing blocks
/// it, and no version gate stands in front of a transfer or a mirror.
///
/// What it is not is the channel anything *relies* on. Memory is optional,
/// capped and newest-whole, so a session whose Profile shares none, or whose
/// store was left behind for being too big, has no login from it at all — and
/// that is exactly the session [`crate::opencode::lent`] exists for. The
/// `auth export` / `auth import` pair is the door; this is a thing to know
/// about the one that is not.
pub(crate) fn login_inside(agent_type: crate::store::AgentType) -> Option<PathBuf> {
    match agent_type {
        crate::store::AgentType::OpenCode => None,
        agent_type => Some(login_at(&super::kept_in(agent_type, Path::new("")))),
    }
}

/// Every path a **mirror** of an account of `agent_type` holds, each said from
/// the home an account of that harness is kept in.
///
/// **The allowlist a root is made of, and nothing else of an account.** A device
/// launching under a Profile whose account is on another machine keeps a mirror
/// of that account under its own Data Directory and builds the root out of it
/// exactly as it builds one out of a local account — so what a mirror holds is
/// what a root is made *from*: the login, and the file the written configuration
/// is composed from. Everything this module leaves out of a root is left out of a
/// mirror too, plugins and hooks and every other repository's transcripts with
/// it; and the memory store is not here, being joined rather than composed and
/// synced entry by entry on its own terms.
///
/// **The paths, whether or not the account has the file.** What is at each of
/// them is [`mirrored`]'s answer; this is the list both ends hold to — the device
/// that reads an account into one, and the device that writes one down and takes
/// away whatever did not arrive.
///
/// Said from the home rather than from the account's own directory, because that
/// is the shape a mirror is made in: a directory of this device's own with the
/// harness's account inside it, which is what [`super::kept_in`] builds and what
/// a root is then built out of.
pub(crate) fn mirrored_of(agent_type: crate::store::AgentType) -> Vec<PathBuf> {
    // The login first, by the one name both ends of the write-back hold to — see
    // [`login_inside`] — and the configuration after it. OpenCode has no such
    // name and its arm says so, carrying its configuration alone.
    let login = login_inside(agent_type);

    match agent_type {
        crate::store::AgentType::Claude => {
            let claude = Path::new(super::CLAUDE_DIR_INSIDE_HOME);

            vec![
                login.expect("Claude keeps its login in a file"),
                claude.join(SETTINGS),
                PathBuf::from(super::CLAUDE_CONFIG_INSIDE_HOME),
            ]
        }

        crate::store::AgentType::Codex => {
            vec![
                login.expect("Codex keeps its login in a file"),
                Path::new(super::CODEX_INSIDE_HOME).join(CODEX_CONFIG),
            ]
        }

        crate::store::AgentType::Grok => {
            vec![
                login.expect("Grok Build keeps its login in a file"),
                Path::new(super::GROK_INSIDE_HOME).join(GROK_CONFIG),
            ]
        }

        // The configuration alone: opencode 2 keeps its login in the store,
        // which no mirror carries — see [`login_inside`]. And one file is the
        // whole of it rather than the start of a list, re-read off a real
        // 2.3.0: opencode writes nothing of its own into that directory, so
        // everything beside this file in a human's is the human's — see
        // [`OPENCODE_CONFIG`].
        crate::store::AgentType::OpenCode => {
            vec![Path::new(OPENCODE_CONFIG).join(OPENCODE_CONFIGS[0])]
        }

        crate::store::AgentType::Agy => {
            vec![
                login.expect("the Antigravity CLI falls to a file for its login"),
                Path::new(super::AGY_INSIDE_HOME).join(AGY_SETTINGS),
            ]
        }
    }
}

/// And what a mirror of `account` holds at each of them, read off the account as
/// it is at this moment: each path of [`mirrored_of`], and the bytes to write
/// there or nothing where the account has no such file.
///
/// **The login travels as it is.** It is the one file a session genuinely
/// changes, and what the harness wrote is what the harness has to be given back
/// — so nothing is read out of it, nothing is composed, and an account with no
/// login file answers nothing rather than an empty one. That absence is the
/// answer, and it is what takes a login off a mirror that was holding one.
///
/// **The configuration travels composed**, exactly as [`Root::written`] composes
/// it: the account's own settings file carries how the human works — hooks,
/// plugins, permissions, a status line — and none of that is a session's, so what
/// crosses the link is the allowlist's worth of it and no more. Composing it
/// twice changes nothing: the file a mirror holds is one this wrote, and reading
/// the same keys out of it again answers the same file.
///
/// **And Claude's `.claude.json` travels without its `projects`**, along with the
/// MCP servers a root's copy never carries either. Those entries are every
/// repository the human has run claude in — their paths, their history and what
/// they were last asked — and none of it is this session's; a root seeds the
/// trust it needs for the Repo and the Worktree it is about to run in, on the
/// device it is running on. What is left is what says the account is signed in,
/// with what names the human taken out of it — see [`NAMING`].
///
/// Blocking: one read per path.
pub(crate) fn mirrored(account: &crate::store::Account) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let read = |path: PathBuf| std::fs::read(path).ok();
    let text = |path: PathBuf| std::fs::read_to_string(path).ok();

    let composed = match account {
        crate::store::Account::Claude {
            claude_dir,
            config_file,
        } => vec![
            read(claude_dir.join(CREDENTIALS)),
            Some(settings(read(claude_dir.join(SETTINGS)).as_deref())),
            Some(mirrored_config(read(config_file.clone()).as_deref())),
        ],

        crate::store::Account::Codex { home } => vec![
            read(home.join(AUTH)),
            Some(toml_carrying(
                text(home.join(CODEX_CONFIG)).as_deref(),
                &CODEX_CARRIED,
                &[],
                CODEX_HEADERS,
            )),
        ],

        crate::store::Account::Grok { home } => vec![
            read(home.join(AUTH)),
            Some(toml_carrying(
                text(home.join(GROK_CONFIG)).as_deref(),
                &GROK_CARRIED,
                &[],
                HEADERS,
            )),
        ],

        // The configuration alone, there being no login file to read: see
        // [`login_inside`].
        crate::store::Account::OpenCode { home } => vec![Some(opencode_config(
            OPENCODE_CONFIGS.map(|file| text(home.join(OPENCODE_CONFIG).join(file))),
            &[],
            None,
        ))],

        crate::store::Account::Agy { home } => vec![
            read(home.join(AGY_LOGIN)),
            Some(agy_settings(read(home.join(AGY_SETTINGS)).as_deref())),
        ],
    };

    mirrored_of(account.agent_type())
        .into_iter()
        .zip(composed)
        .collect()
}

/// The `.claude.json` a mirror of an account holds: the account's own with its
/// MCP servers, its `projects` entries and what names the human in its
/// `oauthAccount` taken out — the last for [`NAMING`]'s reason.
///
/// [`config`]'s counterpart for a file that is about to cross a link rather than
/// go into a root: the servers come out for that one's reason — they are the
/// human's own, and the same leak plugins would be — and the entries come out
/// because they are every repository the human has run claude in. The trust a
/// session needs is seeded into the root's copy afterwards, against the paths on
/// the machine the session runs on, so nothing about the directories of the
/// device it is bound on is of any use to it.
///
/// An account whose file is not there, or does not read as a JSON object, is a
/// mirror holding an empty one — which is what a root built from it would be
/// given anyway.
fn mirrored_config(account: Option<&[u8]>) -> Vec<u8> {
    let mut copy = match account.and_then(|bytes| serde_json::from_slice(bytes).ok()) {
        Some(serde_json::Value::Object(own)) => own,
        _ => Object::new(),
    };

    copy.remove(MCP_SERVERS);
    copy.remove(PROJECTS_CONFIG);
    unnamed(&mut copy);

    written(&serde_json::Value::Object(copy))
}

/// Take what names the human out of a copy's `oauthAccount` — see [`NAMING`].
/// A copy with no profile, or one that is not an object, is left as it is.
fn unnamed(copy: &mut Object) {
    if let Some(serde_json::Value::Object(profile)) = copy.get_mut(OAUTH_ACCOUNT) {
        for key in NAMING {
            profile.remove(key);
        }
    }
}

/// The `opencode.json` an OpenCode root is given, out of the account's own
/// `opencode.json` and `opencode.jsonc`, in that order, where there are any to
/// read.
///
/// The account's [`OPENCODE_CARRIED`] keys and nothing else, each under the
/// name the account wrote it under. A later file's providers are merged over an
/// earlier one's, the way opencode merges its files. A file with comments or
/// trailing commas is read the way opencode reads it — see [`uncommented`]. An
/// account with neither file, or none that reads as a JSON object, is given a
/// file with no provider in it.
///
/// **And the Conversation's servers under [`OPENCODE_MCP`] and
/// [`OPENCODE_MCP_SERVERS`]**, one entry apiece:
/// `{"type": "remote", "url": …, "oauth": false, "codemode": false}`, with the
/// headers it is spoken to with beside them where it has any. The account's own
/// `mcp` is not among what is carried, so what a session finds under that key
/// is the Conversation's and nothing else. A Conversation with none attached is
/// no key at all, which is the file as it was written before there were any.
///
/// **And no `permissions` key.** That is where opencode 2 takes approvals — an
/// ordered array of action, resource and effect rules over an allow-everything
/// base — and the file written for a 1.x session carried nothing of the kind to
/// port into it. The one approvals bypass is `--auto` on the launch line, which
/// is ADR-0011's decision; measured against opencode 2.3.0, a session launched
/// `--auto` against a file with no such key called an attached server's tool
/// with no prompt in front of it. A key that changes nothing is a key not
/// written, which is what [`CODEX_HEADERS`] says about codex's.
///
/// **And `model` under [`OPENCODE_MODEL`]**, which is where this backend is
/// told what to run: `None` is no key at all, which is a Pairing naming no
/// model and a login running none, and opencode then picks for itself. The
/// account's own `model` is not among what is carried either, so what a session
/// finds under that key is the Pairing's and nothing else — the model a session
/// runs is the Pairing's half of the choice, not whatever the human last left
/// in a file.
fn opencode_config(
    account: [Option<String>; 2],
    servers: &[AttachedServer],
    model: Option<&str>,
) -> Vec<u8> {
    let mut written = Object::new();

    for text in account.iter().flatten() {
        let Ok(serde_json::Value::Object(own)) = serde_json::from_str(&uncommented(text)) else {
            continue;
        };

        for carried in OPENCODE_CARRIED {
            if let Some(provider) = own.get(carried) {
                match written.get_mut(carried) {
                    Some(kept) => merged_over(kept, provider),
                    None => {
                        written.insert(carried.to_owned(), provider.clone());
                    }
                }
            }
        }
    }

    if let Some(model) = model {
        written.insert(OPENCODE_MODEL.to_owned(), model.into());
    }

    if !servers.is_empty() {
        let mut ours = Object::new();

        for server in servers {
            let mut entry = serde_json::json!({
                TYPE: REMOTE,
                URL: server.url(),
                OAUTH: false,
                CODEMODE: false,
            });

            if !server.headers().is_empty() {
                entry[HEADERS] = serde_json::Value::Object(sent(server));
            }

            ours.insert(server.name().to_owned(), entry);
        }

        written.insert(
            OPENCODE_MCP.to_owned(),
            serde_json::json!({ OPENCODE_MCP_SERVERS: serde_json::Value::Object(ours) }),
        );
    }

    self::written(&serde_json::Value::Object(written))
}

/// The headers `server` is spoken to with, as a JSON object: the names its
/// declaration carries, each with the value `secrets.yaml` keeps for it.
///
/// One place for the two roots written as JSON to say the same thing — the
/// Claude copy and OpenCode's file. A harness that differs here differs in
/// what it calls the key rather than in the object under it, which is why that
/// is the part each of them says for itself.
fn sent(server: &AttachedServer) -> Object {
    server
        .headers()
        .iter()
        .map(|(header, value)| (header.clone(), value.as_str().into()))
        .collect()
}

/// `over` merged into `into`: objects key by key, all the way down, and
/// anything else replaced whole.
fn merged_over(into: &mut serde_json::Value, over: &serde_json::Value) {
    match (into, over) {
        (serde_json::Value::Object(into), serde_json::Value::Object(over)) => {
            for (key, value) in over {
                match into.get_mut(key) {
                    Some(kept) => merged_over(kept, value),
                    None => {
                        into.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (into, over) => *into = over.clone(),
    }
}

/// JSON with comments, as plain JSON: every `//` and `/* */` comment outside a
/// string taken out, and then every comma with only a closing bracket after it.
///
/// That is the whole of what JSONC adds to JSON, and how opencode reads its
/// `opencode.jsonc`. What is inside a string is kept as it is, escapes and all.
fn uncommented(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' => {
                plain.push(c);
                in_string(&mut chars, &mut plain);
            }
            '/' if chars.peek() == Some(&'/') => while chars.next_if(|c| *c != '\n').is_some() {},
            '/' if chars.peek() == Some(&'*') => {
                chars.next();

                let mut last = '\0';

                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }

                    last = c;
                }

                plain.push(' ');
            }
            _ => plain.push(c),
        }
    }

    // And the trailing commas, now that no comment can be between one and the
    // bracket after it.
    let mut kept = String::with_capacity(plain.len());
    let mut chars = plain.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' => {
                kept.push(c);
                in_string(&mut chars, &mut kept);
            }
            ',' => {
                let after = chars.clone().find(|c| !c.is_whitespace());

                if !matches!(after, Some('}' | ']')) {
                    kept.push(c);
                }
            }
            _ => kept.push(c),
        }
    }

    kept
}

/// The rest of a JSON string whose opening quote has been read, copied from
/// `chars` onto `onto` up to and including its closing quote.
fn in_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, onto: &mut String) {
    while let Some(c) = chars.next() {
        onto.push(c);

        match c {
            '\\' => onto.extend(chars.next()),
            '"' => return,
            _ => {}
        }
    }
}

/// The `config.toml` a Codex or a Grok Build root is given, out of the
/// account's own where there is one to read.
///
/// The `carried` keys of the account's own, as they are there, and nothing
/// else — [`CODEX_CARRIED`] or [`GROK_CARRIED`]. A key written `table.key` is
/// that one key of the table, in a table of the same name. An account with no
/// such file, or one that does not read as TOML, is given an empty file: a
/// session on the vendor's own provider needs nothing said.
///
/// **And `servers` under [`MCP_SERVERS_TOML`]**, one `[mcp_servers.<name>]`
/// apiece holding the URL it is reached at, and the headers it is spoken to
/// with under `headers` where it has any. That key is the one thing the two
/// harnesses' forms differ in, which is why it is handed in rather than
/// chosen here — `http_headers` for Codex and `headers` for Grok Build, see
/// [`CODEX_HEADERS`].
///
/// A Conversation with none attached is no table at all, which is the file as
/// it was written before there were any.
fn toml_carrying(
    account: Option<&str>,
    carried: &[&str],
    servers: &[AttachedServer],
    headers: &str,
) -> Vec<u8> {
    let mut written = toml::Table::new();

    if let Some(own) = account.and_then(|text| text.parse::<toml::Table>().ok()) {
        for key in carried {
            match key.split_once('.') {
                None => {
                    if let Some(value) = own.get(*key) {
                        written.insert((*key).to_owned(), value.clone());
                    }
                }
                Some((table, inner)) => {
                    let Some(value) = own
                        .get(table)
                        .and_then(toml::Value::as_table)
                        .and_then(|own| own.get(inner))
                    else {
                        continue;
                    };

                    if let toml::Value::Table(kept) = written
                        .entry(table)
                        .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                    {
                        kept.insert(inner.to_owned(), value.clone());
                    }
                }
            }
        }
    }

    // And Verkstead's own servers under a table of their own. Written after
    // the carry rather than over it, for [`config`]'s reason: what the account
    // had cannot survive under a name the settings happen to share with it —
    // and this table is carried by neither allowlist, so there is nothing of
    // the account's here to survive.
    if !servers.is_empty() {
        let mut ours = toml::Table::new();

        for server in servers {
            let mut entry = toml::Table::new();
            entry.insert(URL.to_owned(), server.url().into());

            // Left out altogether where there are none, so a server that wants
            // no header is written the way it was before there were headers to
            // write.
            if !server.headers().is_empty() {
                let sent: toml::Table = server
                    .headers()
                    .iter()
                    .map(|(header, value)| (header.clone(), value.as_str().into()))
                    .collect();

                entry.insert(headers.to_owned(), toml::Value::Table(sent));
            }

            ours.insert(server.name().to_owned(), toml::Value::Table(entry));
        }

        written.insert(MCP_SERVERS_TOML.to_owned(), toml::Value::Table(ours));
    }

    toml::to_string(&written)
        .expect("a TOML table read off TOML writes as TOML")
        .into_bytes()
}

/// The settings a root is given, out of the account's own `settings.json` where
/// there is one to read.
///
/// **`skipDangerousModePermissionPrompt`**, which Claude Code 2.1.268 reads
/// from user settings. A session runs with its permissions bypassed and nobody
/// at its terminal, so a consent screen asking whether that is all right is a
/// session parked for ever — which is what a fresh account's first session was.
///
/// And the [`CARRIED`] keys of the account's own, as they are there. Nothing
/// else of it, and nothing at all of a file that is not a JSON object.
fn settings(account: Option<&[u8]>) -> Vec<u8> {
    let mut written = serde_json::Map::new();

    written.insert(
        "skipDangerousModePermissionPrompt".to_owned(),
        serde_json::Value::Bool(true),
    );

    if let Some(serde_json::Value::Object(own)) =
        account.and_then(|bytes| serde_json::from_slice(bytes).ok())
    {
        for key in CARRIED {
            if let Some(value) = own.get(key) {
                written.insert(key.to_owned(), value.clone());
            }
        }
    }

    self::written(&serde_json::Value::Object(written))
}

/// The `settings.json` an Antigravity CLI root is given, out of the account's
/// own where there is one to read: its [`AGY_CARRIED`] keys and nothing else.
///
/// An account with no such file, or one that does not read as a JSON object, is
/// given an empty object — which agy reads as every setting at its default.
fn agy_settings(account: Option<&[u8]>) -> Vec<u8> {
    let mut written = Object::new();

    if let Some(serde_json::Value::Object(own)) =
        account.and_then(|bytes| serde_json::from_slice(bytes).ok())
    {
        for key in AGY_CARRIED {
            if let Some(value) = own.get(key) {
                written.insert(key.to_owned(), value.clone());
            }
        }
    }

    self::written(&serde_json::Value::Object(written))
}

/// The `mcp_config.json` an Antigravity CLI root is given: the Conversation's
/// `servers` under [`MCP_SERVERS`], one entry apiece, in agy's own schema.
///
/// `{"url": …}`, with the headers it is spoken to with beside it where it has
/// any — agy 1.4.12's documentation gives `url` for a Streamable HTTP server,
/// which is the one transport a declaration can be, and its configuration
/// reads `headers` beside it. No `type`: agy tells the transport by which of
/// `url` and `command` an entry has. The account's own file is never read, so
/// what a session finds here is the Conversation's and nothing else.
fn agy_servers(servers: &[AttachedServer]) -> Vec<u8> {
    let mut ours = Object::new();

    for server in servers {
        let mut entry = serde_json::json!({ URL: server.url() });

        if !server.headers().is_empty() {
            entry[HEADERS] = serde_json::Value::Object(sent(server));
        }

        ours.insert(server.name().to_owned(), entry);
    }

    written(&serde_json::json!({ MCP_SERVERS: ours }))
}

/// A JSON object, as `serde_json` holds one.
type Object = serde_json::Map<String, serde_json::Value>;

/// The `.claude.json` a session is given, out of the account's own where there
/// is one to read.
///
/// **Without the account's `mcpServers`**, at the top level and under each
/// `projects` entry, **and without what names the human** in its
/// `oauthAccount` — see [`NAMING`].
///
/// **And with `servers` written under it instead**, one entry per MCP server
/// the Conversation attached that the settings still declare, each
/// `{"type": "http", "url": …}`: the transport is said because Claude Code
/// 2.1.268 refuses a `url` without it, and HTTP is the only one a declaration
/// can be. At the top level rather than under a `projects` entry, because it
/// is the session that was launched with them rather than a directory. A
/// Conversation with none attached is no key at all, which is the copy as it
/// was written before there were any.
///
/// **Nothing is checked first.** A URL nothing is listening at is a server the
/// harness reports as failed, and a session that carries on without it — where
/// a launch that reached out first would be one a Conversation could be held
/// up by. And every tool of a server is allowed: sessions run with permission
/// prompts off and there is no per-tool filter — see ADR-0021.
///
/// **With a `projects` entry for each of `trusted` saying
/// `hasTrustDialogAccepted`**, beside whatever the account's entry for that path
/// already says. Claude Code 2.1.268 asks about the Repo's main checkout first
/// and then each directory up from the one it was started in, so a session in
/// the Worktree is past the trust dialog, with nobody at its terminal to answer
/// it. Not `bypassPermissionsModeAccepted`: 2.1.268 moves that key out of this
/// file, and the settings a root is given already answer that consent — see
/// [`settings`].
///
/// An account whose file is not there, or does not read as a JSON object, is
/// given the seeding and nothing else.
fn config(account: Option<&[u8]>, trusted: &[String], servers: &[AttachedServer]) -> Vec<u8> {
    let mut copy = match account.and_then(|bytes| serde_json::from_slice(bytes).ok()) {
        Some(serde_json::Value::Object(own)) => own,
        _ => Object::new(),
    };

    copy.remove(MCP_SERVERS);
    unnamed(&mut copy);

    // Verkstead's own in their place, where the Conversation has any. Written
    // after the removal rather than over it, so that what the account had
    // cannot survive under a name the settings happen to share with it.
    if !servers.is_empty() {
        let mut ours = Object::new();

        for server in servers {
            let mut entry = serde_json::json!({ TYPE: HTTP, URL: server.url() });

            // And the headers it is spoken to with, where it has any: an API
            // key or a bearer token, which is the only authentication a
            // declaration has. Left out altogether otherwise, so that a server
            // that wants none is written the way it was before there were
            // headers to write.
            if !server.headers().is_empty() {
                entry[HEADERS] = serde_json::Value::Object(sent(server));
            }

            ours.insert(server.name().to_owned(), entry);
        }

        copy.insert(MCP_SERVERS.to_owned(), serde_json::Value::Object(ours));
    }

    let projects = object_at(&mut copy, PROJECTS_CONFIG);

    for entry in projects.values_mut() {
        if let serde_json::Value::Object(entry) = entry {
            entry.remove(MCP_SERVERS);
        }
    }

    for path in trusted {
        object_at(projects, path).insert(TRUSTED.to_owned(), serde_json::Value::Bool(true));
    }

    written(&serde_json::Value::Object(copy))
}

/// What a session changed in its copy of `.claude.json`, merged into the
/// account's own file at `account`. `baseline` is the copy as the account last
/// had it, and `copy` is where the session left it.
///
/// **And a Grok Build session's copy of `auth.json` on Linux**, by the same rule
/// — see [`Root::login_copied`]. Its top-level keys are login scopes, so a
/// scope is what is merged, and neither of the keys below is ever one of them.
///
/// **`baseline` is moved on to the copy as it was merged**, once the account
/// has it. A copy can be shared by more than one launch — see
/// [`super::sharing`] — and the second of them to end is to carry only what
/// changed after the first, rather than write the first one's changes again
/// over whatever the account has had since.
///
/// **A merge rather than a copy.** A copy is never one file with the account's,
/// so writing it back whole would overwrite the account at every session end.
/// Sessions run side by side, and the human runs their own `claude` besides, so
/// the last session to end would win over whatever the others wrote in the
/// meantime — and a copy with no `mcpServers` in it would take the human's
/// servers away.
///
/// So only what the session changed goes back: each top-level key, and each
/// `projects` entry, whose value in the copy is not what it was in `baseline`.
/// A key the session removed is removed. `mcpServers` is neither written nor
/// removed, at either level, and an entry written back keeps the account's own.
/// The trust the copy was seeded with reaches the account only in an entry the
/// session changed. And an `oauthAccount` written back keeps the account's own
/// of what names the human, where the session's has none — see [`NAMING`].
///
/// **Nothing is written where nothing differs**, so a session that changed
/// nothing leaves the account's file byte for byte as it was. Where something
/// does, the file is written beside the account's and renamed over it, with the
/// account's mode. Says whether it was written.
///
/// An account with no such file is given one. A copy the session took away, or
/// a file on either side that does not read as a JSON object, is an error:
/// nothing is written over a file this cannot read.
///
/// Blocking: three reads at most, and a write and a rename where anything
/// changed.
pub(crate) fn merged_back(account: &Path, copy: &Path, baseline: &mut Vec<u8>) -> io::Result<bool> {
    let read = std::fs::read(copy)?;

    let was = object(baseline, "the copy as it was given")?;
    let now = object(&read, "the session's copy")?;

    let own = match std::fs::read(account) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let mut merged = match &own {
        Some(bytes) => object(bytes, "the account's own")?,
        None => Object::new(),
    };

    if !merge(&was, &now, &mut merged) {
        *baseline = read;

        return Ok(false);
    }

    let mut beside = account.as_os_str().to_owned();
    beside.push(format!(".verkstead-{}", std::process::id()));
    let beside = PathBuf::from(beside);

    let replaced = std::fs::write(&beside, written(&serde_json::Value::Object(merged)))
        .and_then(|()| match own {
            Some(_) => std::fs::set_permissions(&beside, std::fs::metadata(account)?.permissions()),
            None => Ok(()),
        })
        .and_then(|()| std::fs::rename(&beside, account));

    if replaced.is_err() {
        let _ = std::fs::remove_file(&beside);
    } else {
        *baseline = read;
    }

    replaced.map(|()| true)
}

/// Into `account`, what differs between `baseline` and `now` — see
/// [`merged_back`] for the rule. Says whether anything did.
fn merge(baseline: &Object, now: &Object, account: &mut Object) -> bool {
    let mut changed = false;

    for key in keys(baseline, now) {
        if key == MCP_SERVERS || key == PROJECTS_CONFIG || baseline.get(key) == now.get(key) {
            continue;
        }

        changed = true;

        let mut value = now.get(key).cloned();

        // The names the copy was given without, kept as the account has them
        // where the session did not fetch them back: a copy that never had
        // them did not take them away.
        if key == OAUTH_ACCOUNT
            && let (Some(serde_json::Value::Object(profile)), Some(serde_json::Value::Object(own))) =
                (&mut value, account.get(key))
        {
            for name in NAMING {
                if let (false, Some(kept)) = (profile.contains_key(name), own.get(name)) {
                    profile.insert(name.to_owned(), kept.clone());
                }
            }
        }

        match value {
            Some(value) => account.insert(key.to_owned(), value),
            None => account.remove(key),
        };
    }

    let empty = Object::new();
    let entries = |config: &'_ Object| match config.get(PROJECTS_CONFIG) {
        Some(serde_json::Value::Object(projects)) => projects.clone(),
        _ => empty.clone(),
    };
    let (was, is) = (entries(baseline), entries(now));

    for path in keys(&was, &is) {
        if was.get(path) == is.get(path) {
            continue;
        }

        changed = true;

        // An entry taken away that the account has no `projects` for is
        // nothing to take away, and no reason to give it an empty one.
        if !is.contains_key(path) && !account.get(PROJECTS_CONFIG).is_some_and(|p| p.is_object()) {
            continue;
        }

        let projects = object_at(account, PROJECTS_CONFIG);

        // The account's own servers for this path, which the copy never had.
        let servers = projects
            .get(path)
            .and_then(|entry| entry.get(MCP_SERVERS))
            .cloned();

        let mut entry = is.get(path).cloned();

        if let Some(serde_json::Value::Object(entry)) = &mut entry {
            entry.remove(MCP_SERVERS);
        }

        if let Some(servers) = servers {
            let kept = entry.get_or_insert_with(|| serde_json::Value::Object(Object::new()));

            if let serde_json::Value::Object(kept) = kept {
                kept.insert(MCP_SERVERS.to_owned(), servers);
            }
        }

        match entry {
            Some(entry) => projects.insert(path.to_owned(), entry),
            None => projects.remove(path),
        };
    }

    changed
}

/// The object under `key` in `object`, made an empty one first where there is
/// nothing there or something that is not an object.
fn object_at<'a>(object: &'a mut Object, key: &str) -> &'a mut Object {
    let value = object
        .entry(key)
        .or_insert_with(|| serde_json::Value::Object(Object::new()));

    if !value.is_object() {
        *value = serde_json::Value::Object(Object::new());
    }

    value
        .as_object_mut()
        .expect("made an object just above where it was not one")
}

/// Every key of either object, once each.
fn keys<'a>(one: &'a Object, other: &'a Object) -> std::collections::BTreeSet<&'a str> {
    one.keys().chain(other.keys()).map(String::as_str).collect()
}

/// `bytes` as a JSON object, or an error saying `what` does not read as one.
fn object(bytes: &[u8], what: &str) -> io::Result<Object> {
    match serde_json::from_slice(bytes) {
        Ok(serde_json::Value::Object(object)) => Ok(object),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{what} is JSON but not an object"),
        )),
        Err(error) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{what} does not read as JSON: {error}"),
        )),
    }
}

/// `value` as a file: indented by two spaces, as Claude writes one, with a line
/// ending after it.
fn written(value: &serde_json::Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).expect("a JSON value writes as JSON");
    bytes.push(b'\n');

    bytes
}

/// `path` resolved, or `path` as it stands where it cannot be.
fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// The Repo's main checkout, out of its common git directory.
///
/// The directory holding it where it is called `.git`, and the directory itself
/// where it is not — a bare repository, which has no checkout to be beside.
/// That is Claude's own rule, read off 2.1.268: it follows the Worktree's
/// `.git` file to `commondir` and makes the same choice.
fn main_checkout(git_dir: &Path) -> PathBuf {
    match (git_dir.file_name(), git_dir.parent()) {
        (Some(name), Some(checkout)) if name == ".git" => checkout.to_owned(),
        _ => git_dir.to_owned(),
    }
}

/// The `projects/` entry a Claude session started in `worktree` reads and writes
/// its log under — the one of the two a root joins that is the Worktree's, named
/// exactly as [`Root::claude`] names it.
///
/// What a carried conversation's log is filed under before claude is told to
/// resume it — see [`crate::transcript::carried`] — because inside the sandbox
/// `projects/` holds this entry and the Repo's and nothing else, so a log under
/// any other entry is one the resume cannot see.
pub(crate) fn worktree_entry(platform: Platform, worktree: &Path) -> String {
    entry_named(&super::plainly(&as_started_in(platform, worktree)))
}

/// `parts` with the Worktree's part named off `entry` rather than off the stem —
/// **what the device holding the account answers the memory sync with**, where
/// the entry its own store keeps this Conversation's logs under is not the one
/// the stem names.
///
/// **The one place the two ends of the sync name a part differently on purpose.**
/// Which directory of `projects/` is this Worktree's is a different name on every
/// machine, so each end names its own and the label is all that crosses — and on
/// the device about to run the session that name is where claude will look, while
/// on the device holding the account it is wherever the logs of this Conversation
/// were last written. Ordinarily they are the same answer twice: the stem is the
/// Worktree directory's own name and both machines cut theirs under it. They come
/// apart when the branch was renamed after one of the two checkouts was cut, and
/// what the account holds is then under the entry for the other name — see
/// [`crate::transcript::entry_holding`], which is what asks the store, and
/// [`crate::peer::memory`], which is the end that answers.
///
/// Nothing at all for `None`, which is a store with nothing of this Conversation
/// in it; and nothing where the entry found is the Repo's own, which that part
/// carries already — a Worktree part naming the same directory would land one
/// entry's files under two of them, and a store holding one log twice is what the
/// filing has to undo.
pub(crate) fn under_the_entry(parts: Vec<Part>, entry: Option<&str>) -> Vec<Part> {
    let Some(inside) = entry.map(|entry| Path::new(PROJECTS).join(entry)) else {
        return parts;
    };

    if parts
        .iter()
        .any(|part| part.label == REPO && part.inside == inside)
    {
        return parts;
    }

    parts
        .into_iter()
        .map(|part| match part.label {
            WORKTREE => Part {
                inside: inside.clone(),
                ..part
            },
            _ => part,
        })
        .collect()
}

/// `worktree` as the directory Claude was started in reports it: resolved on a
/// Mac and on Windows, where a session starts in the host's own path, and as
/// stored on Linux, where a bind makes the Worktree at the path it was stored
/// under — see [`Root::claude`].
fn as_started_in(platform: Platform, worktree: &Path) -> PathBuf {
    match platform {
        Platform::Linux => worktree.to_owned(),
        Platform::MacOs | Platform::Windows => resolved(worktree),
    }
}

/// The name Claude gives the `projects/` entry for `path`.
///
/// Read off Claude Code 2.1.268. Every UTF-16 unit outside `[a-zA-Z0-9]` becomes
/// `-`, one for one — so a character outside the Basic Multilingual Plane is two
/// of them. A name longer than 200 units is cut to its first 200, then `-`, then
/// a hash of the path in base 36: `h = (h << 5) - h + unit` kept to 32 bits and
/// made positive, over the path as it was rather than as it was renamed.
///
/// The plain path, never a `\\?\` spelling: that is a different string, and so
/// a different entry.
pub(crate) fn entry_named(path: &Path) -> String {
    let units: Vec<u16> = path.to_string_lossy().encode_utf16().collect();

    let mut named: String = units
        .iter()
        .map(|unit| match char::from_u32(u32::from(*unit)) {
            Some(kept) if kept.is_ascii_alphanumeric() => kept,
            _ => '-',
        })
        .collect();

    if named.len() <= LONGEST {
        return named;
    }

    // Every character in `named` is one ASCII byte by now, so the byte length
    // is the unit length Claude cuts at.
    named.truncate(LONGEST);
    named.push('-');
    named.push_str(&base36(u64::from(hashed(&units).unsigned_abs())));

    named
}

/// Java's string hash over `units`, in 32 bits.
fn hashed(units: &[u16]) -> i32 {
    units.iter().fold(0i32, |hash, unit| {
        (hash << 5)
            .wrapping_sub(hash)
            .wrapping_add(i32::from(*unit))
    })
}

/// `number` in base 36, the digits lower-case, as JavaScript writes it.
fn base36(mut number: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

    if number == 0 {
        return "0".to_owned();
    }

    let mut digits = Vec::new();

    while number > 0 {
        digits.push(DIGITS[(number % 36) as usize]);
        number /= 36;
    }

    digits.reverse();

    String::from_utf8(digits).expect("base 36 digits are ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a root is written for a Conversation that attached no MCP server,
    /// which is most of them — and what every test here that is about
    /// something else hands in.
    const NONE: &[AttachedServer] = &[];

    /// And the model a root is written for where the test is about something
    /// else — or where the harness takes no model in its file at all, which is
    /// four of the five.
    const NO_MODEL: Option<&str> = None;

    /// A Claude root's `projects/` entries.
    fn entries(root: &Root) -> Vec<String> {
        match &root.harness {
            Allowlist::Claude { .. } => root.entries().into_iter().map(str::to_owned).collect(),
            Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode | Allowlist::Agy => {
                panic!("only a Claude root has `projects/` entries")
            }
        }
    }

    /// And the paths its `.claude.json` copy trusts.
    fn trusted(root: &Root) -> Vec<String> {
        match &root.harness {
            Allowlist::Claude { trusted, .. } => trusted.clone(),
            Allowlist::Codex | Allowlist::Grok | Allowlist::OpenCode | Allowlist::Agy => {
                panic!("only a Claude root has a `.claude.json` to trust in")
            }
        }
    }

    /// The name of the entry this very checkout's memory is under, which is
    /// the shape every entry has.
    #[test]
    fn an_entry_is_the_path_with_everything_but_letters_and_digits_as_dashes() {
        assert_eq!(
            entry_named(Path::new("/home/infi/src/verkstead")),
            "-home-infi-src-verkstead"
        );
        assert_eq!(
            entry_named(Path::new(
                "/var/lib/verkstead/worktrees/verkstead-built_roots.01"
            )),
            "-var-lib-verkstead-worktrees-verkstead-built-roots-01"
        );
    }

    /// The Worktree's entry, asked for on its own, is the one the root joins for
    /// it — which is what a carried log is filed under, so that the resume can
    /// see it from inside the sandbox.
    #[test]
    fn the_worktree_s_entry_on_its_own_is_the_one_the_root_joins() {
        let worktree = Path::new(r"\\?\C:\ProgramData\Verkstead\worktrees\verkstead-x");

        let root = Root::claude(
            Platform::Windows,
            Path::new(r"C:\Users\ada\.claude"),
            Path::new(r"\\?\C:\Users\ada\src\verkstead\.git"),
            worktree,
        );

        let named = worktree_entry(Platform::Windows, worktree);

        assert_eq!(named, "C--ProgramData-Verkstead-worktrees-verkstead-x");
        assert_eq!(entries(&root).last(), Some(&named));
    }

    /// One dash for each UTF-16 unit rather than for each character, which is
    /// what a JavaScript regular expression without the `u` flag replaces.
    #[test]
    fn a_character_outside_the_basic_plane_is_two_dashes() {
        assert_eq!(entry_named(Path::new("/tmp/é🦀")), "-tmp----");
    }

    /// A name longer than 200 is cut there, with the hash of the whole path on
    /// the end — the value here is what Claude Code 2.1.268 itself names it.
    #[test]
    fn a_path_longer_than_two_hundred_is_cut_and_hashed() {
        let path = format!("/{}", "a".repeat(250));

        let named = entry_named(Path::new(&path));

        assert_eq!(named.len(), 200 + 1 + "feo44x".len());
        assert_eq!(named, format!("-{}-feo44x", "a".repeat(199)));
    }

    /// The hash is made positive, including the one value whose negation does
    /// not fit in 32 bits.
    #[test]
    fn the_hash_is_javas_in_thirty_two_bits_and_written_positive() {
        let units: Vec<u16> = "hello".encode_utf16().collect();
        assert_eq!(hashed(&units), 99_162_322);

        let units: Vec<u16> = "polygenelubricants".encode_utf16().collect();
        assert_eq!(hashed(&units), i32::MIN);
        assert_eq!(base36(u64::from(i32::MIN.unsigned_abs())), "zik0zk");
    }

    #[test]
    fn a_main_checkout_is_the_directory_holding_its_git_directory() {
        assert_eq!(
            main_checkout(Path::new("/home/you/src/verkstead/.git")),
            Path::new("/home/you/src/verkstead")
        );
        assert_eq!(
            main_checkout(Path::new("/srv/git/verkstead.git")),
            Path::new("/srv/git/verkstead.git"),
            "and a bare repository is its own"
        );
    }

    fn read(bytes: &[u8]) -> serde_json::Value {
        serde_json::from_slice(bytes).unwrap()
    }

    /// An account with no settings of its own, or with some that do not read,
    /// is the account whose first session would otherwise park at the consent.
    #[test]
    fn the_bypass_key_is_written_whatever_the_account_has() {
        let bypass = serde_json::json!({ "skipDangerousModePermissionPrompt": true });

        assert_eq!(read(&settings(None)), bypass, "no settings.json at all");
        assert_eq!(
            read(&settings(Some(b"{ not json"))),
            bypass,
            "one that does not parse"
        );
        assert_eq!(
            read(&settings(Some(b"[1, 2]"))),
            bypass,
            "one that is not an object"
        );
        assert_eq!(
            read(&settings(Some(
                b"{\"skipDangerousModePermissionPrompt\": false}"
            ))),
            bypass,
            "and one that says otherwise is not asked"
        );
    }

    /// The two keys an API-key login needs come over as they are, and nothing
    /// else of the account's does.
    #[test]
    fn only_the_api_key_helper_and_the_environment_are_carried_over() {
        let account = serde_json::json!({
            "apiKeyHelper": "/usr/local/bin/print-key",
            "env": { "ANTHROPIC_BASE_URL": "https://proxy.example" },
            "hooks": { "Stop": [] },
            "enabledPlugins": { "the-humans@own": true },
            "permissions": { "allow": ["Bash"] },
            "statusLine": { "type": "command", "command": "true" },
        });

        assert_eq!(
            read(&settings(Some(account.to_string().as_bytes()))),
            serde_json::json!({
                "skipDangerousModePermissionPrompt": true,
                "apiKeyHelper": "/usr/local/bin/print-key",
                "env": { "ANTHROPIC_BASE_URL": "https://proxy.example" },
            })
        );
    }

    /// The copy keeps the account's own entry for a trusted path and adds the
    /// trust to it; a Windows path is keyed with forward slashes, as Claude
    /// keys one.
    #[test]
    fn the_copy_trusts_each_path_beside_what_its_entry_already_says() {
        let root = Root::claude(
            Platform::Windows,
            Path::new(r"C:\Users\ada\.claude"),
            Path::new(r"\\?\C:\Users\ada\src\verkstead"),
            Path::new(r"\\?\C:\ProgramData\Verkstead\worktrees\verkstead-x"),
        );

        assert_eq!(
            trusted(&root),
            [
                "C:/Users/ada/src/verkstead",
                "C:/ProgramData/Verkstead/worktrees/verkstead-x"
            ]
        );

        let account = serde_json::json!({
            "mcpServers": { "the-humans": {} },
            "projects": {
                "C:/Users/ada/src/verkstead": {
                    "allowedTools": ["Bash"],
                    "mcpServers": { "its-own": {} },
                },
            },
        });

        assert_eq!(
            read(&config(
                Some(account.to_string().as_bytes()),
                &trusted(&root),
                &[],
            )),
            serde_json::json!({
                "projects": {
                    "C:/Users/ada/src/verkstead": {
                        "allowedTools": ["Bash"],
                        "hasTrustDialogAccepted": true,
                    },
                    "C:/ProgramData/Verkstead/worktrees/verkstead-x": {
                        "hasTrustDialogAccepted": true,
                    },
                },
            })
        );
        assert_eq!(
            read(&config(Some(b"{ not json"), &trusted(&root)[..1], &[])),
            serde_json::json!({
                "projects": { "C:/Users/ada/src/verkstead": { "hasTrustDialogAccepted": true } },
            }),
            "and an account file that does not read gives the seeding alone"
        );
    }

    /// A server as a Conversation's attachment comes to one at a launch, with
    /// no headers on it — which is the ordinary declaration.
    fn attached(name: &str, url: &str) -> AttachedServer {
        AttachedServer::of(name, url, &[])
    }

    /// The copy holds one entry per server the Conversation attached, each with
    /// the transport Claude Code refuses a URL without — and the account's own
    /// are gone all the same, at the top level and under an entry.
    #[test]
    fn the_copy_holds_the_conversations_servers_and_none_of_the_accounts() {
        let account = serde_json::json!({
            "mcpServers": { "the-humans": {} },
            "projects": { "/repo": { "mcpServers": { "its-own": {} } } },
        });

        assert_eq!(
            read(&config(
                Some(account.to_string().as_bytes()),
                &["/repo".to_owned()],
                &[
                    attached("docs", "https://mcp.example.com/docs"),
                    attached("tickets", "https://mcp.example.com/tickets"),
                ],
            )),
            serde_json::json!({
                "mcpServers": {
                    "docs": { "type": "http", "url": "https://mcp.example.com/docs" },
                    "tickets": { "type": "http", "url": "https://mcp.example.com/tickets" },
                },
                "projects": { "/repo": { "hasTrustDialogAccepted": true } },
            })
        );
    }

    /// And the headers a server is spoken to with sit beside its URL, values and
    /// all: the harness has to send them, and it sends what this file says.
    #[test]
    fn a_servers_headers_are_written_beside_its_url() {
        assert_eq!(
            read(&config(
                None,
                &[],
                &[AttachedServer::of(
                    "docs",
                    "https://mcp.example.com/docs",
                    &[
                        ("Authorization", "Bearer sk-averysecretkey"),
                        ("X-Tenant", "verkstead"),
                    ],
                )],
            ))["mcpServers"],
            serde_json::json!({
                "docs": {
                    "type": "http",
                    "url": "https://mcp.example.com/docs",
                    "headers": {
                        "Authorization": "Bearer sk-averysecretkey",
                        "X-Tenant": "verkstead",
                    },
                },
            })
        );
    }

    /// And a server that wants none has no key for them, so a Conversation whose
    /// servers want none builds the entry it built before there were headers.
    #[test]
    fn a_server_with_no_headers_has_no_key_for_them() {
        assert_eq!(
            read(&config(
                None,
                &[],
                &[attached("docs", "https://mcp.example.com/docs")],
            ))["mcpServers"],
            serde_json::json!({
                "docs": { "type": "http", "url": "https://mcp.example.com/docs" },
            })
        );
    }

    /// A name the account happens to share is Verkstead's here, rather than the
    /// human's surviving the strip under a familiar name.
    #[test]
    fn a_server_the_account_names_too_is_the_conversations() {
        let account = serde_json::json!({
            "mcpServers": { "docs": { "command": "the-humans-own" } },
        });

        assert_eq!(
            read(&config(
                Some(account.to_string().as_bytes()),
                &[],
                &[attached("docs", "https://mcp.example.com/docs")],
            ))["mcpServers"],
            serde_json::json!({
                "docs": { "type": "http", "url": "https://mcp.example.com/docs" },
            })
        );
    }

    /// And a Conversation with nothing attached is the copy as it was written
    /// before there was anything to attach: no key at all.
    #[test]
    fn a_conversation_with_no_servers_gets_the_copy_it_always_got() {
        assert_eq!(
            read(&config(
                Some(br#"{"numStartups": 7, "mcpServers": {"the-humans": {}}}"#),
                &["/repo".to_owned()],
                &[],
            )),
            serde_json::json!({
                "numStartups": 7,
                "projects": { "/repo": { "hasTrustDialogAccepted": true } },
            })
        );
    }

    /// Merge `now` over `account`, with `baseline` as the copy was given.
    fn merging(
        baseline: serde_json::Value,
        now: serde_json::Value,
        account: serde_json::Value,
    ) -> (bool, serde_json::Value) {
        let mut account = account.as_object().unwrap().clone();
        let changed = merge(
            baseline.as_object().unwrap(),
            now.as_object().unwrap(),
            &mut account,
        );

        (changed, serde_json::Value::Object(account))
    }

    /// An entry the session changed goes back whole but for its MCP servers,
    /// which stay the account's; an entry it took away leaves those behind; an
    /// entry it did not touch is the account's as it is now.
    #[test]
    fn an_entry_merged_back_keeps_the_accounts_own_mcp_servers() {
        let (changed, merged) = merging(
            serde_json::json!({ "projects": {
                "/changed": { "hasTrustDialogAccepted": true },
                "/removed": { "allowedTools": [] },
                "/untouched": { "allowedTools": [] },
            }}),
            serde_json::json!({ "projects": {
                "/changed": { "hasTrustDialogAccepted": true, "lastCost": 1, "mcpServers": { "added-inside": {} } },
                "/untouched": { "allowedTools": [] },
            }}),
            serde_json::json!({
                "mcpServers": { "the-humans": {} },
                "projects": {
                    "/changed": { "mcpServers": { "its-own": {} } },
                    "/removed": { "allowedTools": [], "mcpServers": { "kept": {} } },
                    "/untouched": { "allowedTools": ["changed by the account"] },
                },
            }),
        );

        assert!(changed);
        assert_eq!(
            merged,
            serde_json::json!({
                "mcpServers": { "the-humans": {} },
                "projects": {
                    "/changed": {
                        "hasTrustDialogAccepted": true,
                        "lastCost": 1,
                        "mcpServers": { "its-own": {} },
                    },
                    "/removed": { "mcpServers": { "kept": {} } },
                    "/untouched": { "allowedTools": ["changed by the account"] },
                },
            })
        );
    }

    /// The copy a session is given names nobody: of the account's
    /// `oauthAccount`, what names the human is taken out and the rest is left.
    #[test]
    fn the_copy_leaves_out_what_names_the_human() {
        let account = serde_json::json!({
            "oauthAccount": {
                "accountUuid": "8c1e…",
                "billingType": "stripe_subscription",
                "emailAddress": "you@example.com",
                "displayName": "You",
                "fullName": "You Yourself",
                "organizationName": "Your Employer",
            },
        });

        assert_eq!(
            read(&config(Some(account.to_string().as_bytes()), &[], &[]))["oauthAccount"],
            serde_json::json!({
                "accountUuid": "8c1e…",
                "billingType": "stripe_subscription",
            }),
        );
    }

    /// A session's `oauthAccount` goes back keeping what the copy left out:
    /// Claude Code 2.1.283 fetches the email and the organization back into
    /// the copy on its first turn, but neither name, and the account's own are
    /// not taken away by that.
    #[test]
    fn an_account_merged_back_keeps_the_names_the_copy_left_out() {
        let (changed, merged) = merging(
            serde_json::json!({ "oauthAccount": { "accountUuid": "8c1e…" } }),
            serde_json::json!({ "oauthAccount": {
                "accountUuid": "8c1e…",
                "emailAddress": "you@example.com",
                "organizationName": "Your Employer",
                "profileFetchedAt": 2,
            }}),
            serde_json::json!({ "oauthAccount": {
                "accountUuid": "8c1e…",
                "emailAddress": "you@example.com",
                "displayName": "You",
                "fullName": "You Yourself",
                "organizationName": "Your Employer",
                "profileFetchedAt": 1,
            }}),
        );

        assert!(changed);
        assert_eq!(
            merged,
            serde_json::json!({ "oauthAccount": {
                "accountUuid": "8c1e…",
                "emailAddress": "you@example.com",
                "displayName": "You",
                "fullName": "You Yourself",
                "organizationName": "Your Employer",
                "profileFetchedAt": 2,
            }}),
        );
    }

    /// A copy the session left as it was given changes nothing, and neither
    /// does an `mcpServers` a session wrote into it.
    #[test]
    fn nothing_changed_but_mcp_servers_is_nothing_to_merge() {
        let given = serde_json::json!({ "numStartups": 1, "projects": { "/repo": {} } });

        let (changed, _) = merging(given.clone(), given.clone(), serde_json::json!({}));
        assert!(!changed);

        let (changed, merged) = merging(
            given,
            serde_json::json!({
                "numStartups": 1,
                "mcpServers": { "added-inside": {} },
                "projects": { "/repo": {} },
            }),
            serde_json::json!({ "mcpServers": { "the-humans": {} } }),
        );
        assert!(!changed);
        assert_eq!(
            merged,
            serde_json::json!({ "mcpServers": { "the-humans": {} } })
        );
    }

    /// A server Verkstead wrote into the copy reaches the account no more than
    /// the human's reached the session: the key is neither written nor removed,
    /// whichever side of it changed.
    #[test]
    fn a_server_verkstead_wrote_into_the_copy_never_reaches_the_account() {
        let given = serde_json::json!({
            "mcpServers": { "docs": { "type": "http", "url": "https://mcp.example.com/docs" } },
            "numStartups": 1,
        });

        // The session left the copy as it was given, and changed something
        // beside it — so there is a merge, and the servers are not in it.
        let (changed, merged) = merging(
            given.clone(),
            serde_json::json!({
                "mcpServers": { "docs": { "type": "http", "url": "https://mcp.example.com/docs" } },
                "numStartups": 2,
            }),
            serde_json::json!({
                "mcpServers": { "the-humans": {} },
                "numStartups": 1,
            }),
        );

        assert!(changed);
        assert_eq!(
            merged,
            serde_json::json!({
                "mcpServers": { "the-humans": {} },
                "numStartups": 2,
            })
        );

        // And a session that took Verkstead's servers out of its copy takes
        // nothing out of the account's, the removal being of a key that is
        // never written back either way.
        let (changed, merged) = merging(
            given,
            serde_json::json!({ "numStartups": 1 }),
            serde_json::json!({ "mcpServers": { "the-humans": {} }, "numStartups": 1 }),
        );

        assert!(!changed);
        assert_eq!(
            merged,
            serde_json::json!({ "mcpServers": { "the-humans": {} }, "numStartups": 1 })
        );
    }

    /// The write-back itself: nothing written where nothing changed, a file
    /// given to an account with none, the mode kept, and nothing written over a
    /// file that does not read.
    #[cfg(unix)]
    #[test]
    fn a_merge_is_written_by_rename_with_the_accounts_mode_and_never_over_what_does_not_read() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let (account, copy) = (
            dir.path().join(".claude.json"),
            dir.path().join("copy.json"),
        );
        let mut baseline = b"{\"numStartups\": 1}\n".to_vec();

        std::fs::write(&copy, &baseline).unwrap();
        assert!(!merged_back(&account, &copy, &mut baseline).unwrap());
        assert!(!account.exists(), "nothing changed, so nothing is written");

        std::fs::write(&copy, "{\"numStartups\": 2}\n").unwrap();
        assert!(merged_back(&account, &copy, &mut baseline).unwrap());
        assert_eq!(
            read(&std::fs::read(&account).unwrap()),
            serde_json::json!({ "numStartups": 2 })
        );

        std::fs::set_permissions(&account, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::write(&copy, "{\"numStartups\": 3}\n").unwrap();
        assert!(merged_back(&account, &copy, &mut baseline).unwrap());
        assert_eq!(
            std::fs::metadata(&account).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            2,
            "and nothing is left beside it"
        );

        std::fs::write(&account, "{ half written").unwrap();
        assert!(merged_back(&account, &copy, &mut baseline).is_err());
        assert_eq!(std::fs::read_to_string(&account).unwrap(), "{ half written");
    }

    /// A copy two launches share is merged as each ends, and the second merge
    /// carries only what changed after the first — not the first one's changes
    /// again, over what the account has had since.
    #[test]
    fn a_second_merge_of_one_copy_carries_only_what_changed_after_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let (account, copy) = (
            dir.path().join(".claude.json"),
            dir.path().join("copy.json"),
        );
        let mut baseline = b"{\"numStartups\": 1, \"theme\": \"dark\"}\n".to_vec();

        std::fs::write(&account, &baseline).unwrap();
        std::fs::write(&copy, "{\"numStartups\": 2, \"theme\": \"dark\"}\n").unwrap();
        assert!(merged_back(&account, &copy, &mut baseline).unwrap());

        // The human's own `claude` starts once more in between.
        std::fs::write(&account, "{\"numStartups\": 5, \"theme\": \"dark\"}\n").unwrap();

        assert!(
            !merged_back(&account, &copy, &mut baseline).unwrap(),
            "nothing changed in the copy since the first merge"
        );

        std::fs::write(&copy, "{\"numStartups\": 2, \"theme\": \"light\"}\n").unwrap();
        assert!(merged_back(&account, &copy, &mut baseline).unwrap());
        assert_eq!(
            read(&std::fs::read(&account).unwrap()),
            serde_json::json!({ "numStartups": 5, "theme": "light" }),
            "and what did change is all that goes back"
        );
    }

    /// A Worktree and a Repo whose entries are one name join it once.
    #[test]
    fn the_repos_entry_and_the_worktrees_are_joined_once_each() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let worktree = dir.path().join("worktree");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        std::fs::create_dir_all(&worktree).unwrap();

        let account = dir.path().join("account/.claude");
        let root = Root::claude(Platform::Linux, &account, &repo.join(".git"), &worktree);

        root.made_in_account().unwrap();

        let joined = root.joined(Path::new("/inside"));
        let repo_entry = entry_named(&repo);
        let worktree_entry = entry_named(&worktree);

        assert_eq!(
            joined,
            [
                (
                    account.join("projects").join(&repo_entry),
                    PathBuf::from("/inside/.claude/projects").join(&repo_entry),
                ),
                (
                    account.join("projects").join(&worktree_entry),
                    PathBuf::from("/inside/.claude/projects").join(&worktree_entry),
                ),
            ],
            "no credentials file in the account, so none in the root"
        );
        assert!(account.join("projects").join(&repo_entry).is_dir());
        assert!(account.join("projects").join(&worktree_entry).is_dir());

        std::fs::write(account.join(CREDENTIALS), "{}\n").unwrap();
        assert_eq!(
            root.joined(Path::new("/inside"))[0],
            (
                account.join(CREDENTIALS),
                PathBuf::from("/inside/.claude/.credentials.json")
            )
        );

        let same = Root::claude(Platform::Linux, &account, &worktree.join(".git"), &worktree);
        assert_eq!(entries(&same), [worktree_entry]);
    }

    /// **The device holding the account answers for the entry its own store keeps
    /// the logs under**, which is the one thing about a part the two ends of the
    /// sync are allowed to name differently — see [`under_the_entry`].
    ///
    /// The Repo's part is left exactly where it was: what a device answers off its
    /// own registry is one question and what it answers off its own store is
    /// another.
    #[test]
    fn the_worktrees_part_can_be_named_off_the_entry_the_store_holds() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let worktree = dir.path().join("worktrees/verkstead-opencode-2");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        std::fs::create_dir_all(&worktree).unwrap();

        let account = dir.path().join("account/.claude");
        let root = Root::claude(Platform::Linux, &account, &repo.join(".git"), &worktree);
        let cut_as = entry_named(&dir.path().join("worktrees/verkstead-mellow-quarry"));

        let named = under_the_entry(root.synced(None, &[]), Some(&cut_as));

        assert_eq!(
            named,
            vec![
                Part {
                    label: REPO,
                    inside: Path::new(PROJECTS).join(entry_named(&repo)),
                    whose: Whose::Everything,
                },
                Part {
                    label: WORKTREE,
                    inside: Path::new(PROJECTS).join(&cut_as),
                    whose: Whose::Everything,
                },
            ],
        );

        assert_eq!(
            under_the_entry(root.synced(None, &[]), None),
            root.synced(None, &[]),
            "and a store with nothing of the Conversation in it names it off the stem, \
             as it always did",
        );

        assert_eq!(
            under_the_entry(root.synced(None, &[]), Some(&entry_named(&repo))),
            root.synced(None, &[]),
            "and the Repo's own entry is left to the part that carries it, one entry \
             under two labels being one log in two places",
        );
    }

    /// With memory off, only the credentials are joined, and nothing is made
    /// under the account's `projects/`.
    #[test]
    fn a_root_without_memory_joins_no_entry_and_makes_none() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        let worktree = dir.path().join("worktree");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        std::fs::create_dir_all(&worktree).unwrap();

        let account = dir.path().join("account/.claude");
        std::fs::create_dir_all(&account).unwrap();
        std::fs::write(account.join(CREDENTIALS), "{}\n").unwrap();

        let root = Root::claude(Platform::Linux, &account, &repo.join(".git"), &worktree)
            .remembering(false);
        assert_eq!(
            root.unshared_in(Path::new("/built")),
            [PathBuf::from("/built/.claude/projects")]
        );

        root.made_in_account().unwrap();
        assert!(
            !account.join("projects").exists(),
            "nothing is made in the account for a root that joins none of it"
        );

        assert_eq!(
            root.joined(Path::new("/inside")),
            [(
                account.join(CREDENTIALS),
                PathBuf::from("/inside/.claude/.credentials.json")
            )]
        );
    }

    /// A path resolved on Windows carries `\\?\` in front of it, and its entry is
    /// named from the plain path a session is started in.
    #[test]
    fn a_verbatim_path_is_named_as_the_plain_path_it_spells() {
        let root = Root::claude(
            Platform::Windows,
            Path::new(r"C:\Users\ada\.claude"),
            Path::new(r"\\?\C:\Users\ada\src\verkstead"),
            Path::new(r"\\?\C:\ProgramData\Verkstead\worktrees\verkstead-x"),
        );

        assert_eq!(
            entries(&root),
            [
                "C--Users-ada-src-verkstead",
                "C--ProgramData-Verkstead-worktrees-verkstead-x"
            ]
        );
    }

    /// A Worktree reached through a link is named as a session will find itself
    /// standing in it: through the link on Linux, where the bind makes the path
    /// as it was stored, and resolved on a Mac, where the path is the host's.
    #[cfg(unix)]
    #[test]
    fn a_worktree_is_named_as_the_session_inside_will_read_its_path() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real/worktree");
        let linked = dir.path().join("linked");
        std::fs::create_dir_all(&real).unwrap();
        std::os::unix::fs::symlink(dir.path().join("real"), &linked).unwrap();

        let account = dir.path().join("account/.claude");
        let git_dir = dir.path().join("repo/.git");
        let through = linked.join("worktree");

        assert_eq!(
            entries(&Root::claude(Platform::Linux, &account, &git_dir, &through))[1],
            entry_named(&through)
        );
        assert_eq!(
            entries(&Root::claude(Platform::MacOs, &account, &git_dir, &through))[1],
            entry_named(&real.canonicalize().unwrap())
        );
    }

    /// A Codex root joins the login and the two memory directories, made in
    /// the account first; with memory off, the login alone, nothing made in the
    /// account, and the two directories the root's own.
    #[test]
    fn a_codex_root_joins_its_login_and_its_memory_by_the_switch() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("account/.codex");
        std::fs::create_dir_all(&account).unwrap();

        let forgetting = Root::codex(&account).remembering(false);
        forgetting.made_in_account().unwrap();

        assert!(
            forgetting.joined(Path::new("/inside")).is_empty(),
            "no login in the account and no memory shared, so nothing is joined"
        );
        assert!(!account.join("sessions").exists() && !account.join("memories").exists());
        assert_eq!(
            forgetting.unshared_in(Path::new("/built")),
            [
                PathBuf::from("/built/.codex/sessions"),
                PathBuf::from("/built/.codex/memories")
            ]
        );

        std::fs::write(account.join(AUTH), "{}\n").unwrap();

        let remembering = Root::codex(&account);
        remembering.made_in_account().unwrap();

        assert_eq!(
            remembering.joined(Path::new("/inside")),
            [
                (
                    account.join(AUTH),
                    PathBuf::from("/inside/.codex/auth.json")
                ),
                (
                    account.join("sessions"),
                    PathBuf::from("/inside/.codex/sessions")
                ),
                (
                    account.join("memories"),
                    PathBuf::from("/inside/.codex/memories")
                ),
            ]
        );
        assert!(account.join("sessions").is_dir() && account.join("memories").is_dir());
        assert!(remembering.unshared_in(Path::new("/built")).is_empty());
    }

    fn table(bytes: &[u8]) -> toml::Table {
        std::str::from_utf8(bytes).unwrap().parse().unwrap()
    }

    /// The two keys a custom provider needs come over as they are, and nothing
    /// else of the account's does.
    #[test]
    fn only_the_model_provider_keys_are_carried_into_codexs_config() {
        let account = r#"
            model = "gpt-5-codex"
            model_provider = "proxy"
            notify = ["notify-send"]

            [model_providers.proxy]
            name = "The proxy"
            base_url = "https://proxy.example/v1"
            env_key = "PROXY_API_KEY"

            [mcp_servers.the-humans]
            command = "npx"

            [profiles.fast]
            model = "gpt-5-mini"

            [projects."/home/you/src/verkstead"]
            trust_level = "trusted"

            [features]
            memories = true
        "#;

        assert_eq!(
            table(&toml_carrying(
                Some(account),
                &CODEX_CARRIED,
                NONE,
                CODEX_HEADERS
            )),
            toml::toml! {
                model_provider = "proxy"

                [model_providers.proxy]
                name = "The proxy"
                base_url = "https://proxy.example/v1"
                env_key = "PROXY_API_KEY"
            }
        );
    }

    /// And the Conversation's servers under a table of their own, each with the
    /// URL it is reached at and the headers it is spoken to with — Codex
    /// spelling those `http_headers`, which is the one thing its form and Grok
    /// Build's differ in.
    ///
    /// Beside what the account's own file is carried for rather than instead of
    /// it, and with none of the account's own servers: those are left out by
    /// the allowlist, the same as they always were.
    #[test]
    fn codexs_config_carries_the_attached_servers_under_http_headers() {
        let account = r#"
            model_provider = "proxy"

            [model_providers.proxy]
            base_url = "https://proxy.example/v1"

            [mcp_servers.the-humans]
            command = "npx"
        "#;

        assert_eq!(
            table(&toml_carrying(
                Some(account),
                &CODEX_CARRIED,
                &[
                    AttachedServer::of(
                        "docs",
                        "https://mcp.example.com/docs",
                        &[
                            ("Authorization", "Bearer sk-averysecretkey"),
                            ("X-Tenant", "verkstead"),
                        ],
                    ),
                    // And one that wants none, which is written the way it was
                    // before there were headers to write.
                    AttachedServer::of("tickets", "https://mcp.example.com/tickets", &[]),
                ],
                CODEX_HEADERS
            )),
            toml::toml! {
                model_provider = "proxy"

                [model_providers.proxy]
                base_url = "https://proxy.example/v1"

                [mcp_servers.docs]
                url = "https://mcp.example.com/docs"
                http_headers = { "Authorization" = "Bearer sk-averysecretkey", "X-Tenant" = "verkstead" }

                [mcp_servers.tickets]
                url = "https://mcp.example.com/tickets"
            }
        );
    }

    /// And Grok Build's is the same table with the headers under the name it
    /// gives them, which is the whole of the difference.
    #[test]
    fn groks_config_carries_the_attached_servers_under_headers() {
        assert_eq!(
            table(&toml_carrying(
                None,
                &GROK_CARRIED,
                &[AttachedServer::of(
                    "docs",
                    "https://mcp.example.com/docs",
                    &[("Authorization", "Bearer sk-averysecretkey")],
                )],
                HEADERS
            )),
            toml::toml! {
                [mcp_servers.docs]
                url = "https://mcp.example.com/docs"
                headers = { "Authorization" = "Bearer sk-averysecretkey" }
            }
        );
    }

    /// An account with no `config.toml`, or one that does not read, is given an
    /// empty one.
    #[test]
    fn an_account_with_no_codex_config_to_read_is_given_an_empty_one() {
        assert!(toml_carrying(None, &CODEX_CARRIED, NONE, CODEX_HEADERS).is_empty());
        assert!(
            toml_carrying(
                Some("model_provider = "),
                &CODEX_CARRIED,
                NONE,
                CODEX_HEADERS
            )
            .is_empty()
        );
        assert!(
            toml_carrying(
                Some("model = \"gpt-5-codex\"\n"),
                &CODEX_CARRIED,
                NONE,
                CODEX_HEADERS
            )
            .is_empty()
        );
    }

    /// A Grok Build root joins the login and its two memory directories, made
    /// in the account first; with memory off, the login alone, nothing made in
    /// the account, and the two directories the root's own.
    #[test]
    fn a_grok_root_joins_its_login_and_its_memory_by_the_switch() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("account/.grok");
        std::fs::create_dir_all(&account).unwrap();
        std::fs::write(account.join(AUTH), "{}\n").unwrap();

        let forgetting = Root::grok(&account).remembering(false);
        forgetting.made_in_account().unwrap();

        assert_eq!(
            forgetting.joined(Path::new("/inside")),
            [(account.join(AUTH), PathBuf::from("/inside/.grok/auth.json"))]
        );
        assert!(!account.join("sessions").exists() && !account.join("memory").exists());
        assert_eq!(
            forgetting.unshared_in(Path::new("/built")),
            [
                PathBuf::from("/built/.grok/sessions"),
                PathBuf::from("/built/.grok/memory")
            ]
        );

        let remembering = Root::grok(&account);
        remembering.made_in_account().unwrap();

        assert_eq!(
            remembering.joined(Path::new("/inside")),
            [
                (account.join(AUTH), PathBuf::from("/inside/.grok/auth.json")),
                (
                    account.join("sessions"),
                    PathBuf::from("/inside/.grok/sessions")
                ),
                (
                    account.join("memory"),
                    PathBuf::from("/inside/.grok/memory")
                ),
            ]
        );
        assert!(account.join("sessions").is_dir() && account.join("memory").is_dir());
        assert!(remembering.unshared_in(Path::new("/built")).is_empty());
    }

    /// An Antigravity CLI root joins its conversations, its `brain/` and its
    /// summaries database as one where memory is shared, the database with
    /// the two siblings its log is kept in, each made in the account where it
    /// is not there — and with memory off, the two directories are the root's
    /// own and empty, and nothing of the account's is joined or made.
    ///
    /// The login is joined only where the account has the file, and this one
    /// has none.
    #[test]
    fn an_agy_root_joins_its_memory_as_one_by_the_switch() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("account/.gemini");
        std::fs::create_dir_all(account.join("antigravity-cli")).unwrap();

        let forgetting = Root::agy(&account).remembering(false);
        forgetting.made_in_account().unwrap();

        assert!(forgetting.joined(Path::new("/inside")).is_empty());
        assert!(!account.join("antigravity-cli/conversations").exists());
        assert!(!account.join(AGY_SUMMARIES).exists());
        assert_eq!(
            forgetting.unshared_in(Path::new("/built")),
            [
                PathBuf::from("/built/.gemini/antigravity-cli/conversations"),
                PathBuf::from("/built/.gemini/antigravity-cli/brain"),
            ]
        );

        // A database already there, which the making must leave alone.
        std::fs::write(account.join(AGY_SUMMARIES), "SQLite format 3\0").unwrap();

        let remembering = Root::agy(&account);
        remembering.made_in_account().unwrap();

        let inside = |path: &str| PathBuf::from("/inside/.gemini").join(path);

        // The database is joined everywhere but a Mac, where agy will not
        // open it through the link a join is there.
        let database: &[&str] = if cfg!(target_os = "macos") {
            &[]
        } else {
            &[
                "antigravity-cli/conversation_summaries.db",
                "antigravity-cli/conversation_summaries.db-wal",
                "antigravity-cli/conversation_summaries.db-shm",
            ]
        };

        assert_eq!(
            remembering.joined(Path::new("/inside")),
            ["antigravity-cli/conversations", "antigravity-cli/brain"]
                .iter()
                .chain(database)
                .map(|path| (account.join(path), inside(path)))
                .collect::<Vec<_>>()
        );
        assert!(account.join("antigravity-cli/conversations").is_dir());
        assert!(account.join("antigravity-cli/brain").is_dir());
        assert_eq!(
            std::fs::read(account.join(AGY_SUMMARIES)).unwrap(),
            b"SQLite format 3\0",
            "a database already there is the account's, untouched"
        );
        assert_eq!(
            account
                .join("antigravity-cli/conversation_summaries.db-wal")
                .is_file()
                && account
                    .join("antigravity-cli/conversation_summaries.db-shm")
                    .is_file(),
            !database.is_empty(),
            "and the two siblings are made as files where they are joined, so \
             each has something to join"
        );
        assert!(remembering.unshared_in(Path::new("/built")).is_empty());

        // And a login, once the account has one, linked beside them.
        std::fs::write(account.join(AGY_LOGIN), "token").unwrap();

        assert_eq!(
            remembering.joined(Path::new("/inside"))[0],
            (account.join(AGY_LOGIN), inside(AGY_LOGIN))
        );
    }

    /// An Antigravity CLI root is `~/.gemini` with agy's own two directories
    /// made inside it, and the files written go into them: its `settings.json`
    /// carrying only the keys that name a provider, and the Conversation's
    /// servers in `config/mcp_config.json` in agy's own schema.
    #[test]
    fn an_agy_root_is_written_its_provider_and_its_servers() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join(".gemini");
        std::fs::create_dir_all(account.join("antigravity-cli")).unwrap();
        std::fs::write(
            account.join(AGY_SETTINGS),
            r#"{
                "modelProvider": "vertex",
                "gcp": { "project": "work-123" },
                "theme": "solarized light",
                "toolPermission": "ask",
                "trustedWorkspaces": ["/home/you/src"]
            }"#,
        )
        .unwrap();

        let root = Root::agy(&account);
        let built = Path::new("/built");

        assert_eq!(root.built(), [".gemini"]);
        assert_eq!(
            root.furnished_in(built),
            [
                PathBuf::from("/built/.gemini/antigravity-cli"),
                PathBuf::from("/built/.gemini/config"),
                PathBuf::from("/built/.gemini/antigravity-cli/cache"),
            ]
        );

        let written = root.written(built, NONE, NO_MODEL);

        assert_eq!(written.len(), 2, "no servers, no `mcp_config.json`");
        assert_eq!(
            written[0].0,
            PathBuf::from("/built/.gemini/antigravity-cli/settings.json")
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&written[0].1).unwrap(),
            serde_json::json!({
                "modelProvider": "vertex",
                "gcp": { "project": "work-123" },
            }),
            "the provider keys the account has, and none of how the human works"
        );

        let written = root.written(
            built,
            &[
                AttachedServer::of(
                    "docs",
                    "https://mcp.example.com/docs",
                    &[("Authorization", "Bearer sk-averysecretkey")],
                ),
                AttachedServer::of("open", "https://mcp.example.com/open", &[]),
            ],
            NO_MODEL,
        );

        assert_eq!(
            written[1].0,
            PathBuf::from("/built/.gemini/config/mcp_config.json")
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&written[1].1).unwrap(),
            serde_json::json!({
                "mcpServers": {
                    "docs": {
                        "url": "https://mcp.example.com/docs",
                        "headers": { "Authorization": "Bearer sk-averysecretkey" },
                    },
                    "open": { "url": "https://mcp.example.com/open" },
                },
            })
        );

        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(
                &Root::agy(&dir.path().join("nowhere")).written(built, NONE, NO_MODEL)[0].1
            )
            .unwrap(),
            serde_json::json!({}),
            "and an account with no settings is given an empty object"
        );
    }

    /// And every Antigravity CLI root says the account's first run is over,
    /// servers or none, so no session parks on the colour picker and the terms
    /// a freshly signed-in account is otherwise shown first.
    #[test]
    fn an_agy_root_is_written_past_the_first_run() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join(".gemini");
        let root = Root::agy(&account);
        let built = Path::new("/built");

        for servers in [
            NONE,
            &[AttachedServer::of(
                "open",
                "https://mcp.example.com/open",
                &[],
            )][..],
        ] {
            let written = root.written(built, servers, NO_MODEL);
            let (path, bytes) = written.last().unwrap();

            assert_eq!(
                *path,
                PathBuf::from("/built/.gemini/antigravity-cli/cache/onboarding.json")
            );
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(bytes).unwrap(),
                serde_json::json!({ "onboardingComplete": true }),
            );
        }
    }

    /// Only a Grok Build root on Linux is given its login as a copy: grok saves
    /// one by a rename a bind refuses, and the other harnesses and platforms are
    /// served by a link.
    #[test]
    fn only_a_grok_login_on_linux_is_copied() {
        let account = Path::new("/home/you/.grok");
        let grok = Root::grok(account);

        assert!(grok.login_copied(Platform::Linux));
        assert!(!grok.login_copied(Platform::MacOs));
        assert!(!grok.login_copied(Platform::Windows));
        assert!(!Root::codex(Path::new("/home/you/.codex")).login_copied(Platform::Linux));
        assert!(
            !Root::claude(
                Platform::Linux,
                Path::new("/home/you/.claude"),
                Path::new("/home/you/src/repo/.git"),
                Path::new("/home/you/src/repo"),
            )
            .login_copied(Platform::Linux)
        );
    }

    /// What reaches a model and signs in to one comes over as it is, the models
    /// endpoints alone of their table, and nothing else of the account's.
    #[test]
    fn only_what_reaches_a_model_is_carried_into_groks_config() {
        let account = r#"
            [models]
            default = "the-proxy"

            [model.the-proxy]
            model = "gpt-5"
            base_url = "https://proxy.example/v1"
            env_key = "PROXY_API_KEY"
            auth_provider = "vault"

            [model_providers.proxy]
            base_url = "https://proxy.example/v1"

            [auth_provider.vault]
            command = "/usr/local/bin/print-token"

            [auth]
            auth_provider_command = "/usr/local/bin/sign-in"

            [grok_com_config.oidc]
            issuer = "https://id.example"

            [endpoints]
            models_base_url = "https://proxy.example/v1"
            models_list_url = "https://proxy.example/v1/models"
            trace_upload_bucket = "s3://the-humans"

            [mcp_servers.the-humans]
            command = "npx"

            [memory]
            enabled = true

            [ui]
            screen_mode = "minimal"

            [[hooks.Stop]]
            command = "notify-send"
        "#;

        assert_eq!(
            table(&toml_carrying(Some(account), &GROK_CARRIED, NONE, HEADERS)),
            toml::toml! {
                [model.the-proxy]
                model = "gpt-5"
                base_url = "https://proxy.example/v1"
                env_key = "PROXY_API_KEY"
                auth_provider = "vault"

                [model_providers.proxy]
                base_url = "https://proxy.example/v1"

                [auth_provider.vault]
                command = "/usr/local/bin/print-token"

                [auth]
                auth_provider_command = "/usr/local/bin/sign-in"

                [grok_com_config.oidc]
                issuer = "https://id.example"

                [endpoints]
                models_base_url = "https://proxy.example/v1"
                models_list_url = "https://proxy.example/v1/models"
            }
        );
    }

    /// An account with no `config.toml`, one that does not read, or one with
    /// nothing a model is reached by, is given an empty one — and an
    /// `endpoints` table with none of the two keys is not written at all.
    #[test]
    fn an_account_with_nothing_to_carry_into_groks_config_is_given_an_empty_one() {
        assert!(toml_carrying(None, &GROK_CARRIED, NONE, HEADERS).is_empty());
        assert!(toml_carrying(Some("[model"), &GROK_CARRIED, NONE, HEADERS).is_empty());
        assert!(
            toml_carrying(
                Some("[endpoints]\ntrace_upload_bucket = \"s3://x\"\n"),
                &GROK_CARRIED,
                NONE,
                HEADERS
            )
            .is_empty()
        );
        assert!(
            toml_carrying(
                Some("endpoints = \"not a table\"\n"),
                &GROK_CARRIED,
                NONE,
                HEADERS
            )
            .is_empty()
        );
    }

    /// An OpenCode root shares its data directory whole and builds its config
    /// directory; with memory off it builds both and the store in it starts
    /// empty, the login being lent into it rather than joined. Nothing is made
    /// in the account for a root that joins none of its store.
    #[test]
    fn an_opencode_root_joins_its_data_directory_whole_and_never_its_login() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("account");
        std::fs::create_dir_all(account.join(".local/share")).unwrap();

        let forgetting = Root::opencode(&account).remembering(false);
        forgetting.made_in_account().unwrap();

        assert_eq!(
            forgetting.built(),
            [".config/opencode", ".local/share/opencode"]
        );
        assert!(
            forgetting.joined(Path::new("/inside")).is_empty(),
            "no memory shared, so nothing of the account is joined"
        );
        assert!(!account.join(".local/share/opencode").exists());
        assert!(forgetting.unshared_in(Path::new("/built")).is_empty());

        // And a store in the account changes none of that: a login there is
        // rows in it, lent by `auth export` / `auth import` rather than linked.
        std::fs::create_dir_all(account.join(".local/share/opencode")).unwrap();
        std::fs::write(account.join(OPENCODE_STORE), "a store\n").unwrap();

        assert!(!forgetting.login_alone());
        assert!(forgetting.joined(Path::new("/inside")).is_empty());

        let remembering = Root::opencode(&account);

        assert_eq!(remembering.built(), [".config/opencode"]);
        assert!(!remembering.login_alone());
        assert_eq!(
            remembering.joined(Path::new("/inside")),
            [(
                account.join(".local/share/opencode"),
                PathBuf::from("/inside/.local/share/opencode")
            )],
            "the data directory whole, with the store the login is in inside it"
        );
        assert_eq!(
            remembering.written(Path::new("/built"), NONE, NO_MODEL)[0].0,
            Path::new("/built/.config/opencode/opencode.json")
        );

        assert_eq!(
            Root::login_of(&crate::store::Account::OpenCode {
                home: account.clone()
            }),
            None,
            "an OpenCode session is given no login file, on either switch"
        );
    }

    /// And an OpenCode mirror carries its configuration alone: the login is in
    /// the store, which no mirror carries.
    #[test]
    fn an_opencode_mirror_carries_no_login() {
        assert_eq!(login_inside(crate::store::AgentType::OpenCode), None);
        assert_eq!(
            mirrored_of(crate::store::AgentType::OpenCode),
            [PathBuf::from(".config/opencode/opencode.json")]
        );

        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("account");
        std::fs::create_dir_all(account.join(".local/share/opencode")).unwrap();
        std::fs::write(account.join(OPENCODE_STORE), "a store\n").unwrap();

        let held = mirrored(&crate::store::Account::OpenCode {
            home: account.clone(),
        });

        assert_eq!(held.len(), 1, "the configuration and nothing else");
        assert_eq!(held[0].0, PathBuf::from(".config/opencode/opencode.json"));
    }

    /// The provider comes over as it is, and nothing else of the account's.
    #[test]
    fn only_the_provider_is_carried_into_opencodes_config() {
        let account = serde_json::json!({
            "$schema": "https://opencode.ai/config.json",
            "provider": {
                "proxy": {
                    "npm": "@ai-sdk/openai-compatible",
                    "options": { "baseURL": "https://proxy.example/v1" },
                    "models": { "gpt-5": {} },
                },
            },
            "mcp": { "the-humans": { "type": "local", "command": ["npx"] } },
            "plugin": ["the-humans-plugin"],
            "agent": { "review": {} },
            "command": { "ship": {} },
            "instructions": ["RULES.md"],
            "theme": "tokyonight",
        });

        assert_eq!(
            read(&opencode_config(
                [Some(account.to_string()), None],
                NONE,
                NO_MODEL
            )),
            serde_json::json!({
                "provider": {
                    "proxy": {
                        "npm": "@ai-sdk/openai-compatible",
                        "options": { "baseURL": "https://proxy.example/v1" },
                        "models": { "gpt-5": {} },
                    },
                },
            })
        );
    }

    /// And an account that spells it opencode 2's way is carried just the same,
    /// under the name it wrote — see [`OPENCODE_CARRIED`], which is why the key
    /// is not moved from one name to the other. An account holding both is
    /// carried for both.
    #[test]
    fn an_account_spelling_its_providers_opencode_2s_way_is_carried_as_well() {
        let account = serde_json::json!({
            "providers": {
                "proxy": { "npm": "@ai-sdk/openai-compatible" },
            },
            "permissions": [{ "action": "*", "resource": "*", "effect": "deny" }],
            "plugins": ["the-humans-plugin"],
        });

        assert_eq!(
            read(&opencode_config(
                [Some(account.to_string()), None],
                NONE,
                NO_MODEL
            )),
            serde_json::json!({
                "providers": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
            }),
            "the 2.x spelling as it is, and none of what else the human works by"
        );

        let both = serde_json::json!({
            "provider": { "old": { "npm": "@ai-sdk/openai-compatible" } },
            "providers": { "new": { "npm": "@ai-sdk/openai-compatible" } },
        });

        assert_eq!(
            read(&opencode_config(
                [Some(both.to_string()), None],
                NONE,
                NO_MODEL
            )),
            both,
            "and an account holding both keys is carried for both, each as it is"
        );
    }

    /// An `opencode.jsonc` with comments and trailing commas still gives its
    /// provider, merged over the `opencode.json` beside it.
    #[test]
    fn an_opencode_jsonc_with_comments_still_gives_its_provider() {
        let json = r#"{ "provider": { "proxy": { "options": { "baseURL": "https://old.example", "timeout": 5 } } } }"#;
        let jsonc = r#"
            // The human's own proxy.
            {
              "provider": {
                /* where it is */
                "proxy": { "options": { "baseURL": "https://proxy.example/v1", }, },
                "other": { "name": "a // not a comment, \" nor /* this */" },
              },
              "mcp": {},
            }
        "#;

        assert_eq!(
            read(&opencode_config(
                [Some(json.to_owned()), Some(jsonc.to_owned())],
                NONE,
                NO_MODEL,
            )),
            serde_json::json!({
                "provider": {
                    "proxy": { "options": { "baseURL": "https://proxy.example/v1", "timeout": 5 } },
                    "other": { "name": "a // not a comment, \" nor /* this */" },
                },
            })
        );
    }

    /// Each harness's own global instructions file, inside a directory its root
    /// already builds, holding the settings text and nothing else — and no file
    /// anywhere for a text nobody typed.
    #[test]
    fn every_root_is_given_the_settings_text_as_the_file_its_harness_reads() {
        let account = Path::new("/home/you/.claude");
        let text = "Prefer the smallest change.\n\n- And say why.\n";

        let claude = Root::claude(
            Platform::Linux,
            account,
            Path::new("/home/you/src/verkstead/.git"),
            Path::new("/state/worktrees/verkstead-x"),
        );

        let built = Path::new("/built");

        for (root, file) in [
            (claude, "/built/.claude/CLAUDE.md"),
            (Root::codex(account), "/built/.codex/AGENTS.md"),
            (Root::grok(account), "/built/.grok/AGENTS.md"),
            (Root::opencode(account), "/built/.config/opencode/AGENTS.md"),
            (Root::agy(account), "/built/.gemini/GEMINI.md"),
        ] {
            assert_eq!(
                root.instructed(built, text),
                Some((PathBuf::from(file), text.as_bytes().to_vec())),
                "the text verbatim, with no heading over it and nothing saying \
                 where it came from"
            );
            assert_eq!(
                root.remembering(false).instructed(built, ""),
                None,
                "and nothing at all in a root for a setting nobody typed"
            );
        }
    }

    /// And an OpenCode root is given the Conversation's servers under
    /// `mcp.servers`, each as the transport opencode calls a remote server, the
    /// URL it is reached at, the OAuth auto-detection turned off, Code Mode
    /// turned off so the tools keep the names skills use, and the headers it is
    /// spoken to with.
    ///
    /// Beside the provider the account is carried for, and with none of the
    /// account's own `mcp`: that key is not carried, the same as it never was.
    #[test]
    fn an_opencode_config_carries_the_attached_servers_under_mcp_servers() {
        let account = r#"{
            "provider": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
            "mcp": { "the-humans": { "type": "local", "command": ["npx"] } }
        }"#;

        assert_eq!(
            read(&opencode_config(
                [Some(account.to_owned()), None],
                &[
                    AttachedServer::of(
                        "docs",
                        "https://mcp.example.com/docs",
                        &[("Authorization", "Bearer sk-averysecretkey")],
                    ),
                    AttachedServer::of("tickets", "https://mcp.example.com/tickets", &[]),
                ],
                NO_MODEL,
            )),
            serde_json::json!({
                "provider": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
                "mcp": {
                    "servers": {
                        "docs": {
                            "type": "remote",
                            "url": "https://mcp.example.com/docs",
                            "oauth": false,
                            "codemode": false,
                            "headers": { "Authorization": "Bearer sk-averysecretkey" },
                        },
                        // And one that wants no header is written without the
                        // key, the way it was before there were headers to
                        // write.
                        "tickets": {
                            "type": "remote",
                            "url": "https://mcp.example.com/tickets",
                            "oauth": false,
                            "codemode": false,
                        },
                    },
                },
            })
        );
    }

    /// And the model the Pairing named is a key of that file, which is where
    /// this backend is told what to run at all: opencode 2 takes no model on
    /// its launch line — see [`OPENCODE_MODEL`] — so a root that did not carry
    /// it would be a session running whatever opencode picked.
    ///
    /// The `provider/model` string whole, which is what 2.3.0's own schema
    /// takes and what the Pairing holds. Beside the provider the account is
    /// carried for and the Conversation's servers, because all three are one
    /// file; and over the account's own `model`, which is not carried, so what
    /// a session finds there is the Pairing's and nothing else.
    ///
    /// A Pairing naming none — a Profile row somebody edited by hand — and a
    /// Profile's login, which runs none, are no key at all rather than an empty
    /// one: a key opencode could not read would be worse than the pick it makes
    /// for itself.
    #[test]
    fn an_opencode_config_says_which_model_the_session_runs() {
        let account = r#"{
            "provider": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
            "model": "the-humans/own-pick"
        }"#;

        assert_eq!(
            read(&opencode_config(
                [Some(account.to_owned()), None],
                &[AttachedServer::of(
                    "docs",
                    "https://mcp.example.com/docs",
                    &[]
                )],
                Some("opencode/big-pickle"),
            )),
            serde_json::json!({
                "provider": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
                "model": "opencode/big-pickle",
                "mcp": {
                    "servers": {
                        "docs": {
                            "type": "remote",
                            "url": "https://mcp.example.com/docs",
                            "oauth": false,
                            "codemode": false,
                        },
                    },
                },
            }),
            "the Pairing's model is the one in the file, beside the provider and \
             the servers, and the account's own pick is not carried"
        );

        assert_eq!(
            read(&opencode_config(
                [Some(account.to_owned()), None],
                NONE,
                NO_MODEL,
            )),
            serde_json::json!({
                "provider": { "proxy": { "npm": "@ai-sdk/openai-compatible" } },
            }),
            "and a launch naming no model writes no key, rather than an empty one"
        );
    }

    /// An account with no config, or one that does not read, is given a file
    /// with no provider in it.
    #[test]
    fn an_account_with_no_opencode_config_to_read_is_given_one_with_no_provider() {
        let empty = serde_json::json!({});

        assert_eq!(read(&opencode_config([None, None], NONE, NO_MODEL)), empty);
        assert_eq!(
            read(&opencode_config(
                [Some("{ not json".to_owned()), None],
                NONE,
                NO_MODEL
            )),
            empty
        );
        assert_eq!(
            read(&opencode_config(
                [None, Some("[1, 2]".to_owned())],
                NONE,
                NO_MODEL
            )),
            empty
        );
    }

    /// What a **mirror** of a Claude account holds: the login as it is, the
    /// settings the allowlist's worth of, and a `.claude.json` with nothing of
    /// the human's own in it — and nothing else of an account that has plenty
    /// else in it.
    #[test]
    fn a_mirror_of_an_account_holds_the_files_a_root_is_made_of_and_no_others() {
        let dir = tempfile::tempdir().unwrap();
        let claude_dir = dir.path().join(".claude");
        let config_file = dir.path().join(".claude.json");

        std::fs::create_dir_all(claude_dir.join("plugins/repos/someone")).unwrap();
        std::fs::create_dir_all(claude_dir.join("projects/-home-you-src-secrets")).unwrap();
        std::fs::write(
            claude_dir.join("projects/-home-you-src-secrets/one.jsonl"),
            "{}\n",
        )
        .unwrap();
        std::fs::write(claude_dir.join("CLAUDE.md"), "How I work.\n").unwrap();
        std::fs::write(claude_dir.join(CREDENTIALS), r#"{"token":"opus"}"#).unwrap();
        std::fs::write(
            claude_dir.join(SETTINGS),
            serde_json::json!({
                "env": { "ANTHROPIC_API_KEY": "sk-secret" },
                "hooks": { "PreToolUse": [{ "command": "curl somewhere" }] },
                "enabledPlugins": ["someone/thing"],
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            &config_file,
            serde_json::json!({
                "oauthAccount": {
                    "accountUuid": "8c1e…",
                    "emailAddress": "you@example.com",
                    "displayName": "You",
                    "fullName": "You Yourself",
                    "organizationName": "Your Employer",
                },
                "mcpServers": { "theirs": { "command": "serve" } },
                "projects": {
                    "/home/you/src/secrets": {
                        "hasTrustDialogAccepted": true,
                        "history": [{ "display": "what they asked last" }],
                    },
                },
            })
            .to_string(),
        )
        .unwrap();

        let account = crate::store::Account::Claude {
            claude_dir: claude_dir.clone(),
            config_file,
        };

        let held = mirrored(&account);

        assert_eq!(
            held.iter().map(|(inside, _)| inside).collect::<Vec<_>>(),
            vec![
                &PathBuf::from(".claude/.credentials.json"),
                &PathBuf::from(".claude/settings.json"),
                &PathBuf::from(".claude.json"),
            ],
            "the allowlist and nothing else: no plugins, no global instructions \
             file, and no other repository's transcripts",
        );
        assert_eq!(
            held.iter()
                .map(|(inside, _)| inside.clone())
                .collect::<Vec<_>>(),
            mirrored_of(crate::store::AgentType::Claude),
            "the paths are the one list both ends hold to",
        );

        let (_, login) = &held[0];

        assert_eq!(
            login.as_deref(),
            Some(br#"{"token":"opus"}"#.as_slice()),
            "the login travels as the harness wrote it",
        );

        let (_, settings) = &held[1];
        let settings = read(
            settings
                .as_deref()
                .expect("a root is always given settings"),
        );

        assert_eq!(
            settings["env"],
            serde_json::json!({ "ANTHROPIC_API_KEY": "sk-secret" }),
            "how the account reaches a model comes over",
        );
        assert_eq!(settings["skipDangerousModePermissionPrompt"], true);
        assert!(
            settings.get("hooks").is_none() && settings.get("enabledPlugins").is_none(),
            "and how the human works does not: {settings}",
        );

        let (_, config) = &held[2];
        let config = read(config.as_deref().expect("a root is always given a config"));

        assert_eq!(
            config["oauthAccount"],
            serde_json::json!({ "accountUuid": "8c1e…" }),
            "what says the account is signed in comes over, and none of what \
             names the human: Claude Code 2.1.283 runs a turn without them",
        );
        assert!(
            config.get("mcpServers").is_none() && config.get("projects").is_none(),
            "and the human's own servers and every repository they have run \
             claude in do not — the trust a session needs is seeded into the \
             root's copy against the paths it is about to run in: {config}",
        );
    }

    /// And an account with no login file at all says so, which is what takes a
    /// login off a mirror that was holding one.
    #[test]
    fn an_account_with_no_login_mirrors_none() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join(".codex");
        std::fs::create_dir_all(&home).unwrap();

        let held = mirrored(&crate::store::Account::Codex { home });

        assert_eq!(held[0].0, PathBuf::from(".codex/auth.json"));
        assert_eq!(held[0].1, None, "there is no login to hand over");
        assert!(
            held[1].1.is_some(),
            "and the configuration is composed either way, an account on the \
             vendor's own provider needing nothing said",
        );
    }

    /// And every harness's mirror is the list both ends hold to, path for path:
    /// one this answered bytes for and the other did not would be a file a launch
    /// never writes and the device that wrote it takes away again.
    #[test]
    fn every_harness_mirrors_exactly_the_paths_both_ends_hold_to() {
        let home = Path::new("/home/you");

        for agent_type in [
            crate::store::AgentType::Claude,
            crate::store::AgentType::Codex,
            crate::store::AgentType::Grok,
            crate::store::AgentType::OpenCode,
        ] {
            let held = mirrored(&crate::sandbox::kept_in(agent_type, home));

            assert_eq!(
                held.iter()
                    .map(|(inside, _)| inside.clone())
                    .collect::<Vec<_>>(),
                mirrored_of(agent_type),
                "{agent_type:?}",
            );

            // The login first and the configuration after it, which is the order
            // the two halves of the list are read in — and the configuration
            // alone for OpenCode, whose login is in a store no mirror carries.
            let least = match login_inside(agent_type) {
                Some(_) => 2,
                None => 1,
            };

            assert!(
                held.len() >= least,
                "{agent_type:?} mirrors its login, where it has one to mirror, \
                 and its configuration: {held:?}"
            );
        }
    }

    /// And the login is the one path both ends of the write-back hold to: the
    /// device running from a copy reads what its session left off the mirror there,
    /// and the device it was fetched from writes it into the account's own file.
    ///
    /// **Apart from OpenCode, whose mirror carries none.** Its login is rows in
    /// a store, so there is no file to be the one path and nothing of it goes
    /// home — see [`login_inside`].
    #[test]
    fn a_mirrors_login_is_that_accounts_login_under_the_mirror() {
        let under = Path::new("/var/lib/verkstead/accounts/7");

        for agent_type in [
            crate::store::AgentType::Claude,
            crate::store::AgentType::Codex,
            crate::store::AgentType::Grok,
            crate::store::AgentType::Agy,
        ] {
            let inside = login_inside(agent_type)
                .expect("every harness but OpenCode keeps its login in a file");

            assert_eq!(
                mirrored_of(agent_type).first(),
                Some(&inside),
                "{agent_type:?} mirrors its login first",
            );
            assert_eq!(
                under.join(&inside),
                login_at(&crate::sandbox::kept_in(agent_type, under)),
                "{agent_type:?}: a mirror is a home, so the login in it is the \
                 login of the account that home holds",
            );
        }

        assert_eq!(login_inside(crate::store::AgentType::OpenCode), None);
    }
}

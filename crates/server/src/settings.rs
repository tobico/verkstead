//! The settings files: what Verkstead is told, rather than what it finds.
//!
//! GitHub auth used to be whatever happened to sit in the service's home — the
//! host's `~/.config/gh`, bound into every sandbox and hoped to be logged in.
//! That is credentials by accident: nobody says which account a session runs
//! as, nothing says whether one is configured at all, and the failure arrives
//! inside a sandbox as `gh` claiming it has never heard of the machine.
//!
//! So the credentials are said instead, in files of Verkstead's own under the
//! Data Directory beside the database. Two of them, split by whether what is in
//! them is secret rather than by what it configures. `secrets.yaml` is the one
//! with anything secret in it:
//!
//! ```yaml
//! author_tokens:
//!   3f2c9a4e-8d1b-4c7a-9e2f-5b6d7c8e9f01:
//!     b357e557-3716-4ea6-a3a8-d904c92c5eac: ghp_...
//! mcp_headers:
//!   9c1d7e52-4b3a-5f08-8e6d-2a7c0b9f3e14:
//!     Authorization: Bearer ...
//! plugin_secrets:
//!   0b6f6b7e-5c3a-4d0e-9a51-2f7d8c1e4a90:
//!     token: glpat-...
//! ```
//!
//! and `config.yaml` is the one that could be read over anybody's shoulder:
//!
//! ```yaml
//! rust_build_cache:
//!   enabled: true
//!   size: 30G
//! languages:
//!   rust:
//!     enabled: true
//!     size: 30G
//!   dotnet:
//!     enabled: false
//!   conda:
//!     label: conda
//!     env:
//!       CONDA_PKGS_DIRS: "{stores}/conda"
//! at_once:
//!   roadmap_stages: 3
//!   conversations: 4
//! session_memory_ceiling: 8G
//! sandbox_binds:
//!   - /var/cache/verkstead-node
//!   - verkstead=/var/cache/verkstead-cargo
//! session_path:
//!   - /home/you/.local/bin
//! kept_by:
//!   device: 86f1933fecb070cbee865fbb84819d14
//!   fingerprint: "3F:0A:…"
//!   at: 172.24.80.1:8423
//! ```
//!
//! Who a session commits as is said here for the reason the token is: it used
//! to be found — the host's `~/.gitconfig`, bound into every sandbox — and an
//! identity nobody chose is one nobody can see they have chosen. Both files are
//! read at the moment they are needed rather than held from startup, so
//! anything saved through the settings page applies to the next session without
//! a restart, and a running session keeps what it started with.
//!
//! **There may be more than one of them**: a list of [`Author`]s, each keyed by
//! a uuid, with its token in the other file under that uuid (ADR-0025). The
//! uuid is what a Repo records, so the display name is free to change. An
//! installation from before the list wrote one `git_author` and one
//! `github_token`, and the first start moves them into it as one Author — see
//! [`Settings::moving_the_single_author`] — so the files have one shape.
//!
//! **And the list is not in `config.yaml` any more.** An Author is a
//! **Replicated record** in the database, the cluster's rather than this
//! device's (ADR-0028): the `authors:` key a file from before held is taken up
//! into the table once, under the uuids it carried, and gone from the file
//! after — see [`crate::replicating::authors`]. The records are held in memory
//! for these files' readers — see [`Settings::holding_authors`] — and a key
//! written back into the file by hand is ignored, the log saying so. The
//! token stays here, under the uuid.
//!
//! **Nor are the Instructions**, one replicated text for the cluster, newest
//! write winning: an `instructions:` key is taken up once and dropped the same
//! way — see [`crate::replicating::instructions`] and
//! [`Settings::holding_instructions`].
//!
//! **Nor are the declared MCP servers**, a record each under a uuid: the
//! `mcp_servers:` key is taken up once and dropped, and the header values in
//! the other file are keyed by the declaration's uuid rather than its name
//! from the same move on — see [`crate::replicating::mcp_servers`] and
//! [`Settings::holding_mcp_servers`].
//!
//! **Nor are the work settings**, each a **Replicated record** of its own
//! (ADR-0033): how a conflict is resolved, whether Done shares the record to
//! the pull request, the comments a review never addresses, what becomes of an
//! archived Conversation, and whether a roadmap's stages run side by side.
//! Each key is taken up once and dropped the same way, under a marker of its
//! own, and a key written back by hand is ignored — see
//! [`crate::replicating::work_settings`],
//! [`Settings::holding_conflict_resolution`],
//! [`Settings::holding_share_on_done`],
//! [`Settings::holding_ignored_comments`], [`Settings::holding_cleanup`] and
//! [`Settings::holding_stages_side_by_side`]. What stays in this file is what
//! is about this machine rather than about the work — the two at-once numbers
//! the last of those is a switch over among them, which is why that one key
//! leaves the `at_once:` block and the block stays.
//!
//! **Nothing here is ever an error.** A file that is not there, one that is
//! empty, and one nothing can parse all come back as nothing configured: the
//! consequence of no token is `gh` inside saying it is not logged in, and of no
//! author is git inside asking to be told who you are, where the consequence of
//! refusing would be a session that never starts. The malformed case is logged,
//! because a file the human wrote and Verkstead cannot read is the one of the
//! three they would want telling about.
//!
//! Which is why `languages` is written the way it is: an absent entry, an
//! absent file and an unparseable one all mean a language is on at its default
//! size. One entry per language, merged key by key over the descriptors
//! embedded in the binary — see [`crate::languages`], which is the grammar and
//! the built-ins both. It is here rather than on the command line because it is
//! the one sandbox control the human may reasonably want to reach from a phone,
//! and because a descriptor is the sort of thing somebody hand-edits — see
//! [`crate::build_cache`] for what Rust's entry switches.
//!
//! `enabled` and `size` are keys of the same entry, taken up once into the
//! record of the Language plugin it is drawn as, and the settings page writes
//! no key of any entry, so an installer's own survive a save. And an entry
//! nothing here could read survives one too, as the text it was written in:
//! the language falls back to the descriptor Verkstead ships, its plugin's
//! row says why, and the file is still the installer's to fix.
//!
//! `rust_build_cache` is where Rust's two used to be said, and it is **read
//! and never written**: a `config.yaml` from before the map says exactly what
//! it always did, the map wins where both say something, and the first save
//! from the settings page carries what it said into the map and leaves the key
//! out of the file — see [`RustBuildCache`].
//!
//! `cleanup` is read that way too — and it is **read and never written**, the
//! whole block being a record now — and it is the one section here whose two
//! halves fall back the two different ways: the trim is on at three days with
//! nothing said, because what it takes is what nobody opens twice, and the
//! delete is off at thirty, because it is the one thing in Verkstead that
//! forgets — see [`Cleanup`], and [`crate::cleanup`] for the sweep that reads
//! it on every pass.
//!
//! `at_once` is written that way as well, and it is the one section here about
//! *how much* Verkstead runs rather than about what it runs or what it is told.
//! Two numbers, because there are two limits and both are in force:
//! `roadmap_stages` is how many stages of one roadmap may be under way together,
//! three where nobody has said otherwise — see [`AtOnce`], and
//! [`crate::continuing::begin`], which holds every start to it — and
//! `conversations` is how many Conversations take a place across the **whole
//! server**, whatever roadmap or Process they belong to, four where nobody has
//! said otherwise. The second sits beside the first so that one roadmap cannot
//! take the whole server by default, and it is there for the machine rather than
//! for the human: a stage may be a heavy build and a test run, and the hardware
//! is shared by everything the server runs. Both are a whole number of at least
//! one, because a limit that would start nothing is not a state worth having —
//! the settings page refuses one, and a hand-edit that wrote one is read as a key
//! nobody set, which is the default again.
//!
//! **And `stages_side_by_side` in front of the first of the two** — **read and
//! never written**, being a record now, and the one key of this block that is
//! not about this machine. It is a switch rather than a number: unset or
//! false, a roadmap runs **one stage at a time** whatever its lines declare,
//! and only `true` lets its stages run side by side at all. Off where nobody
//! has said, unlike everything else in this section, because a fanned-out
//! roadmap's branches are several stacks to put back into one sequence before
//! they can merge and that costs more than the fan-out buys — ADR-0031.
//! `roadmap_stages` keeps its value while the switch is off and nothing
//! consults it; the switch is what says whether a roadmap has one place or
//! that many — which is a decision about how the work is done and so the whole
//! cluster's, where the number it bounds is one machine's capacity.
//!
//! `conflict_resolution` is read that way too — and it is **read and never
//! written**, being a record now: the default it falls back to is the safe
//! half of the choice, a conflicted pull request having its base merged in
//! rather than its branch rebased and force-pushed. One Repo may say
//! otherwise — that override is a fact about the Repo and lives in the store
//! beside it, not here.
//!
//! `session_memory_ceiling` is written that way as well, and it is the one key
//! here that is **this device alone's**: how much memory one session may take
//! before the kernel ends it (ADR-0032). An absent key, an absent file, an empty
//! value and a figure nothing can read as a size all mean the device's own
//! default, which the packaged module passes and which is 8 GB where nothing did.
//! Read at the moment a session spawns, the way the build cache's size is, so a
//! figure changed from a phone applies to the next session and leaves whatever is
//! running alone. Not replicated, unlike the work settings: what a session may
//! take is a fact about the machine it is taken from, and one number would be
//! wrong on every other device of a cluster.
//!
//! And `share_on_done` is read that way too — **read and never written**, being
//! a record beside it — and it defaults the other way about: the three ways of
//! saying nothing all mean **off**. The other defaults here are the answer a
//! human would have chosen anyway; this one publishes a gist under their own
//! account and comments on a pull request other people read, and neither is a
//! thing to do to somebody who has never been to the settings page — see
//! [`Config::share_on_done`].
//!
//! And `kept_by` is the one key here that says what this Verkstead *is* rather
//! than how it works: an **Annex**, and which device is its **Keeper**
//! (ADR-0024). An Annex is told that and never finds it out, so it is written
//! into the file before the Annex first starts, by the one party that can read
//! both Data Directories — and never drawn on the settings page, which keeps it
//! through a save the way it keeps `session_path`. See [`KeptBy`].

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use regex::Regex;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::languages::Languages;
use crate::store::ConflictResolution;

/// What the secrets file is called inside the Data Directory. Fixed rather than
/// configurable, for the reason the database's name is: the directory is what an
/// operator points Verkstead at, and what is in it is Verkstead's to name.
const SECRETS: &str = "secrets.yaml";

/// And what the other one is called: everything configured that is nobody's
/// secret.
const CONFIG: &str = "config.yaml";

/// What `secrets.yaml` is written as: readable and writable by the account
/// Verkstead runs under, and by nothing else on the machine. A GitHub token is
/// a password to every repository the human can reach, and a file holding one
/// that any process could read would undo the point of saying it here rather
/// than leaving it in a home directory.
const SECRET_MODE: u32 = 0o600;

/// And what `config.yaml` is written as, which is the ordinary thing: a name and
/// an email address are on every commit either of them ever makes.
///
/// What everything else Verkstead writes under the Data Directory is written as
/// too — see [`write_atomically`], whose one caller outside this module is the
/// record a container is swept by.
pub(crate) const ORDINARY_MODE: u32 = 0o644;

/// Where the settings files are: the Data Directory, and nothing else to hold.
///
/// A handle rather than the contents, because the contents are read afresh every
/// time they are asked for — see this module's own documentation.
#[derive(Debug, Clone)]
pub struct Settings {
    dir: PathBuf,

    /// What this device holds in memory beside the files: the Authors'
    /// records — see [`Held`].
    held: Arc<Held>,
}

/// What one Data Directory's handles hold in memory between them.
#[derive(Debug, Default)]
struct Held {
    /// The live Author records out of the database, as last laid down — see
    /// [`Settings::holding_authors`]. `None` until they first are, which is a
    /// start before the Authors were taken up into the database, and the one
    /// moment `config.yaml`'s `authors:` is still read.
    authors: RwLock<Option<Vec<Recorded>>>,

    /// Whether the log has been told that `config.yaml` holds an `authors:`
    /// key nothing reads any more — once per run, rather than at every read.
    ignoring_said: AtomicBool,

    /// And the Instructions text out of its record, the same way — see
    /// [`Settings::holding_instructions`]. `None` until it first is, and an
    /// empty text where there is no record or the record was cleared.
    instructions: RwLock<Option<String>>,

    /// And whether the log has been told about an `instructions:` key nothing
    /// reads any more.
    ignoring_instructions_said: AtomicBool,

    /// And how a conflict is resolved, out of its record — see
    /// [`Settings::holding_conflict_resolution`]. The outer `None` until it
    /// first is, and the inner one where there is no record, which is nobody
    /// anywhere having picked and so a merge.
    conflict_resolution: RwLock<Option<Option<ConflictResolution>>>,

    /// And whether the log has been told about a `conflict_resolution:` key
    /// nothing reads any more.
    ignoring_resolution_said: AtomicBool,

    /// And whether Done shares the record to the pull request, out of its
    /// record — see [`Settings::holding_share_on_done`]. `None` until it first
    /// is, and `false` where there is no record, which is nobody anywhere
    /// having ticked.
    share_on_done: RwLock<Option<bool>>,

    /// And whether the log has been told about a `share_on_done:` key nothing
    /// reads any more.
    ignoring_sharing_said: AtomicBool,

    /// And the comments a review never addresses, out of their one record —
    /// see [`Settings::holding_ignored_comments`]. `None` until they first
    /// are, and an empty list where there is no record or the last rule was
    /// taken off.
    ignored_comments: RwLock<Option<Vec<IgnoreRule>>>,

    /// And whether the log has been told about an `ignored_comments:` key
    /// nothing reads any more.
    ignoring_rules_said: AtomicBool,

    /// And what becomes of an archived Conversation, out of its one record —
    /// see [`Settings::holding_cleanup`]. `None` until it first is, and the
    /// block nothing said where there is no record, which is nobody anywhere
    /// having chosen either step.
    cleanup: RwLock<Option<Cleanup>>,

    /// And whether the log has been told about a `cleanup:` block nothing
    /// reads any more.
    ignoring_cleanup_said: AtomicBool,

    /// And whether a roadmap's stages may run side by side, out of its own
    /// record — see [`Settings::holding_stages_side_by_side`]. `None` until it
    /// first is, and `false` where there is no record, which is nobody
    /// anywhere having ticked.
    side_by_side: RwLock<Option<bool>>,

    /// And whether the log has been told about a `stages_side_by_side:` key
    /// nothing reads any more. The two numbers beside it in that block are
    /// read out of the file as they always were: they are facts about this
    /// machine rather than work settings (ADR-0033).
    ignoring_side_by_side_said: AtomicBool,

    /// And the live MCP server declarations out of their records, the same
    /// way — see [`Settings::holding_mcp_servers`]. `None` until they first
    /// are.
    mcp_servers: RwLock<Option<Vec<McpServer>>>,

    /// And whether the log has been told about an `mcp_servers:` key nothing
    /// reads any more.
    ignoring_servers_said: AtomicBool,

    /// And what the built-in Language plugins' records say of their
    /// languages — see [`Settings::holding_plugin_languages`]. `None` until
    /// they first are.
    plugin_languages: RwLock<Option<crate::languages::Held>>,

    /// And the languages the installed Language plugins loaded here provide —
    /// see [`Settings::holding_installed_languages`]. Empty until a load has
    /// read them.
    installed_languages: RwLock<Vec<(String, crate::languages::Provided)>>,
}

/// Every Data Directory's held lists, so that every handle on one directory
/// reads the same — see [`Settings::holding_authors`].
static HELD: LazyLock<Mutex<HashMap<PathBuf, Arc<Held>>>> = LazyLock::new(Mutex::default);

impl Settings {
    /// The settings files kept in `data_dir`, beside the database.
    pub fn in_data_dir(data_dir: &Path) -> Settings {
        let held = HELD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(data_dir.to_owned())
            .or_default()
            .clone();

        Settings {
            dir: data_dir.to_owned(),
            held,
        }
    }

    /// Hold `authors` as every Author there is: the live records of the
    /// database's table, in the order they were first written down, for
    /// [`Settings::config`] to lay over whatever `config.yaml` says.
    ///
    /// **Held in memory rather than read off the store**, because the store is
    /// the one thing here that cannot be read where an Author is resolved: a
    /// `gh` call and a sandbox are composed on blocking threads, from these
    /// files alone. What writes the table — a write here, or a member's records
    /// merged — is what hands the records on here, after every write — see
    /// [`crate::replicating::authors`].
    ///
    /// **One per Data Directory rather than one per handle**: the workbench,
    /// the sandbox's agents and the server's own `gh` each hold a handle made
    /// of the same directory, and an Author written through one is an Author
    /// to all three.
    ///
    /// **And from then on `config.yaml` is not read for Authors**: the table is
    /// the whole of them, and an `authors:` key written into the file by hand
    /// is ignored, the log saying so once.
    pub fn holding_authors(&self, authors: Vec<Recorded>) {
        *self
            .held
            .authors
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(authors);
    }

    /// Forget the Authors held, as a new start of the server would find them.
    #[cfg(test)]
    pub(crate) fn forgetting_the_authors(&self) {
        *self
            .held
            .authors
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held.ignoring_said.store(false, Ordering::Relaxed);
    }

    /// Whether the Authors are held off the database's table yet — see
    /// [`Settings::holding_authors`].
    pub fn holds_authors(&self) -> bool {
        self.held
            .authors
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `text` as the Instructions every session is given: the text of
    /// its record in the database's table, for [`Settings::config`] to lay
    /// over whatever `config.yaml` says — held for the reason the Authors are,
    /// a Built Root being composed on a blocking thread from these files alone.
    ///
    /// **And from then on `config.yaml` is not read for it**: an
    /// `instructions:` key written into the file by hand is ignored, the log
    /// saying so once — see [`crate::replicating::instructions`].
    pub fn holding_instructions(&self, text: String) {
        *self
            .held
            .instructions
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(text);
    }

    /// Forget the Instructions held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_the_instructions(&self) {
        *self
            .held
            .instructions
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_instructions_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the Instructions are held off their record yet — see
    /// [`Settings::holding_instructions`].
    pub fn holds_instructions(&self) -> bool {
        self.held
            .instructions
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `resolution` as how a conflicted pull request is resolved where
    /// its Repo says nothing: what its record says, or `None` where there is
    /// no record — nobody of the cluster having picked, which is a merge.
    ///
    /// Held for the reason the Instructions are, and laid over the file by
    /// [`Settings::config`].
    ///
    /// **And from then on `config.yaml` is not read for it**: a
    /// `conflict_resolution:` key written into the file by hand is ignored,
    /// the log saying so once — see [`crate::replicating::work_settings`].
    pub fn holding_conflict_resolution(&self, resolution: Option<ConflictResolution>) {
        *self
            .held
            .conflict_resolution
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(resolution);
    }

    /// Forget the strategy held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_the_conflict_resolution(&self) {
        *self
            .held
            .conflict_resolution
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_resolution_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the strategy is held off its record yet — see
    /// [`Settings::holding_conflict_resolution`].
    pub fn holds_conflict_resolution(&self) -> bool {
        self.held
            .conflict_resolution
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `on` as whether Done shares the record to the pull request: what
    /// its record says, or `false` where there is no record — nobody of the
    /// cluster having ticked, which is off.
    ///
    /// Held and laid over the file the way the strategy above it is, and from
    /// then on a `share_on_done:` key written in by hand is ignored, the log
    /// saying so once.
    pub fn holding_share_on_done(&self, on: bool) {
        *self
            .held
            .share_on_done
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(on);
    }

    /// Forget the switch held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_share_on_done(&self) {
        *self
            .held
            .share_on_done
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_sharing_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the switch is held off its record yet — see
    /// [`Settings::holding_share_on_done`].
    pub fn holds_share_on_done(&self) -> bool {
        self.held
            .share_on_done
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `rules` as the comments a review is never to address: what their
    /// one record says, or empty where there is no record — nobody of the
    /// cluster having written one, which is no comment ignored.
    ///
    /// Held and laid over the file the two above it are, and from then on an
    /// `ignored_comments:` key written in by hand is ignored, the log saying
    /// so once.
    pub fn holding_ignored_comments(&self, rules: Vec<IgnoreRule>) {
        *self
            .held
            .ignored_comments
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(rules);
    }

    /// Forget the rules held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_the_ignored_comments(&self) {
        *self
            .held
            .ignored_comments
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_rules_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the rules are held off their record yet — see
    /// [`Settings::holding_ignored_comments`].
    pub fn holds_ignored_comments(&self) -> bool {
        self.held
            .ignored_comments
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `cleanup` as what becomes of an archived Conversation: what its one
    /// record says, both steps together, or the block nothing said where there
    /// is no record — nobody of the cluster having chosen either step, which is
    /// a trim at three days and no delete.
    ///
    /// Held and laid over the file the three above it are, and from then on a
    /// `cleanup:` block written in by hand is ignored, the log saying so once.
    pub fn holding_cleanup(&self, cleanup: Cleanup) {
        *self
            .held
            .cleanup
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cleanup);
    }

    /// Forget the Cleanup held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_the_cleanup(&self) {
        *self
            .held
            .cleanup
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_cleanup_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the Cleanup is held off its record yet — see
    /// [`Settings::holding_cleanup`].
    pub fn holds_cleanup(&self) -> bool {
        self.held
            .cleanup
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `on` as whether a roadmap's stages may run side by side: what its
    /// one record says, or the off where there is no record — nobody of the
    /// cluster having ticked, which is the cheaper of the two answers to be
    /// handed by a Verkstead nobody has been to (ADR-0031).
    ///
    /// Held and laid over the file the four above it are, and from then on a
    /// `stages_side_by_side:` key written into the `at_once:` block by hand is
    /// ignored, the log saying so once. **The two numbers in that block are
    /// untouched by this**: they are facts about this machine, read off this
    /// machine's file and written back to it — see [`AtOnce`].
    pub fn holding_stages_side_by_side(&self, on: bool) {
        *self
            .held
            .side_by_side
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(on);
    }

    /// Forget the switch held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_stages_side_by_side(&self) {
        *self
            .held
            .side_by_side
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_side_by_side_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the switch is held off its record yet — see
    /// [`Settings::holding_stages_side_by_side`].
    pub fn holds_stages_side_by_side(&self) -> bool {
        self.held
            .side_by_side
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Hold `servers` as every MCP server declared: the live records of the
    /// database's table, each carrying its uuid, in the order they were first
    /// written down — for [`Settings::config`] to lay over whatever
    /// `config.yaml` says, for the reason the Authors are held.
    ///
    /// **And from then on `config.yaml` is not read for them**: an
    /// `mcp_servers:` key written into the file by hand is ignored, the log
    /// saying so once — see [`crate::replicating::mcp_servers`].
    pub fn holding_mcp_servers(&self, servers: Vec<McpServer>) {
        *self
            .held
            .mcp_servers
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(servers);
    }

    /// Hold `held` as what the built-in Language plugins' records say — which
    /// languages are unticked, and the size each was saved at — for
    /// [`Settings::config`] to lay beside whatever `config.yaml` says.
    ///
    /// **And from then on a built-in language's `enabled` and `size` in
    /// `config.yaml` are not read**: the plugin's tick is its switch and its
    /// `size` setting its size, cluster-wide — see
    /// [`crate::replicating::plugins::taken_up`] and
    /// [`crate::languages::configured`].
    pub fn holding_plugin_languages(&self, held: crate::languages::Held) {
        *self
            .held
            .plugin_languages
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(held);
    }

    /// Hold the languages the installed Language plugins loaded here provide,
    /// each beside its plugin's uuid, in the order they were installed — what
    /// the next [`crate::replicating::plugins::held`] lays beside the
    /// built-ins'. Set by every load, so a plugin unticked or in trouble takes
    /// its languages with it.
    pub fn holding_installed_languages(
        &self,
        installed: Vec<(String, crate::languages::Provided)>,
    ) {
        *self
            .held
            .installed_languages
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = installed;
    }

    /// And those languages, as the last load left them.
    pub fn installed_languages(&self) -> Vec<(String, crate::languages::Provided)> {
        self.held
            .installed_languages
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Forget the declarations held, as a new start of the server would.
    #[cfg(test)]
    pub(crate) fn forgetting_the_mcp_servers(&self) {
        *self
            .held
            .mcp_servers
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.held
            .ignoring_servers_said
            .store(false, Ordering::Relaxed);
    }

    /// Whether the declarations are held off their records yet — see
    /// [`Settings::holding_mcp_servers`].
    pub fn holds_mcp_servers(&self) -> bool {
        self.held
            .mcp_servers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Where `secrets.yaml` is, which is what writes it and what says so on a
    /// settings page.
    pub fn secrets_path(&self) -> PathBuf {
        self.dir.join(SECRETS)
    }

    /// Where `config.yaml` is, which is the same to a settings page.
    pub fn config_path(&self) -> PathBuf {
        self.dir.join(CONFIG)
    }

    /// What `secrets.yaml` holds now.
    ///
    /// Blocking, and called where blocking is allowed: a session's sandbox is
    /// built on a blocking thread already, because git is asked about the
    /// worktree there.
    pub fn secrets(&self) -> Secrets {
        let path = self.secrets_path();
        let Some(text) = text_of(&path) else {
            return Secrets::default();
        };

        Secrets::read(&text).unwrap_or_else(|error| {
            unreadable(&path, &error);
            Secrets::default()
        })
    }

    /// And what `config.yaml` holds now, read the same way and at the same
    /// moment: the pair is what a session's git is configured out of, so they
    /// are decided together.
    ///
    /// **With the table's Authors in place of the file's**, once they are held,
    /// which is the one list a Repo's Author is resolved out of — see
    /// [`Config::author_of`]. Where one holds a token, the other file is read
    /// too, for whether this device's copy is here yet — see
    /// [`Config::token_awaited`].
    pub fn config(&self) -> Config {
        let path = self.config_path();

        let mut config = match text_of(&path) {
            None => Config::default(),
            Some(text) => Config::read(&text).unwrap_or_else(|error| {
                unreadable(&path, &error);
                Config::default()
            }),
        };

        // The record's Instructions over the file's, once it is held, for the
        // reason the Authors below are.
        let instructions = self
            .held
            .instructions
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        if let Some(text) = instructions {
            if config.instructions.is_some()
                && !self
                    .held
                    .ignoring_instructions_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds an `instructions:` key, which is ignored: the \
                     Instructions are kept in the database now, and are edited on the \
                     settings page",
                );
            }

            config.instructions = prose_written(text);
        }

        // And the record's strategy over the file's, the same way — the
        // record's absence included, which is nobody of the cluster having
        // picked and so the merge the getter falls back to.
        let resolution = *self
            .held
            .conflict_resolution
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if let Some(resolution) = resolution {
            if config.conflict_resolution.is_some()
                && !self
                    .held
                    .ignoring_resolution_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds a `conflict_resolution:` key, which is ignored: how a \
                     conflict is resolved is kept in the database now, and is picked on the \
                     settings page",
                );
            }

            config.conflict_resolution = resolution;
        }

        // And the record's switch over the file's, the same way — `false`
        // where there is no record, which is the off a Verkstead nobody has
        // been to the settings page of is in.
        let sharing = *self
            .held
            .share_on_done
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if let Some(on) = sharing {
            if config.share_on_done.is_some()
                && !self
                    .held
                    .ignoring_sharing_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds a `share_on_done:` key, which is ignored: whether Done \
                     shares the record is kept in the database now, and is ticked on the \
                     settings page",
                );
            }

            config.share_on_done = Some(on);
        }

        // And the record's rules over the file's, the same way — empty where
        // there is no record, which is nobody having written one.
        let rules = self
            .held
            .ignored_comments
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        if let Some(rules) = rules {
            if !config.ignored_comments.is_empty()
                && !self.held.ignoring_rules_said.swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds an `ignored_comments:` key, which is ignored: the \
                     comments a review never addresses are kept in the database now, and are \
                     written on the settings page",
                );
            }

            config.ignored_comments = rules;
        }

        // And the record's Cleanup over the file's, the same way — the block
        // nothing said where there is no record, which is nobody of the cluster
        // having chosen either step.
        let cleanup = self
            .held
            .cleanup
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        if let Some(cleanup) = cleanup {
            if !config.cleanup.says_nothing()
                && !self
                    .held
                    .ignoring_cleanup_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds a `cleanup:` block, which is ignored: what becomes of an \
                     archived conversation is kept in the database now, and is set on the \
                     settings page",
                );
            }

            config.cleanup = cleanup;
        }

        // And the record's switch over the file's, the same way — off where
        // there is no record, which is nobody of the cluster having ticked.
        // The two numbers it stands over are left exactly as the file has
        // them: they are this machine's own (ADR-0033).
        let side_by_side = *self
            .held
            .side_by_side
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if let Some(on) = side_by_side {
            if config.at_once.stages_side_by_side.is_some()
                && !self
                    .held
                    .ignoring_side_by_side_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml's `at_once:` block holds a `stages_side_by_side:` key, which \
                     is ignored: whether a roadmap's stages run side by side is kept in the \
                     database now, and is ticked on the settings page",
                );
            }

            config.at_once.stages_side_by_side = Some(on);
        }

        // And the records' declarations over the file's, the same way.
        let servers = self
            .held
            .mcp_servers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        if let Some(servers) = servers {
            if !config.mcp_servers.is_empty()
                && !self
                    .held
                    .ignoring_servers_said
                    .swap(true, Ordering::Relaxed)
            {
                tracing::warn!(
                    path = %path.display(),
                    "config.yaml holds an `mcp_servers:` key, which is ignored: the MCP \
                     servers are kept in the database now, and are declared and removed on \
                     the settings page",
                );
            }

            config.mcp_servers = servers;
        }

        // And which built-in languages are off, and at what size, out of
        // their plugins' records.
        config.plugin_languages = self
            .held
            .plugin_languages
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        // The table's Authors over the file's, once there are any held: the
        // file was emptied of them as they were taken up, so an `authors:` key
        // in it now is a hand-edit nothing reads.
        let authors = self
            .held
            .authors
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();

        let Some(authors) = authors else {
            return config;
        };

        if !config.authors.is_empty() && !self.held.ignoring_said.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                path = %path.display(),
                "config.yaml holds an `authors:` key, which is ignored: the Authors are \
                 kept in the database now, and are added, edited and removed on the \
                 settings page",
            );
        }

        let secrets = authors
            .iter()
            .any(|recorded| !recorded.holds_tokens.is_empty())
            .then(|| self.secrets());

        config.awaited = authors
            .iter()
            .flat_map(|recorded| {
                recorded
                    .holds_tokens
                    .iter()
                    .map(move |forge| (recorded.author.id(), forge.as_str()))
            })
            .filter(|(id, forge)| {
                secrets
                    .as_ref()
                    .is_some_and(|secrets| secrets.author_token_on(id, forge).is_none())
            })
            .map(|(id, forge)| (id.to_owned(), forge.to_owned()))
            .collect();

        config.authors = authors
            .into_iter()
            .map(|recorded| recorded.author)
            .collect();

        config
    }

    /// When `secrets.yaml` was last written, or `None` where there is no file to
    /// have a time.
    ///
    /// The file's own modification time rather than a stamp kept beside the
    /// token, for the reason everything else here is read fresh: the file is the
    /// source of truth, and a stored stamp would go on claiming a day after a
    /// hand-edit moved the token.
    pub fn secrets_written_at(&self) -> Option<OffsetDateTime> {
        let written = std::fs::metadata(self.secrets_path())
            .ok()?
            .modified()
            .ok()?;

        Some(OffsetDateTime::from(written))
    }

    /// Write `secrets.yaml`, replacing whatever is there.
    ///
    /// Mode 0600 and atomically. The mode because a file holding a GitHub token
    /// has no business being readable by anything else on the machine, and
    /// atomically because the alternative is a window in which the file is
    /// truncated: a session spawning in that window would be one that quietly
    /// had no credentials, which is the failure this whole feature is about.
    ///
    /// Clearing writes an empty file rather than removing one. It says exactly
    /// what a missing file says — see [`Secrets::read`] — and leaving the file
    /// there keeps its mode, its ownership and the fact that this is where the
    /// token goes.
    ///
    /// **Cleared means nothing set at all, rather than no token.** There is
    /// more than one secret in this file now — the Windows session account's
    /// password is kept beside the token, written once by an elevated verb and
    /// never again — so emptying the file whenever the token is absent would
    /// take that password away the first time somebody cleared a token, and
    /// leave a machine whose sessions cannot start with nothing on the settings
    /// page to say why. What a caller hands in is the whole of what the file
    /// will hold, which is why the two ways of building one are both `with_` on
    /// the secrets already there — see [`Secrets::with_author_token`].
    pub fn save_secrets(&self, secrets: &Secrets) -> std::io::Result<()> {
        write_atomically(&self.secrets_path(), &secrets.text()?, SECRET_MODE)
    }

    /// And write `config.yaml`, the same way but readable: there is nothing in
    /// it that is anybody's secret, and a name and an address the machine's
    /// owner cannot read back would be an odd thing to insist on.
    ///
    /// **Never with an Author in it once they are held off the database**:
    /// whatever `config` says of them is the table's, read back by
    /// [`Settings::config`], and writing it into the file would be a second
    /// copy nothing reads.
    ///
    /// **And never with the Instructions, the MCP servers or any of the work
    /// settings in it once they are held**, for the same reason — see
    /// [`Settings::holding_instructions`], [`Settings::holding_mcp_servers`],
    /// [`Settings::holding_conflict_resolution`],
    /// [`Settings::holding_share_on_done`],
    /// [`Settings::holding_ignored_comments`],
    /// [`Settings::holding_cleanup`] and
    /// [`Settings::holding_stages_side_by_side`] — that last being one key of
    /// the `at_once:` block rather than the block, the two numbers in it being
    /// this machine's own.
    pub fn save_config(&self, config: &Config) -> std::io::Result<()> {
        let mut config = config.clone();

        if self.holds_authors() {
            config.authors = Vec::new();
        }

        if self.holds_instructions() {
            config.instructions = None;
        }

        if self.holds_mcp_servers() {
            config.mcp_servers = Vec::new();
        }

        if self.holds_conflict_resolution() {
            config.conflict_resolution = None;
        }

        if self.holds_share_on_done() {
            config.share_on_done = None;
        }

        if self.holds_ignored_comments() {
            config.ignored_comments = Vec::new();
        }

        if self.holds_cleanup() {
            config.cleanup = Cleanup::default();
        }

        // The one key of a block rather than the block: the two numbers beside
        // the switch are this machine's own and go on being written here.
        if self.holds_stages_side_by_side() {
            config.at_once.stages_side_by_side = None;
        }

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// Move the one `git_author` and `github_token` an installation from before
    /// the Author list wrote into that list, as one Author with a fresh uuid and
    /// no display name — and say which uuid that was, or `None` where nothing
    /// was moved.
    ///
    /// Run once at the serve, before anything reads an Author: after it the two
    /// files have one shape, the old keys being read and never written (see the
    /// `git_author` and `github_token` fields). Every other key in both files
    /// is read and written back as any save writes it.
    ///
    /// **Two writes, ordered so that stopping between them loses nothing.**
    /// `config.yaml` first, with the Author in it; then the token moved under
    /// its uuid. A start that stopped after the first finds a list and a
    /// `github_token` still standing, and the second half alone is what it
    /// does: the token goes to the first Author where that Author has none.
    ///
    /// **A file nothing can parse is left alone**, with the word in the log
    /// reading it always gives: it is the human's to fix, and a migration that
    /// rewrote it from nothing would throw away whatever they meant. A file
    /// that cannot be *written* is the one error, and a start should stop on
    /// it — the Data Directory is not one Verkstead can work in.
    pub fn moving_the_single_author(&self) -> std::io::Result<Option<String>> {
        let Some(mut config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(None);
        };
        let Some(secrets) = Self::parsed(&self.secrets_path(), Secrets::read) else {
            return Ok(None);
        };

        let single = &config.git_author;
        let said = single.name.is_some() || single.email.is_some();
        let mut minted = None;

        if config.authors.is_empty() && (said || secrets.github_token.is_some()) {
            let id = minted_uuid()?;

            config.authors.push(Author::of(
                id.clone(),
                None,
                single.name.clone(),
                single.email.clone(),
            ));
            self.save_config(&config)?;

            minted = Some(id);
        } else if said {
            // A list *and* the old key, which is a hand-edit: the list is what
            // is read, so the old key is only taken out of the file.
            self.save_config(&config)?;
        }

        if let Some(token) = secrets.github_token.clone() {
            let secrets = match config.authors.first() {
                Some(first) if secrets.author_token(first.id()).is_none() => {
                    secrets.with_author_token(first.id(), Some(token))
                }
                _ => secrets,
            };

            self.save_secrets(&secrets)?;
        }

        Ok(minted)
    }

    /// The Authors `config.yaml` holds as written, for taking them up into the
    /// database — or `None` where the file will not parse, which is the
    /// human's to fix rather than a list of nobody to take up.
    pub(crate) fn authors_as_written(&self) -> Option<Vec<Author>> {
        Self::parsed(&self.config_path(), Config::read).map(|config| config.authors)
    }

    /// Take the `authors:` key out of `config.yaml`, every other key as it
    /// stands, once its Authors are records — see
    /// [`crate::replicating::authors`]. Nothing is written where the file holds
    /// none, and a file that will not parse is left for the human, the way
    /// [`Settings::moving_the_single_author`] leaves one.
    pub(crate) fn dropping_the_authors(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.authors.is_empty() {
            return Ok(());
        }

        let config = Config {
            authors: Vec::new(),
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// The Instructions `config.yaml` holds as written, for taking them up into
    /// the database, and whether the file is an Annex's — or `None` where the
    /// file will not parse, which is the human's to fix.
    pub(crate) fn instructions_as_written(&self) -> Option<(String, bool)> {
        Self::parsed(&self.config_path(), Config::read).map(|config| {
            let kept = config.kept_by.is_some();
            (config.instructions.unwrap_or_default(), kept)
        })
    }

    /// Take the `instructions:` key out of `config.yaml`, every other key as
    /// it stands, once the text is a record — see
    /// [`crate::replicating::instructions`]. Nothing is written where the file
    /// holds none, and a file that will not parse is left for the human.
    pub(crate) fn dropping_the_instructions(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.instructions.is_none() {
            return Ok(());
        }

        let config = Config {
            instructions: None,
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// How `config.yaml` says a conflict is resolved as written, for taking
    /// it up into the database, and whether the file is an Annex's — or
    /// `None` where the file will not parse, which is the human's to fix.
    ///
    /// The key as it stands rather than what it falls back to: a file that
    /// never named a strategy takes nothing up, and so does one naming the
    /// merge every form writes on everybody's behalf — see
    /// [`crate::replicating::work_settings`].
    pub(crate) fn conflict_resolution_as_written(
        &self,
    ) -> Option<(Option<ConflictResolution>, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.conflict_resolution, config.kept_by.is_some()))
    }

    /// Take the `conflict_resolution:` key out of `config.yaml`, every other
    /// key as it stands, once the strategy is a record — see
    /// [`crate::replicating::work_settings`]. Nothing is written where the
    /// file holds none, and a file that will not parse is left for the human.
    pub(crate) fn dropping_the_conflict_resolution(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.conflict_resolution.is_none() {
            return Ok(());
        }

        let config = Config {
            conflict_resolution: None,
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// Whether `config.yaml` says Done shares the record as written, for
    /// taking it up into the database, and whether the file is an Annex's — or
    /// `None` where the file will not parse.
    ///
    /// The key as it stands rather than what it falls back to, and the default
    /// here is the off every form wrote on everybody's behalf: a file holding
    /// `false` takes nothing up — see [`crate::replicating::work_settings`].
    pub(crate) fn share_on_done_as_written(&self) -> Option<(Option<bool>, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.share_on_done, config.kept_by.is_some()))
    }

    /// Take the `share_on_done:` key out of `config.yaml`, every other key as
    /// it stands, once the switch is a record — see
    /// [`crate::replicating::work_settings`].
    pub(crate) fn dropping_share_on_done(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.share_on_done.is_none() {
            return Ok(());
        }

        let config = Config {
            share_on_done: None,
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// And the comments `config.yaml` says a review never addresses, as
    /// written — the whole list, with the rules the reading half drops already
    /// dropped — and whether the file is an Annex's.
    ///
    /// No form has ever written a rule on anybody's behalf, so what says this
    /// key was nobody's choice is its being empty.
    pub(crate) fn ignored_comments_as_written(&self) -> Option<(Vec<IgnoreRule>, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.ignored_comments, config.kept_by.is_some()))
    }

    /// Take the `ignored_comments:` key out of `config.yaml`, every other key
    /// as it stands, once the rules are a record — see
    /// [`crate::replicating::work_settings`].
    pub(crate) fn dropping_the_ignored_comments(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.ignored_comments.is_empty() {
            return Ok(());
        }

        let config = Config {
            ignored_comments: Vec::new(),
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// And what `config.yaml` says becomes of an archived Conversation, as
    /// written — the whole block, both steps together — and whether the file is
    /// an Annex's. `None` where the file will not parse, which is the human's
    /// to fix.
    ///
    /// The block as it stands rather than what each half falls back to: a file
    /// that never held one takes nothing up, and neither does one saying only
    /// what the defaults say, the pane having written both switches on
    /// everybody's behalf — see [`Cleanup::says_only_the_defaults`].
    pub(crate) fn cleanup_as_written(&self) -> Option<(Cleanup, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.cleanup, config.kept_by.is_some()))
    }

    /// Take the `cleanup:` block out of `config.yaml`, every other key as it
    /// stands, once it is a record — see
    /// [`crate::replicating::work_settings`]. Nothing is written where the file
    /// holds none, and a file that will not parse is left for the human.
    ///
    /// The block goes *absent* rather than empty, which is what
    /// [`Cleanup::says_nothing`] is on the field for: an empty mapping is a key
    /// the next start reads as still there.
    pub(crate) fn dropping_the_cleanup(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.cleanup.says_nothing() {
            return Ok(());
        }

        let config = Config {
            cleanup: Cleanup::default(),
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// And whether `config.yaml`'s `at_once:` block says a roadmap's stages may
    /// run side by side, as written — `None` inside the pair where the key is
    /// not there at all — and whether the file is an Annex's. `None` outright
    /// where the file will not parse, which is the human's to fix.
    ///
    /// The key as it stands rather than what it falls back to: a block that
    /// never held it takes nothing up, and neither does one holding the `false`
    /// every form wrote on everybody's behalf.
    pub(crate) fn side_by_side_as_written(&self) -> Option<(Option<bool>, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.at_once.stages_side_by_side, config.kept_by.is_some()))
    }

    /// Take the `stages_side_by_side:` key out of the `at_once:` block in
    /// `config.yaml`, every other key as it stands, once the switch is a
    /// record — see [`crate::replicating::work_settings`]. Nothing is written
    /// where the block holds none, and a file that will not parse is left for
    /// the human.
    ///
    /// **The key alone, the block staying for the two numbers beside it**,
    /// which are this machine's own and are read out of this file as they
    /// always were. The key goes absent rather than empty, the field being an
    /// `Option` the serializer skips — see [`AtOnce`].
    pub(crate) fn dropping_the_side_by_side_switch(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.at_once.stages_side_by_side.is_none() {
            return Ok(());
        }

        let config = Config {
            at_once: AtOnce {
                stages_side_by_side: None,
                ..config.at_once
            },
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// The MCP servers `config.yaml` declares as written, for taking them up
    /// into the database, and whether the file is an Annex's — or `None` where
    /// the file will not parse, which is the human's to fix.
    pub(crate) fn mcp_servers_as_written(&self) -> Option<(Vec<McpServer>, bool)> {
        Self::parsed(&self.config_path(), Config::read)
            .map(|config| (config.mcp_servers, config.kept_by.is_some()))
    }

    /// Take the `mcp_servers:` key out of `config.yaml`, every other key as
    /// it stands, once the declarations are records — see
    /// [`crate::replicating::mcp_servers`]. Nothing is written where the file
    /// holds none, and a file that will not parse is left for the human.
    pub(crate) fn dropping_the_mcp_servers(&self) -> std::io::Result<()> {
        let Some(config) = Self::parsed(&self.config_path(), Config::read) else {
            return Ok(());
        };

        if config.mcp_servers.is_empty() {
            return Ok(());
        }

        let config = Config {
            mcp_servers: Vec::new(),
            ..config
        };

        write_atomically(&self.config_path(), &config.text()?, ORDINARY_MODE)
    }

    /// Move each server's header values in `secrets.yaml` from under its name
    /// to under its uuid, by the `(name, uuid)` pairs of `moved` — every other
    /// secret as it stands, and a name already moved, or holding nothing,
    /// left alone. Nothing is written where nothing moved, and a file that
    /// will not parse is left for the human.
    ///
    /// The other half of taking the declarations up — see
    /// [`crate::replicating::mcp_servers`]: keyed by the uuid, a name deleted
    /// and declared again never inherits the old declaration's values.
    pub(crate) fn rekeying_the_mcp_headers(
        &self,
        moved: &[(String, String)],
    ) -> std::io::Result<()> {
        let Some(mut secrets) = Self::parsed(&self.secrets_path(), Secrets::read) else {
            return Ok(());
        };

        let mut moving = false;

        for (name, uuid) in moved {
            if let Some(values) = secrets.mcp_headers.remove(name) {
                secrets.mcp_headers.insert(uuid.clone(), values);
                moving = true;
            }
        }

        match moving {
            true => self.save_secrets(&secrets),
            false => Ok(()),
        }
    }

    /// Set the token of the Author whose uuid is `id` in `secrets.yaml`, or
    /// take it away with `None`, every other secret as it stands.
    ///
    /// **A file nothing can parse is an error** rather than a file of nothing
    /// to write the token into: written back from nothing, it would lose
    /// whatever else the human kept in it.
    #[cfg(test)]
    pub(crate) fn setting_author_token(
        &self,
        id: &str,
        token: Option<String>,
    ) -> std::io::Result<()> {
        self.setting_author_token_on(id, crate::plugins::built_in::GITHUB, token)
    }

    /// The same for the token of the Author `id` for the Forge `forge`.
    pub(crate) fn setting_author_token_on(
        &self,
        id: &str,
        forge: &str,
        token: Option<String>,
    ) -> std::io::Result<()> {
        let secrets = Self::parsed(&self.secrets_path(), Secrets::read)
            .ok_or_else(|| std::io::Error::other("secrets.yaml won't parse"))?;

        if token.is_none() && secrets.author_token_on(id, forge).is_none() {
            return Ok(());
        }

        self.save_secrets(&secrets.with_author_token_on(id, forge, token))
    }

    /// And every token of the Author `id` taken away, for its removal — an
    /// error where the file will not parse, for the token's reason.
    pub(crate) fn clearing_author_tokens(&self, id: &str) -> std::io::Result<()> {
        let secrets = Self::parsed(&self.secrets_path(), Secrets::read)
            .ok_or_else(|| std::io::Error::other("secrets.yaml won't parse"))?;

        if secrets.author_tokens_of(id).is_empty() {
            return Ok(());
        }

        self.save_secrets(&secrets.without_author_tokens(id))
    }

    /// Set the header values of the declaration whose uuid is `server` in
    /// `secrets.yaml`, or take them away with `None`, every other secret as it
    /// stands — and an error where the file will not parse, for the token's
    /// reason — see [`Settings::setting_author_token`].
    pub(crate) fn setting_mcp_headers(
        &self,
        server: &str,
        values: Option<BTreeMap<String, String>>,
    ) -> std::io::Result<()> {
        let secrets = Self::parsed(&self.secrets_path(), Secrets::read)
            .ok_or_else(|| std::io::Error::other("secrets.yaml won't parse"))?;

        if values.is_none() && secrets.mcp_headers_of(server).is_none() {
            return Ok(());
        }

        self.save_secrets(&secrets.with_mcp_headers_of(server, values))
    }

    /// Set the `secret` settings of the plugin whose uuid is `plugin` in
    /// `secrets.yaml`, or take them away with `None`, every other secret as it
    /// stands — and an error where the file will not parse, for the token's
    /// reason — see [`Settings::setting_author_token`].
    pub(crate) fn setting_plugin_secrets(
        &self,
        plugin: &str,
        values: Option<BTreeMap<String, String>>,
    ) -> std::io::Result<()> {
        let secrets = Self::parsed(&self.secrets_path(), Secrets::read)
            .ok_or_else(|| std::io::Error::other("secrets.yaml won't parse"))?;

        if values.is_none() && secrets.plugin_secrets_of(plugin).is_none() {
            return Ok(());
        }

        self.save_secrets(&secrets.with_plugin_secrets_of(plugin, values))
    }

    /// What the settings file at `path` says read by `read`, nothing written
    /// counting as the empty file — or `None` where it will not parse.
    fn parsed<T: Default>(
        path: &Path,
        read: fn(&str) -> Result<T, serde_saphyr::Error>,
    ) -> Option<T> {
        let Some(text) = text_of(path) else {
            return Some(T::default());
        };

        read(&text)
            .inspect_err(|error| unreadable(path, error))
            .ok()
    }

    /// Write `keeper` into this `config.yaml` as `kept_by`, every other key as
    /// it stands — which is a **Keeper** telling its **Annex** whose it is
    /// (ADR-0024, *The Keeper's Join*). `false` is a file that already said so,
    /// left untouched.
    ///
    /// Called by the Keeper on the Annex's Data Directory, which it owns, at
    /// every link: the Annex re-reads its config on every call, so this is what
    /// keeps the pin good across the Keeper's own certificate renewals.
    ///
    /// **A file that is there and will not read is refused rather than written
    /// over.** [`Settings::config`] reads one as nothing configured, which is
    /// right for a reading and wrong for a write: saving that nothing would
    /// throw away whatever the file held, in the one place a human cannot see
    /// it happen.
    pub fn keep_by(&self, keeper: &KeptBy) -> std::io::Result<bool> {
        let path = self.config_path();

        let mut config = match std::fs::read_to_string(&path) {
            Ok(text) => Config::read(&text).map_err(|error| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{} does not read as a config: {error}", path.display()),
                )
            })?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(error) => return Err(error),
        };

        if !config.keep_by(keeper) {
            return Ok(false);
        }

        self.save_config(&config).map(|()| true)
    }
}

/// One settings file as YAML, ready to be written.
///
/// Serialized rather than formatted by hand, because what goes in these files is
/// the human's own prose: a name with a colon in it, an address in angle
/// brackets, a token that begins with a character YAML reads as markup. A
/// serializer knows when to quote and a `format!` does not.
///
/// A value that will not serialize is an `io::Error` here rather than a kind of
/// its own. There is nothing in either of these files that can fail to become
/// YAML — two strings and a token — so the only caller worth writing is the one
/// that reports a file it could not write.
fn yaml<T: Serialize>(value: &T) -> std::io::Result<String> {
    serde_saphyr::to_string(value).map_err(std::io::Error::other)
}

/// Write `text` to `path` with mode `mode`, so that a reader sees either the old
/// file or the new one and never a half of either.
///
/// Through a neighbouring temporary file and a rename, which is atomic within a
/// directory. The mode is set as the temporary file is created rather than
/// afterwards, so there is no instant in which a file holding a token stands
/// world-readable — and the temporary is named for this process, so two
/// Verksteads pointed at one Data Directory would each replace the file rather
/// than half-write one between them.
///
/// A rename that fails leaves the temporary behind. It is named plainly enough
/// to be recognised for what it is, and the alternative — unwinding on the way
/// out of an error — is more that can go wrong on the path where something
/// already has.
///
/// **Reachable from the rest of the crate**, because the settings files are not
/// the only thing under the Data Directory a half of would be worse than
/// nothing. The record a Conversation's entries are swept by is one: it is
/// read by a server that did not write it, and one that will not parse is a
/// boundary nothing will ever take off the human's own directories — see
/// [`crate::sandbox::granting::remembering`]. The Workbench Key is the other,
/// and wants exactly what a secrets file wants: a credential in a file of its
/// own in the same directory, at the same mode — see [`crate::key`].
pub(crate) fn write_atomically(path: &Path, text: &str, mode: u32) -> std::io::Result<()> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "settings".to_owned());

    let temp = path.with_file_name(format!(".{name}.{}.new", std::process::id()));

    let mut options = std::fs::OpenOptions::new();

    options.write(true).create(true).truncate(true);
    no_more_readable_than(&mut options, mode);

    let mut file = options.open(&temp)?;

    file.write_all(text.as_bytes())?;

    // Before the rename rather than after it: a rename makes the new file the
    // one everything reads, and a machine that lost power between the two would
    // have replaced the settings with a file of nothing.
    file.sync_all()?;
    drop(file);

    // An existing file's mode is the file's rather than the directory's default,
    // so a `secrets.yaml` written by an earlier Verkstead — or by hand, at
    // whatever mode the human's umask gave it — is brought to this one's by the
    // replacement.
    std::fs::rename(&temp, path)
}

/// Create the file at `mode` — see [`SECRET_MODE`], which is the one that
/// matters.
#[cfg(unix)]
fn no_more_readable_than(options: &mut std::fs::OpenOptions, mode: u32) {
    use std::os::unix::fs::OpenOptionsExt;

    options.mode(mode);
}

/// And on Windows, where a file has no mode to be created at.
///
/// **What guards the token there is the directory, and it is worth saying what
/// that is and is not.** The Data Directory is `%APPDATA%\Verkstead` — inside
/// the account's own profile, which the operating system gives that account and
/// no other standard user, and which a file created inside inherits. So a
/// second person logged into the same machine cannot read the token, which is
/// what [`SECRET_MODE`] buys on Unix.
///
/// **What it does not buy is a narrower file than the directory it is in.** On
/// Unix the token's file is 0600 in a directory that is 0755, so a mode nobody
/// meant to widen is the only way it becomes readable; here it is exactly as
/// readable as the profile around it, and an administrator can read it as root
/// can on Unix. Narrowing it further would mean writing an access control list
/// by hand through the Win32 security API — a dependency and a body of code for
/// the difference between "this account" and "this account, and an
/// administrator who was already able to take ownership of it".
///
/// The `mode` is taken and dropped rather than not passed: it is what the
/// caller means, on the one platform that can say it, and a signature that
/// changed by platform would be a second thing to keep in step.
#[cfg(not(unix))]
fn no_more_readable_than(_options: &mut std::fs::OpenOptions, _mode: u32) {}

/// What is in the settings file at `path`, or `None` where there is nothing to
/// read — which is a file nobody has written yet, and is what an installation
/// before the settings page looks like.
///
/// A file that is there and will not open is the odd one: logged, because
/// permissions nobody meant to set are worth saying out loud, and then treated
/// as the missing one for the reason this whole module refuses to fail.
fn text_of(path: &Path) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(path = %path.display(), "no settings file here, so nothing from it");
            None
        }
        Err(error) => {
            tracing::warn!(
                error = ?error,
                path = %path.display(),
                "the settings file could not be read, so nothing is configured from it"
            );
            None
        }
    }
}

/// Say that a settings file is not YAML this understands. The one thing worth
/// telling the human about, because it is the one they can fix.
fn unreadable(path: &Path, error: &serde_saphyr::Error) {
    tracing::warn!(
        error = %error,
        path = %path.display(),
        "the settings file is not YAML this understands, so nothing is configured from it"
    );
}

/// What `secrets.yaml` says. Flat, because what is in it are secrets rather
/// than a structure.
///
/// Unknown keys are ignored rather than refused: the human hand-edits this file,
/// and a key from a later Verkstead — or a comment they left as a key by mistake
/// — is not worth taking a session's credentials away over.
///
/// **Three secrets now, and they are written by different hands.** The token is
/// the settings page's, typed and retyped and cleared; the session account's
/// password is an elevated verb's, written once when the account is made and
/// read by every Windows session after that; and the header values the declared
/// MCP servers are spoken to with are the settings page's again, from another
/// section of it. None of them may take another away, which is why there is no
/// constructor here that says what the whole file is — only
/// [`Secrets::with_author_token`], [`Secrets::with_session_account_password`]
/// and [`Secrets::with_mcp_headers`], each of which is the secrets that are
/// already there with one of them replaced.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Secrets {
    /// The one GitHub token an installation from before the Author list wrote,
    /// or `None` — which is every file written since.
    ///
    /// **Read and never written**, the way `rust_build_cache` is in the other
    /// file: it is what the first start moves under the uuid of the Author it
    /// mints — see [`Settings::moving_the_single_author`] — and nothing else
    /// reads it, so any write after that leaves it out of the file.
    #[serde(default, skip_serializing)]
    github_token: Option<String>,

    /// The tokens of each Author, by the Author's uuid and then by the uuid
    /// of the Forge plugin each is for — **one token per Forge per Author**
    /// (ADR-0030, *Forge*; ADR-0025). The built-in GitHub's is what a session
    /// on a Repo of that Author is given as `GH_TOKEN`, and what a host-side
    /// `gh` about such a Repo authenticates as. Empty where no Author holds
    /// one.
    ///
    /// **A file from before held one token per Author**, a string under the
    /// uuid, which was GitHub's: it reads as the built-in GitHub's, and the
    /// next write is in the shape above — see [`per_forge`].
    ///
    /// Keyed by the uuid the way `mcp_headers` below is keyed by a server's
    /// name, and for its reason: the Author itself is a record, which is what
    /// says which Authors there are, and this holds the one part of it that
    /// may not be read back. An Author with no token simply has nothing here.
    /// Sorted, so that what a save writes is the same file twice over.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "per_forge"
    )]
    author_tokens: BTreeMap<String, BTreeMap<String, String>>,

    /// And the password of the local account a Windows session runs as, or
    /// `None` on a machine where the elevated verb has not been run — which is
    /// every machine that is not a Windows one.
    ///
    /// Here rather than in a file of its own because this is the file that is
    /// already written 0600 and already never in a sandbox: what
    /// `CreateProcessWithLogonW` needs is a password, and a password Verkstead
    /// keeps is a secret whatever it opens — see
    /// [`crate::sandbox::account`], which is what generates one and what reads
    /// it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session_account_password: Option<String>,

    /// And the header values each declared MCP server is spoken to with, by
    /// the declaration's uuid and then by the headers:
    /// `{"9c1d7e52-…": {"Authorization": "Bearer ..."}}`, and empty on an
    /// installation that has declared none.
    ///
    /// **Here because every one of them is a secret.** A header is what an
    /// API key or a bearer token is sent in, and static headers are the only
    /// authentication a declaration has — OAuth was turned down in the
    /// grilling this was settled in, there being no browser at three in the
    /// morning. So there is no plain kind: a value typed into this section
    /// goes where the GitHub token goes, and what comes back to the page is
    /// the names and nothing else.
    ///
    /// **The names are on the declaration's record and the values are
    /// here.** A header name is nobody's secret and it is part of the
    /// declaration — what the page draws, and what says which headers a
    /// server has at all — so it is written where the declaration is. This
    /// holds what may not be read back, and holds it **under the uuid of the
    /// declaration** rather than its name (ADR-0028): a name deleted and
    /// declared again is a new record, and never inherits the old one's
    /// values. A header the declaration does not name is not sent, and a
    /// declaration that is no longer live has nothing left here at all — see
    /// [`Secrets::with_mcp_headers`].
    ///
    /// **Keyed by the name in a file from before the records**, which the
    /// move rekeys once — see [`Settings::rekeying_the_mcp_headers`]. Until
    /// it has, a declaration read off `config.yaml` carries no uuid, and is
    /// looked up here by its name — see [`McpServer::key`].
    ///
    /// A map rather than the declaration's own order, because the order of
    /// headers on a request is nobody's business and a map is what is read
    /// back by name. Sorted, so that what a save writes is the same file
    /// twice over.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    mcp_headers: BTreeMap<String, BTreeMap<String, String>>,

    /// And the values of the `secret` settings each installed Plugin declares,
    /// by the plugin's uuid and then by the setting's key — where MCP header
    /// values go, and for their reason (ADR-0030, Set 1769, Q43). The plugin's
    /// record carries a digest of each, never the value, and nothing here is
    /// returned to the viewer, which learns only whether one is set.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    plugin_secrets: BTreeMap<String, BTreeMap<String, String>>,
}

impl Secrets {
    /// What `text` says, or what went wrong reading it.
    ///
    /// An empty file is not a parse failure and must not be logged as one: it is
    /// what a settings page leaves behind after the token is cleared, and it says
    /// exactly what a missing file says.
    pub(crate) fn read(text: &str) -> Result<Secrets, serde_saphyr::Error> {
        if text.trim().is_empty() {
            return Ok(Secrets::default());
        }

        let secrets: Secrets = serde_saphyr::from_str(text)?;

        Ok(Secrets {
            github_token: secrets.github_token.and_then(blank_is_nothing),
            // A token emptied by hand is an Author with none, as a header
            // emptied by hand is a header nothing is sent in.
            author_tokens: headers_kept(secrets.author_tokens),
            session_account_password: secrets.session_account_password.and_then(blank_is_nothing),
            // And the headers with the blanks taken out of them: a value
            // somebody emptied by hand is a header nothing is sent in, and a
            // server left holding none of them is not declared here at all —
            // which is what a save writes when the last of them is cleared, so
            // that a file written by hand and a file written by the page read
            // alike.
            mcp_headers: headers_kept(secrets.mcp_headers),
            // The same of a plugin's secrets: one emptied by hand is unset.
            plugin_secrets: headers_kept(secrets.plugin_secrets),
        })
    }

    /// These secrets with the built-in GitHub's token of the Author `id`
    /// replaced — see [`Secrets::with_author_token_on`].
    pub fn with_author_token(&self, id: &str, token: Option<String>) -> Secrets {
        self.with_author_token_on(id, crate::plugins::built_in::GITHUB, token)
    }

    /// These secrets with the token of the Author `id` for the Forge `forge`
    /// replaced: `token` as it was typed, or `None` where the human cleared it.
    ///
    /// On the secrets that are already there rather than on nothing, because
    /// what a save writes is the whole file — see
    /// [`Settings::save_secrets`] — and every other secret in it, another
    /// Author's token included, is not this save's to take away.
    ///
    /// Whitespace is nothing, as it is on the way in — see [`blank_is_nothing`].
    /// A token pasted with the newline that came with it is the ordinary case,
    /// and one that was only spaces is a cleared field spelled another way.
    pub fn with_author_token_on(&self, id: &str, forge: &str, token: Option<String>) -> Secrets {
        let mut author_tokens = self.author_tokens.clone();
        let tokens = author_tokens.entry(id.to_owned()).or_default();

        match token.and_then(blank_is_nothing) {
            Some(token) => tokens.insert(forge.to_owned(), token),
            None => tokens.remove(forge),
        };

        // An Author left holding none is not written at all, which is what a
        // hand-written file with none for it reads as.
        if tokens.is_empty() {
            author_tokens.remove(id);
        }

        Secrets {
            author_tokens,
            ..self.clone()
        }
    }

    /// And these secrets with every token of the Author `id` taken away, which
    /// is what removing the Author does.
    pub fn without_author_tokens(&self, id: &str) -> Secrets {
        let mut author_tokens = self.author_tokens.clone();
        author_tokens.remove(id);

        Secrets {
            author_tokens,
            ..self.clone()
        }
    }

    /// And these secrets with the session account's password replaced, which is
    /// the elevated verb's write and nobody else's.
    ///
    /// `None` is the account having been taken away: the verb that deletes one
    /// clears the password in the same breath, so a Data Directory whose
    /// account is gone does not go on holding the password of an account that
    /// is not there.
    pub fn with_session_account_password(&self, password: Option<String>) -> Secrets {
        Secrets {
            session_account_password: password.and_then(blank_is_nothing),
            ..self.clone()
        }
    }

    /// And these secrets with the header values of every declaration in
    /// `declared` written down, by its uuid — each header's own action applied
    /// to what is kept for it, and the headers of every declaration *not* in
    /// `declared` gone.
    ///
    /// Which is what a save of the MCP servers section writes. `declared` is
    /// every live declaration as it is to stand: one entry per uuid, holding
    /// the header names it declares and what is to become of each of their
    /// values — see [`HeaderValue`].
    ///
    /// **A declaration left out loses its headers**, which is how one removed
    /// on the page takes its secrets with it: declaring that name again is a
    /// new uuid, and starts with nothing kept for it.
    ///
    /// **A header with no value is no header.** One cleared, one set to
    /// whitespace and one never typed come to the same nothing, and nothing is
    /// what is written down — the name stays declared in `config.yaml`, and
    /// there is simply nothing here to send in it. A server whose headers all
    /// come to nothing is dropped, so that an empty map never reaches the file.
    pub fn with_mcp_headers(&self, declared: &[(String, Vec<(String, HeaderValue)>)]) -> Secrets {
        let written = declared
            .iter()
            .map(|(server, headers)| {
                let kept = self.mcp_headers.get(server);

                let headers = headers
                    .iter()
                    .filter_map(|(header, value)| {
                        let value = match value {
                            // What is kept, which is what a value box left
                            // blank means: a save correcting a URL is not one
                            // that takes a key away.
                            HeaderValue::Keep => kept.and_then(|kept| kept.get(header)).cloned(),
                            HeaderValue::Set(typed) => blank_is_nothing(typed.clone()),
                            HeaderValue::Clear => None,
                        };

                        Some((header.clone(), value?))
                    })
                    .collect::<BTreeMap<_, _>>();

                (server.clone(), headers)
            })
            .filter(|(_, headers)| !headers.is_empty())
            .collect();

        Secrets {
            mcp_headers: written,
            ..self.clone()
        }
    }

    /// And these secrets with the header values of the one declaration whose
    /// uuid is `server` replaced: `values` as a member handed them, or `None`
    /// where its values were cleared or it was removed — every other
    /// declaration's as it stands. What the copying of the members' values
    /// writes — see [`crate::replicating::mcp_servers::copied`].
    pub fn with_mcp_headers_of(
        &self,
        server: &str,
        values: Option<BTreeMap<String, String>>,
    ) -> Secrets {
        let mut mcp_headers = self.mcp_headers.clone();

        match values.map(|values| {
            values
                .into_iter()
                .filter_map(|(header, value)| Some((header, blank_is_nothing(value)?)))
                .collect::<BTreeMap<_, _>>()
        }) {
            Some(values) if !values.is_empty() => mcp_headers.insert(server.to_owned(), values),
            _ => mcp_headers.remove(server),
        };

        Secrets {
            mcp_headers,
            ..self.clone()
        }
    }

    /// And these secrets with the `secret` settings of the plugin whose uuid
    /// is `plugin` replaced: `values` by key, or `None` where every one was
    /// cleared or the plugin removed — every other plugin's as it stands. What
    /// a save of a plugin's pane and the copying of a member's values write.
    pub fn with_plugin_secrets_of(
        &self,
        plugin: &str,
        values: Option<BTreeMap<String, String>>,
    ) -> Secrets {
        let mut plugin_secrets = self.plugin_secrets.clone();

        match values.map(|values| {
            values
                .into_iter()
                .filter_map(|(key, value)| Some((key, blank_is_nothing(value)?)))
                .collect::<BTreeMap<_, _>>()
        }) {
            Some(values) if !values.is_empty() => plugin_secrets.insert(plugin.to_owned(), values),
            _ => plugin_secrets.remove(plugin),
        };

        Secrets {
            plugin_secrets,
            ..self.clone()
        }
    }

    /// The whole of `secrets.yaml` as these secrets write it: an empty text
    /// where nothing is set — see [`Settings::save_secrets`].
    ///
    /// The text rather than a write, for the one place these files are put
    /// that is not this machine's Data Directory: a Keeper puts its Annex's
    /// inside the Annex's box — see [`crate::annex::flake`].
    pub fn text(&self) -> std::io::Result<String> {
        match self.anything_set() {
            true => yaml(self),
            false => Ok(String::new()),
        }
    }

    /// The built-in GitHub's token of the Author `id`, or `None` where it holds
    /// none — what a session's `GH_TOKEN` is, while GitHub is the one Forge a
    /// session is lent a tool for.
    pub fn author_token(&self, id: &str) -> Option<&str> {
        self.author_token_on(id, crate::plugins::built_in::GITHUB)
    }

    /// The token of the Author `id` for the Forge `forge`, or `None` where it
    /// holds none.
    pub fn author_token_on(&self, id: &str, forge: &str) -> Option<&str> {
        self.author_tokens.get(id)?.get(forge).map(String::as_str)
    }

    /// Every token the Author `id` holds, by the uuid of the Forge each is
    /// for — empty where it holds none.
    pub fn author_tokens_of(&self, id: &str) -> BTreeMap<String, String> {
        self.author_tokens.get(id).cloned().unwrap_or_default()
    }

    /// And the session account's password, or `None` where the elevated verb
    /// has not been run for this Data Directory.
    pub fn session_account_password(&self) -> Option<&str> {
        self.session_account_password.as_deref()
    }

    /// And what is sent in `header` to the declaration whose uuid is
    /// `server`, or `None` where nothing is kept for it — a header declared and
    /// never given a value, or one that was cleared.
    ///
    /// The declaration says which headers a server has and in what order, and
    /// this says what goes in each of them — see [`Config::attached_among`],
    /// which is where the two are put together, by [`McpServer::key`].
    pub fn mcp_header(&self, server: &str, header: &str) -> Option<&str> {
        self.mcp_headers
            .get(server)?
            .get(header)
            .map(String::as_str)
    }

    /// And every header value kept for the declaration whose uuid is `server`,
    /// by header name, or `None` where nothing is kept for it.
    pub fn mcp_headers_of(&self, server: &str) -> Option<&BTreeMap<String, String>> {
        self.mcp_headers.get(server)
    }

    /// And every `secret` setting kept for the plugin whose uuid is `plugin`,
    /// by key, or `None` where none is.
    pub fn plugin_secrets_of(&self, plugin: &str) -> Option<&BTreeMap<String, String>> {
        self.plugin_secrets.get(plugin)
    }

    /// Whether anything at all is configured here, which is what says a save
    /// writes a file rather than empties one.
    ///
    /// Every field, said once: a secret added to this struct and left out of
    /// here would be a secret that a save quietly threw away.
    fn anything_set(&self) -> bool {
        // Bar the one that is never written — see the `github_token` field.
        let Secrets {
            github_token: _,
            author_tokens,
            session_account_password,
            mcp_headers,
            plugin_secrets,
        } = self;

        !author_tokens.is_empty()
            || session_account_password.is_some()
            || !mcp_headers.is_empty()
            || !plugin_secrets.is_empty()
    }
}

/// What `config.yaml` says: everything told to Verkstead that is nobody's
/// secret.
///
/// Unknown keys are ignored for the reason [`Secrets`]'s are.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Config {
    /// The one author an installation from before the Author list wrote, or
    /// nobody — which is every file written since.
    ///
    /// **Read and never written**, for the reason `github_token` is in the
    /// other file: it is what the first start moves into `authors` below — see
    /// [`Settings::moving_the_single_author`].
    #[serde(default, skip_serializing)]
    git_author: GitAuthor,

    /// Who a Repo's work is committed and pushed as: every [`Author`] there is,
    /// in the order they were written down, each keyed by a uuid — and their
    /// tokens in the other file under it.
    ///
    /// **The database's records, once they are held** — which a serve has
    /// done before anything reads one: [`Settings::config`] lays them over
    /// whatever the file says, and [`Settings::save_config`] never writes them
    /// into it (ADR-0028). Read out of the file only where they are not held
    /// yet, which is the start that takes them up — see
    /// [`crate::replicating::authors::taken_up`].
    ///
    /// Read the way the declared servers below are: an absent key, an absent
    /// file and one nothing can parse all mean no Authors, which is a session
    /// with no `user.name` and git's own "tell me who you are". An entry with
    /// no uuid is one nothing could refer to, and is dropped as it is read.
    #[serde(
        default,
        deserialize_with = "authors_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    authors: Vec<Author>,

    /// The Authors whose token is awaited here, by uuid — never read from
    /// this file nor written to it, but laid beside it by
    /// [`Settings::config`]. See [`Config::token_awaited`].
    #[serde(skip)]
    awaited: BTreeSet<(String, String)>,

    /// What the built-in Language plugins' records say of their languages,
    /// once they are held — never read from this file nor written to it, but
    /// laid beside it by [`Settings::config`]. `None` before then, when each
    /// language's `enabled` and `size` here are still its own. See
    /// [`crate::languages::configured`].
    #[serde(skip)]
    plugin_languages: Option<crate::languages::Held>,

    /// And how the shared Rust build cache is set: whether sessions get one at
    /// all, and how big its compiled half may grow — see [`crate::build_cache`].
    ///
    /// The one thing in either file that is about the sandbox rather than about
    /// an identity, and the first control the workbench has that is. A setting
    /// rather than a flag because it is the human's to change from a phone, and
    /// safe to be: what it opens is a directory of Verkstead's own making, and
    /// the switch is the one that *closes* it.
    ///
    /// **Read, and never written again.** `languages` below is where the
    /// settings page writes those two now, so a save carries Rust's entry into
    /// the map and leaves this key out of the file it writes — which is the
    /// migration, done by the one press that was always going to rewrite the
    /// file. Until that press, an install that wrote one keeps exactly what it
    /// said, and where both are written the map wins — see
    /// [`Config::languages`].
    #[serde(default, skip_serializing_if = "RustBuildCache::says_nothing")]
    rust_build_cache: RustBuildCache,

    /// And what each language is: a map keyed by language name, merged key by
    /// key over the descriptors Verkstead ships — see [`crate::languages`].
    ///
    /// Where `rust_build_cache` above went, and where every language after Rust
    /// arrives without a build: a descriptor is data, so an installer who works
    /// in a language Verkstead has never heard of writes its variables here and
    /// sees them in the next session. The old key is still read as Rust's
    /// `enabled` and `size`, and this map wins where both are written — see
    /// [`Config::languages`], which is where the two are put together.
    ///
    /// **The page writes nothing here.** A save sends the whole file, so what
    /// keeps an installer's own entries — and, once a descriptor will not load,
    /// the entry nothing could read — is
    /// [`Config::keeping_what_the_page_never_drew`], said at the endpoint over
    /// what the file already holds.
    #[serde(default, skip_serializing_if = "Languages::is_empty")]
    languages: Languages,

    /// And what the Cleanup does to an archived Conversation, and how long
    /// after the archiving it does it: the trim that takes the bulk, and the
    /// delete that takes the whole of it — see [`Cleanup`], and
    /// [`crate::cleanup`] for the sweep that reads this.
    ///
    /// Two switches and two durations, every one of them optional, and the two
    /// halves default the opposite ways about: a trim is on at three days
    /// because what it takes is what nobody opens twice, and a delete is off at
    /// thirty because it is the one thing here that forgets.
    ///
    /// **Read, and never written again.** The block is one **Replicated
    /// record** for the whole cluster now (ADR-0033), both steps together: the
    /// key an installation from before wrote is taken up once and dropped, and
    /// from then on what [`Settings::config`] lays here is the record's — see
    /// [`crate::replicating::work_settings`]. Only a block somebody chose
    /// something in is taken up: the pane writes both switches on every save,
    /// so a block saying only what the defaults say is nobody's choice — see
    /// [`Cleanup::says_only_the_defaults`].
    ///
    /// Skipped where it says nothing, unlike the other sections of this file:
    /// a block emptied as it is taken up has to go *absent* rather than be
    /// written back as an empty mapping, which the next start would read as a
    /// key still there — see [`Cleanup::says_nothing`].
    #[serde(default, skip_serializing_if = "Cleanup::says_nothing")]
    cleanup: Cleanup,

    /// And how much Verkstead runs at once: how many stages of one roadmap may be
    /// under way together, and how many Conversations take a place across the
    /// whole server — see [`AtOnce`], [`crate::continuing::begin`], which holds
    /// every start to both numbers, and [`crate::places`], which counts the
    /// second at every look.
    ///
    /// Written the way the two above it are: an absent key, an absent file and one
    /// nothing can parse all mean [`crate::stages::AT_ONCE`] and
    /// [`crate::stages::CONVERSATIONS_AT_ONCE`]. A section of its own rather than
    /// a key beside the build cache because what it holds is a class of setting
    /// rather than one setting — how much of the machine Verkstead helps itself to
    /// — and the settings page draws it as one card for that reason.
    #[serde(default)]
    at_once: AtOnce,

    /// And how a pull request that will not merge is resolved: the base merged
    /// in, which is what nobody choosing anything gets, or the branch rebased
    /// onto the base and force-pushed.
    ///
    /// Read the way `rust_build_cache` is, and for the same reason: an absent
    /// key, an absent file and one nothing can parse all mean a merge. A human
    /// should never have a worse experience for not having checked the settings,
    /// and the worse experience here is a branch rewritten under whoever was
    /// reading it.
    ///
    /// One Repo can say otherwise — that override is a fact about the Repo and
    /// lives in the store beside it, and this is what it falls back to.
    ///
    /// **Read, and never written again.** The strategy is a **Replicated
    /// record** for the whole cluster now (ADR-0033): the key an installation
    /// from before wrote is taken up once and dropped, and from then on what
    /// [`Settings::config`] lays here is the record's — see
    /// [`crate::replicating::work_settings`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    conflict_resolution: Option<ConflictResolution>,

    /// And whether a Conversation's record is shared to its pull request when
    /// the work settles to Done.
    ///
    /// Read the way the one above it is and defaulting the other way about: an
    /// absent key, an absent file and one nothing can parse all mean **off**.
    /// What the switch turns on writes to GitHub under the human's own account,
    /// which is not something to start doing to somebody who has never been to
    /// the settings page.
    ///
    /// **Read, and never written again.** The switch is a **Replicated
    /// record** for the whole cluster now (ADR-0033): the key an installation
    /// from before wrote is taken up once and dropped, and from then on what
    /// [`Settings::config`] lays here is the record's — see
    /// [`crate::replicating::work_settings`]. Only a `true` is taken up: the
    /// `false` every form wrote on everybody's behalf is the default, and a
    /// record of it would say somebody had been to the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    share_on_done: Option<bool>,

    /// And the Sandbox Configuration binds said here rather than at the
    /// installation: a flat list in the grammar `--sandbox-bind` takes, which is
    /// `/abs/path` for a bind every sandbox gets.
    ///
    /// They compose with the installation's own set rather than replacing it,
    /// and they are read at the moment a session spawns, like the author above
    /// and the build cache beside it. Which is why nothing here is checked as it
    /// is read: an entry naming a directory that is not there is skipped at that
    /// moment with a word in the log, where a startup flag naming one refuses to
    /// start — see [`crate::sandbox::SandboxConfig::settings_binds`].
    #[serde(
        default,
        deserialize_with = "rows_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    sandbox_binds: Vec<String>,

    /// And how much memory one session may take before the kernel ends it: the
    /// **Memory Ceiling**, as a figure somebody wrote — `8G`, `20 GB`, `8192M`
    /// (ADR-0032).
    ///
    /// **This device's own key, and the one setting here that is never
    /// replicated**: what a session may take is a fact about the machine it is
    /// taken from, and a cluster whose Mac mini and whose 47 GB Annex shared one
    /// number would have it wrong on both. A **Keeper** writing an Annex's flake
    /// passes that box's own figure as the module's default instead.
    ///
    /// Read at the moment a session spawns, the way the build cache's size
    /// beside it is, so a figure changed from a phone is in force for the next
    /// session with nothing restarted. And read the way everything in this file
    /// is read: an absent key, an absent file, an empty value and a figure
    /// nothing can make a size of all mean the device's own default, which the
    /// packaged module passes and which is 8 GB where nothing did — see
    /// [`Config::session_memory_ceiling`], and
    /// [`crate::sandbox::ceiling::read`] for the grammar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session_memory_ceiling: Option<String>,

    /// And the directories a session's `PATH` is composed with **ahead of the
    /// server's own entries**: where Verkstead has installed something, so that
    /// a harness it put in `~/.local/bin` is the one a session finds rather than
    /// whatever older copy the distribution's packages hold.
    ///
    /// Read at startup beside the server's own `PATH` and held for the run, and
    /// by the same three rules — see [`crate::sandbox::composed`]. The one key
    /// in this file Verkstead writes for itself: an install that lands in a
    /// directory appends it here, and the next probe and the next session both
    /// see it without a restart.
    ///
    /// **Not a field on the settings page**, which is the settings module's
    /// *told, not found* rule kept rather than broken: what is written here is
    /// a directory the human ticked an install into, or one they typed by hand.
    #[serde(
        default,
        deserialize_with = "rows_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    session_path: Vec<String>,

    /// And the comments Wrapping is never to address: a list of rules, each an
    /// optional regex over the author's login and an optional regex over the
    /// comment's body, matched anywhere in either.
    ///
    /// Rules combine with OR and a rule's own fields with AND: a comment is
    /// ignored where any one rule matches it, and a rule matches where every
    /// field it gives does. What it is for is a bot nobody can turn off — a
    /// review service filing the same word about billing on every pull request
    /// — where the alternative is a session spun up to address it each time.
    ///
    /// Read leniently, the way everything else in this file is, and with one
    /// refusal that is the reading's own rather than the settings page's: a
    /// rule giving neither field is dropped as it is read. A rule constraining
    /// nothing matches *everything*, so a hand-edit that left one behind would
    /// silence every comment on every pull request — which is the one way a
    /// misread of this file could take work away rather than leave it undone.
    /// A pattern that will not compile is kept exactly as it was written and
    /// matches nothing, with a line in the log — see [`IgnoreRule::matches`].
    ///
    /// **Read here only to be taken up.** The rules are one **Replicated
    /// record** for the whole cluster now (ADR-0033): this key is what a file
    /// from before held, taken up into the database once and dropped — see
    /// [`crate::replicating::work_settings`] — and after that the record's
    /// list is laid over it by [`Settings::config`] and never written back by
    /// [`Settings::save_config`]. Every rule a file holds is one somebody
    /// wrote, so what takes nothing up here is an empty key.
    #[serde(
        default,
        deserialize_with = "rules_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    ignored_comments: Vec<IgnoreRule>,

    /// And the MCP servers declared for this installation: a name and a URL
    /// each, spoken to over HTTP, out of which a Conversation attaches the ones
    /// its sessions are launched with.
    ///
    /// Declared rather than beside a Conversation because a declaration is a
    /// thing Verkstead is *told*, referred to by name from wherever it is
    /// attached. What a Conversation holds is that name.
    ///
    /// **Read here only to be taken up.** A declaration is a Replicated record
    /// now, the cluster's (ADR-0028): this key is what a file from before
    /// held, taken up into the database once and dropped from the file — see
    /// [`crate::replicating::mcp_servers`] — and after that the records'
    /// declarations are laid over it by [`Settings::config`] and never written
    /// back by [`Settings::save_config`].
    ///
    /// Read the way everything else in this file is, and refused the way the
    /// rules above it are. An absent key, an absent file and one nothing can
    /// parse all mean no servers, and an entry missing either half is dropped
    /// as it is read — a declaration with no name is one nothing could refer
    /// to, and one with no URL reaches nothing. What is *refused* rather than
    /// dropped is a save from the settings page, so that a name nobody could
    /// use is said at the moment somebody types it — see [`trouble_among`].
    #[serde(
        default,
        deserialize_with = "servers_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    mcp_servers: Vec<McpServer>,

    /// And the one text every session is given, whatever harness runs it: what
    /// a human would have put in their own global `CLAUDE.md`, said once
    /// because a Built Root holds none of the account's own files.
    ///
    /// **Read here only to be taken up.** The Instructions are a Replicated
    /// record now, one text for the whole cluster (ADR-0028): this key is what
    /// a file from before held, taken up into the database once and dropped
    /// from the file — see [`crate::replicating::instructions`] — and after
    /// that the record's text is laid over it by [`Settings::config`] and never
    /// written back by [`Settings::save_config`].
    ///
    /// Nothing here can be wrong. It is a paragraph of somebody's prose, so
    /// there is nothing to parse and nothing to refuse: an absent key, an
    /// absent file and one nothing can read all mean an empty text, which is a
    /// session told nothing beyond what its Repo carries.
    ///
    /// Kept exactly as it was typed, which is the one thing in this file not
    /// put through [`blank_is_nothing`] — see [`prose_written`]. What the
    /// setting is for is the words a harness reads, and a text a save quietly
    /// reshaped would be one the human did not write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,

    /// And the Keeper this Verkstead is the Annex of, where it is one: the
    /// Keeper's Device Id and its certificate's fingerprint (ADR-0024).
    ///
    /// **Not a field on the settings page**, for the reason `session_path` is
    /// not: what is written here was written by the Keeper, the one party that
    /// can read both Data Directories, and a page that drew it would be offering
    /// the human a way to tell an Annex something only its Keeper knows. A save
    /// carries it through untouched — see
    /// [`Config::keeping_what_the_page_never_drew`].
    ///
    /// Read the way everything else here is: an absent key, an absent file and
    /// one nothing can parse all mean a Verkstead nobody keeps, and so does an
    /// entry missing either half — see [`kept_written`].
    #[serde(
        default,
        deserialize_with = "kept_written",
        skip_serializing_if = "Option::is_none"
    )]
    kept_by: Option<KeptBy>,
}

impl Config {
    /// What `text` says, or what went wrong reading it. An empty file is not a
    /// failure, for the reason it is not one in [`Secrets::read`].
    pub(crate) fn read(text: &str) -> Result<Config, serde_saphyr::Error> {
        if text.trim().is_empty() {
            return Ok(Config::default());
        }

        let config: Config = serde_saphyr::from_str(text)?;

        Ok(Config {
            git_author: GitAuthor {
                name: config.git_author.name.and_then(blank_is_nothing),
                email: config.git_author.email.and_then(blank_is_nothing),
            },
            // With the blanks taken out of each and the ones with no uuid
            // dropped — see [`authors_kept`].
            authors: authors_kept(config.authors),
            awaited: BTreeSet::new(),
            plugin_languages: None,
            rust_build_cache: RustBuildCache {
                enabled: config.rust_build_cache.enabled,
                size: config.rust_build_cache.size.and_then(blank_is_nothing),
            },
            // Nothing to tidy on the way in either: what is in an entry is the
            // grammar's to say, and a value this side could not make sense of
            // is the next task's to fall back over rather than this one's to
            // quietly drop.
            languages: config.languages,
            // Nothing to tidy on the way in: a switch is a switch, and a
            // duration that is not a whole number of days never became one —
            // see [`CleanupStep`].
            cleanup: config.cleanup,
            // And a limit of none at all read as nobody having said — see
            // [`AtOnce::read`], which is the whole of that tidying.
            at_once: config.at_once.read(),
            conflict_resolution: config.conflict_resolution,
            share_on_done: config.share_on_done,
            sandbox_binds: entries_written(config.sandbox_binds),
            // And the ceiling, with a blank read as nobody having said: a key
            // written empty is a figure cleared from the settings page, which is the
            // default asked for back — see [`blank_is_nothing`]. Nothing beside that
            // is tidied here, a figure that is not a size being read where it is
            // used — see [`Config::session_memory_ceiling`].
            session_memory_ceiling: config.session_memory_ceiling.and_then(blank_is_nothing),
            session_path: entries_written(config.session_path),
            ignored_comments: rules_kept(config.ignored_comments),
            // And the declarations, with the blanks taken out of each and the
            // ones that came to nothing dropped — see [`servers_kept`].
            mcp_servers: servers_kept(config.mcp_servers),
            // Whitespace and all, bar a text that is nothing but whitespace —
            // see [`prose_written`].
            instructions: config.instructions.and_then(prose_written),
            kept_by: config.kept_by,
        })
    }

    /// The config a settings page has just been told.
    ///
    /// One argument per section, which is what the file is: the page saves the
    /// whole of it in one request, so a constructor taking fewer would be one a
    /// caller could leave a section out of.
    #[allow(clippy::too_many_arguments)]
    pub fn of(
        author: Option<Author>,
        cleanup: Cleanup,
        at_once: AtOnce,
        conflict_resolution: ConflictResolution,
        share_on_done: bool,
        sandbox_binds: Vec<String>,
        session_memory_ceiling: Option<String>,
        ignored_comments: Vec<IgnoreRule>,
        mcp_servers: Vec<McpServer>,
        instructions: String,
    ) -> Config {
        Config {
            git_author: GitAuthor::default(),
            // The one Author the page drew, where it drew one. Every other
            // Author the file holds is laid underneath it by
            // [`Config::keeping_what_the_page_never_drew`], the way an
            // installer's descriptor keys are.
            authors: author.into_iter().collect(),
            awaited: BTreeSet::new(),
            plugin_languages: None,
            // And nothing for the key the map replaced: the two keys the page
            // draws of Rust are in `languages` below now, so writing this one
            // as well would leave a second opinion about them in the file. A
            // save is what migrates it, and the reading half is what keeps an
            // install that wrote one working until somebody presses anything.
            rust_build_cache: RustBuildCache::default(),
            // And no languages: every one of them is a Language plugin's now,
            // switched and sized on the Plugins page, and an entry in the file
            // is an installer's alone — see
            // [`Config::keeping_what_the_page_never_drew`], which keeps them.
            languages: Languages::default(),
            // And what becomes of an archived Conversation, which the file
            // never holds once it is a record: what is handed in is what the
            // record already says, and [`Settings::save_config`] takes it back
            // out again. A save that is about the Cleanup writes the record
            // instead — see
            // [`crate::replicating::work_settings::cleanup_saved`].
            cleanup,
            // And how many stages of one roadmap run at once, where a number was
            // typed — an empty box is the default asked for back, exactly as it is
            // for the durations above. A number below one never arrives: the page
            // refuses it rather than sending it, there being nothing a roadmap
            // with no places could do.
            at_once,
            // And the strategy, which the file never holds once it is a
            // record: what is handed in is what the record already says, and
            // [`Settings::save_config`] takes it back out again. A save that
            // is about the strategy writes the record instead — see
            // [`crate::replicating::work_settings::resolution_saved`].
            conflict_resolution: Some(conflict_resolution),
            // And the switch beside it, which the file never holds either: it
            // is a record too, and a save that is about it writes that
            // instead — see
            // [`crate::replicating::work_settings::sharing_saved`].
            share_on_done: Some(share_on_done),
            sandbox_binds: entries_written(sandbox_binds),
            // And the ceiling as the field was left, where the page drew one: an
            // empty field is the device's own default asked for back, and so is a
            // figure that is not a size — the page refuses one rather than sending it,
            // and a save carrying one anyway configures nothing. A page on a platform
            // that bounds what a session reaches and not what it takes draws no field
            // at all and sends none, which takes a key out of a file where it reached
            // no session anyway.
            session_memory_ceiling: session_memory_ceiling.and_then(blank_is_nothing),
            // And nothing at all for the key the page has no field for. What
            // keeps a save from taking it away is [`Config::keeping_session_path`],
            // said at the endpoint over what the file already holds — the same
            // shape [`Secrets::with_author_token`] keeps for the password beside the
            // token, and for the same reason: a page told about one thing has no
            // business rewriting another.
            session_path: Vec::new(),
            // And the rules, which the file never holds either: they are one
            // record, written at the endpoint — see
            // [`crate::replicating::work_settings::rules_saved`]. What is
            // handed in here is what the record already says, and
            // [`Settings::save_config`] takes it back out. A pattern that will
            // not compile is still turned down before any of this is written,
            // the endpoint putting every sent rule through
            // [`IgnoreRule::trouble`] first.
            ignored_comments,
            // And the declared servers, whole and undropped, for the reason the
            // rules above are: what reaches here has already been through
            // [`trouble_among`] at the endpoint, which refuses what the reading
            // half would merely skip.
            mcp_servers,
            // As it was typed, and away altogether where the box was cleared:
            // there is nothing to configure in an empty text, and a key holding
            // one would read as a setting somebody made.
            instructions: prose_written(instructions),
            // And nothing for the Keeper, which the page never draws: what
            // keeps a save from taking it away is
            // [`Config::keeping_what_the_page_never_drew`], as it is for
            // `session_path`.
            kept_by: None,
        }
    }

    /// Every Author there is, in the order they were written down — empty
    /// where nobody has said who anything is committed as.
    ///
    /// The first of them is the one Author an installation that never added a
    /// second has, and the one the wizard and the Git section are about.
    pub fn authors(&self) -> &[Author] {
        &self.authors
    }

    /// And the Author whose uuid is `id`, or `None` where there is none.
    pub fn author(&self, id: &str) -> Option<&Author> {
        self.authors.iter().find(|author| author.id == id)
    }

    /// Whether the token of the Author whose uuid is `id` is awaited here: its
    /// record says a token is held for it, and no copy has reached this
    /// device's `secrets.yaml` yet — it travels from whichever member holds
    /// one (ADR-0028). Working as that Author without it was turned down, and
    /// so was the host's own login in its place (ADR-0025).
    ///
    /// The built-in GitHub's token, which is the one a Repo's Author is asked
    /// for while GitHub is the Forge every matched Repo is on — see
    /// [`Config::token_awaited_on`] for any other.
    pub(crate) fn token_awaited(&self, id: &str) -> bool {
        self.token_awaited_on(id, crate::plugins::built_in::GITHUB)
    }

    /// And the same of the Author's token for the Forge `forge`.
    pub(crate) fn token_awaited_on(&self, id: &str, forge: &str) -> bool {
        self.awaited
            .iter()
            .any(|(author, awaited)| author == id && awaited == forge)
    }

    /// The Author a Repo recorded as `recorded` is committed and pushed as:
    /// the one with that uuid — made on this device or any other, which is the
    /// one list — or, where the Repo records none, the one Author there is,
    /// where there is exactly one.
    ///
    /// The fallback is the promise that one Author changes nothing: a Repo
    /// registered before anybody was configured is that one Author's the way
    /// every Repo is once there is only one to be. With more than one it is
    /// nobody's, which is an Author still to pick — see
    /// [`crate::repos::entry`]. A uuid no longer in the list is nobody either,
    /// rather than whoever happens to be first: the wrong name on a commit is
    /// the mistake an Author per Repo exists to stop.
    pub fn author_of(&self, recorded: Option<&str>) -> Option<&Author> {
        match (recorded, self.authors.as_slice()) {
            (Some(id), _) => self.author(id),
            (None, [only]) => Some(only),
            (None, _) => None,
        }
    }

    /// Why a Repo recorded as `recorded` has no Author to work as, where the
    /// reason is the Repo's record rather than an Author's fields: a uuid no
    /// Author holds any more, none recorded among several, or an Author whose
    /// token is awaited here — see [`Config::token_awaited`]. `None` where
    /// [`Config::author_of`] finds one to work as, and where no Author is
    /// configured at all: there is nobody to pick instead, and what every door
    /// already says — that no git author is set — is the whole of it.
    ///
    /// Asked at every door that commits as the Repo's Author, so that an
    /// Author removed is named for what it is rather than read as nobody
    /// having set an author (ADR-0025). Falling back to the first Author was
    /// turned down there.
    pub fn author_missing(&self, recorded: Option<&str>) -> Option<Unauthored> {
        match recorded {
            Some(_) if self.authors.is_empty() => None,
            Some(id) if self.author(id).is_none() => Some(Unauthored::Gone),
            Some(id) => self.token_awaited(id).then_some(Unauthored::TokenAwaited),
            None if self.authors.len() > 1 => Some(Unauthored::Unpicked),
            None => None,
        }
    }

    /// The token `author` works as, out of `secrets`: whatever this device's
    /// file holds under its uuid.
    pub(crate) fn token_of<'s>(&self, author: &Author, secrets: &'s Secrets) -> Option<&'s str> {
        secrets.author_token(author.id())
    }

    /// And the one they work as on the Forge `forge`, which is the same
    /// reading for any Forge: one token per Forge per Author (ADR-0030).
    pub(crate) fn token_of_on<'s>(
        &self,
        author: &Author,
        secrets: &'s Secrets,
        forge: &str,
    ) -> Option<&'s str> {
        secrets.author_token_on(author.id(), forge)
    }

    /// The config a **Keeper** writes for its **Annex** before the Annex first
    /// starts: whose it is, and nothing else, so every other section reads as
    /// nobody having said. **No Author of its own**: the Annex is a linked
    /// Member, so the Keeper's Authors reach it as records like any member's
    /// (ADR-0028).
    pub fn of_an_annex(kept_by: KeptBy) -> Config {
        Config {
            kept_by: Some(kept_by),
            ..Config::default()
        }
    }

    /// The whole of `config.yaml` as this config writes it — see
    /// [`Secrets::text`] for why a text.
    pub fn text(&self) -> std::io::Result<String> {
        yaml(self)
    }

    /// And what this file says about the languages: the map an installer
    /// writes, with `rust_build_cache` read underneath it as Rust's `enabled`
    /// and `size`.
    ///
    /// The old key **under** the new map rather than beside it, which is the
    /// whole of the compatibility rule: a `config.yaml` written by the released
    /// version reads exactly as it did, and where both say something about Rust
    /// the map wins — see [`Languages::of_rust`]. Nothing downstream has to ask
    /// which of the two a value came from.
    ///
    /// What the built-ins are then merged under is
    /// [`crate::languages::configured`], which is what a session is actually
    /// built from.
    pub fn languages(&self) -> Languages {
        Languages::of_rust(
            self.rust_build_cache.enabled(),
            self.rust_build_cache.size(),
        )
        .merged(&self.languages)
    }

    /// What the built-in Language plugins' records say of their languages,
    /// where they are held — see [`Config::plugin_languages`].
    pub fn plugin_languages(&self) -> Option<&crate::languages::Held> {
        self.plugin_languages.as_ref()
    }

    /// And what the Cleanup is to do after an archiving, which is a trim at
    /// three days and no delete at all where nobody has said otherwise.
    pub fn cleanup(&self) -> &Cleanup {
        &self.cleanup
    }

    /// And how much Verkstead runs at once, which is three stages of one roadmap
    /// and four Conversations across the whole server where nobody has said
    /// otherwise.
    pub fn at_once(&self) -> &AtOnce {
        &self.at_once
    }

    /// And how a conflict is resolved where the Repo it is in says nothing,
    /// which is a merge until somebody says otherwise.
    ///
    /// Where the switch above answers rather than the field beside it: there is
    /// no third state to draw, so what comes back is where the setting *sits*
    /// and not whether anybody has been here.
    pub fn conflict_resolution(&self) -> ConflictResolution {
        self.conflict_resolution
            .unwrap_or(ConflictResolution::Merge)
    }

    /// And whether the wrap-up shares the record to the pull request when the
    /// work settles to Done, which is **off** until somebody says otherwise.
    ///
    /// Read the way the two above it are: where the setting sits, rather than
    /// whether anybody has been here.
    pub fn share_on_done(&self) -> bool {
        self.share_on_done.unwrap_or(false)
    }

    /// And the binds it holds, in the order they were written down. An empty
    /// list where nobody has added any, which is a sandbox with whatever the
    /// installation configured and nothing beside it.
    pub fn sandbox_binds(&self) -> &[String] {
        &self.sandbox_binds
    }

    /// And how much memory one session of this device may take before the
    /// kernel ends it — the **Memory Ceiling**, in bytes — or `None` where
    /// nobody has written a figure down and where what they wrote is not one.
    ///
    /// **The device's own rather than a work setting mirrored across the
    /// cluster** (ADR-0032): what a session may take is a fact about the machine
    /// it is taken from, and one number would be wrong on every other device of
    /// a cluster. So this key is read off this file and is never replicated.
    ///
    /// `None` is the device's own default in force instead, which the packaged
    /// module passes and which is 8 GB where nothing did — see
    /// [`crate::sandbox::ceiling::in_force`], the one caller, and
    /// [`crate::sandbox::ceiling::read`] for the grammar. Read at every spawn,
    /// the way the build cache's size is: a figure changed from a phone applies
    /// to the next session and leaves whatever is running alone.
    pub fn session_memory_ceiling(&self) -> Option<u64> {
        self.session_memory_ceiling
            .as_deref()
            .and_then(crate::sandbox::ceiling::read)
    }

    /// And the figure exactly as it is written down, and `None` where nobody has
    /// written one: what the settings page draws in its field, a figure nothing
    /// could read included.
    ///
    /// As written for the reason a language's size is — see
    /// [`crate::languages::Entry::size_configured`]: it is what a save puts back,
    /// and a page that redrew a hand-edit it could not read as the default would
    /// take somebody's typo away without saying so. The page says it is not a
    /// size instead.
    pub fn session_memory_ceiling_written(&self) -> Option<&str> {
        self.session_memory_ceiling.as_deref()
    }

    /// And the directories a session's `PATH` leads with, in the order they
    /// were written down. An empty list where nothing has been installed and
    /// nobody has typed one, which is a session's `PATH` composed out of the
    /// server's own and nothing else.
    pub fn session_path(&self) -> &[String] {
        &self.session_path
    }

    /// And the Keeper this Verkstead is the Annex of, or `None` for one nobody
    /// keeps — which is every Verkstead but an Annex.
    pub fn kept_by(&self) -> Option<&KeptBy> {
        self.kept_by.as_ref()
    }

    /// The same config with `keeper` as its `kept_by` — see
    /// [`Settings::keep_by`], and [`crate::annex::booting::InTheBox`], which writes one
    /// into a box rather than a directory. `false` is a config that said so
    /// already, left as it was.
    pub fn keep_by(&mut self, keeper: &KeptBy) -> bool {
        if self.kept_by.as_ref() == Some(keeper) {
            return false;
        }

        self.kept_by = Some(keeper.clone());
        true
    }

    /// The same config with the **two at-once numbers** as `keeper` says them
    /// — what a Keeper hands its Annex at every start, so a change on the
    /// Keeper reaches the Annex's sessions at its next (see
    /// [`crate::annex::booting`]).
    ///
    /// **The numbers and nothing else** (ADR-0024, *The Annex has no settings
    /// of its own*): `roadmap_stages` and `conversations`, which say how much
    /// of a machine Verkstead helps itself to — and the machine an Annex runs
    /// on is its Keeper's, so they are the Keeper's to say. Everything about
    /// the Annex's own machine stands as it was: its sandbox binds,
    /// `session_path`, `session_memory_ceiling`, `languages` and `kept_by`.
    ///
    /// **And nothing about the work.** The Cleanup, how a conflict is
    /// resolved, whether the record is shared on Done, the comments Wrapping
    /// ignores and whether a roadmap's stages run side by side are
    /// **Replicated records** rather than keys of anybody's file (ADR-0033),
    /// and the Annex, a linked Member, pulls them the way every member does —
    /// so a save made on its Keeper, or on any other device of the cluster,
    /// reaches it without a boot in between. Nor the Authors, the Instructions
    /// or the MCP servers, records before them and for the same reason
    /// (ADR-0028).
    ///
    /// A key for any of those the Annex's file still holds is the Keeper's old
    /// copy from before it was a record: the Annex drops it at its own start
    /// rather than taking it up, and a start of this one never writes it back
    /// — a copy-in that did would leave the Annex's file disagreeing with its
    /// own records for good.
    pub fn working_as(&self, keeper: &Config) -> Config {
        Config {
            at_once: self.at_once.clone().numbers_of(&keeper.at_once),
            ..self.clone()
        }
    }

    /// The same config with the keys the settings page never drew as they
    /// already stand.
    ///
    /// What a save from that page goes through, because one request writes the
    /// whole of `config.yaml` and the page is not the only thing that writes
    /// it. Three of them:
    ///
    /// - `session_path`, which the page has no field for at all — an install
    ///   writes it and a hand-edit changes it, and a config built out of what
    ///   was sent would write the file with the key gone and a harness
    ///   Verkstead installed unreachable.
    /// - `kept_by`, which the page has no field for either — the Keeper writes
    ///   it, and a save that dropped it would leave an Annex that has forgotten
    ///   who keeps it.
    /// - every `languages` entry, whole: each is an installer's, the page
    ///   drawing none of them now that every language is a Language plugin's.
    ///   An entry nothing could read goes back as the text it was written in,
    ///   that being the whole of what is left of it once it did not load, and
    ///   it is still what the installer is about to go and fix.
    /// - every Author but the one the Git section is about, which the page
    ///   sends alone.
    pub fn keeping_what_the_page_never_drew(mut self, kept: &Config) -> Config {
        self.session_path = kept.session_path.clone();
        self.kept_by = kept.kept_by.clone();
        self.languages = kept.languages.clone();

        // And every Author the page did not draw, the one it did written over
        // its own entry where the file already has it and on the end where it
        // is new: the Git section is about one Author at a time, so a save
        // built out of what it sent would take every other one away.
        let drawn = std::mem::take(&mut self.authors);

        self.authors = kept.authors.clone();

        for author in drawn {
            match self.authors.iter_mut().find(|kept| kept.id == author.id) {
                Some(kept) => *kept = author,
                None => self.authors.push(author),
            }
        }

        self
    }

    /// And the same config with `directory` on the end of that list, which is
    /// what an install landing in one writes — see
    /// [`crate::sandbox::installed_into`], the one caller.
    ///
    /// A directory already written down is not written twice: an install run a
    /// second time is the same directory, and a list holding it twice would be
    /// a `PATH` entry searched twice.
    pub fn with_session_path(mut self, directory: &Path) -> Config {
        let directory = directory.to_string_lossy().into_owned();

        if !self.session_path.contains(&directory) {
            self.session_path.push(directory);
        }

        self
    }

    /// And the comments nothing is ever to be dispatched about, in the order
    /// they were written down. An empty list where nobody has added any, which
    /// is every comment on every pull request being somebody's to address.
    pub fn ignored_comments(&self) -> &[IgnoreRule] {
        &self.ignored_comments
    }

    /// And the MCP servers declared for this installation, in the order they
    /// were written down. Empty where nobody has declared any, which is a
    /// Conversation with nothing to attach — and what every installation before
    /// this one looks like.
    pub fn mcp_servers(&self) -> &[McpServer] {
        &self.mcp_servers
    }

    /// What the live declarations say behind one name a Conversation holds:
    /// one, none, or two or more.
    ///
    /// Two or more can only come about by replication — the press refuses a
    /// name another live declaration has — from two devices that each declared
    /// it while apart (ADR-0028). Neither is the one meant, so neither is
    /// launched, and the chip says the two clash until one is removed;
    /// newest-declaration-wins was turned down.
    pub fn declaration_of(&self, name: &str) -> Declaration<'_> {
        let mut named = self
            .mcp_servers
            .iter()
            .filter(|server| server.name() == Some(name));

        match (named.next(), named.next()) {
            (None, _) => Declaration::Gone,
            (Some(server), None) => Declaration::One(server),
            (Some(_), Some(_)) => Declaration::Clash,
        }
    }

    /// And the ones `attached` names, each as its name and the URL it is
    /// reached at — which is what a Conversation's chips come to at the moment
    /// a session is launched.
    ///
    /// **In the order they were attached** rather than the order they were
    /// declared in: the chips are the Conversation's list, and it is the
    /// Conversation being launched.
    ///
    /// **A name nothing declares is left out**, silently as far as the launch
    /// goes, **and so is a name two declarations clash over** — see
    /// [`Config::declaration_of`]. Either chip is already drawn saying so —
    /// see the server's `conversations::attached_servers` — and there is
    /// nowhere to send an agent, so there is nothing to write into a root and
    /// nothing to tell a session about. Holding the launch over it would stop
    /// the work for a reference the human can see is broken.
    pub fn servers_among<'a>(&'a self, attached: &[String]) -> Vec<(&'a str, &'a str)> {
        self.declarations_among(attached)
            .filter_map(|server| Some((server.name()?, server.url()?)))
            .collect()
    }

    /// The one live declaration behind each of `attached` that has exactly
    /// one, in the order they were attached.
    fn declarations_among<'a>(
        &'a self,
        attached: &[String],
    ) -> impl Iterator<Item = &'a McpServer> {
        attached
            .iter()
            .filter_map(|name| match self.declaration_of(name) {
                Declaration::One(server) => Some(server),
                Declaration::Gone | Declaration::Clash => None,
            })
            .collect::<Vec<_>>()
            .into_iter()
    }

    /// And the same again with the header values `secrets` keeps for each of
    /// them, which is what a Built Root is written out of.
    ///
    /// The one place the two files are put together. [`Config::servers_among`]
    /// answers which servers and where, which is what a prompt names and what a
    /// page could be shown; this answers what is *sent* to them, and a caller
    /// that wanted only the names should ask the other.
    ///
    /// A header the declaration names and the secrets keep nothing for is left
    /// out rather than sent empty: an empty header is not the credential the
    /// service asked for, and a request without one fails where a request with
    /// an empty one fails obscurely — which is [`blank_is_nothing`]'s reason
    /// said about a header.
    pub fn attached_among(&self, attached: &[String], secrets: &Secrets) -> Vec<AttachedServer> {
        self.declarations_among(attached)
            .filter_map(|server| {
                Some(AttachedServer {
                    name: server.name()?.to_owned(),
                    url: server.url()?.to_owned(),
                    headers: server
                        .headers()
                        .iter()
                        .filter_map(|header| {
                            Some((
                                header.clone(),
                                secrets.mcp_header(server.key()?, header)?.to_owned(),
                            ))
                        })
                        .collect(),
                })
            })
            .collect()
    }

    /// And the text every session is given, which is empty where nobody has
    /// typed one — a session told nothing beyond what its Repo carries.
    ///
    /// A `&str` rather than an `Option`, because the two states a caller could
    /// tell apart are the same state: nothing configured and a text of nothing
    /// are both nothing to say, and every caller of this asks the one question
    /// of whether there is anything to say at all.
    pub fn instructions(&self) -> &str {
        self.instructions.as_deref().unwrap_or_default()
    }
}

/// The shared Rust build cache as the released version wrote it: whether
/// sessions get one, and how much disk its compiled half may take.
///
/// **Where Rust's two keys used to be said, and what is still read.** They are
/// keys of Rust's entry under `languages` now — see [`crate::languages`] — and
/// this is read underneath that map so a `config.yaml` written before it
/// existed says exactly what it always did. Nothing writes it: a save from the
/// settings page carries what is here into the map and leaves the key out, so
/// the first press migrates the file and the second has nothing left to
/// migrate.
///
/// Both halves are optional and both are absent on a machine nobody has been to
/// the settings page of — which is **on**, at the default size. That is the
/// whole of the shape, and it is deliberate: a human should never have a worse
/// experience for not having checked the settings, so an unwritten file says
/// what a switch somebody turned on says. Neither half falls back here any
/// more, the two defaults being the descriptor's — an absent key is an absent
/// key, and what an absent key comes to is [`crate::languages::Descriptor`]'s
/// to say for every language at once.
///
/// Not public any more either, for the same reason: nothing outside this file
/// asks about Rust's build cache, because there is no such thing to ask about —
/// there are descriptors, and one of them happens to be Rust's.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct RustBuildCache {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enabled: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    size: Option<String>,
}

impl RustBuildCache {
    /// Whether the key says anything at all, which is what keeps an empty one
    /// out of the file a save writes.
    ///
    /// Nothing in it is nothing to migrate: a `rust_build_cache:` holding two
    /// absent keys would be the shape of a setting nobody ever made.
    fn says_nothing(&self) -> bool {
        self.enabled.is_none() && self.size.is_none()
    }

    /// Whether a session gets one. Nothing configured is **on**.
    fn enabled(&self) -> Option<bool> {
        self.enabled
    }

    /// And how big its compiled half may get, exactly as it is written down.
    fn size(&self) -> Option<String> {
        self.size.clone()
    }
}

/// What the Cleanup does to an archived Conversation, and how long after the
/// archiving it does it.
///
/// Two steps on two clocks, each counted from `archived_at` and neither waiting
/// on the other — see [`crate::cleanup`]. A **trim** takes the bulk: the full
/// agent output, the Transcripts and the session names, which is everything a
/// Share never carried. A **delete** takes the whole Conversation.
///
/// The two default the opposite ways about, and that is the whole shape of the
/// section. A trim is **on**, at [`crate::cleanup::TRIMMED_AFTER`] days: what it
/// takes is what nobody opens twice, and a human should not be keeping gigabytes
/// of session output for never having found this page. A delete is **off**, at
/// [`crate::cleanup::DELETED_AFTER`] days where it is turned on: it is the one
/// thing in Verkstead that forgets, and forgetting is not something to start
/// doing to somebody who has never said it should.
///
/// A delete sooner than a trim is not refused and is nothing to fix: the two
/// clocks are independent, so the Conversation is simply deleted before it was
/// ever trimmed, which is the reading of the two numbers a human typed.
///
/// **And the whole block is one Replicated record now** (ADR-0033), both steps
/// together: they are one pane, one form and one save, and a step's days mean
/// nothing without whether that step is on. The `cleanup:` key an installation
/// from before wrote is taken up once and dropped, and from then on what
/// [`Settings::config`] lays here is the record's — see
/// [`crate::replicating::work_settings`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Cleanup {
    #[serde(default, skip_serializing_if = "CleanupStep::says_nothing")]
    trim: CleanupStep,

    #[serde(default, skip_serializing_if = "CleanupStep::says_nothing")]
    delete: CleanupStep,
}

impl Cleanup {
    /// What a settings page has just been told: the two rows, in the order they
    /// are read down.
    pub fn of(trim: CleanupStep, delete: CleanupStep) -> Cleanup {
        Cleanup { trim, delete }
    }

    /// Whether the block says anything at all, which is what keeps an empty one
    /// out of the file a save writes — see [`RustBuildCache::says_nothing`],
    /// which is there for the same reason.
    ///
    /// It matters more here than it does there, the block having left this file
    /// for a record of its own: a `cleanup:` serialised as an empty mapping
    /// would be a key the next start read as still there, and so a block a
    /// human's save on another device was ignored in favour of for good.
    pub(crate) fn says_nothing(&self) -> bool {
        self.trim.says_nothing() && self.delete.says_nothing()
    }

    /// The block with both switches written down, which is the shape a record
    /// holds it in: an absent switch and one written where that switch already
    /// sits say the same thing, and two blocks that say the same thing are one
    /// value rather than two.
    pub(crate) fn as_a_record_holds_it(&self) -> Cleanup {
        Cleanup {
            trim: CleanupStep {
                enabled: Some(self.trims()),
                days: self.trim.days,
            },
            delete: CleanupStep {
                enabled: Some(self.deletes()),
                days: self.delete.days,
            },
        }
    }

    /// Whether the block says only what nothing said would say: the trim on,
    /// the delete off, and neither duration typed.
    ///
    /// Which is what a save nobody chose anything in looks like — the pane
    /// writes both switches whether or not anybody touched them — and so what
    /// takes nothing up and writes no record, the way the merge and the off
    /// beside it do.
    pub(crate) fn says_only_the_defaults(&self) -> bool {
        self.as_a_record_holds_it() == Cleanup::default().as_a_record_holds_it()
    }

    /// Whether an archived Conversation has its bulk taken. Nothing configured
    /// is **on**.
    pub fn trims(&self) -> bool {
        self.trim.enabled.unwrap_or(true)
    }

    /// And how many days after the archiving, which is
    /// [`crate::cleanup::TRIMMED_AFTER`] where nobody has typed one.
    pub fn trim_after(&self) -> u32 {
        self.trim.days.unwrap_or(crate::cleanup::TRIMMED_AFTER)
    }

    /// And the days exactly as they are written down, and `None` where nobody
    /// has written any: what a settings page draws as a placeholder rather than
    /// as a value somebody chose.
    pub fn trim_after_configured(&self) -> Option<u32> {
        self.trim.days
    }

    /// Whether an archived Conversation is deleted for good in the end. Nothing
    /// configured is **off**.
    pub fn deletes(&self) -> bool {
        self.delete.enabled.unwrap_or(false)
    }

    /// And how many days after the archiving, which is
    /// [`crate::cleanup::DELETED_AFTER`] where nobody has typed one.
    pub fn delete_after(&self) -> u32 {
        self.delete.days.unwrap_or(crate::cleanup::DELETED_AFTER)
    }

    /// And the days as they are written down, read the way the trim's are and
    /// drawn the same way.
    pub fn delete_after_configured(&self) -> Option<u32> {
        self.delete.days
    }
}

/// One of the Cleanup's two steps as the human left it: whether it happens, and
/// how long after the archiving.
///
/// Both halves optional and both absent on a machine nobody has been to the
/// settings page of, because what either of them falls back to is the *step's*
/// business rather than this type's — a trim and a delete are the same shape
/// and different answers, and [`Cleanup`] is where the two are told apart.
///
/// The days are a whole number of them and nothing else. A hand-edit that wrote
/// prose there leaves the duration unmade rather than the file unread, which is
/// this module's rule about everything it is told.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct CleanupStep {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enabled: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    days: Option<u32>,
}

impl CleanupStep {
    /// Whether this step says anything at all — see [`Cleanup::says_nothing`],
    /// which is what keeps an empty block out of the file a save writes.
    fn says_nothing(&self) -> bool {
        self.enabled.is_none() && self.days.is_none()
    }

    /// What a settings page has just been told: the switch, and the days where
    /// a number was typed.
    ///
    /// An empty box is no duration configured, the way an empty build cache
    /// size is: clearing it is how the human asks for the default back. So is
    /// anything that is not a whole number of days — the page sends what was
    /// typed, and a duration nobody can read is a duration nobody set.
    pub fn of(enabled: bool, days: Option<String>) -> CleanupStep {
        CleanupStep {
            enabled: Some(enabled),
            days: days.and_then(days_typed),
        }
    }
}

/// The whole number of days a field holds, or `None` where it holds anything
/// else — an empty box, a space, a word, a fraction, a number of days nobody
/// could wait.
fn days_typed(days: String) -> Option<u32> {
    blank_is_nothing(days)?.parse().ok()
}

/// How much Verkstead runs at once, as the human left it.
///
/// Two numbers, because there are two limits and both are in force: how many
/// stages of **one roadmap** may be under way together — see
/// [`crate::continuing::begin`], which holds every start to it — and how
/// many Conversations take a place across the **whole server**, whatever roadmap
/// or Process they belong to, which the same start is held to beside it and
/// [`crate::places`] counts at every look. ADR-0021 is where the three and the
/// four came from, and why the second sits beside the first: one roadmap cannot
/// take the whole server by default.
///
/// **And a switch in front of the first of them**, because whether a roadmap's
/// stages run side by side at all is a choice now and the fan-out is off where
/// nobody has made it — ADR-0031, *Stages run side by side only where asked*.
/// Unset, false, or anything else that is not `true` runs every roadmap one
/// stage at a time, which is [`crate::stages::RoadmapPlaces::InSequence`]; the
/// number beside it keeps its value and its meaning for when the switch is on,
/// and nothing consults it while it is off. See
/// [`crate::stages::RoadmapPlaces::now`], where the two are read together.
///
/// **The switch is the one field here that is not this file's**: it is a
/// **Replicated record** for the whole cluster (ADR-0033), its key taken up out
/// of the `at_once:` block once and dropped, and what [`Settings::config`] lays
/// here afterwards is the record's — see
/// [`crate::replicating::work_settings`], and [`Config::working_as`] for what
/// that leaves a Keeper to copy into its Annex. It is held in the struct
/// because the block it was written in is read whole, and because the take-up
/// is what has to find it.
///
/// A section rather than two keys on their own because the question both answer
/// is *how much of this machine does Verkstead help itself to*, and the settings
/// page draws it as one card for that reason.
///
/// Both optional and both absent on a machine nobody has been to the settings
/// page of, which is [`crate::stages::AT_ONCE`] and
/// [`crate::stages::CONVERSATIONS_AT_ONCE`] — the shape [`RustBuildCache`] has
/// and for the same reason: a human should never have a worse experience for not
/// having checked the settings.
///
/// **And neither is ever less than one.** A roadmap with no places starts
/// nothing, ever, and a server with none starts nothing at all; a pipeline that
/// has silently stopped is the failure this whole thing is about — so the
/// settings page refuses a number below one rather than writing it, and a
/// hand-edit that wrote one anyway is read as nobody having said. Which is the
/// same default every other way of saying nothing here means.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AtOnce {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    roadmap_stages: Option<usize>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    conversations: Option<usize>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    stages_side_by_side: Option<bool>,
}

impl AtOnce {
    /// What a settings page has just been told: each number where one was typed.
    ///
    /// An empty box is nothing configured, the way an empty build cache size is:
    /// clearing it is how the human asks for the default back. So is anything
    /// that is not a whole number of at least one — the page refuses those
    /// rather than sending them, and a save that carried one anyway is a save
    /// that configured nothing.
    /// And the switch beside them as the *server* holds it rather than as the
    /// page sent it — the page sends no value for it at all now. It is a
    /// record for the whole cluster (ADR-0033), so a save never writes it into
    /// this file: [`Settings::save_config`] takes the one key back out, the two
    /// numbers around it staying, and [`Settings::config`] lays the record's
    /// answer over whatever is left.
    pub fn of(
        roadmap_stages: Option<String>,
        conversations: Option<String>,
        stages_side_by_side: bool,
    ) -> AtOnce {
        AtOnce {
            roadmap_stages: roadmap_stages.and_then(limit_typed),
            conversations: conversations.and_then(limit_typed),
            stages_side_by_side: Some(stages_side_by_side),
        }
    }

    /// And the same section tidied as the file is read: a limit of none at all is
    /// nobody having said, whichever of the two it was written against.
    ///
    /// The one thing in this section that can be wrong, and it is wrong the way
    /// everything in these files is wrong — quietly, and never as an error. What
    /// `roadmap_stages: 0` asks for is a roadmap that never starts anything and
    /// what `conversations: 0` asks for is a server that never does, neither of
    /// which is a thing to configure; read as unset they are the numbers the keys
    /// would have meant if they had not been there at all.
    fn read(self) -> AtOnce {
        AtOnce {
            roadmap_stages: self.roadmap_stages.filter(|places| *places >= 1),
            conversations: self.conversations.filter(|places| *places >= 1),

            // Nothing to tidy beside them: a switch has two answers, and every
            // other way of writing one down is nobody having said — which the
            // accessor below reads as off.
            stages_side_by_side: self.stages_side_by_side,
        }
    }

    /// And the same section with `keeper`'s two numbers in place of this one's
    /// — what a Keeper hands its Annex at every boot, see
    /// [`Config::working_as`], the machine the Annex runs on being the
    /// Keeper's.
    ///
    /// **The switch beside them is left exactly as it was**, which on an Annex
    /// is absent: it is the cluster's rather than either machine's (ADR-0033),
    /// so the Keeper's answer reaches the Annex as a record it pulls and never
    /// as a key written into its file. Copying the block whole would write the
    /// one key the take-up has just dropped back into it at every boot, for a
    /// file that disagreed with its own records and a log line at every read
    /// saying the key was ignored.
    fn numbers_of(self, keeper: &AtOnce) -> AtOnce {
        AtOnce {
            roadmap_stages: keeper.roadmap_stages,
            conversations: keeper.conversations,
            stages_side_by_side: self.stages_side_by_side,
        }
    }

    /// How many stages of one roadmap may be under way together, which is
    /// [`crate::stages::AT_ONCE`] where nobody has said.
    pub fn roadmap_stages(&self) -> usize {
        self.roadmap_stages.unwrap_or(crate::stages::AT_ONCE)
    }

    /// And the number exactly as it is written down, and `None` where nobody has
    /// written one: what a settings page draws as a placeholder rather than as a
    /// value somebody chose.
    pub fn roadmap_stages_configured(&self) -> Option<usize> {
        self.roadmap_stages
    }

    /// How many Conversations take a place across the whole server, which is
    /// [`crate::stages::CONVERSATIONS_AT_ONCE`] where nobody has said.
    ///
    /// Read afresh at every start and at every look rather than held from
    /// startup, the way the git author and the build cache are: a number changed
    /// on the settings page is in force at the next start, and nothing already
    /// running is stopped by it.
    pub fn conversations(&self) -> usize {
        self.conversations
            .unwrap_or(crate::stages::CONVERSATIONS_AT_ONCE)
    }

    /// And that number exactly as it is written down, for the reason the one
    /// above it is read that way.
    pub fn conversations_configured(&self) -> Option<usize> {
        self.conversations
    }

    /// Whether a roadmap's stages may run **side by side**, which is off where
    /// nobody has said otherwise.
    ///
    /// Off rather than on because putting a fanned-out roadmap's branches back
    /// into one sequence to merge them costs more than the fan-out buys —
    /// ADR-0031 — so the three ways of saying nothing here all mean the cheaper
    /// of the two. The numbers above are the answer a human would have chosen
    /// anyway; this is the answer they get before they have chosen.
    ///
    /// **And the whole cluster's rather than this machine's** (ADR-0033),
    /// unlike the two numbers above it: ticked on one device, a roadmap fans
    /// out on every device its stages land on. So what this reads is the
    /// record laid over the file by [`Settings::config`], the key itself having
    /// been taken up once and dropped — see
    /// [`crate::replicating::work_settings`].
    ///
    /// Read afresh at the point of use rather than held from startup, the way
    /// those numbers are: a tick flipped from a phone decides what the next
    /// start does, and nothing already running is stopped by it.
    pub fn stages_side_by_side(&self) -> bool {
        self.stages_side_by_side.unwrap_or(false)
    }
}

/// The whole number of places a field holds, or `None` where it holds anything
/// else — an empty box, a space, a word, a fraction, and the nought that would
/// start nothing.
fn limit_typed(places: String) -> Option<usize> {
    blank_is_nothing(places)?
        .parse()
        .ok()
        .filter(|places| *places >= 1)
}

/// The name and the email address a session's commits are by: an
/// [`Author`]'s git half, which is what a sandbox and a publish are handed.
///
/// Two halves, each on its own: a human who has filled in one and not the other
/// gets the one they filled in, and git says what is still missing. Nothing here
/// substitutes a default — a commit by `verkstead@localhost` is worse than a
/// commit that would not be made, because it is the one nobody notices.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GitAuthor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}

impl GitAuthor {
    /// The author a settings page has just been told, each half on its own and
    /// each blank half nobody — see [`blank_is_nothing`].
    pub fn of(name: Option<String>, email: Option<String>) -> GitAuthor {
        GitAuthor {
            name: name.and_then(blank_is_nothing),
            email: email.and_then(blank_is_nothing),
        }
    }

    /// What `user.name` is inside a sandbox, where one is configured.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// And what `user.email` is.
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }
}

/// Why a Repo has no Author to commit and push as, where the reason is the
/// Repo's own record — see [`Config::author_missing`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unauthored {
    /// It records a uuid no Author holds: one removed.
    Gone,

    /// It records none, and there is more than one Author it could be.
    Unpicked,

    /// It records an Author whose token is held on another device, and the
    /// copy of it has not reached this one: working as that Author without it
    /// was turned down, and so was the host's own login in its place
    /// (ADR-0025). It comes from whichever member holds one (ADR-0028).
    TokenAwaited,
}

/// An Author as this device holds its record, for [`Settings::holding_authors`]
/// (ADR-0028): the Author, and whether its record says a token is held for it,
/// which is awaited here until this device's `secrets.yaml` holds a copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    author: Author,

    /// The Forges its record says a token is held for, by plugin uuid.
    holds_tokens: BTreeSet<String>,
}

impl Recorded {
    /// An Author whose record says a token is held for the built-in GitHub
    /// where `holds_token`, and for nothing else.
    pub fn of(author: Author, holds_token: bool) -> Recorded {
        let holds_tokens = match holds_token {
            true => BTreeSet::from([crate::plugins::built_in::GITHUB.to_owned()]),
            false => BTreeSet::new(),
        };

        Recorded::holding(author, holds_tokens)
    }

    /// And one whose record says a token is held for each of `holds_tokens`.
    pub fn holding(author: Author, holds_tokens: BTreeSet<String>) -> Recorded {
        Recorded {
            author,
            holds_tokens,
        }
    }

    /// The uuid of the Author it is.
    pub(crate) fn id(&self) -> &str {
        self.author.id()
    }
}

/// Who a Repo's work is committed and pushed as: a git name, an email and —
/// in the other file, under the uuid — a GitHub token (ADR-0025).
///
/// **Keyed by a uuid** rather than by a name, because the uuid is what a Repo
/// records and what every device of a cluster agrees on, so the display name is
/// free to change. The display name is for rows and pickers, and falls back to
/// the git name where nobody typed one. No signing key: Verkstead hands a
/// session none, and an Author is not where that starts.
///
/// Either half of the git name and email may be missing, for the reason
/// [`GitAuthor`]'s may.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Author {
    /// Read as an empty string where an entry has none, and that entry dropped
    /// — see [`authors_kept`].
    #[serde(default)]
    id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}

impl Author {
    /// The Author a settings page has just been told about, every blank half
    /// nobody — see [`blank_is_nothing`].
    pub fn of(
        id: String,
        display_name: Option<String>,
        name: Option<String>,
        email: Option<String>,
    ) -> Author {
        Author {
            id,
            display_name: display_name.and_then(blank_is_nothing),
            name: name.and_then(blank_is_nothing),
            email: email.and_then(blank_is_nothing),
        }
    }

    /// The uuid a Repo records, and its token is kept under.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What it was named for the rows it is drawn in, where anybody named it.
    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    /// What it is called on a screen: the display name, or the git name where
    /// nobody gave one — and what the viewer's `authorLabel` calls one with
    /// neither, so that a refusal and the row it sends the human to agree.
    pub fn called(&self) -> &str {
        self.display_name().or(self.name()).unwrap_or("New author")
    }

    /// What `user.name` is inside a sandbox of one of its Repos.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// And what `user.email` is.
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    /// Its git half, which is what a sandbox and a publish are handed.
    pub fn git_author(&self) -> GitAuthor {
        GitAuthor {
            name: self.name.clone(),
            email: self.email.clone(),
        }
    }

    /// Its name and email as a [`Signature`], or `None` where either half is
    /// missing.
    pub(crate) fn configured(&self) -> Option<Signature> {
        Signature::configured(&self.git_author())
    }
}

/// The Keeper a Verkstead is the Annex of: its Device Id, and its device
/// certificate's fingerprint in the spelling a fingerprint is printed in —
/// uppercase hex pairs joined by `:`, over the SHA-256 of the certificate's DER
/// (ADR-0024, *The Keeper's Join*).
///
/// Both halves or neither: an id with no fingerprint is a Keeper nothing could
/// tell from an impostor, and a fingerprint with no id is one no record could
/// name — see [`kept_written`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct KeptBy {
    device: String,
    fingerprint: String,

    /// And where the Annex dials its Keeper, where the Keeper said: an address
    /// that does not move with the Keeper's network — the Windows host's side
    /// of WSL's NAT at the Keeper's peer port, or the loopback at it under
    /// mirrored networking (ADR-0024, *The Keeper and its Annex reach each
    /// other directly*). Not a half of the pair above: a Keeper that names
    /// none is one its Annex reaches at what it advertises.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<String>,
}

impl KeptBy {
    /// The Keeper `device`, presenting the certificate `fingerprint` names —
    /// which is what a Keeper writes of itself into its Annex's config.
    pub fn of(device: &str, fingerprint: &str) -> KeptBy {
        KeptBy {
            device: device.to_owned(),
            fingerprint: fingerprint.to_owned(),
            at: None,
        }
    }

    /// The same, reached by its Annex at `at` — see [`KeptBy::at`].
    pub fn reached_at(self, at: Option<&str>) -> KeptBy {
        KeptBy {
            at: at.map(str::to_owned),
            ..self
        }
    }

    /// The Keeper's Device Id.
    pub fn device(&self) -> &str {
        &self.device
    }

    /// And the fingerprint of the certificate it presents.
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// And where its Annex dials it directly, where it said.
    pub fn at(&self) -> Option<&str> {
        self.at.as_deref()
    }
}

/// A `kept_by` as somebody left it: both halves, or nobody at all.
///
/// Each half is read as nullable and blank-is-nothing, the way a git author's
/// are, and an entry missing either comes to no Keeper rather than refusing the
/// file — under this module's own rule a half-written entry would otherwise
/// throw the author and every other setting away with it.
fn kept_written<'de, D: serde::Deserializer<'de>>(kept: D) -> Result<Option<KeptBy>, D::Error> {
    #[derive(Deserialize)]
    struct Written {
        #[serde(default)]
        device: Option<String>,
        #[serde(default)]
        fingerprint: Option<String>,
        #[serde(default)]
        at: Option<String>,
    }

    let Some(written) = Option::<Written>::deserialize(kept)? else {
        return Ok(None);
    };

    Ok(written
        .device
        .and_then(blank_is_nothing)
        .zip(written.fingerprint.and_then(blank_is_nothing))
        .map(|(device, fingerprint)| KeptBy {
            device,
            fingerprint,
            at: written.at.and_then(blank_is_nothing),
        }))
}

/// A [`GitAuthor`] with both halves filled in, which is the only shape git will
/// take one in.
///
/// Git wants an identity rather than half of one, and what it would say about
/// the half that was missing is a sentence about git where the answer is about
/// the settings page that has the field. So everything Verkstead commits on its
/// own account asks for this first and refuses by name where the answer is
/// `None`, rather than filling the missing half in: a created repository's
/// README — see [`crate::repos`] — and the clearing of a task list a branch
/// inherited from its base — see [`crate::tasks::clear`].
///
/// Here beside [`GitAuthor`] rather than in either of them, because it is the
/// same name under the same rule and one rule wants one place to live. Asked
/// of an [`Author`] as [`Author::configured`].
#[derive(Clone)]
pub(crate) struct Signature {
    name: String,
    email: String,
}

impl Signature {
    /// The configured author, or `None` where either half of it is missing.
    pub(crate) fn configured(author: &GitAuthor) -> Option<Signature> {
        let (Some(name), Some(email)) = (author.name(), author.email()) else {
            return None;
        };

        Some(Signature {
            name: name.to_owned(),
            email: email.to_owned(),
        })
    }

    /// What the commit's `-c user.name=` is given.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// And what its `-c user.email=` is.
    pub(crate) fn email(&self) -> &str {
        &self.email
    }
}

/// One class of comment nobody wants addressed: a regex over who wrote it, a
/// regex over what it says, or both.
///
/// Both halves are optional and each is a constraint only where it is given, so
/// a rule with an author and no body ignores everything that account writes and
/// one with a body and no author ignores that phrase from anybody. A rule that
/// gives neither would ignore every comment there is, which is why it is the
/// one thing here that is refused rather than read leniently — see
/// [`IgnoreRule::trouble`], and the [`Config::ignored_comments`] field for what
/// the reading half does with one that reached the file anyway.
///
/// The patterns are the regex crate's own syntax and are matched anywhere in
/// their text rather than against the whole of it: `billing` is what a human
/// means by *a comment about billing*, and an implicit anchor either side would
/// make the ordinary rule the surprising one. Case-sensitive, with `(?i)`
/// available at the front of a pattern for the human who wants otherwise.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct IgnoreRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    author: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    body: Option<String>,
}

impl IgnoreRule {
    /// The rule a settings page has just been told, each blank half no
    /// constraint at all — see [`blank_is_nothing`].
    pub fn of(author: Option<String>, body: Option<String>) -> IgnoreRule {
        IgnoreRule {
            author: author.and_then(blank_is_nothing),
            body: body.and_then(blank_is_nothing),
        }
    }

    /// The pattern the author's login is matched against, where one was given.
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// And the one the comment's body is matched against.
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// What would stop this rule being written down, or `None` where there is
    /// nothing wrong with it.
    ///
    /// The one refusal in either settings file, and it is here because the two
    /// ways a rule goes wrong are both ways it does something other than what
    /// was meant: a rule constraining nothing silences every comment, and a
    /// pattern that will not compile silences none while looking as though it
    /// does. Both are worth turning a save down over, where a bind naming a
    /// directory that is not there is not — that one is a row the human has yet
    /// to make, and this one is a row that cannot come right on its own.
    pub fn trouble(&self) -> Option<RuleTrouble> {
        if self.author.is_none() && self.body.is_none() {
            return Some(RuleTrouble::Empty);
        }

        if let Some(author) = self.author.as_deref()
            && let Err(error) = Regex::new(author)
        {
            return Some(RuleTrouble::Author(why(&error)));
        }

        if let Some(body) = self.body.as_deref()
            && let Err(error) = Regex::new(body)
        {
            return Some(RuleTrouble::Body(why(&error)));
        }

        None
    }

    /// Whether a comment by `author` reading `body` is one this rule ignores.
    ///
    /// Every field the rule gives has to match, and a field it does not give is
    /// no constraint — so a rule with both halves is narrower than either of
    /// them alone. A rule giving neither matches nothing here rather than
    /// everything: it is refused at the save and dropped at the read, and the
    /// one way to hold one is in memory somebody built by hand.
    ///
    /// A pattern that will not compile matches nothing, with a line in the log.
    /// That is this module's rule about the file it reads — a hand-edit nobody
    /// can parse leaves the setting unmade rather than refusing the read — and
    /// it fails in the safe direction: the comment goes on being somebody's to
    /// address, which is what would have happened with no rule at all.
    pub fn matches(&self, author: &str, body: &str) -> bool {
        match (self.author.as_deref(), self.body.as_deref()) {
            (None, None) => false,
            (rule_author, rule_body) => {
                rule_author.is_none_or(|pattern| found(pattern, author))
                    && rule_body.is_none_or(|pattern| found(pattern, body))
            }
        }
    }
}

/// What is wrong with a rule somebody tried to save.
///
/// Which of the two fields, for the pattern that would not compile: the page
/// draws the error at the box it is about, and a refusal that named the row and
/// not the field would leave the human reading both patterns to find out which.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleTrouble {
    /// It gives neither an author nor a body, so there is nothing it does not
    /// match.
    Empty,

    /// The author pattern is not a regex, in the engine's own words.
    Author(String),

    /// And the body pattern.
    Body(String),
}

/// Whether `pattern` is found anywhere in `text`, and `false` where it is not a
/// pattern at all.
///
/// Compiled here rather than held, because the rules are read fresh off the
/// file every time they are wanted — a rule added on a phone takes effect on
/// the next poll, and a compiled set held from startup would be one that did
/// not.
fn found(pattern: &str, text: &str) -> bool {
    match Regex::new(pattern) {
        Ok(regex) => regex.is_match(text),
        Err(error) => {
            tracing::warn!(
                pattern,
                error = %error,
                "an ignore rule's pattern is not a regex, so it ignores nothing"
            );

            false
        }
    }
}

/// A regex the engine would not take, in the words it refused it in, on one
/// line: the message is a small diagram of the pattern across three or four of
/// them, and what draws it is a box beside a text field on a phone.
fn why(error: &regex::Error) -> String {
    error
        .to_string()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A list of rules as somebody left them, with the rows they emptied out taken
/// away.
///
/// Written for the reason [`rows_written`] is: a row with nothing after its `-`
/// is YAML's null, and a `Vec<IgnoreRule>` reading one would refuse the whole
/// file — which under this module's own rule would throw the author and the
/// build cache away over a half-deleted line.
fn rules_written<'de, D: serde::Deserializer<'de>>(rules: D) -> Result<Vec<IgnoreRule>, D::Error> {
    Ok(Vec::<Option<IgnoreRule>>::deserialize(rules)?
        .into_iter()
        .flatten()
        .collect())
}

/// A written list of rules with the blanks taken out of each and the ones that
/// came to nothing dropped.
///
/// The drop is the one place the reading half refuses anything, and it refuses
/// in the direction that leaves work to be done: a rule giving neither field
/// matches every comment there is, so a hand-edit that left one behind would
/// silence a whole pull request rather than merely failing to silence a bot.
fn rules_kept(rules: Vec<IgnoreRule>) -> Vec<IgnoreRule> {
    rules
        .into_iter()
        .map(|rule| IgnoreRule::of(rule.author, rule.body))
        .filter(|rule| rule.author.is_some() || rule.body.is_some())
        .collect()
}

/// One MCP server declared for this installation: a name, and the URL it is
/// reached at.
///
/// **The name is the identity.** It is what a Conversation's chip refers to and
/// what the agent sees in front of its tool names, so it is lowercase letters,
/// digits and hyphens and unique among the declarations — and it is never
/// changed, because everything that refers to a server refers to it by that
/// name. Changing one is deleting the declaration and making another.
///
/// **HTTP and nothing else.** There is no command, no arguments and no choice
/// of transport here: a stdio server is a child process an agent starts inside
/// its own sandbox, which is a hole in the sandbox rather than a setting, and
/// it was turned down in the grilling this was settled in — see ADR-0021.
///
/// Both halves optional for the reason [`IgnoreRule`]'s are: the human
/// hand-edits this file, and a half-written entry is not worth taking the whole
/// of the settings away over. One with either half missing is no declaration at
/// all, and is dropped as the file is read — see [`servers_kept`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpServer {
    /// The uuid of the record it is, which is what its header values are kept
    /// under — or `None` for one read off `config.yaml`, which only a file
    /// from before the records holds. Never written into the file.
    #[serde(skip)]
    id: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    url: Option<String>,

    /// And the headers it is spoken to with, by name and in the order they are
    /// sent — `Authorization`, an API key's own header, whatever the service's
    /// documentation gives. Empty is a server that wants none, which is the
    /// ordinary declaration.
    ///
    /// **The names only.** Every value is a secret and is in `secrets.yaml`
    /// under this declaration's uuid — see [`Secrets::mcp_header`]. What is here is
    /// what may be read back to the page and what says which headers there are
    /// at all; a name declared with nothing kept for it is a header nothing is
    /// sent in.
    ///
    /// Read as leniently as the rows above are, and a blank one is no header:
    /// a row somebody emptied by hand says what an emptied bind says. A name
    /// written twice is one header, because a request has one value per header
    /// and the file has one value per name — see [`McpServer::of`].
    #[serde(
        default,
        deserialize_with = "rows_written",
        skip_serializing_if = "Vec::is_empty"
    )]
    headers: Vec<String>,
}

impl McpServer {
    /// The declaration a settings page has just been told, each blank half
    /// nothing at all — see [`blank_is_nothing`].
    ///
    /// The header names with the blanks taken out and the repeats dropped,
    /// first written first: what is kept for a header is kept under its name,
    /// so two rows of one name are one header whatever the page drew.
    pub fn of(name: Option<String>, url: Option<String>, headers: Vec<String>) -> McpServer {
        let mut kept: Vec<String> = Vec::new();

        for header in entries_written(headers) {
            if !kept.contains(&header) {
                kept.push(header);
            }
        }

        McpServer {
            id: None,
            name: name.and_then(blank_is_nothing),
            url: url.and_then(blank_is_nothing),
            headers: kept,
        }
    }

    /// The same declaration as the record under `id` — see
    /// [`crate::replicating::mcp_servers`].
    pub fn recorded_as(self, id: String) -> McpServer {
        McpServer {
            id: Some(id),
            ..self
        }
    }

    /// The uuid of its record, or `None` for one read off `config.yaml`.
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// What its header values are kept under in `secrets.yaml`: its record's
    /// uuid, or its name where it is read off a `config.yaml` from before the
    /// records, whose values are still under the name — see the `mcp_headers`
    /// field of [`Secrets`].
    pub fn key(&self) -> Option<&str> {
        self.id().or(self.name())
    }

    /// What a Conversation refers to this server by, and what the agent sees in
    /// front of its tool names.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// And where it is spoken to, which is an HTTP URL.
    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    /// And the names of the headers it is spoken to with, in the order they are
    /// sent. Empty is a server that wants none.
    pub fn headers(&self) -> &[String] {
        &self.headers
    }
}

/// What is to become of one header's value on a save: the token's three
/// actions, one per header.
///
/// An action rather than a value for the reason [`crate::settings`]'s token is
/// one, and it is the same reason: the value is write-only, so a page cannot
/// send back what it was never shown, and a blank box read as *clear this*
/// would take a key away every time somebody corrected a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderValue {
    /// Leave whatever is kept for this header alone, which is what a value box
    /// left blank means.
    Keep,

    /// Send this in it from now on, in place of whatever is kept.
    Set(String),

    /// And take away what is kept, leaving the header declared with nothing to
    /// send in it.
    Clear,
}

/// What the live declarations say behind one name — see
/// [`Config::declaration_of`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declaration<'a> {
    /// The one declaration of that name, which is what is launched.
    One(&'a McpServer),

    /// Nothing live declares it: the chip says the server is gone.
    Gone,

    /// Two or more live declarations share it, which only replication brings
    /// about: neither is launched, and the chip says they clash.
    Clash,
}

/// One attached server as a launch needs it: a name, a URL, and every header it
/// is spoken to with, value and all.
///
/// The two files put together, which is the one place they are — see
/// [`Config::attached_among`], which is the only thing that makes one. A
/// declaration says which headers there are and in what order, and the secrets
/// say what goes in each; what comes out is what is written into a Built Root.
///
/// **The values are here in the clear**, and that is the limit of the secrecy:
/// they are kept from the page and the wire rather than from the agent, which
/// reads its own configuration — see ADR-0021.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedServer {
    name: String,
    url: String,
    headers: Vec<(String, String)>,
}

impl AttachedServer {
    /// One as a caller outside the settings would have it: what a test declares
    /// and attaches in one breath, and what a harness that composes its own
    /// configuration out of these is written against.
    ///
    /// The ordinary way to one is [`Config::attached_among`], which is the two
    /// files put together and the only thing a launch uses.
    pub fn of(name: &str, url: &str, headers: &[(&str, &str)]) -> AttachedServer {
        AttachedServer {
            name: name.to_owned(),
            url: url.to_owned(),
            headers: headers
                .iter()
                .map(|(header, value)| ((*header).to_owned(), (*value).to_owned()))
                .collect(),
        }
    }

    /// What the agent sees in front of this server's tool names.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// And where it is spoken to.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// And what is sent with every request to it, in the order the declaration
    /// names them. Empty is a server that wants none, and a header declared
    /// with nothing kept for it is not among them.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }
}

/// What would stop each of `servers` being written down, by where it stands in
/// the list — and empty where there is nothing wrong with any of them.
///
/// Over the whole list rather than one declaration at a time, because one of
/// the two things that can be wrong with a name is that another declaration has
/// it: a server is referred to by name, so two of a name would be a chip
/// pointing at either.
///
/// Every entry at fault rather than the first, for the reason [`IgnoreRule`]'s
/// refusals name every row: the page draws the error at the row, and a human
/// who mistyped two names should be told about both rather than finding the
/// second after fixing the first.
///
/// The first of two names that are the same is not at fault. What is refused is
/// the one that takes a name already spoken for, which is the row the human
/// just typed — and refusing both would leave them correcting a declaration
/// that was there before they arrived.
pub fn trouble_among(servers: &[McpServer]) -> Vec<(usize, ServerTrouble)> {
    servers
        .iter()
        .enumerate()
        .filter_map(|(at, server)| Some((at, trouble(server, &servers[..at])?)))
        .collect()
}

/// What is wrong with one declaration, given the ones written down before it —
/// every live declaration this device holds that the save leaves standing,
/// where a save declares a new one.
pub fn trouble(server: &McpServer, above: &[McpServer]) -> Option<ServerTrouble> {
    let Some(name) = server.name() else {
        return Some(ServerTrouble::Name(
            "A server is referred to by name, so it needs one.".to_owned(),
        ));
    };

    if !named_plainly(name) {
        return Some(ServerTrouble::Name(
            "A name is lowercase letters, digits and hyphens. It's what the agent sees in \
             front of the server's tool names."
                .to_owned(),
        ));
    }

    if above.iter().any(|earlier| earlier.name() == Some(name)) {
        return Some(ServerTrouble::Name(format!(
            "A server is already declared as {name}, and the name is what tells two of them apart."
        )));
    }

    if server.url().is_none() {
        return Some(ServerTrouble::Url(
            "A server is reached over HTTP, so it needs a URL.".to_owned(),
        ));
    }

    None
}

/// Whether a name is the lowercase letters, digits and hyphens a server's is —
/// and something rather than nothing, an empty name having been read as no name
/// at all long before this.
///
/// ASCII throughout rather than Unicode's own idea of a lowercase letter: what
/// the name is for is a tool name an agent reads and a human types on a phone,
/// and two names that differ by a character nobody can see would be two servers
/// nobody can tell apart.
fn named_plainly(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
}

/// What is wrong with a server somebody tried to declare.
///
/// Which of the two fields, always: the page draws the error at the box it is
/// about, and every way a declaration goes wrong is a way one of its two halves
/// does. Which is what tells this from [`RuleTrouble`], where a rule giving
/// neither field is wrong as a whole and has no box to be drawn at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerTrouble {
    /// The name is missing, is not lowercase letters, digits and hyphens, or is
    /// one another declaration already has — in words to put on the row.
    Name(String),

    /// And the URL is missing.
    Url(String),
}

/// A list of declarations as somebody left them, with the rows they emptied out
/// taken away.
///
/// Written for the reason [`rows_written`] is: a row with nothing after its
/// `-` is YAML's null, and a `Vec<McpServer>` reading one would refuse the whole
/// file — which under this module's own rule would throw the author and the
/// build cache away over a half-deleted line.
fn authors_written<'de, D: serde::Deserializer<'de>>(authors: D) -> Result<Vec<Author>, D::Error> {
    Ok(Vec::<Option<Author>>::deserialize(authors)?
        .into_iter()
        .flatten()
        .collect())
}

/// A written list of Authors with the blanks taken out of each and the ones
/// with no uuid dropped: an entry nothing could refer to is not an Author a
/// Repo could record, so it fails the safe way, as a declaration with no name
/// does. The uuid is trimmed and otherwise kept exactly as it was written — it
/// is what the tokens in the other file are keyed by.
fn authors_kept(authors: Vec<Author>) -> Vec<Author> {
    authors
        .into_iter()
        .filter_map(|author| {
            let id = blank_is_nothing(author.id)?;

            Some(Author::of(
                id,
                author.display_name,
                author.name,
                author.email,
            ))
        })
        .collect()
}

/// A fresh version-4 uuid, out of sixteen bytes from the operating system's
/// own generator: what a new Author is keyed by, and a session's name — see
/// [`crate::sessions`].
pub(crate) fn minted_uuid() -> std::io::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(std::io::Error::other)?;

    // Version 4 in the high nibble of the seventh byte and the variant in the
    // top bits of the ninth, which is the difference between sixteen random
    // bytes and a UUID something else will accept as one.
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    let mut uuid = String::with_capacity(36);

    for (at, byte) in bytes.iter().enumerate() {
        if matches!(at, 4 | 6 | 8 | 10) {
            uuid.push('-');
        }

        uuid.push_str(&format!("{byte:02x}"));
    }

    Ok(uuid)
}

fn servers_written<'de, D: serde::Deserializer<'de>>(
    servers: D,
) -> Result<Vec<McpServer>, D::Error> {
    Ok(Vec::<Option<McpServer>>::deserialize(servers)?
        .into_iter()
        .flatten()
        .collect())
}

/// A written list of declarations with the blanks taken out of each and the
/// ones that came to nothing dropped.
///
/// A declaration wants both halves to be one at all: a name is what everything
/// refers to it by, and a URL is where it is. So an entry missing either is
/// dropped as the file is read, the way a rule constraining nothing is — and it
/// fails in the safe direction, a server nobody can reach simply not being
/// there to attach.
///
/// A name this would not have been given by the settings page — one with a
/// capital in it, or one a second entry repeats — is kept exactly as it was
/// hand-edited. The refusing is the save's, and a read that dropped it would be
/// a declaration the human could neither use nor see to correct.
fn servers_kept(servers: Vec<McpServer>) -> Vec<McpServer> {
    servers
        .into_iter()
        .map(|server| McpServer::of(server.name, server.url, server.headers))
        .filter(|server| server.name.is_some() && server.url.is_some())
        .collect()
}

/// The header values in `secrets.yaml` with the blanks taken out of them: a
/// value somebody emptied by hand is a header nothing is sent in, and a server
/// left holding none is dropped.
///
/// Which is exactly what [`Secrets::with_mcp_headers`] writes, said again for
/// the file it reads: what a hand-edit leaves behind and what a save leaves
/// behind have to mean the same thing, or a header would be sent empty on a
/// machine somebody had opened the file on.
///
/// The names are not touched. A header the declaration does not name is never
/// looked up, so one left here by an edit to `config.yaml` is spent rather than
/// wrong — and dropping it would be throwing away a value the human could not
/// type again.
/// `author_tokens` as a file holds it, in either shape: a map of Forge uuid to
/// token under each Author, or — written before there was more than one Forge
/// — the one token alone, which was the built-in GitHub's.
fn per_forge<'de, D: serde::Deserializer<'de>>(
    written: D,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Held {
        One(String),
        PerForge(BTreeMap<String, String>),
    }

    let written: BTreeMap<String, Held> = Deserialize::deserialize(written)?;

    Ok(written
        .into_iter()
        .map(|(author, held)| {
            let tokens = match held {
                Held::One(token) => {
                    BTreeMap::from([(crate::plugins::built_in::GITHUB.to_owned(), token)])
                }
                Held::PerForge(tokens) => tokens,
            };

            (author, tokens)
        })
        .collect())
}

fn headers_kept(
    headers: BTreeMap<String, BTreeMap<String, String>>,
) -> BTreeMap<String, BTreeMap<String, String>> {
    headers
        .into_iter()
        .map(|(server, sent)| {
            let sent: BTreeMap<String, String> = sent
                .into_iter()
                .filter_map(|(header, value)| Some((header, blank_is_nothing(value)?)))
                .collect();

            (server, sent)
        })
        .filter(|(server, sent)| !server.trim().is_empty() && !sent.is_empty())
        .collect()
}

/// A list of rows as somebody left them, with the ones they emptied out taken
/// away.
///
/// A row with nothing after its `-` is YAML's null rather than YAML's empty
/// string, and a `Vec<String>` reading one refuses the whole file — which under
/// this module's own rule would throw the author and the build cache away over a
/// half-deleted line. So the rows are read as nullable and the nulls dropped,
/// which is what an emptied row was always going to mean.
fn rows_written<'de, D: serde::Deserializer<'de>>(rows: D) -> Result<Vec<String>, D::Error> {
    Ok(Vec::<Option<String>>::deserialize(rows)?
        .into_iter()
        .flatten()
        .collect())
}

/// A written list with its blank entries taken out and the rest trimmed: a row
/// the human emptied rather than deleted says as little as a field they cleared
/// does, and an entry with a stray space around it is the path they meant.
fn entries_written(entries: Vec<String>) -> Vec<String> {
    entries.into_iter().filter_map(blank_is_nothing).collect()
}

/// A configured value that is only whitespace is no value: a field left empty by
/// hand reads as the human having cleared it, and a variable set to nothing at
/// all is a session that fails obscurely rather than one that says plainly what
/// it has not got — `GH_TOKEN=` is a login `gh` chokes on, and an empty
/// `user.name` is a commit by nobody that git makes without a word.
pub(crate) fn blank_is_nothing(value: String) -> Option<String> {
    let trimmed = value.trim();

    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// And a configured *text* that is only whitespace is no text — with everything
/// else kept exactly as it was typed.
///
/// The one value in either file read this way. [`blank_is_nothing`] trims,
/// because what it reads are names, addresses and paths, and a stray space
/// around one of those is a typo. What this reads is the human's own prose for
/// an agent, where the leading spaces of an indented list and the blank line
/// that ends a paragraph are the writing rather than slips in it — and a
/// harness is handed this verbatim, so a save that tidied it would be one
/// nobody asked for.
pub(crate) fn prose_written(text: String) -> Option<String> {
    (!text.trim().is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        AtOnce, AttachedServer, Author, Cleanup, CleanupStep, Config, ConflictResolution,
        GitAuthor, HeaderValue, IgnoreRule, KeptBy, McpServer, Recorded, RuleTrouble, Secrets,
        ServerTrouble, Settings, Signature, Unauthored, trouble_among, yaml,
    };

    /// The Author the tests here write and read back, keyed `work` — any
    /// string is a uuid to the files, and this one reads.
    fn author(name: Option<String>, email: Option<String>) -> Option<Author> {
        Some(Author::of("work".to_owned(), None, name, email))
    }

    #[test]
    fn the_token_is_what_the_file_says() {
        let secrets = Secrets::read("author_tokens:\n  work: ghp_thetoken\n").unwrap();

        assert_eq!(secrets.author_token("work"), Some("ghp_thetoken"));
    }

    #[test]
    fn the_session_accounts_password_is_read_beside_the_token() {
        let secrets = Secrets::read(
            "author_tokens:\n  work: ghp_thetoken\nsession_account_password: Vk1-hunter2\n",
        )
        .unwrap();

        assert_eq!(secrets.author_token("work"), Some("ghp_thetoken"));
        assert_eq!(secrets.session_account_password(), Some("Vk1-hunter2"));
    }

    #[test]
    fn a_blank_password_is_no_password() {
        assert_eq!(
            Secrets::read("session_account_password: ''\n")
                .unwrap()
                .session_account_password(),
            None
        );
    }

    #[test]
    fn a_stored_password_survives_the_token_being_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        // The elevated verb's write, and then the settings page's — in that
        // order, because that is the order a machine does them in.
        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_session_account_password(Some("Vk1-hunter2".to_owned())),
            )
            .unwrap();
        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();

        // And now somebody tidies up the token they had finished with, which is
        // what used to empty this file.
        settings
            .save_secrets(&settings.secrets().with_author_token("work", None))
            .unwrap();

        assert_eq!(settings.secrets().author_token("work"), None);
        assert_eq!(
            settings.secrets().session_account_password(),
            Some("Vk1-hunter2"),
            "clearing a token should not have taken the session account's password with it",
        );
    }

    /// An installation from before held one token per Author: it reads as
    /// the built-in GitHub's, for every Author, and the next write is in the
    /// shape keyed by the Forge too — a second Forge's token set beside it.
    #[test]
    fn a_token_per_author_from_before_reads_as_githubs_and_is_written_per_forge() {
        const GITHUB: &str = crate::plugins::built_in::GITHUB;
        const GITEA: &str = "7a3d1f20-5b4e-4c8a-9e61-2d0f4b7c9a35";

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());
        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  work: ghp_theworkone\n  home: ghp_thehomeone\n",
        )
        .unwrap();

        let secrets = settings.secrets();
        assert_eq!(
            secrets.author_token_on("work", GITHUB),
            Some("ghp_theworkone")
        );
        assert_eq!(
            secrets.author_token_on("home", GITHUB),
            Some("ghp_thehomeone")
        );
        assert_eq!(secrets.author_token_on("work", GITEA), None);

        settings
            .setting_author_token_on("work", GITEA, Some("gta_theworkone".to_owned()))
            .unwrap();

        assert_eq!(
            std::fs::read_to_string(settings.secrets_path()).unwrap(),
            format!(
                "author_tokens:\n  home:\n    {GITHUB}: ghp_thehomeone\n  work:\n    \
                 {GITEA}: gta_theworkone\n    {GITHUB}: ghp_theworkone\n"
            ),
        );

        let secrets = settings.secrets();
        assert_eq!(secrets.author_token("work"), Some("ghp_theworkone"));
        assert_eq!(
            secrets.author_token_on("work", GITEA),
            Some("gta_theworkone")
        );

        // And an Author's every token goes with it, and nobody else's.
        settings.clearing_author_tokens("work").unwrap();
        assert!(settings.secrets().author_tokens_of("work").is_empty());
        assert_eq!(
            settings.secrets().author_token("home"),
            Some("ghp_thehomeone")
        );
    }

    /// The header values are read under the server's name and then the
    /// header's, which is the shape that lets a declaration be deleted by
    /// leaving its name out of the next save.
    #[test]
    fn the_header_values_are_read_under_the_server_that_declared_them() {
        let secrets = Secrets::read(concat!(
            "author_tokens:\n  work: ghp_thetoken\n",
            "mcp_headers:\n",
            "  docs:\n",
            "    Authorization: Bearer sk-averysecretkey\n",
            "    X-Tenant: verkstead\n",
        ))
        .unwrap();

        assert_eq!(
            secrets.mcp_header("docs", "Authorization"),
            Some("Bearer sk-averysecretkey")
        );
        assert_eq!(secrets.mcp_header("docs", "X-Tenant"), Some("verkstead"));
        assert_eq!(secrets.mcp_header("docs", "X-Nothing"), None);
        assert_eq!(secrets.mcp_header("tickets", "Authorization"), None);
        assert_eq!(secrets.author_token("work"), Some("ghp_thetoken"));
    }

    /// And a value somebody emptied by hand is a header nothing is sent in,
    /// which is what a save writes when one is cleared.
    #[test]
    fn a_blank_header_value_is_no_header() {
        let secrets = Secrets::read(concat!(
            "mcp_headers:\n",
            "  docs:\n",
            "    Authorization: ''\n",
            "  tickets:\n",
            "    X-Tenant: verkstead\n",
        ))
        .unwrap();

        assert_eq!(secrets.mcp_header("docs", "Authorization"), None);
        assert_eq!(secrets.mcp_header("tickets", "X-Tenant"), Some("verkstead"));
    }

    /// Each header is kept, set or cleared on its own, and a server left out of
    /// the save loses what was kept for it — which is how deleting a
    /// declaration takes its secrets with it.
    #[test]
    fn a_header_is_kept_set_or_cleared_and_a_server_left_out_loses_its_own() {
        let kept = Secrets::read(concat!(
            "mcp_headers:\n",
            "  docs:\n",
            "    Authorization: Bearer sk-thefirstkey\n",
            "    X-Tenant: verkstead\n",
            "  tickets:\n",
            "    Authorization: Bearer sk-thetickets\n",
        ))
        .unwrap();

        let written = kept.with_mcp_headers(&[(
            "docs".to_owned(),
            vec![
                (
                    "Authorization".to_owned(),
                    HeaderValue::Set("Bearer sk-thesecondkey".to_owned()),
                ),
                ("X-Tenant".to_owned(), HeaderValue::Keep),
                ("X-Spent".to_owned(), HeaderValue::Clear),
            ],
        )]);

        assert_eq!(
            written.mcp_header("docs", "Authorization"),
            Some("Bearer sk-thesecondkey")
        );
        assert_eq!(written.mcp_header("docs", "X-Tenant"), Some("verkstead"));
        assert_eq!(written.mcp_header("docs", "X-Spent"), None);
        assert_eq!(
            written.mcp_header("tickets", "Authorization"),
            None,
            "a server the save did not send is one nobody declares any more"
        );
    }

    /// And the token beside them is neither read nor written by that: the file
    /// is written whole, and the two hands that write it may not take each
    /// other's work away.
    #[test]
    fn writing_the_headers_leaves_the_token_and_the_password_where_they_are() {
        let kept = Secrets::read(concat!(
            "author_tokens:\n  work: ghp_thetoken\n",
            "session_account_password: Vk1-hunter2\n",
        ))
        .unwrap();

        let written = kept.with_mcp_headers(&[(
            "docs".to_owned(),
            vec![(
                "Authorization".to_owned(),
                HeaderValue::Set("Bearer sk-averysecretkey".to_owned()),
            )],
        )]);

        assert_eq!(written.author_token("work"), Some("ghp_thetoken"));
        assert_eq!(written.session_account_password(), Some("Vk1-hunter2"));

        // And the other way about.
        let cleared = written.with_author_token("work", None);

        assert_eq!(
            cleared.mcp_header("docs", "Authorization"),
            Some("Bearer sk-averysecretkey")
        );
    }

    /// A file holding nothing but headers that have all been cleared says what
    /// an unwritten one says, which is what [`Settings::save_secrets`] empties
    /// it over.
    #[test]
    fn headers_cleared_to_nothing_leave_nothing_configured() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(&settings.secrets().with_mcp_headers(&[(
                "docs".to_owned(),
                vec![(
                    "Authorization".to_owned(),
                    HeaderValue::Set("Bearer sk-averysecretkey".to_owned()),
                )],
            )]))
            .unwrap();

        assert_eq!(
            settings.secrets().mcp_header("docs", "Authorization"),
            Some("Bearer sk-averysecretkey")
        );

        settings
            .save_secrets(&settings.secrets().with_mcp_headers(&[(
                "docs".to_owned(),
                vec![("Authorization".to_owned(), HeaderValue::Clear)],
            )]))
            .unwrap();

        assert!(
            std::fs::read_to_string(settings.secrets_path())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_key_this_version_never_heard_of_is_not_the_end_of_the_file() {
        let secrets =
            Secrets::read("author_tokens:\n  work: ghp_thetoken\nsomething_later: yes\n").unwrap();

        assert_eq!(secrets.author_token("work"), Some("ghp_thetoken"));
    }

    #[test]
    fn an_empty_file_configures_nothing_and_is_not_a_failure() {
        assert_eq!(Secrets::read("").unwrap().author_token("work"), None);
        assert_eq!(
            Secrets::read("\n# nothing yet\n")
                .unwrap()
                .author_token("work"),
            None
        );
    }

    #[test]
    fn a_blank_token_is_no_token() {
        assert_eq!(
            Secrets::read("author_tokens:\n  work: ''\n")
                .unwrap()
                .author_token("work"),
            None
        );
        assert_eq!(
            Secrets::read("github_token:\n")
                .unwrap()
                .author_token("work"),
            None
        );
    }

    #[test]
    fn nothing_that_will_parse_is_a_failure_to_report() {
        assert!(Secrets::read("author_tokens:\n  work: [oh\n").is_err());
    }

    #[test]
    fn a_missing_file_is_no_token_and_no_complaint() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(
            Settings::in_data_dir(dir.path())
                .secrets()
                .author_token("work"),
            None
        );
    }

    #[test]
    fn a_file_that_is_there_is_read_every_time_it_is_asked_for() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  work: the-first\n",
        )
        .unwrap();
        assert_eq!(settings.secrets().author_token("work"), Some("the-first"));

        // A rotation, which is what the settings page will do to this file.
        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  work: the-second\n",
        )
        .unwrap();
        assert_eq!(settings.secrets().author_token("work"), Some("the-second"));
    }

    #[test]
    fn a_file_nothing_can_parse_leaves_a_session_startable() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.secrets_path(), "author_tokens:\n  work: [oh\n").unwrap();

        assert_eq!(settings.secrets().author_token("work"), None);
    }

    #[test]
    fn the_authors_are_what_the_config_file_says() {
        let config = Config::read(concat!(
            "authors:\n",
            "  - id: work\n",
            "    display_name: Work\n",
            "    name: Tobias Cohen\n",
            "    email: tobi@tobico.net\n",
            "  - id: home\n",
            "    name: Tobi\n",
            "    email: tobi@example.com\n",
        ))
        .unwrap();

        let ids: Vec<_> = config.authors().iter().map(Author::id).collect();
        assert_eq!(ids, ["work", "home"], "every Author, in the order written");

        let work = config.author("work").unwrap();
        assert_eq!(work.display_name(), Some("Work"));
        assert_eq!(work.name(), Some("Tobias Cohen"));
        assert_eq!(work.email(), Some("tobi@tobico.net"));

        let home = config.author("home").unwrap();
        assert_eq!(home.display_name(), None, "nobody named this one");
        assert_eq!(home.email(), Some("tobi@example.com"));

        assert!(config.author("elsewhere").is_none());
    }

    /// A Repo is its recorded Author's, and one recording none is the sole
    /// Author's only where there is a sole Author.
    #[test]
    fn a_repo_is_its_recorded_author_or_the_only_one() {
        let two = Config::read(concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Tobias Cohen\n",
            "  - id: home\n",
            "    name: Tobi\n",
        ))
        .unwrap();

        assert_eq!(two.author_of(Some("home")).map(Author::id), Some("home"));
        assert_eq!(two.author_of(Some("work")).map(Author::id), Some("work"));
        assert!(
            two.author_of(None).is_none(),
            "with two there is nobody to assume"
        );
        assert!(
            two.author_of(Some("gone")).is_none(),
            "an Author taken out of the list is nobody, not the first"
        );

        let one = Config::read("authors:\n  - id: work\n    name: Tobias Cohen\n").unwrap();
        assert_eq!(one.author_of(None).map(Author::id), Some("work"));

        assert!(Config::default().author_of(None).is_none());
    }

    /// A Repo with no Author says why when the reason is its own record: a
    /// uuid nobody holds, or none among several. With an Author found, or none
    /// configured at all, there is nothing of the Repo's to name.
    #[test]
    fn a_repo_without_an_author_says_whether_it_is_gone_or_unpicked() {
        let two = Config::read(concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Tobias Cohen\n",
            "  - id: home\n",
            "    name: Tobi\n",
        ))
        .unwrap();

        assert_eq!(two.author_missing(Some("gone")), Some(Unauthored::Gone));
        assert_eq!(two.author_missing(None), Some(Unauthored::Unpicked));
        assert_eq!(two.author_missing(Some("home")), None);

        let one = Config::read("authors:\n  - id: work\n").unwrap();
        assert_eq!(one.author_missing(Some("gone")), Some(Unauthored::Gone));
        assert_eq!(one.author_missing(None), None, "the only one is its");

        assert_eq!(Config::default().author_missing(None), None);
        assert_eq!(
            Config::default().author_missing(Some("gone")),
            None,
            "with nobody configured there is nobody to pick instead"
        );
    }

    /// An Author last written on another device that holds its token resolves
    /// like any other, by its uuid, as its name and email — and where the
    /// token's copy has not arrived here it is named as awaited, saying from
    /// which device, rather than worked as.
    #[test]
    fn an_author_whose_token_is_elsewhere_is_awaited_until_the_copy_arrives() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        let author =
            |id: &str, name: &str| Author::of(id.to_owned(), None, Some(name.to_owned()), None);

        settings.holding_authors(vec![
            Recorded::of(author("work", "Tobias Cohen"), false),
            Recorded::of(author("tokened", "Ada"), true),
            Recorded::of(author("tokenless", "Grace"), false),
        ]);

        let config = settings.config();

        assert_eq!(
            config.authors().iter().map(Author::id).collect::<Vec<_>>(),
            ["work", "tokened", "tokenless"],
        );
        assert_eq!(
            config.author_of(Some("tokenless")).and_then(Author::name),
            Some("Grace"),
        );
        assert_eq!(config.author_of(None), None, "three to pick from");
        assert_eq!(config.author_missing(None), Some(Unauthored::Unpicked));
        assert_eq!(config.author_missing(Some("tokenless")), None);
        assert_eq!(
            config.author_missing(Some("tokened")),
            Some(Unauthored::TokenAwaited),
        );
        assert_eq!(config.author_missing(Some("gone")), Some(Unauthored::Gone));

        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  tokened: ghp_thecopy\n",
        )
        .unwrap();

        let config = settings.config();
        let secrets = settings.secrets();

        assert_eq!(
            config.author_missing(Some("tokened")),
            None,
            "the copy arrived"
        );
        assert_eq!(
            config.token_of(config.author_of(Some("tokened")).unwrap(), &secrets),
            Some("ghp_thecopy"),
        );

        settings.holding_authors(vec![Recorded::of(author("work", "Tobias Cohen"), false)]);

        assert_eq!(
            settings.config().author_missing(Some("tokened")),
            Some(Unauthored::Gone),
            "an Author removed",
        );
    }

    /// Once the Authors are held off the database, they are the whole of the
    /// list: an `authors:` key in the file is ignored, and a save never
    /// writes the held ones back into it.
    #[test]
    fn held_authors_are_the_list_and_never_written_into_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "authors:\n  - id: by-hand\n    name: By Hand\nshare_on_done: true\n",
        )
        .unwrap();

        settings.holding_authors(vec![Recorded::of(
            Author::of("work".into(), None, Some("Tobias Cohen".into()), None),
            false,
        )]);

        let config = settings.config();
        let ids: Vec<_> = config.authors().iter().map(Author::id).collect();
        assert_eq!(ids, ["work"], "the hand-edited key is ignored");
        assert!(config.share_on_done(), "the rest of the file stands");

        settings.save_config(&config).unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("authors"), "{written}");
        assert!(written.contains("share_on_done: true"), "{written}");
    }

    /// Taking the key out of the file leaves every other key, and a file
    /// nothing can parse is left as it was.
    #[test]
    fn dropping_the_authors_leaves_the_rest_of_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "authors:\n  - id: work\n    name: Tobias Cohen\nshare_on_done: true\n",
        )
        .unwrap();

        settings.dropping_the_authors().unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();
        assert!(!written.contains("authors"), "{written}");
        assert!(Config::read(&written).unwrap().share_on_done());

        std::fs::write(settings.config_path(), "authors: [oh\n").unwrap();
        settings.dropping_the_authors().unwrap();
        assert_eq!(
            std::fs::read_to_string(settings.config_path()).unwrap(),
            "authors: [oh\n"
        );
    }

    /// An Author's token set and taken away, every other secret where it was.
    #[test]
    fn an_authors_token_is_set_and_taken_away_alone() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  work: ghp_work\n",
        )
        .unwrap();

        settings
            .setting_author_token("home", Some("ghp_home".into()))
            .unwrap();
        assert_eq!(settings.secrets().author_token("home"), Some("ghp_home"));

        settings.setting_author_token("home", None).unwrap();
        assert_eq!(settings.secrets().author_token("home"), None);
        assert_eq!(settings.secrets().author_token("work"), Some("ghp_work"));

        std::fs::write(settings.secrets_path(), "author_tokens: [oh\n").unwrap();
        assert!(settings.setting_author_token("work", None).is_err());
    }

    #[test]
    fn half_an_author_is_the_half_that_was_filled_in() {
        let config =
            Config::read("authors:\n  - id: work\n    name: Tobias Cohen\n    email: ''\n")
                .unwrap();

        let author = config.author("work").unwrap();
        assert_eq!(author.name(), Some("Tobias Cohen"));
        assert_eq!(
            author.email(),
            None,
            "an empty address is one the human cleared, and git says so for itself"
        );
        assert!(
            author.configured().is_none(),
            "and nothing can commit as half of one"
        );
    }

    /// An Author is keyed by its uuid, so an entry without one is one no Repo
    /// could ever record — dropped as it is read, the rest of the list kept.
    #[test]
    fn an_author_with_no_uuid_is_no_author() {
        let config = Config::read(concat!(
            "authors:\n",
            "  - name: Nobody\n",
            "  - id: '  '\n",
            "    name: Nobody either\n",
            "  - id: work\n",
            "    name: Tobias Cohen\n",
        ))
        .unwrap();

        let ids: Vec<_> = config.authors().iter().map(Author::id).collect();
        assert_eq!(ids, ["work"]);
    }

    /// How many stages of one roadmap run at once is the human's number, and what
    /// they wrote is what the scheduler is handed.
    #[test]
    fn how_many_stages_a_roadmap_runs_at_once_is_what_the_config_file_says() {
        let config = Config::read("at_once:\n  roadmap_stages: 1\n").unwrap();

        assert_eq!(config.at_once().roadmap_stages(), 1);
        assert_eq!(
            config.at_once().roadmap_stages_configured(),
            Some(1),
            "and the page is told it is a number somebody chose, not the default",
        );
    }

    /// And nothing said is three, which is the number ADR-0021 settled: an absent
    /// key, an absent section, an absent file and one nothing can parse all say it.
    #[test]
    fn a_roadmap_nobody_has_said_a_number_for_runs_three_at_once() {
        for text in [
            "",
            "git_author:\n  name: Tobias Cohen\n",
            "at_once:\n",
            "at_once:\n  roadmap_stages:\n",
        ] {
            let config = Config::read(text).unwrap();

            assert_eq!(
                config.at_once().roadmap_stages(),
                crate::stages::AT_ONCE,
                "nothing said here is the default: {text:?}",
            );
            assert_eq!(
                config.at_once().roadmap_stages_configured(),
                None,
                "and the page draws it as a placeholder: {text:?}",
            );
        }

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert_eq!(
            settings.config().at_once().roadmap_stages(),
            crate::stages::AT_ONCE,
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "at_once: [oh\n").unwrap();

        assert_eq!(
            settings.config().at_once().roadmap_stages(),
            crate::stages::AT_ONCE,
            "and so is a file nothing can parse",
        );
    }

    /// And a limit that would start nothing is no limit at all — read as nobody
    /// having said, whichever way it arrives.
    ///
    /// The page refuses one rather than sending it; what this is about is the
    /// hand-edit that wrote one anyway, which is the way everything in these files
    /// is wrong: quietly, and never as an error.
    #[test]
    fn a_limit_that_would_start_nothing_is_no_limit_configured() {
        let config = Config::read("at_once:\n  roadmap_stages: 0\n").unwrap();

        assert_eq!(config.at_once().roadmap_stages(), crate::stages::AT_ONCE);
        assert_eq!(config.at_once().roadmap_stages_configured(), None);

        for typed in ["", "   ", "0", "lots", "2.5", "-1"] {
            assert_eq!(
                AtOnce::of(Some(typed.to_owned()), None, false).roadmap_stages_configured(),
                None,
                "nothing a roadmap could run in {typed:?}",
            );
        }
    }

    /// And the memory ceiling a save writes is what the next read finds, with a
    /// cleared field the device's own default asked for back — which is the
    /// settings page's whole contract with this key: it saves, and then draws
    /// what came back (ADR-0032).
    ///
    /// As written rather than as a figure, because what the page puts back is
    /// what somebody typed: the reading into bytes is
    /// [`Config::session_memory_ceiling`]'s, where the ceiling is used.
    #[test]
    fn a_saved_memory_ceiling_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        let saving = |ceiling: Option<&str>| {
            settings
                .save_config(&Config::of(
                    None,
                    Cleanup::default(),
                    AtOnce::default(),
                    ConflictResolution::Merge,
                    false,
                    vec![],
                    ceiling.map(str::to_owned),
                    vec![],
                    vec![],
                    String::new(),
                ))
                .unwrap();

            Settings::in_data_dir(dir.path()).config()
        };

        let told = saving(Some("20G"));

        assert_eq!(told.session_memory_ceiling_written(), Some("20G"));
        assert_eq!(told.session_memory_ceiling(), Some(20 * 1024 * 1024 * 1024),);

        // And cleared is the default back rather than a ceiling of nothing
        // written down: the field standing empty is how the human asks for it.
        let cleared = saving(Some(""));

        assert_eq!(cleared.session_memory_ceiling_written(), None);
        assert_eq!(cleared.session_memory_ceiling(), None);

        // And a page that drew no field at all says the same thing, which is
        // what a Mac and a Windows box send: the key reaches no session there.
        assert_eq!(saving(None).session_memory_ceiling_written(), None);

        // And a figure nothing can read is kept exactly as it was typed, with
        // nothing in force from it: the page draws it back and says so, rather
        // than redrawing somebody's typo as the default.
        let unreadable = saving(Some("lots"));

        assert_eq!(unreadable.session_memory_ceiling_written(), Some("lots"));
        assert_eq!(unreadable.session_memory_ceiling(), None);
    }

    /// And the number a save writes is the one the next read finds, which is what
    /// the settings page depends on: it saves and then draws what came back.
    #[test]
    fn a_saved_limit_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::of(Some("1".to_owned()), Some("2".to_owned()), false),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            Settings::in_data_dir(dir.path())
                .config()
                .at_once()
                .roadmap_stages(),
            1,
        );
        assert_eq!(
            Settings::in_data_dir(dir.path())
                .config()
                .at_once()
                .conversations(),
            2,
            "and the server's places beside it, out of the one section",
        );

        // And cleared is the default back rather than a number of nothing written
        // down: the field standing empty is how the human asks for it.
        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::of(Some(String::new()), Some(String::new()), false),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(
            !written.contains("roadmap_stages") && !written.contains("conversations"),
            "a limit nobody typed is not in the file: {written}",
        );
        assert_eq!(
            Settings::in_data_dir(dir.path())
                .config()
                .at_once()
                .roadmap_stages(),
            crate::stages::AT_ONCE,
        );
        assert_eq!(
            Settings::in_data_dir(dir.path())
                .config()
                .at_once()
                .conversations(),
            crate::stages::CONVERSATIONS_AT_ONCE,
        );
    }

    /// How many Conversations take a place across the whole server is the human's
    /// number too, and it sits in the one section beside the roadmap's.
    ///
    /// The two are independent: a machine told one of them is told that one, and
    /// the other is still the default it would have been.
    #[test]
    fn how_many_conversations_the_server_runs_at_once_is_what_the_config_file_says() {
        let config = Config::read("at_once:\n  conversations: 1\n").unwrap();

        assert_eq!(config.at_once().conversations(), 1);
        assert_eq!(
            config.at_once().conversations_configured(),
            Some(1),
            "and the page is told it is a number somebody chose, not the default",
        );
        assert_eq!(
            config.at_once().roadmap_stages(),
            crate::stages::AT_ONCE,
            "and the limit beside it is untouched",
        );

        let both = Config::read("at_once:\n  roadmap_stages: 2\n  conversations: 6\n").unwrap();

        assert_eq!(both.at_once().roadmap_stages(), 2);
        assert_eq!(both.at_once().conversations(), 6);
    }

    /// And nothing said is four, which is the other number ADR-0021 settled: an
    /// absent key, an absent section, an absent file and one nothing can parse all
    /// say it, and so does a number that would start nothing.
    #[test]
    fn a_server_nobody_has_said_a_number_for_runs_four_conversations_at_once() {
        for text in [
            "",
            "git_author:\n  name: Tobias Cohen\n",
            "at_once:\n",
            "at_once:\n  conversations:\n",
            "at_once:\n  conversations: 0\n",
        ] {
            let config = Config::read(text).unwrap();

            assert_eq!(
                config.at_once().conversations(),
                crate::stages::CONVERSATIONS_AT_ONCE,
                "nothing said here is the default: {text:?}",
            );
            assert_eq!(
                config.at_once().conversations_configured(),
                None,
                "and the page draws it as a placeholder: {text:?}",
            );
        }

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert_eq!(
            settings.config().at_once().conversations(),
            crate::stages::CONVERSATIONS_AT_ONCE,
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "at_once: [oh\n").unwrap();

        assert_eq!(
            settings.config().at_once().conversations(),
            crate::stages::CONVERSATIONS_AT_ONCE,
            "and so is a file nothing can parse",
        );

        for typed in ["", "   ", "0", "lots", "2.5", "-1"] {
            assert_eq!(
                AtOnce::of(None, Some(typed.to_owned()), false).conversations_configured(),
                None,
                "nothing a server could run in {typed:?}",
            );
        }
    }

    /// Whether a roadmap's stages run side by side is the switch's to say, and
    /// only `true` says so.
    #[test]
    fn whether_stages_run_side_by_side_is_what_the_config_file_says() {
        assert!(
            Config::read("at_once:\n  stages_side_by_side: true\n")
                .unwrap()
                .at_once()
                .stages_side_by_side(),
        );

        for text in [
            "",
            "git_author:\n  name: Tobias Cohen\n",
            "at_once:\n",
            "at_once:\n  stages_side_by_side:\n",
            "at_once:\n  stages_side_by_side: false\n",
            "at_once:\n  roadmap_stages: 3\n  conversations: 4\n",
        ] {
            assert!(
                !Config::read(text).unwrap().at_once().stages_side_by_side(),
                "nothing said here runs a roadmap in sequence: {text:?}",
            );
        }

        let both = Config::read(
            "at_once:\n  roadmap_stages: 2\n  conversations: 6\n  stages_side_by_side: true\n",
        )
        .unwrap();

        assert!(both.at_once().stages_side_by_side());
        assert_eq!(
            both.at_once().roadmap_stages(),
            2,
            "and the limits beside it are untouched",
        );
        assert_eq!(both.at_once().conversations(), 6);
    }

    /// And the switch is read **afresh** at every look, so a tick flipped in the
    /// file decides what the next start does with nothing restarted.
    ///
    /// The shape every key in these files has — see
    /// [`Settings::config`] — written down for this one because what it decides
    /// is how a roadmap already in flight runs its next stage.
    #[test]
    fn the_side_by_side_switch_is_read_afresh_from_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert!(
            !settings.config().at_once().stages_side_by_side(),
            "a Data Directory with no config file in it runs roadmaps in sequence",
        );

        std::fs::write(
            settings.config_path(),
            "at_once:\n  stages_side_by_side: true\n",
        )
        .unwrap();

        assert!(
            settings.config().at_once().stages_side_by_side(),
            "and the next look sees the tick, with nothing restarted",
        );

        std::fs::write(
            settings.config_path(),
            "at_once:\n  stages_side_by_side: false\n",
        )
        .unwrap();

        assert!(
            !settings.config().at_once().stages_side_by_side(),
            "and the look after that sees it flipped back",
        );

        std::fs::write(settings.config_path(), "at_once: [oh\n").unwrap();

        assert!(
            !settings.config().at_once().stages_side_by_side(),
            "and a file nothing can parse is nobody having said, which is off",
        );
    }

    /// And a saved switch keeps the limits beside it, which is what says a
    /// roadmap set to one and a roadmap in sequence are two different things to
    /// be: the number stays in the file, with its meaning for when the tick goes
    /// back on.
    #[test]
    fn saving_the_switch_keeps_the_stored_limits() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::of(Some("2".to_owned()), Some("6".to_owned()), false),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(written.contains("stages_side_by_side: false"), "{written}");
        assert!(written.contains("roadmap_stages: 2"), "{written}");

        let read = settings.config();

        assert!(!read.at_once().stages_side_by_side());
        assert_eq!(
            read.at_once().roadmap_stages_configured(),
            Some(2),
            "the limit is still the number somebody chose",
        );
        assert_eq!(read.at_once().conversations_configured(), Some(6));
    }

    /// How a conflict is resolved is the human's word for it, and what they
    /// wrote is what comes back.
    #[test]
    fn how_a_conflict_is_resolved_is_what_the_config_file_says() {
        assert_eq!(
            Config::read("conflict_resolution: rebase\n")
                .unwrap()
                .conflict_resolution(),
            ConflictResolution::Rebase,
        );
        assert_eq!(
            Config::read("conflict_resolution: merge\n")
                .unwrap()
                .conflict_resolution(),
            ConflictResolution::Merge,
        );
    }

    /// And the whole point of the shape: nothing configured is a merge.
    ///
    /// An absent key, an absent file and one nothing can parse all say the same
    /// thing, because the alternative is a human who never found this section
    /// having their branch rewritten and force-pushed under whoever was reading
    /// it.
    #[test]
    fn a_conflict_nobody_has_said_anything_about_is_merged() {
        for text in [
            "",
            "git_author:\n  name: Tobias Cohen\n",
            "conflict_resolution:\n",
        ] {
            assert_eq!(
                Config::read(text).unwrap().conflict_resolution(),
                ConflictResolution::Merge,
                "nothing said here is a merge: {text:?}",
            );
        }

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge,
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "conflict_resolution: [oh\n").unwrap();

        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge,
            "and so is a file nothing can parse",
        );
    }

    /// The word a save writes is one the next read understands, which is what
    /// the settings page depends on: it saves and then draws what came back.
    #[test]
    fn how_a_conflict_is_resolved_goes_through_the_file_and_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Rebase,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Rebase,
        );

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            settings.config().conflict_resolution(),
            ConflictResolution::Merge
        );
    }

    /// Whether Done shares the record to the pull request is the human's word
    /// for it too, and what they wrote is what comes back.
    #[test]
    fn sharing_on_done_is_what_the_config_file_says() {
        assert!(
            Config::read("share_on_done: true\n")
                .unwrap()
                .share_on_done()
        );
        assert!(
            !Config::read("share_on_done: false\n")
                .unwrap()
                .share_on_done()
        );
    }

    /// And the whole point of *its* shape, which is the other way about from
    /// the two above: nothing configured is off.
    ///
    /// An absent key, an absent file and one nothing can parse all say the same
    /// thing, because the alternative is a human who never found this switch
    /// having gists published under their account and comments left on pull
    /// requests other people are reading.
    #[test]
    fn sharing_nobody_has_said_anything_about_is_off() {
        for text in [
            "",
            "git_author:\n  name: Tobias Cohen\n",
            "share_on_done:\n",
        ] {
            assert!(
                !Config::read(text).unwrap().share_on_done(),
                "nothing said here is off: {text:?}",
            );
        }

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert!(
            !settings.config().share_on_done(),
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "share_on_done: [oh\n").unwrap();

        assert!(
            !settings.config().share_on_done(),
            "and so is a file nothing can parse",
        );
    }

    /// The switch a save writes is the one the next read finds, which is what a
    /// setting surviving a restart amounts to: the file is read afresh every
    /// time, so a second reader of the same directory is what a restart is.
    #[test]
    fn sharing_on_done_goes_through_the_file_and_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                true,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert!(Settings::in_data_dir(dir.path()).config().share_on_done());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert!(
            !Settings::in_data_dir(dir.path()).config().share_on_done(),
            "a switch that could only be turned on would be one nobody could undo",
        );
    }

    /// The Cleanup is four values in two rows, and this is that they are read.
    #[test]
    fn the_cleanup_is_what_the_config_file_says() {
        let config = Config::read(
            "cleanup:\n  trim:\n    enabled: false\n    days: 5\n  delete:\n    enabled: true\n    days: 90\n",
        )
        .unwrap();
        let cleanup = config.cleanup();

        assert!(!cleanup.trims());
        assert_eq!(cleanup.trim_after(), 5);
        assert!(cleanup.deletes());
        assert_eq!(cleanup.delete_after(), 90);
    }

    /// And the shape of the section, which is the one here whose two halves
    /// fall back the two different ways: nothing configured trims at three days
    /// and deletes never.
    ///
    /// An absent key, an absent file and one nothing can parse all say it. The
    /// trim is on for the reason the build cache is — a human should not be
    /// keeping gigabytes of session output for never having found this page —
    /// and the delete is off for the reason sharing on Done is: it is the one
    /// thing here that forgets.
    #[test]
    fn a_cleanup_nobody_has_said_anything_about_trims_and_never_deletes() {
        for text in ["", "git_author:\n  name: Tobias Cohen\n", "cleanup:\n"] {
            let config = Config::read(text).unwrap();
            let cleanup = config.cleanup();

            assert!(cleanup.trims(), "nothing said here trims: {text:?}");
            assert_eq!(cleanup.trim_after(), crate::cleanup::TRIMMED_AFTER);
            assert!(!cleanup.deletes(), "and deletes nothing: {text:?}");
            assert_eq!(cleanup.delete_after(), crate::cleanup::DELETED_AFTER);
        }

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert!(
            settings.config().cleanup().trims(),
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "cleanup: [oh\n").unwrap();

        assert!(
            !settings.config().cleanup().deletes(),
            "and so is a file nothing can parse",
        );
    }

    /// A duration nobody has typed is the default *and says so*, which is what
    /// the page draws as a placeholder rather than as a value somebody chose.
    #[test]
    fn a_cleanup_duration_says_whether_anybody_chose_it() {
        let unset = Config::read("cleanup:\n  trim:\n    enabled: true\n").unwrap();

        assert_eq!(unset.cleanup().trim_after(), crate::cleanup::TRIMMED_AFTER);
        assert_eq!(unset.cleanup().trim_after_configured(), None);
        assert_eq!(unset.cleanup().delete_after_configured(), None);

        let typed =
            Config::read("cleanup:\n  trim:\n    days: 3\n  delete:\n    days: 30\n").unwrap();

        assert_eq!(
            typed.cleanup().trim_after_configured(),
            Some(3),
            "the same number a human typed is a number they typed",
        );
        assert_eq!(typed.cleanup().delete_after_configured(), Some(30));
    }

    /// And a duration that is not a whole number of days is nothing configured
    /// rather than anything to report — the page sends what was typed, and this
    /// module refuses nothing it is told.
    #[test]
    fn a_cleanup_duration_that_is_not_days_is_no_duration() {
        for days in ["", "   ", "a fortnight", "3.5", "-1"] {
            let step = CleanupStep::of(true, Some(days.to_owned()));
            let cleanup = Cleanup::of(step, CleanupStep::default());

            assert_eq!(
                cleanup.trim_after_configured(),
                None,
                "nothing readable in {days:?}",
            );
            assert_eq!(cleanup.trim_after(), crate::cleanup::TRIMMED_AFTER);
        }
    }

    /// The two rows a save writes are the ones the next read finds, a delete
    /// sooner than the trim included: the clocks run from the archiving
    /// independently, so there is nothing here to refuse.
    #[test]
    fn a_saved_cleanup_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::of(
                    CleanupStep::of(false, Some("14".to_owned())),
                    CleanupStep::of(true, Some("2".to_owned())),
                ),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let config = Settings::in_data_dir(dir.path()).config();
        let cleanup = config.cleanup();

        assert!(!cleanup.trims());
        assert_eq!(cleanup.trim_after(), 14);
        assert!(cleanup.deletes());
        assert_eq!(
            cleanup.delete_after(),
            2,
            "a delete sooner than the trim is saved as it was typed",
        );
    }

    /// And a duration cleared is the default back, rather than a number of
    /// nothing written down: the field standing empty is how the human asks for
    /// it — see [`CleanupStep::of`].
    #[test]
    fn clearing_a_cleanup_duration_puts_the_default_back() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::of(
                    CleanupStep::of(true, Some(String::new())),
                    CleanupStep::of(false, Some("  ".to_owned())),
                ),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(
            !written.contains("days"),
            "a duration nobody typed is not in the file: {written}"
        );

        let config = Settings::in_data_dir(dir.path()).config();

        assert_eq!(config.cleanup().trim_after(), crate::cleanup::TRIMMED_AFTER);
        assert_eq!(config.cleanup().trim_after_configured(), None);
    }

    /// Where the share viewer is hosted used to be said here, and a file
    /// written before it stopped being a setting still carries the key. It is
    /// read past like any other key this build has never heard of — the rest of
    /// the file is what the human configured, and refusing it would be a
    /// Verkstead that would not start for a line it no longer cares about.
    #[test]
    fn a_config_file_still_carrying_a_share_viewer_url_is_read_past_it() {
        let config = Config::read(
            "share_viewer_url: https://ada.github.io/shares/\nauthors:\n  - id: work\n    name: Tobias Cohen\n",
        )
        .unwrap();

        assert_eq!(config.author("work").unwrap().name(), Some("Tobias Cohen"));
    }

    #[test]
    fn a_config_file_that_says_nothing_configures_nobody() {
        for text in ["", "\n# nothing yet\n", "authors:\n", "authors: []\n"] {
            let config = Config::read(text).unwrap();

            assert!(config.authors().is_empty(), "for {text:?}");
        }
    }

    #[test]
    fn a_config_file_nothing_can_parse_leaves_a_session_startable() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert!(Config::read("authors: [oh\n").is_err());

        std::fs::write(settings.config_path(), "authors: [oh\n").unwrap();

        assert!(settings.config().authors().is_empty());
    }

    #[test]
    fn the_two_files_are_read_apart_from_one_another() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.secrets_path(),
            "author_tokens:\n  work: ghp_thetoken\n",
        )
        .unwrap();

        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
        assert!(
            settings.config().authors().is_empty(),
            "a token kept is not an author configured"
        );

        std::fs::write(
            settings.config_path(),
            "authors:\n  - id: work\n    name: Tobias Cohen\n",
        )
        .unwrap();

        assert_eq!(
            settings.config().author("work").unwrap().name(),
            Some("Tobias Cohen")
        );
        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
    }

    #[test]
    fn a_saved_token_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();

        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
    }

    /// On the platforms where a file has a mode to be written at — see
    /// [`super::no_more_readable_than`], which is where what Windows has
    /// instead is written down.
    #[cfg(unix)]
    #[test]
    fn the_secrets_file_is_readable_by_nobody_else_on_the_machine() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();

        let mode = std::fs::metadata(settings.secrets_path())
            .unwrap()
            .permissions()
            .mode();

        assert_eq!(mode & 0o777, 0o600, "the mode of the file holding a token");
    }

    /// The same platforms, for the same reason — see the test above.
    #[cfg(unix)]
    #[test]
    fn a_file_somebody_left_world_readable_is_brought_to_0600_by_a_save() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        // A `secrets.yaml` written by hand, at whatever mode the human's umask
        // gave it — which is the ordinary way one exists before there is a
        // settings page to write it.
        std::fs::write(settings.secrets_path(), "author_tokens:\n  work: by-hand\n").unwrap();
        std::fs::set_permissions(
            settings.secrets_path(),
            std::fs::Permissions::from_mode(0o644),
        )
        .unwrap();

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();

        let mode = std::fs::metadata(settings.secrets_path())
            .unwrap()
            .permissions()
            .mode();

        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn clearing_the_token_leaves_a_file_that_configures_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();
        settings
            .save_secrets(&settings.secrets().with_author_token("work", None))
            .unwrap();

        assert_eq!(settings.secrets().author_token("work"), None);
        assert_eq!(
            std::fs::read_to_string(settings.secrets_path()).unwrap(),
            "",
            "a cleared token leaves the file, saying what a missing one says"
        );
    }

    #[test]
    fn a_token_that_was_only_whitespace_is_no_token_saved() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("   \n".to_owned())),
            )
            .unwrap();

        assert_eq!(settings.secrets().author_token("work"), None);
    }

    #[test]
    fn a_pasted_token_keeps_none_of_the_whitespace_that_came_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some(" ghp_thetoken\n".to_owned())),
            )
            .unwrap();

        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
    }

    #[test]
    fn a_saved_author_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                author(
                    Some("Tobias Cohen".to_owned()),
                    Some("tobi@tobico.net".to_owned()),
                ),
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let config = settings.config();

        assert_eq!(config.author("work").unwrap().name(), Some("Tobias Cohen"));
        assert_eq!(
            config.author("work").unwrap().email(),
            Some("tobi@tobico.net")
        );
    }

    /// And the key goes when the file is next written: a save serializes the
    /// config as this build knows it, so the line the human never asked for
    /// stops being carried about forever.
    #[test]
    fn saving_drops_a_share_viewer_url_the_file_was_still_carrying() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "share_viewer_url: https://ada.github.io/shares/\n",
        )
        .unwrap();

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(
            !written.contains("share_viewer_url"),
            "the key should be gone, not {written:?}"
        );
    }

    /// The reason the files are serialized rather than formatted by hand: a name
    /// with YAML's own punctuation in it has to come back as itself.
    #[test]
    fn an_author_whose_name_reads_as_markup_survives_the_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                author(
                    Some("Cohen, Tobias: #1".to_owned()),
                    Some("tobi@tobico.net".to_owned()),
                ),
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            settings.config().author("work").unwrap().name(),
            Some("Cohen, Tobias: #1"),
        );
    }

    #[test]
    fn half_a_saved_author_is_the_half_that_was_filled_in() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                author(Some("Tobias Cohen".to_owned()), Some(String::new())),
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let config = settings.config();

        assert_eq!(config.author("work").unwrap().name(), Some("Tobias Cohen"));
        assert_eq!(config.author("work").unwrap().email(), None);
    }

    /// And the shape git will take is both halves or nobody — the reading
    /// everything Verkstead commits on its own account asks for.
    #[test]
    fn an_author_is_both_halves_or_nobody() {
        let name = Some("Ada Lovelace".to_owned());
        let email = Some("ada@example.com".to_owned());

        let both = Author::of("work".to_owned(), None, name.clone(), email.clone())
            .configured()
            .expect("both halves are there");

        assert_eq!(both.name(), "Ada Lovelace");
        assert_eq!(both.email(), "ada@example.com");

        assert!(Signature::configured(&GitAuthor::of(name, None)).is_none());
        assert!(Signature::configured(&GitAuthor::of(None, email)).is_none());
        assert!(Signature::configured(&GitAuthor::default()).is_none());
    }

    #[test]
    fn there_is_no_written_time_until_something_has_been_written() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert!(settings.secrets_written_at().is_none());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();

        assert!(settings.secrets_written_at().is_some());
    }

    /// The two files are written apart, as they are read apart: saving an author
    /// must not take a token away.
    #[test]
    fn saving_one_file_leaves_the_other_alone() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();
        settings
            .save_config(&Config::of(
                author(Some("Tobias Cohen".to_owned()), None),
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
        assert_eq!(
            settings.config().author("work").unwrap().name(),
            Some("Tobias Cohen")
        );
    }

    /// Nothing is left beside the file a save was about: the temporary it went
    /// through is renamed onto the settings file rather than left in the Data
    /// Directory.
    #[test]
    fn a_save_leaves_nothing_behind_it() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_thetoken".to_owned())),
            )
            .unwrap();
        settings
            .save_config(&Config::of(
                author(Some("Tobias Cohen".to_owned()), None),
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        let mut left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();

        assert_eq!(left, vec!["config.yaml", "secrets.yaml"]);
    }

    #[test]
    fn the_binds_are_what_the_config_file_says_in_the_order_it_says_them() {
        let config = Config::read(
            "sandbox_binds:\n  - /var/cache/verkstead-node\n  \
             - verkstead=/var/cache/verkstead-cargo\n",
        )
        .unwrap();

        assert_eq!(
            config.sandbox_binds(),
            [
                "/var/cache/verkstead-node",
                "verkstead=/var/cache/verkstead-cargo"
            ],
        );
    }

    #[test]
    fn a_file_with_no_binds_in_it_configures_none() {
        assert!(
            Config::read("git_author:\n  name: Ada\n")
                .unwrap()
                .sandbox_binds()
                .is_empty()
        );
        assert!(Config::read("").unwrap().sandbox_binds().is_empty());
    }

    /// A row emptied rather than deleted is a row the human took out, and one
    /// with a stray space around it is the path they meant.
    #[test]
    fn a_blank_bind_is_no_bind_and_a_padded_one_is_the_path_inside_it() {
        let config = Config::read("sandbox_binds:\n  - ''\n  - '  /var/cache  '\n  -\n").unwrap();

        assert_eq!(config.sandbox_binds(), ["/var/cache"]);
    }

    #[test]
    fn a_saved_bind_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec!["/var/cache/verkstead-node".to_owned()],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert_eq!(
            settings.config().sandbox_binds(),
            ["/var/cache/verkstead-node"]
        );

        // And a save that was told none takes the ones that were there away,
        // which is how the last one is deleted.
        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![],
                String::new(),
            ))
            .unwrap();

        assert!(settings.config().sandbox_binds().is_empty());
    }

    /// `session_path` is read the way every other list here is: in the order it
    /// was written, blanks dropped and the rest trimmed.
    #[test]
    fn the_session_path_is_what_the_config_file_says_in_the_order_it_says_it() {
        let config = Config::read(
            "session_path:\n  - /home/you/.local/bin\n  - ''\n  \
             - '  /home/you/.grok/bin  '\n  -\n",
        )
        .unwrap();

        assert_eq!(
            config.session_path(),
            ["/home/you/.local/bin", "/home/you/.grok/bin"],
        );
    }

    /// And a key nothing can make a list of says what an absent one says, which
    /// is what every other key in this file says of a value it cannot read.
    #[test]
    fn a_file_with_no_session_path_in_it_or_a_malformed_one_configures_none() {
        assert!(
            Config::read("git_author:\n  name: Ada\n")
                .unwrap()
                .session_path()
                .is_empty()
        );
        assert!(Config::read("").unwrap().session_path().is_empty());

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());
        std::fs::write(settings.config_path(), "session_path: 5\n").unwrap();

        assert!(
            settings.config().session_path().is_empty(),
            "a file Verkstead cannot read is nothing configured, logged — and \
             not a `PATH` half-composed out of what parsed",
        );
    }

    /// A directory an install landed in goes on the end of the list, and a
    /// second install into the same one does not write it twice.
    #[test]
    fn an_install_appends_the_directory_it_landed_in_and_never_twice() {
        let config = Config::default()
            .with_session_path(Path::new("/home/you/.local/bin"))
            .with_session_path(Path::new("/home/you/.grok/bin"))
            .with_session_path(Path::new("/home/you/.local/bin"));

        assert_eq!(
            config.session_path(),
            ["/home/you/.local/bin", "/home/you/.grok/bin"],
            "a `PATH` entry written twice is one searched twice, and the second \
             install is the same directory as the first",
        );
    }

    /// And a save from the settings page keeps it: that page has no field for
    /// the key, so a config built out of what it sent would take away the
    /// directory a harness Verkstead installed is really in.
    #[test]
    fn a_save_from_the_settings_page_keeps_the_session_path_it_was_not_told_about() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::default().with_session_path(Path::new("/home/you/.local/bin")))
            .unwrap();

        let page = Config::of(
            author(Some("Ada".to_owned()), Some("ada@example.com".to_owned())),
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            String::new(),
        );

        settings
            .save_config(&page.keeping_what_the_page_never_drew(&settings.config()))
            .unwrap();

        assert_eq!(
            settings.config().session_path(),
            ["/home/you/.local/bin"],
            "the page said nothing about it, so the save said nothing about it \
             either",
        );
        assert_eq!(
            settings.config().author("work").unwrap().name(),
            Some("Ada"),
            "and what the page did send is what the file holds",
        );
    }

    /// `kept_by` is read as both halves or not at all: a half-written entry
    /// is a Verkstead nobody keeps, rather than a file nothing reads.
    #[test]
    fn kept_by_is_both_halves_or_nobody() {
        let config = Config::read(KEPT).unwrap();
        let kept = config.kept_by().expect("both halves are written");

        assert_eq!(kept.device(), "86f1933fecb070cbee865fbb84819d14");
        assert_eq!(kept.fingerprint(), "3F:0A");
        assert_eq!(kept.at(), None, "where the Annex dials it is not a half");

        let reached = Config::read(&format!("{KEPT}  at: 172.24.80.1:8423\n")).unwrap();
        assert_eq!(
            reached.kept_by().and_then(KeptBy::at),
            Some("172.24.80.1:8423"),
        );
        assert_eq!(
            Config::read(&yaml(&reached).unwrap()).unwrap().kept_by(),
            reached.kept_by(),
            "and it is written back as it was read",
        );

        assert!(
            Config::read("kept_by:\n  device: 86f1933fecb070cbee865fbb84819d14\n")
                .unwrap()
                .kept_by()
                .is_none(),
            "an id with no fingerprint is a Keeper nothing could tell from an impostor",
        );
        assert!(
            Config::read("kept_by:\n  device: ' '\n  fingerprint: \"3F:0A\"\n")
                .unwrap()
                .kept_by()
                .is_none(),
            "and a blank half is no half",
        );
        assert!(Config::read("kept_by:\n").unwrap().kept_by().is_none());
        assert!(Config::read("").unwrap().kept_by().is_none());
    }

    /// And a save from the settings page keeps it, the page having no field for
    /// it: what the Keeper wrote is still what the file says.
    #[test]
    fn a_save_from_the_settings_page_keeps_the_keeper_it_was_not_told_about() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.config_path(), KEPT).unwrap();

        let page = Config::of(
            author(Some("Ada".to_owned()), Some("ada@example.com".to_owned())),
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            String::new(),
        );

        settings
            .save_config(&page.keeping_what_the_page_never_drew(&settings.config()))
            .unwrap();

        let config = settings.config();

        assert_eq!(
            config.kept_by(),
            Config::read(KEPT).unwrap().kept_by(),
            "the page said nothing about the Keeper, so the save said nothing about it \
             either",
        );
        assert_eq!(config.authors()[0].git_author().name(), Some("Ada"));
    }

    /// A `kept_by` as the Keeper writes one.
    const KEPT: &str =
        "kept_by:\n  device: 86f1933fecb070cbee865fbb84819d14\n  fingerprint: \"3F:0A\"\n";

    /// A `config.yaml` the released version wrote reads as it always did:
    /// `rust_build_cache` is Rust's entry, switch and size both.
    ///
    /// Which is the whole of what an install that has been to the settings page
    /// once already has in its file, and it goes on meaning what it meant.
    #[test]
    fn the_released_versions_key_is_read_as_rusts_own_entry() {
        let config = Config::read("rust_build_cache:\n  enabled: false\n  size: 5G\n").unwrap();
        let languages = config.languages();
        let rust = languages
            .get(crate::languages::RUST)
            .expect("the old key is Rust's entry");

        assert!(!rust.enabled());
        assert_eq!(rust.size(crate::languages::RUST), "5G");
    }

    /// And nothing written at all is every language on at its own size, which
    /// is what a machine nobody has been to the settings page of gets.
    #[test]
    fn nothing_written_is_the_built_in_as_it_stands() {
        let languages = Config::default().languages();
        let rust = languages.get(crate::languages::RUST).unwrap();

        assert!(rust.enabled());
        assert_eq!(rust.size(crate::languages::RUST), crate::build_cache::SIZE);
    }

    /// Where both the old key and the new map say something about Rust, the map
    /// is what stands: it is the one the settings page writes now, and the old
    /// key is what was there before it.
    #[test]
    fn the_languages_map_wins_over_the_key_it_replaced() {
        let config = Config::read(
            "rust_build_cache:\n  enabled: false\n  size: 5G\nlanguages:\n  rust:\n    \
             enabled: true\n    size: 90G\n",
        )
        .unwrap();

        let languages = config.languages();
        let rust = languages.get(crate::languages::RUST).unwrap();

        assert!(
            rust.enabled(),
            "the map turned back on what the key turned off"
        );
        assert_eq!(rust.size(crate::languages::RUST), "90G");
    }

    /// And a save from the settings page leaves an installer's own descriptor
    /// exactly as the file had it.
    ///
    /// The page draws no language: every entry — the label, the manifests, the
    /// variables — is the file's, and one request writes the whole of
    /// `config.yaml`, so a save built out of what the page sent would take a
    /// language off the machine.
    #[test]
    fn a_save_from_the_settings_page_keeps_the_descriptor_keys_it_never_drew() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "languages:\n  gleam:\n    label: Gleam\n    detect:\n      - gleam.toml\n    \
             env:\n      GLEAM_CACHE: \"{cache}/gleam\"\n",
        )
        .unwrap();

        let page = Config::of(
            author(Some("Ada".to_owned()), Some("ada@example.com".to_owned())),
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            String::new(),
        );

        settings
            .save_config(&page.keeping_what_the_page_never_drew(&settings.config()))
            .unwrap();

        let languages = settings.config().languages();
        let gleam = languages
            .get("gleam")
            .expect("the language the page never drew is still there");

        assert_eq!(gleam.label(), Some("Gleam"));
        assert!(
            gleam.detected(&{
                let repo = dir.path().join("repo");
                std::fs::create_dir_all(&repo).unwrap();
                std::fs::write(repo.join("gleam.toml"), "name = \"x\"\n").unwrap();
                repo
            }),
            "its manifests as the file had them",
        );
        assert!(
            std::fs::read_to_string(settings.config_path())
                .unwrap()
                .contains("GLEAM_CACHE"),
            "and its variables, written back into the file",
        );
    }

    /// And an entry nothing could read goes back into the file the way it was
    /// written, which is the same rule one step further on.
    ///
    /// A save writes the whole of `config.yaml`, and an entry that will not
    /// load is still text the installer typed and is about to fix. So it is
    /// kept the way the descriptor keys the page never drew are — including
    /// the very key that stopped it loading, because taking that out would be
    /// Verkstead editing somebody's file to make its own complaint go away.
    #[test]
    fn a_save_leaves_an_entry_nothing_could_read_as_it_was_written() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "languages:\n  rust:\n    env:\n      RUSTUP_HOME: \"{cache}/toolchains\"\n  \
             gleam:\n    label: Gleam\n",
        )
        .unwrap();

        let page = Config::of(
            None,
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            String::new(),
        );

        settings
            .save_config(&page.keeping_what_the_page_never_drew(&settings.config()))
            .unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(
            written.contains("RUSTUP_HOME"),
            "the entry the page could not be drawn from is still the installer's \
             own to fix: {written}",
        );

        let languages = crate::languages::configured(&settings.config());

        assert!(
            languages
                .get(crate::languages::RUST)
                .unwrap()
                .unread()
                .is_some(),
            "so it reads back exactly as it did before the save",
        );
        assert!(
            languages.get("gleam").unwrap().enabled(),
            "while the language beside it is as it was",
        );
    }

    /// The text every session is given is what the file says, and the three
    /// ways of having said nothing all say nothing.
    #[test]
    fn the_instructions_are_what_the_config_file_says() {
        assert_eq!(
            Config::read("instructions: Prefer the smallest change.\n")
                .unwrap()
                .instructions(),
            "Prefer the smallest change.",
        );

        assert_eq!(
            Config::read("git_author:\n  name: Ada\n")
                .unwrap()
                .instructions(),
            "",
            "a file with no such key is a session told nothing",
        );

        assert_eq!(
            Config::read("instructions: '   '\n")
                .unwrap()
                .instructions(),
            "",
            "and so is a text that is nothing but whitespace",
        );

        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert_eq!(
            settings.config().instructions(),
            "",
            "and so is a Data Directory with no config file in it at all",
        );

        std::fs::write(settings.config_path(), "instructions: [oh\n").unwrap();

        assert_eq!(
            settings.config().instructions(),
            "",
            "and so is a file nothing can parse",
        );
    }

    /// And a text that is nothing but whitespace is nothing at all, including in
    /// the file a save leaves behind: an empty key would read as a setting
    /// somebody made.
    #[test]
    fn instructions_cleared_are_written_away_rather_than_written_empty() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&config_saying("Prefer the smallest change."))
            .unwrap();

        assert!(
            std::fs::read_to_string(settings.config_path())
                .unwrap()
                .contains("instructions"),
            "the text somebody typed is in the file",
        );

        settings.save_config(&config_saying("")).unwrap();

        let written = std::fs::read_to_string(settings.config_path()).unwrap();

        assert!(
            !written.contains("instructions"),
            "and clearing the box takes the key out rather than leaving an \
             empty one: {written}",
        );
        assert_eq!(settings.config().instructions(), "");
    }

    /// And what goes through the file comes back as it was typed — the blank
    /// line between two paragraphs, the indent of a list, and all.
    ///
    /// This is the whole of what the setting is for: a harness is handed these
    /// words, so a save that reflowed them would be handing it something nobody
    /// wrote.
    #[test]
    fn the_instructions_go_through_the_file_verbatim() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        let text = "Prefer the smallest change that does the job.\n\nAnd:\n  - run the tests\n  - say what broke\n";

        settings.save_config(&config_saying(text)).unwrap();

        assert_eq!(settings.config().instructions(), text);
    }

    /// A config holding nothing but a text, which is what the three tests above
    /// save.
    fn config_saying(instructions: &str) -> Config {
        Config::of(
            None,
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            instructions.to_owned(),
        )
    }

    #[test]
    fn the_ignore_rules_are_what_the_config_file_says() {
        let config = Config::read(
            "ignored_comments:\n  - author: coderabbitai\n    body: billing\n  - body: '^nit:'\n",
        )
        .unwrap();

        let rules = config.ignored_comments();

        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].author(), Some("coderabbitai"));
        assert_eq!(rules[0].body(), Some("billing"));
        assert_eq!(rules[1].author(), None);
        assert_eq!(rules[1].body(), Some("^nit:"));
    }

    #[test]
    fn a_file_with_no_ignore_rules_in_it_says_none() {
        assert!(
            Config::read("git_author:\n  name: Ada\n")
                .unwrap()
                .ignored_comments()
                .is_empty()
        );
        assert!(Config::read("").unwrap().ignored_comments().is_empty());
    }

    /// The one thing the reading half drops rather than keeps, and the reason is
    /// which way it fails: a rule constraining nothing matches every comment
    /// there is, so keeping one would silence a whole pull request.
    #[test]
    fn a_rule_that_constrains_nothing_is_not_a_rule() {
        let config = Config::read(
            "ignored_comments:\n  - author: ''\n    body: ''\n  -\n  - {}\n  - author: dependabot\n",
        )
        .unwrap();

        let rules = config.ignored_comments();

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].author(), Some("dependabot"));
    }

    /// The other half of reading leniently: a pattern nothing can compile is
    /// kept as it was written, so the human can see it on the page and correct
    /// it, and it ignores nothing in the meantime.
    #[test]
    fn a_pattern_that_will_not_compile_is_kept_and_ignores_nothing() {
        let config = Config::read("ignored_comments:\n  - body: '[oh'\n").unwrap();

        let rules = config.ignored_comments();

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].body(), Some("[oh"));
        assert!(!rules[0].matches("coderabbitai", "[oh"));
    }

    #[test]
    fn a_saved_ignore_rule_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![IgnoreRule::of(
                    Some("coderabbitai".to_owned()),
                    Some("billing".to_owned()),
                )],
                vec![],
                String::new(),
            ))
            .unwrap();

        let config = settings.config();
        let rules = config.ignored_comments();

        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].author(), Some("coderabbitai"));
        assert_eq!(rules[0].body(), Some("billing"));
    }

    /// Every field the rule gives has to match, and one it does not give is no
    /// constraint at all.
    #[test]
    fn a_rule_matches_where_every_field_it_gives_does() {
        let both = IgnoreRule::of(Some("coderabbit".to_owned()), Some("billing".to_owned()));

        assert!(both.matches("coderabbitai[bot]", "your billing is not set up"));
        assert!(!both.matches("coderabbitai[bot]", "consider renaming this"));
        assert!(!both.matches("ada", "your billing is not set up"));

        let author_only = IgnoreRule::of(Some("coderabbit".to_owned()), None);

        assert!(author_only.matches("coderabbitai[bot]", "consider renaming this"));
        assert!(!author_only.matches("ada", "consider renaming this"));

        let body_only = IgnoreRule::of(None, Some("billing".to_owned()));

        assert!(body_only.matches("ada", "your billing is not set up"));
        assert!(!body_only.matches("ada", "consider renaming this"));
    }

    /// Anywhere in the text rather than the whole of it, and case-sensitive
    /// until the pattern says otherwise.
    #[test]
    fn a_pattern_is_found_anywhere_and_minds_its_case() {
        let rule = IgnoreRule::of(None, Some("billing".to_owned()));

        assert!(rule.matches("ada", "a word about billing, again"));
        assert!(!rule.matches("ada", "a word about Billing, again"));

        let either = IgnoreRule::of(None, Some("(?i)billing".to_owned()));

        assert!(either.matches("ada", "a word about Billing, again"));
    }

    /// What the settings page is refused over, which is the two ways a rule does
    /// something other than what was meant.
    #[test]
    fn a_rule_says_what_is_wrong_with_it() {
        assert_eq!(IgnoreRule::default().trouble(), Some(RuleTrouble::Empty));
        assert_eq!(
            IgnoreRule::of(Some("  ".to_owned()), Some(String::new())).trouble(),
            Some(RuleTrouble::Empty)
        );

        assert!(matches!(
            IgnoreRule::of(Some("[oh".to_owned()), None).trouble(),
            Some(RuleTrouble::Author(_))
        ));
        assert!(matches!(
            IgnoreRule::of(None, Some("[oh".to_owned())).trouble(),
            Some(RuleTrouble::Body(_))
        ));

        assert_eq!(
            IgnoreRule::of(Some("coderabbit".to_owned()), Some("billing".to_owned())).trouble(),
            None
        );
    }

    /// On one line, because what draws it is a box beside a text field on a
    /// phone and the engine's own message is a diagram across four.
    #[test]
    fn a_refused_pattern_is_reported_on_one_line() {
        let Some(RuleTrouble::Body(why)) = IgnoreRule::of(None, Some("[oh".to_owned())).trouble()
        else {
            panic!("a pattern that will not compile is a trouble to report");
        };

        assert!(!why.contains('\n'), "{why:?}");
        assert!(!why.is_empty());
    }

    #[test]
    fn the_declared_servers_are_what_the_config_file_says() {
        let config = Config::read(
            "mcp_servers:\n  - name: docs\n    url: https://mcp.example.com/docs\n  - name: tickets\n    url: https://mcp.example.com/tickets\n",
        )
        .unwrap();

        let servers = config.mcp_servers();

        assert_eq!(servers.len(), 2);
        assert_eq!(servers[0].name(), Some("docs"));
        assert_eq!(servers[0].url(), Some("https://mcp.example.com/docs"));
        assert_eq!(servers[1].name(), Some("tickets"));
        assert_eq!(servers[1].url(), Some("https://mcp.example.com/tickets"));
    }

    /// The three ways of saying nothing, which all say the same thing: no
    /// servers, and no failure to report.
    #[test]
    fn a_file_with_no_declared_servers_says_none() {
        assert!(
            Config::read("git_author:\n  name: Ada\n")
                .unwrap()
                .mcp_servers()
                .is_empty()
        );
        assert!(Config::read("").unwrap().mcp_servers().is_empty());
        assert!(
            Config::read("mcp_servers:\n")
                .unwrap()
                .mcp_servers()
                .is_empty()
        );
    }

    /// And a key nothing can parse is no servers as well, rather than a read
    /// that fails: what [`Settings::config`] does with a file it cannot read is
    /// log it and configure nothing, which is this module's rule about
    /// everything it is told.
    #[test]
    fn a_servers_key_nothing_can_parse_reads_as_no_servers() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.config_path(), "mcp_servers: what\n").unwrap();

        assert!(settings.config().mcp_servers().is_empty());
    }

    /// A row somebody half-deleted, and a declaration missing either half: all
    /// of them nothing rather than a file that will not read.
    #[test]
    fn half_a_declaration_is_no_declaration() {
        let config = Config::read(
            "mcp_servers:\n  -\n  - {}\n  - name: docs\n  - url: https://mcp.example.com/docs\n  - name: '  '\n    url: https://mcp.example.com/docs\n  - name: tickets\n    url: https://mcp.example.com/tickets\n",
        )
        .unwrap();

        let servers = config.mcp_servers();

        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name(), Some("tickets"));
    }

    /// A name the settings page would have refused is kept exactly as it was
    /// hand-edited, the way a pattern that will not compile is: the human has to
    /// be able to see it on the page to correct it.
    #[test]
    fn a_hand_edited_name_the_page_would_refuse_is_kept() {
        let config =
            Config::read("mcp_servers:\n  - name: Docs Server\n    url: https://example.com\n")
                .unwrap();

        assert_eq!(config.mcp_servers()[0].name(), Some("Docs Server"));
    }

    #[test]
    fn a_saved_declaration_is_what_the_next_read_says() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        settings
            .save_config(&Config::of(
                None,
                Cleanup::default(),
                AtOnce::default(),
                ConflictResolution::Merge,
                false,
                vec![],
                None,
                vec![],
                vec![McpServer::of(
                    Some("docs".to_owned()),
                    Some("https://mcp.example.com/docs".to_owned()),
                    vec![],
                )],
                String::new(),
            ))
            .unwrap();

        let config = settings.config();
        let servers = config.mcp_servers();

        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].name(), Some("docs"));
        assert_eq!(servers[0].url(), Some("https://mcp.example.com/docs"));
    }

    /// What the settings page is refused over: a name that is not a name, a name
    /// somebody else has, and a server with nowhere to be reached.
    #[test]
    fn a_declaration_says_what_is_wrong_with_it() {
        assert_eq!(
            trouble_among(&[declared("docs", "https://example.com")]),
            []
        );

        assert!(matches!(
            trouble_among(&[declared("Docs", "https://example.com")]).as_slice(),
            [(0, ServerTrouble::Name(_))]
        ));
        assert!(matches!(
            trouble_among(&[declared("docs server", "https://example.com")]).as_slice(),
            [(0, ServerTrouble::Name(_))]
        ));
        assert!(matches!(
            trouble_among(&[declared("docs_server", "https://example.com")]).as_slice(),
            [(0, ServerTrouble::Name(_))]
        ));
        assert!(matches!(
            trouble_among(&[McpServer::of(
                None,
                Some("https://example.com".to_owned()),
                vec![]
            )])
            .as_slice(),
            [(0, ServerTrouble::Name(_))]
        ));
        assert!(matches!(
            trouble_among(&[McpServer::of(Some("docs".to_owned()), None, vec![])]).as_slice(),
            [(0, ServerTrouble::Url(_))]
        ));

        // A hyphen and a digit are a name, which is what the rule allows and
        // what every declaration anybody actually writes looks like.
        assert_eq!(
            trouble_among(&[declared("docs-2", "https://example.com")]),
            []
        );
    }

    /// The second of two of a name is the one at fault: it is the row the human
    /// just typed, and refusing both would send them to correct a declaration
    /// that was there before they arrived.
    #[test]
    fn the_name_that_takes_one_already_declared_is_the_one_refused() {
        let trouble = trouble_among(&[
            declared("docs", "https://example.com/one"),
            declared("docs", "https://example.com/two"),
        ]);

        assert!(matches!(trouble.as_slice(), [(1, ServerTrouble::Name(_))]));
    }

    /// Every row at fault rather than the first, because the page draws the
    /// error at the row.
    #[test]
    fn every_declaration_at_fault_is_named() {
        let trouble = trouble_among(&[
            declared("Docs", "https://example.com"),
            declared("tickets", "https://example.com"),
            McpServer::of(Some("notes".to_owned()), None, vec![]),
        ]);

        assert!(matches!(
            trouble.as_slice(),
            [(0, ServerTrouble::Name(_)), (2, ServerTrouble::Url(_))]
        ));
    }

    /// One declaration, for the tests above.
    fn declared(name: &str, url: &str) -> McpServer {
        McpServer::of(Some(name.to_owned()), Some(url.to_owned()), vec![])
    }

    /// What a Conversation's chips come to at a launch: the declarations they
    /// name, in the order the human attached them rather than the order they
    /// were declared in.
    #[test]
    fn the_servers_a_conversation_attached_come_back_in_its_own_order() {
        let config = Config::read(concat!(
            "mcp_servers:\n",
            "  - name: docs\n    url: https://mcp.example.com/docs\n",
            "  - name: tickets\n    url: https://mcp.example.com/tickets\n",
            "  - name: alerts\n    url: https://mcp.example.com/alerts\n",
        ))
        .unwrap();

        assert_eq!(
            config.servers_among(&["tickets".to_owned(), "docs".to_owned()]),
            vec![
                ("tickets", "https://mcp.example.com/tickets"),
                ("docs", "https://mcp.example.com/docs"),
            ],
        );
        assert!(
            config.servers_among(&[]).is_empty(),
            "and a Conversation with nothing attached has nothing to launch with"
        );
    }

    /// And what a launch is actually handed: the declaration's headers in the
    /// order it names them, each with the value the secrets keep for it — the
    /// one place the two files are put together.
    #[test]
    fn an_attached_server_carries_the_headers_the_secrets_keep_for_it() {
        let config = Config::read(concat!(
            "mcp_servers:\n",
            "  - name: docs\n",
            "    url: https://mcp.example.com/docs\n",
            "    headers:\n",
            "      - Authorization\n",
            "      - X-Tenant\n",
            "      - X-Nothing-Kept\n",
            "  - name: tickets\n    url: https://mcp.example.com/tickets\n",
        ))
        .unwrap();

        let secrets = Secrets::read(concat!(
            "mcp_headers:\n",
            "  docs:\n",
            "    Authorization: Bearer sk-averysecretkey\n",
            "    X-Tenant: verkstead\n",
            // A value kept under a name no declaration carries is spent rather
            // than sent: what says which headers there are is `config.yaml`.
            "    X-Forgotten: from-an-older-declaration\n",
            "  tickets:\n",
            "    Authorization: Bearer sk-thetickets\n",
        ))
        .unwrap();

        let attached = config.attached_among(&["docs".to_owned(), "tickets".to_owned()], &secrets);

        assert_eq!(
            attached,
            vec![
                AttachedServer::of(
                    "docs",
                    "https://mcp.example.com/docs",
                    &[
                        ("Authorization", "Bearer sk-averysecretkey"),
                        ("X-Tenant", "verkstead"),
                    ],
                ),
                // Declared with no headers at all, so nothing kept under its
                // name is sent.
                AttachedServer::of("tickets", "https://mcp.example.com/tickets", &[]),
            ],
        );
    }

    /// A name nothing declares any more is left out, and what is beside it
    /// still launches: the chip says the server is gone, and the work does not
    /// wait on the human going and fixing it.
    #[test]
    fn a_name_nothing_declares_is_left_out() {
        let config =
            Config::read("mcp_servers:\n  - name: docs\n    url: https://mcp.example.com/docs\n")
                .unwrap();

        assert_eq!(
            config.servers_among(&["deleted".to_owned(), "docs".to_owned()]),
            vec![("docs", "https://mcp.example.com/docs")],
        );
        assert!(
            Config::read("")
                .unwrap()
                .servers_among(&["docs".to_owned()])
                .is_empty(),
            "and an installation that declares none declares none"
        );
    }

    /// What an installation from before the Author list wrote: one author, one
    /// token, and every other key either file can hold.
    const SINGLE_CONFIG: &str = concat!(
        "git_author:\n",
        "  name: Tobias Cohen\n",
        "  email: tobi@tobico.net\n",
        "rust_build_cache:\n",
        "  enabled: true\n",
        "  size: 30G\n",
        "languages:\n",
        "  dotnet:\n",
        "    enabled: false\n",
        "  conda:\n",
        "    label: conda\n",
        "    env:\n",
        "      CONDA_PKGS_DIRS: \"{stores}/conda\"\n",
        "cleanup:\n",
        "  trim:\n",
        "    enabled: true\n",
        "    days: 3\n",
        "at_once:\n",
        "  roadmap_stages: 2\n",
        "conflict_resolution: rebase\n",
        "share_on_done: true\n",
        "sandbox_binds:\n",
        "  - /var/cache/verkstead-node\n",
        "session_path:\n",
        "  - /home/you/.local/bin\n",
        "ignored_comments:\n",
        "  - author: coderabbitai\n",
        "    body: billing\n",
        "mcp_servers:\n",
        "  - name: docs\n",
        "    url: https://mcp.example.com/docs\n",
        "    headers:\n",
        "      - Authorization\n",
        "instructions: |\n",
        "  Prefer the smallest change that does the job.\n",
    );

    const SINGLE_SECRETS: &str = concat!(
        "github_token: ghp_thetoken\n",
        "session_account_password: Vk1-hunter2\n",
        "mcp_headers:\n",
        "  docs:\n",
        "    Authorization: Bearer sk-averysecretkey\n",
    );

    /// The first start makes the one author and the one token a one-Author
    /// list, the token under that Author's fresh uuid — and the old keys are
    /// gone from both files, with every other key as it was.
    #[test]
    fn the_single_author_and_token_become_a_one_author_list() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.config_path(), SINGLE_CONFIG).unwrap();
        std::fs::write(settings.secrets_path(), SINGLE_SECRETS).unwrap();

        let before = super::yaml(&Config::read(SINGLE_CONFIG).unwrap()).unwrap();

        let id = settings
            .moving_the_single_author()
            .unwrap()
            .expect("an Author was minted");

        assert_eq!(id.len(), 36, "a uuid: {id}");

        let config = settings.config();
        let ids: Vec<_> = config.authors().iter().map(Author::id).collect();
        assert_eq!(ids, [id.as_str()], "one Author, under the uuid said");

        let author = config.author(&id).unwrap();
        assert_eq!(author.name(), Some("Tobias Cohen"));
        assert_eq!(author.email(), Some("tobi@tobico.net"));
        assert_eq!(author.display_name(), None, "nobody has named it");

        let secrets = settings.secrets();
        assert_eq!(secrets.author_token(&id), Some("ghp_thetoken"));
        assert_eq!(secrets.session_account_password(), Some("Vk1-hunter2"));
        assert_eq!(
            secrets.mcp_header("docs", "Authorization"),
            Some("Bearer sk-averysecretkey")
        );

        let config_text = std::fs::read_to_string(settings.config_path()).unwrap();
        let secrets_text = std::fs::read_to_string(settings.secrets_path()).unwrap();
        assert!(!config_text.contains("git_author"), "{config_text}");
        assert!(!secrets_text.contains("github_token"), "{secrets_text}");

        // Every other key reads back exactly as it was read before the move —
        // the descriptor keys and the key the page never draws included.
        let after = super::yaml(&Config {
            authors: Vec::new(),
            ..config
        })
        .unwrap();
        assert_eq!(after, before);
        assert!(config_text.contains("session_path"), "{config_text}");
        assert!(config_text.contains("CONDA_PKGS_DIRS"), "{config_text}");
    }

    /// And once is once: the second start finds the list and moves nothing.
    #[test]
    fn a_second_start_moves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.config_path(), SINGLE_CONFIG).unwrap();
        std::fs::write(settings.secrets_path(), SINGLE_SECRETS).unwrap();

        settings.moving_the_single_author().unwrap().unwrap();

        let config = std::fs::read_to_string(settings.config_path()).unwrap();
        let secrets = std::fs::read_to_string(settings.secrets_path()).unwrap();

        assert_eq!(settings.moving_the_single_author().unwrap(), None);
        assert_eq!(
            std::fs::read_to_string(settings.config_path()).unwrap(),
            config
        );
        assert_eq!(
            std::fs::read_to_string(settings.secrets_path()).unwrap(),
            secrets
        );
    }

    /// A start that stopped between the two writes finds the list written and
    /// the token not yet moved, and moves it to the first Author.
    #[test]
    fn a_token_left_behind_by_a_start_that_stopped_goes_to_the_first_author() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.config_path(),
            "authors:\n  - id: work\n    name: Tobias Cohen\n",
        )
        .unwrap();
        std::fs::write(settings.secrets_path(), "github_token: ghp_thetoken\n").unwrap();

        assert_eq!(settings.moving_the_single_author().unwrap(), None);
        assert_eq!(
            settings.secrets().author_token("work"),
            Some("ghp_thetoken")
        );
        assert!(
            !std::fs::read_to_string(settings.secrets_path())
                .unwrap()
                .contains("github_token")
        );
    }

    /// A token with no author is still an Author's: the token alone is moved,
    /// under an Author with nothing else to it yet.
    #[test]
    fn a_token_alone_becomes_an_author_holding_it() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.secrets_path(), "github_token: ghp_thetoken\n").unwrap();

        let id = settings.moving_the_single_author().unwrap().unwrap();

        assert_eq!(settings.secrets().author_token(&id), Some("ghp_thetoken"));
        assert_eq!(settings.config().author(&id).unwrap().name(), None);
    }

    /// Nothing written is nothing to move, and nothing is written for it.
    #[test]
    fn an_installation_that_said_nothing_moves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        assert_eq!(settings.moving_the_single_author().unwrap(), None);
        assert!(!settings.config_path().exists());
        assert!(!settings.secrets_path().exists());
    }

    /// And a file nothing can parse is the human's to fix: neither file is
    /// rewritten over it.
    #[test]
    fn a_file_nothing_can_parse_is_left_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(settings.config_path(), "git_author: [oh\n").unwrap();
        std::fs::write(settings.secrets_path(), "github_token: ghp_thetoken\n").unwrap();

        assert_eq!(settings.moving_the_single_author().unwrap(), None);
        assert_eq!(
            std::fs::read_to_string(settings.config_path()).unwrap(),
            "git_author: [oh\n"
        );
        assert_eq!(
            std::fs::read_to_string(settings.secrets_path()).unwrap(),
            "github_token: ghp_thetoken\n"
        );
    }

    /// A token saved under one uuid leaves every other secret as it was:
    /// another Author's token, the session account's password, the headers.
    #[test]
    fn saving_one_authors_token_leaves_every_other_secret_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings::in_data_dir(dir.path());

        std::fs::write(
            settings.secrets_path(),
            concat!(
                "author_tokens:\n",
                "  work: ghp_theworkone\n",
                "  home: ghp_thehomeone\n",
                "session_account_password: Vk1-hunter2\n",
                "mcp_headers:\n",
                "  docs:\n",
                "    Authorization: Bearer sk-averysecretkey\n",
            ),
        )
        .unwrap();

        settings
            .save_secrets(
                &settings
                    .secrets()
                    .with_author_token("work", Some("ghp_anewone".to_owned())),
            )
            .unwrap();

        let secrets = settings.secrets();
        assert_eq!(secrets.author_token("work"), Some("ghp_anewone"));
        assert_eq!(secrets.author_token("home"), Some("ghp_thehomeone"));
        assert_eq!(secrets.session_account_password(), Some("Vk1-hunter2"));
        assert_eq!(
            secrets.mcp_header("docs", "Authorization"),
            Some("Bearer sk-averysecretkey")
        );

        settings
            .save_secrets(&settings.secrets().with_author_token("work", None))
            .unwrap();

        let secrets = settings.secrets();
        assert_eq!(secrets.author_token("work"), None);
        assert_eq!(secrets.author_token("home"), Some("ghp_thehomeone"));
    }

    /// The Git section sends the one Author it is about, so a save keeps every
    /// other Author in the file and writes the one it drew over its own entry.
    #[test]
    fn a_save_from_the_settings_page_keeps_the_authors_it_did_not_draw() {
        let kept = Config::read(concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Tobias Cohen\n",
            "  - id: home\n",
            "    name: Tobi\n",
        ))
        .unwrap();

        let page = Config::of(
            author(
                Some("T. Cohen".to_owned()),
                Some("tobi@tobico.net".to_owned()),
            ),
            Cleanup::default(),
            AtOnce::default(),
            ConflictResolution::Merge,
            false,
            vec![],
            None,
            vec![],
            vec![],
            String::new(),
        )
        .keeping_what_the_page_never_drew(&kept);

        let ids: Vec<_> = page.authors().iter().map(Author::id).collect();
        assert_eq!(ids, ["work", "home"], "in the order they were, none lost");
        assert_eq!(page.author("work").unwrap().name(), Some("T. Cohen"));
        assert_eq!(page.author("home").unwrap().name(), Some("Tobi"));
    }

    /// A Keeper's copy-in is the two at-once numbers and nothing else: the
    /// Annex's file comes back with the Keeper's numbers and every key of its
    /// own machine exactly as it was, and with no key for any of the five work
    /// settings — whatever the Keeper's own reading of them says.
    ///
    /// The Keeper here holds a record for each of the five, which is what a
    /// serve holds, so its own `config()` answers a strategy, a tick, a rule, a
    /// Cleanup and the switch. None of them is the Annex's to be told: they are
    /// the cluster's (ADR-0033), and the Annex pulls them as a linked member.
    /// A copy-in that carried them would write back the five keys the Annex's
    /// own take-up has just dropped, at every boot, for a file disagreeing with
    /// its own records for good.
    #[test]
    fn a_keepers_copy_in_is_the_at_once_numbers_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let keeper = Settings::in_data_dir(dir.path());

        std::fs::write(
            keeper.config_path(),
            "at_once:\n  roadmap_stages: 5\n  conversations: 6\nsession_memory_ceiling: 16G\n",
        )
        .unwrap();

        // The Keeper's records, held as a serve holds them.
        keeper.holding_conflict_resolution(Some(ConflictResolution::Rebase));
        keeper.holding_share_on_done(true);
        keeper
            .holding_ignored_comments(vec![IgnoreRule::of(Some("coderabbitai".to_owned()), None)]);
        keeper.holding_cleanup(Cleanup::of(
            CleanupStep::of(false, None),
            CleanupStep::of(true, Some("90".to_owned())),
        ));
        keeper.holding_stages_side_by_side(true);

        // And the Annex's own file as its start leaves it: the five keys
        // dropped by its take-up, its machine's own keys standing.
        let annex = Config::read(
            "sandbox_binds:\n- /srv/data\n\
             session_path:\n- /home/verkstead/.local/bin\n\
             session_memory_ceiling: 4G\n\
             kept_by:\n  device: a\n  fingerprint: f\n",
        )
        .unwrap();

        let copied = annex.working_as(&keeper.config());
        let written = copied.text().unwrap();

        // The numbers are the Keeper's.
        assert_eq!(copied.at_once().roadmap_stages(), 5);
        assert_eq!(copied.at_once().conversations(), 6);

        // And none of the five is in the file, the switch inside that same
        // block included.
        for key in [
            "conflict_resolution",
            "share_on_done",
            "ignored_comments",
            "cleanup",
            "stages_side_by_side",
        ] {
            assert!(!written.contains(key), "{key} was copied in: {written}");
        }

        // And the Annex's own machine stands as it was: its binds, its `PATH`,
        // its Memory Ceiling — which is this device alone's (ADR-0032) and not
        // the Keeper's 16G — and the mark saying whose Annex it is.
        assert_eq!(copied.sandbox_binds(), ["/srv/data"]);
        assert_eq!(copied.session_path(), ["/home/verkstead/.local/bin"]);
        assert_eq!(copied.session_memory_ceiling_written(), Some("4G"));
        assert_eq!(
            copied.kept_by().map(|keeper| keeper.device()),
            Some("a"),
            "{written}"
        );
    }
}

//! **Replicated records across a cluster**: every device holding every
//! Author, the one Instructions text and the work settings, each serving its
//! whole table to its members and pulling theirs (ADR-0028, ADR-0033).
//!
//! **Real Verksteads, real dials and real streams**, as `tests/suite/mirroring.rs`
//! stands them up for the Profiles: each serves `GET
//! /api/peer/v1/records/authors` over its Peer Listener behind the Member
//! Gate, and pulls each member's on the schedule — at the start, on a member's
//! Authors Nudge, when its Nudge stream is taken up and when the membership
//! moves. Every assertion reads a device's own `/api/ui/authors`, the list the
//! Git switcher draws, and every Author is written the way the Git section
//! writes one; the Instructions are read as a launch reads them, and saved as
//! the settings page saves them, and so is how a conflict is resolved — read
//! as a resolution session's dispatch reads it, and picked as the Git pane's
//! select picks it.
//!
//! **A device switched off** is its Peer Listener stopped and its streams let
//! go; **switched on** is a new server over the same Data Directory, which
//! mints a new certificate, so the devices it is linked to write it down again.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};

use axum::Router;
use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use tower::ServiceExt;
use verkstead_render::{
    AuthorEntry, AuthorRemoved, ConversationView, DevicesView, PluginFieldValue,
    PluginSettingsView, PluginSource, PluginsView, PointingRepo, Registered, RepoEntry,
    ServerAttached, Started, UnrepointedRepo, Unrepointing,
};
use verkstead_schema::Nudge;
use verkstead_server::device::reading::{RUNNING, Reading};
use verkstead_server::device::{Device, Devices};
use verkstead_server::nudge::Nudges;
use verkstead_server::onboarding::Machine;
use verkstead_server::peer::joining::Joins;
use verkstead_server::peer::{self, Members};
use verkstead_server::platform::{self, Environment, Platform};
use verkstead_server::remote::Tailscale;
use verkstead_server::settings::Settings;
use verkstead_server::{
    Routers, open_database, replicating, routers_keeping_answering_devices_telling,
};
use verkstead_store::{Linking, forget_member, record_member};

const A: &str = "aa00bb11cc22dd33ee44ff5566778899";
const B: &str = "0011223344556677889900aabbccddee";
const C: &str = "ff11223344556677889900aabbccddee";

/// What A calls itself, and what every row for it says, so that a member
/// taking up its stream finds that row as it stands.
const A_MACHINE: &str = "the-workstation";
const A_OS: &str = "macOS 15.1";

/// The one list, which is the path every assertion here reads.
const AUTHORS: &str = "/api/ui/authors";

/// And where a member's records are pulled from.
const RECORDS: &str = "/api/peer/v1/records/authors";

/// And where an Author's token is copied from.
const TOKENS: &str = "/api/peer/v1/authors/";

const WORK: &str = "6f1c2a52-7d0e-4c55-9a43-0d6b8f3e2a11";

/// The built-in GitHub's plugin uuid, which its tokens are kept under.
const GITHUB: &str = "b357e557-3716-4ea6-a3a8-d904c92c5eac";

/// And another Forge's, a self-hosted one's plugin.
const GITEA: &str = "7a3d1f20-5b4e-4c8a-9e61-2d0f4b7c9a35";
const PERSONAL: &str = "0b7e5f3a-2c41-4d8e-b6a9-5e3f1c7d9a20";

/// How long a dial in this suite gives one address, rather than the two seconds
/// a running server gives one.
///
/// **Generous, because every dial here is meant to land**, which is what the
/// span of this name in `advertised.rs` is for as well. Three hundred
/// milliseconds for a handshake and a write is a span a loaded runner does not
/// finish inside, and a dial that runs out of one reads exactly as a device
/// that answered at none of its addresses — which is the flake rather than the
/// question any test here is asking.
///
/// What answers nothing in this file is a closed port, refused at once rather
/// than waited out, so nothing is spent waiting on it either.
const ANSWERED_WITHIN: std::time::Duration = std::time::Duration::from_secs(10);
const WAITING: std::time::Duration = std::time::Duration::from_secs(10);
const LOOKING: std::time::Duration = std::time::Duration::from_millis(50);

/// One Verkstead: its store, its identity, its Nudges, and both routers over
/// its one state — keeping its settings files in its own directory.
struct Verkstead {
    device: Device,
    pool: SqlitePool,
    nudges: Nudges,
    cluster: Devices,
    reading: Reading,
    workbench: Router,

    /// The namespace its Peer Listener serves a member, asked in process.
    over_the_link: Router,

    address: SocketAddr,

    /// What its records route answers in place of the records while it is
    /// set: `404`, a member too old to have the route, or `503`, a device the
    /// test holds apart from the others. `0` answers.
    answering: Arc<AtomicU16>,

    /// And what its token route answers in place of a token, the same way.
    tokens_answering: Arc<AtomicU16>,

    /// The Peer Listener, stopped when the device is switched off.
    serving: tokio::task::JoinHandle<anyhow::Result<()>>,

    dir: tempfile::TempDir,
}

impl Verkstead {
    async fn answering(id: &str) -> Verkstead {
        Verkstead::standing(id, tempfile::tempdir().unwrap()).await
    }

    /// A server over the Data Directory `dir`, which is a start: the Authors
    /// taken up and held as the serve does, and every member pulled.
    async fn standing(id: &str, dir: tempfile::TempDir) -> Verkstead {
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        replicating::authors::taken_up(&pool, &Settings::in_data_dir(dir.path()), id)
            .await
            .unwrap();
        replicating::instructions::taken_up(&pool, &Settings::in_data_dir(dir.path()), id)
            .await
            .unwrap();
        replicating::mcp_servers::taken_up(&pool, &Settings::in_data_dir(dir.path()), id)
            .await
            .unwrap();
        replicating::work_settings::taken_up(&pool, &Settings::in_data_dir(dir.path()), id)
            .await
            .unwrap();

        let members = Members::recorded(pool.clone());

        // A device brought back keeps the identity it had, the way a real
        // start does: stated afresh, it would come back under a certificate
        // its members do not hold, and its start pull would race the test
        // writing the new one down.
        let device = match dir.path().join("device.id").exists() {
            true => Device::issued(dir.path(), &members).await.unwrap(),
            false => Device::stated(dir.path(), id).unwrap(),
        };
        let nudges = Nudges::new();

        let listener = peer::Listener::bound("127.0.0.1:0".parse().unwrap(), &device)
            .expect("the loopback on a port the machine picked is free");
        let address = listener.address();

        let reading = Reading::advertising(
            Tailscale::running(vec!["verkstead-no-such-tailscale".to_owned()], 8422),
            Platform::Linux,
            None,
            vec![format!("127.0.0.1:{}", address.port())],
        );

        let reading = if id == A {
            reading.calling_itself(A_MACHINE, A_OS)
        } else {
            reading
        };

        let cluster = Devices::of(
            device.clone(),
            reading.clone(),
            members.clone(),
            Joins::none(),
        )
        .waiting(ANSWERED_WITHIN);

        let Routers {
            workbench,
            over_the_link,
        } = routers_keeping_answering_devices_telling(
            pool.clone(),
            dir.path().to_owned(),
            cluster.clone(),
            nudges.clone(),
            machine(dir.path()),
        );

        let answering = Arc::new(AtomicU16::new(0));
        let tokens_answering = Arc::new(AtomicU16::new(0));
        let asked_in_process = over_the_link.clone();

        let over_the_link = over_the_link.layer(axum::middleware::from_fn({
            let answering = answering.clone();
            let tokens_answering = tokens_answering.clone();

            move |asked: Request<Body>, next: axum::middleware::Next| {
                let path = asked.uri().path();
                let instead = match path {
                    RECORDS => answering.load(Ordering::SeqCst),
                    _ if path.starts_with(TOKENS) => tokens_answering.load(Ordering::SeqCst),
                    _ => 0,
                };

                async move {
                    match StatusCode::from_u16(instead) {
                        Ok(status) => axum::response::IntoResponse::into_response(status),
                        Err(_) => next.run(asked).await,
                    }
                }
            }
        }));

        let serving = tokio::spawn(listener.serving(peer::router(
            device.clone(),
            reading.clone(),
            members,
            Joins::none(),
            nudges.clone(),
            over_the_link,
        )));

        Verkstead {
            device,
            pool,
            nudges,
            cluster,
            reading,
            workbench,
            over_the_link: asked_in_process,
            address,
            answering,
            tokens_answering,
            serving,
            dir,
        }
    }

    /// Switch it off, and back on over the same Data Directory.
    async fn switched_off(self) -> tempfile::TempDir {
        self.serving.abort();
        self.dir
    }

    /// Hold a Nudge stream to every member, which a running server spawns at
    /// the start.
    fn holding(&self) -> Holding {
        let cluster = self.cluster.clone();
        let nudges = self.nudges.clone();

        Holding(tokio::spawn(async move {
            cluster.stay_fresh(nudges).await;
        }))
    }

    fn at(&self) -> String {
        format!("127.0.0.1:{}", self.address.port())
    }

    /// Write `other` down as a member, as it is now.
    async fn links(&self, other: &Verkstead) {
        let (name, os) = match other.device.id() {
            A => (A_MACHINE.to_owned(), A_OS.to_owned()),
            _ => (
                platform::hostname(),
                platform::os_word(Platform::Linux, None),
            ),
        };

        record_member(
            &self.pool,
            &Linking {
                device: other.device.id().to_owned(),
                name,
                os,
                addresses: vec![other.at()],
                fingerprint: other.device.fingerprint().to_owned(),
                kept_by: None,
                version: Some(RUNNING.to_owned()),
                install: Some("Binary".to_owned()),
            },
        )
        .await
        .unwrap();
    }

    /// Answer the records route with `status` in place of the records, or
    /// answer it again with `None`.
    fn records_answer(&self, status: Option<StatusCode>) {
        self.answering
            .store(status.map_or(0, |status| status.as_u16()), Ordering::SeqCst);
    }

    /// Answer the token route with `status` in place of a token, or answer it
    /// again with `None`.
    fn tokens_answer(&self, status: Option<StatusCode>) {
        self.tokens_answering
            .store(status.map_or(0, |status| status.as_u16()), Ordering::SeqCst);
    }

    /// An Author saved the way the Git section saves one.
    async fn saves_author(&self, id: &str, name: &str, email: &str) {
        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/settings",
            Some(
                &serde_json::json!({
                    "git_author": {
                        "id": id,
                        "display_name": "",
                        "name": name,
                        "email": email,
                    },
                    "tokens": [],
                    "cleanup": "Keep",
                    "at_once": {
                        "roadmap_stages": "",
                        "conversations": "",
                        "stages_side_by_side": "Keep",
                    },
                    "conflict_resolution": "Keep",
                    "share_on_done": "Keep",
                    "sandbox_binds": [],
                    "session_memory_ceiling": "",
                    "ignored_comments": "Keep",
                    "mcp_servers": "Keep",
                    "instructions": "Keep",
                })
                .to_string(),
            ),
        )
        .await;

        assert!(status.is_success(), "saving {name}: {status} {said}");
    }

    /// And one Author edited alone, the token left as it is.
    async fn edits_author(&self, id: &str, name: &str, email: &str) {
        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/authors/{id}"),
            Some(
                &serde_json::json!({
                    "display_name": "",
                    "name": name,
                    "email": email,
                    "tokens": [],
                })
                .to_string(),
            ),
        )
        .await;

        assert!(status.is_success(), "editing {id}: {status} {said}");
        assert!(said.contains("Saved"), "editing {id}: {said}");
    }

    /// And one Author's token set or cleared alone, the way the Git section
    /// sends `github_token`, its fields as they are.
    async fn tokens_author(&self, id: &str, token: serde_json::Value) {
        let row = with(&self.authors().await, id)
            .cloned()
            .expect("the Author is in the list");

        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/authors/{id}"),
            Some(
                &serde_json::json!({
                    "display_name": row.display_name,
                    "name": row.name,
                    "email": row.email,
                    "tokens": [{ "forge": GITHUB, "token": token }],
                })
                .to_string(),
            ),
        )
        .await;

        assert!(status.is_success(), "tokening {id}: {status} {said}");
        assert!(said.contains("Saved"), "tokening {id}: {said}");
    }

    async fn sets_token(&self, id: &str, token: &str) {
        self.tokens_author(id, serde_json::json!({ "Set": { "token": token } }))
            .await;
    }

    async fn clears_token(&self, id: &str) {
        self.tokens_author(id, serde_json::json!("Clear")).await;
    }

    fn settings(&self) -> Settings {
        Settings::in_data_dir(self.dir.path())
    }

    /// The Instructions saved the way the settings page saves them, every
    /// other section as a page that drew nothing sends it.
    async fn saves_instructions(&self, text: &str) {
        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/settings",
            Some(
                &serde_json::json!({
                    "git_author": { "display_name": "", "name": "", "email": "" },
                    "tokens": [],
                    "cleanup": "Keep",
                    "at_once": {
                        "roadmap_stages": "",
                        "conversations": "",
                        "stages_side_by_side": "Keep",
                    },
                    "conflict_resolution": "Keep",
                    "share_on_done": "Keep",
                    "sandbox_binds": [],
                    "session_memory_ceiling": "",
                    "ignored_comments": "Keep",
                    "mcp_servers": "Keep",
                    "instructions": { "Set": { "text": text } },
                })
                .to_string(),
            ),
        )
        .await;

        assert!(
            status.is_success(),
            "saving the Instructions: {status} {said}"
        );
    }

    /// How a conflict is resolved, picked the way the Git pane's select picks
    /// it — every other section as a page that drew nothing sends it.
    async fn picks_resolution(&self, word: &str) {
        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/settings",
            Some(
                &serde_json::json!({
                    "git_author": { "display_name": "", "name": "", "email": "" },
                    "tokens": [],
                    "cleanup": "Keep",
                    "at_once": {
                        "roadmap_stages": "",
                        "conversations": "",
                        "stages_side_by_side": "Keep",
                    },
                    "conflict_resolution": { "Set": { "resolution": word } },
                    "share_on_done": "Keep",
                    "sandbox_binds": [],
                    "session_memory_ceiling": "",
                    "ignored_comments": "Keep",
                    "mcp_servers": "Keep",
                    "instructions": "Keep",
                })
                .to_string(),
            ),
        )
        .await;

        assert!(status.is_success(), "picking a strategy: {status} {said}");
    }

    /// And whether Done shares the record, ticked the way the Git pane's
    /// checkbox ticks it — every other section as a page that drew nothing
    /// sends it.
    async fn ticks_sharing(&self, on: bool) {
        let (status, said) = self
            .saves_settings(serde_json::json!({
                "share_on_done": { "Set": { "on": on } },
            }))
            .await;

        assert!(status.is_success(), "ticking the switch: {status} {said}");
    }

    /// And the comments a review never addresses, written the way the Git
    /// pane's rows write them: the whole list, each row an `(author, body)`.
    async fn writes_rules(&self, rules: &[(&str, &str)]) {
        let rules: Vec<_> = rules
            .iter()
            .map(|(author, body)| serde_json::json!({ "author": author, "body": body }))
            .collect();

        let (status, said) = self
            .saves_settings(serde_json::json!({
                "ignored_comments": { "Set": { "rules": rules } },
            }))
            .await;

        assert!(status.is_success(), "writing the rules: {status} {said}");
    }

    /// And what becomes of an archived Conversation, set the way the Cleanup
    /// pane's two presses set it: both rows at once, each a switch and the days
    /// as they were typed.
    async fn sets_cleanup(&self, trim: (bool, &str), delete: (bool, &str)) {
        let (status, said) = self
            .saves_settings(serde_json::json!({
                "cleanup": { "Set": { "cleanup": {
                    "trim": { "enabled": trim.0, "days": trim.1 },
                    "delete": { "enabled": delete.0, "days": delete.1 },
                } } },
            }))
            .await;

        assert!(status.is_success(), "setting the Cleanup: {status} {said}");
    }

    /// And whether a roadmap's stages run side by side, ticked the way the
    /// Scheduling pane's own tick ticks it: the switch as this pane's answer,
    /// with the two numbers beside it as that pane's read of *this machine's*
    /// file left them — `heldAtOnce` in `web/src/settings/held.ts`, which
    /// sends a number nobody typed as the empty string rather than as the
    /// default it is drawn as.
    async fn ticks_side_by_side(&self, on: bool) {
        let typed = |number: Option<usize>| match number {
            Some(number) => number.to_string(),
            None => String::new(),
        };

        let (roadmap_stages, conversations) = {
            let config = self.settings().config();
            let at_once = config.at_once();

            (
                typed(at_once.roadmap_stages_configured()),
                typed(at_once.conversations_configured()),
            )
        };

        let (status, said) = self
            .saves_settings(serde_json::json!({
                "at_once": {
                    "roadmap_stages": roadmap_stages,
                    "conversations": conversations,
                    "stages_side_by_side": { "Set": { "on": on } },
                },
            }))
            .await;

        assert!(status.is_success(), "ticking side by side: {status} {said}");
    }

    /// And both at-once numbers, saved the way the **Concurrency** part of a
    /// device's tab saves them: the two fields, and the tick they stand under
    /// as `Keep` — it being the cluster's rather than this machine's.
    async fn sets_at_once(&self, roadmap_stages: &str, conversations: &str) {
        let (status, said) = self
            .saves_settings(serde_json::json!({
                "at_once": {
                    "roadmap_stages": roadmap_stages,
                    "conversations": conversations,
                    "stages_side_by_side": "Keep",
                },
            }))
            .await;

        assert!(status.is_success(), "setting the numbers: {status} {said}");
    }

    /// A settings save with `owned` over everything a page that drew nothing
    /// sends — which is every work setting as `Keep`, so that what a test
    /// names is the only thing its save speaks for.
    async fn saves_settings(&self, owned: serde_json::Value) -> (StatusCode, String) {
        let mut edit = serde_json::json!({
            "git_author": { "display_name": "", "name": "", "email": "" },
            "tokens": [],
            "cleanup": "Keep",
            "at_once": {
                "roadmap_stages": "",
                "conversations": "",
                "stages_side_by_side": "Keep",
            },
            "conflict_resolution": "Keep",
            "share_on_done": "Keep",
            "sandbox_binds": [],
            "session_memory_ceiling": "",
            "ignored_comments": "Keep",
            "mcp_servers": "Keep",
            "instructions": "Keep",
        });

        for (key, value) in owned.as_object().expect("an object of owned keys") {
            edit[key] = value.clone();
        }

        pressing(&self.workbench, "/api/ui/settings", Some(&edit.to_string())).await
    }

    /// The MCP servers section saved the way the settings page saves it: the
    /// rows it holds, each `(uuid, name, url)` with `None` for a row added,
    /// and the uuids of the rows taken off. What came back.
    async fn declares(
        &self,
        rows: &[(Option<&str>, &str, &str)],
        removed: &[&str],
    ) -> verkstead_render::SettingsSaved {
        let rows: Vec<_> = rows
            .iter()
            .map(|(id, name, url)| (*id, *name, *url, &[][..]))
            .collect();

        self.declares_headed(&rows, removed).await
    }

    /// And with headers: each row's `(header, value)`s, a value set where it
    /// is `Some` and kept where it is `None`.
    async fn declares_headed(
        &self,
        rows: &[Declared<'_>],
        removed: &[&str],
    ) -> verkstead_render::SettingsSaved {
        let servers: Vec<_> = rows
            .iter()
            .map(|(id, name, url, headers)| {
                let headers: Vec<_> = headers
                    .iter()
                    .map(|(header, value)| {
                        let value = match value {
                            Some(value) => serde_json::json!({ "Set": { "value": value } }),
                            None => serde_json::json!("Keep"),
                        };

                        serde_json::json!({ "name": header, "value": value })
                    })
                    .collect();

                serde_json::json!({ "id": id, "name": name, "url": url, "headers": headers })
            })
            .collect();

        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/settings",
            Some(
                &serde_json::json!({
                    "git_author": { "display_name": "", "name": "", "email": "" },
                    "tokens": [],
                    "cleanup": "Keep",
                    "at_once": {
                        "roadmap_stages": "",
                        "conversations": "",
                        "stages_side_by_side": "Keep",
                    },
                    "conflict_resolution": "Keep",
                    "share_on_done": "Keep",
                    "sandbox_binds": [],
                    "session_memory_ceiling": "",
                    "ignored_comments": "Keep",
                    "mcp_servers": { "Set": { "servers": servers, "removed": removed } },
                    "instructions": "Keep",
                })
                .to_string(),
            ),
        )
        .await;

        assert!(status.is_success(), "declaring: {status} {said}");

        serde_json::from_str(&said).unwrap()
    }

    /// The header values this device's `secrets.yaml` holds for the
    /// declaration `id`.
    fn values_here(&self, id: &str) -> Option<Vec<(String, String)>> {
        self.settings()
            .secrets()
            .mcp_headers_of(id)
            .map(|values| values.clone().into_iter().collect())
    }

    /// Wait for this device's `secrets.yaml` to hold `values` for the
    /// declaration `id` — or none, where `values` is `None`.
    async fn values_saying(&self, id: &str, values: Option<&[(&str, &str)]>) {
        let wanted = values.map(|values| {
            values
                .iter()
                .map(|(header, value)| ((*header).to_owned(), (*value).to_owned()))
                .collect::<Vec<_>>()
        });

        let waited = tokio::time::timeout(WAITING, async {
            while self.values_here(id) != wanted {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the values never said {wanted:?}: they said {:?}",
                self.values_here(id)
            )
        });
    }

    /// What a session attached to `name` here is handed: its URL and the
    /// headers it is spoken to with.
    fn launched_with(&self, name: &str) -> Vec<(String, Vec<(String, String)>)> {
        let settings = self.settings();

        settings
            .config()
            .attached_among(&[name.to_owned()], &settings.secrets())
            .into_iter()
            .map(|server| (server.url().to_owned(), server.headers().to_vec()))
            .collect()
    }

    /// The declarations this device's settings page and Attach menu draw, by
    /// `(uuid, name)`, once `what` holds of them — or a panic saying what they
    /// were.
    async fn servers_saying(
        &self,
        what: impl Fn(&[(String, String)]) -> bool,
    ) -> Vec<(String, String)> {
        let drawn = || async {
            reading::<verkstead_render::SettingsView>(&self.workbench, "/api/ui/settings")
                .await
                .mcp_servers
                .into_iter()
                .map(|server| (server.id, server.name))
                .collect::<Vec<_>>()
        };

        let waited = tokio::time::timeout(WAITING, async {
            loop {
                let servers = drawn().await;
                if what(&servers) {
                    return servers;
                }
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        match waited {
            Ok(servers) => servers,
            Err(_) => panic!("the MCP servers never came to that: {:?}", drawn().await),
        }
    }

    /// Every declaration's record this device holds, removed ones included, as
    /// `(uuid, name, removed)`.
    async fn server_records(&self) -> Vec<(String, String, bool)> {
        let rows: Vec<(String, String, Option<i64>)> = sqlx::query_as(
            "SELECT uuid, json_extract(body, '$.name'), deleted_at FROM replicated
             WHERE kind = 'mcp_servers' ORDER BY rowid",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap();

        rows.into_iter()
            .map(|(uuid, name, deleted)| (uuid, name, deleted.is_some()))
            .collect()
    }

    /// The text the next root built here is given — what a launch reads, see
    /// `Settings::config` — once it is `text`, or a panic saying what it was.
    async fn instructions_saying(&self, text: &str) {
        let waited = tokio::time::timeout(WAITING, async {
            while self.settings().config().instructions() != text {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the Instructions never said {text:?}: they said {:?}",
                self.settings().config().instructions()
            )
        });
    }

    /// How the next resolution session dispatched here is told to resolve a
    /// conflict — what a dispatch reads, see `Settings::config` — once it is
    /// `word`, or a panic saying what it was.
    async fn resolution_saying(&self, word: &str) {
        let said = || format!("{:?}", self.settings().config().conflict_resolution());

        let waited = tokio::time::timeout(WAITING, async {
            while said() != word {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the conflict resolution never said {word:?}: it said {:?}",
                said()
            )
        });
    }

    /// Whether Done shares the record here — what a wrap-up reads, see
    /// `Settings::config` — once it is `on`, or a panic saying what it was.
    async fn sharing_saying(&self, on: bool) {
        let waited = tokio::time::timeout(WAITING, async {
            while self.settings().config().share_on_done() != on {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| panic!("whether Done shares the record never said {on}"));
    }

    /// And the comments a review here never addresses — what the comment reader
    /// reads — once they are `rules`, each as `(author, body)`, or a panic
    /// saying what they were.
    async fn rules_saying(&self, rules: &[(&str, &str)]) {
        let said = || {
            self.settings()
                .config()
                .ignored_comments()
                .iter()
                .map(|rule| {
                    (
                        rule.author().unwrap_or_default().to_owned(),
                        rule.body().unwrap_or_default().to_owned(),
                    )
                })
                .collect::<Vec<_>>()
        };

        let wanted: Vec<_> = rules
            .iter()
            .map(|(author, body)| ((*author).to_owned(), (*body).to_owned()))
            .collect();

        let waited = tokio::time::timeout(WAITING, async {
            while said() != wanted {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the ignored comments never said {wanted:?}: they said {:?}",
                said()
            )
        });
    }

    /// And what the next sweep here does to an archived Conversation — what
    /// the sweep reads, see `Settings::config` — once it is `trim` and
    /// `delete`, each a switch and a number of days, or a panic saying what it
    /// was.
    async fn cleanup_saying(&self, trim: (bool, u32), delete: (bool, u32)) {
        let said = || {
            let config = self.settings().config();
            let cleanup = config.cleanup();

            (
                (cleanup.trims(), cleanup.trim_after()),
                (cleanup.deletes(), cleanup.delete_after()),
            )
        };

        let waited = tokio::time::timeout(WAITING, async {
            while said() != (trim, delete) {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the Cleanup never said {:?}: it said {:?}",
                (trim, delete),
                said()
            )
        });
    }

    /// And how the next roadmap here is driven — what
    /// `crate::continuing::begin` reads off the settings — once it is `on`, or
    /// a panic saying what it was.
    async fn side_by_side_saying(&self, on: bool) {
        let said = || self.settings().config().at_once().stages_side_by_side();

        let waited = tokio::time::timeout(WAITING, async {
            while said() != on {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| panic!("side by side never said {on}: it said {}", said()));
    }

    /// And the two at-once numbers this device holds, which are this machine's
    /// own: what the Concurrency part of its tab draws and what a start on it
    /// is held to.
    fn at_once_saying(&self, roadmap_stages: usize, conversations: usize) {
        let config = self.settings().config();
        let at_once = config.at_once();

        assert_eq!(
            (at_once.roadmap_stages(), at_once.conversations()),
            (roadmap_stages, conversations),
        );
    }

    /// The stamp this device holds on the record `uuid`, where it holds one.
    async fn stamp_of(&self, uuid: &str) -> Option<(i64, String)> {
        sqlx::query_as(
            "SELECT updated_at, written_by FROM replicated \
             WHERE kind = 'work_settings' AND uuid = ?",
        )
        .bind(uuid)
        .fetch_optional(&self.pool)
        .await
        .unwrap()
    }

    /// And the one on the conflict resolution's record, which most of these
    /// are about.
    async fn resolution_stamp(&self) -> Option<(i64, String)> {
        self.stamp_of(replicating::work_settings::THE_CONFLICT_RESOLUTION)
            .await
    }

    /// The stamp this device holds on the Instructions' record, where it holds
    /// one.
    async fn instructions_stamp(&self) -> Option<(i64, String)> {
        sqlx::query_as("SELECT updated_at, written_by FROM replicated WHERE kind = 'instructions'")
            .fetch_optional(&self.pool)
            .await
            .unwrap()
    }

    /// The token this device's `secrets.yaml` holds for the Author `id` for
    /// the Forge `forge`.
    fn token_here_on(&self, id: &str, forge: &str) -> Option<String> {
        self.settings()
            .secrets()
            .author_token_on(id, forge)
            .map(str::to_owned)
    }

    /// And wait for it to be `token`.
    async fn token_saying_on(&self, id: &str, forge: &str, token: Option<&str>) {
        let waited = tokio::time::timeout(WAITING, async {
            while self.token_here_on(id, forge).as_deref() != token {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the {forge} token never said {token:?}: it said {:?}",
                self.token_here_on(id, forge)
            )
        });
    }

    /// The token this device's `secrets.yaml` holds for the Author `id`.
    fn token_here(&self, id: &str) -> Option<String> {
        self.settings()
            .secrets()
            .author_token(id)
            .map(str::to_owned)
    }

    /// Wait for this device's `secrets.yaml` to hold `token` for the Author
    /// `id` — or none, where `token` is `None`.
    async fn token_saying(&self, id: &str, token: Option<&str>) {
        let waited = tokio::time::timeout(WAITING, async {
            while self.token_here(id).as_deref() != token {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| {
            panic!(
                "the token never said {token:?}: it said {:?}",
                self.token_here(id)
            )
        });
    }

    async fn removes_author(&self, id: &str) {
        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/authors/{id}/remove"),
            None,
        )
        .await;

        assert!(status.is_success(), "removing {id}: {status} {said}");
        assert!(said.contains("\"Removed\""), "removing {id}: {said}");
    }

    /// The removal pressed, and what it answered.
    async fn removing_author(&self, id: &str) -> AuthorRemoved {
        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/authors/{id}/remove"),
            None,
        )
        .await;

        assert!(status.is_success(), "removing {id}: {status} {said}");
        serde_json::from_str(&said).unwrap()
    }

    /// **Repoint them all to…** pressed on the refusal, and what it answered.
    async fn repointing_all(&self, id: &str, to: &str) -> AuthorRemoved {
        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/authors/{id}/repoint"),
            Some(&serde_json::json!({ "author": to }).to_string()),
        )
        .await;

        assert!(status.is_success(), "repointing {id}: {status} {said}");
        serde_json::from_str(&said).unwrap()
    }

    /// A repository made under this device's directory and registered as
    /// the Author `author`, by its id.
    async fn registers(&self, name: &str, author: &str) -> i64 {
        let path = self.dir.path().join("src").join(name);
        std::fs::create_dir_all(&path).unwrap();

        for args in [
            &["init", "--initial-branch", "main"][..],
            &[
                "-c",
                "user.email=t@verkstead.invalid",
                "-c",
                "user.name=T",
                "commit",
                "--allow-empty",
                "-m",
                "first",
            ],
        ] {
            let status = std::process::Command::new("git")
                .args(args)
                .current_dir(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .expect("git should be on the PATH for these tests");
            assert!(status.success(), "git {args:?}");
        }

        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/repos",
            Some(&serde_json::json!({ "path": path, "author": author }).to_string()),
        )
        .await;

        assert!(status.is_success(), "registering {name}: {status} {said}");

        match serde_json::from_str(&said).unwrap() {
            Registered::Added(repo) => repo.id,
            refused => panic!("registering {name}: {refused:?}"),
        }
    }

    /// A draft Conversation on a Repo registered here as `author`'s, by id.
    async fn drafts(&self, author: &str) -> i64 {
        let repo = self.registers("widgets", author).await;

        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/conversations",
            Some(&serde_json::json!({ "repo_id": repo }).to_string()),
        )
        .await;

        assert!(status.is_success(), "starting a draft: {status} {said}");

        match serde_json::from_str(&said).unwrap() {
            Started::Started { id } => id,
            refused => panic!("starting a draft: {refused:?}"),
        }
    }

    /// Attach the MCP server `name` to the draft `id`, as the Attach menu does.
    async fn attaches(&self, id: i64, name: &str) -> ServerAttached {
        let (status, said) = pressing(
            &self.workbench,
            &format!("/api/ui/conversations/{id}/mcp-servers/{name}"),
            None,
        )
        .await;

        assert!(status.is_success(), "attaching {name}: {status} {said}");

        serde_json::from_str(&said).unwrap()
    }

    /// The chips the Conversation `id` draws, as `(name, declared, clashes)`.
    async fn chips(&self, id: i64) -> Vec<(String, bool, bool)> {
        reading::<ConversationView>(&self.workbench, &format!("/api/ui/conversations/{id}"))
            .await
            .mcp_servers
            .into_iter()
            .map(|server| (server.name, server.declared, server.clashes))
            .collect()
    }

    /// The Author the Repo `id` records.
    async fn repo_author(&self, id: i64) -> Option<String> {
        let repos: Vec<RepoEntry> = reading(&self.workbench, "/api/ui/repos").await;

        repos
            .into_iter()
            .find(|repo| repo.id == id)
            .expect("the Repo is registered")
            .author
    }

    async fn authors(&self) -> Vec<AuthorEntry> {
        reading(&self.workbench, AUTHORS).await
    }

    /// The list once it says what the test is waiting for, or a panic saying
    /// what it said instead.
    async fn authors_saying(&self, what: impl Fn(&[AuthorEntry]) -> bool) -> Vec<AuthorEntry> {
        let mut last = Vec::new();

        let waited = tokio::time::timeout(WAITING, async {
            loop {
                last = self.authors().await;

                if what(&last) {
                    return last.clone();
                }

                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| panic!("the Authors never said it: {last:#?}"))
    }

    /// The Plugins page, read until `what` holds of it.
    async fn plugins_saying(&self, what: impl Fn(&PluginsView) -> bool) -> PluginsView {
        let mut last = None;

        let waited = tokio::time::timeout(WAITING, async {
            loop {
                let view: PluginsView = reading(&self.workbench, "/api/ui/plugins").await;

                if what(&view) {
                    return view;
                }

                last = Some(view);
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| panic!("the Plugins page never said it: {last:#?}"))
    }

    /// A plugin written into this device's Data Directory, read through the
    /// consent card and installed with the grant it showed.
    async fn installs_plugin(&self, uuid: &str, name: &str) -> String {
        let at = self.dir.path().join("plugin");
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(
            at.join("plugin.yaml"),
            format!(
                "uuid: {uuid}\nname: {name}\nauthor:\n  name: Ada Lovelace\n  email: \
                 ada@example.com\nversion: 1.4.0\ninterface: 1\nprovides:\n  - category: \
                 forge\n    hosts: [gitlab.com]\n    noun: merge request\n    \
                 credential:\n      username: oauth2\n"
            ),
        )
        .unwrap();
        let path = at.to_str().unwrap().to_owned();

        self.installs_plugin_from(&path).await;
        path
    }

    /// The plugin at a directory or git URL, read through the consent card and
    /// installed with the grant it showed.
    async fn installs_plugin_from(&self, source: &str) {
        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/plugins/read",
            Some(&serde_json::json!({ "source": source }).to_string()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{said}");

        let (status, said) = pressing(
            &self.workbench,
            "/api/ui/plugins",
            Some(&serde_json::json!({ "source": source, "granted": [] }).to_string()),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }

    /// The stamps this device holds for the Author `id`: `updated_at` and the
    /// deletion stamp.
    async fn stamps_of(&self, id: &str) -> (i64, Option<i64>) {
        sqlx::query_as(
            "SELECT updated_at, deleted_at FROM replicated WHERE kind = 'authors' AND uuid = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    /// The line this device's Devices section draws under `member`'s row, once
    /// it says what the test is waiting for.
    async fn trouble_on(&self, member: &str, what: Option<&str>) {
        let mut last = None;

        let waited = tokio::time::timeout(WAITING, async {
            loop {
                let view: DevicesView = reading(&self.workbench, "/api/ui/devices").await;

                last = view
                    .members
                    .into_iter()
                    .find(|row| row.identity.device == member)
                    .expect("the member has a row")
                    .trouble;

                if last.as_deref() == what {
                    return;
                }

                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        waited.unwrap_or_else(|_| panic!("the row never said {what:?}: it said {last:?}"));
    }
}

/// One row of the MCP servers section: its uuid or `None` for a row added,
/// its name, its URL, and each header with the value set in it, or `None` to
/// keep what is there.
type Declared<'a> = (
    Option<&'a str>,
    &'a str,
    &'a str,
    &'a [(&'a str, Option<&'a str>)],
);

struct Holding(tokio::task::JoinHandle<()>);

impl Drop for Holding {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn machine(dir: &Path) -> Machine {
    Machine::stated(
        Platform::Linux,
        dir.as_os_str().to_owned(),
        dir.as_os_str().to_owned(),
        None,
        None,
        &Environment {
            home: Some(dir.to_owned()),
            ..Environment::default()
        },
    )
}

/// `one` and `other`, linked both ways.
async fn linked(one: &Verkstead, other: &Verkstead) {
    one.links(other).await;
    other.links(one).await;
}

async fn pressing(app: &Router, path: &str, saying: Option<&str>) -> (StatusCode, String) {
    let asking = Request::builder().method("POST").uri(path);

    let asking = match saying {
        Some(body) => asking
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned())),
        None => asking.body(Body::empty()),
    };

    let answered = app.clone().oneshot(asking.unwrap()).await.unwrap();

    let status = answered.status();
    let bytes = answered.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// And one put to a member over the **Relay**, which is what a save made on a
/// member's tab is.
///
/// The same press with a `Content-Length` on it, which a browser sends and
/// `oneshot` does not: the Relay forwards a body only where the headers say
/// there is one, there being no asking a stream whether it is empty — see
/// `relaying::Streamed::of`. Without it the member is called with nothing and
/// refuses the empty body, which is the harness rather than the hop.
async fn relaying(app: &Router, path: &str, saying: Option<&str>) -> (StatusCode, String) {
    let asking = Request::builder().method("POST").uri(path);

    let asking = match saying {
        Some(body) => asking
            .header(CONTENT_TYPE, "application/json")
            .header(axum::http::header::CONTENT_LENGTH, body.len())
            .body(Body::from(body.to_owned())),
        None => asking.body(Body::empty()),
    };

    let answered = app.clone().oneshot(asking.unwrap()).await.unwrap();

    let status = answered.status();
    let bytes = answered.into_body().collect().await.unwrap().to_bytes();

    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn reading<T: serde::de::DeserializeOwned>(app: &Router, path: &str) -> T {
    let answered = app
        .clone()
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();

    let status = answered.status();
    let bytes = answered.into_body().collect().await.unwrap().to_bytes();
    let said = String::from_utf8_lossy(&bytes).into_owned();

    assert_eq!(status, StatusCode::OK, "GET {path}: {said}");

    serde_json::from_str(&said).unwrap_or_else(|why| panic!("GET {path} answered {said}: {why}"))
}

fn with<'a>(rows: &'a [AuthorEntry], id: &str) -> Option<&'a AuthorEntry> {
    rows.iter().find(|row| row.id == id)
}

fn emailed(rows: &[AuthorEntry], id: &str, email: &str) -> bool {
    with(rows, id).is_some_and(|row| row.email == email)
}

/// The demonstration: an Author made on A is on B after the Nudge, the same
/// uuid and no device mark; A switched off, the Author edited on B, A switched
/// on — and A shows the edit after its start pull.
#[tokio::test]
async fn an_author_made_on_one_device_is_on_the_other_and_an_edit_made_while_it_was_off_lands() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    b.authors_saying(|rows| emailed(rows, WORK, "ada@work.example"))
        .await;

    let dir = a.switched_off().await;

    b.edits_author(WORK, "Ada Lovelace", "ada@elsewhere.example")
        .await;

    let a = Verkstead::standing(A, dir).await;
    b.links(&a).await;

    a.authors_saying(|rows| emailed(rows, WORK, "ada@elsewhere.example"))
        .await;
}

/// B taken down while A makes an Author, then brought back, has it after its
/// start pull.
#[tokio::test]
async fn a_device_that_was_off_catches_up_at_its_start() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;

    let dir = b.switched_off().await;

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    let b = Verkstead::standing(B, dir).await;
    a.links(&b).await;

    b.authors_saying(|rows| emailed(rows, WORK, "ada@work.example"))
        .await;
}

/// An edit on B, whose clock is behind A's, of a record A last wrote is
/// stamped past A's write — and A takes it on the next pull rather than
/// keeping its own.
#[tokio::test]
async fn an_edit_on_a_clock_behind_is_stamped_past_what_it_was_made_on_and_taken() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    // A's clock an hour ahead of B's, which is what its write was stamped by.
    sqlx::query("UPDATE replicated SET updated_at = updated_at + 3600000 WHERE uuid = ?")
        .bind(WORK)
        .execute(&a.pool)
        .await
        .unwrap();
    let (ahead, _) = a.stamps_of(WORK).await;
    a.nudges.announce(Nudge::Authors);

    b.authors_saying(|rows| emailed(rows, WORK, "ada@work.example"))
        .await;
    tokio::time::timeout(WAITING, async {
        while b.stamps_of(WORK).await.0 != ahead {
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B holds A's stamp");

    b.edits_author(WORK, "Ada Lovelace", "ada@behind.example")
        .await;
    assert_eq!(b.stamps_of(WORK).await.0, ahead + 1, "one past A's write");

    a.authors_saying(|rows| emailed(rows, WORK, "ada@behind.example"))
        .await;
    assert_eq!(a.stamps_of(WORK).await.0, ahead + 1);
}

/// An Author removed on A and edited on B while the two were apart stays
/// removed on both once they meet — the edit stamped later than the removal
/// all the same.
#[tokio::test]
async fn an_author_removed_on_one_and_edited_on_the_other_stays_removed() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    b.authors_saying(|rows| with(rows, WORK).is_some()).await;

    a.records_answer(Some(StatusCode::SERVICE_UNAVAILABLE));
    b.records_answer(Some(StatusCode::SERVICE_UNAVAILABLE));

    a.removes_author(WORK).await;
    b.edits_author(WORK, "Ada Lovelace", "ada@apart.example")
        .await;

    let (removed, _) = a.stamps_of(WORK).await;
    let (edited, _) = b.stamps_of(WORK).await;
    assert!(edited > removed, "the edit is the later of the two");

    a.records_answer(None);
    b.records_answer(None);
    a.nudges.announce(Nudge::Devices);
    b.nudges.announce(Nudge::Devices);

    b.authors_saying(|rows| with(rows, WORK).is_none()).await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    assert!(with(&a.authors().await, WORK).is_none());
    assert!(with(&b.authors().await, WORK).is_none());
    assert!(a.stamps_of(WORK).await.1.is_some());
    assert!(b.stamps_of(WORK).await.1.is_some());
}

/// An Author made on A reaches C through B after A is unlinked: B serves
/// every record it holds, whoever wrote it.
#[tokio::test]
async fn an_author_reaches_a_newcomer_through_whoever_holds_it() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    b.authors_saying(|rows| with(rows, WORK).is_some()).await;

    forget_member(&b.pool, A).await.unwrap();
    let _gone = a.switched_off().await;

    let c = Verkstead::answering(C).await;
    linked(&b, &c).await;
    c.nudges.announce(Nudge::Devices);

    c.authors_saying(|rows| emailed(rows, WORK, "ada@work.example"))
        .await;
}

/// A fresh start on a database holding Author mirrors shows one list with the
/// same uuids and no device marks — and the real record replaces each mirror
/// on the first pull of the member that holds it.
#[tokio::test]
async fn the_author_mirrors_are_records_until_the_real_ones_are_pulled() {
    let a = Verkstead::answering(A).await;
    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    sqlx::query(
        "CREATE TABLE author_mirrors (
             id           TEXT PRIMARY KEY,
             home_device  TEXT NOT NULL,
             display_name TEXT NOT NULL,
             name         TEXT NOT NULL,
             email        TEXT NOT NULL,
             holds_token  INTEGER NOT NULL
         ) STRICT",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO author_mirrors VALUES (?, ?, '', 'Ada', 'ada@mirrored.example', 0)")
        .bind(WORK)
        .bind(A)
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;

    let b = Verkstead::standing(B, dir).await;

    let mirrored = b.authors().await;
    assert_eq!(
        mirrored
            .iter()
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>(),
        [WORK]
    );
    assert_eq!(mirrored[0].email, "ada@mirrored.example");

    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE name = 'author_mirrors'")
            .fetch_optional(&b.pool)
            .await
            .unwrap();
    assert_eq!(there, None, "author_mirrors is gone");

    linked(&a, &b).await;
    b.nudges.announce(Nudge::Devices);

    b.authors_saying(|rows| emailed(rows, WORK, "ada@work.example"))
        .await;
}

/// A member too old to answer the route — through the Member Gate, and `404`
/// — leaves a trouble line on its row naming both releases, and its Authors
/// are absent; and the line goes once it answers.
#[tokio::test]
async fn a_member_too_old_for_the_route_is_said_on_its_row_with_both_releases() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;

    a.reading.now_running(Some("0.0.1"));
    a.records_answer(Some(StatusCode::NOT_FOUND));
    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    linked(&a, &b).await;
    let _b_holding = b.holding();

    b.trouble_on(
        A,
        Some(&format!(
            "{A_MACHINE}'s Authors couldn't be read. {A_MACHINE} is on 0.0.1 and this device \
             is on {RUNNING}. Update {A_MACHINE}."
        )),
    )
    .await;
    assert!(with(&b.authors().await, WORK).is_none());

    a.records_answer(None);
    b.nudges.announce(Nudge::Devices);

    b.trouble_on(A, None).await;
    b.authors_saying(|rows| with(rows, WORK).is_some()).await;
}

/// The route serves removed records beside live ones, and never a token.
#[tokio::test]
async fn the_route_serves_removed_records_and_no_token() {
    let a = Verkstead::answering(A).await;

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    std::fs::write(
        a.dir.path().join("secrets.yaml"),
        format!("author_tokens:\n  {WORK}: ghp_secretvalue\n"),
    )
    .unwrap();
    a.edits_author(WORK, "Ada Lovelace", "ada@home.example")
        .await;
    a.saves_author("other", "Grace Hopper", "grace@work.example")
        .await;
    a.removes_author("other").await;

    let said: serde_json::Value = reading(&a.over_the_link, RECORDS).await;
    let said = said.to_string();

    assert!(!said.contains("ghp_"), "{said}");
    let records: Vec<serde_json::Value> = serde_json::from_str(&said).unwrap();
    assert_eq!(records.len(), 2, "{said}");
    assert!(records[1]["deleted_at"].is_i64(), "{said}");
}

/// A token set on B for an Author C made reaches A's `secrets.yaml` with C
/// switched off: it travels from whoever holds one. And once the copy has
/// landed, a Repo on A pointed at that Author is no longer awaiting it — its
/// sessions are handed the copy.
#[tokio::test]
async fn a_token_set_on_one_device_reaches_another_with_the_authors_maker_off() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    let c = Verkstead::answering(C).await;
    linked(&a, &b).await;
    linked(&a, &c).await;
    linked(&b, &c).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    c.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    c.nudges.announce(Nudge::Devices);
    a.authors_saying(|rows| with(rows, WORK).is_some()).await;
    b.authors_saying(|rows| with(rows, WORK).is_some()).await;

    let _off = c.switched_off().await;

    b.sets_token(WORK, "ghp_setonb").await;

    a.token_saying(WORK, Some("ghp_setonb")).await;

    assert_eq!(
        a.settings().config().author_missing(Some(WORK)),
        None,
        "a Repo pointed at it starts, handed the copy",
    );

    // And a rotation, which the copy follows.
    b.sets_token(WORK, "ghp_rotatedonb").await;
    a.token_saying(WORK, Some("ghp_rotatedonb")).await;
}

/// One token per Forge per Author: a second Forge's token held on A reaches B
/// beside the GitHub one, each under its own Forge, and clearing GitHub's
/// takes that copy away and leaves the other.
#[tokio::test]
async fn a_second_forges_token_reaches_another_device_beside_githubs() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    // The second Forge's token written beside where the Git section would
    // have put it, and the GitHub one set through the section — which is the
    // write that says on the record what the file holds.
    std::fs::write(
        a.dir.path().join("secrets.yaml"),
        format!("author_tokens:\n  {WORK}:\n    {GITEA}: gta_seton_a\n"),
    )
    .unwrap();
    a.sets_token(WORK, "ghp_seton_a").await;

    b.token_saying_on(WORK, GITEA, Some("gta_seton_a")).await;
    b.token_saying_on(WORK, GITHUB, Some("ghp_seton_a")).await;

    let held = with(&b.authors().await, WORK).cloned().unwrap();
    assert_eq!(
        held.tokens,
        [GITEA.to_owned(), GITHUB.to_owned()],
        "by uuid"
    );

    a.clears_token(WORK).await;

    b.token_saying_on(WORK, GITHUB, None).await;
    assert_eq!(
        b.token_here_on(WORK, GITEA).as_deref(),
        Some("gta_seton_a"),
        "the other Forge's copy stays"
    );
}

/// An older member reads GitHub's token off the two fields it has always had:
/// a device of this release holding a second Forge's token beside it leaves
/// those two saying the GitHub one, and puts the other in a map of its own.
#[tokio::test]
async fn an_older_members_record_is_read_and_written_as_githubs() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    std::fs::write(
        a.dir.path().join("secrets.yaml"),
        format!("author_tokens:\n  {WORK}:\n    {GITHUB}: ghp_seton_a\n    {GITEA}: gta_seton_a\n"),
    )
    .unwrap();
    a.sets_token(WORK, "ghp_seton_a").await;

    let said: serde_json::Value = reading(&a.over_the_link, RECORDS).await;
    let record = &said[0]["fields"];
    assert_eq!(record["holds_token"], true, "{said}");
    assert!(record["token_digest"].is_string(), "{said}");
    assert!(
        record["forge_tokens"][GITEA].is_string(),
        "the second Forge's digest beside them: {said}"
    );
    assert!(
        record["forge_tokens"].get(GITHUB).is_none(),
        "and never GitHub's, which the two fields are: {said}"
    );

    // And B copies each, GitHub's by the two fields an older member reads.
    b.token_saying_on(WORK, GITHUB, Some("ghp_seton_a")).await;
    b.token_saying_on(WORK, GITEA, Some("gta_seton_a")).await;
}

/// A token's record saying one is held, before any copy has reached a device,
/// is a token awaited there — and nothing else is.
#[tokio::test]
async fn a_token_held_elsewhere_is_awaited_until_its_copy_lands() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    b.authors_saying(|rows| with(rows, WORK).is_some()).await;
    assert_eq!(b.settings().config().author_missing(Some(WORK)), None);

    // A's token route held back, so the record arrives and its token does not.
    a.tokens_answer(Some(StatusCode::SERVICE_UNAVAILABLE));
    a.sets_token(WORK, "ghp_seton_a").await;

    tokio::time::timeout(WAITING, async {
        while b.settings().config().author_missing(Some(WORK)).is_none() {
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("the token is awaited on B");
    assert_eq!(b.token_here(WORK), None);

    // And once A answers, the next pull fetches it.
    a.tokens_answer(None);
    a.nudges.announce(Nudge::Authors);

    b.token_saying(WORK, Some("ghp_seton_a")).await;
    assert_eq!(b.settings().config().author_missing(Some(WORK)), None);
}

/// A token cleared on one device is taken out of every other device's
/// `secrets.yaml`, the device it was set on included; and an Author removed
/// takes every copy of its token with it.
#[tokio::test]
async fn a_token_cleared_or_its_author_removed_takes_every_copy_away() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    a.sets_token(WORK, "ghp_seton_a").await;
    b.token_saying(WORK, Some("ghp_seton_a")).await;

    // Cleared on B, where it is a copy.
    b.clears_token(WORK).await;
    a.token_saying(WORK, None).await;
    assert_eq!(b.token_here(WORK), None);

    // An edit on a device holding no copy says nothing about the token.
    a.sets_token(WORK, "ghp_again").await;
    b.token_saying(WORK, Some("ghp_again")).await;
    std::fs::write(b.dir.path().join("secrets.yaml"), "").unwrap();
    b.edits_author(WORK, "Ada Lovelace", "ada@edited.example")
        .await;
    a.authors_saying(|rows| emailed(rows, WORK, "ada@edited.example"))
        .await;
    assert_eq!(a.token_here(WORK).as_deref(), Some("ghp_again"));

    // And removed on A.
    a.removes_author(WORK).await;
    b.token_saying(WORK, None).await;
    assert_eq!(a.token_here(WORK), None);
}

/// The token route answers for any Author this device holds a record of — a
/// copy it fetched included — `null` where it holds no token, and `404` for a
/// uuid it holds no live record of.
#[tokio::test]
async fn the_token_route_answers_from_whoever_holds_one() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    let c = Verkstead::answering(C).await;
    linked(&a, &b).await;
    linked(&b, &c).await;
    let _b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    a.saves_author("other", "Grace Hopper", "grace@work.example")
        .await;
    a.sets_token(WORK, "ghp_seton_a").await;
    b.token_saying(WORK, Some("ghp_seton_a")).await;

    let asked = |id: &'static str| replicating::authors::token_at(Some(&c.cluster), B, id, GITHUB);

    assert_eq!(
        asked(WORK).await.unwrap().as_deref(),
        Some("ghp_seton_a"),
        "B's copy"
    );
    assert_eq!(asked("other").await.unwrap(), None, "no token held");
    let refused = asked("no-such-uuid").await.unwrap_err();
    assert!(refused.saying.contains("404"), "{}", refused.saying);
}

/// A Repo of `device`'s, as a removal names one.
fn on(name: &str, device: Option<&str>) -> PointingRepo {
    PointingRepo {
        name: name.to_owned(),
        device: device.map(str::to_owned),
    }
}

/// A and B holding WORK and PERSONAL, made on A, each pulled by B.
async fn two_authors_on_both() -> (Verkstead, Verkstead, Holding, Holding) {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let a_holding = a.holding();
    let b_holding = b.holding();

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    a.saves_author(PERSONAL, "Ada Lovelace", "ada@home.example")
        .await;
    b.authors_saying(|rows| with(rows, WORK).is_some() && with(rows, PERSONAL).is_some())
        .await;

    (a, b, a_holding, b_holding)
}

/// Removing an Author a member's Repo points at is refused naming that Repo
/// and the member's device, beside this device's own — and a member not
/// answering is skipped and said, blocking nothing once nothing else points.
#[tokio::test]
async fn removing_an_author_a_members_repo_points_at_names_the_repo_and_its_device() {
    let (a, b, _a_holding, _b_holding) = two_authors_on_both().await;

    let theirs = a.registers("widgets", WORK).await;
    b.registers("gadgets", WORK).await;

    let c = Verkstead::answering(C).await;
    linked(&b, &c).await;
    let _gone = c.switched_off().await;
    let not_answering = platform::hostname();

    assert_eq!(
        b.removing_author(WORK).await,
        AuthorRemoved::InUse {
            repos: vec![on("gadgets", None), on("widgets", Some(A_MACHINE))],
            unasked: vec![not_answering.clone()],
        },
    );
    assert!(
        with(&b.authors().await, WORK).is_some(),
        "nothing was removed"
    );

    // Nothing points at PERSONAL anywhere answering, so the silent member
    // does not stop it.
    assert_eq!(
        b.removing_author(PERSONAL).await,
        AuthorRemoved::Removed {
            unasked: vec![not_answering],
        },
    );
    a.authors_saying(|rows| with(rows, PERSONAL).is_none())
        .await;
    assert_eq!(a.repo_author(theirs).await.as_deref(), Some(WORK));
}

/// **Repoint them all to…** repoints this device's Repo and the member's from
/// here, and then the Author is removed on every device.
#[tokio::test]
async fn repointing_them_all_repoints_every_devices_repos_and_then_removes_the_author() {
    let (a, b, _a_holding, _b_holding) = two_authors_on_both().await;

    let theirs = a.registers("widgets", WORK).await;
    let ours = b.registers("gadgets", WORK).await;

    assert_eq!(
        b.repointing_all(WORK, PERSONAL).await,
        AuthorRemoved::Removed { unasked: vec![] },
    );

    assert_eq!(a.repo_author(theirs).await.as_deref(), Some(PERSONAL));
    assert_eq!(b.repo_author(ours).await.as_deref(), Some(PERSONAL));
    assert!(with(&b.authors().await, WORK).is_none());
    a.authors_saying(|rows| with(rows, WORK).is_none() && with(rows, PERSONAL).is_some())
        .await;
}

/// A member's Repo with a live Conversation on it refuses the repoint by
/// name, and the Author stays; this device's Repo, under no live work, is
/// repointed all the same.
#[tokio::test]
async fn a_repo_with_a_live_conversation_refuses_repointing_them_all_and_the_author_stays() {
    let (a, b, _a_holding, _b_holding) = two_authors_on_both().await;

    let theirs = a.registers("widgets", WORK).await;
    let ours = b.registers("gadgets", WORK).await;

    let going = verkstead_store::start_conversation(&a.pool, theirs, "rate-limiting", A, None)
        .await
        .unwrap()
        .unwrap();
    verkstead_store::set_state(&a.pool, going, verkstead_store::State::named("grilling"))
        .await
        .unwrap();

    assert_eq!(
        b.repointing_all(WORK, PERSONAL).await,
        AuthorRemoved::Unrepointed {
            repos: vec![UnrepointedRepo {
                repo: on("widgets", Some(A_MACHINE)),
                why: Unrepointing::InUse {
                    on: vec!["rate-limiting".to_owned()],
                    beside: vec![],
                },
            }],
            unasked: vec![],
        },
    );

    assert_eq!(a.repo_author(theirs).await.as_deref(), Some(WORK));
    assert_eq!(b.repo_author(ours).await.as_deref(), Some(PERSONAL));
    assert!(with(&b.authors().await, WORK).is_some(), "the Author stays");
}

/// The Instructions saved on A are in the next root built on B after the
/// Nudge; and with B switched off while A saves again, after B's start pull.
#[tokio::test]
async fn the_instructions_saved_on_one_device_are_given_on_the_other() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.saves_instructions("Say it plainly.").await;
    b.instructions_saying("Say it plainly.").await;

    let dir = b.switched_off().await;
    drop(_b_holding);

    a.saves_instructions("Say it at length.").await;

    let b = Verkstead::standing(B, dir).await;
    a.links(&b).await;

    b.instructions_saying("Say it at length.").await;
}

/// Clearing the text on B empties it on A — an empty text rather than a
/// deletion stamp, so a session launched on A is given no instructions file
/// — and a text typed afterwards stands again.
#[tokio::test]
async fn clearing_the_instructions_on_one_device_empties_them_on_the_other() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.saves_instructions("Say it plainly.").await;
    b.instructions_saying("Say it plainly.").await;

    b.saves_instructions("").await;
    a.instructions_saying("").await;

    b.saves_instructions("Say it again.").await;
    a.instructions_saying("Say it again.").await;
}

/// Two devices upgraded, one whose `config.yaml` held a text and one whose
/// held none: both show the text, whichever was upgraded last — an empty text
/// is never taken up, so the later device wipes nobody's.
#[tokio::test]
async fn a_device_upgraded_with_no_text_wipes_nobodys() {
    for texted_first in [true, false] {
        let texted = tempfile::tempdir().unwrap();
        std::fs::write(
            texted.path().join("config.yaml"),
            "instructions: Say it plainly.\n",
        )
        .unwrap();

        let (a, b) = match texted_first {
            true => {
                let a = Verkstead::standing(A, texted).await;
                (a, Verkstead::answering(B).await)
            }
            false => {
                let b = Verkstead::answering(B).await;
                (Verkstead::standing(A, texted).await, b)
            }
        };

        assert_eq!(
            b.instructions_stamp().await,
            None,
            "nothing taken up of no text"
        );

        linked(&a, &b).await;
        let _b_holding = b.holding();

        // A pull of each other's on the membership moving, which a running
        // server makes when a device is linked.
        a.nudges.announce(Nudge::Devices);
        b.nudges.announce(Nudge::Devices);

        a.instructions_saying("Say it plainly.").await;
        b.instructions_saying("Say it plainly.").await;
    }
}

/// A settings save about another section, which sends `Keep`, leaves the
/// Instructions' record as it was, its stamp unmoved; and so does the
/// Instructions' own save of the text the record already holds.
#[tokio::test]
async fn a_save_about_another_section_leaves_the_instructions_stamp() {
    let a = Verkstead::answering(A).await;

    a.saves_instructions("Say it plainly.").await;
    let stamp = a.instructions_stamp().await.expect("a record was written");

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    assert_eq!(a.instructions_stamp().await, Some(stamp.clone()));
    a.instructions_saying("Say it plainly.").await;

    a.saves_instructions("Say it plainly.").await;
    assert_eq!(a.instructions_stamp().await, Some(stamp));
}

/// A section's save from a page drawn before another device's text arrived
/// never writes the old text back: it sends `Keep`, so the newer text stands
/// on both devices.
#[tokio::test]
async fn a_stale_page_saving_another_section_keeps_a_newer_text() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    b.saves_instructions("Say it plainly.").await;
    a.instructions_saying("Say it plainly.").await;

    a.saves_instructions("Say it at length.").await;
    b.instructions_saying("Say it at length.").await;

    // B's Git section, which sends `Keep` whatever text its page last drew.
    b.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    b.instructions_saying("Say it at length.").await;
    a.instructions_saying("Say it at length.").await;
}

/// The strategy picked on A is what B's next resolution session is told after
/// the Nudge; and with B switched off while A picks again, after B's start
/// pull.
#[tokio::test]
async fn the_strategy_picked_on_one_device_resolves_the_other_devices_conflicts() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.picks_resolution("Rebase").await;
    b.resolution_saying("Rebase").await;

    // And B's own settings pane draws it on its next read, off the same
    // record: the select is not showing one device's pick and obeying
    // another's.
    let drawn = reading::<verkstead_render::SettingsView>(&b.workbench, "/api/ui/settings").await;
    assert_eq!(format!("{:?}", drawn.conflict_resolution), "Rebase");

    let dir = b.switched_off().await;
    drop(_b_holding);

    a.picks_resolution("Merge").await;

    let b = Verkstead::standing(B, dir).await;
    a.links(&b).await;

    b.resolution_saying("Merge").await;
}

/// Two devices upgraded, one whose `config.yaml` named a strategy and one
/// whose named none: both resolve that way, whichever was upgraded last — a
/// file that said nothing takes nothing up, so the later device wipes nobody's
/// pick.
#[tokio::test]
async fn a_device_upgraded_with_no_strategy_wipes_nobodys() {
    for picked_first in [true, false] {
        let picked = tempfile::tempdir().unwrap();
        std::fs::write(
            picked.path().join("config.yaml"),
            "conflict_resolution: rebase\n",
        )
        .unwrap();

        let (a, b) = match picked_first {
            true => {
                let a = Verkstead::standing(A, picked).await;
                (a, Verkstead::answering(B).await)
            }
            false => {
                let b = Verkstead::answering(B).await;
                (Verkstead::standing(A, picked).await, b)
            }
        };

        assert_eq!(
            b.resolution_stamp().await,
            None,
            "nothing taken up of a file that named no strategy"
        );

        linked(&a, &b).await;
        let _b_holding = b.holding();

        // A pull of each other's on the membership moving, which a running
        // server makes when a device is linked.
        a.nudges.announce(Nudge::Devices);
        b.nudges.announce(Nudge::Devices);

        a.resolution_saying("Rebase").await;
        b.resolution_saying("Rebase").await;
    }
}

/// And two devices upgraded, one whose `config.yaml` held a Cleanup block and
/// one whose held none: both sweep that way, whichever was upgraded last. A
/// file that held no block takes nothing up, and so does one saying only what
/// the defaults say, so the later device wipes nobody's days.
#[tokio::test]
async fn a_device_upgraded_with_no_cleanup_wipes_nobodys() {
    for set_first in [true, false] {
        let set = tempfile::tempdir().unwrap();
        std::fs::write(
            set.path().join("config.yaml"),
            "cleanup:\n  trim:\n    enabled: true\n    days: 7\n  delete:\n    enabled: true\n    \
             days: 60\n",
        )
        .unwrap();

        // The other device's file, holding the block the pane wrote on its
        // behalf rather than one anybody chose.
        let unset = tempfile::tempdir().unwrap();
        std::fs::write(
            unset.path().join("config.yaml"),
            "cleanup:\n  trim:\n    enabled: true\n  delete:\n    enabled: false\n",
        )
        .unwrap();

        let (a, b) = match set_first {
            true => {
                let a = Verkstead::standing(A, set).await;
                (a, Verkstead::standing(B, unset).await)
            }
            false => {
                let b = Verkstead::standing(B, unset).await;
                (Verkstead::standing(A, set).await, b)
            }
        };

        assert_eq!(
            b.stamp_of(replicating::work_settings::THE_CLEANUP).await,
            None,
            "nothing taken up of a block saying only what the defaults say"
        );

        linked(&a, &b).await;
        let _b_holding = b.holding();

        // A pull of each other's on the membership moving, which a running
        // server makes when a device is linked.
        a.nudges.announce(Nudge::Devices);
        b.nudges.announce(Nudge::Devices);

        a.cleanup_saying((true, 7), (true, 60)).await;
        b.cleanup_saying((true, 7), (true, 60)).await;
    }
}

/// The tick made on A is what B's next wrap-up shares on Done; and with B
/// switched off while A unticks, after B's start pull.
#[tokio::test]
async fn the_tick_made_on_one_device_shares_on_done_on_the_others() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.ticks_sharing(true).await;
    b.sharing_saying(true).await;

    // And B's own settings pane draws it on its next read, off the same
    // record: the checkbox is not showing one device's tick and sharing on
    // another's.
    let drawn = reading::<verkstead_render::SettingsView>(&b.workbench, "/api/ui/settings").await;
    assert!(drawn.share_on_done);

    let dir = b.switched_off().await;
    drop(_b_holding);

    a.ticks_sharing(false).await;

    let b = Verkstead::standing(B, dir).await;
    a.links(&b).await;

    b.sharing_saying(false).await;
}

/// And a rule written on A is a comment ignored on B, the last one taken off
/// included — which is the record written empty rather than removed, so B
/// hears the removal as a list and not as an absence.
#[tokio::test]
async fn a_rule_written_on_one_device_is_ignored_on_the_others() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.writes_rules(&[("coderabbitai", "billing")]).await;
    b.rules_saying(&[("coderabbitai", "billing")]).await;

    // And a second rule added on B reaches A, the pane on each device drawing
    // the one list.
    b.writes_rules(&[("coderabbitai", "billing"), ("", "^nit:")])
        .await;
    a.rules_saying(&[("coderabbitai", "billing"), ("", "^nit:")])
        .await;

    let drawn = reading::<verkstead_render::SettingsView>(&a.workbench, "/api/ui/settings").await;
    assert_eq!(drawn.ignored_comments.len(), 2);

    // And the last of them taken off on A is no rule on B.
    a.writes_rules(&[]).await;
    b.rules_saying(&[]).await;

    assert!(
        a.stamp_of(replicating::work_settings::THE_IGNORED_COMMENTS)
            .await
            .is_some(),
        "the record stands, emptied rather than removed"
    );
}

/// And the days and switches set on A are what B's sweep works to, so that one
/// archived Conversation is not trimmed on one device and kept on another —
/// and B's own pane draws them on its next read.
#[tokio::test]
async fn a_cleanup_set_on_one_device_is_the_sweep_on_the_others() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.sets_cleanup((true, "7"), (true, "60")).await;
    b.cleanup_saying((true, 7), (true, 60)).await;

    let drawn = reading::<verkstead_render::SettingsView>(&b.workbench, "/api/ui/settings").await;
    assert_eq!(drawn.cleanup.trim.days, 7);
    assert!(drawn.cleanup.trim.days_configured);
    assert!(drawn.cleanup.delete.enabled);
    assert_eq!(drawn.cleanup.delete.days, 60);

    // And a switch flipped on B reaches A, the pane on each device drawing the
    // one block.
    b.sets_cleanup((false, "7"), (true, "60")).await;
    a.cleanup_saying((false, 7), (true, 60)).await;

    // Both steps put back where nothing said would have them is the record
    // written again rather than removed, so A hears it as a block and not as an
    // absence.
    b.sets_cleanup((true, ""), (false, "")).await;
    a.cleanup_saying((true, 3), (false, 30)).await;

    assert!(
        a.stamp_of(replicating::work_settings::THE_CLEANUP)
            .await
            .is_some(),
        "the record stands, put back rather than removed"
    );
}

/// And the tick made on A is how B drives its next roadmap — so a roadmap
/// fanned out on one device fans out on every device its stages land on.
///
/// **And each device's two at-once numbers stay its own through all of it**,
/// which is the seam this stage is about: the switch is a decision about how
/// the work is done and the numbers are facts about one machine's hardware
/// (ADR-0033), so a tick made anywhere moves neither device's.
#[tokio::test]
async fn a_tick_on_one_device_is_how_a_roadmap_is_worked_on_the_others() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    // Each machine told how much of itself Verkstead may have, on its own tab.
    a.sets_at_once("5", "6").await;
    b.sets_at_once("1", "2").await;

    a.ticks_side_by_side(true).await;
    b.side_by_side_saying(true).await;

    let drawn = reading::<verkstead_render::SettingsView>(&b.workbench, "/api/ui/settings").await;
    assert!(drawn.at_once.stages_side_by_side);

    a.at_once_saying(5, 6);
    b.at_once_saying(1, 2);

    // And unticked on B, which reaches A: the record written again rather than
    // removed, so A hears it as *in sequence* and not as an absence.
    b.ticks_side_by_side(false).await;
    a.side_by_side_saying(false).await;

    assert!(
        a.stamp_of(replicating::work_settings::STAGES_SIDE_BY_SIDE)
            .await
            .is_some(),
        "the record stands, unticked rather than removed"
    );

    a.at_once_saying(5, 6);
    b.at_once_saying(1, 2);
}

/// And a **Concurrency** save on a member's tab writes no record of the switch
/// and moves no stamp — whichever device it was made from, and whichever
/// member it was made about.
///
/// It is the one part of the page whose fields sit *inside* the section the
/// switch is a field of, so it is the one that could most easily speak for it
/// by accident: one request writes the whole of `config.yaml`, and the numbers
/// it does speak for are in that same block. What stops it is the `Keep` in
/// that one field.
#[tokio::test]
async fn a_concurrency_save_on_a_members_tab_writes_no_switch() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.ticks_side_by_side(true).await;
    b.side_by_side_saying(true).await;

    let stamped = a
        .stamp_of(replicating::work_settings::STAGES_SIDE_BY_SIDE)
        .await
        .expect("a tick was made");

    // B's own tab, and then B's tab as A's page draws it — the save going over
    // the Relay to the same handler, which is what a member's tab is.
    b.sets_at_once("1", "2").await;
    let (status, said) = relaying(
        &a.workbench,
        &format!("/api/ui/members/{B}/settings"),
        Some(
            &serde_json::json!({
                "git_author": { "display_name": "", "name": "", "email": "" },
                "tokens": [],
                "cleanup": "Keep",
                "at_once": {
                    "roadmap_stages": "4",
                    "conversations": "5",
                    "stages_side_by_side": "Keep",
                },
                "conflict_resolution": "Keep",
                "share_on_done": "Keep",
                "sandbox_binds": [],
                "session_memory_ceiling": "",
                "ignored_comments": "Keep",
                "mcp_servers": "Keep",
                "instructions": "Keep",
            })
            .to_string(),
        ),
    )
    .await;

    assert!(status.is_success(), "a member's numbers: {status} {said}");

    // The numbers landed on the member and nowhere else, and the tick stands on
    // both devices with its one stamp exactly where it was.
    b.at_once_saying(4, 5);
    a.at_once_saying(3, 4);

    a.side_by_side_saying(true).await;
    b.side_by_side_saying(true).await;

    assert_eq!(
        a.stamp_of(replicating::work_settings::STAGES_SIDE_BY_SIDE)
            .await,
        Some(stamped.clone()),
    );
    assert_eq!(
        b.stamp_of(replicating::work_settings::STAGES_SIDE_BY_SIDE)
            .await,
        Some(stamped),
    );
}

/// And the kind is served to a member on the records route like every kind
/// beside it: a record per setting, each under the uuid that setting is kept
/// under, carrying what somebody chose.
#[tokio::test]
async fn the_work_settings_are_served_to_a_member() {
    let a = Verkstead::answering(A).await;

    a.picks_resolution("Rebase").await;
    a.ticks_sharing(true).await;
    a.writes_rules(&[("coderabbitai", "billing")]).await;
    a.sets_cleanup((false, "5"), (true, "90")).await;
    a.ticks_side_by_side(true).await;

    let said: serde_json::Value =
        reading(&a.over_the_link, "/api/peer/v1/records/work_settings").await;
    let records: Vec<serde_json::Value> = serde_json::from_value(said.clone()).unwrap();

    assert_eq!(records.len(), 5, "{said}");

    let setting = |uuid: &str| {
        records
            .iter()
            .find(|record| record["uuid"] == uuid)
            .unwrap_or_else(|| panic!("a record under {uuid}: {said}"))
            .clone()
    };

    for record in &records {
        assert_eq!(record["written_by"], A, "{said}");
        assert_eq!(record["deleted_at"], serde_json::Value::Null, "{said}");
    }

    let resolution = setting(replicating::work_settings::THE_CONFLICT_RESOLUTION);
    assert_eq!(resolution["fields"]["setting"], "conflict_resolution");
    assert_eq!(resolution["fields"]["resolution"], "rebase");

    let sharing = setting(replicating::work_settings::SHARING_ON_DONE);
    assert_eq!(sharing["fields"]["setting"], "share_on_done");
    assert_eq!(sharing["fields"]["on"], true);

    let rules = setting(replicating::work_settings::THE_IGNORED_COMMENTS);
    assert_eq!(rules["fields"]["setting"], "ignored_comments");
    assert_eq!(rules["fields"]["rules"][0]["author"], "coderabbitai");
    assert_eq!(rules["fields"]["rules"][0]["body"], "billing");

    let cleanup = setting(replicating::work_settings::THE_CLEANUP);
    assert_eq!(cleanup["fields"]["setting"], "cleanup");
    assert_eq!(cleanup["fields"]["cleanup"]["trim"]["enabled"], false);
    assert_eq!(cleanup["fields"]["cleanup"]["trim"]["days"], 5);
    assert_eq!(cleanup["fields"]["cleanup"]["delete"]["enabled"], true);
    assert_eq!(cleanup["fields"]["cleanup"]["delete"]["days"], 90);

    // The switch alone, with no number anywhere in it: the two it stands over
    // are each machine's own and are no part of what travels.
    let side_by_side = setting(replicating::work_settings::STAGES_SIDE_BY_SIDE);
    assert_eq!(side_by_side["fields"]["setting"], "side_by_side");
    assert_eq!(side_by_side["fields"]["on"], true);
    assert_eq!(
        side_by_side["fields"]["roadmap_stages"],
        serde_json::Value::Null,
        "{said}"
    );
}

/// A settings save about another section, which sends `Keep` for every work
/// setting, leaves all five records as they were, their stamps unmoved; and
/// so does each control's own save of what its record already holds.
#[tokio::test]
async fn a_save_about_another_section_leaves_the_work_settings_stamps() {
    let a = Verkstead::answering(A).await;

    a.picks_resolution("Rebase").await;
    a.ticks_sharing(true).await;
    a.writes_rules(&[("coderabbitai", "billing")]).await;
    a.sets_cleanup((false, "5"), (true, "90")).await;
    a.ticks_side_by_side(true).await;

    let stamps = async || {
        (
            a.resolution_stamp().await.expect("a strategy was written"),
            a.stamp_of(replicating::work_settings::SHARING_ON_DONE)
                .await
                .expect("a tick was written"),
            a.stamp_of(replicating::work_settings::THE_IGNORED_COMMENTS)
                .await
                .expect("a rule was written"),
            a.stamp_of(replicating::work_settings::THE_CLEANUP)
                .await
                .expect("a Cleanup was written"),
            a.stamp_of(replicating::work_settings::STAGES_SIDE_BY_SIDE)
                .await
                .expect("a tick was made"),
        )
    };

    let stamped = stamps().await;

    a.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;
    assert_eq!(stamps().await, stamped);
    a.resolution_saying("Rebase").await;
    a.sharing_saying(true).await;
    a.rules_saying(&[("coderabbitai", "billing")]).await;
    a.cleanup_saying((false, 5), (true, 90)).await;
    a.side_by_side_saying(true).await;

    // And a control that saved what its record already says is no write
    // either: one request saves the whole page, and nothing of it changed.
    a.picks_resolution("Rebase").await;
    a.ticks_sharing(true).await;
    a.writes_rules(&[("coderabbitai", "billing")]).await;
    a.sets_cleanup((false, "5"), (true, "90")).await;
    a.ticks_side_by_side(true).await;
    assert_eq!(stamps().await, stamped);
}

/// A section's save from a page drawn before another device's pick arrived
/// never writes the old strategy back: it sends `Keep`, so the newer pick
/// stands on both devices. And the tick, the rules, the Cleanup and the
/// side-by-side switch beside it, the same way.
#[tokio::test]
async fn a_stale_page_saving_another_section_keeps_the_newer_work_settings() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    b.picks_resolution("Rebase").await;
    b.ticks_sharing(true).await;
    b.writes_rules(&[("dependabot", "")]).await;
    b.sets_cleanup((true, "7"), (false, "")).await;
    b.ticks_side_by_side(true).await;
    a.resolution_saying("Rebase").await;
    a.sharing_saying(true).await;
    a.rules_saying(&[("dependabot", "")]).await;
    a.cleanup_saying((true, 7), (false, 30)).await;
    a.side_by_side_saying(true).await;

    // A's own saves, which B's page was drawn before.
    a.picks_resolution("Merge").await;
    a.ticks_sharing(false).await;
    a.writes_rules(&[("coderabbitai", "billing")]).await;
    a.sets_cleanup((false, "5"), (true, "90")).await;
    a.ticks_side_by_side(false).await;
    b.resolution_saying("Merge").await;
    b.sharing_saying(false).await;
    b.rules_saying(&[("coderabbitai", "billing")]).await;
    b.cleanup_saying((false, 5), (true, 90)).await;
    b.side_by_side_saying(false).await;

    // B's Git section, which sends `Keep` whatever word, tick, list and block
    // its page last drew.
    b.saves_author(WORK, "Ada Lovelace", "ada@work.example")
        .await;

    // And B's Concurrency part, whose two fields sit inside the very section
    // the switch is a field of: it speaks for those numbers and for nothing
    // else, so the tick A made since stands here too.
    b.sets_at_once("1", "2").await;

    b.resolution_saying("Merge").await;
    b.sharing_saying(false).await;
    b.rules_saying(&[("coderabbitai", "billing")]).await;
    b.cleanup_saying((false, 5), (true, 90)).await;
    b.side_by_side_saying(false).await;
    a.resolution_saying("Merge").await;
    a.sharing_saying(false).await;
    a.rules_saying(&[("coderabbitai", "billing")]).await;
    a.cleanup_saying((false, 5), (true, 90)).await;
    a.side_by_side_saying(false).await;
}

/// An **Annex** obeys a work setting saved on its Keeper, and one saved on any
/// other device of the cluster, **with no boot in between** — which is what
/// the Keeper's copy-in losing the five is standing on.
///
/// B here is A's Annex: its `config.yaml` names A as its **Keeper** and holds
/// the five keys as the copy-in used to leave them, a Cleanup and a strategy
/// of their own among them. It takes none of them up — they were never
/// anybody's choice made here, only its Keeper's old copy — and it writes no
/// record of its own at that start: every record it ends up holding was
/// written by A or by C.
///
/// And its own machine's keys stand through all of it: its binds, its `PATH`,
/// its Memory Ceiling, its two at-once numbers and the mark saying whose Annex
/// it is are all still in its file, where the five keys are gone from it for
/// good.
#[tokio::test]
async fn an_annex_obeys_a_work_setting_saved_on_its_keeper_and_on_any_other_device() {
    // The Annex's Data Directory as the release before this one left it: its
    // Keeper's copy of the five beside the keys that are its own machine's.
    let kept = tempfile::tempdir().unwrap();
    std::fs::write(
        kept.path().join("config.yaml"),
        format!(
            "conflict_resolution: rebase\nshare_on_done: true\n\
             ignored_comments:\n  - author: coderabbitai\n\
             cleanup:\n  trim:\n    enabled: false\n  delete:\n    enabled: true\n    days: 90\n\
             at_once:\n  roadmap_stages: 5\n  conversations: 6\n  stages_side_by_side: true\n\
             sandbox_binds:\n  - /srv/data\n\
             session_path:\n  - /home/verkstead/.local/bin\n\
             session_memory_ceiling: 4G\n\
             kept_by:\n  device: {A}\n  fingerprint: \"3F:0A\"\n"
        ),
    )
    .unwrap();

    let a = Verkstead::answering(A).await;
    let annex = Verkstead::standing(B, kept).await;
    let c = Verkstead::answering(C).await;

    // Nothing of the Keeper's old copy taken up: an Annex's file was never
    // anybody's choice made there.
    for uuid in [
        replicating::work_settings::THE_CONFLICT_RESOLUTION,
        replicating::work_settings::SHARING_ON_DONE,
        replicating::work_settings::THE_IGNORED_COMMENTS,
        replicating::work_settings::THE_CLEANUP,
        replicating::work_settings::STAGES_SIDE_BY_SIDE,
    ] {
        assert_eq!(
            annex.stamp_of(uuid).await,
            None,
            "the Annex wrote a record of its own at its start"
        );
    }

    // An Annex is a Member of the whole cluster, and its membership is its
    // Keeper's — so it is linked to every device, not only to A.
    linked(&a, &annex).await;
    linked(&a, &c).await;
    linked(&annex, &c).await;
    let _a_holding = a.holding();
    let _annex_holding = annex.holding();
    let _c_holding = c.holding();

    // What its Keeper saves, its own sessions and sweeps obey.
    a.picks_resolution("Rebase").await;
    a.sets_cleanup((true, "7"), (true, "60")).await;
    annex.resolution_saying("Rebase").await;
    annex.cleanup_saying((true, 7), (true, 60)).await;

    // And so does what any other device of the cluster saves.
    c.ticks_sharing(true).await;
    c.writes_rules(&[("dependabot", "")]).await;
    c.ticks_side_by_side(true).await;
    annex.sharing_saying(true).await;
    annex.rules_saying(&[("dependabot", "")]).await;
    annex.side_by_side_saying(true).await;

    // Every record it holds is somebody else's write: it has made none.
    for uuid in [
        replicating::work_settings::THE_CONFLICT_RESOLUTION,
        replicating::work_settings::SHARING_ON_DONE,
        replicating::work_settings::THE_IGNORED_COMMENTS,
        replicating::work_settings::THE_CLEANUP,
        replicating::work_settings::STAGES_SIDE_BY_SIDE,
    ] {
        let (_, written_by) = annex
            .stamp_of(uuid)
            .await
            .unwrap_or_else(|| panic!("the Annex holds no record under {uuid}"));

        assert_ne!(written_by, B, "the Annex wrote a record of its own");
    }

    // And its own machine's keys stand as they were, with the five gone from
    // its file for good.
    let written = std::fs::read_to_string(annex.settings().config_path()).unwrap();

    for key in [
        "conflict_resolution",
        "share_on_done",
        "ignored_comments",
        "cleanup",
        "stages_side_by_side",
    ] {
        assert!(
            !written.contains(key),
            "{key} is still in the file: {written}"
        );
    }

    assert!(written.contains("/srv/data"), "{written}");
    assert!(written.contains("/home/verkstead/.local/bin"), "{written}");
    assert!(written.contains("session_memory_ceiling: 4G"), "{written}");
    assert!(written.contains(&format!("device: {A}")), "{written}");
    annex.at_once_saying(5, 6);
}

/// A server declared on A is on B's Attach menu — the settings read both
/// draw it from — and a session on B attached to it is launched with it.
#[tokio::test]
async fn a_server_declared_on_one_device_is_attachable_and_launched_on_the_other() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.declares(&[(None, "docs", "https://docs.example.com/mcp")], &[])
        .await;

    b.servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await;

    assert_eq!(
        b.settings().config().servers_among(&["docs".to_owned()]),
        [("docs", "https://docs.example.com/mcp")],
        "what a launch on B is handed"
    );
}

/// Deleting `docs` on B and declaring it again is a new record under a new
/// uuid: A sees the old one removed and the new one live.
#[tokio::test]
async fn a_name_deleted_and_declared_again_is_a_new_record_on_every_device() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.declares(&[(None, "docs", "https://one.example.com/mcp")], &[])
        .await;
    let first = b
        .servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await[0]
        .0
        .clone();

    b.declares(&[], &[&first]).await;
    b.declares(&[(None, "docs", "https://two.example.com/mcp")], &[])
        .await;

    let second = a
        .servers_saying(|servers| servers.len() == 1 && servers[0].0 != first)
        .await[0]
        .0
        .clone();

    assert_ne!(first, second);
    assert_eq!(
        a.server_records().await,
        [
            (first, "docs".to_owned(), true),
            (second, "docs".to_owned(), false),
        ]
    );
    assert_eq!(
        a.settings().config().servers_among(&["docs".to_owned()]),
        [("docs", "https://two.example.com/mcp")]
    );
}

/// `docs` declared by hand on two devices before the upgrade is one record
/// after it — the uuid taken up being derived from the name — with no clash.
#[tokio::test]
async fn a_server_declared_on_two_devices_before_the_upgrade_is_one_record() {
    let mut dirs = Vec::new();

    for url in ["https://one.example.com/mcp", "https://two.example.com/mcp"] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            format!("mcp_servers:\n- name: docs\n  url: {url}\n"),
        )
        .unwrap();
        dirs.push(dir);
    }

    let b_dir = dirs.pop().unwrap();
    let a = Verkstead::standing(A, dirs.pop().unwrap()).await;
    let b = Verkstead::standing(B, b_dir).await;
    linked(&a, &b).await;

    a.nudges.announce(Nudge::Devices);
    b.nudges.announce(Nudge::Devices);

    // The Device Id deciding between the two taken-up copies, the same way
    // on both.
    for device in [&a, &b] {
        let records = device.server_records().await;
        assert_eq!(records.len(), 1, "{records:?}");

        let url = || {
            device
                .settings()
                .config()
                .servers_among(&["docs".to_owned()])
                .iter()
                .map(|(_, url)| (*url).to_owned())
                .collect::<Vec<_>>()
        };

        let waited = tokio::time::timeout(WAITING, async {
            while url() != ["https://one.example.com/mcp"] {
                tokio::time::sleep(LOOKING).await;
            }
        })
        .await;

        assert!(waited.is_ok(), "{:?}", url());
    }
}

/// Declaring a name that a live record from another device already has is
/// refused at the press — even from a page drawn before that record arrived,
/// which sends no row of it.
#[tokio::test]
async fn a_name_another_device_declared_is_refused_at_the_press() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _b_holding = b.holding();

    a.declares(&[(None, "docs", "https://docs.example.com/mcp")], &[])
        .await;
    b.servers_saying(|servers| !servers.is_empty()).await;

    let saved = b
        .declares(&[(None, "docs", "https://elsewhere.example.com/mcp")], &[])
        .await;

    assert_eq!(
        saved.refused_servers.len(),
        1,
        "{:?}",
        saved.refused_servers
    );
    assert_eq!(saved.refused_servers[0].server, 0);
    assert_eq!(b.server_records().await.len(), 1, "nothing written");
}

/// Two devices apart each declare `docs`; once they meet, the two clash on
/// both: the settings section draws both rows, a session attached to `docs` is
/// handed neither, its chip says they clash, and attaching it again is refused.
/// Removing one on B clears the clash on both, and the next session on either
/// gets the survivor.
#[tokio::test]
async fn a_name_two_devices_declared_apart_clashes_until_one_is_removed() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;

    let mut drafts = Vec::new();

    for (device, url) in [
        (&a, "https://one.example.com/mcp"),
        (&b, "https://two.example.com/mcp"),
    ] {
        device
            .saves_author(WORK, "Ada Lovelace", "ada@work.example")
            .await;
        device.declares(&[(None, "docs", url)], &[]).await;

        let draft = device.drafts(WORK).await;
        assert_eq!(
            device.attaches(draft, "docs").await,
            ServerAttached::Attached
        );
        drafts.push(draft);
    }

    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();
    a.nudges.announce(Nudge::Devices);
    b.nudges.announce(Nudge::Devices);

    let mut both = Vec::new();

    for (device, draft) in [(&a, drafts[0]), (&b, drafts[1])] {
        let servers = device.servers_saying(|servers| servers.len() == 2).await;
        assert!(
            servers.iter().all(|(_, name)| name == "docs"),
            "{servers:?}"
        );
        both = servers;

        assert!(device.launched_with("docs").is_empty(), "handed neither");
        assert_eq!(device.chips(draft).await, [("docs".to_owned(), true, true)]);
        assert_eq!(
            device.attaches(draft, "docs").await,
            ServerAttached::Clashes
        );
        assert_eq!(
            device.attaches(draft, "tickets").await,
            ServerAttached::NoSuchServer
        );
    }

    // B removes the one A declared, which is the one at one.example.com.
    let theirs = a
        .settings()
        .config()
        .mcp_servers()
        .iter()
        .find(|server| server.url() == Some("https://one.example.com/mcp"))
        .and_then(|server| server.id().map(str::to_owned))
        .unwrap();
    assert!(both.iter().any(|(id, _)| *id == theirs));

    b.declares(&[], &[&theirs]).await;

    for (device, draft) in [(&a, drafts[0]), (&b, drafts[1])] {
        device.servers_saying(|servers| servers.len() == 1).await;

        assert_eq!(
            device.launched_with("docs"),
            [("https://two.example.com/mcp".to_owned(), Vec::new())],
            "the survivor"
        );
        assert_eq!(
            device.chips(draft).await,
            [("docs".to_owned(), true, false)]
        );
    }
}

const DOCS_URL: &str = "https://docs.example.com/mcp";

/// The demonstration: a header set on A for a server declared on A reaches
/// B's `secrets.yaml`, and a session on B attached to it is handed it; the
/// value rotated on B, where it is a copy, reaches A's, and A's next session
/// sends the new one.
#[tokio::test]
async fn a_header_set_on_one_device_reaches_a_session_on_the_other_and_a_rotation_comes_back() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.declares_headed(
        &[(
            None,
            "docs",
            DOCS_URL,
            &[("Authorization", Some("Bearer seton-a"))],
        )],
        &[],
    )
    .await;
    let docs = b
        .servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await[0]
        .0
        .clone();

    b.values_saying(&docs, Some(&[("Authorization", "Bearer seton-a")]))
        .await;
    assert_eq!(
        b.launched_with("docs"),
        [(
            DOCS_URL.to_owned(),
            vec![("Authorization".to_owned(), "Bearer seton-a".to_owned())]
        )],
        "what a session on B is handed",
    );

    b.declares_headed(
        &[(
            Some(&docs),
            "docs",
            DOCS_URL,
            &[("Authorization", Some("Bearer rotated-on-b"))],
        )],
        &[],
    )
    .await;

    a.values_saying(&docs, Some(&[("Authorization", "Bearer rotated-on-b")]))
        .await;
    assert_eq!(
        a.launched_with("docs"),
        [(
            DOCS_URL.to_owned(),
            vec![("Authorization".to_owned(), "Bearer rotated-on-b".to_owned())]
        )],
        "what A's next session sends",
    );
}

/// `docs` deleted on A and declared again with a new header, B pulling both
/// at once: B keeps the new value under the new uuid, and the old uuid's copy
/// is gone — keyed by uuid, the old removal never wipes the new value.
#[tokio::test]
async fn a_name_deleted_and_declared_again_keeps_the_new_value_pulled_at_once() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let b_holding = b.holding();

    a.declares_headed(
        &[(
            None,
            "docs",
            DOCS_URL,
            &[("Authorization", Some("Bearer old"))],
        )],
        &[],
    )
    .await;
    let first = b
        .servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await[0]
        .0
        .clone();
    b.values_saying(&first, Some(&[("Authorization", "Bearer old")]))
        .await;

    // B hears nothing of what follows until it pulls.
    drop(b_holding);

    a.declares(&[], &[&first]).await;
    let saved = a
        .declares_headed(
            &[(
                None,
                "docs",
                DOCS_URL,
                &[("Authorization", Some("Bearer new"))],
            )],
            &[],
        )
        .await;
    let second = saved.settings.mcp_servers[0].id.clone();
    assert_ne!(first, second);

    b.nudges.announce(Nudge::Devices);

    b.values_saying(&second, Some(&[("Authorization", "Bearer new")]))
        .await;
    b.values_saying(&first, None).await;
    assert_eq!(
        b.launched_with("docs"),
        [(
            DOCS_URL.to_owned(),
            vec![("Authorization".to_owned(), "Bearer new".to_owned())]
        )],
    );
}

/// A declaration removed on B, where its values are a copy, takes them out of
/// every device's `secrets.yaml`, the one they were set on included.
#[tokio::test]
async fn a_removed_declarations_values_are_gone_from_every_device() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    a.declares_headed(
        &[(
            None,
            "docs",
            DOCS_URL,
            &[("Authorization", Some("Bearer seton-a"))],
        )],
        &[],
    )
    .await;
    let docs = b
        .servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await[0]
        .0
        .clone();
    b.values_saying(&docs, Some(&[("Authorization", "Bearer seton-a")]))
        .await;

    b.declares(&[], &[&docs]).await;

    a.values_saying(&docs, None).await;
    assert_eq!(b.values_here(&docs), None);
}

/// Values set on A reach C through B once A is off: they travel from whoever
/// holds them.
#[tokio::test]
async fn the_values_reach_a_third_device_through_another_with_their_setter_off() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    let c = Verkstead::answering(C).await;
    linked(&a, &b).await;
    linked(&a, &c).await;
    linked(&b, &c).await;
    let _b_holding = b.holding();

    a.declares_headed(
        &[(
            None,
            "docs",
            DOCS_URL,
            &[("Authorization", Some("Bearer seton-a"))],
        )],
        &[],
    )
    .await;
    let docs = b
        .servers_saying(|servers| servers.iter().any(|(_, name)| name == "docs"))
        .await[0]
        .0
        .clone();
    b.values_saying(&docs, Some(&[("Authorization", "Bearer seton-a")]))
        .await;

    let _off = a.switched_off().await;

    c.nudges.announce(Nudge::Devices);

    c.values_saying(&docs, Some(&[("Authorization", "Bearer seton-a")]))
        .await;
}

/// The values route answers for any declaration this device holds a live
/// record of — a copy it fetched included — nothing where it holds no values,
/// and `404` for a uuid it holds no live record of.
#[tokio::test]
async fn the_values_route_answers_from_whoever_holds_them() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    let c = Verkstead::answering(C).await;
    linked(&a, &b).await;
    linked(&b, &c).await;
    let _b_holding = b.holding();

    a.declares_headed(
        &[
            (
                None,
                "docs",
                DOCS_URL,
                &[("Authorization", Some("Bearer seton-a"))],
            ),
            (None, "tracker", "https://tracker.example.com/mcp", &[]),
        ],
        &[],
    )
    .await;
    let servers = b.servers_saying(|servers| servers.len() == 2).await;
    let id = |name: &str| {
        servers
            .iter()
            .find(|(_, named)| named == name)
            .unwrap()
            .0
            .clone()
    };
    b.values_saying(&id("docs"), Some(&[("Authorization", "Bearer seton-a")]))
        .await;

    let cluster = &c.cluster;
    let asked = |id: String| async move {
        replicating::mcp_servers::values_at(Some(cluster), B, &id).await
    };

    assert_eq!(
        asked(id("docs"))
            .await
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        [("Authorization".to_owned(), "Bearer seton-a".to_owned())],
        "B's copy"
    );
    assert!(asked(id("tracker")).await.unwrap().is_empty(), "none held");
    let refused = asked("no-such-uuid".to_owned()).await.unwrap_err();
    assert!(refused.saying.contains("404"), "{}", refused.saying);
}

const PLUGIN: &str = "0b6f6b7e-5c3a-4d0e-9a51-2f7d8c1e4a90";

/// A plugin installed from a directory on A is listed on B greyed, naming A,
/// and loaded on neither but A; unticked on B, it reads disabled on A.
#[tokio::test]
async fn a_local_plugin_is_listed_on_another_device_as_the_ones_it_is_on() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    let path = a.installs_plugin(PLUGIN, "GitLab").await;

    let on_a = a.plugins_saying(|view| !view.installed.is_empty()).await;
    assert_eq!(on_a.installed[0].elsewhere, None);

    let on_b = b
        .plugins_saying(|view| view.installed.iter().any(|row| row.uuid == PLUGIN))
        .await;
    let row = &on_b.installed[0];
    assert_eq!(row.name, "GitLab");
    assert_eq!(row.version, "1.4.0");
    assert_eq!(row.provides, ["forge"]);
    assert_eq!(row.source, PluginSource::Local { path });
    assert_eq!(row.elsewhere.as_deref(), Some(A_MACHINE));
    assert_eq!(row.trouble, None, "nothing of it is loaded on B");

    let (status, said) = pressing(
        &b.workbench,
        &format!("/api/ui/plugins/{PLUGIN}/enabled"),
        Some(&serde_json::json!({ "enabled": false }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");

    a.plugins_saying(|view| view.installed.iter().any(|row| !row.enabled))
        .await;
}

/// An installer's own language is one tick on every device whose
/// `config.yaml` has its entry, and no row at all on a device whose file
/// does not: unticked on A, B draws no row while it lacks the entry — the
/// record there all the same — and draws it unticked once its file has it,
/// its sessions reading it off.
#[tokio::test]
async fn an_installers_language_is_one_tick_on_every_device_with_its_entry() {
    use verkstead_server::replicating::plugins::Plugins;
    use verkstead_store::replicated;

    const ZIG: &str = "languages:\n  zig:\n    label: Zig\n    env:\n      \
                       ZIG_GLOBAL_CACHE_DIR: \"{cache}/zig\"\n";

    let with_zig = tempfile::tempdir().unwrap();
    std::fs::write(with_zig.path().join("config.yaml"), ZIG).unwrap();
    let a = Verkstead::standing(A, with_zig).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    let on_a = a
        .plugins_saying(|view| {
            view.installed
                .iter()
                .any(|row| row.source == PluginSource::Config)
        })
        .await;
    let zig = on_a.installed[0].clone();
    assert_eq!((zig.name.as_str(), zig.enabled), ("Zig", true));

    let (status, said) = pressing(
        &a.workbench,
        &format!("/api/ui/plugins/{}/enabled", zig.uuid),
        Some(&serde_json::json!({ "enabled": false }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");

    // The record reaches B, which draws no row for it.
    tokio::time::timeout(WAITING, async {
        loop {
            let records = replicated::live_records::<Plugins>(&b.pool).await.unwrap();
            if records
                .iter()
                .any(|record| record.uuid == zig.uuid && !record.fields.enabled)
            {
                break;
            }
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("A's untick reached B");
    let on_b = b.plugins_saying(|_| true).await;
    assert!(
        on_b.installed.iter().all(|row| row.uuid != zig.uuid),
        "B's file has no zig entry: {on_b:#?}",
    );

    // Its file given the entry, B draws the one tick, unticked.
    std::fs::write(b.dir.path().join("config.yaml"), ZIG).unwrap();
    b.plugins_saying(|view| {
        view.installed
            .iter()
            .any(|row| row.uuid == zig.uuid && !row.enabled)
    })
    .await;
    let settings = Settings::in_data_dir(b.dir.path());
    replicating::plugins::held(&b.pool, &settings)
        .await
        .unwrap();
    assert!(
        !verkstead_server::languages::configured(&settings.config())
            .get("zig")
            .unwrap()
            .enabled(),
        "and B's sessions get no zig",
    );

    // Ticked on B, A reads it on.
    let (status, said) = pressing(
        &b.workbench,
        &format!("/api/ui/plugins/{}/enabled", zig.uuid),
        Some(&serde_json::json!({ "enabled": true }).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    a.plugins_saying(|view| {
        view.installed
            .iter()
            .any(|row| row.uuid == zig.uuid && row.enabled)
    })
    .await;
}

/// One git command in `dir`, answering what it printed.
fn git_in(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Ada Lovelace",
            "-c",
            "user.email=ada@example.com",
        ])
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("git should be on the PATH for these tests");
    assert!(
        output.status.success(),
        "git {args:?} failed in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&output.stderr),
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// A plugin installed from git on A is listed on B, and B clones it for itself
/// at the revision A pinned: loaded on both, and greyed on neither. Removed on
/// A, it goes from B too, and B deletes its clone; installed on A again, it
/// comes back on B, which clones it afresh.
#[tokio::test]
async fn a_git_plugin_is_cloned_by_another_device_at_the_pinned_revision() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    let sources = tempfile::tempdir().unwrap();
    let origin = sources.path().join("gitlab");
    std::fs::create_dir_all(&origin).unwrap();
    std::fs::write(
        origin.join("plugin.yaml"),
        format!(
            "uuid: {PLUGIN}\nname: GitLab\nauthor:\n  name: Ada Lovelace\n  email: \
             ada@example.com\nversion: 1.4.0\ninterface: 1\nprovides:\n  - category: forge\n    hosts: [gitlab.com]\n    noun: merge request\n    \
             credential:\n      username: oauth2\n"
        ),
    )
    .unwrap();
    git_in(&origin, &["init", "--quiet"]);
    git_in(&origin, &["add", "plugin.yaml"]);
    git_in(&origin, &["commit", "--quiet", "-m", "the manifest"]);
    let revision = git_in(&origin, &["rev-parse", "HEAD"]);
    let path = origin.to_string_lossy().replace('\\', "/");
    let url = match path.starts_with('/') {
        true => format!("file://{path}"),
        false => format!("file:///{path}"),
    };

    a.installs_plugin_from(&url).await;

    let on_b = b
        .plugins_saying(|view| view.installed.iter().any(|row| row.uuid == PLUGIN))
        .await;
    let row = &on_b.installed[0];
    assert_eq!(row.name, "GitLab");
    assert_eq!(
        row.source,
        PluginSource::Git {
            url: url.clone(),
            revision: revision.clone()
        }
    );
    assert_eq!(row.elsewhere, None, "a git plugin is every device's");

    let checkout = b.dir.path().join("plugins").join(PLUGIN);
    let cloned = tokio::time::timeout(WAITING, async {
        loop {
            if checkout.join("plugin.yaml").is_file() {
                return git_in(&checkout, &["rev-parse", "HEAD"]);
            }
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B cloned the plugin");
    assert_eq!(cloned, revision);

    let on_b = b
        .plugins_saying(|view| view.installed.iter().all(|row| row.trouble.is_none()))
        .await;
    assert!(on_b.installed[0].enabled);

    // Removed on A, it goes from B's page, and B deletes its own clone.
    let (status, said) = pressing(
        &a.workbench,
        &format!("/api/ui/plugins/{PLUGIN}/remove"),
        Some("{}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert!(!a.dir.path().join("plugins").join(PLUGIN).exists());

    b.plugins_saying(|view| view.installed.is_empty()).await;
    tokio::time::timeout(WAITING, async {
        while checkout.exists() {
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B deleted its clone");

    // Installed on A again under the same uuid, it is B's again too.
    a.installs_plugin_from(&url).await;

    b.plugins_saying(|view| view.installed.iter().any(|row| row.uuid == PLUGIN))
        .await;
    tokio::time::timeout(WAITING, async {
        while !checkout.join("plugin.yaml").is_file() {
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B cloned it again");
}

/// A plugin's settings saved in its pane on A are read in its pane on B: a
/// text field off the record, and a secret through the digest-and-fetch path
/// into B's own `secrets.yaml`, which B's pane says is set without saying it.
#[tokio::test]
async fn a_plugins_settings_saved_on_one_device_are_read_on_the_other() {
    let a = Verkstead::answering(A).await;
    let b = Verkstead::answering(B).await;
    linked(&a, &b).await;
    let _a_holding = a.holding();
    let _b_holding = b.holding();

    let at = a.dir.path().join("plugin");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(
        at.join("plugin.yaml"),
        format!(
            "uuid: {PLUGIN}\nname: GitLab\nauthor:\n  name: Ada Lovelace\n  email: \
             ada@example.com\nversion: 1.4.0\ninterface: 1\nsettings:\n  - key: host\n    \
             label: Host\n    kind: text\n  - key: token\n    label: Token\n    kind: secret\n"
        ),
    )
    .unwrap();
    a.installs_plugin_from(at.to_str().unwrap()).await;

    let settings = format!("/api/ui/plugins/{PLUGIN}/settings");
    let (status, said) = pressing(
        &a.workbench,
        &settings,
        Some(
            &serde_json::json!({ "fields": [
                { "key": "host", "value": { "kind": "Text", "value": "gitlab.example.com" } },
                { "key": "token", "value": { "kind": "Secret", "value": "glpat-seton-a" } },
            ] })
            .to_string(),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{said}");

    b.plugins_saying(|view| view.installed.iter().any(|row| row.uuid == PLUGIN))
        .await;
    let read = tokio::time::timeout(WAITING, async {
        loop {
            let pane: PluginSettingsView = reading(&b.workbench, &settings).await;
            let host = pane.fields.iter().any(|field| {
                field.value
                    == PluginFieldValue::Text {
                        value: "gitlab.example.com".to_owned(),
                    }
            });
            let token = pane
                .fields
                .iter()
                .any(|field| field.value == PluginFieldValue::Secret { set: true });
            if host && token {
                return pane;
            }
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B's pane reads what A saved");
    assert!(!format!("{read:?}").contains("glpat-seton-a"));

    tokio::time::timeout(WAITING, async {
        loop {
            let copy = b
                .settings()
                .secrets()
                .plugin_secrets_of(PLUGIN)
                .and_then(|secrets| secrets.get("token").cloned());
            if copy.as_deref() == Some("glpat-seton-a") {
                return;
            }
            tokio::time::sleep(LOOKING).await;
        }
    })
    .await
    .expect("B fetched its own copy of the secret");
}

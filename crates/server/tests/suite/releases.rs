//! Which release of a harness is on this machine, read off the harness at a
//! press: the opencode 1.x refused by name, the 2.x let through, and the
//! release on the session's record.
//!
//! Proved against a shell script standing where `opencode` goes, printing what
//! one line or the other really prints — opencode 1.19.6 prints `1.19.6` and
//! opencode 2.3.0 prints `opencode v2.3.0`, both on standard output with an
//! exit of 0 — and counting how many times it was asked. The version it
//! answers with is a file beside it, so one workbench can be upgraded under
//! Verkstead's feet the way a real install is.
//!
//! The harness is stood where every type's binary goes as a **path**, which is
//! what makes the probe reach it: a `--version` is run out here rather than in
//! a sandbox, on the program the session will run — see `Agents::harness_program`.

#![cfg(target_os = "linux")]

use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use sqlx::SqlitePool;
use tower::ServiceExt;
use verkstead_render::{AgentType, Broken, GrillingStarted, ProfileEntry, ProfileTrouble};

use crate::processes;
use verkstead_server::attachments::Attachments;
use verkstead_server::build_cache::BuildCache;
use verkstead_server::handoffs::Handoffs;
use verkstead_server::platform::Platform;
use verkstead_server::sandbox::{Executable, Homes, Reachable, SandboxConfig};
use verkstead_server::settings::Settings;
use verkstead_server::skills::Skills;
use verkstead_server::{Agents, open_database, router_running_sessions, store};

/// Where the server would be listening. Nothing here dials it.
const LISTENING: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 8422);

/// What opencode 1.19.6 — the last of the 1.x line — prints for `--version`,
/// read off the real binary.
const OPENCODE_1: &str = "1.19.6";

/// And what opencode 2.3.0 prints, read off the real binary: the harness's own
/// name and a `v` in front of the version, which the 1.x line has not got.
const OPENCODE_2: &str = "opencode v2.3.0";

struct Workbench {
    app: Router,
    pool: SqlitePool,
    dir: tempfile::TempDir,
    accounts: tempfile::TempDir,
    _home: tempfile::TempDir,
}

impl Workbench {
    /// A workbench whose `opencode` answers `--version` with `version`.
    async fn saying(version: &str) -> Workbench {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let accounts = tempfile::tempdir().unwrap();
        let pool = open_database(&dir.path().join("verkstead.db"))
            .await
            .unwrap();

        let stand_in = stand_in(accounts.path(), version);

        let agents = Agents::running(
            vec![stand_in.to_string_lossy().into_owned()],
            Homes::on(Platform::HERE, home.path().to_owned(), dir.path()),
            Reachable::at(LISTENING),
            SandboxConfig::default(),
            BuildCache::none(),
            Skills::installed(Platform::HERE, dir.path()).expect("this binary carries skills"),
            Executable::of_the_server(dir.path()),
            Handoffs::under(dir.path()),
            Attachments::under(dir.path()),
            Settings::in_data_dir(dir.path()),
        );

        // Who a branch Verkstead cuts is committed by, which a press that
        // starts work is refused without.
        std::fs::write(
            dir.path().join("config.yaml"),
            "authors:\n  - id: work\n    name: Verkstead Test\n    email: test@verkstead.invalid\n",
        )
        .unwrap();

        let app = router_running_sessions(
            pool.clone(),
            dir.path().to_owned(),
            agents,
            verkstead_server::stand_in::Forge::unanswerable(),
        );

        Workbench {
            app,
            pool,
            dir,
            accounts,
            _home: home,
        }
    }

    /// What the stand-in answers `--version` with from now on, which is how an
    /// install updated between two presses is stood.
    fn upgraded_to(&self, version: &str) {
        std::fs::write(self.accounts.path().join("version"), format!("{version}\n")).unwrap();
    }

    /// How many times the stand-in has been asked which release it is.
    fn asked(&self) -> usize {
        std::fs::read_to_string(self.accounts.path().join("asked"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    /// An OpenCode Profile saved the way the form saves one, over a home with
    /// the two directories opencode keeps an account in.
    async fn opencode_profile(&self, name: &str) -> String {
        let home = self.accounts.path().join(name);
        std::fs::create_dir_all(home.join(".config/opencode")).unwrap();
        std::fs::create_dir_all(home.join(".local/share/opencode")).unwrap();

        let saved = self
            .press(
                "/api/ui/profiles",
                serde_json::json!({
                    "name": name,
                    "account": { "agent_type": "OpenCode", "paths": { "home": home } },
                    "models": ["opencode/big-pickle"],
                }),
            )
            .await;

        assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);

        store::profiles(&self.pool)
            .await
            .unwrap()
            .into_iter()
            .find(|profile| profile.name.as_deref() == Some(name))
            .expect("the Profile was saved")
            .id
    }

    /// A draft Investigate on a fresh repository, run under `profile`, with
    /// everything settled.
    async fn investigation_under(&self, profile: &str) -> i64 {
        let repo = self.accounts.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();

        for args in [
            &["init", "--initial-branch", "main"][..],
            &["config", "user.email", "test@verkstead.invalid"],
            &["config", "user.name", "Verkstead Test"],
            &["commit", "--allow-empty", "-m", "first"],
        ] {
            let ran = std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap();
            assert!(ran.status.success(), "git {args:?}");
        }

        let (status, said) = self
            .press("/api/ui/repos", serde_json::json!({ "path": repo }))
            .await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let repo_id = store::registered_repos(&self.pool).await.unwrap()[0].id;

        let (status, said) = self
            .press(
                "/api/ui/conversations",
                serde_json::json!({ "repo_id": repo_id }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let started: serde_json::Value = serde_json::from_str(&said).unwrap();
        let id = started["Started"]["id"].as_i64().expect("{said}");

        for (path, body) in [
            (
                "pairings/implementation",
                serde_json::json!({
                    "pairing": { "profile_id": profile, "model": "opencode/big-pickle" },
                }),
            ),
            (
                "process",
                serde_json::json!({ "process": processes::investigate() }),
            ),
            (
                "brief",
                serde_json::json!({ "markdown": "Find out why it is slow." }),
            ),
        ] {
            let (status, said) = self
                .press(&format!("/api/ui/conversations/{id}/{path}"), body)
                .await;
            assert_eq!(status, StatusCode::OK, "{path}: {said}");
        }

        id
    }

    /// Press the start of `conversation`, and hand back what it answered.
    async fn pressed(&self, conversation: i64) -> GrillingStarted {
        let (status, said) = self
            .press(
                &format!("/api/ui/conversations/{conversation}/grill"),
                serde_json::json!({}),
            )
            .await;

        assert_eq!(status, StatusCode::OK, "{said}");
        serde_json::from_str(&said).unwrap()
    }

    /// Why the Profile's row says it cannot be run under, if it does.
    async fn broken(&self, profile: &str) -> Option<Broken> {
        let answered = self
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/ui/profiles")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let bytes = answered.into_body().collect().await.unwrap().to_bytes();
        let rows: Vec<ProfileEntry> = serde_json::from_slice(&bytes).unwrap();

        rows.into_iter()
            .find(|row| row.id == profile)
            .expect("the Profile is on the list")
            .broken
    }

    /// What the newest session on `conversation`'s Timeline was launched
    /// under, once there is one.
    async fn ran_under(&self, conversation: i64) -> Option<store::RanUnder> {
        for _ in 0..200 {
            let found = store::timeline(&self.pool, conversation)
                .await
                .unwrap()
                .into_iter()
                .rev()
                .find_map(|on| match on.event {
                    store::Event::AgentOutput(_, ran) => Some(ran),
                    _ => None,
                });

            if let Some(ran) = found {
                return ran;
            }

            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        panic!("no session was ever written into the Timeline of {conversation}");
    }

    async fn press(&self, path: &str, body: serde_json::Value) -> (StatusCode, String) {
        let answered = self
            .app
            .clone()
            .oneshot(
                Request::post(path)
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();

        let status = answered.status();
        let bytes = answered.into_body().collect().await.unwrap().to_bytes();

        (status, String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// An `opencode` of the test's own, under `at`.
///
/// `--version` prints whatever `at/version` holds and notes that it was asked
/// in `at/asked`, a line a time. Anything else is the session itself, which
/// prints a line and exits: what a launch has to get as far as here is the
/// Event, and what a session does once it is running is `sessions.rs`'s.
fn stand_in(at: &Path, version: &str) -> PathBuf {
    let script = at.join("opencode");

    std::fs::write(at.join("version"), format!("{version}\n")).unwrap();
    std::fs::write(
        &script,
        format!(
            r#"#!/bin/sh
if [ "$1" = "--version" ]; then
  echo asked >> '{at}/asked'
  cat '{at}/version'
  exit 0
fi
echo "the stand-in was asked $*"
"#,
            at = at.display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    script
}

/// A press under a Profile whose `opencode` is a 1.x is refused naming it,
/// before anything is started — and the Profile's own row says the same thing,
/// so the refusal and the row are one sentence.
#[tokio::test]
async fn a_press_under_a_1x_opencode_is_refused_by_name() {
    let workbench = Workbench::saying(OPENCODE_1).await;
    let profile = workbench.opencode_profile("work").await;
    let conversation = workbench.investigation_under(&profile).await;

    assert_eq!(
        workbench.broken(&profile).await,
        None,
        "nothing has asked yet, so nothing reads as wrong",
    );

    assert_eq!(
        workbench.pressed(conversation).await,
        GrillingStarted::ProfileBroken(ProfileTrouble {
            broken: Broken::HarnessTooOld,
            agent_type: AgentType::OPENCODE,
        }),
    );
    assert_eq!(
        workbench.broken(&profile).await,
        Some(Broken::HarnessTooOld)
    );

    let refused = store::load_conversation(&workbench.pool, conversation)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(refused.state, store::State::DRAFT, "nothing was started");
    assert_eq!(refused.worktree, None, "and nothing was checked out");
}

/// And an install updated between two presses is a press that goes through:
/// the reading is remembered from the press that asked, and the next press
/// asks again rather than standing on it.
#[tokio::test]
async fn an_install_updated_between_presses_is_let_through() {
    let workbench = Workbench::saying(OPENCODE_1).await;
    let profile = workbench.opencode_profile("work").await;
    let conversation = workbench.investigation_under(&profile).await;

    assert!(matches!(
        workbench.pressed(conversation).await,
        GrillingStarted::ProfileBroken(_)
    ));

    workbench.upgraded_to(OPENCODE_2);

    assert_eq!(
        workbench.pressed(conversation).await,
        GrillingStarted::Started,
    );
    assert_eq!(
        workbench.broken(&profile).await,
        None,
        "and the row says so too",
    );
}

/// A 2.x install is a press that goes ahead untouched, the release is read
/// once for the press rather than once a read, and the session's record names
/// it.
#[tokio::test]
async fn a_2x_opencode_starts_and_its_release_goes_on_the_record() {
    let workbench = Workbench::saying(OPENCODE_2).await;
    let profile = workbench.opencode_profile("work").await;
    let conversation = workbench.investigation_under(&profile).await;

    assert_eq!(workbench.asked(), 0, "nothing has asked before a press");

    assert_eq!(
        workbench.pressed(conversation).await,
        GrillingStarted::Started,
    );
    assert_eq!(workbench.broken(&profile).await, None);

    let ran = workbench
        .ran_under(conversation)
        .await
        .expect("the session's Event says what it ran under");

    assert_eq!(
        ran.agent_type,
        Some(store::AgentType::OPENCODE),
        "which harness ran it",
    );
    assert_eq!(
        ran.release.as_deref(),
        Some("2.3.0"),
        "and which release of it, as the harness printed it with its own name \
         and the `v` taken off",
    );

    // One run for the press, and none for the reads of the Profile list and
    // the Timeline either side of it — the launch reads what the press put
    // down rather than asking again.
    assert_eq!(workbench.asked(), 1);

    // Nothing of the probe lands in the account or in the server's own home:
    // it is run against a home of Verkstead's own under the Data Directory.
    let probes = workbench.dir.path().join("probes");
    assert!(
        probes.is_dir(),
        "the probe home was made under the Data Directory"
    );
}

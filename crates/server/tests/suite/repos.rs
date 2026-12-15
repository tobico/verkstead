//! Registering a Repo over the viewer's namespace: what gets on the list, what
//! is refused before it can, and what taking one off the registry does to the
//! list it was on.
//!
//! And making one, which is the other way a Repo arrives: a directory, a
//! repository on `main` with a first commit by the configured author, and the
//! same registration at the end of it — with five refusals of its own, every one
//! of them leaving nothing on the registry.
//!
//! A create may reach GitHub as well, and that half is asked of a script
//! standing where `gh` goes, for the reason the rest of Verkstead's GitHub is:
//! what there is to prove is that a process was run with the right arguments, in
//! the right directory and as the right token, and asking the real GitHub would
//! be a test that needed a network and somebody's account. It is the one thing
//! here that can fail without the create failing.
//!
//! Every refusal here is asked of the *server*, through the endpoint, rather
//! than of the checks underneath it: a browser that skipped the form, or a
//! `curl` that never saw one, meets the same answers.
//!
//! And which Author each Repo is recorded as (ADR-0025): the one Author
//! configured, silently, at registering and at a create; nobody where there is
//! no Author or more than one, which the view says is still to be picked; the
//! Author it had, for a Repo registered again; and, at the first start of an
//! installation from before the list, the Author its one git author became.
//!
//! Where a repository *is* is not one of the refusals. Anywhere the server can
//! read is somewhere a Repo can be registered from, whatever the installation
//! was started with.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde::de::DeserializeOwned;
use sqlx::SqlitePool;
use tower::ServiceExt;
use verkstead_render::{
    AuthorRemoved, Cloned, Created, PointingRepo, Registered, RepoEntry, RepoRemoved, RepoView,
    Repointed,
};
use verkstead_server::settings::{Author, Recorded, Settings};
use verkstead_server::stand_in::{Asking, Forge, GitHub, Said};
use verkstead_server::{open_database, router_asking_github, router_keeping, store};

use crate::fixture_repositories::repository;

/// The device every Conversation started here is ranked by, named the way a
/// cluster names one (ADR-0020, *Ranks*).
const THIS_DEVICE: &str = "aa00bb11cc22dd33ee44ff5566778899";

/// A router, plus the Data Directory holding its database alive.
async fn workbench() -> (tempfile::TempDir, Router) {
    let (dir, _pool, app) = workbench_and_pool().await;

    (dir, app)
}

/// The same, with the pool beside it — for the tests that put Conversations on
/// a Repo, which is the one thing they need that this namespace has no endpoint
/// for.
async fn workbench_and_pool() -> (tempfile::TempDir, SqlitePool, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let data_dir = dir.path().to_owned();

    (dir, pool.clone(), router_keeping(pool, data_dir))
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("git should be on the PATH for these tests");

    assert!(status.success(), "git {args:?} failed in {}", dir.display());
}

/// Ask to register a path, and read back what the server made of it.
async fn register(app: &Router, path: &Path) -> Registered {
    post(app, "/api/ui/repos", &serde_json::json!({ "path": path })).await
}

/// The Repo a registration that landed hands back — and the assertion that it
/// landed, which is the same thing: an outcome that carries a Repo is one that
/// left a Repo registered.
#[track_caller]
fn added(outcome: Registered) -> RepoEntry {
    match outcome {
        Registered::Added(repo) => repo,
        refused => panic!("the registration was refused: {refused:?}"),
    }
}

/// And the Repo a path already registered hands back, which is the same Repo the
/// first registration made.
#[track_caller]
fn already(outcome: Registered) -> RepoEntry {
    match outcome {
        Registered::AlreadyRegistered(repo) => repo,
        other => panic!("the path was not already registered: {other:?}"),
    }
}

/// The same, for a path that is not one the filesystem can hand back — a string
/// typed into the form.
async fn register_text(app: &Router, path: &str) -> Registered {
    post(app, "/api/ui/repos", &serde_json::json!({ "path": path })).await
}

async fn listed(app: &Router) -> Vec<RepoEntry> {
    get(app, "/api/ui/repos").await
}

/// The branches of one registered Repo, which is what the base dropdown offers.
async fn branches(app: &Router, id: i64) -> Vec<String> {
    get(app, &format!("/api/ui/repos/{id}/branches")).await
}

/// Ask for one to be taken off the registry, and read back what the server made
/// of that.
async fn remove(app: &Router, id: i64) -> RepoRemoved {
    post(
        app,
        &format!("/api/ui/repos/{id}/remove"),
        &serde_json::Value::Null,
    )
    .await
}

async fn get<T: DeserializeOwned>(app: &Router, path: &str) -> T {
    let (status, body) = fetch(
        app,
        Request::builder().uri(path).body(Body::empty()).unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "GET {path} failed: {body}");
    read(&body)
}

async fn post<T: DeserializeOwned>(app: &Router, path: &str, body: &serde_json::Value) -> T {
    let (status, body) = fetch(
        app,
        Request::builder()
            .method("POST")
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(body).unwrap()))
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "POST {path} failed: {body}");
    read(&body)
}

async fn fetch(app: &Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn read<T: DeserializeOwned>(body: &str) -> T {
    serde_json::from_str(body).unwrap_or_else(|err| panic!("reading {body:?}: {err}"))
}

#[tokio::test]
async fn a_repository_registers_and_appears_on_the_list() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    let registered = added(register(&app, &repo).await);

    let repos = listed(&app).await;
    assert_eq!(repos.len(), 1);
    assert_eq!(repos[0].name, "verkstead");
    assert_eq!(
        repos[0].path,
        repo.canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(repos[0].default_branch, "main");

    // And the registration hands back that same row rather than an outcome the
    // caller has to go looking for the Repo behind — the path it recorded is
    // the resolved one, which is not the one that was typed.
    assert_eq!(registered, repos[0]);
}

/// A Repo's Forge is its remote's host, read as the list is drawn: on a host
/// no enabled Forge declares it is on none; the host added to GitHub's
/// *Other hosts* puts it on GitHub; GitHub unticked puts it on none again.
/// And a Repo on github.com reads as on GitHub throughout the first two.
#[tokio::test]
async fn a_repos_forge_is_read_off_its_remote_against_the_enabled_forges() {
    use verkstead_render::{ForgeCapability, ForgeMatch};
    use verkstead_server::plugins::built_in::GITHUB;

    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let hosted = repository(src.path().join("hosted"));
    git(
        &hosted,
        &[
            "remote",
            "add",
            "origin",
            "git@git.example.invalid:tobico/hosted.git",
        ],
    );
    let on_github = repository(src.path().join("verkstead"));
    git(
        &on_github,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/tobico/verkstead.git",
        ],
    );
    added(register(&app, &hosted).await);
    added(register(&app, &on_github).await);

    let forges = |repos: Vec<RepoEntry>| -> Vec<(String, Option<ForgeMatch>)> {
        repos
            .into_iter()
            .map(|repo| (repo.name, repo.forge.map(|forge| forge.on)))
            .collect()
    };
    let github = Some(ForgeMatch::On {
        uuid: GITHUB.to_owned(),
        name: "GitHub".to_owned(),
        noun: "pull request".to_owned(),
        capabilities: vec![
            ForgeCapability::Checks,
            ForgeCapability::Review,
            ForgeCapability::Publish,
            ForgeCapability::Stacks,
            ForgeCapability::Create,
        ],
    });
    let none = Some(ForgeMatch::Unmatched {
        host: Some("git.example.invalid".to_owned()),
    });

    assert_eq!(
        forges(listed(&app).await),
        [
            ("hosted".to_owned(), none.clone()),
            ("verkstead".to_owned(), github.clone()),
        ]
    );

    // And the URL the match was read off comes back beside it, the one reading
    // answering both — see [`verkstead_render::RepoForge::origin`].
    assert_eq!(
        listed(&app)
            .await
            .into_iter()
            .map(|repo| (repo.name, repo.forge.and_then(|forge| forge.origin)))
            .collect::<Vec<_>>(),
        [
            (
                "hosted".to_owned(),
                Some("git@git.example.invalid:tobico/hosted.git".to_owned()),
            ),
            (
                "verkstead".to_owned(),
                Some("https://github.com/tobico/verkstead.git".to_owned()),
            ),
        ]
    );

    let _: serde_json::Value = post(
        &app,
        &format!("/api/ui/plugins/{GITHUB}/settings"),
        &serde_json::json!({ "fields": [
            { "key": "hosts", "value": { "kind": "List", "values": ["Git.Example.Invalid"] } },
        ] }),
    )
    .await;

    assert_eq!(
        forges(listed(&app).await),
        [
            ("hosted".to_owned(), github.clone()),
            ("verkstead".to_owned(), github.clone()),
        ]
    );

    let _: serde_json::Value = post(
        &app,
        &format!("/api/ui/plugins/{GITHUB}/enabled"),
        &serde_json::json!({ "enabled": false }),
    )
    .await;

    assert_eq!(
        forges(listed(&app).await),
        [
            ("hosted".to_owned(), none),
            (
                "verkstead".to_owned(),
                Some(ForgeMatch::Unmatched {
                    host: Some("github.com".to_owned())
                })
            ),
        ]
    );
}

#[tokio::test]
async fn nothing_is_registered_to_begin_with() {
    let (_dir, app) = workbench().await;

    assert!(listed(&app).await.is_empty());
}

/// The boundary is gone: a repository nowhere near anything the server was
/// started with — its own Data Directory included — registers like any other,
/// and what is stored is where it really is.
#[tokio::test]
async fn a_repository_outside_everything_the_server_was_started_with_registers() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;

    let elsewhere = repository(root.path().join("elsewhere"));

    added(register(&app, &elsewhere).await);

    let repos = listed(&app).await;
    assert_eq!(repos.len(), 1);
    assert_eq!(
        repos[0].path,
        elsewhere.canonicalize().unwrap().to_str().unwrap()
    );
}

/// What is registered is the resolved path rather than the one that was typed:
/// a symlink is followed first, so the row names the directory a session will
/// actually stand in.
///
/// Made where a link can be made without asking anybody's permission, which is
/// both Unixes and not Windows. The resolving is the same everywhere — it is
/// `canonicalize` — so what is lost there is the making of the link rather than
/// any of the reasoning.
#[cfg(unix)]
#[tokio::test]
async fn a_repository_reached_through_a_symlink_is_stored_where_it_really_is() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;

    let elsewhere = repository(root.path().join("elsewhere"));
    let link = root.path().join("looks-elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &link).unwrap();

    added(register(&app, &link).await);

    assert_eq!(
        listed(&app).await[0].path,
        elsewhere.canonicalize().unwrap().to_str().unwrap()
    );
}

#[tokio::test]
async fn a_directory_that_is_not_a_git_repository_is_refused() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;

    let plain = src.path().join("notes");
    std::fs::create_dir(&plain).unwrap();

    assert_eq!(register(&app, &plain).await, Registered::NotARepository);
}

/// A directory *in* a repository is not the repository: everything Verkstead
/// later builds hangs off the root, so a subdirectory would put a Conversation's
/// worktree somewhere nobody meant.
#[tokio::test]
async fn a_subdirectory_of_a_repository_is_not_the_repository() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    let inside = repo.join("crates");
    std::fs::create_dir(&inside).unwrap();

    assert_eq!(register(&app, &inside).await, Registered::NotARepository);
}

#[tokio::test]
async fn a_path_with_nothing_at_it_is_refused_as_missing() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;

    assert_eq!(
        register(&app, &src.path().join("never-made")).await,
        Registered::Missing
    );
}

#[tokio::test]
async fn a_relative_path_is_refused_rather_than_resolved() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    repository(src.path().join("verkstead"));

    assert_eq!(
        register_text(&app, "verkstead").await,
        Registered::NotAbsolute
    );
}

#[tokio::test]
async fn a_repo_already_registered_is_refused_however_its_path_is_spelled() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    let first = added(register(&app, &repo).await);

    // The same directory, spelled its way out and back again.
    let roundabout = repo.join("..").join("verkstead");

    // And the same Repo comes back with the refusal, which is what makes it a
    // repository to land a draft on rather than a dead end: a dropdown that
    // registered a path somebody had registered already has the Repo it named.
    assert_eq!(already(register(&app, &roundabout).await), first);

    assert_eq!(listed(&app).await.len(), 1);
}

/// And the answer says where the repository's `origin` is, which is what one
/// machine's registration gives another machine to clone from: **Open repo** on
/// an Annex's draft registers the path on the Keeper and clones on the Annex
/// from this (ADR-0024, *Open repo asks where the repository is*).
///
/// Both outcomes that leave a Repo registered carry it, for the reason they both
/// carry the Repo: a path registered already is the repository somebody named,
/// and the press behind it has the same clone to make.
///
/// **Asked of git rather than stored**, as every other reading of a repository
/// here is, so a remote added after the first registration is on the next
/// answer rather than nowhere — and asked once, the Forge the answer also
/// carries being read off the same URL.
#[tokio::test]
async fn a_registrations_answer_says_where_the_repositorys_origin_is() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("widgets"));

    let origin = |repo: RepoEntry| repo.forge.and_then(|forge| forge.origin);

    // Nothing to clone from, which is every repository `git init` made and
    // nobody has pushed.
    assert_eq!(origin(added(register(&app, &repo).await)), None);

    // Spelled the way git hands it back, which is after whatever `insteadOf` the
    // machine running the test configures: what travels is the URL git would be
    // given to clone, not the one the config file holds.
    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/you/widgets.git",
        ],
    );

    assert_eq!(
        origin(already(register(&app, &repo).await)).as_deref(),
        Some("https://github.com/you/widgets.git")
    );
}

/// The standalone install: no unit, no flags, nothing configured anywhere. It
/// registers a repository like any other, which is what a bare binary being
/// usable out of the box means.
#[tokio::test]
async fn a_server_told_nothing_at_all_registers_all_the_same() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    assert_eq!(listed(&app).await.len(), 1);
}

/// What a Conversation branches from: the remote's idea of the default branch
/// wins over whatever happens to be checked out, because that is what everyone
/// working on the repository means by it.
#[tokio::test]
async fn the_default_branch_is_what_the_remote_calls_it() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    // A remote of its own, pointing back at itself: enough for `origin/HEAD` to
    // exist and name a branch, without a network anywhere.
    git(&repo, &["remote", "add", "origin", repo.to_str().unwrap()]);
    git(&repo, &["fetch", "--quiet", "origin"]);
    git(
        &repo,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    git(&repo, &["checkout", "--quiet", "-b", "some-feature"]);

    added(register(&app, &repo).await);
    assert_eq!(listed(&app).await[0].default_branch, "main");
}

/// A repository with nothing checked out has no branch to work from, and
/// inventing one would put work on a branch nobody chose.
#[tokio::test]
async fn a_repository_with_no_branch_to_call_its_default_is_refused() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    git(&repo, &["checkout", "--quiet", "--detach", "HEAD"]);

    assert_eq!(register(&app, &repo).await, Registered::NoDefaultBranch);
}

/// The list a drafting Conversation picks what it comes off out of: every
/// branch the repository has, local and remote-tracking both.
///
/// `origin/HEAD` is left out of it. It is a symbolic ref — another name for a
/// branch that is already on the list — and offering it twice would be offering
/// a choice that is not one.
#[tokio::test]
async fn a_repos_branches_are_the_local_and_remote_tracking_ones() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    git(&repo, &["branch", "release"]);
    git(&repo, &["remote", "add", "origin", repo.to_str().unwrap()]);
    git(&repo, &["fetch", "--quiet", "origin"]);
    git(
        &repo,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );

    added(register(&app, &repo).await);
    let id = listed(&app).await[0].id;

    assert_eq!(
        branches(&app, id).await,
        vec![
            "main".to_owned(),
            "release".to_owned(),
            "origin/main".to_owned(),
            "origin/release".to_owned(),
        ],
        "the locals first, then what the remote is carrying",
    );
}

/// A Repo that is not registered has no branches to read, and saying so is a
/// refusal rather than an empty list: an empty list is a repository with
/// nothing on it, which is a different thing to be told.
#[tokio::test]
async fn the_branches_of_a_repo_that_is_not_there_are_refused() {
    let (_dir, app) = workbench().await;

    for asked in ["404", "not-a-number"] {
        let (status, _) = fetch(
            &app,
            Request::builder()
                .uri(format!("/api/ui/repos/{asked}/branches"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND, "asking about {asked}");
    }
}

/// A Repo taken off the registry is off every list that offers Repos for new
/// work — this one, the compose page's Repo dropdown behind it, and the
/// roadmaps there are to adopt, all of which are the same read.
#[tokio::test]
async fn a_removed_repo_is_off_the_list() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    let id = listed(&app).await[0].id;

    assert_eq!(remove(&app, id).await, RepoRemoved::Removed);
    assert!(listed(&app).await.is_empty());

    // And the roadmap notice, which is a read of its own over the same list.
    let waiting: Vec<serde_json::Value> = get(&app, "/api/ui/abandoned-roadmaps").await;
    assert!(waiting.is_empty(), "an unregistered Repo offers nothing");
}

/// Work still going on in a repository is the reason to keep it registered, so
/// the removal is refused with the reason the pane says out loud — and the Repo
/// is where it was.
#[tokio::test]
async fn a_repo_with_live_work_on_it_is_refused() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, pool, app) = workbench_and_pool().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    let id = listed(&app).await[0].id;

    let going = store::start_conversation(&pool, id, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(remove(&app, id).await, RepoRemoved::InUse);
    assert_eq!(listed(&app).await.len(), 1, "nothing was taken away");

    // Closed is over, and what is over is no reason to hold the registration.
    store::set_state(&pool, going, store::State::closed())
        .await
        .unwrap();

    assert_eq!(remove(&app, id).await, RepoRemoved::Removed);
}

/// An id nothing is registered under is a named outcome rather than a status:
/// one already taken away, one that never was, and one that is not a number at
/// all are the same sentence.
#[tokio::test]
async fn there_is_nothing_to_remove_twice() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    let id = listed(&app).await[0].id;

    assert_eq!(remove(&app, id).await, RepoRemoved::Removed);
    assert_eq!(remove(&app, id).await, RepoRemoved::NoSuchRepo);
    assert_eq!(remove(&app, 404).await, RepoRemoved::NoSuchRepo);

    let refused: RepoRemoved = post(
        &app,
        "/api/ui/repos/not-a-number/remove",
        &serde_json::Value::Null,
    )
    .await;
    assert_eq!(refused, RepoRemoved::NoSuchRepo);
}

/// And registering the same repository again brings it back rather than being
/// refused as registered already — which is what makes a removal something the
/// human can undo.
#[tokio::test]
async fn registering_a_removed_repo_again_brings_it_back() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    let id = listed(&app).await[0].id;
    assert_eq!(remove(&app, id).await, RepoRemoved::Removed);

    added(register(&app, &repo).await);

    let back = listed(&app).await;
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].id, id, "the same Repo, under the id it always had");
}

/// Ask for a repository to be made, and read back what the server made of it.
///
/// With the GitHub half left off, which is the create every refusal below is
/// asked of: what those are about is the directory and the commit, and a create
/// that never got as far as one has nothing to push.
async fn create(app: &Router, parent: &Path, name: &str) -> Created {
    post(
        app,
        "/api/ui/repos/new",
        &serde_json::json!({ "parent": parent, "name": name, "github": false }),
    )
    .await
}

/// The same, for a parent that is not one the filesystem can hand back — a path
/// typed into the form.
async fn create_under(app: &Router, parent: &str, name: &str) -> Created {
    post(
        app,
        "/api/ui/repos/new",
        &serde_json::json!({ "parent": parent, "name": name, "github": false }),
    )
    .await
}

/// The Repo a create that landed hands back — and the assertion that it landed,
/// which is the same thing: the one outcome carrying a Repo is the one that
/// left a repository on the disk.
#[track_caller]
fn made(outcome: Created) -> RepoView {
    match outcome {
        Created::Made(repo) => repo,
        refused => panic!("the create was refused: {refused:?}"),
    }
}

/// What git says about `dir`, for the readings a test makes of a repository the
/// server built.
fn git_says(dir: &Path, args: &[&str]) -> String {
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

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A workbench that has been told who to commit as, which a create needs and a
/// registration never does.
///
/// Written into the Data Directory the router was stood up over: the settings
/// files are read at the moment they are wanted, so an author saved after the
/// server came up is the author the next create uses.
async fn workbench_authored() -> (tempfile::TempDir, Router) {
    let (dir, app) = workbench().await;

    author(&dir, "Ada Lovelace", "ada@example.com");

    (dir, app)
}

/// Say who Verkstead commits as, in the file the settings page writes: one
/// Author, keyed `work`.
fn author(dir: &tempfile::TempDir, name: &str, email: &str) {
    std::fs::write(
        dir.path().join("config.yaml"),
        format!("authors:\n  - id: work\n    name: \"{name}\"\n    email: \"{email}\"\n"),
    )
    .unwrap();
}

/// A created repository is one a Conversation can be started on the moment it
/// comes back: `main` is there, it holds a commit, and the commit is by the
/// human the settings page was told about.
#[tokio::test]
async fn a_created_repository_holds_a_first_commit_by_the_configured_author() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;

    let repo = made(create(&app, root.path(), "verkstead").await);

    let path = root.path().join("verkstead");
    assert_eq!(repo.name, "verkstead", "named for the directory it is");
    assert_eq!(repo.path, path.canonicalize().unwrap().to_str().unwrap());
    assert_eq!(repo.default_branch, "main");
    assert_eq!(repo.branches, vec!["main".to_owned()]);

    // One commit, on `main`, holding the README a fresh repository conventionally
    // holds — which is what a Conversation takes its base from.
    assert_eq!(git_says(&path, &["rev-list", "--count", "HEAD"]), "1");
    assert_eq!(
        git_says(&path, &["symbolic-ref", "--short", "HEAD"]),
        "main"
    );
    assert_eq!(
        git_says(&path, &["show", "--name-only", "--format=", "HEAD"]),
        "README.md"
    );
    assert_eq!(
        std::fs::read_to_string(path.join("README.md")).unwrap(),
        "# verkstead\n"
    );

    // By the configured author rather than by whatever this machine's git would
    // have signed it — and said on the command line, so the new repository's own
    // config is left holding nothing about who anybody is.
    assert_eq!(
        git_says(&path, &["log", "-1", "--format=%an <%ae>"]),
        "Ada Lovelace <ada@example.com>"
    );
    assert!(
        git_says(&path, &["config", "--local", "--list"])
            .lines()
            .all(|line| !line.starts_with("user.")),
        "the identity is said to the commit rather than written into the repository",
    );

    // And it is registered, under the directory's own name, like any other Repo.
    let repos = listed(&app).await;
    assert_eq!(repos.len(), 1);
    assert_eq!(repos[0].id, repo.id);
    assert_eq!(repos[0].name, "verkstead");
    assert_eq!(repos[0].path, repo.path);
}

/// A parent with nothing at it, and one that is not a path the server can mean:
/// one sentence, because either way there is no directory for the new one to go
/// in.
#[tokio::test]
async fn a_parent_that_is_not_there_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;

    let nowhere = root.path().join("never-made");
    assert_eq!(
        create(&app, &nowhere, "verkstead").await,
        Created::ParentMissing
    );
    assert_eq!(
        create_under(&app, "src", "verkstead").await,
        Created::ParentMissing
    );

    // A file is not a parent either.
    let file = root.path().join("notes.md");
    std::fs::write(&file, "nothing to see").unwrap();
    assert_eq!(
        create(&app, &file, "verkstead").await,
        Created::ParentMissing
    );

    assert!(listed(&app).await.is_empty(), "nothing was registered");
}

/// A directory of that name in that parent is somebody's, so the create says so
/// and touches neither it nor the registry.
#[tokio::test]
async fn a_directory_that_is_there_already_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;

    let taken = root.path().join("verkstead");
    std::fs::create_dir(&taken).unwrap();
    std::fs::write(taken.join("notes.md"), "somebody's").unwrap();

    assert_eq!(
        create(&app, root.path(), "verkstead").await,
        Created::AlreadyThere
    );

    assert_eq!(
        std::fs::read_to_string(taken.join("notes.md")).unwrap(),
        "somebody's",
        "what was there is what is there",
    );
    assert!(!taken.join(".git").exists(), "nothing was made in it");
    assert!(listed(&app).await.is_empty());

    // A file of that name is the same answer: something is there.
    std::fs::write(root.path().join("notes"), "somebody's").unwrap();
    assert_eq!(
        create(&app, root.path(), "notes").await,
        Created::AlreadyThere
    );
}

/// A name is a name rather than a path: nothing that would climb out of the
/// parent or land somewhere else makes a directory.
#[tokio::test]
async fn a_name_that_is_not_a_name_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;

    for name in ["", "   ", ".", "..", "src/verkstead", "../verkstead"] {
        assert_eq!(
            create(&app, root.path(), name).await,
            Created::BadName,
            "for {name:?}",
        );
    }

    assert!(listed(&app).await.is_empty(), "nothing was registered");
    assert_eq!(
        std::fs::read_dir(root.path()).unwrap().count(),
        0,
        "and nothing was made",
    );
}

/// A repository whose first commit is by nobody is that repository's history, so
/// a Verkstead nobody has told who they are refuses rather than signing it
/// itself.
#[tokio::test]
async fn nothing_is_made_without_an_author() {
    let root = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;

    assert_eq!(
        create(&app, root.path(), "verkstead").await,
        Created::NoAuthor
    );
    assert!(
        !root.path().join("verkstead").exists(),
        "refused before anything was made",
    );
    assert!(listed(&app).await.is_empty());

    // Half an author is no author: git wants both, and the answer is about the
    // settings page rather than about git.
    std::fs::write(
        dir.path().join("config.yaml"),
        "authors:\n  - id: work\n    name: Ada\n",
    )
    .unwrap();
    assert_eq!(
        create(&app, root.path(), "verkstead").await,
        Created::NoAuthor
    );

    // And with both, the same call goes through — which is what says the two
    // refusals above were about the author and nothing else.
    author(&dir, "Ada Lovelace", "ada@example.com");
    made(create(&app, root.path(), "verkstead").await);
}

/// A git that will not do its half is named in git's own words, and what it got
/// half way through is taken back: nothing on the registry, and no directory
/// standing where the human asked for a repository.
///
/// The failure is a configured author git will not take — it strips the
/// disallowed characters and finds nothing left — which is a create that gets as
/// far as the directory and the `git init` and stops at the commit.
#[tokio::test]
async fn a_git_that_will_not_commit_leaves_nothing_behind() {
    let root = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;

    author(&dir, "<", ">");

    let refused = create(&app, root.path(), "verkstead").await;

    let Created::Refused(why) = refused else {
        panic!("the create was not refused: {refused:?}");
    };
    assert!(
        why.contains("disallowed characters"),
        "git's own words rather than Verkstead's: {why}",
    );

    assert!(listed(&app).await.is_empty(), "nothing was registered");
    assert!(
        !root.path().join("verkstead").exists(),
        "the half-made directory was taken back",
    );
}

/// Ask for a repository on GitHub as well as on the disk, which is the tick in
/// the modal.
async fn create_on_github(app: &Router, parent: &Path, name: &str) -> Created {
    post(
        app,
        "/api/ui/repos/new",
        &serde_json::json!({ "parent": parent, "name": name, "github": true }),
    )
    .await
}

/// A workbench with an author configured and a stand-in where GitHub goes,
/// asking as whatever token the Data Directory holds — which is how the served
/// router builds its own: the settings rather than the token, so one saved
/// through the page reaches the next call without a restart.
///
/// `making` is what GitHub says when it is asked to make a repository. The
/// stand-in comes back beside the router, which is where a test reads what it
/// was asked and the token each call carried.
async fn workbench_with_github(making: Said) -> (tempfile::TempDir, Arc<GitHub>, Router) {
    let dir = tempfile::tempdir().unwrap();

    author(&dir, "Ada Lovelace", "ada@example.com");
    std::fs::write(
        dir.path().join("secrets.yaml"),
        "author_tokens:\n  work: ghp_thetokenthatwassaved\n",
    )
    .unwrap();

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();

    let data_dir = dir.path().to_owned();
    let github = GitHub::answering(move |asked| match asked.asking {
        Asking::Making => making.clone(),
        _ => Said::Nothing,
    })
    .await;

    let app = router_asking_github(pool, data_dir, Forge::as_the_author(&github));

    (dir, github, app)
}

/// And the repository it answers with: where it is, and the remote the host is
/// to write as `origin` and push to.
fn made_on_github(clone_url: &Path) -> Said {
    Said::This(
        serde_json::json!({
            "html_url": "https://github.com/ada/widgets",
            "clone_url": clone_url.display().to_string(),
        })
        .to_string(),
    )
}

/// The Repo a create that reached GitHub hands back, which is the same
/// [`Created::Made`] a create with nothing to push hands back: the tick is not a
/// second outcome, it is more of the one create.
#[tokio::test]
async fn a_created_repository_is_private_on_github_with_origin_set_and_main_pushed() {
    let root = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();

    // A bare repository where GitHub's would be, so that the remote the host
    // writes and pushes to is one that really takes it: what comes back then
    // carries the remote-tracking branch, which is the whole claim about
    // `origin`.
    let there = remote.path().join("widgets.git");
    git(remote.path(), &["init", "--bare", "--quiet", "widgets.git"]);

    let (_dir, github, app) = workbench_with_github(made_on_github(&there)).await;

    let repo = made(create_on_github(&app, root.path(), "widgets").await);

    // Private, named as the directory is — one call rather than a remote added
    // by hand with a push behind it, which would be two more ways to leave half
    // a remote behind.
    let making = github.asked_about(Asking::Making);

    assert_eq!(making.len(), 1, "one call to make it: {making:?}");
    assert_eq!(making[0].body, r#"{"name":"widgets","private":true}"#);

    // And as the configured token, read at the moment of the call out of the
    // file the settings page writes.
    assert_eq!(
        making[0].token.as_deref(),
        Some("ghp_thetokenthatwassaved"),
        "the Author's token, set in the component's environment for this call",
    );

    // The Repo comes back with the remote already on it: the push happens
    // before the registration, so what the modal is handed is a repository
    // whose `origin` is there rather than one it would have to re-read to see.
    assert_eq!(
        repo.branches,
        vec!["main".to_owned(), "origin/main".to_owned()]
    );
    assert_eq!(listed(&app).await.len(), 1, "and it is on the registry");
}

/// A create that was not asked for a remote does not go near GitHub at all.
#[tokio::test]
async fn a_create_with_the_tick_off_asks_github_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, github, app) = workbench_with_github(Said::Nothing).await;

    made(create(&app, root.path(), "widgets").await);

    assert!(
        github.asked().is_empty(),
        "GitHub was never asked anything for a create with nothing to push: {:?}",
        github.asked(),
    );
}

/// A create under the second of two Authors asks GitHub with the second's
/// token.
#[tokio::test]
async fn a_create_on_github_under_the_second_author_pushes_with_its_token() {
    let root = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();

    // Somewhere the remote the create writes can really be pushed to, or the
    // create is a repository made without one.
    let there = remote.path().join("widgets.git");
    git(remote.path(), &["init", "--bare", "--quiet", "widgets.git"]);

    let (dir, github, app) = workbench_with_github(made_on_github(&there)).await;
    two_authors(&dir);
    std::fs::write(
        dir.path().join("secrets.yaml"),
        "author_tokens:\n  work: ghp_theworkone\n  personal: ghp_thepersonalone\n",
    )
    .unwrap();

    made(
        post(
            &app,
            "/api/ui/repos/new",
            &serde_json::json!({
                "parent": root.path(),
                "name": "widgets",
                "github": true,
                "author": "personal",
            }),
        )
        .await,
    );

    assert_eq!(
        github
            .asked_about(Asking::Making)
            .first()
            .and_then(|asked| asked.token.clone())
            .as_deref(),
        Some("ghp_thepersonalone"),
    );
}

/// A create asked onto GitHub under an Author with no token is made here and
/// registered, and GitHub is never asked: it would be asked as nobody, and
/// make the repository in an account nobody picked.
#[tokio::test]
async fn a_create_on_github_under_an_author_with_no_token_asks_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (dir, github, app) = workbench_with_github(Said::Nothing).await;
    two_authors(&dir);
    // The work one has a token and the personal one has none.

    let outcome = post(
        &app,
        "/api/ui/repos/new",
        &serde_json::json!({
            "parent": root.path(),
            "name": "widgets",
            "github": true,
            "author": "personal",
        }),
    )
    .await;

    let Created::MadeWithoutRemote { repo, why } = outcome else {
        panic!("the create did not answer with both halves: {outcome:?}");
    };

    assert_eq!(
        why,
        "A. L. has no GitHub token saved, so it wasn't made on GitHub."
    );
    assert!(
        github.asked().is_empty(),
        "GitHub was never asked anything for an Author with nothing to ask as: {:?}",
        github.asked(),
    );
    assert_eq!(repo.author.as_deref(), Some("personal"));
    assert_eq!(listed(&app).await.len(), 1, "and it is on the registry");
}

/// A GitHub failure after the local repository exists is not a failed create.
///
/// The directory, the commit and the registration all stand — what is missing is
/// a remote that can be added afterwards — so the answer carries the Repo *and*
/// what failed rather than choosing between them.
#[tokio::test]
async fn a_github_that_would_not_make_the_repository_leaves_the_local_one_registered() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, _github, app) = workbench_with_github(Said::Refused(
        422,
        "Name already exists on this account".to_owned(),
    ))
    .await;

    let outcome = create_on_github(&app, root.path(), "widgets").await;

    let Created::MadeWithoutRemote { repo, why } = outcome else {
        panic!("the create did not answer with both halves: {outcome:?}");
    };

    // `gh`'s own words, the way a git that would not commit is answered in
    // git's: nothing here could put it better.
    assert!(
        why.contains("Name already exists on this account"),
        "what `gh` said rather than what Verkstead makes of it: {why}",
    );

    // The repository is there, on `main`, with its commit — and registered.
    let path = root.path().join("widgets");
    assert_eq!(repo.path, path.canonicalize().unwrap().to_str().unwrap());
    assert_eq!(
        git_says(&path, &["rev-parse", "--abbrev-ref", "HEAD"]),
        "main"
    );
    assert_eq!(
        listed(&app)
            .await
            .iter()
            .map(|repo| repo.id)
            .collect::<Vec<_>>(),
        vec![repo.id],
        "it is on the registry, so the draft it lands on has somewhere to be",
    );
}

/// And a GitHub that cannot be reached at all is the same shape of answer: the
/// repository is made, and Verkstead says why there is no remote on it.
#[tokio::test]
async fn a_github_that_cannot_be_reached_leaves_the_local_repository_registered_too() {
    let root = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();

    author(&dir, "Ada Lovelace", "ada@example.com");
    // A token to ask as, or there would be nothing to ask for.
    std::fs::write(
        dir.path().join("secrets.yaml"),
        "author_tokens:\n  work: ghp_thetokenthatwassaved\n",
    )
    .unwrap();

    let pool = open_database(&dir.path().join("verkstead.db"))
        .await
        .unwrap();
    let app = router_asking_github(pool, dir.path().to_owned(), Forge::unanswerable());

    let outcome = create_on_github(&app, root.path(), "widgets").await;

    let Created::MadeWithoutRemote { repo, why } = outcome else {
        panic!("the create did not answer with both halves: {outcome:?}");
    };

    assert!(
        why.contains("couldn't be asked"),
        "the sentence that says GitHub was not reached: {why}",
    );
    assert_eq!(listed(&app).await.len(), 1);
    assert_eq!(listed(&app).await[0].id, repo.id);
}

/// Two Authors configured, `work` and `personal`, neither with a display name.
fn two_authors(dir: &tempfile::TempDir) {
    std::fs::write(
        dir.path().join("config.yaml"),
        concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Ada Lovelace\n",
            "    email: ada@work.example\n",
            "  - id: personal\n",
            "    name: A. L.\n",
            "    email: al@home.example\n",
        ),
    )
    .unwrap();
}

/// With one Author configured, a Repo registered is recorded as its with
/// nothing asked — and the list and the registration both say so.
#[tokio::test]
async fn a_repo_registered_with_one_author_is_recorded_as_its() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;
    let repo = repository(src.path().join("verkstead"));

    let registered = added(register(&app, &repo).await);

    assert_eq!(registered.author.as_deref(), Some("work"));
    assert!(!registered.author_unpicked);
    assert_eq!(listed(&app).await, vec![registered]);
}

/// With none configured there is nobody to record, and nothing to pick
/// between either.
#[tokio::test]
async fn a_repo_registered_with_no_author_is_recorded_as_nobody() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    let registered = added(register(&app, &repo).await);

    assert_eq!(registered.author, None);
    assert!(!registered.author_unpicked);
}

/// A Repo registered while there was no Author, with two configured since,
/// has no saying which: nothing is recorded and the view says one is still to
/// be picked.
#[tokio::test]
async fn a_repo_with_no_author_among_two_is_stated_as_unpicked() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    two_authors(&dir);

    let listed = listed(&app).await;
    assert_eq!(listed[0].author, None);
    assert!(listed[0].author_unpicked);
}

/// The same Repo, with the first Author made since and a second added on the
/// Git section, is the first's: the save that adds the second records it as
/// the one it was committing as all along, rather than leaving it to pick.
#[tokio::test]
async fn adding_a_second_author_keeps_a_repo_that_recorded_none_as_the_first() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);

    std::fs::write(
        dir.path().join("config.yaml"),
        "authors:\n  - id: work\n    name: Ada Lovelace\n    email: ada@work.example\n",
    )
    .unwrap();

    // **Add author**, as the Git section sends it: the fields over a uuid the
    // page minted, and every other section as it stands.
    let _: serde_json::Value = post(
        &app,
        "/api/ui/settings",
        &serde_json::json!({
            "git_author": {
                "id": "a1b2c3d4-0000-4000-8000-000000000002",
                "display_name": "Home",
                "name": "A. L.",
                "email": "al@home.example",
            },
            "tokens": [],
            "cleanup": {
                "trim": { "enabled": true, "days": "" },
                "delete": { "enabled": false, "days": "" },
            },
            "at_once": { "roadmap_stages": "", "conversations": "", "stages_side_by_side": false },
            "conflict_resolution": "Merge",
            "share_on_done": false,
            "sandbox_binds": [],
            "session_memory_ceiling": "",
            "ignored_comments": "Keep",
            "mcp_servers": "Keep",
            "instructions": "Keep",
        }),
    )
    .await;

    let listed = listed(&app).await;
    assert_eq!(listed[0].author.as_deref(), Some("work"));
    assert!(!listed[0].author_unpicked);
}

/// Ask to register a path as the Author with the uuid `author`, the way the
/// **Open repo** card asks once there are two to pick between.
async fn register_as(app: &Router, path: &Path, author: &str) -> Registered {
    post(
        app,
        "/api/ui/repos",
        &serde_json::json!({ "path": path, "author": author }),
    )
    .await
}

/// And to make one as the Author with the uuid `author`.
async fn create_as(app: &Router, parent: &Path, name: &str, author: &str) -> Created {
    post(
        app,
        "/api/ui/repos/new",
        &serde_json::json!({ "parent": parent, "name": name, "github": false, "author": author }),
    )
    .await
}

/// With two Authors, a registration that picks one is recorded as the one it
/// picked — the second as readily as the first.
#[tokio::test]
async fn a_repo_registered_among_two_authors_is_recorded_as_the_one_picked() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    let repo = repository(src.path().join("verkstead"));

    let registered = added(register_as(&app, &repo, "personal").await);

    assert_eq!(registered.author.as_deref(), Some("personal"));
    assert!(!registered.author_unpicked);
    assert_eq!(listed(&app).await, vec![registered]);
}

/// With two Authors, a registration that names none is refused by name, and
/// so is one naming a uuid nobody configured — and neither registers anything.
#[tokio::test]
async fn a_registration_among_two_authors_names_one_that_is_configured() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    let repo = repository(src.path().join("verkstead"));

    assert_eq!(register(&app, &repo).await, Registered::AuthorUnpicked);
    assert_eq!(
        register_as(&app, &repo, "nobody-of-that-uuid").await,
        Registered::NoSuchAuthor
    );
    assert!(listed(&app).await.is_empty(), "nothing was registered");
}

/// A uuid nobody configured is refused with one Author too: the one there is
/// stands in only for a registration that named nobody.
#[tokio::test]
async fn a_registration_naming_an_unknown_author_is_refused_with_one_configured() {
    let src = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;
    let repo = repository(src.path().join("verkstead"));

    assert_eq!(
        register_as(&app, &repo, "personal").await,
        Registered::NoSuchAuthor
    );
    assert!(listed(&app).await.is_empty());
}

/// Create repo under the second of two Authors makes its first commit as that
/// Author, and records the Repo as its.
#[tokio::test]
async fn a_repository_created_under_the_second_author_is_its() {
    let root = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);

    let repo = made(create_as(&app, root.path(), "verkstead", "personal").await);

    assert_eq!(
        git_says(
            &root.path().join("verkstead"),
            &["log", "-1", "--format=%an <%ae>"]
        ),
        "A. L. <al@home.example>"
    );
    assert_eq!(repo.author.as_deref(), Some("personal"));
    assert!(!repo.author_unpicked);
}

/// And a create among two that names none, or one nobody configured, is
/// refused by name with nothing made.
#[tokio::test]
async fn a_create_among_two_authors_names_one_that_is_configured() {
    let root = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);

    assert_eq!(
        create(&app, root.path(), "verkstead").await,
        Created::AuthorUnpicked
    );
    assert_eq!(
        create_as(&app, root.path(), "verkstead", "nobody-of-that-uuid").await,
        Created::NoSuchAuthor
    );
    assert!(!root.path().join("verkstead").exists(), "nothing was made");
    assert!(listed(&app).await.is_empty());
}

/// A picked Author lacking an email refuses the create the way a missing git
/// author does.
#[tokio::test]
async fn a_create_under_an_author_with_no_email_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    std::fs::write(
        dir.path().join("config.yaml"),
        concat!(
            "authors:\n",
            "  - id: work\n",
            "    name: Ada Lovelace\n",
            "    email: ada@work.example\n",
            "  - id: personal\n",
            "    name: A. L.\n",
        ),
    )
    .unwrap();

    assert_eq!(
        create_as(&app, root.path(), "verkstead", "personal").await,
        Created::NoAuthor
    );
    assert!(!root.path().join("verkstead").exists());
}

/// A Repo registered under one Author and then a second added is still the
/// first's: adding an Author changes nothing about a Repo already registered.
#[tokio::test]
async fn adding_a_second_author_leaves_a_registered_repo_as_it_was() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench_authored().await;
    let repo = repository(src.path().join("verkstead"));

    added(register(&app, &repo).await);
    two_authors(&dir);

    let listed = listed(&app).await;
    assert_eq!(listed[0].author.as_deref(), Some("work"));
    assert!(!listed[0].author_unpicked);
}

/// Taken away and registered again, a Repo comes back as the Author it had —
/// even where another is the one configured by then.
#[tokio::test]
async fn a_repo_registered_again_keeps_the_author_it_had() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench_authored().await;
    let repo = repository(src.path().join("verkstead"));

    let first = added(register(&app, &repo).await);
    assert_eq!(remove(&app, first.id).await, RepoRemoved::Removed);

    std::fs::write(
        dir.path().join("config.yaml"),
        "authors:\n  - id: personal\n    name: A. L.\n    email: al@home.example\n",
    )
    .unwrap();

    let again = added(register(&app, &repo).await);

    assert_eq!(again.id, first.id);
    assert_eq!(again.author.as_deref(), Some("work"));
}

/// A created repository is registered the way a typed path is, so it is
/// recorded as the one Author too.
#[tokio::test]
async fn a_created_repository_is_recorded_as_the_one_author() {
    let root = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;

    let repo = made(create(&app, root.path(), "verkstead").await);

    assert_eq!(repo.author.as_deref(), Some("work"));
    assert!(!repo.author_unpicked);
}

/// The first start of an installation from before the list makes its one git
/// author an Author, and records every Repo it had registered as that Author.
#[tokio::test]
async fn the_repos_from_before_the_list_are_recorded_as_the_author_the_start_moved() {
    let src = tempfile::tempdir().unwrap();
    let (dir, pool, app) = workbench_and_pool().await;

    // Registered before there was an Author to record — which is what every
    // Repo of such an installation is.
    let first = added(register(&app, &repository(src.path().join("verkstead"))).await);
    let second = added(register(&app, &repository(src.path().join("askance"))).await);
    assert_eq!(first.author, None);

    std::fs::write(
        dir.path().join("config.yaml"),
        "git_author:\n  name: Ada Lovelace\n  email: ada@example.com\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("secrets.yaml"),
        "github_token: ghp_thetoken\n",
    )
    .unwrap();

    let settings = Settings::in_data_dir(dir.path());
    let id = verkstead_server::moving_the_single_author(&settings, &pool)
        .await
        .unwrap()
        .expect("the one git author was moved into the list");

    let listed = listed(&app).await;
    assert_eq!(listed.len(), 2);
    for repo in &listed {
        assert_eq!(repo.author.as_deref(), Some(id.as_str()), "{}", repo.name);
        assert!(!repo.author_unpicked);
    }
    assert!(listed.iter().any(|repo| repo.id == first.id));
    assert!(listed.iter().any(|repo| repo.id == second.id));

    // And the second start moves nothing and records nothing.
    assert_eq!(
        verkstead_server::moving_the_single_author(&settings, &pool)
            .await
            .unwrap(),
        None
    );
}

/// Ask for a Repo to be pointed at the Author with the uuid `author`, as its
/// row on the Repos pane does.
async fn repoint(app: &Router, id: i64, author: &str) -> Repointed {
    post(
        app,
        &format!("/api/ui/repos/{id}/author"),
        &serde_json::json!({ "author": author }),
    )
    .await
}

/// A Repo nothing live is in is pointed at the other Author, and the list reads
/// it as that Author's from then on.
#[tokio::test]
async fn an_idle_repo_is_repointed_to_the_other_author() {
    let src = tempfile::tempdir().unwrap();
    let (dir, pool, app) = workbench_and_pool().await;
    two_authors(&dir);
    let repo = repository(src.path().join("verkstead"));

    let registered = added(register_as(&app, &repo, "work").await);

    // Work that is over is no reason to keep the Author it was done as.
    let over = store::start_conversation(&pool, registered.id, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    store::set_state(&pool, over, store::State::done())
        .await
        .unwrap();

    let Repointed::Repointed(repointed) = repoint(&app, registered.id, "personal").await else {
        panic!("the repoint was refused");
    };

    assert_eq!(repointed.author.as_deref(), Some("personal"));
    assert_eq!(listed(&app).await, vec![repointed]);
}

/// A live Conversation on the Repo refuses the repoint, naming its branch, and
/// so does one holding it as a Companion Repo — and the Author stands.
#[tokio::test]
async fn a_repo_in_live_work_is_refused_a_repoint_naming_the_work() {
    let src = tempfile::tempdir().unwrap();
    let (dir, pool, app) = workbench_and_pool().await;
    two_authors(&dir);

    let own = added(register_as(&app, &repository(src.path().join("verkstead")), "work").await);
    let beside = added(register_as(&app, &repository(src.path().join("askance")), "work").await);

    let going = store::start_conversation(&pool, own.id, "rate-limiting", THIS_DEVICE, None)
        .await
        .unwrap()
        .unwrap();
    store::add_companion(&pool, going, beside.id).await.unwrap();
    store::set_state(&pool, going, store::State::named("grilling"))
        .await
        .unwrap();

    assert_eq!(
        repoint(&app, own.id, "personal").await,
        Repointed::InUse {
            on: vec!["rate-limiting".to_owned()],
            beside: vec![],
        },
    );
    assert_eq!(
        repoint(&app, beside.id, "personal").await,
        Repointed::InUse {
            on: vec![],
            beside: vec!["rate-limiting".to_owned()],
        },
    );
    assert!(
        listed(&app)
            .await
            .iter()
            .all(|repo| repo.author.as_deref() == Some("work")),
        "nothing was repointed",
    );

    store::set_state(&pool, going, store::State::closed())
        .await
        .unwrap();

    assert!(matches!(
        repoint(&app, own.id, "personal").await,
        Repointed::Repointed(_)
    ));
}

/// A uuid nobody configured is refused before anything is asked of the Repo,
/// and an id nothing is registered under is a named outcome too.
#[tokio::test]
async fn a_repoint_names_a_configured_author_and_a_registered_repo() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    let registered =
        added(register_as(&app, &repository(src.path().join("verkstead")), "work").await);

    assert_eq!(
        repoint(&app, registered.id, "nobody").await,
        Repointed::NoSuchAuthor
    );
    assert_eq!(repoint(&app, 404, "personal").await, Repointed::NoSuchRepo);
    assert_eq!(
        post::<Repointed>(
            &app,
            "/api/ui/repos/not-a-number/author",
            &serde_json::json!({ "author": "personal" }),
        )
        .await,
        Repointed::NoSuchRepo
    );
    assert_eq!(listed(&app).await[0].author.as_deref(), Some("work"));
}

/// Ask for the Author with the uuid `id` to be removed, as the Git section's
/// switcher does.
async fn remove_author(app: &Router, id: &str) -> AuthorRemoved {
    post(
        app,
        &format!("/api/ui/authors/{id}/remove"),
        &serde_json::Value::Null,
    )
    .await
}

/// A Repo of this device's, as a removal names one.
fn here(name: &str) -> PointingRepo {
    PointingRepo {
        name: name.to_owned(),
        device: None,
    }
}

/// An Author two registered Repos point at is refused removal naming both;
/// once both are unregistered — their association kept as history — it goes,
/// and its token with it.
#[tokio::test]
async fn an_author_repos_point_at_is_refused_removal_naming_them() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    std::fs::write(
        dir.path().join("secrets.yaml"),
        "author_tokens:\n  work: ghp_work\n  personal: ghp_personal\n",
    )
    .unwrap();

    let askance =
        added(register_as(&app, &repository(src.path().join("askance")), "personal").await);
    let verkstead =
        added(register_as(&app, &repository(src.path().join("verkstead")), "personal").await);
    added(register_as(&app, &repository(src.path().join("other")), "work").await);

    assert_eq!(
        remove_author(&app, "personal").await,
        AuthorRemoved::InUse {
            repos: vec![here("askance"), here("verkstead")],
            unasked: vec![],
        },
    );
    assert!(
        Settings::in_data_dir(dir.path())
            .config()
            .author("personal")
            .is_some(),
        "nothing was removed",
    );

    assert_eq!(remove(&app, askance.id).await, RepoRemoved::Removed);
    assert_eq!(remove(&app, verkstead.id).await, RepoRemoved::Removed);

    assert_eq!(
        remove_author(&app, "personal").await,
        AuthorRemoved::Removed { unasked: vec![] }
    );

    let settings = Settings::in_data_dir(dir.path());
    assert!(settings.config().author("personal").is_none());
    assert!(settings.config().author("work").is_some());
    assert_eq!(settings.secrets().author_token("personal"), None);
    assert_eq!(settings.secrets().author_token("work"), Some("ghp_work"));
    assert!(
        !std::fs::read_to_string(settings.secrets_path())
            .unwrap()
            .contains("ghp_personal"),
        "the token is gone from the file",
    );

    assert_eq!(
        remove_author(&app, "personal").await,
        AuthorRemoved::NoSuchAuthor
    );
}

/// Ask to clone `origin` under `parent`, as the Author with the uuid `author`
/// or as nobody named — the way a clonable row presses it, carrying the Author
/// of the member's Repo it was found on.
async fn clone_as(app: &Router, origin: &Path, parent: &Path, author: Option<&str>) -> Cloned {
    post(
        app,
        "/api/ui/repos/clone",
        &serde_json::json!({ "origin": origin, "parent": parent, "author": author }),
    )
    .await
}

/// A clone is recorded as the Author the member's Repo works as — the second
/// of two as readily as the first — which is the one it was fetched as.
#[tokio::test]
async fn a_clone_is_recorded_as_the_author_its_row_carried() {
    let src = tempfile::tempdir().unwrap();
    let into = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    let origin = repository(src.path().join("widgets"));

    let Cloned::Cloned(repo) = clone_as(&app, &origin, into.path(), Some("personal")).await else {
        panic!("the clone lands");
    };

    assert_eq!(repo.author.as_deref(), Some("personal"));
    assert!(!repo.author_unpicked);
    assert_eq!(listed(&app).await, vec![repo]);
}

/// Among two Authors, a clone whose row carried none is refused by name, and so
/// is one naming a uuid the one list does not hold — and neither clones or
/// registers anything.
#[tokio::test]
async fn a_clone_among_two_authors_names_one_that_is_configured() {
    let src = tempfile::tempdir().unwrap();
    let into = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;
    two_authors(&dir);
    let origin = repository(src.path().join("widgets"));

    assert_eq!(
        clone_as(&app, &origin, into.path(), None).await,
        Cloned::AuthorUnpicked
    );
    assert_eq!(
        clone_as(&app, &origin, into.path(), Some("nobody-of-that-uuid")).await,
        Cloned::NoSuchAuthor
    );
    assert!(listed(&app).await.is_empty(), "nothing was registered");
    assert!(
        !into.path().join("widgets").exists(),
        "and nothing was cloned"
    );
}

/// With one Author, a clone whose row carried none is that Author's, the way a
/// registration naming none is.
#[tokio::test]
async fn a_clone_naming_no_author_is_the_one_authors() {
    let src = tempfile::tempdir().unwrap();
    let into = tempfile::tempdir().unwrap();
    let (_dir, app) = workbench_authored().await;
    let origin = repository(src.path().join("widgets"));

    let Cloned::Cloned(repo) = clone_as(&app, &origin, into.path(), None).await else {
        panic!("the clone lands");
    };

    assert_eq!(repo.author.as_deref(), Some("work"));
}

/// A device whose one Author was made on another — an Annex, which its Keeper
/// gives no Author and which holds the Keeper's as records — has a
/// registration naming nobody recorded as that Author: there is still nobody
/// else it could be (ADR-0024).
#[tokio::test]
async fn a_repo_registered_with_only_an_author_made_elsewhere_is_recorded_as_it() {
    let src = tempfile::tempdir().unwrap();
    let (dir, app) = workbench().await;

    Settings::in_data_dir(dir.path()).holding_authors(vec![Recorded::of(
        Author::of(
            "keepers".to_owned(),
            None,
            Some("Ada Lovelace".to_owned()),
            Some("ada@work.example".to_owned()),
        ),
        false,
    )]);

    let repo = repository(src.path().join("verkstead"));

    assert_eq!(
        added(register(&app, &repo).await).author.as_deref(),
        Some("keepers")
    );
}

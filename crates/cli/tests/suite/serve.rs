//! `verkstead serve`: the verb that runs the server out of the same binary the
//! agent asks with. What it is judged on is that the process an operator starts
//! answers the agent API, hands over the viewer, and is pointed at its socket
//! and its data directory exactly as the server binary this verb replaced was.

use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use super::support::repo_with_a_commit;
use verkstead_schema::Response;

/// A Set small enough to be answered by the Response below, and legal without a
/// repository: `verkstead ask` derives `project` and `branch` from the working
/// directory and finds neither in a tempdir.
const SET: &str = "
title: Does the serve verb serve?
questions:
  - label: Q1
    text: Did the Response come back?
    options:
      - n: 1
        text: It did
        recommended: true
";

const ANSWER: &str = "
answers:
  - label: Q1
    selected: 1
";

/// How long a test waits on the server it just started before calling it dead.
const PATIENCE: Duration = Duration::from_secs(30);

/// A port nothing is listening on. Bound and released, so the server that takes
/// it is the next thing to claim it — the alternative is a test that fights
/// whatever is already on the default port.
fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// `verkstead serve` as an operator runs it: a child process with its own
/// data directory, killed when the test is done with it.
struct Serve {
    child: Option<Child>,
    url: String,

    /// Where it was told to keep what it makes, read off the flags it was
    /// started with.
    ///
    /// The viewer's own namespace and every page of the workbench answer 401 to
    /// a request that has not shown the Workbench Key (ADR-0015), and the key is
    /// a file in there: a test standing where the browser stands holds it the
    /// same way the browser does. `None` for a start that named no directory on
    /// the command line, which is the test about the environment and asks the
    /// viewer nothing.
    data_dir: Option<PathBuf>,
}

impl Serve {
    /// Start the verb with `args`, in `dir`, and block until it answers.
    ///
    /// `RUST_LOG` is dropped from the environment so the default filter is what
    /// the log assertions below are reading.
    fn start(dir: &Path, port: u16, args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_verkstead"));
        command
            .arg("serve")
            .args(args)
            .current_dir(dir)
            .env_remove("RUST_LOG")
            // Before the caller's own, which is applied below and wins: a
            // machine that happens to have Verkstead configured for real must
            // not be what a test about the boundary reads. The data directory
            // for the same reason and one more — unsaid it is now resolved from
            // the environment, so a variable nobody meant would send a test's
            // database somewhere nobody looks.
            .env_remove("VERKSTEAD_WATCHED_PATHS")
            .env_remove("VERKSTEAD_DATA_DIR")
            // And a peer listener on a port the machine picks, for the reason
            // the workbench port is a free one: the default is `0.0.0.0:8423`,
            // and every server started here would otherwise be fighting the
            // last one for it — and whatever real Verkstead this machine is
            // running. `:0` rather than a port found and released here, because
            // a port found and released is a port something else can take in
            // between. In the environment rather than on the command line so
            // that it is out of the way of the tests which read the flags back,
            // and before the caller's own so that a test about the variable
            // still wins.
            .env("VERKSTEAD_PEER_LISTEN", "127.0.0.1:0")
            // And the Annex Forward the same way and for the same reason: its
            // default is `0.0.0.0:8424`, and every server here binds one.
            .env("VERKSTEAD_ANNEX_FORWARD_LISTEN", "127.0.0.1:0")
            // And nothing advertised on the LAN, which is on by default and is
            // one thing a test has no business doing: what a real Verkstead
            // three desks away would hear is a device with a fresh id and a
            // hostname, gone again when the test ends. The switch rather than a
            // port of its own, because mDNS is spoken on 5353 wherever it is
            // spoken at all — see `crates/server/tests/suite/advertising.rs`, which is
            // where the advertisement is read back off a port nobody else is on.
            .env("VERKSTEAD_NO_ADVERTISING", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in env {
            command.env(name, value);
        }

        let child = command
            .spawn()
            .expect("the verkstead binary should be built for its own tests");
        let serving = Serve {
            child: Some(child),
            url: format!("http://127.0.0.1:{port}"),
            data_dir: data_dir_in(args),
        };
        serving.await_health();
        serving
    }

    /// The cookie a browser holds, which is the Workbench Key the server wrote
    /// into its Data Directory as it came up.
    ///
    /// Read back through the server's own reader rather than off a filename this
    /// suite would have to know: what a second start over the same Data
    /// Directory reads is what the running one is keyed with.
    fn cookie(&self) -> String {
        let data_dir = self
            .data_dir
            .as_deref()
            .expect("a test asking for the workbench names a Data Directory");

        verkstead_server::key::WorkbenchKey::issued(data_dir)
            .expect("the server writes its key as it starts")
            .cookie()
    }

    /// And the login link it logged as it came up: this address with the key on
    /// it, which is the daemon's whole way of handing one over.
    fn login_link(&self) -> String {
        let data_dir = self
            .data_dir
            .as_deref()
            .expect("a test about the login link names a Data Directory");

        verkstead_server::key::WorkbenchKey::issued(data_dir)
            .expect("the server writes its key as it starts")
            .link(&self.url)
    }

    /// The plain form: the flags every test but the environment one uses.
    ///
    /// `dir` is the working directory the server is started in, which is all it
    /// is: nothing about where a repository may be is said on the command line.
    fn with_flags(dir: &Path, port: u16, data_dir: &Path) -> Self {
        Self::start(
            dir,
            port,
            &[
                "--listen",
                &format!("127.0.0.1:{port}"),
                "--data-dir",
                data_dir.to_str().unwrap(),
            ],
            &[],
        )
    }

    fn await_health(&self) {
        let deadline = Instant::now() + PATIENCE;
        while ureq::get(format!("{}/api/v1/health", self.url))
            .call()
            .is_err()
        {
            assert!(
                Instant::now() < deadline,
                "`verkstead serve` never answered on {}",
                self.url
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// A Conversation to ask from, made the way the workbench makes one: a Repo
    /// registered by its path, and a Conversation against it.
    ///
    /// Every Set is asked from one, and the base URL a session is given is what
    /// says which — so a test standing in for a session has to have one to be
    /// given.
    fn asking_from(&self, repo: &Path) -> i64 {
        let registered: serde_json::Value = self.through_the_viewer(
            "/api/ui/repos",
            &serde_json::json!({ "path": repo.to_str().unwrap() }),
        );
        assert!(
            registered["Added"].is_object(),
            "the Repo should have registered, and the answer carries it: {registered}"
        );

        let listed: serde_json::Value = serde_json::from_str(&self.read("/api/ui/repos")).unwrap();
        let repo_id = listed[0]["id"]
            .as_i64()
            .expect("the Repo was just registered");

        let started: serde_json::Value = self.through_the_viewer(
            "/api/ui/conversations",
            &serde_json::json!({ "repo_id": repo_id }),
        );

        started["Started"]["id"]
            .as_i64()
            .unwrap_or_else(|| panic!("the Conversation should have started: {started}"))
    }

    /// Tell the viewer's namespace something, in the JSON a browser would send —
    /// holding the key, which is the whole of what makes it the browser.
    fn through_the_viewer(&self, path: &str, body: &serde_json::Value) -> serde_json::Value {
        let mut reply = ureq::post(format!("{}{path}", self.url))
            .header("Content-Type", "application/json")
            .header("Cookie", self.cookie())
            .send(body.to_string())
            .unwrap_or_else(|error| panic!("POST {path}: {error}"));

        assert_eq!(reply.status().as_u16(), 200);

        serde_json::from_str(&reply.body_mut().read_to_string().unwrap()).unwrap()
    }

    fn read(&self, path: &str) -> String {
        ureq::get(format!("{}{path}", self.url))
            .header("Cookie", self.cookie())
            .call()
            .unwrap_or_else(|error| panic!("GET {path}: {error}"))
            .body_mut()
            .read_to_string()
            .unwrap()
    }

    /// What a session on `conversation` is given as `VERKSTEAD_SERVER`.
    fn asking_url(&self, conversation: i64) -> String {
        format!("{}/conversations/{conversation}", self.url)
    }

    /// Answer Set `id` the way the human's device does, retrying until the Set
    /// the CLI is submitting has landed.
    fn await_answer(&self, conversation: i64, id: i64, yaml: &str) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let submitted = ureq::post(format!(
                "{}/api/v1/sets/{id}/response",
                self.asking_url(conversation)
            ))
            .header("Content-Type", "application/yaml")
            .send(yaml)
            .is_ok_and(|reply| reply.status().as_u16() == 201);
            if submitted {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the CLI never submitted Question Set {id}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Ask it to stop the way a service manager does, and hand back how it went
    /// and what it said.
    ///
    /// A signal rather than [`Serve::stop`]'s kill, which is the difference this
    /// is here for: a server asked to stop ends of its own accord — the one
    /// ordered stop it has — where a killed one dies where it stands and leaves
    /// its advertisement to run out on its own TTL (ADR-0020).
    ///
    /// `kill` rather than a crate: sending a signal is two lines of libc and a
    /// dependency to carry on three platforms for the one test on this one that
    /// wants it.
    #[cfg(unix)]
    fn asked_to_stop(&mut self) -> (std::process::ExitStatus, String) {
        let child = self.child.take().expect("stopped once");

        let signalled = Command::new("kill")
            .arg("-TERM")
            .arg(child.id().to_string())
            .status()
            .expect("a `kill` to send the signal with");

        assert!(
            signalled.success(),
            "the test could not send `verkstead serve` a SIGTERM"
        );

        let output = child.wait_with_output().unwrap();

        (
            output.status,
            String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    }

    /// Stop serving and hand back what the server said on its way up.
    ///
    /// That is stdout: `tracing_subscriber::fmt` writes there by default, and
    /// where the log goes is what the retired server binary settled — the
    /// stdout an agent parses is `ask`'s, and no agent runs this verb.
    fn stop(&mut self) -> String {
        let mut child = self.child.take().expect("stopped once");
        child.kill().unwrap();
        let output = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// `verkstead ask`, pointed at the serving process as a session is — at the
/// Conversation it is asking from — and fed `SET` on stdin.
fn ask(serving: &Serve, conversation: i64, dir: &Path) -> Child {
    let mut child = Command::new(env!("CARGO_BIN_EXE_verkstead"))
        .arg("ask")
        .env("VERKSTEAD_SERVER", serving.asking_url(conversation))
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the verkstead binary should be built for its own tests");

    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(SET.as_bytes()).unwrap();
    drop(stdin);

    child
}

/// Run the binary to completion with `args` and hand back what it wrote.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_verkstead"))
        .args(args)
        .output()
        .expect("the verkstead binary should be built for its own tests")
}

/// Start the server with `args` and expect it to give up rather than serve.
///
/// The environment is cleared of what the flags stand in for, so a machine that
/// happens to have Verkstead configured for real is not what the test reads.
fn refused_to_start(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_verkstead"))
        .arg("serve")
        .args(args)
        .env_remove("RUST_LOG")
        .env_remove("VERKSTEAD_DATA_DIR")
        .env_remove("VERKSTEAD_LISTEN")
        .output()
        .expect("the verkstead binary should be built for its own tests");

    assert!(
        !output.status.success(),
        "the server should not have started, got {:?}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
    );

    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The Data Directory out of the flags a server was started with, which is where
/// the Workbench Key it made is — see [`Serve::cookie`].
///
/// Read off the arguments rather than threaded through [`Serve::start`]: every
/// test that asks the workbench for anything already says where its own
/// directory is, and a second parameter saying it again would be two places to
/// keep in step.
fn data_dir_in(args: &[&str]) -> Option<PathBuf> {
    args.iter()
        .position(|arg| *arg == "--data-dir")
        .and_then(|at| args.get(at + 1))
        .map(PathBuf::from)
}

/// A standalone install: no unit, no flags, nothing configured anywhere. It
/// comes up, and it registers a repository it was never pointed at — which is
/// the whole of what a bare binary being usable out of the box means.
#[test]
fn serving_with_no_flags_at_all_starts_and_registers_anywhere() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let repo = repo_with_a_commit(elsewhere.path());
    let port = free_port();

    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            tmp.path().to_str().unwrap(),
        ],
        &[],
    );

    let registered: serde_json::Value = serving.through_the_viewer(
        "/api/ui/repos",
        &serde_json::json!({ "path": repo.to_str().unwrap() }),
    );

    assert!(
        registered["Added"].is_object(),
        "a server told nothing should register a repository like any other: {registered}"
    );

    let logged = uncoloured(&serving.stop());

    assert!(
        !logged.contains("watched"),
        "the startup line should say nothing about a boundary that no longer \
         exists, got:\n{logged}"
    );

    // And it came up with the Plugins it ships loaded out of the binary, the
    // fixture's wasm component among them, and none of them in trouble.
    assert!(
        logged.contains("built_in_plugins=") && !logged.contains("built_in_plugins=0"),
        "the startup line should count the built-in plugins it loaded, got:\n{logged}"
    );
    assert!(
        !logged.contains("built-in plugin didn't load"),
        "every built-in plugin this binary carries should load, got:\n{logged}"
    );
}

/// `logged` with the terminal colouring taken out.
///
/// The subscriber colours its field names whether or not anything is a
/// terminal, so `data_dir=…` reaches a pipe with escapes between the name and
/// the value. A test reading a field name has to take them off first.
fn uncoloured(logged: &str) -> String {
    let mut plain = String::with_capacity(logged.len());
    let mut characters = logged.chars();

    while let Some(character) = characters.next() {
        if character == '\u{1b}' {
            // An SGR escape, which is everything up to and including its `m`.
            for skipped in characters.by_ref() {
                if skipped == 'm' {
                    break;
                }
            }
        } else {
            plain.push(character);
        }
    }

    plain
}

/// And the boundary that used to be said here is not a flag any more: a
/// `--watched-path` on the command line is an unknown option rather than a
/// second answer to where Verkstead may work.
#[test]
fn the_boundary_flag_is_gone_rather_than_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let help = stdout(&run(&["serve", "--help"]));

    for phrase in ["--watched-path", "VERKSTEAD_WATCHED_PATHS"] {
        assert!(
            !help.contains(phrase),
            "`verkstead serve --help` should no longer mention {phrase:?}, got:\n{help}"
        );
    }

    let refusal = refused_to_start(&[
        "--listen",
        &format!("127.0.0.1:{}", free_port()),
        "--data-dir",
        tmp.path().to_str().unwrap(),
        "--watched-path",
        tmp.path().to_str().unwrap(),
    ]);

    assert!(
        refusal.contains("--watched-path"),
        "starting with the flag that is gone should be refused by name, \
         got:\n{refusal}"
    );
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

/// And a taken address is refused before anything has been made: whatever is on
/// the socket is a Verkstead that got there first — a second copy, or the daemon
/// a unit file already started — and the one that lost is the one that must not
/// have written over the winner's Data Directory on its way out.
///
/// **The whole of what [`verkstead_server::run`] promises about its own
/// ordering, and the only test of it.** The bind is the first thing that can
/// fail, and everything the server makes comes after it: the directory, the
/// Skills written into it, the Build Cache, the database. So what is asserted
/// here is the refusal *and* the absence — a server that named the address and
/// made the directory anyway would pass the first half alone.
#[test]
fn a_taken_address_is_refused_by_the_port_it_names_and_makes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("never-made");

    // Held for the whole of the run below, because a port let go of is a port
    // the server would take. All this test wants of it is the socket, so it is
    // a listener rather than a second Verkstead.
    //
    // The port is read off this listener rather than picked by `free_port`,
    // which lets go of what it found: in the window between that release and a
    // bind here, a test running beside this one is handed the same port — the
    // one just freed is the one the kernel hands out next — and this bind is
    // then the one that cannot have it.
    let first = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = first.local_addr().unwrap().port();

    let refusal = refused_to_start(&[
        "--listen",
        &format!("127.0.0.1:{port}"),
        "--data-dir",
        data_dir.to_str().unwrap(),
    ]);

    assert!(
        refusal.contains(&format!("127.0.0.1:{port}")),
        "the refusal should name the address it could not take, got:\n{refusal}"
    );

    assert!(
        !data_dir.exists(),
        "nothing should have been made, and {} is there",
        data_dir.display()
    );
}

#[test]
fn the_served_api_round_trips_an_ask() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("data");
    let port = free_port();
    let mut serving = Serve::with_flags(tmp.path(), port, &data_dir);

    let conversation = serving.asking_from(&repo_with_a_commit(tmp.path()));

    let waiting = ask(&serving, conversation, tmp.path());
    serving.await_answer(conversation, 1, ANSWER);

    let output = waiting.wait_with_output().unwrap();
    eprintln!(
        "verkstead ask stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "the ask should have been answered, got {:?}",
        output.status
    );

    let printed = String::from_utf8(output.stdout).unwrap();
    let response = Response::from_yaml(&printed)
        .unwrap_or_else(|error| panic!("stdout should be a Response: {error}\n{printed}"));
    assert_eq!(response.answers[0].selected, Some(1));

    let database = data_dir.join("verkstead.db");
    assert!(
        database.exists(),
        "the store belongs at `verkstead.db` inside --data-dir, and {} is not there",
        database.display()
    );

    serving.stop();
}

/// The viewer is the other half of what the verb serves: everything the API has
/// not claimed is the app's, so `/` is answered by the viewer rather than 404ed
/// by the router. In a checkout that has never run `pnpm build` there is nothing
/// to hand over, and saying so is still the viewer answering.
///
/// Holding the key, because the workbench's own pages are behind it: what is
/// being asked here is which half of the server answers `/`, and a 401 would be
/// the gate answering instead of either.
#[test]
fn the_viewer_is_served_beside_the_api() {
    let tmp = tempfile::tempdir().unwrap();
    let port = free_port();
    let mut serving = Serve::with_flags(tmp.path(), port, tmp.path());

    match ureq::get(format!("{}/", serving.url))
        .header("Cookie", serving.cookie())
        .call()
    {
        Ok(mut document) => {
            let body = document.body_mut().read_to_string().unwrap();
            assert!(
                body.contains("<html") || body.contains("<!DOCTYPE"),
                "`/` should be answered with the viewer's document, got:\n{body}"
            );
        }
        // Only reachable where `pnpm build` has never run: the viewer is
        // embedded from `web/dist`, and an absent one is served as an
        // explanation rather than as a missing route.
        Err(ureq::Error::StatusCode(503)) => {
            eprintln!("no viewer was built into the binary; `/` was answered 503")
        }
        Err(other) => panic!("`/` should be the viewer's to answer, got {other}"),
    }

    serving.stop();
}

#[test]
fn the_listen_address_and_data_directory_come_from_the_environment_too() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("from-the-environment");
    let port = free_port();

    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[],
        &[
            ("VERKSTEAD_LISTEN", &format!("127.0.0.1:{port}")),
            ("VERKSTEAD_DATA_DIR", data_dir.to_str().unwrap()),
            ("VERKSTEAD_WATCHED_PATHS", tmp.path().to_str().unwrap()),
        ],
    );

    // Reaching the health endpoint at all is `VERKSTEAD_LISTEN` having been
    // honoured: `Serve::start` blocked until this port answered.
    let database = data_dir.join("verkstead.db");
    assert!(
        database.exists(),
        "VERKSTEAD_DATA_DIR should have been made, with the database in it at {}",
        database.display()
    );

    serving.stop();
}

/// Started with nothing said about them, the Data Directory and the Build Cache
/// are the platform's own rather than whatever directory the server was
/// launched from — which is what lets a Verkstead started from an icon keep its
/// work where the next one will find it.
///
/// The platform's own variables stand in for the platform here so that the test
/// reads directories of its own: the XDG pair on a Unix and the application-data
/// pair on Windows, which are the ones each of them keeps the answer in. Which
/// directory each platform answers with is [`verkstead_server::platform`]'s own
/// unit tests; what this adds is that a server started with nothing set goes
/// there and says so.
///
/// It is also the whole of what a stock Windows machine needed: both of these
/// were refused there for the want of a `HOME`, so a server could not start at
/// all.
#[test]
fn the_directories_default_to_the_platform_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let data = home.join("data");
    let cache = home.join("cache");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    let port = free_port();

    // Which variables those are, and the name Verkstead's own directory takes
    // under them: the binary's name in lowercase where the XDG conventions are
    // read, and the product's name where the application-data ones are.
    //
    // **Three platforms rather than two**, which is where this stood wrong on a
    // Mac. That platform is XDG for its cache and Apple's own for its data —
    // `$XDG_CACHE_HOME/verkstead` beside
    // `~/Library/Application Support/Verkstead` — so a pair of arms split on
    // `cfg!(windows)` alone asserted Linux's data directory there, and the
    // `XDG_DATA_HOME` set below is a variable that arm never reads. Every Mac
    // failed this one test for it. See `platform::default_data_dir` and
    // `platform::default_cache_dir`, whose arms these mirror.
    let (says_data, says_cache) = match cfg!(windows) {
        true => ("APPDATA", "LOCALAPPDATA"),
        false => ("XDG_DATA_HOME", "XDG_CACHE_HOME"),
    };

    let mut serving = Serve::start(
        tmp.path(),
        port,
        &["--listen", &format!("127.0.0.1:{port}")],
        &[
            // Both names for the same thing, so that whichever of them this
            // platform reads is the temporary home rather than the account's
            // own — see `platform::home_dir`.
            ("HOME", home.to_str().unwrap()),
            ("USERPROFILE", home.to_str().unwrap()),
            (says_data, data.to_str().unwrap()),
            (says_cache, cache.to_str().unwrap()),
        ],
    );

    let logged = uncoloured(&serving.stop());
    let chosen = if cfg!(windows) {
        data.join("Verkstead")
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support").join("Verkstead")
    } else {
        data.join("verkstead")
    };
    let cached = match cfg!(windows) {
        true => cache.join("Verkstead").join("Cache"),
        false => cache.join("verkstead"),
    };

    assert!(
        chosen.join("verkstead.db").exists(),
        "the database should be in the platform directory at {}, and the server \
         said it was going to {logged}",
        chosen.display()
    );
    assert!(
        !tmp.path().join("verkstead.db").exists(),
        "nothing should have been written to the directory the server was \
         started from"
    );
    assert!(
        logged.contains(&format!("data_dir={}", chosen.display())),
        "the startup line is where a human finds out which directory was \
         chosen, got:\n{logged}"
    );
    assert!(
        cached.is_dir(),
        "the Build Cache should have been made at {}, and the server said it \
         was going to {logged}",
        cached.display()
    );
    assert!(
        logged.contains("build_cache=Some("),
        "and the same line is where they find out where that went, got:\n{logged}"
    );
}

/// The peer listener, from outside the process: a caller dials the port over
/// TLS and reads back what this Verkstead says it is (ADR-0020).
///
/// The whole of the stage's demonstration in one test. The certificate is
/// self-signed and made out to the device id rather than to an address, so
/// verification is off here exactly as it is off for the first call a device
/// linking to another one makes: what proves the far end in a cluster is the
/// fingerprint compared afterwards, and there is no certificate authority
/// anywhere in it to check a chain against.
#[test]
fn the_peer_listener_answers_the_identity_over_tls() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("peered");
    let port = free_port();
    let peer_port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--peer-listen",
            &format!("127.0.0.1:{peer_port}"),
            "--data-dir",
            data_dir.to_str().unwrap(),
        ],
        &[],
    );

    let caller = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .disable_verification(true)
                .build(),
        )
        .build()
        .new_agent();

    let answered = caller
        .get(&format!(
            "https://127.0.0.1:{peer_port}/api/peer/v1/identity"
        ))
        .call()
        .expect("the peer listener should complete a handshake and answer")
        .body_mut()
        .read_to_string()
        .unwrap();

    let identity: serde_json::Value =
        serde_json::from_str(&answered).expect("the identity is JSON");

    let logged = uncoloured(&serving.stop());

    let device = identity["device"].as_str().expect("an id is a string");

    assert!(
        logged.contains(device),
        "the id read over the wire should be the one the startup line printed, \
         got {device} and:\n{logged}"
    );
    assert!(
        logged.contains(identity["fingerprint"].as_str().unwrap()),
        "and so should the fingerprint, which is what an operator compares two \
         machines by, got:\n{logged}"
    );
    assert!(
        logged.contains(&format!("peer_listen=127.0.0.1:{peer_port}")),
        "and the line says where the peer listener is, which is the other half of \
         what somebody linking to this machine has to type, got:\n{logged}"
    );
}

/// And the environment says the same thing the flag does, as it does for the
/// workbench's own address.
#[test]
fn the_peer_address_comes_from_the_environment_too() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("peer-env");
    let port = free_port();
    let peer_port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &["--data-dir", data_dir.to_str().unwrap()],
        &[
            ("VERKSTEAD_LISTEN", &format!("127.0.0.1:{port}")),
            ("VERKSTEAD_PEER_LISTEN", &format!("127.0.0.1:{peer_port}")),
        ],
    );

    let logged = uncoloured(&serving.stop());

    assert!(
        logged.contains(&format!("peer_listen=127.0.0.1:{peer_port}")),
        "the variable is how a unit file says it, got:\n{logged}"
    );
}

/// The Annex Forward's address is said by its flag and by its environment
/// variable, the way the peer listener's is, and the startup line says where it
/// landed (ADR-0024).
#[test]
fn the_annex_forward_address_comes_from_its_flag_and_the_environment() {
    let tmp = tempfile::tempdir().unwrap();

    for (named, told_by_flag) in [("forward-flag", true), ("forward-env", false)] {
        let data_dir = tmp.path().join(named);
        let port = free_port();
        let forward_port = free_port();
        let forward = format!("127.0.0.1:{forward_port}");
        let listen = format!("127.0.0.1:{port}");

        let mut args = vec![
            "--listen",
            &listen,
            "--data-dir",
            data_dir.to_str().unwrap(),
        ];
        let mut env = Vec::new();

        if told_by_flag {
            args.extend(["--annex-forward-listen", forward.as_str()]);
        } else {
            env.push(("VERKSTEAD_ANNEX_FORWARD_LISTEN", forward.as_str()));
        }

        let mut serving = Serve::start(tmp.path(), port, &args, &env);
        let logged = uncoloured(&serving.stop());

        assert!(
            logged.contains(&format!("annex_forward={forward}")),
            "the {} says where the Annex Forward is, got:\n{logged}",
            if told_by_flag { "flag" } else { "variable" },
        );
    }
}

/// And an Annex binds no forward at all, a forward being a Keeper's: started
/// with `kept_by` in its config and the forward's port already taken — which is
/// its Keeper's under WSL's mirrored networking — it comes up regardless, and
/// the startup line says it forwards nothing (ADR-0024).
#[test]
fn an_annex_binds_no_forward() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("annex");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::write(
        data_dir.join("config.yaml"),
        "kept_by:\n  device: 86f1933fecb070cbee865fbb84819d14\n  fingerprint: \"3F:0A\"\n",
    )
    .unwrap();

    // The Keeper's forward, holding the port the Annex would be told to bind.
    let keepers = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let taken = keepers.local_addr().unwrap().to_string();

    let port = free_port();
    let listen = format!("127.0.0.1:{port}");

    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--listen",
            &listen,
            "--data-dir",
            data_dir.to_str().unwrap(),
        ],
        &[("VERKSTEAD_ANNEX_FORWARD_LISTEN", taken.as_str())],
    );
    let logged = uncoloured(&serving.stop());

    assert!(
        logged.contains("annex_forward=none"),
        "an Annex says it forwards nothing, got:\n{logged}",
    );
}

/// A signal is an ordered stop: the server ends of its own accord, saying so,
/// rather than dying where it stands (ADR-0020, *Discovery*).
///
/// **The one ordered stop this server has, and what it is for is the goodbye.**
/// A signal is where the advertisement is withdrawn — the packet that takes this
/// device's row off every other machine's list at once instead of leaving it to
/// run out on its TTL. What that packet *is* is read back off the wire by
/// `crates/server/tests/withdrawing.rs`, which can raise a signal at itself and
/// browse for the result; what this asks is the half that suite cannot, which is
/// that a real `verkstead serve` hears one at all and comes back rather than
/// being killed by it.
///
/// Nothing is advertised here — the harness turns that off, a test having no
/// business announcing devices to whatever LAN the runner is on — so what is
/// being watched is the stop itself.
#[cfg(unix)]
#[test]
fn a_signal_is_an_ordered_stop() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("stopped");
    let port = free_port();
    let mut serving = Serve::with_flags(tmp.path(), port, &data_dir);

    let (status, logged) = serving.asked_to_stop();
    let logged = uncoloured(&logged);

    assert!(
        status.success(),
        "a server that heard the signal returns rather than being killed by it, got \
         {status} and:\n{logged}"
    );
    assert!(
        logged.contains("verkstead has been asked to stop"),
        "and it says so on its way out, which is what says the signal was heard rather \
         than that the process happened to end, got:\n{logged}"
    );
    assert!(
        logged.contains("SIGTERM"),
        "naming the signal, because SIGINT from a terminal and SIGTERM from a service \
         manager are the same stop arriving two ways, got:\n{logged}"
    );
}

#[test]
fn the_help_describes_the_flags_and_their_defaults() {
    let help = stdout(&run(&["serve", "--help"]));

    for phrase in [
        "--listen",
        "--data-dir",
        "VERKSTEAD_LISTEN",
        "VERKSTEAD_DATA_DIR",
        "127.0.0.1:8422",
        "--peer-listen",
        "VERKSTEAD_PEER_LISTEN",
        "0.0.0.0:8423",
        "--annex-forward-listen",
        "VERKSTEAD_ANNEX_FORWARD_LISTEN",
        "0.0.0.0:8424",
        "--no-advertising",
        "VERKSTEAD_NO_ADVERTISING",
        "verkstead.db",
    ] {
        assert!(
            help.contains(phrase),
            "`verkstead serve --help` should mention {phrase:?} — it is the whole \
             of what an operator reads before starting the server, got:\n{help}"
        );
    }
}

/// The two options the Data Directory replaced are gone rather than deprecated:
/// one directory says where everything Verkstead makes lives, and a flag that
/// still took a database path would be a second answer to the same question.
#[test]
fn the_options_the_data_directory_replaced_are_gone() {
    let help = stdout(&run(&["serve", "--help"]));

    for phrase in [
        "--database",
        "--state-dir",
        "VERKSTEAD_DATABASE",
        "VERKSTEAD_STATE_DIR",
    ] {
        assert!(
            !help.contains(phrase),
            "`verkstead serve --help` should no longer mention {phrase:?}, got:\n{help}"
        );
    }

    let refusal = refused_to_start(&["--database", "verkstead.db"]);
    assert!(
        refusal.contains("--database"),
        "starting with the old flag should be refused by name, got:\n{refusal}"
    );
}

/// The verb is one subcommand among the agent-facing ones, and adding it must
/// not have cost the agent the thing bare `verkstead` does.
#[test]
fn serve_is_listed_without_displacing_the_guide() {
    let help = stdout(&run(&["--help"]));
    assert!(
        help.contains("serve"),
        "`verkstead --help` should list the verb, got:\n{help}"
    );

    let bare = run(&[]);
    assert!(
        bare.status.success() && stdout(&bare).contains("## The CLI contract"),
        "bare `verkstead` should still print the Guide, got:\n{}",
        stdout(&bare)
    );
}

#[test]
fn startup_logs_the_listen_address_and_the_data_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("logged");
    let port = free_port();
    let mut serving = Serve::with_flags(tmp.path(), port, &data_dir);

    let logged = serving.stop();

    assert!(
        logged.contains(&format!("127.0.0.1:{port}")) && logged.contains("logged"),
        "the operator's one confirmation that the server came up where they \
         asked is this line, got:\n{logged}"
    );
}

/// And it carries the login link, which is the daemon's whole way of handing one
/// over (ADR-0015): a human reading the journal has a link to paste, and pasting
/// it is what makes a browser theirs.
///
/// There is no `verkstead remote` and no wizard step behind this. A machine
/// started from a unit file has no tray to press **Open** in, so the line it
/// already writes is where the link goes.
#[test]
fn the_startup_line_carries_a_link_that_lands_logged_in() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("linked");
    let port = free_port();
    let mut serving = Serve::with_flags(tmp.path(), port, &data_dir);
    let link = serving.login_link();

    // A browser that has never been here, following what was logged. The
    // redirect is not followed and the status is not an error: what this test is
    // about is the handshake itself, which a client that chased the redirect
    // would land on the far side of holding nothing.
    let browser = ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .new_agent();

    let handshake = browser.get(&link).call().unwrap();

    assert_eq!(
        handshake.status().as_u16(),
        303,
        "a link carrying the key is a handshake rather than a page",
    );

    let cookie = handshake
        .headers()
        .get("set-cookie")
        .expect("the handshake is where the browser is handed the key")
        .to_str()
        .unwrap()
        .to_owned();

    // And the same browser, holding what it was just given, is in: the page it
    // was redirected to is answered by the viewer rather than by the gate — a
    // 503 where `pnpm build` has never run, which is the viewer saying it was
    // not built and so is still the far side of the gate — and the workbench's
    // own namespace answers it too.
    let landed = browser
        .get(&serving.url)
        .header("Cookie", &cookie)
        .call()
        .unwrap();

    assert_ne!(
        landed.status().as_u16(),
        401,
        "the browser followed the link, so the workbench is its to read",
    );

    let repos = browser
        .get(format!("{}/api/ui/repos", serving.url))
        .header("Cookie", &cookie)
        .call()
        .unwrap();

    assert_eq!(repos.status().as_u16(), 200);

    let logged = uncoloured(&serving.stop());

    assert!(
        logged.contains(&link),
        "the link a human pastes is on the startup line, got:\n{logged}"
    );
}

/// And `--desktop` is the install whose line does not carry it: the app that
/// started this sidecar read the key out of the Data Directory and opened its
/// own window on the link before the server was up, so the line names the
/// address alone and the secret stays out of a log file a menu item opens
/// (ADR-0015, as amended; ADR-0020).
///
/// The key is kept off that line rather than hidden. It is in its own file in
/// the Data Directory the same line names, at the mode it has always had, which
/// is where the app reads it from and where a human who ran this by hand reads
/// it too — so a browser that has been there is in at the address that *was*
/// logged.
///
/// **A display is named**, because the flag alone is not what leaves the link
/// off: an app that could not have started is an app that opened no window, so
/// the sidecar with nowhere to draw says the link after all — see the test
/// below. This run says there is somewhere, which is what a run under the real
/// app has. On Linux that is what naming `DISPLAY` does; the other two
/// platforms answer yes whatever is said, so it costs them nothing.
#[test]
fn the_desktop_flag_names_the_address_alone_and_leaves_the_key_in_its_file() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sidecar");
    let port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--desktop",
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            data_dir.to_str().unwrap(),
        ],
        &[("DISPLAY", ":0")],
    );

    // The key out of the file in the Data Directory, which is the whole of how
    // anything under the app comes to hold one — and read back through the
    // server's own reader, so a key this test had invented for itself would open
    // nothing.
    let key = verkstead_server::key::WorkbenchKey::issued(&data_dir)
        .expect("the server writes its key as it starts");

    let landed = ureq::get(format!("{}/api/ui/repos", serving.url))
        .header("Cookie", key.cookie())
        .call()
        .expect("the workbench is served under the flag as it is without it");

    assert_eq!(
        landed.status().as_u16(),
        200,
        "the key in {} is the running server's, which is what the app opens its \
         window with",
        key.path().display()
    );

    let logged = uncoloured(&serving.stop());

    assert_eq!(
        workbench_field(&logged),
        serving.url,
        "the sidecar's line names the workbench address alone, got:\n{logged}"
    );
    assert!(
        !logged.contains(&key.secret()),
        "and the key is nowhere in what it logged, got:\n{logged}"
    );
}

/// **And a sidecar with nowhere to draw says the link after all**, because the
/// app the flag speaks for could not have started: Electron will not come up
/// without somewhere to put a window any more than a tray will, so a
/// `--desktop` run over SSH or in a container is a run whose caller opened a
/// window on nothing.
///
/// The address alone there would be the redacting-everywhere ADR-0015 turned
/// down: a machine serving a workbench whose only way in is a file nobody has
/// been told to read. So the sidecar takes the daemon's line exactly where it
/// has become the daemon — and the case this covers is the one case where there
/// is no app log for the secret to sit in, the app not being there.
///
/// **Linux's alone**, because it is the only platform where the answer can be
/// no: a Mac draws through the window server every logged-in session has and
/// says so nowhere, and a Windows runner is on a visible station like any other
/// process. Nothing about the fallback is Linux's own — it is the same branch
/// of the same function — so what the other two lose is the premise, not the
/// coverage. See `crates/server/src/display.rs`.
///
/// Said as empty rather than taken away, which is the same answer and one this
/// suite can give whatever the machine running it has exported: a name exported
/// without a value is no display, and GTK is no happier with it.
#[cfg(target_os = "linux")]
#[test]
fn a_sidecar_with_nowhere_to_draw_says_the_link_as_a_daemon_does() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sidecar");
    let port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--desktop",
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            data_dir.to_str().unwrap(),
        ],
        &[("DISPLAY", ""), ("WAYLAND_DISPLAY", "")],
    );

    let link = serving.login_link();
    let logged = uncoloured(&serving.stop());

    assert_eq!(
        workbench_field(&logged),
        link,
        "a sidecar nobody could have opened a window on should carry the whole \
         login link, got:\n{logged}"
    );
}

/// What the startup line said the workbench is: the whole login link where that
/// line is the handing over, and the address alone where the caller has already
/// done it.
///
/// The field rather than a substring of the line, because one of the two answers
/// is a prefix of the other: an address and the same address with a key on it
/// both `contains` the address.
fn workbench_field(logged: &str) -> String {
    logged
        .split("workbench=")
        .nth(1)
        .unwrap_or_else(|| panic!("the startup line says what the workbench is, got:\n{logged}"))
        .split_whitespace()
        .next()
        .expect("a field with a value")
        .to_owned()
}

/// And the flag changes the line and nothing else: what the app's sidecar serves
/// is what `verkstead serve` serves, from the same binary an agent then asks
/// with.
///
/// Every request here holds the key the server wrote into its Data Directory,
/// which is the one the app reads out of that file — see
/// [`Serve::cookie`].
#[test]
fn a_desktop_run_serves_the_workbench_and_answers_an_ask() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sidecar");
    let port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--desktop",
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            data_dir.to_str().unwrap(),
        ],
        &[],
    );

    let conversation = serving.asking_from(&repo_with_a_commit(tmp.path()));

    let waiting = ask(&serving, conversation, tmp.path());
    serving.await_answer(conversation, 1, ANSWER);

    let output = waiting.wait_with_output().unwrap();
    eprintln!(
        "verkstead ask stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "the ask should have been answered, got {:?}",
        output.status
    );

    let printed = String::from_utf8(output.stdout).unwrap();
    let response = Response::from_yaml(&printed)
        .unwrap_or_else(|error| panic!("stdout should be a Response: {error}\n{printed}"));
    assert_eq!(response.answers[0].selected, Some(1));

    serving.stop();
}

/// The flag is documented as the desktop app's and nobody else's: a human
/// reading the help of the verb a unit file starts has to be told this one is
/// not theirs to pass.
#[test]
fn the_help_says_the_desktop_flag_belongs_to_the_app() {
    let help = flowed(&stdout(&run(&["serve", "--help"])));

    for phrase in [
        "--desktop",
        "Run as the desktop app's sidecar",
        "The desktop app's flag and nobody else's",
    ] {
        assert!(
            help.contains(phrase),
            "`verkstead serve --help` should say {phrase:?}, got:\n{help}"
        );
    }
}

/// `help` with every run of whitespace flattened to one space.
///
/// clap wraps the help to a width, so a phrase a test is reading may have a
/// newline and a column of indentation somewhere in the middle of it.
fn flowed(help: &str) -> String {
    help.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn rust_log_overrides_the_default_filter() {
    let tmp = tempfile::tempdir().unwrap();
    let port = free_port();
    let mut serving = Serve::start(
        tmp.path(),
        port,
        &[
            "--listen",
            &format!("127.0.0.1:{port}"),
            "--data-dir",
            tmp.path().to_str().unwrap(),
        ],
        &[("RUST_LOG", "error")],
    );

    let logged = serving.stop();

    assert!(
        !logged.contains("listening"),
        "`RUST_LOG=error` should have silenced the startup line, got:\n{logged}"
    );
}

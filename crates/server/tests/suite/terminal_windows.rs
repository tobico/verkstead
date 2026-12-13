//! The console Verkstead opens a session on where the terminal is a
//! pseudoconsole, asked the way `terminal.rs` asks the other arm: by running
//! something on one and reading back what it says about the console it is on.
//!
//! The probe is `mode con`, which is how a program on Windows asks the console
//! underneath it how big it is — `stty` on the other arm — and `cmd.exe` is the
//! shortest way to it.
//!
//! **The width is what is asserted about, rather than the height.** A console
//! has a window and a buffer behind it, and `mode con` reports the buffer; how
//! tall a pseudoconsole's buffer is, is the console host's own business and not
//! something Verkstead asks for. How wide it is, is exactly what was asked for
//! — so a hundred columns is both the proof that the process is on Verkstead's
//! console rather than on whatever console the tests were started from, and the
//! proof that a resize reached it.
//!
//! And two things a pseudo-terminal needs no test for, because on Unix the
//! kernel is what does them: that reading ends when the session has gone, and
//! that a session that is dropped takes what it started with it. Both are this
//! arm's own work — a console closed behind the process on it, and a Job Object
//! — so both are asked here.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use verkstead_server::sandbox::Rendering;
use verkstead_server::terminal::{COLUMNS, Terminal};
use verkstead_server::terminals::busy;

/// How long to wait for something the probe says. Generously long: what is
/// being waited on is a process starting, and a first `powershell.exe` on a
/// cold runner is not quick.
const PATIENCE: Duration = Duration::from_secs(60);

/// The shell every Windows machine has, by name: `CreateProcessW` finds it in
/// the system directory whatever the environment says.
const CMD: &str = "cmd.exe";

/// And the one every Windows machine has that can start a process and say what
/// its id was — see [`a_child_that_is_dropped_takes_what_it_started_with_it`].
const POWERSHELL: &str = "powershell.exe";

/// What the environment of a probe is: the names nothing on Windows runs
/// without.
///
/// Said rather than inherited, because a rendering is the whole of what a
/// process is handed — see [`Rendering`] — and `cmd.exe` with no `SystemRoot`
/// is a shell that will not start. The test's own values, because what is being
/// asked about here is the console rather than what a session may reach.
const NEEDED: [&str; 10] = [
    "ComSpec",
    "PATH",
    "PATHEXT",
    "SystemDrive",
    "SystemRoot",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
];

/// What a session is on, said by the session.
///
/// A process with no console at all cannot answer `mode con` — there is no
/// `CON` device to ask — and one on the console the tests were started from
/// would answer with that console's width. So an answer of [`COLUMNS`] is a
/// console of this terminal's own, opened at the size Verkstead opens one at.
#[tokio::test]
async fn a_session_is_started_on_a_console_of_its_own() {
    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");

    let mut child = terminal
        .spawn(&shell("mode con & echo asked"))
        .expect("a shell to run on it");

    let said = until(&terminal, |said| said.contains("asked")).await;

    assert_eq!(
        widths(&said).last().copied(),
        Some(COLUMNS),
        "the session should be on a console of its own, {COLUMNS} columns across, \
         and it said: {said:?}"
    );

    let _ = child.wait().await;
}

/// The size a session starts at, and the size it is at afterwards.
///
/// Both read from inside, because the size a console is set to and the size the
/// program on it is told about are two different things: a resize nothing was
/// told about is a window that changed for the watcher and for nobody else.
///
/// The probe asks again and again rather than once, because there is no signal
/// on this platform to wait for: a program on a console learns that its window
/// changed by asking the console.
#[tokio::test]
async fn resizing_a_console_is_something_the_session_on_it_is_told() {
    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");

    let mut child = terminal
        .spawn(&shell(
            "for /l %i in (1,0,1) do @(mode con & ping -n 2 127.0.0.1 >nul)",
        ))
        .expect("a shell to run on it");

    let said = until(&terminal, |said| widths(said).contains(&COLUMNS)).await;
    assert!(
        widths(&said).contains(&COLUMNS),
        "a session should start on a console {COLUMNS} columns across, \
         and it said: {said:?}"
    );

    terminal.resize(132, 43).expect("the window to be resized");

    let said = until(&terminal, |said| widths(said).contains(&132)).await;
    assert!(
        widths(&said).contains(&132),
        "the session should have been told its window is now 132 across, \
         and it said: {said:?}"
    );

    let _ = child.start_kill();
    let _ = child.wait().await;
}

/// What the relay reads, and what says there is nothing left to read.
///
/// The whole of the first criterion in one loop, because on this platform the
/// two are one thing: a pseudoconsole's host keeps writing until the console is
/// closed, and the console is closed once the process on it has gone. So a read
/// that answers `Ok(0)` is a session that ended, and the text before it is what
/// the session printed.
#[tokio::test]
async fn what_a_session_printed_arrives_and_then_the_reading_ends() {
    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");

    let mut child = terminal
        .spawn(&shell("echo printed-on-a-console"))
        .expect("a shell to run on it");

    let said = until(&terminal, |said| said.contains("printed-on-a-console")).await;

    assert!(
        said.contains("printed-on-a-console"),
        "what the session printed should reach the read, and it said: {said:?}"
    );

    let ended = tokio::time::timeout(PATIENCE, drained(&terminal))
        .await
        .expect("the reading to end once the console has been closed behind the session");

    assert_eq!(
        ended, 0,
        "a read after the session has gone and the console is closed is the end \
         of what there is to read"
    );

    let _ = child.wait().await;
}

/// And what an ended session leaves behind, which is nothing.
///
/// A child that started a child of its own: dropping the [`Child`] closes the
/// last handle to the Job both are in, and a Job with no handles left kills
/// what is in it. Asked of Windows itself rather than of Verkstead — `tasklist`
/// is what says whether a process id is anybody — because what is being tested
/// is that the promise holds outside this process.
///
/// **Not one cmdlet in the probe**, the rule `sessions_windows.rs`'s stand-ins
/// are written by: the first cmdlet a runner looks up sends PowerShell through
/// its modules for minutes, and this probe printed nothing inside [`PATIENCE`]
/// on a slow one (run 40809146920). So the framework does what `Start-Process`,
/// `Write-Output` and `Start-Sleep` did — `Process.Start`, which shell-executes
/// the way `Start-Process` does, `[Console]::Out` and `Thread.Sleep`.
///
/// [`Child`]: verkstead_server::terminal::Child
#[tokio::test]
async fn a_child_that_is_dropped_takes_what_it_started_with_it() {
    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");

    let mut probe = probing(POWERSHELL);

    probe
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-Command")
        .arg(
            "$started = [System.Diagnostics.Process]::Start('powershell.exe', \
             '-NoProfile -Command [System.Threading.Thread]::Sleep(600000)'); \
             [Console]::Out.WriteLine('grandchild ' + $started.Id); \
             [System.Threading.Thread]::Sleep(600000)",
        );

    let child = terminal.spawn(&probe).expect("a shell to run on it");

    let session = child.id().expect("a started session has a process id");

    let said = until(&terminal, |said| said.contains("grandchild ")).await;

    let grandchild = said
        .split_once("grandchild ")
        .and_then(|(_, rest)| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();

            digits.parse::<u32>().ok()
        })
        .unwrap_or_else(|| panic!("the probe should have said what it started: {said:?}"));

    drop(child);

    for running in [session, grandchild] {
        assert!(
            gone(running).await,
            "a dropped child should have taken process {running} with it, and \
             the probe said: {said:?}"
        );
    }
}

/// The probe as a terminal is given one: a shell running `script`, with the
/// environment nothing on Windows runs without — see [`NEEDED`].
fn shell(script: &str) -> Rendering {
    let mut probe = probing(CMD);

    probe.arg("/c").arg(script);

    probe
}

/// And what every probe here has in common: `program`, and the environment it
/// takes to run at all.
fn probing(program: &str) -> Rendering {
    let mut probe = Rendering::running(program);

    for name in NEEDED {
        if let Some(value) = std::env::var_os(name) {
            probe.set(name, value);
        }
    }

    probe
}

/// Every width `mode con` has reported in `said`, in the order it reported
/// them.
///
/// Read out of the whole text rather than line by line, because what arrives
/// off a console is a drawing of one: the numbers are in it, with whatever the
/// console host wrote around them.
fn widths(said: &str) -> Vec<u16> {
    said.match_indices("Columns:")
        .filter_map(|(at, field)| {
            let rest = &said[at + field.len()..];
            let digits: String = rest
                .chars()
                .skip_while(|character| character.is_whitespace())
                .take_while(char::is_ascii_digit)
                .collect();

            digits.parse().ok()
        })
        .collect()
}

/// Read the terminal until what has arrived on it satisfies `enough`, and hand
/// back the whole of it — or give up, saying what did arrive.
async fn until(terminal: &Terminal, enough: impl Fn(&str) -> bool) -> String {
    let deadline = Instant::now() + PATIENCE;
    let mut said = String::new();
    let mut buffer = [0u8; 4096];

    while !enough(&said) {
        let read = tokio::time::timeout(
            deadline.saturating_duration_since(Instant::now()),
            terminal.read(&mut buffer),
        )
        .await
        .unwrap_or_else(|_| panic!("the session never said it. It said: {said:?}"))
        .expect("the terminal to be readable");

        assert!(read > 0, "the session ended having said: {said:?}");

        said.push_str(&String::from_utf8_lossy(&buffer[..read]));
    }

    said
}

/// Read the terminal to its end, and hand back what the last read answered.
async fn drained(terminal: &Terminal) -> usize {
    let mut buffer = [0u8; 4096];

    loop {
        let read = terminal
            .read(&mut buffer)
            .await
            .expect("the terminal to be readable");

        if read == 0 {
            return read;
        }
    }
}

/// Whether process `running` is no longer on this machine, waited for.
///
/// Waited for rather than asked once: a Job kills what is in it, and a kill is
/// something the machine gets round to rather than something that has already
/// happened when the handle closes.
async fn gone(running: u32) -> bool {
    let deadline = Instant::now() + PATIENCE;

    while Instant::now() < deadline {
        let listed = Command::new("tasklist.exe")
            .arg("/fi")
            .arg(format!("PID eq {running}"))
            .output()
            .expect("tasklist is part of Windows");

        // Which is what `tasklist` says of a filter that matched nothing — and
        // the id itself is what it prints when it matched.
        if !String::from_utf8_lossy(&listed.stdout).contains(&running.to_string()) {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    false
}

/// The real opencode on a real pseudoconsole, saying what it is doing.
///
/// **The one thing about the opencode 2 port that only this platform can
/// show.** What an OpenCode session's at-work reading stands on is an operating
/// system command numbered 7501 that opencode writes whenever what it is doing
/// changes — see the server's `escapes`, measured against a pseudo-terminal on
/// Linux. A pseudoconsole is not a pseudo-terminal: the console host redraws
/// rather than passes bytes through, and what arrives is chunked its way rather
/// than the kernel's. So the question here is whether those reports arrive at
/// all, and arrive whole enough to read.
///
/// **Ignored, because it runs the real thing.** It wants an `opencode` on the
/// `PATH`, a network, and a model's patience — which is what every other test
/// in this suite is written to avoid needing. It is the Windows pass's own
/// instrument: run it by hand with
/// `cargo test -p verkstead-server --test suite -- --ignored the_real_opencode`.
///
/// **Read in small bites on purpose.** The buffer is 64 bytes, far under the
/// length of one report, so a sequence falling across two reads is the ordinary
/// case here rather than a rare one — which is the half of the reader that a
/// console's own chunking is most likely to break. What it printed is counted
/// and said at the end, so a run that happened not to split one says so.
#[tokio::test]
#[ignore = "runs the real opencode against a real model: an install, a network and a minute"]
async fn the_real_opencode_reports_its_state_on_a_pseudoconsole() {
    let opencode = the_real_opencode();
    let home = somewhere();
    let project = a_git_directory(home.path());

    // The model is not on opencode 2's line at all — it is the `model` key of
    // the configuration the session is given (see the server's `sessions`), so
    // the one this is driven on goes in the account this probe makes.
    let config = home.path().join("config").join("opencode");
    std::fs::create_dir_all(&config).expect("a config directory under a temporary home");
    std::fs::write(
        config.join("opencode.json"),
        format!("{{\n  \"model\": \"{THE_FREE_MODEL}\"\n}}\n"),
    )
    .expect("a configuration naming the model");

    let mut running = probing(&opencode.to_string_lossy());

    // The line Verkstead builds for an OpenCode session, and nothing else:
    // `--standalone` so that it runs a private server rather than reaching the
    // machine's background service, `--auto` for the approvals, and the Brief
    // under `--prompt`.
    running
        .arg("--standalone")
        .arg("--auto")
        .arg("--prompt")
        .arg("Say hello, then stop.")
        .starting_in(project.clone());

    // An account of this probe's own, so that nothing of the human's is read or
    // written: the five XDG names opencode resolves its own directories from,
    // and the Windows four a program on this platform reads a home out of.
    for (name, value) in [
        ("HOME", home.path().to_owned()),
        ("USERPROFILE", home.path().to_owned()),
        ("APPDATA", home.path().join("roaming")),
        ("LOCALAPPDATA", home.path().join("local")),
        ("TEMP", home.path().join("temp")),
        ("TMP", home.path().join("temp")),
        ("XDG_CONFIG_HOME", home.path().join("config")),
        ("XDG_DATA_HOME", home.path().join("data")),
        ("XDG_CACHE_HOME", home.path().join("cache")),
        ("XDG_STATE_HOME", home.path().join("state")),
    ] {
        std::fs::create_dir_all(&value).expect("a directory under a temporary home");
        running.set(name, value);
    }

    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");
    let mut child = terminal
        .spawn(&running)
        .expect("the opencode on this machine to start on a pseudoconsole");

    let reports = reported(&terminal).await;

    let _ = child.start_kill();
    let _ = child.wait().await;

    let states: Vec<&str> = reports
        .said
        .iter()
        .filter_map(|payload| field(payload, "state"))
        .collect();

    assert!(
        states.iter().any(|state| *state == "working"),
        "opencode should have reported itself at work, and it reported: {:?}",
        reports.said,
    );
    assert!(
        states
            .iter()
            .any(|state| *state == "idle" || *state == "clear"),
        "and then reported itself done, which is what ends a session: {:?}",
        reports.said,
    );
    assert!(
        reports
            .said
            .iter()
            .any(|payload| field(payload, "id").is_some_and(|id| id.starts_with("ses_"))),
        "and named the store row it put the session in: {:?}",
        reports.said,
    );

    // Not an assertion: a console that happened to hand every report over whole
    // is a run that proved less than it could, and what says which run this was
    // is this line.
    println!(
        "{} reports off a pseudoconsole, {} of them split across reads",
        reports.said.len(),
        reports.split,
    );
}

/// What that probe is driven on: the model opencode's own gateway answers for
/// without a login, measured on 2.4.4 on this machine.
const THE_FREE_MODEL: &str = "opencode/big-pickle";

/// The opencode this machine has: `%VERKSTEAD_TEST_OPENCODE%` where that names
/// one, and otherwise the first `opencode` on the `PATH` that is a file.
///
/// **`where.exe` is no good here, and why is worth writing down.** Asked for
/// `opencode.cmd` on a machine whose npm prefix is on the `PATH` it answered
/// *Could not find files*, and asked to search that directory outright it
/// answered **Access is denied** — while opening the file by its full path
/// works and listing the directory works. A session is a local account of
/// Verkstead's own and what it reaches is what that account was granted, which
/// here is the one directory and not the human's profile above it: enough to
/// open a name, not enough for a search that walks down to it. Verkstead's own
/// resolving never searches — it joins the name and each `%PATHEXT%` extension
/// onto each entry and asks whether that file is there (see the server's
/// `sandbox::open`) — so it finds what `where.exe` cannot, and this does the
/// same crude thing rather than lean on a program that cannot answer.
///
/// A machine with no opencode fails here with the line that says so, rather
/// than timing out on a console with nothing on it.
fn the_real_opencode() -> PathBuf {
    if let Some(said) = std::env::var_os(THE_OPENCODE_TO_DRIVE) {
        let said = PathBuf::from(said);

        assert!(
            said.is_file(),
            "{THE_OPENCODE_TO_DRIVE} names {said:?}, and there is no such file",
        );

        return said;
    }

    let path = std::env::var_os("PATH").expect("a `PATH` to look along");

    std::env::split_paths(&path)
        .flat_map(|directory| {
            // The three spellings npm's own install leaves, in the order this
            // platform would try them: the batch file is the one it runs, and
            // the extensionless shim beside it is a script for a Unix shell.
            [".CMD", ".cmd", ".exe", ""]
                .into_iter()
                .map(move |extension| directory.join(format!("opencode{extension}")))
        })
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| {
            panic!(
                "this test runs the real opencode and there is none on the `PATH`: \
                 install it with `npm install -g @opencode/cli`, or name one in \
                 {THE_OPENCODE_TO_DRIVE}",
            )
        })
}

/// And the name that says which one to drive, for a machine whose opencode is
/// not on the `PATH` the tests are run with.
const THE_OPENCODE_TO_DRIVE: &str = "VERKSTEAD_TEST_OPENCODE";

/// A git repository for it to run in, under `home`.
///
/// opencode takes a snapshot of the directory it is started in before it does
/// anything, and a directory git knows nothing about is one it has nothing to
/// snapshot.
fn a_git_directory(home: &Path) -> PathBuf {
    let project = home.join("project");

    std::fs::create_dir_all(&project).expect("a project directory under a temporary home");

    for args in [
        vec!["init", "--initial-branch", "main"],
        vec!["config", "user.email", "tests@verkstead.invalid"],
        vec!["config", "user.name", "Verkstead Tests"],
        vec!["commit", "--allow-empty", "-m", "first"],
    ] {
        let run = Command::new("git")
            .current_dir(&project)
            .args(&args)
            .output()
            .expect("git is on the `PATH` of a machine running these tests");

        assert!(run.status.success(), "git {args:?} failed in {project:?}");
    }

    project
}

/// A temporary directory that outlives the probe reading from it.
fn somewhere() -> tempfile::TempDir {
    tempfile::tempdir().expect("a temporary directory")
}

/// Every 7501 report a terminal handed over, and how many of them arrived in
/// pieces.
struct Reports {
    /// The payload of each, in the order they arrived: the text between
    /// `ESC ] 7501 ;` and the terminator.
    said: Vec<String>,

    /// And how many of those were still being written when a read ended, which
    /// is what the reader's own held-over buffer is for.
    split: usize,
}

/// Read the terminal until opencode says it is done, collecting what it said
/// about itself on the way.
///
/// Sixty-four bytes a read, which is the point: see the test above.
async fn reported(terminal: &Terminal) -> Reports {
    const OPENER: &str = "\x1b]7501;";

    let deadline = Instant::now() + THE_MODELS_PATIENCE;
    let mut buffer = [0u8; 64];
    let mut held = String::new();
    let mut reports = Reports {
        said: Vec::new(),
        split: 0,
    };

    loop {
        let read = match tokio::time::timeout(
            deadline.saturating_duration_since(Instant::now()),
            terminal.read(&mut buffer),
        )
        .await
        {
            Ok(Ok(0)) | Err(_) => break,
            Ok(Ok(read)) => read,
            Ok(Err(trouble)) => panic!("the terminal should be readable: {trouble}"),
        };

        held.push_str(&String::from_utf8_lossy(&buffer[..read]));

        // Every whole report in what is held, taken out of it; what is left is
        // the beginning of one whose rest has not arrived, which is exactly
        // what the server's own reader holds across a read.
        while let Some(at) = held.find(OPENER) {
            let rest = &held[at + OPENER.len()..];

            let Some(end) = rest.find('\x1b').or_else(|| rest.find('\x07')) else {
                reports.split += 1;
                break;
            };

            reports.said.push(rest[..end].to_owned());
            held = held[at + OPENER.len() + end..].to_owned();
        }

        if reports.said.iter().any(|payload| {
            matches!(field(payload, "state"), Some("idle") | Some("clear"))
                && payload.contains("id=ses_")
        }) {
            break;
        }
    }

    reports
}

/// How long the model has to answer before this gives up on it.
const THE_MODELS_PATIENCE: Duration = Duration::from_secs(180);

/// One field of a report's payload, which is colon-separated `key=value`.
fn field<'a>(payload: &'a str, name: &str) -> Option<&'a str> {
    payload
        .split(':')
        .filter_map(|field| field.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

/// And what the server reads off a console to know whether somebody is working
/// in it, which on this platform is nothing at all.
///
/// A pseudoconsole has no foreground process group: there are no process groups
/// of the Unix kind here, and nothing in the API says which of the processes
/// attached to a console a keystroke is going to. So the terminal answers *I
/// cannot tell*, and the one caller reads that as busy — which is what makes
/// every close of a terminal on this platform ask first (ADR 0019, *Tabs and
/// groups*).
///
/// Asked with something really running on it, so that the answer is the
/// platform's rather than an empty console's.
#[tokio::test]
async fn a_console_says_nothing_about_what_is_in_front_of_it() {
    let mut terminal = Terminal::open().expect("this machine has pseudoconsoles");

    let mut child = terminal
        .spawn(&shell("echo asked & pause"))
        .expect("a shell to run on it");

    until(&terminal, |said| said.contains("asked")).await;

    assert_eq!(
        terminal.foreground(),
        None,
        "a pseudoconsole has no foreground process group to read",
    );

    assert!(
        busy::of(&terminal, &busy::named(CMD)),
        "which is read as busy, so that every close here asks first",
    );

    let _ = child.start_kill();
    let _ = child.wait().await;
}

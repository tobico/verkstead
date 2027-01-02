//! Which release of a harness is on this machine, asked of the harness itself
//! and remembered for the press that asked.
//!
//! **One harness has a release worth reading, and that is opencode.** The
//! OpenCode backend was ported from the 1.x line to the 2.x one and the 1.x
//! launch arm went with it — the model came off the line, the store's tables
//! moved, the login stopped being a file — so a session started on a 1.x
//! binary would not fail at the launch but several minutes later, somewhere
//! strange. What is asked of the other four is nothing: they have no two lines
//! to tell apart.
//!
//! **Read off the real binaries.** `opencode --version` prints one line on
//! standard output and exits 0 on both lines, and the two lines print it
//! differently:
//!
//! - opencode **1.19.6**, the last of the 1.x line, prints `1.19.6`;
//! - opencode **2.3.0** prints `opencode v2.3.0`.
//!
//! So what is read is a version with an `opencode` and a `v` in front of it
//! where they are there, and nothing else is read at all — see [`said`], whose
//! strictness is the whole of what keeps this from putting a release on the
//! record off a program that is not opencode.
//!
//! **Plain `--version`, with no `--standalone` beside it.** Every other
//! invocation Verkstead makes of opencode 2 carries that flag, because opencode
//! 2 talks to a background service of the human's otherwise (see
//! [`crate::opencode`]). This one does not, for two reasons: `--version` starts
//! no service — measured on 2.3.0, where it left no `opencode serve --service`
//! behind — and the flag is exactly what this probe cannot assume, the binary
//! it is asking about possibly being one that has never heard of it.
//!
//! **In a home of Verkstead's own.** `opencode --version` writes its whole
//! directory skeleton before it answers — `opencode/` under each of the four
//! XDG bases, and `repos/`, `log/` and `bin/` inside them — so the probe is
//! given the four variables pointed into one directory under the Data
//! Directory (see [`crate::sandbox::Homes::probing`]). Nothing of the human's
//! home is touched, and nothing of any account's: this is a question about the
//! install rather than about an account, and the answer is the same whichever
//! account would have been run under it.
//!
//! **Asked once per press, and remembered in between.** The reading is a
//! process spawned, which is not something a Profile list being drawn can
//! afford — so it follows the sign-out check exactly (see
//! [`crate::logins::asked`]): a press that would start a session asks, every
//! read of a Profile after it uses what was put down, and the next press asks
//! again. Asking again is what lets a human refused over a 1.x install go and
//! update it and have the next press go through, rather than the one after a
//! restart.
//!
//! **And asked again every poll by the dependencies step**, which is the one
//! reader of this that is not a press — see [`read`]. What that step says is
//! whether this machine has what a session needs, and for opencode having it
//! means having a 2.x: a row that ticked on a 1.x install would be a wizard
//! calling this machine ready for work the first press refuses. It asks
//! blocking and remembers nothing, because somebody is standing at that step
//! waiting for an install to land.
//!
//! **What it feeds is three things.** A Profile whose harness answered 1.x is
//! [`Broken::HarnessTooOld`] on its row and the press that would have started
//! a session under it is refused by name, the way every broken Profile is. The
//! dependencies step's OpenCode row says the install is there and is the wrong
//! line, and the setup that replaces it is the upgrade path the port left
//! (ADR-0016's *Installing what is missing*). And every session's record names
//! the release that ran it — see [`crate::store::RanUnder`] — which is what
//! makes a behaviour measured off a transcript attributable to a release
//! afterwards.
//!
//! **Neither answer is a new suspicion.** A harness this box has not got, and
//! one that answered with no version in it, leave the reading as it was: those
//! are the dependencies step's finding and the existing readings', and this
//! module adds nothing to them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use verkstead_render::Broken;
use verkstead_schema::Nudge;

use crate::AppState;
use crate::nudge::Nudges;
use crate::sessions::Agents;
use crate::store;
use crate::unseen::Unseen;

/// How long one `--version` is waited on before it is given up and killed:
/// **ten seconds**.
///
/// opencode 2.3.0 answers in well under one, the first run of a fresh probe
/// home spending most of that making the skeleton above. The bound is for the
/// binary that hangs — a shim that goes to a network to work out which native
/// package it is — and what waits on this is a press.
const LIMIT: Duration = Duration::from_secs(10);

/// How often the blocking reading looks to see whether it has answered yet —
/// see [`read`], which has no runtime to hand the waiting to.
const TICK: Duration = Duration::from_millis(25);

/// What the harness is asked, which is the whole of the command line.
const VERSION: &str = "--version";

/// The release of one harness, as it answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Release {
    /// The version itself, with whatever the harness printed in front of it
    /// taken off: `2.3.0` for an `opencode v2.3.0`, and `1.19.6` for a
    /// `1.19.6`. What goes on a session's record, and so what a human reads
    /// beside a run months later.
    pub(crate) version: String,

    /// And its major, which is the whole of what any judgement here is made
    /// on: the 1.x line is refused and every line after it is run.
    pub(crate) major: u64,
}

impl Release {
    /// Whether a session may be launched on this release at all.
    ///
    /// The 1.x line and nothing else is refused. A release numbered 3 is run
    /// rather than refused: what Verkstead knows about it is nothing, and
    /// refusing every release it has not been told about would be a Verkstead
    /// that stopped working the day opencode shipped one.
    pub(crate) fn runnable(&self) -> bool {
        self.major >= 2
    }

    /// What is wrong with a Profile whose harness is this release, or `None`
    /// where nothing is.
    fn broken(&self) -> Option<Broken> {
        (!self.runnable()).then_some(Broken::HarnessTooOld)
    }
}

/// What each harness on this machine last answered, by the type that runs it.
///
/// **By the type rather than by the Profile**, which every other per-Profile
/// harness reading is keyed by. A release is a fact about the install, and
/// there is one install of each per machine: a reading per Profile would be the
/// same process spawned once a row. A Profile not bound here is no exception —
/// its account is fetched into a copy and run on *this* machine's binary.
///
/// Shared across every clone of the server's state, so that the press that
/// asked and the read that draws the row are looking at the one answer.
#[derive(Clone, Default)]
pub(crate) struct Releases {
    held: Arc<Mutex<HashMap<store::AgentType, Release>>>,
}

impl Releases {
    /// What has been put down, for the rows read off it — see
    /// [`crate::profiles`].
    pub(crate) fn held(&self) -> HashMap<store::AgentType, Release> {
        self.held
            .lock()
            .expect("the release register is not poisoned")
            .clone()
    }

    /// And what one harness last answered, or `None` where nothing has asked
    /// it yet.
    fn of(&self, agent_type: store::AgentType) -> Option<Release> {
        self.held
            .lock()
            .expect("the release register is not poisoned")
            .get(&agent_type)
            .cloned()
    }

    /// Which release ran, or is about to run, a session of `agent_type` — the
    /// answer a press put down, or one asked for now where no press has.
    ///
    /// **Asked here where nothing has asked yet**, because the record is what
    /// this feeds and most sessions are started by a runner working a backlog
    /// rather than by somebody pressing Start: a release left off every
    /// unattended session's record would be a record that named the release
    /// only for the runs a human watched. One spawn per harness per server,
    /// and the press's own answer every time after.
    ///
    /// `None` for a harness with no release to read, one this box has not
    /// got, and one that answered with no version in it — none of which is a
    /// session refused: see the module note.
    pub(crate) async fn ran(
        &self,
        agents: &Arc<Agents>,
        nudges: &Nudges,
        agent_type: store::AgentType,
    ) -> Option<Release> {
        if !reads_a_release(agent_type) {
            return None;
        }

        if let Some(release) = self.of(agent_type) {
            return Some(release);
        }

        let release = probed(agents, agent_type).await?;
        self.found(nudges, agent_type, release.clone());

        Some(release)
    }

    /// Put down what `agent_type`'s harness answered, and say so to every
    /// device where a Profile's row reads differently for it.
    ///
    /// A harness that did not answer leaves what is there: see the module
    /// note. So a reading is replaced by a reading and never by a silence,
    /// which is what keeps an install upgraded between presses from being
    /// forgotten by a press that could not reach it.
    fn found(&self, nudges: &Nudges, agent_type: store::AgentType, release: Release) {
        let moved = {
            let mut held = self
                .held
                .lock()
                .expect("the release register is not poisoned");

            held.insert(agent_type, release.clone()) != Some(release)
        };

        if moved {
            nudges.announce_here(Nudge::Profiles);
        }
    }
}

/// Which harnesses are a release worth asking about — see the module note.
pub(crate) fn reads_a_release(agent_type: store::AgentType) -> bool {
    agent_type == store::AgentType::OPENCODE
}

/// Which release the harness at `program` is, read now and read blocking,
/// against the probe home under `data_dir`.
///
/// **The dependencies step's own asker**, where everything above is a press's.
/// The wizard's first step asks whether this machine has what a session needs,
/// and for opencode having it means having a 2.x — so the row is read off the
/// same `--version` the press is, rather than off a second rule of its own.
/// See [`crate::onboarding::Machine::rows`].
///
/// **Blocking rather than remembered**, which is the other half of how it
/// differs. The step is polled while somebody stands at it waiting for an
/// install to land, and a reading put down once would be a row that went on
/// saying *1.x* over the 2.x the press had just installed. So it is asked
/// again every poll, the way the `PATH` is walked and the way `bwrap` is run
/// again every poll — see [`crate::onboarding::trivially`].
///
/// `None` where nothing could answer, exactly as above: a program that could
/// not be run, one that did not answer within [`LIMIT`], and one whose answer
/// carried no version. None of those is a row under suspicion. A program that
/// outran the bound is killed **and waited on**, because this one is polled
/// rather than asked once.
pub(crate) fn read(program: &Path, data_dir: &Path) -> Option<Release> {
    let probing = crate::sandbox::probing(data_dir);

    // Made first, for [`probed`]'s reason: it is the directory the probe is
    // started *in* as well as the one it writes under.
    if let Err(why) = std::fs::create_dir_all(&probing) {
        tracing::warn!(
            error = ?why,
            probing = %probing.display(),
            "the directory a harness is asked its release in could not be made, so no release \
             was read",
        );

        return None;
    }

    let mut command = std::process::Command::new(program);

    command
        .arg(VERSION)
        .current_dir(&probing)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .unseen();

    for (name, at) in probe_home(&probing) {
        command.env(name, at);
    }

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(why) => {
            tracing::warn!(
                error = ?why,
                program = %program.display(),
                "a harness could not be run to read which release it is",
            );

            return None;
        }
    };

    // The same bound the press's reading has, kept by looking rather than by a
    // timer: there is no runtime under this one to hand the waiting to. What
    // the harness printed is read after it has exited, which is what one line
    // on a pipe allows — a program that filled the pipe instead would be one
    // this waits out and kills, and a `--version` is not that program.
    let deadline = Instant::now() + LIMIT;

    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,

            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();

                // And reaped, which the kill alone does not do: `Child` has no
                // `Drop` of its own, so a harness killed and not waited on is
                // left in the process table for the life of the server — and
                // this is the asker a wizard polls, every half second, for as
                // long as somebody stands at the step. See
                // [`crate::opencode::bounded`], which is the same pair.
                let _ = child.wait();

                tracing::warn!(
                    program = %program.display(),
                    seconds = LIMIT.as_secs(),
                    "a harness did not say which release it is in time",
                );

                return None;
            }

            Ok(None) => std::thread::sleep(TICK),

            Err(why) => {
                tracing::warn!(
                    error = ?why,
                    program = %program.display(),
                    "a harness being asked which release it is could not be waited on",
                );

                return None;
            }
        }
    }

    let output = child.wait_with_output().ok()?;

    if !output.status.success() {
        tracing::warn!(
            program = %program.display(),
            status = %output.status,
            "a harness refused to say which release it is",
        );

        return None;
    }

    said(&String::from_utf8_lossy(&output.stdout))
}

/// The home a `--version` is run against, as the variables that say so.
///
/// One list rather than one per asker: opencode writes its whole skeleton
/// before it answers, and two askers pointing it at two directories would be
/// two of those under one Data Directory for one question. See
/// [`crate::sandbox::probing`].
fn probe_home(probing: &Path) -> [(&'static str, PathBuf); 4] {
    // **Absolute**, because the probe is started *in* this directory as well as
    // pointed at it: a Data Directory named relatively — `--data-dir .`, which
    // is what a checkout is run from — would otherwise have the harness resolve
    // each of these against the one it was started in and write the skeleton a
    // directory deeper than anybody asked for.
    let probing = std::path::absolute(probing).unwrap_or_else(|_| probing.to_owned());

    [
        ("XDG_CONFIG_HOME", probing.join("config")),
        ("XDG_DATA_HOME", probing.join("data")),
        ("XDG_CACHE_HOME", probing.join("cache")),
        ("XDG_STATE_HOME", probing.join("state")),
    ]
}

/// Ask the harness each of `profiles` runs which release it is, before a press
/// starts a session under one, and remember the answer for its row.
///
/// **Nothing is refused here.** The answer is put down where every reading of
/// a Profile finds it, and the press reads its Profiles after this, so a 1.x
/// install is refused by the rule every broken Profile is refused by.
///
/// Asked once per harness however many Profiles run it, for
/// [`crate::profiles::entries`]'s reason: a cluster's Profiles are every
/// device's accounts, and one spawn is not one per row.
pub(crate) async fn asked<'a>(
    state: &AppState,
    profiles: impl IntoIterator<Item = &'a store::Profile>,
) {
    let Some(agents) = state.sessions.agents() else {
        return;
    };

    let mut asking: Vec<store::AgentType> = Vec::new();

    for profile in profiles {
        let agent_type = profile.agent_type();

        if reads_a_release(agent_type) && !asking.contains(&agent_type) {
            asking.push(agent_type);
        }
    }

    for agent_type in asking {
        if let Some(release) = probed(&agents, agent_type).await {
            state
                .sessions
                .releases()
                .found(&state.nudges, agent_type, release);
        }
    }
}

/// What is wrong with a Profile of `agent_type` for the release its harness is
/// on, or `None` where nothing is — the reading [`crate::profiles::broken`]
/// takes.
///
/// A harness nothing has read a release off is nothing wrong: a press is what
/// reads one, and a row drawn before any press has is a row with one reading
/// fewer rather than a Profile under suspicion.
pub(crate) fn too_old(
    releases: &HashMap<store::AgentType, Release>,
    agent_type: store::AgentType,
) -> Option<Broken> {
    releases.get(&agent_type).and_then(Release::broken)
}

/// Run the harness of `agent_type` with `--version` and read what it said.
///
/// `None` where nothing could answer: a harness this box has not got, one that
/// could not be run, one that did not answer within [`LIMIT`], and one whose
/// answer carried no version — see [`said`].
async fn probed(agents: &Arc<Agents>, agent_type: store::AgentType) -> Option<Release> {
    let program = {
        let agents = agents.clone();
        tokio::task::spawn_blocking(move || agents.harness_program(agent_type))
            .await
            .ok()
            .flatten()?
    };

    let probing = agents.probing();

    // Made before the harness is run rather than left to it: it is the
    // directory the probe is started *in* as well as the one it writes under,
    // and a current directory that is not there is a spawn that fails.
    let made = {
        let probing = probing.clone();
        tokio::task::spawn_blocking(move || std::fs::create_dir_all(&probing)).await
    };

    if !matches!(made, Ok(Ok(()))) {
        tracing::warn!(
            probing = %probing.display(),
            "the directory a harness is asked its release in could not be made, so no release \
             was read",
        );

        return None;
    }

    let printed = asking(&program, &probing, LIMIT).await?;

    said(&printed)
}

/// `program --version`, run against the probe home at `probing` and waited on
/// for `limit`. What it printed on standard output, or `None` where it did not
/// answer well.
async fn asking(program: &Path, probing: &Path, limit: Duration) -> Option<String> {
    let mut command = tokio::process::Command::new(program);

    command
        .arg(VERSION)
        .envs(probe_home(probing))
        .current_dir(probing)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .unseen();

    let output = match tokio::time::timeout(limit, command.output()).await {
        Ok(Ok(output)) => output,

        Ok(Err(why)) => {
            tracing::warn!(
                error = ?why,
                program = %program.display(),
                "a harness could not be run to read which release it is",
            );

            return None;
        }

        Err(_) => {
            tracing::warn!(
                program = %program.display(),
                seconds = limit.as_secs(),
                "a harness did not say which release it is in time",
            );

            return None;
        }
    };

    if !output.status.success() {
        tracing::warn!(
            program = %program.display(),
            status = %output.status,
            "a harness refused to say which release it is",
        );

        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The release in what a harness printed, or `None` where there is none in it.
///
/// **The first line that is a release, rather than the first line.** opencode
/// puts a banner about an update on standard output ahead of what was asked
/// for — `crate::models` reads its listing past the same one — so a reading
/// that took the first line and stopped would be a reading that failed on the
/// day a release shipped. A banner is not a version, so what is skipped is
/// skipped by [`version`]'s own strictness rather than by a list of banners.
fn said(printed: &str) -> Option<Release> {
    printed.lines().find_map(version)
}

/// One line read as a release, or `None` where it is not one.
///
/// **Strict, because this is what decides whether a Profile is refused.** An
/// `opencode` word and then a `v` are taken off the front where they are
/// there, and the rest has to be a version and nothing else: one word, a
/// number, and then any number of `.`-separated numbers, ending there or at a
/// `-` or `+` that a pre-release or a build would follow.
///
/// So `1.19.6` and `opencode v2.3.0` are the two releases above, `2.5.0-rc.1`
/// is a 2, and `GNU bash, version 5.2.37(1)-release` is nothing at all —
/// which is the case that matters: a program standing where the harness goes
/// that answers `--version` its own way is read as no answer rather than as a
/// release, and no answer is a Profile left exactly as it was.
fn version(line: &str) -> Option<Release> {
    let line = line.trim();

    // The harness's own name in front of the version, which is how opencode 2
    // prints one and opencode 1 does not.
    let line = match line.split_once(char::is_whitespace) {
        Some((first, rest)) if first.eq_ignore_ascii_case("opencode") => rest.trim(),
        _ => line,
    };

    // And the `v` opencode 2 puts on it. Taken off only in front of a digit,
    // so that a word beginning with a `v` is not read as a version.
    let version = match line.strip_prefix('v') {
        Some(rest) if rest.starts_with(|first: char| first.is_ascii_digit()) => rest,
        _ => line,
    };

    if version.contains(char::is_whitespace) {
        return None;
    }

    // Where the numbers stop, which is the end of it or the `-` of a
    // pre-release or the `+` of a build.
    let numbers = version
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(version.len());

    if !matches!(
        version.as_bytes().get(numbers),
        None | Some(b'-') | Some(b'+')
    ) {
        return None;
    }

    let mut parts = version[..numbers].split('.');
    let major: u64 = parts.next()?.parse().ok()?;

    // Every part has to be a number: a `2.3.` and a `2..3` are not versions,
    // and reading either as a 2 would be reading a release off a program that
    // prints something else.
    if !parts.all(|part| part.parse::<u64>().is_ok()) {
        return None;
    }

    Some(Release {
        version: version.to_owned(),
        major,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read off the two real binaries: opencode 1.19.6, the last of the 1.x
    /// line, and opencode 2.3.0.
    #[test]
    fn what_the_two_opencode_lines_print_is_read_as_their_releases() {
        assert_eq!(
            said("1.19.6\n"),
            Some(Release {
                version: "1.19.6".to_owned(),
                major: 1,
            }),
        );

        assert_eq!(
            said("opencode v2.3.0\n"),
            Some(Release {
                version: "2.3.0".to_owned(),
                major: 2,
            }),
        );
    }

    #[test]
    fn the_1x_line_is_the_only_one_refused() {
        assert_eq!(
            said("1.19.6").unwrap().broken(),
            Some(Broken::HarnessTooOld),
        );
        assert_eq!(said("opencode v2.3.0").unwrap().broken(), None);
        assert_eq!(said("opencode v2.4.2").unwrap().broken(), None);

        // A line Verkstead has never seen is run rather than refused: what it
        // knows about it is nothing, and nothing is not a reason to stop.
        assert_eq!(said("opencode v3.0.0").unwrap().broken(), None);
    }

    #[test]
    fn a_banner_in_front_of_the_version_is_read_past() {
        assert_eq!(
            said("\n\nUpdate available: 2.5.0\nopencode v2.3.0\n"),
            Some(Release {
                version: "2.3.0".to_owned(),
                major: 2,
            }),
            "the banner is not a version, so the release under it is the answer",
        );
    }

    #[test]
    fn a_pre_release_and_a_build_are_read_by_their_major() {
        assert_eq!(said("opencode v2.5.0-rc.1").unwrap().major, 2);
        assert_eq!(said("opencode v2.5.0+build.7").unwrap().major, 2);
        assert_eq!(said("1.20.0-beta").unwrap().major, 1);
    }

    #[test]
    fn what_is_not_a_version_is_no_answer_at_all() {
        for printed in [
            "",
            "\n \n",
            "GNU bash, version 5.2.37(1)-release",
            "opencode",
            "version 2.3.0",
            "v2.3.0 (built today)",
            "2.3.",
            "2..3",
            "two",
            "v-two",
        ] {
            assert_eq!(said(printed), None, "{printed:?} is not a release");
        }
    }

    #[test]
    fn a_harness_nothing_has_asked_is_nothing_wrong() {
        let mut releases = HashMap::new();

        assert_eq!(too_old(&releases, store::AgentType::OPENCODE), None);

        releases.insert(store::AgentType::OPENCODE, said("1.19.6").unwrap());

        assert_eq!(
            too_old(&releases, store::AgentType::OPENCODE),
            Some(Broken::HarnessTooOld),
        );
        assert_eq!(too_old(&releases, store::AgentType::CLAUDE), None);
    }

    #[test]
    fn opencode_is_the_one_harness_with_a_release_to_read() {
        assert!(reads_a_release(store::AgentType::OPENCODE));

        for agent_type in [
            store::AgentType::CLAUDE,
            store::AgentType::CODEX,
            store::AgentType::GROK,
            store::AgentType::AGY,
        ] {
            assert!(!reads_a_release(agent_type), "{agent_type:?}");
        }
    }
}

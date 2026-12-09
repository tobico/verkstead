//! The skills Verkstead ships, and how a session comes to be running one.
//!
//! A session's behaviour should be the product's rather than whatever happens
//! to be installed on the machine it runs on. So Verkstead carries its own
//! skills, embedded in the binary as the viewer is (ADR-0004) — the built-in
//! plugin [`built_in::VERKSTEAD`], whose one Skill Pack they are — writes them
//! out under the Data Directory at startup, and every sandbox reaches that
//! directory read-only — at [`INSIDE`] where a bind can make that path, and
//! where they were really written where none can. Nothing beside the
//! executable has to be there, and nothing of the host's is reachable for a
//! session to find — the checkout of the skills the host keeps for its own
//! agents is not inside at all.
//!
//! **A skill saying where another one is says where it really is.** Two of them
//! send a session into a third by naming its path, so the text is a statement
//! about the directory as much as the prompts here are — and it is made to say
//! the same thing they do as the file is written out. See [`said_at`].
//!
//! An account's own skills are hidden rather than merged with: Verkstead's fork
//! is what a Conversation is grilled by, and a Profile is an account to run as
//! rather than a second opinion about how to work. A Claude session is given a
//! `.claude` of Verkstead's own with none of the account's skills in it — see
//! the sandbox's `root` — so there is nothing of the account's to hide.
//!
//! Installing a skill is not invoking one, and nothing in a sandbox says what a
//! session is for. A root may hold a global instructions file — the settings
//! page's one text, written in as the file its harness reads — but that is the
//! human's own words to every session of every Conversation, never a place for
//! Verkstead to say which skill this one is running; and the host's own such
//! file is not bound in at all. What sends a session into the grilling skill is
//! therefore [`grilling`]: the prompt it is started on names the skill by the
//! path it is mounted at, above the Brief itself. That is also why the skill
//! carries the ask instruction in its own text — the twelve lines it was forked
//! from say to interview the human and never say how, because on a workstation
//! the global `CLAUDE.md` said it instead.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::{Context, Result};
use verkstead_render::AppControl;

use crate::handoffs;
use crate::platform::Platform;
use crate::plugins::built_in;
use crate::plugins::manifest::{Files, Pack};
use crate::store;

/// Where the skills are mounted inside a sandbox, on the platform whose
/// sandbox mounts anything.
///
/// A directory of Verkstead's own, beside the `/verkstead/bin` the executable
/// reaches a sandbox in and made by its bind exactly as that one is, so what is
/// there is what this binary ships and nothing the host put beside it. A path
/// no backend owns rather than the one whichever backend is running discovers
/// skills in: what a session reads is named by the prompt, and a prompt can say
/// any path (ADR-0011).
///
/// Where no bind can make it — a Mac, whose root volume nothing may be created
/// on, and Windows, which has no binds at all yet — a session reads them where
/// they were really written, and this is what is rewritten to that as they are
/// written out. See
/// [`crate::sandbox::own_directory`] for the whole of that difference, and
/// [`Skills::inside`] for which of the two a session got.
pub(crate) const INSIDE: &str = "/verkstead/skills";

/// And what the directory is called under whichever of them it turns out to be
/// — the last name of [`INSIDE`], and the one the skills are written into
/// under the Data Directory.
const DIRECTORY: &str = "skills";

/// The grilling skill, as a session is told to find it.
///
/// Relative to the directory the skills are in, because that directory is not
/// one thing: what a session is told to read is [`Skills::named`], which is
/// this under whichever of the two [`Skills::inside`] turned out to be.
const GRILLING: &str = "verkstead/grilling/SKILL.md";

/// The implementation skill's, the same way.
const IMPLEMENTING: &str = "verkstead/implementing/SKILL.md";

/// And the staging skill's — Verkstead's fork of to-roadmap, which is what the
/// roadmap direction runs instead of building anything itself.
const STAGING: &str = "verkstead/staging/SKILL.md";

/// And the fork of next-stage, which the one session a roadmap stage starts
/// with runs inside: the session that re-grounds the stage's brief and writes
/// the backlog the runner then works.
const NEXT_STAGE: &str = "verkstead/next-stage/SKILL.md";

/// And the fork of next-task, which every session the runner launches is put
/// inside — the task sessions and the finish one alike, because which of them it
/// is, is read off `.tasks/` rather than told.
const NEXT_TASK: &str = "verkstead/next-task/SKILL.md";

/// And the submitting skill's, which the one session launched over a finish
/// that left no pull request runs inside: the work is built and committed, and
/// the pull request it should have gone for review on is the one thing missing.
const SUBMITTING: &str = "verkstead/submitting/SKILL.md";

/// And the addressing skill's, which every fix session of a wrap-up runs
/// inside — whichever of the three kinds of feedback dispatched it.
const ADDRESSING: &str = "verkstead/addressing/SKILL.md";

/// And the reviewing skill's, which the one session a wrap-up starts with runs
/// inside: the fresh context that reads the branch none of the sessions that
/// wrote it ever saw.
const REVIEWING: &str = "verkstead/reviewing/SKILL.md";

/// And the responding skill's, which a batch of comments left on the pull
/// request after the review is answered inside: the review's propose-then-fix
/// shape again, about what somebody has just said rather than about the branch.
const RESPONDING: &str = "verkstead/responding/SKILL.md";

/// And the instruction skill's, which the session a steer into Implementing
/// writes its way into runs inside.
///
/// The one session a human sets going by hand, and it is the pipeline's own:
/// what follows it is whatever the branch then holds, rather than a
/// Conversation left standing beside the work its session did — see
/// [`crate::runner::instructed`].
const INSTRUCTION: &str = "verkstead/instruction/SKILL.md";

/// And the following-up skill's, which the session a steer into Follow-up
/// launches runs inside.
///
/// A conversation rather than a step: the human's follow-up brief is acted on,
/// and then rounds of ordinary Question Sets go back and forth until they have
/// nothing else. What ends one is the system's business rather than the
/// session's, so the skill says nothing about it.
const FOLLOWING_UP: &str = "verkstead/following-up/SKILL.md";

/// And the investigating skill's, which the one session an **Investigate**
/// Conversation runs — and the one a steer into Investigating starts — runs
/// inside.
///
/// The following-up skill's shape with the commit obligation inverted: rounds
/// of ordinary Question Sets about a question rather than about work, and
/// nothing committed, pushed or opened at the end of any of them. The worktree
/// is writable, because finding things out means writing probes and running
/// them; the instruction is the whole of what keeps commits off the branch, and
/// one that lands anyway breaks nothing — the branch is the Conversation's and
/// goes nowhere.
const INVESTIGATING: &str = "verkstead/investigating/SKILL.md";

/// The bundled skills, installed on the host, ready for a sandbox to bind.
#[derive(Debug, Clone)]
pub struct Skills {
    path: PathBuf,

    /// And where a session reads them, which is `path` itself wherever nothing
    /// can be mounted anywhere else — see [`Skills::inside`].
    inside: PathBuf,

    /// The packs the built-in plugins ship, which every session is given —
    /// `verkstead`, today.
    shipped: Vec<String>,

    /// And the installed plugins' packs that loaded on this device, as the
    /// last load wrote them out — see [`Skills::holding`]. Shared by every
    /// clone, so what a launch reads is what the plugins came to last.
    loaded: Arc<RwLock<Vec<LoadedPack>>>,

    /// Whether the installed plugins have loaded once since the start, which
    /// is when `loaded` first says what this device has — see
    /// [`Skills::settled`].
    settled: Arc<tokio::sync::watch::Sender<bool>>,
}

/// One installed plugin's Skill Pack, written out under the skills directory
/// and attachable to a Conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedPack {
    /// Its name, which is its directory: `<skills>/<name>/`.
    pub name: String,

    /// The plugin providing it, by its manifest's name.
    pub plugin: String,

    /// Its skills, by name, in the order the pack lists them.
    pub skills: Vec<String>,
}

impl Skills {
    /// Write them out under `data_dir`, replacing whatever is already there.
    ///
    /// Replaced rather than written over, so that what a session finds is what
    /// this binary ships and not the union of that with every binary that ran
    /// here before: a skill withdrawn from the product should stop being a skill
    /// sessions are run under.
    ///
    /// Under the Data Directory because that is the one place Verkstead is
    /// given to write, and beside the worktrees for the same reason they are
    /// there: this is something Verkstead made rather than something the human
    /// pointed it at.
    ///
    /// Refused where the binary carries none. A grilling session with no
    /// grilling skill is a session that has been told to read a file that is not
    /// there, and a server that starts anyway would be one whose every
    /// Conversation fails at the far end of the button.
    ///
    /// **`platform` rather than [`Platform::HERE`]**, for the reason every
    /// other answer about where a session finds a directory of Verkstead's own
    /// is a value — see [`crate::sandbox::own_directory`]. The two paths
    /// written into these files are that answer, so a Skills built for one
    /// machine and then rendered into a description for another names paths
    /// that machine has not got, and the rendering joins them in at a name off
    /// its own profile entirely. Everything outside a test passes
    /// [`Platform::HERE`]; a test passes the platform it is about to render
    /// for.
    pub fn installed(platform: Platform, data_dir: &Path) -> Result<Skills> {
        let path = data_dir.join(DIRECTORY);

        // Where a session will read them, which is what the files themselves
        // are made to say below: a skill that sends a session into another one
        // names it by the path it is at, and on a platform where that is not
        // the mount the sentence has to name the other place instead.
        let inside = crate::sandbox::under(
            &crate::sandbox::own_directory(platform, data_dir),
            DIRECTORY,
        );

        // And how the same files name the handoff directory, which is the other
        // path they send a session to — see [`said_at`] for why that one is
        // said through a variable rather than spelled out.
        let handoffs = handoffs::said(platform);

        match std::fs::remove_dir_all(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("clearing the installed skills at {}", path.display())
                });
            }
        }

        // Read through the manifest reader an installed plugin's pack is, so
        // the skills Verkstead ships are held to the same frontmatter.
        let shipped = built_in::verkstead();
        let manifest = shipped
            .manifest(platform)
            .map_err(|refusal| anyhow::anyhow!("the skills this binary ships: {refusal}"))?;

        let mut installed = 0;
        for pack in &manifest.packs {
            installed += written(shipped.files(), pack, &path, &inside, handoffs)?;
        }
        let shipped = manifest
            .packs
            .iter()
            .map(|pack| pack.name.clone())
            .collect();

        if installed == 0 {
            anyhow::bail!(
                "this binary carries no skills: a grilling session is started by naming one, \
                 so every Conversation would be handed a path to nothing"
            );
        }

        tracing::debug!(path = %path.display(), files = installed, "the skills Verkstead ships are installed");

        Ok(Skills {
            path,
            inside,
            shipped,
            loaded: Arc::default(),
            settled: Arc::new(tokio::sync::watch::Sender::new(false)),
        })
    }

    /// Where they landed, which is what a sandbox reaches for.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// And where a session reads them: [`INSIDE`] where a bind makes that path,
    /// and the directory they were written to where none can.
    ///
    /// The two are the same thing on a Mac, where nothing can be created at `/`
    /// at all, and on Windows, where nothing is bound anywhere yet — see
    /// [`crate::sandbox::own_directory`]. What that costs is the path being the
    /// Data Directory's rather than nobody's; what keeps it Verkstead's is the
    /// policy on the first of them, which reaches this directory and no other
    /// part of that one, and on the second is that Verkstead wrote it, there
    /// being no policy there yet.
    pub fn inside(&self) -> &Path {
        &self.inside
    }

    /// One skill's path, as the session told to read it will see it.
    pub(crate) fn named(&self, skill: &str) -> String {
        crate::sandbox::under(&self.inside, skill)
            .display()
            .to_string()
    }

    /// Hold `packs` as what the installed plugins came to on this device,
    /// once they are written out — see [`placed`]. What every launch after it
    /// mounts and lists, and what the Attach menu offers.
    pub fn holding(&self, packs: Vec<LoadedPack>) {
        *self
            .loaded
            .write()
            .expect("nothing panics holding the loaded packs") = packs;
        self.settle();
    }

    /// Say the installed plugins' first load is over, whether or not it held
    /// anything: one that failed has nothing more to say, and a launch waiting
    /// on it would wait for good.
    pub fn settle(&self) {
        self.settled.send_replace(true);
    }

    /// Once the installed plugins have loaded since the start — at once, ever
    /// after the first. Until then nothing is held, so a launch reading the
    /// packs in that window would leave every attached one out of its session
    /// for the whole of its life, and say nothing (the start loads the plugins
    /// without waiting, a wasm component taking a moment to compile).
    pub(crate) async fn settled(&self) {
        let mut settled = self.settled.subscribe();
        // The sender is held here, so the wait cannot end for want of one.
        let _ = settled.wait_for(|settled| *settled).await;
    }

    /// The installed plugins' packs loaded here.
    pub(crate) fn loaded(&self) -> Vec<LoadedPack> {
        self.loaded
            .read()
            .expect("nothing panics holding the loaded packs")
            .clone()
    }

    /// Those of `attached` that are loaded here, in the order they were
    /// attached in: a name disabled, removed or never loaded on this device is
    /// left out, being neither mounted nor listed (Q7).
    pub(crate) fn among(&self, attached: &[String]) -> Vec<LoadedPack> {
        let loaded = self.loaded();
        attached
            .iter()
            .filter_map(|name| loaded.iter().find(|pack| pack.name == *name).cloned())
            .collect()
    }

    /// Every pack a session given `attached` reaches: the shipped ones and
    /// those, each as the directory it was written to and the one a session
    /// reads it at.
    ///
    /// A directory per pack rather than the whole of the skills directory, so a
    /// session has the packs its Conversation attached and none of the others
    /// written out beside them.
    pub(crate) fn bound(&self, attached: &[String]) -> Vec<(PathBuf, PathBuf)> {
        self.shipped
            .iter()
            .chain(attached)
            .map(|pack| {
                (
                    self.path.join(pack),
                    crate::sandbox::under(&self.inside, pack),
                )
            })
            .collect()
    }
}

/// One installed plugin's Skill Pack, and where its plugin's files are.
pub(crate) struct Placing<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) pack: &'a Pack,
}

/// The installed plugins' Skill Packs written out beside the ones Verkstead
/// ships, under `data_dir`: each of `packs` replaced whole, and every pack
/// directory that is neither one of them nor a built-in's taken away — a
/// disabled, removed or troubled plugin's pack is not there.
///
/// Through the same [`said_at`] the built-in pack is, so a pack's skill naming
/// another's path names where it really is. Run each time the installed
/// plugins load; what [`Skills::installed`] wrote at the start is untouched.
pub(crate) fn placed(platform: Platform, data_dir: &Path, packs: &[Placing<'_>]) -> Result<()> {
    let path = data_dir.join(DIRECTORY);
    let inside = crate::sandbox::under(
        &crate::sandbox::own_directory(platform, data_dir),
        DIRECTORY,
    );
    let handoffs = handoffs::said(platform);

    let shipped: Vec<String> = built_in::BUILT_INS
        .iter()
        .filter_map(|shipped| shipped.manifest(platform).ok())
        .flat_map(|manifest| manifest.packs)
        .map(|pack| pack.name)
        .collect();

    if let Ok(entries) = std::fs::read_dir(&path) {
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let wanted = packs.iter().any(|placing| placing.pack.name == name);
            if shipped.contains(&name) || wanted {
                continue;
            }
            std::fs::remove_dir_all(entry.path())
                .with_context(|| format!("taking away the pack at {}", entry.path().display()))?;
        }
    }

    // Each pack rewritten in place rather than deleted and made again: a
    // running session is bound the pack's directory itself, so one made anew
    // would leave its bind on the deleted one, empty — and on Windows take
    // the grant on it away. What the pack no longer has is all that goes.
    for placing in packs {
        let pack = path.join(&placing.pack.name);
        let kept = placing
            .files
            .within(&placing.pack.directory)
            .unwrap_or_default();
        pruned(&pack, Path::new(""), &kept)?;
        written(placing.files, placing.pack, &path, &inside, handoffs)?;
    }

    Ok(())
}

/// Everything under `dir` that is not one of `kept` nor a directory holding
/// one, taken away — `at` being `dir`'s place in the pack, and every path in
/// `kept` relative to the pack. Nothing there at all is nothing to take.
fn pruned(dir: &Path, at: &Path, kept: &[PathBuf]) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.filter_map(Result::ok) {
        let inside = at.join(entry.file_name());
        let directory = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let gone = if directory {
            !kept
                .iter()
                .any(|file| file.starts_with(&inside) && *file != inside)
        } else {
            !kept.contains(&inside)
        };

        if !gone {
            if directory {
                pruned(&entry.path(), &inside, kept)?;
            }
            continue;
        }

        if directory {
            std::fs::remove_dir_all(entry.path())
        } else {
            std::fs::remove_file(entry.path())
        }
        .with_context(|| format!("taking {} out of its pack", entry.path().display()))?;
    }
    Ok(())
}

/// Every file of `pack` written under `path`, in a directory of the pack's
/// name, saying where the directories it names are; how many.
fn written(
    files: Files<'_>,
    pack: &Pack,
    path: &Path,
    inside: &Path,
    handoffs: &str,
) -> Result<usize> {
    let within = files.within(&pack.directory).unwrap_or_default();
    for file in &within {
        let data = files
            .read(&pack.directory.join(file))
            .with_context(|| format!("reading the skill file {}", file.display()))?;
        let written = path.join(&pack.name).join(file);

        if let Some(parent) = written.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("making {}", parent.display()))?;
        }

        std::fs::write(&written, said_at(&data, inside, handoffs))
            .with_context(|| format!("installing the skill {}", written.display()))?;
    }
    Ok(within.len())
}

/// A skill's own text, saying where the two directories it names really are.
///
/// A skill that sends a session into another one, or tells it where to write
/// the handoff, names an absolute path — the sentence a session reads has to be
/// one it can open. So the text is as much a statement about those directories
/// as the prompts here are, and it has to say the same thing they do. Where a
/// mount makes both, the file already says exactly that and this changes
/// nothing at all; where none does, each is rewritten to what a session on this
/// installation really finds.
///
/// **The two are rewritten differently, because only one of them is one path.**
/// The skills are written out once for the whole installation, so where they
/// went is an absolute name this can spell — [`Skills::inside`]. A
/// Conversation's handoff directory is a different directory per Conversation
/// and no id exists when this runs, so what goes in is the variable that
/// already differs per Conversation — see [`handoffs::said`], and [`handoffs`]
/// itself for why that directory is under HOME on the platform with no mounts.
///
/// Bytes rather than text, because an embedded file is bytes: a skill that
/// turned out not to be UTF-8 is installed as it is rather than mangled into
/// something a session would read.
fn said_at<'a>(text: &'a [u8], inside: &Path, handoffs: &str) -> Cow<'a, [u8]> {
    let (mount, skills) = (INSIDE.as_bytes(), inside.as_os_str().as_encoded_bytes());
    let (tmp, said) = (handoffs::INSIDE.as_bytes(), handoffs.as_bytes());

    // Which is every platform whose sandbox mounts both of them: the file says
    // what a session will find already, and is installed as it shipped.
    if skills == mount && said == tmp {
        return Cow::Borrowed(text);
    }

    Cow::Owned(instead_of(&instead_of(text, mount, skills), tmp, said))
}

/// `text` with every `word` in it replaced by `instead`.
fn instead_of(text: &[u8], word: &[u8], instead: &[u8]) -> Vec<u8> {
    let mut said = Vec::with_capacity(text.len());
    let mut rest = text;

    while let Some(at) = rest.windows(word.len()).position(|found| found == word) {
        said.extend_from_slice(&rest[..at]);
        said.extend_from_slice(instead);
        rest = &rest[at + word.len()..];
    }

    said.extend_from_slice(rest);

    said
}

/// What a grilling session is started on: the Brief, under the line that sends
/// the agent into the bundled grilling skill.
///
/// Said in the prompt rather than left to the sandbox to configure, because the
/// prompt is the one thing a session is certain to read. The Brief goes last and
/// whole — it is the human's own markdown, and nothing here interprets it.
pub(crate) fn grilling(skills: &Skills, brief: &str) -> String {
    let skill = skills.named(GRILLING);

    format!(
        "Read {skill} and grill me about the Brief below, the way it says. \
         Nothing else in this session tells you how to reach me.\n\n{brief}"
    )
}

/// And what a grilling relaunched on a stalled Conversation is started on: the
/// same Brief, and under it whatever the human has already settled.
///
/// A grilling that died takes its interview with it — see [`crate::grillings`] —
/// so the relaunch is a grilling from the beginning, which is what the Brief
/// alone gives it. What the digest adds is the one part of an interview that
/// outlives the session having it: the Questions that were asked and the Answers
/// that came back.
///
/// Under the Brief, and for the reason everything written under one is: the
/// Brief says what the work is, and this says what has already been decided
/// about it — the newer and the less general of the two, so it goes second.
///
/// A Conversation with nothing answered yet is the Brief and nothing else. A
/// heading over an empty digest would tell the session that something had been
/// said.
pub(crate) fn grilling_again(skills: &Skills, brief: &str, settled: &str) -> String {
    let settled = settled.trim();

    if settled.is_empty() {
        return grilling(skills, brief);
    }

    format!(
        "{}\n\n# What has already been asked, and what I said\n\n{settled}\n",
        grilling(skills, brief).trim_end(),
    )
}

/// What an inline implementation session is started on: the two documents it is
/// building from, under the line that sends the agent into the implementation
/// skill.
///
/// Both documents, because they are different things. The Brief is the human's
/// own statement of the work and it is short; the handoff is what a whole
/// grilling settled about it, written by the session that did the grilling. A
/// session given only the second would be building from a summary of the first.
///
/// A grilling that ended without writing one leaves `None`, and the session is
/// primed with the Brief alone. Not a refusal: the work is still described, and
/// an implementation that never started because a document was missing would be
/// a Conversation stuck with nothing to press.
pub(crate) fn implementing(skills: &Skills, brief: &str, handoff: Option<&str>) -> String {
    let skill = skills.named(IMPLEMENTING);

    on_the_documents(
        &format!("Read {skill} and build the work described below, the way it says."),
        brief,
        handoff,
    )
}

/// What a roadmap Conversation's own work is started on where Resume launches it:
/// the Brief, under the line that sends the agent into the staging fork.
///
/// One document rather than two, unlike the sessions that build. A roadmap
/// writes no handoff — the stage briefs are what the grilling settled, committed
/// to the branch — so there is never one for this to carry. The ordinary way in
/// is the grilling session reading on with the whole thread still in its context
/// and no prompt sent at all; this is Resume, which grounds itself in the Brief
/// and the repository.
pub(crate) fn staging(skills: &Skills, brief: &str) -> String {
    let skill = skills.named(STAGING);

    on_the_documents(
        &format!(
            "Read {skill} and stage the work described below into a roadmap, the way it says."
        ),
        brief,
        None,
    )
}

/// What a stage's first session is started on: the stage brief, under the line
/// that sends the agent into the fork of next-stage — and the one sentence only
/// this kind of session gets, about where its branch came from.
///
/// One document rather than two, alone among these. A stage has no grilling of
/// its own and so no handoff: what a grilling would have settled was settled by
/// the grilling that wrote the roadmap, and the stage brief is what it settled.
/// It arrives as the Conversation's Brief, so it is primed exactly as every
/// other session is primed with one — see [`on_the_documents`].
///
/// `cut_from` is the branch this stage's was cut from, and `None` where it came
/// off the default branch. Said because it is the one thing about the stage the
/// session cannot read out of the repository: a branch says what it is
/// descended from, not what somebody meant by it.
///
/// **The base rather than what it will be stacked on.** Those stopped being one
/// fact when the join moved to the finish: a stage is cut from the highest
/// settled branch of its roadmap's chain and joins that chain later, on top of
/// whatever is there by then — see [`crate::joins`]. A planning session told
/// *stacks on* would be told something its own finish contradicts, and would go
/// and register a stack the join is about to rebuild.
pub(crate) fn next_stage(skills: &Skills, brief: &str, cut_from: Option<&str>) -> String {
    let skill = skills.named(NEXT_STAGE);

    let prompt = on_the_documents(
        &format!("Read {skill} and plan the roadmap stage described below, the way it says."),
        brief,
        None,
    );

    let branch = match cut_from {
        Some(base) => format!(
            "This stage's branch was cut from `{base}`, the highest settled branch of its \
             roadmap's chain, which is not merged yet. Where it goes in that chain is settled \
             at this stage's finish rather than now, so there is nothing to stack here.",
        ),
        None => "This stage's branch came off the repository's default branch, there being \
                 nothing unmerged left to stand on."
            .to_owned(),
    };

    format!("{prompt}\n# Where this stage's branch came from\n\n{branch}\n")
}

/// What each session of a backlog is started on: the same two documents again,
/// under the line that sends the agent into the fork of next-task.
///
/// Which task is not said. The fork reads `.tasks/` and takes the lowest number
/// left, which is what the runner reads too — Verkstead decides the step in
/// order to know what to watch for, not to hand it over.
///
/// The documents rather than the task file alone, because a slice of the work is
/// still the work: the task file says where this session stops, and the two
/// documents say what it is a slice of. A session that had only the first would
/// be building to a description written for somebody who had read the other two.
pub(crate) fn next_task(skills: &Skills, brief: &str, handoff: Option<&str>) -> String {
    let skill = skills.named(NEXT_TASK);

    on_the_documents(
        &format!(
            "Read {skill} and work the next task of the backlog for the work described \
             below, the way it says."
        ),
        brief,
        handoff,
    )
}

/// What the session sent after a finish that opened nothing is started on: the
/// same two documents again, under the line that sends the agent into the
/// submitting skill.
///
/// The documents rather than a bare instruction to push, for the reason every
/// other session here is given them: a pull request is titled and described for
/// the work it carries, and what that work was for is written in the Brief and
/// the handoff rather than anywhere the branch could say it. The commits say
/// what was built; these two say what it was meant to be.
///
/// `against` is the branch to open the pull request against, where the caller
/// knows one — a **Review** taken up over a bare branch, carrying the base the
/// human picked on the panel. Said outright rather than left to the skill, which
/// falls back on the repository's default branch: a branch cut for a run has its
/// base in its own history and needs nothing said, and this one was taken up off
/// a base that is the picker's choice and nothing else.
///
/// `None` says nothing at all rather than saying the default branch, for the
/// reason [`next_stage`] says which of its two cases a stage is: what the
/// repository's finish sequence does about a base is the repository's, and a
/// sentence naming one would be Verkstead overruling it.
pub(crate) fn submitting(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    against: Option<&str>,
) -> String {
    let skill = skills.named(SUBMITTING);

    let prompt = on_the_documents(
        &format!(
            "Read {skill} and get the work already committed on this branch onto a \
             pull request, the way it says."
        ),
        brief,
        handoff,
    );

    match against {
        Some(base) => format!(
            "{prompt}\n# The branch to open it against\n\nOpen the pull request against \
             `{base}`, which is the branch this work is meant to merge into — \
             `gh pr create --base {base} …`. Not the repository's default branch, unless \
             `{base}` is it.\n",
        ),
        None => prompt,
    }
}

/// What the review session is started on: the same two documents again, under
/// the line that sends the agent into the reviewing skill.
///
/// The documents rather than the branch alone, because a review is a reading of
/// work against what it was for: the diff says what was done and these two say
/// what was meant. What is deliberately *not* here is anything about how the
/// work was built — the tasks, the sessions, the order they ran in. This session
/// is the first thing to see the branch whole, and priming it with the shape the
/// work was cut into would be handing it the very frame the sessions that wrote
/// it were each stuck inside.
///
/// `on` is every pull request the work ended up on, where it ended up on more
/// than one: each of them named with its number, the repository it was opened
/// in, its URL and the worktree to read it in. One review reads the whole of the
/// work and the whole of it may be several branches, so the session is told where
/// each of them is — it starts in the Conversation's own worktree and both `git`
/// and `gh` read their repository from wherever they are run, so a `gh pr diff`
/// left where the session landed would read one repository's half of the work
/// twice and the other's never.
///
/// A Conversation whose work touched nothing else carries none of it and is told
/// what it is told today. There is nothing there to say: the branch this worktree
/// is on is the whole of the work, which is what the opening line says already
/// and what the skill falls back on.
///
/// `said` is what was written on those pull requests before this session started
/// — the comments whole, in the order they were said in, with where each was
/// said. It goes *last*, under the documents and under the pull requests they
/// were left on, where the newest and least general thing goes in every other
/// prompt here: the documents say what the work is, the list says where it is,
/// and this says what somebody has already said about it. A pull request nobody
/// has written on carries none of it, rather than a heading saying nothing was
/// said.
pub(crate) fn reviewing(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    on: Option<&str>,
    said: Option<&str>,
) -> String {
    let skill = skills.named(REVIEWING);

    let mut prompt = on_the_documents(
        &format!(
            "Read {skill} and review the branch this worktree is on, the way it says. The \
             work described below is what it was meant to be."
        ),
        brief,
        handoff,
    );

    if let Some(on) = on {
        prompt = format!(
            "{prompt}\n# The pull requests this work is on\n\nThe work reached more than one \
             repository, so it is on a pull request in each of them, and reviewing it is \
             reading every one of them. Read each of them where it lives — `git` and `gh` \
             both read the repository from wherever they are run.\n\n{}\n",
            on.trim()
        );
    }

    match said {
        Some(said) => format!(
            "{prompt}\n# What has been said on the pull request\n\n{}\n",
            said.trim()
        ),
        None => prompt,
    }
}

/// What a batch session is started on: the comments it is about, under the two
/// documents and the line that sends the agent into the responding skill.
///
/// The same three pieces the review gets, in the same order and for the same
/// reasons — the documents say what the work is, and what was said goes last
/// because it is the newest and least general thing. What differs is which
/// comments and how many: the review is given everything standing on every one
/// of the pull requests when it starts, and this is given one batch of what was
/// said on one of them after it.
///
/// Which pull request that is, and which worktree to answer it in, are in `said`
/// rather than said here: a Conversation ends on one per repository it was worked
/// in, and a session sent at a companion's would otherwise read the diff of the
/// repository it started in — see [`crate::comments::feedback`].
///
/// `said` is never empty here, unlike the review's. A batch session exists
/// because something was said, so there is no version of this prompt with
/// nothing under the heading.
pub(crate) fn responding(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    said: &str,
) -> String {
    let skill = skills.named(RESPONDING);

    let prompt = on_the_documents(
        &format!(
            "Read {skill} and answer what has just been said on the pull request named \
             at the end of this prompt, the way it says. The work described below is what it \
             was meant to be."
        ),
        brief,
        handoff,
    );

    format!(
        "{prompt}\n# What has just been said on the pull request\n\n{}\n",
        said.trim()
    )
}

/// What a fix session is started on: the feedback to address, under the two
/// documents the work was built from and the line that sends the agent into the
/// addressing skill.
///
/// One function for all three callers — a failed check, and the fixes either
/// proposal was answered with where the session that proposed them never landed
/// them — because they are one job: somebody has said that work already pushed
/// is not right yet, and what differs is the feedback rather than anything about
/// how to take it. Three prompts saying the same thing in three places is three
/// things to keep true.
///
/// The feedback goes *last*, under the documents rather than over them, for the
/// reason everything written under them goes there: it is the newest thing said
/// and the least general. The documents say what the work is; this says what is
/// wrong with it.
pub(crate) fn addressing(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    feedback: &str,
) -> String {
    let skill = skills.named(ADDRESSING);

    let prompt = on_the_documents(
        &format!(
            "Read {skill} and address the feedback at the end of this prompt, the way it \
             says."
        ),
        brief,
        handoff,
    );

    format!(
        "{prompt}\n# The feedback to address\n\n{}\n",
        feedback.trim()
    )
}

/// What an instruction session is started on: the documents the work is written
/// down in, and under them the instruction the human steered it with.
///
/// The documents *and* the instruction, both. This is a session the pipeline
/// carries on from, working the same branch as everything before it — so it is
/// told what the work is, and then told what it is for.
///
/// The instruction goes *last*, under the documents rather than over them, for
/// the reason everything written under them goes there: it is the newest thing
/// said and the least general. The documents say what the work is; this says
/// what to do about it now.
pub(crate) fn instruction(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    instruction: &str,
) -> String {
    let skill = skills.named(INSTRUCTION);

    let prompt = on_the_documents(
        &format!(
            "Read {skill} and do what I have asked for at the end of this prompt, the \
             way it says."
        ),
        brief,
        handoff,
    );

    format!(
        "{prompt}\n# What I have asked for\n\n{}\n",
        instruction.trim()
    )
}

/// What a follow-up session is started on: the documents the work is written
/// down in, and under them the brief the human steered it into Follow-up with.
///
/// The instruction session's shape, and for the same reason — this is a session
/// the human set going by hand, so it is told what the work is and then told
/// what they want taken up about it. What differs is that the brief opens a
/// conversation rather than naming one job: the session answers it, does what it
/// asks, and goes on asking until they are done.
///
/// The brief goes *last*, under the documents rather than over them, for the
/// reason everything written under them goes there: it is the newest thing said
/// and the least general. The documents say what the work is; this says what
/// they want to follow up about it now.
///
/// **Except where the follow-up is being picked up again**, which is what
/// `settled` carries: the rounds it has already been through, under the brief
/// they were about. A follow-up that lost its session lost the conversation it
/// was having — see [`crate::follow_ups`] — so the relaunch is a fresh session
/// on the same brief, and what the digest adds is the one part of that
/// conversation the Timeline kept. Every follow-up a steer starts hands in
/// nothing here: a heading over an empty digest would tell the session that
/// something had already been said.
///
/// **And an empty `brief` is a session with no documents at all**, which is the
/// one a **Tinker** start opens: nothing has been built, so what the work is and
/// what is being followed up on are the same words — and they are said once,
/// under the heading that says act on them, rather than twice under two headings
/// that would have the session reading the second as news.
///
/// **Which is also the one whose branch is on no pull request**, and that is
/// what the opening line has to be true about. A steered follow-up is about work
/// that has been submitted, so it is sent to follow the pull request up; a
/// Tinker's branch was cut a moment ago and has none, so its session is sent to
/// the branch it is standing on and promised nothing that is not there. What to
/// do with either is the skill's, which asks the branch rather than assuming.
pub(crate) fn following_up(
    skills: &Skills,
    brief: &str,
    handoff: Option<&str>,
    follow_up: &str,
    settled: &str,
) -> String {
    let skill = skills.named(FOLLOWING_UP);

    let prompt = match brief.trim().is_empty() {
        true => alone(&format!(
            "Read {skill} and follow up on the work on this branch, the way it says."
        )),
        false => on_the_documents(
            &format!("Read {skill} and follow up on this branch's pull request, the way it says."),
            brief,
            handoff,
        ),
    };

    let prompt = format!(
        "{prompt}\n# What I want to follow up on\n\n{}\n",
        follow_up.trim()
    );

    let settled = settled.trim();

    if settled.is_empty() {
        return prompt;
    }

    format!("{prompt}\n# What you have already asked, and what I said\n\n{settled}\n")
}

/// What an investigating session is started on: the question to find out about,
/// and under it the rounds it has already been through.
///
/// **The Brief is the question, and it goes under the heading that says act on
/// it** — nowhere else, exactly as a **Tinker**'s does. An investigation is
/// started on a Brief and nothing is built from it, so there is no work for the
/// documents to describe: *The Brief this started from* over the same words
/// would have the session reading them twice and the second reading as news.
///
/// `brief` is therefore whichever of the two opened this Investigating: the
/// Conversation's own Brief where a Start did, and the brief the human steered
/// it with where a steer did. Which of them it is, is the caller's to know —
/// see [`crate::investigations`] — and the session is told the same thing
/// either way, because either way it is the question.
///
/// `settled` is the rounds already asked and answered inside this Investigating,
/// which is what a session being picked up again is primed with: an
/// investigation that lost its session lost the conversation it was having, so
/// the relaunch is a fresh session on the same question with the one part of
/// that conversation the Timeline kept. Empty is a session that is starting,
/// which every launch off a Start or a steer is — a heading over an empty
/// digest would tell it that something had already been said.
pub(crate) fn investigating(skills: &Skills, brief: &str, settled: &str) -> String {
    let skill = skills.named(INVESTIGATING);

    let prompt = format!(
        "{}\n# What I want found out\n\n{}\n",
        alone(&format!(
            "Read {skill} and find out what I have asked about at the end of this \
             prompt, the way it says."
        )),
        brief.trim(),
    );

    let settled = settled.trim();

    if settled.is_empty() {
        return prompt;
    }

    format!("{prompt}\n# What you have already asked, and what I said\n\n{settled}\n")
}

/// The same prompt, with the Answers to the Conversation's Deferred Asks that
/// no session has been told about yet.
///
/// Written under the documents rather than over them, because it is the newest
/// thing said and the least general: the Brief and the handoff describe the work,
/// and this is what the human has since decided about it. A Deferred Ask is one
/// whose Answer does not change the work about to be done, so it reaches the
/// session that does the work after rather than the one that asked.
///
/// Nothing to fold is the prompt unchanged, which is every session of an
/// ordinary run: a heading over an empty digest would tell one that something
/// had been decided.
pub(crate) fn folded(prompt: &str, answers: &str) -> String {
    let answers = answers.trim();

    if answers.is_empty() {
        return prompt.to_owned();
    }

    format!("{prompt}\n# What I have since said about the deferred questions\n\n{answers}\n")
}

/// The same prompt again, with the Memos earlier sessions of the Conversation
/// left and nothing has retired listed under it, oldest first (ADR-0023).
///
/// On **every** session prompt, for the companions' reason: appended where every
/// session is launched from, so a grilling relaunched, a steered session and
/// every step are told alike, and a builder added later cannot forget it. Ahead
/// of the companions in the order the launch applies them, so that a prompt
/// reads documents, then what earlier sessions left, then the facts of the
/// machine.
///
/// Each Memo is named by its title and says who left it, then its markdown as
/// it was written; the id is in the retire line alone. Nothing is marked
/// delivered: the list is read off the record at every launch, and a Memo is
/// not spent by being read.
///
/// **And how it is retired, where `retiring` says the session may** — a
/// building one, the kinds [`crate::memos::Building`] lists. Every other
/// session is refused `verkstead memo --retire`, so a prompt that handed it the
/// command would be sending it to a refusal, which is the rule the skills are
/// held to as well.
///
/// A Conversation with none standing is the prompt unchanged — no heading over
/// an empty list.
pub(crate) fn left(prompt: &str, memos: &[store::StandingMemo], retiring: bool) -> String {
    if memos.is_empty() {
        return prompt.to_owned();
    }

    let listed: Vec<String> = memos
        .iter()
        .map(|memo| {
            let retire = if retiring {
                format!(
                    "\nRetire it with `verkstead memo --retire {}` once it no longer holds.",
                    memo.id
                )
            } else {
                String::new()
            };

            // Named by its title, the id being only the retire line's; a
            // Memo left before there were titles has nothing else to be
            // called.
            let named = match &memo.title {
                Some(title) => title.clone(),
                None => format!("Memo {}", memo.id),
            };

            format!(
                "**{named}**, left by {left_by}.{retire}\n\n{}",
                memo.markdown.trim_end(),
                left_by = memo.left_by,
            )
        })
        .collect();

    format!(
        "{}\n\n# What earlier sessions left for you\n\n{}\n",
        prompt.trim_end(),
        listed.join("\n\n"),
    )
}

/// The same prompt again, with the Previews standing on the Conversation
/// listed under it, title over command and the description under that where
/// one was written, and the shell a terminal runs named (ADR-0024).
///
/// **Only where `building`** — the sessions that may suggest one, which are the
/// ones that may retire a Memo: every other kind is refused `verkstead
/// preview`, so a heading telling it to suggest one would be sending it to a
/// refusal.
///
/// **And shown with none standing too**, which is where this differs from
/// [`left`]: the heading over a line saying none stands yet is the cue to
/// suggest the first, which is what the human asked for — a preview already
/// there whenever they decide to try the work.
///
/// `shell` is what a terminal on this server opens on, read the way the
/// terminal reads it — see [`crate::terminals::shell::of_the_server`] — since
/// the agent cannot see it from inside its own sandbox, and the command is
/// typed into it as it stands.
pub(crate) fn previewed(
    prompt: &str,
    previews: &[store::Preview],
    shell: &str,
    building: bool,
) -> String {
    if !building {
        return prompt.to_owned();
    }

    let listed = if previews.is_empty() {
        "None stands yet. Suggest one with `verkstead preview` as soon as there is \
         anything to try, whether or not a manual test looks called for, so it is \
         there whenever the human decides one is."
            .to_owned()
    } else {
        let rows: Vec<String> = previews
            .iter()
            .map(|preview| match &preview.description {
                Some(description) => format!(
                    "**{}**\n\n    {}\n\n{}",
                    preview.title,
                    preview.command,
                    description.trim(),
                ),
                None => format!("**{}**\n\n    {}", preview.title, preview.command),
            })
            .collect();

        format!(
            "{}\n\nSuggest one again under its title when its command changes, and \
             retire one that no longer runs.",
            rows.join("\n\n"),
        )
    };

    format!(
        "{}\n\n# The previews standing\n\n{listed}\n\nA terminal here runs {}: write a \
         preview's command for that shell. Write one that leaves the shell where it \
         found it — a `--dir` or a `-C` over a `cd` joined by `&&` — since the up \
         arrow replays it as written.\n",
        prompt.trim_end(),
        shell_said(shell),
    )
}

/// The shell a terminal runs, as a session is told it: by the name `comm`
/// would give it and the path it is started at, and Windows PowerShell by its
/// own name, which is not one its file says.
fn shell_said(shell: &str) -> String {
    let named = crate::terminals::busy::named(shell);

    if named.eq_ignore_ascii_case("powershell.exe") {
        format!("Windows PowerShell, at `{shell}`")
    } else {
        format!("`{named}`, at `{shell}`")
    }
}

/// The same prompt again, with the companion repos the Conversation was
/// configured with listed under it.
///
/// One listing, on **every** session prompt of the Conversation — the grilling
/// one included — because a companion is checked out from grill start to close
/// and a session that was not told about it would be one standing beside a
/// directory it has no reason to look in. Appended where every session is
/// launched from rather than written into each prompt builder, so that a
/// builder added later cannot forget it.
///
/// Neutral, and deliberately: each companion is named with where it is, what it
/// holds and whether it may be written to, and nothing here says what to do
/// about any of that. The Brief is what says what the work is, and the agent
/// reads it — a prompt that told a session to go and use a repository would be
/// Verkstead deciding the work from a configuration screen.
///
/// Nothing about dev shells either, for the same reason. A companion with a
/// flake of its own is entered by the agent, `nix` being on the sandbox's
/// `PATH` — see [`crate::sandbox::under_dev_shell`].
///
/// A Conversation with no companions is the prompt unchanged, which is most of
/// them: a heading over an empty list would tell a session that something had
/// been configured.
///
/// `branch` is the Conversation's own, which is what a companion left to
/// mirror is called.
pub(crate) fn alongside(prompt: &str, branch: &str, companions: &[store::Companion]) -> String {
    let listed: Vec<String> = companions
        .iter()
        .filter_map(|companion| {
            // Only the ones that are actually checked out. Before grilling
            // starts there are none, and there is no session then either — so
            // this is the companion added to a Conversation whose checkout is
            // somehow gone, which is a row to leave unsaid rather than a path to
            // send a session to.
            let worktree = companion.worktree.as_ref()?;

            // A read-write companion holds a branch, mirroring resolved; a
            // read-only one is detached at the commit its base came to when the
            // checkout was made. The commit rather than the branch it was
            // resolved through, because the two are only the same thing on the
            // day: a session told it was on `main` would be told something that
            // stops being true the next time anybody pushes. The name is what a
            // checkout recorded before Verkstead kept the commit has to fall
            // back on.
            let holding = match companion.branch_for(branch) {
                Some(branch) => format!("on branch `{branch}`"),
                None => format!(
                    "detached at `{}`",
                    companion.base_commit.clone().unwrap_or_else(|| companion
                        .base_ref
                        .clone()
                        .unwrap_or_else(|| companion.repo.default_branch.clone()))
                ),
            };

            let mode = match companion.mode {
                store::CompanionMode::ReadOnly => "read-only",
                store::CompanionMode::ReadWrite => "read-write",
            };

            Some(format!(
                "- `{}` at `{}`, {holding}, {mode}.",
                companion.repo.name,
                worktree.display(),
            ))
        })
        .collect();

    if listed.is_empty() {
        return prompt.to_owned();
    }

    format!(
        "{}\n\n# Companion repositories\n\nThis Conversation is configured with other \
         repositories, checked out beside the worktree this session starts in.\n\n{}\n",
        prompt.trim_end(),
        listed.join("\n"),
    )
}

/// One branch of the **chain** a stage joins at its finish: the branch itself,
/// and which stage of the roadmap it belongs to.
///
/// `stage` is the label the roadmap's own line gives it — `02`, with the
/// roadmap's zero-padding kept. `None` is the **foot** of the chain, which is
/// the branch the stage was cut from rather than a stage of the roadmap: the
/// Conversation that wrote the roadmap, while its pull request is unmerged. See
/// [`joining`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    /// Which stage of the roadmap this branch is, or `None` for the branch at
    /// the foot.
    pub(crate) stage: Option<String>,

    /// The branch, as Verkstead's own record names it.
    pub(crate) branch: String,
}

/// The same prompt again, with the chain this stage joins listed under it —
/// bottom to top — and the one instruction the chain is told for: the rebase
/// comes before the push.
///
/// **Only the finish of a stage carries this.** A roadmap is one chain of
/// branches in the order its stages finish, and a stage joins it at its finish:
/// the branch is rebased onto the top of the chain, and only then pushed, opened
/// and wrapped up. So the session that runs the finish is the one session that
/// has to know what the chain is, and the session that runs a task is told
/// nothing — the two are one skill and two steps, and the runner is what tells
/// them apart.
///
/// **The chain is Verkstead's to say and the rebase is the session's to do.**
/// The server recorded which stages joined and in what order, and no agent could
/// work that out from a branch; `gh stack` is a session's to run and never the
/// server's, and how a branch joins a stack is the target repository's
/// `docs/agents/git-workflow.md`. So this says what the chain is and that the
/// rebase comes first, and hands the how to the block.
///
/// **And where the repository records no stacking mechanism the rebase still
/// happens.** It is Verkstead's rather than the block's: the work is built on
/// the branch below it and a pull request opened anywhere else would be read
/// against the wrong base. What the unrecorded case opens is an ordinary pull
/// request carrying the stage below it until that one merges, which is the
/// sentence already written where a stage's base is decided — see
/// [`crate::continuing::Stands`].
///
/// **A stage cut from what is still the top rebases nothing**, which is every
/// stage of every roadmap run in order: the top of the chain is what the branch
/// was cut from, and the rebase finds it there and moves no commit. The section
/// is written the same way either way — a session told the chain only when it
/// had moved would have to be told that too.
///
/// A stage with nothing under it is the prompt unchanged: an empty heading would
/// tell a session there was a chain to join.
///
/// **And the chain is the Conversation's own repository's.** A companion
/// repository a stage commits in has a chain of its own shape and nothing joins
/// it: its branch is left where [`crate::continuing::beside`] cut it, which is
/// the companion of whatever this stage's own branch was cut from. That is the
/// same branch as the top of the chain while a roadmap runs its stages one at a
/// time, so nothing was out of place while every roadmap ran that way — and a
/// declaring roadmap does not, so a stage that rebases onto a top above its base
/// leaves its companion's branch behind. **Known and not yet done**, and it
/// costs nothing until a roadmap both declares and has a companion its stages
/// commit in. See CONTEXT's **Chain**, where the deferral is written down.
pub(crate) fn joining(prompt: &str, chain: &[Link]) -> String {
    let Some((top, under)) = chain.split_last() else {
        return prompt.to_owned();
    };

    let listed: Vec<String> = chain
        .iter()
        .map(|link| match &link.stage {
            Some(stage) => format!("- `{}` — stage {stage}.", link.branch),
            None => format!(
                "- `{}` — the branch this stage was cut from, which the chain starts at.",
                link.branch
            ),
        })
        .collect();

    let top = &top.branch;

    let bottom = match under.is_empty() {
        true => "one branch".to_owned(),
        false => format!("{} branches, bottom to top", chain.len()),
    };

    format!(
        "{}\n\n# The chain this stage joins\n\nThis stage's roadmap is one chain of branches, in \
         the order its stages finished, and this branch joins it at this finish. The chain is \
         {bottom}:\n\n{listed}\n\nSo **rebase this branch onto `{top}` before anything is \
         pushed**, and open the pull request against `{top}`. Do the rebase the way this \
         repository's own `docs/agents/git-workflow.md` says a stage joins a chain, where it says \
         anything; where it records no stacking mechanism, rebase onto `{top}` all the same and \
         open an ordinary pull request against it, which carries the stage below this one until \
         that one merges.\n\nA branch already sitting on top of `{top}` is a rebase that moves \
         nothing, which is the ordinary case rather than a sign anything is wrong. Rebase **once**, \
         before the pull request exists: nothing in the chain below moves because this stage \
         joined above it — no branch of it is rebased, and no pull request of it changes base — \
         and this branch is never force-pushed once its own pull request is open.\n",
        prompt.trim_end(),
        listed = listed.join("\n"),
    )
}

/// The same prompt again, with the files the human attached to the Conversation
/// listed under it.
///
/// One listing, on **every** session prompt of the Conversation — the grilling
/// one and the wrap-up's own included — because a file is attached to the
/// Conversation rather than to a round of it, and the directory is inside every
/// one of its sandboxes. Appended where every session is launched from rather
/// than written into each prompt builder, for the reason the companions listing
/// is: so that a builder added later cannot forget it.
///
/// Neutral, and deliberately: each file is named by the path a session opens it
/// at and how large it is, and nothing here says what to do with any of it. The
/// Brief is what says what a file is for, and the agent reads it — a prompt that
/// told a session to go and use a file would be Verkstead deciding the work from
/// an upload button.
///
/// **Grouped under what each file was attached to**, which is its origin — the
/// Brief, or the Answer it was put on. Each origin is written once, headed
/// where its first file was attached and holding every file of its own in the
/// order they were attached: the human answering a Set may put a file on one
/// Question, another on the next and a second on the first, and a listing that
/// started a fresh group each time the origin changed row to row would head the
/// same Answer twice.
///
/// `sets` is what each Set an Answer's files were put on is called — see
/// [`store::attached_sets`] — because a group headed by a label alone would say
/// which of a Set's Questions and nothing about which Set, and a session
/// reading a Conversation that has been asked all week has both to tell apart.
///
/// `inside` is where the Conversation's directory is reached from inside the
/// sandbox, which is not the same path on both platforms — see
/// [`crate::attachments::inside`]. A Conversation with nothing attached is the
/// prompt unchanged, which is most of them: a heading over an empty list would
/// tell a session that something had been handed over.
pub(crate) fn attached(
    prompt: &str,
    files: &[store::Attachment],
    sets: &[(i64, String)],
    inside: &Path,
) -> String {
    if files.is_empty() {
        return prompt.to_owned();
    }

    // One group per origin, in the order each was first attached to — so the
    // Brief's group is still first, an Answer's files are still in the order
    // they were handed over, and neither an origin nor a file moves anywhere a
    // reader would not look for it.
    let mut groups: Vec<(&store::Origin, Vec<&store::Attachment>)> = Vec::new();

    for file in files {
        match groups
            .iter_mut()
            .find(|(origin, _)| *origin == &file.origin)
        {
            Some((_, held)) => held.push(file),
            None => groups.push((&file.origin, vec![file])),
        }
    }

    let mut listed = String::new();

    for (origin, held) in &groups {
        if !listed.is_empty() {
            listed.push('\n');
        }

        listed.push_str(&format!("{}\n\n", attached_to(origin, sets)));

        for file in held {
            listed.push_str(&format!(
                "- `{}`, {}.\n",
                crate::sandbox::under(inside, &file.name).display(),
                sized(file.bytes),
            ));
        }
    }

    format!(
        "{}\n\n# Attached files\n\nThe human attached files to this Conversation, in a \
         directory this session can read and not write.\n\n{listed}",
        prompt.trim_end(),
    )
}

/// The same prompt again, with the MCP servers the Conversation attached named
/// under it.
///
/// One listing, on **every** session prompt of the Conversation, for the
/// reason the companions' and the attached files' listings are on every one:
/// a server is attached to the Conversation rather than to a round of it, and
/// every session of it is launched with them. Appended where every session is
/// launched from rather than written into each prompt builder, so a builder
/// added later cannot forget it.
///
/// `servers` is what the Conversation's chips came to at this launch — the
/// ones the settings still declare, in the order they were attached — so a
/// name whose declaration has gone is not named here any more than it is
/// configured. A Conversation with none is the prompt unchanged, which is most
/// of them.
///
/// **And how the tools are named, which is the harness's answer.** What the
/// agent sees in front of a server's tools is the one thing about an MCP server
/// a session cannot work out for itself, and it is the one thing about this
/// that is not the same everywhere — so it is said here, by the harness this
/// session is being launched on. All four are launched with servers, so all
/// four are told — see [`tools_named`].
///
/// Neutral, as the two listings above it are: each server is named and nothing
/// here says what to do with any of it. The Brief says what the work is, and
/// the human attached the server because they had a use for it.
pub(crate) fn served(prompt: &str, servers: &[String], agent: store::AgentType) -> String {
    if servers.is_empty() {
        return prompt.to_owned();
    }

    let naming = tools_named(agent);

    let listed: Vec<String> = servers.iter().map(|name| format!("- `{name}`")).collect();

    format!(
        "{}\n\n# MCP servers\n\nThis session was launched with the MCP servers the human \
         attached to this Conversation. Their tools are named `{naming}`.\n\n{}\n",
        prompt.trim_end(),
        listed.join("\n"),
    )
}

/// The same prompt again, with the Skill Packs the Conversation attached
/// listed under it — each pack, and each of its skills at the path of its
/// `SKILL.md` — so a session finds them by reading rather than by exploring the
/// mount.
///
/// [`served`]'s listing for its reasons: on every session prompt, appended
/// where every session is launched, and neutral. `packs` is what the chips came
/// to at this launch — the ones loaded on this device, in the order they were
/// attached — so one gone since is not listed any more than it is mounted. The
/// built-in `verkstead` is never among them: every session has it, and the
/// prompt it was started on names the skill it runs. None, no heading.
pub(crate) fn packed(prompt: &str, packs: &[LoadedPack], skills: &Skills) -> String {
    if packs.is_empty() {
        return prompt.to_owned();
    }

    let listed: Vec<String> = packs
        .iter()
        .map(|pack| {
            let each: String = pack
                .skills
                .iter()
                .map(|skill| {
                    format!(
                        "\n  - `{}/{skill}`: `{}`",
                        pack.name,
                        skills.named(&format!("{}/{skill}/SKILL.md", pack.name)),
                    )
                })
                .collect();
            format!("- `{}`{each}", pack.name)
        })
        .collect();

    format!(
        "{}\n\n# Skill packs\n\nThe human attached these Skill Packs to this Conversation. \
         Each skill is a `SKILL.md`, at the path beside its name, in a directory this session \
         can read and not write.\n\n{}\n",
        prompt.trim_end(),
        listed.join("\n"),
    )
}

/// What a harness puts in front of an MCP server's tool names.
///
/// Each read off a real run against a server that recorded what it was asked,
/// rather than off anybody's documentation — the harness's own version in
/// brackets:
///
/// - Claude Code (2.1.268) and Codex (0.155.1) both name a tool
///   `mcp__<server>__<tool>`. Codex reaches it through a namespace of that
///   first half rather than a flat name, which comes to the same thing from
///   inside the session.
/// - Grok Build (1.0.34) drops the prefix: `<server>__<tool>`, which is the
///   name its `use_tool` takes.
/// - OpenCode (2.3.0) joins the two with one underscore: `<server>_<tool>`,
///   which is also what 1.18.31 did. On 2.x that holds only because the entry
///   written for the server turns Code Mode off — see
///   [`crate::sandbox::root`]'s `CODEMODE`, which is what was measured.
/// - The Antigravity CLI (1.4.12) names no tool after its server at all: every
///   server's tools are reached through one tool of agy's own,
///   `call_mcp_tool`, which takes the two names as its `ServerName` and
///   `ToolName` arguments. agy files each tool's schema under
///   `antigravity-cli/mcp/<server>/<tool>.json` for the model to read first.
pub(crate) fn tools_named(agent: store::AgentType) -> &'static str {
    match agent {
        store::AgentType::Claude | store::AgentType::Codex => "mcp__<server>__<tool>",
        store::AgentType::Grok => "<server>__<tool>",
        store::AgentType::OpenCode => "<server>_<tool>",
        store::AgentType::Agy => r#"call_mcp_tool(ServerName: "<server>", ToolName: "<tool>")"#,
    }
}

/// What an origin is called where its files are listed under it.
///
/// One line rather than a heading of its own: there are two origins, and a
/// section made of sub-sections would be a shape built for a list that is a
/// handful of lines long.
///
/// An Answer's line names the Set it was put on and the Question it answers,
/// which is the pair a later session reading the Set back would look the file up
/// by: the label says which Question of which Set, and the title is what the Set
/// is called wherever it is drawn.
///
/// A Set `sets` does not name is one whose row has gone from under its files,
/// which is a record that cannot be true — the rows go together. The label is
/// said on its own rather than the line being dropped: what the session needs is
/// the file, and half a heading over it beats none.
fn attached_to(origin: &store::Origin, sets: &[(i64, String)]) -> String {
    let titled = |set: &i64| {
        sets.iter()
            .find_map(|(id, title)| (id == set).then_some(title.trim()))
            .filter(|title| !title.is_empty())
    };

    match origin {
        store::Origin::Brief => "Attached to the Brief:".to_owned(),
        store::Origin::Answer { set, label } => match titled(set) {
            Some(title) => format!("Attached to the Answer to {label} of \"{title}\":"),
            None => format!("Attached to the Answer to {label}:"),
        },
        // The comment box's: under the Set's title and no Question, because it
        // answers none (ADR-0028).
        store::Origin::Set { set } => match titled(set) {
            Some(title) => format!("Attached to the Question Set \"{title}\" as a whole:"),
            None => "Attached to a Question Set as a whole:".to_owned(),
        },
    }
}

/// How large a file is said to be in that listing.
///
/// Rounded, and in whichever unit keeps it to a few digits: what the number is
/// for is a session deciding whether to open something and what it will find
/// when it does, rather than accounting. Decimal units, the way a file manager
/// says it and the way the human who attached the file was told its size.
pub(crate) fn sized(bytes: i64) -> String {
    let bytes = bytes.max(0);

    for (unit, scale) in [
        ("GB", 1_000_000_000.0),
        ("MB", 1_000_000.0),
        ("kB", 1_000.0),
    ] {
        if bytes as f64 >= scale {
            return format!("{:.1} {unit}", bytes as f64 / scale);
        }
    }

    match bytes {
        1 => "1 byte".to_owned(),
        bytes => format!("{bytes} bytes"),
    }
}

/// And the same prompt once more, with the one instruction the first session of
/// a Conversation nobody has named gets: pick the branch a name.
///
/// A Conversation is started on a name Verkstead invented, because there has to
/// be a branch to cut and nobody has thought about the work yet. Nothing is
/// drawn under that name — see the store's `Conversation::naming` — and this is
/// the other half of that: the session that reads the Brief first is the first
/// thing in the system that knows what the work is about, so naming the branch
/// is its job.
///
/// Said as an instruction with a reason rather than as a rule, and said last, so
/// that it is read as the first thing to do rather than as what the session is
/// for. What it asks for is one `git branch -m` before anything lands on the
/// branch: a rename with commits already on it works exactly as well, and a
/// human reading the pull request later sees one name rather than two.
///
/// Nothing is asked back. Verkstead reads the rename off the checkout the way it
/// reads commits — see [`crate::renames`] — so a session that renames has
/// reported it, and one that leaves the name alone has settled for it.
///
/// A branch nobody is waiting on is the prompt unchanged, which is every session
/// but one: a Conversation the human named had nothing to leave to anybody, and
/// after the first session the name is the Conversation's whatever it is.
pub(crate) fn naming(prompt: &str, naming: bool) -> String {
    if !naming {
        return prompt.to_owned();
    }

    format!(
        "{}\n\n# This branch has no name yet\n\nThe branch this session starts on \
         carries a name Verkstead invented at random, because the work had not \
         been read by anybody when it was cut. Switch it to a short kebab-case \
         name taken from what the work above is about — `git branch -m <name>` \
         in this worktree — before anything lands on it, and carry on. There is \
         nobody to ask and nothing to report: the rename is read off the \
         checkout, and the name is left as it is by leaving it alone.\n",
        prompt.trim_end(),
    )
}

/// The same prompt again, with the devices of the cluster named under it, and
/// which of them this session may move its work onto (ADR-0020, *The agent's
/// call*; ADR-0029, *Consent stays off by default, and is told*).
///
/// `cluster` is read **from this device's side** — see
/// [`crate::transfers::cluster`]. It opens on this device, by name, id and the
/// OS word its Device Reading spells, which is what gives *something this
/// platform cannot do* a referent. Then every other member, the permitted ones
/// first: each with its id as well as its name, because a name is a hostname
/// and two devices can share one, and with the word for its OS the device
/// select draws, a WSL being *Linux (WSL)* rather than the Windows machine it
/// shares a hostname with: the OS is the whole reason a session reaches for
/// this. No word on whether one is awake: the prompt is read once, at launch,
/// and `verkstead transfer` finds out for itself.
///
/// **Every member, permitted or not.** Nothing is ticked by default, so a
/// list of the permitted ones alone is, on most Conversations, a session never
/// told the Windows machine it needs exists — and one never told cannot ask for
/// it. So a device not permitted is named as one, and calling for it is a
/// request the human is asked about (ADR-0029).
///
/// **Said, rather than left neutral like the listings above it**, because what
/// the call is for is not in the Brief: a list with no word on when to use it
/// is one no session would think to.
///
/// Applied at the launch point to the fresh prompt and the carried note alike,
/// so a session carried on at the far end is told where it may go from *there*.
///
/// **Nothing on a Verkstead of one device**: a heading over nothing, or a
/// sentence about a verb with nowhere to go, would tell a session that moving
/// was on the table.
pub(crate) fn transferable(prompt: &str, cluster: Option<&crate::transfers::Cluster>) -> String {
    let Some(cluster) = cluster else {
        return prompt.to_owned();
    };

    let listed: Vec<String> = cluster
        .members
        .iter()
        .map(|placed| {
            format!(
                "- **{}** (id `{}`), {} — {}.",
                placed.member.name,
                placed.member.device,
                placed.member.os,
                if placed.permitted {
                    "permitted"
                } else {
                    "not permitted yet"
                },
            )
        })
        .collect();

    format!(
        "{}\n\n# The devices of this cluster\n\nThis session is running on **{}** \
         (id `{}`), {}. The other devices of the human's cluster, and whether this \
         Conversation's work may be moved onto each:\n\n{}\n\nWhen the work needs \
         something this platform cannot do — building or testing for another \
         operating system, say — run `verkstead transfer <device>`, naming it by \
         its name or its id. Accepted, this session is ended once the turn is \
         over. To a permitted device that answers, the work carries on over there: \
         the same conversation, the branch and the Worktree with it.\n\nTo a device \
         not permitted yet, or permitted and not awake, the call is a request \
         rather than a refusal: the turn ends the same way, and Verkstead asks the \
         human with a Question Set of its own whether to move the work there. Either \
         it moves, or this conversation carries on here with a note saying the work \
         stays. Refused — a name that is no device's or is two devices', or a device \
         that answers lacking something the work needs — it exits non-zero and says \
         why, and nothing moves: pick another device or ask the human. `verkstead \
         guide` says more.\n",
        prompt.trim_end(),
        cluster.name,
        cluster.id,
        cluster.os,
        listed.join("\n"),
    )
}

/// The same prompt again, with the one thing this machine will not do said
/// under it: run a binary the session builds, where Smart App Control is
/// enforcing — see [`crate::app_control`].
///
/// **Which is what this whole feature is for.** A session that compiles a GUI
/// application and then launches it to look at what it changed gets *An
/// Application Control policy has blocked this file* instead, and the agent is
/// left to work out by eye that the block is the machine rather than its own
/// build. Being told at launch costs one short section and saves a session
/// discovering it the long way and rounding through the human for every check.
///
/// **Enforcing alone.** Evaluation blocks nothing today, so a session warned
/// about it would be spending its context on a condition that is not there —
/// the two human surfaces are where that state is said, because the thing to do
/// about it is a decision rather than a way of working. Nothing at all on a
/// machine with the setting off, which is every Unix and every Windows box the
/// human has turned it off on.
///
/// **And it says what is *not* blocked**, because the useful half of the answer
/// is that everything short of running the output works: a session can build,
/// test, publish and package, and the one thing it cannot do is start what came
/// out. A section that said only *blocked* would be one an agent read as a
/// reason not to try.
///
/// Applied at the launch point to the fresh prompt and the carried note alike,
/// the way the cluster's devices are: a session carried onto this machine is
/// running here now, and what this machine will not run is exactly the sort of
/// thing it cannot know from its own context.
pub(crate) fn app_controlled(prompt: &str, app_control: Option<AppControl>) -> String {
    if app_control != Some(AppControl::Enforcing) {
        return prompt.to_owned();
    }

    format!(
        "{}\n\n# What this machine will not run\n\nSmart App Control is enforcing on \
         this machine, so an executable you build here will not start: Windows refuses \
         it with *An Application Control policy has blocked this file*, whatever \
         directory it is in and whether or not it is in your own worktree. There is \
         nothing to get around it with — the policy takes no allow rule and trusts no \
         certificate added on this machine — and `dotnet exec` is no way in either, a \
         WinUI application crashing as it bootstraps.\n\nWhat still works is everything \
         short of running the output: building, testing, publishing, packaging and \
         making an installer all do what they always did. So take a build that \
         succeeded as the result, and leave looking at the running program to the \
         human. Turning the setting off is their decision, in Windows Security, and it \
         is one they cannot undo without reinstalling Windows — so it is theirs to \
         make rather than yours to ask for.\n",
        prompt.trim_end(),
    )
}

/// The whole of what a **resumed** session is primed with: the note saying the
/// work has been moved onto this machine (ADR-0020, *Transfer*).
///
/// **The note alone, rather than the note over the ordinary re-prime.** This
/// session is the one that was running on the other device, carried on: it has its
/// own context, it is part way through its own turn, and the Brief, the handoff and
/// the digest of what has been settled are all already in it. Being told again what
/// it already knows is worse than being told nothing — so what it is sent is the
/// one thing it cannot know, which is that the ground has moved under it.
///
/// **Two facts, and they are the two that changed.** The `machine` the work now
/// runs on, and the `worktree` it is now checked out at — the directory the agent
/// has been editing all along, at a path that is this device's rather than the
/// other one's. Everything else about the work is what it was.
///
/// **And `attachments` where there are any**, which is the same fact about the
/// other directory a session is given. The files the human attached are read at a
/// path made of the Data Directory and the Conversation's id, and a landing gives
/// the Conversation an id of this device's inside a Data Directory of this
/// device's — so on the platforms that bind them where they really are, the path
/// in the agent's context is the sending machine's. `None` is a Conversation with
/// nothing attached, which is told nothing about attachments at all, exactly as an
/// ordinary session's prompt tells it nothing — see [`attached`]. On Linux the
/// mount makes one path of it everywhere and this says what it already knew,
/// which is worth more than a rule about platforms that the note would have to
/// carry.
///
/// **And the third thing, where there is one: the Question Sets it was idling
/// on.** A blocking ask is a wait held open by a shell command, and that command
/// died with the process on the other machine — so the session comes back to a
/// question it asked, no wait in front of it, and an id that is not the id the Set
/// has here. Each of them is named both ways round and with the line that fetches
/// the Answers, which is the one `verkstead ask` itself points a session at when a
/// wait is killed. `sets` is empty for a session that was idling on nothing, which
/// is most of them, and nothing is said about them at all.
///
/// Written as a statement rather than an instruction. There is nothing for the
/// session to do about a move, and a prompt that told it to start again would be
/// undoing the whole point of resuming it. The Sets are the one place that bends,
/// because a wait that has gone is something to do again rather than something to
/// know.
pub(crate) fn moved(
    machine: &str,
    worktree: &Path,
    attachments: Option<&Path>,
    sets: &[CarriedSet],
) -> String {
    let mut note = format!(
        "This Conversation has been moved onto another machine and you are running on it \
         now: **{machine}**. Nothing about the work has changed — this is the \
         conversation above carried on rather than a new one.\n\nWhat has changed is \
         where the work sits on disk: your worktree is at `{}` now, the same checkout \
         at a path of this machine's. Carry on from where you were.\n",
        worktree.display(),
    );

    if let Some(attachments) = attachments {
        note.push_str(&format!(
            "\nThe files attached to this Conversation moved with it and are at `{}` now, \
             for the same reason: that path is made of this machine's own directories and \
             this machine's own id for the Conversation, so it is not the one you have been \
             reading them at.\n",
            attachments.display(),
        ));
    }

    if sets.is_empty() {
        return note;
    }

    note.push_str(
        "\nAnd the Question Sets you were waiting on came across under new ids, every id \
         of a moved record being renumbered as it lands. The waits themselves are gone — \
         each was a command running on the other machine — but the Sets are still open \
         and still the human's to answer, so come back for the Answers by the id each has \
         here:\n\n",
    );

    for set in sets {
        match set.was {
            Some(was) => note.push_str(&format!(
                "- The Set you asked as {was} is Set {now} here: `verkstead answers {now}`\n",
                now = set.now,
            )),
            None => note.push_str(&format!(
                "- Set {now} is still open here: `verkstead answers {now}`\n",
                now = set.now,
            )),
        }
    }

    note.push_str(
        "\nA Set nobody has answered yet refuses that command rather than waiting on the \
         door, so ask again when the nudge lands.\n",
    );

    note
}

/// The note a session is resumed with after the human's answer to a Question Set
/// it was waiting on added to its sandbox: a repository beside the work, or an
/// MCP server (ADR-0028, *The carrying-on is the Carried Conversation's, on
/// this device*).
///
/// **The other occasion for the same resume**, and the note says the same three
/// things [`moved`] does in the order the agent needs them: that it is the
/// conversation above carried on, what changed, and what to do next — which here
/// is one thing, reading the Answers it was waiting for. Its wait died with the
/// session that was ended, before the Response was stored, so nothing has handed
/// it the Answers yet and the line that fetches them is given whole.
///
/// `title` is the Set's own, where its body could be read; `added` is each thing
/// that came with the Answers, already in words.
pub(crate) fn widened(set_id: i64, title: Option<&str>, added: &[String]) -> String {
    let set = match title {
        Some(title) => format!("Question Set {set_id}, *{title}*"),
        None => format!("Question Set {set_id}"),
    };

    let mut note = format!(
        "The human answered {set}, and the answer added to your sandbox, so Verkstead ended \
         the session that was waiting on it and started this one with it. Nothing else about \
         the work has changed — this is the conversation above carried on rather than a new \
         one.\n"
    );

    if !added.is_empty() {
        note.push_str("\nWhat came with the answer, which this session has:\n\n");

        for one in added {
            note.push_str(&format!("- {one}\n"));
        }
    }

    note.push_str(&format!(
        "\nYour `verkstead ask` was ended with the session before the Answers were stored, so \
         read them now, once, and carry on from there:\n\n    verkstead answers {set_id}\n"
    ));

    note
}

/// The note a session is resumed with after the human answered **Keep it here**
/// to the Set Verkstead asked for its own `verkstead transfer` (ADR-0029,
/// *Verkstead asks with a Question Set of its own*).
///
/// [`widened`]'s occasion one along: the conversation above carried on, what
/// changed — nothing but where the work is not going — and what to do next,
/// which is the work it was doing, here. `title` is the Set's own, where its
/// body could be read.
pub(crate) fn kept(set_id: i64, title: Option<&str>) -> String {
    let set = match title {
        Some(title) => format!("Question Set {set_id}, *{title}*"),
        None => format!("Question Set {set_id}"),
    };

    format!(
        "You asked to move the work to another device, and Verkstead asked the human about it \
         with {set}. They answered **Keep it here**: the work stays on this device, and nothing \
         has moved. Verkstead ended the session that made the call, as an accepted call ends \
         one, and started this one to carry it on — this is the conversation above carried on \
         rather than a new one.\n\nCarry on with the work here. Don't call `verkstead \
         transfer` for that device again unless something has changed; where the work still \
         needs it, say why with `verkstead ask`.\n"
    )
}

/// The note a session is resumed with after it was **cut off**: stopped part way
/// through its step rather than finishing it.
///
/// [`kept`]'s occasion one along, and the quietest of the four. Nothing about the
/// work changed — the sandbox is the one it had, the Worktree is where it left
/// it, and the only fact it does not already hold is that something stopped it
/// and this is it picked up again. So the note says that in a sentence and then
/// gets out of the way.
///
/// **And why it stopped is not in it.** The stop wrote its own Notice at the time,
/// in words about the sign-out or the press or the window that caused it, and the
/// agent's own Capture holds whatever it had reached. A note that explained the
/// stop would be Verkstead guessing at a story the record already tells better.
///
/// **Nor who stopped it**, which is the same rule one step along. Verkstead ended
/// some of them — a sign-out, a **Force stop**, an account out of window, a
/// stall — and ended none of the two this occasion is most for: a harness that
/// crashed or exited badly mid-turn, and a restart, a kill or a shutdown that
/// took the whole process with it. So the sentence says the session stopped
/// rather than that anybody stopped it, there being nothing here that knows
/// which.
///
/// **Except where `ceiling` names one**, which is the one exception there is and
/// is ADR-0032's amendment to the rule above. A session the kernel killed for
/// passing its **Memory Ceiling** is told so, with the figure it passed, because
/// what it is mid-turn in is the thing that killed it: told, it narrows the work,
/// runs it in parts or says it cannot be run here, and not told it runs the same
/// thing again — which is what the restart loop the ceiling answers was made of.
/// One sentence, beside the one above rather than instead of it: nothing else
/// about the work changed, and the agent still needs to know it is the session it
/// was. `None` is every other way a session is cut off, and every session on a
/// Mac or a Windows box, where there is no ceiling to pass.
///
/// **`sets` is the one thing it does go on about**, where there are any: a
/// blocking ask is a wait held open by a command running in the session's
/// sandbox, and that command died with the process. So the agent comes back to a
/// question it asked with nothing in front of it, and the line that fetches the
/// Answers is given whole. **Under the ids it asked them under**, unlike
/// [`moved`]'s: nothing moved and nothing was renumbered, so there is one id per
/// Set and it is the one the agent already has. Empty for a session that was
/// idling on nothing, which is told nothing about Sets at all.
pub(crate) fn cut_off(ceiling: Option<u64>, sets: &[i64]) -> String {
    let mut note = "The session that was running here stopped part way through its step, and \
                    this session is that one carried on rather than a new one. \
                    Nothing about the work has changed: the worktree, the branch and the \
                    sandbox are the ones you had. Carry on from where you were.\n"
        .to_owned();

    if let Some(ceiling) = ceiling {
        note.push_str(&format!(
            "\nWhat stopped it was memory: the session passed this device's memory ceiling of \
             {ceiling}, and the kernel ended it and everything it had started. The ceiling is \
             the same for this session, so whatever you were running when it went is a thing \
             to run differently — narrower, in parts, or not on this device at all — rather \
             than again as it was.\n",
            ceiling = crate::sandbox::ceiling::said(ceiling),
        ));
    }

    if sets.is_empty() {
        return note;
    }

    note.push_str(
        "\nExcept for the Question Sets you were waiting on. Each wait was a command running \
         in the session that was stopped, so the waits are gone — but the Sets are still open, \
         still the human's to answer, and still under the ids you asked them under. Come back \
         for the Answers:\n\n",
    );

    for set in sets {
        note.push_str(&format!(
            "- Set {set} is still open: `verkstead answers {set}`\n"
        ));
    }

    note.push_str(
        "\nA Set nobody has answered yet refuses that command rather than waiting on the \
         door, so ask again when the nudge lands.\n",
    );

    note
}

/// One Question Set a resumed session was idling on, said both ways round.
///
/// **The id it has here is what a session does anything with**, and the id it had
/// is what it knows the question by: the agent asked it on the other machine and
/// has that number in its own context, so a note naming only the new one would
/// leave it to guess which of its questions had become which.
///
/// `was` is `None` for a Set the landing's own map has nothing to say about,
/// which is not a case a move makes — every Set of an arriving record is
/// renumbered by that map — but is one a reader of the note can still act on. The
/// new id is the load-bearing half.
pub(crate) struct CarriedSet {
    /// What the Set was asked under, on the machine the work came from.
    pub(crate) was: Option<i64>,

    /// And what it landed as here, which is what `verkstead answers` takes.
    pub(crate) now: i64,
}

/// The opening line and the one thing said beside it wherever a session is
/// started: how to reach the human.
///
/// On its own only for the session a **Tinker** start opens, which has no
/// documents to be told the work in — everything else built here goes on to
/// [`on_the_documents`], which is this with them under it.
fn alone(opening: &str) -> String {
    format!("{opening} Nothing else in this session tells you how to reach me.\n")
}

/// The body they are all primed with, under whichever opening line names the
/// skill.
fn on_the_documents(opening: &str, brief: &str, handoff: Option<&str>) -> String {
    let mut prompt = format!(
        "{}\n# The Brief this started from\n\n{brief}\n",
        alone(opening)
    );

    if let Some(handoff) = handoff {
        prompt.push_str(&format!(
            "\n# What the grilling settled, in its own words\n\n{handoff}\n"
        ));
    }

    prompt
}

#[cfg(test)]
mod tests {
    /// The breakdown skill's path — Verkstead's fork of to-tasks, which is what
    /// the task-list direction runs instead of building anything itself.
    ///
    /// The one mount path no prompt here names. Nothing launches a session into
    /// the breakdown: the grilling session reads on into it, in the grilling
    /// skill's own words, so what this is for is holding that promise to a test.
    const BREAKING_DOWN: &str = "verkstead/breaking-down/SKILL.md";

    use super::*;

    /// The skills this binary ships, each by its name `verkstead/<skill>/…`,
    /// read out of the built-in pack the way [`Skills::installed`] reads them.
    struct Bundled;

    impl Bundled {
        fn iter() -> impl Iterator<Item = String> {
            let shipped = built_in::verkstead();
            let manifest = shipped.manifest(Platform::HERE).expect("the pack reads");
            manifest
                .packs
                .into_iter()
                .flat_map(move |pack| {
                    let files = shipped.files().within(&pack.directory).unwrap_or_default();
                    files.into_iter().map(move |file| {
                        Path::new(&pack.name)
                            .join(file)
                            .iter()
                            .map(|component| component.to_string_lossy().into_owned())
                            .collect::<Vec<_>>()
                            .join("/")
                    })
                })
                .collect::<Vec<_>>()
                .into_iter()
        }

        fn get(name: &str) -> Option<Vec<u8>> {
            let shipped = built_in::verkstead();
            let manifest = shipped.manifest(Platform::HERE).expect("the pack reads");
            manifest.packs.iter().find_map(|pack| {
                let file = Path::new(name).strip_prefix(&pack.name).ok()?;
                shipped.files().read(&pack.directory.join(file))
            })
        }
    }

    /// The skills as a session finds them where a bind makes the path, which is
    /// what a test about a *prompt* is about: what these hold to is the
    /// sentence a session reads, and the directory named in it is one thing on
    /// the platform the suite runs on.
    ///
    /// Nothing is installed anywhere. A prompt is a string built from a path,
    /// so a fixture that wrote out a hundred files to get one would be proving
    /// something else.
    fn mounted() -> Skills {
        Skills {
            path: PathBuf::from(INSIDE),
            inside: PathBuf::from(INSIDE),
            shipped: vec![crate::plugins::manifest::RESERVED.to_owned()],
            loaded: Arc::default(),
            settled: Arc::new(tokio::sync::watch::Sender::new(false)),
        }
    }

    /// And one skill's path as that session reads it.
    fn at(skill: &str) -> String {
        mounted().named(skill)
    }

    /// What the skill is read as, whichever way this build carries it.
    fn skill(name: &str) -> String {
        let file = Bundled::get(name).unwrap_or_else(|| panic!("{name} is one of the skills"));

        String::from_utf8(file).expect("a skill is markdown")
    }

    /// The same, as one long line: the skills are wrapped at eighty columns, so
    /// a phrase held here against several of them would otherwise turn on where
    /// each copy happened to break.
    fn flowed(name: &str) -> String {
        skill(name).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Every example stage line a skill writes, as a line the roadmap's own
    /// reader would be handed.
    ///
    /// An example is what an agent copies, so an example that declares nothing
    /// is a roadmap line that declares nothing. The placeholder label `NN`
    /// becomes a number on the way past: `checklist::entry` reads digits, a
    /// roadmap's labels being numbers, and a line standing in for a line is
    /// still the line being held to this.
    fn stage_lines(skill: &str) -> Vec<String> {
        skill
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("- [") && line.contains("[brief]("))
            .map(|line| line.replace("] NN:", "] 07:"))
            .collect()
    }

    /// Every path a session is sent to, which is every skill this binary ships.
    ///
    /// The constants are relative to the directory the skills are in, which is
    /// not one path — see [`Skills::inside`] — so this is the list of what is
    /// under it, and what holds each of them to a skill that is really there.
    const NAMED: [&str; 13] = [
        GRILLING,
        BREAKING_DOWN,
        IMPLEMENTING,
        STAGING,
        NEXT_STAGE,
        NEXT_TASK,
        SUBMITTING,
        ADDRESSING,
        REVIEWING,
        RESPONDING,
        INSTRUCTION,
        FOLLOWING_UP,
        INVESTIGATING,
    ];

    /// A skill installed where a mount will put both paths says what it always
    /// said.
    #[test]
    fn a_skill_at_the_mount_is_installed_word_for_word() {
        let said = b"Read /verkstead/skills/verkstead/staging/SKILL.md, then write \
                     /tmp/verkstead/handoff.md.\n";

        assert_eq!(
            said_at(said, Path::new(INSIDE), handoffs::INSIDE).as_ref(),
            said,
            "the platform whose mounts make those paths needs nothing said differently",
        );
    }

    /// And one installed where none does says where each of them really is.
    ///
    /// Every mention of either, because a skill names as many of its neighbours
    /// as it sends a session to — the skills by the directory they were
    /// installed in, which is one path for the installation, and the handoff
    /// through HOME, which is the one thing about it that differs per
    /// Conversation. And nothing else about the text at all.
    #[test]
    fn a_skill_installed_off_the_mount_names_the_paths_a_session_would_find() {
        let inside = Path::new("/Users/you/Library/Application Support/Verkstead/skills");

        let said = said_at(
            b"Read /verkstead/skills/verkstead/staging/SKILL.md, then \
              /verkstead/skills/verkstead/breaking-down/SKILL.md, and write \
              /tmp/verkstead/handoff.md.\n",
            inside,
            handoffs::SAID_INSIDE_HOME,
        );

        assert_eq!(
            String::from_utf8(said.into_owned()).unwrap(),
            "Read /Users/you/Library/Application Support/Verkstead/skills/verkstead/staging/SKILL.md, \
             then /Users/you/Library/Application Support/Verkstead/skills/verkstead/breaking-down/SKILL.md, \
             and write $HOME/verkstead/handoff.md.\n",
            "a session told to read or write a path has to be told one it can open",
        );
    }

    /// And what a session is told to read is the same directory, said the same
    /// way — the prompt and the skill text being two halves of one instruction.
    #[test]
    fn what_a_prompt_names_is_where_the_skills_were_installed() {
        let dir = tempfile::tempdir().unwrap();
        let skills =
            Skills::installed(Platform::HERE, dir.path()).expect("this binary carries skills");

        assert!(
            grilling(&skills, "# Rate limiting\n").contains(&skills.named(GRILLING)),
            "a prompt names the skill by the path this installation put it at",
        );
        // And there is a file at the far end of it. Held against what was
        // written rather than against what the prompt says, because the two are
        // the same file seen from two sides: on a Mac the prompt names the host
        // path and this reads that, and on Linux it names the mount, which the
        // bind makes for the sandbox and which the host running this has no
        // reason to have.
        assert!(
            skills.path().join(GRILLING).is_file(),
            "and that path is a file a session can open",
        );
    }

    /// Each of those paths is a skill this binary carries, under the mount.
    ///
    /// A prompt naming a path nothing is mounted at is a session told to read a
    /// file that is not there — every Conversation of that kind failing at the
    /// far end of the button, and failing for a typo nothing else would catch.
    #[test]
    fn every_skill_a_session_is_sent_to_is_one_this_binary_ships_at_the_mount() {
        for path in NAMED {
            assert!(
                Bundled::get(path).is_some(),
                "{path} names a skill this binary does not carry, so a session \
                 sent there is one handed a path to nothing"
            );
        }
    }

    /// And the list above is the whole of them, so a skill that lands without a
    /// path to reach it by is a skill nothing can be sent into.
    #[test]
    fn every_skill_this_binary_ships_has_a_path_a_session_reaches_it_by() {
        for name in Bundled::iter() {
            assert!(
                NAMED.contains(&name.as_str()),
                "{name} is shipped and nothing names it, so no session can be \
                 sent into it and nothing holds its path to the mount"
            );
        }
    }

    /// Where the shared commit-summary block starts, and the last line of it.
    /// Every skill that commits work carries the block word for word; what
    /// follows it differs from skill to skill, so the end is found by its own
    /// last line rather than by whatever section comes after.
    const SUMMARY_BLOCK: &str = "### What the message body says";
    /// The example's closing fence, which is the last line of the block now the
    /// diagram comes after the prose. The opening fence names its language, so
    /// this matches the closing one and nothing else.
    const SUMMARY_BLOCK_END: &str = "    ```\n";

    /// The block as one skill carries it, cut out so that the five can be held
    /// against each other.
    fn summary_block(name: &str) -> String {
        let text = skill(name);
        let start = text
            .find(SUMMARY_BLOCK)
            .unwrap_or_else(|| panic!("{name} should ask for the commit's summary:\n{text}"));
        let rest = &text[start..];
        let end = rest
            .find(SUMMARY_BLOCK_END)
            .unwrap_or_else(|| panic!("{name} should carry the whole block:\n{rest}"))
            + SUMMARY_BLOCK_END.len();

        rest[..end].to_string()
    }

    /// The heading the shared companion block opens with. The three skills that
    /// end a piece of work carry it word for word, and it runs to the next
    /// heading — there being nothing else in the section.
    const COMPANION_BLOCK: &str = "### And every companion repository you committed in";

    /// That block as one skill carries it, cut out so that the three can be held
    /// against each other.
    fn companion_block(name: &str) -> String {
        let text = skill(name);
        let start = text.find(COMPANION_BLOCK).unwrap_or_else(|| {
            panic!("{name} should carry every companion it committed in to a pull request:\n{text}")
        });
        let rest = &text[start + COMPANION_BLOCK.len()..];
        let end = rest.find("\n#").map_or(rest.len(), |at| at + 1);

        format!("{COMPANION_BLOCK}{}", &rest[..end])
    }

    /// The whole reason the fork exists: the twelve lines it came from say to
    /// interview the human and never say how, because on a workstation the
    /// global `CLAUDE.md` said it — and the one a root may hold inside is the
    /// human's own text rather than anywhere Verkstead says how to ask.
    #[test]
    fn the_grilling_skill_says_how_to_reach_the_human() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        assert!(
            grilling.contains("verkstead guide"),
            "the Guide is where an agent learns to ask, and it ships inside the binary"
        );
        assert!(
            grilling.contains("verkstead ask"),
            "and the ask is what actually reaches the human"
        );
        assert!(
            !grilling.contains("askance"),
            "the real askance stays installed on the host: the agent-facing surface in here \
             is Verkstead's own"
        );
    }

    /// A grilling ends by the agent's own closing move, so the skill has to say
    /// what that move is. Nothing else will tell it: there is no button that
    /// ends a grilling, and a session that never proposed wrapping up would grill
    /// until the human closed it.
    #[test]
    fn the_grilling_skill_says_how_a_grilling_ends() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        assert!(
            grilling.contains("proposal:"),
            "the closing Set is marked by the block it carries, so the skill has to name it"
        );

        for direction in ["inline", "task-list", "roadmap"] {
            assert!(
                grilling.contains(direction),
                "the skill should name the {direction} direction, which is one of the three"
            );
        }

        assert!(
            grilling.contains("rationale"),
            "the chooser draws the agent's reasoning beside the choices, and a proposal \
             without one is refused"
        );
    }

    /// A pick lets the session proceed and never makes it, so the skill has to
    /// say what proceeding *is* and what the way back is.
    ///
    /// Nothing enforces this end of it. Verkstead watches for the picked
    /// direction's artifact and for nothing else, so a session that answered a
    /// pick by writing one of the other two would have decided the direction in
    /// the human's place — and the only thing standing between it and that is
    /// the skill saying so.
    #[test]
    fn the_grilling_skill_says_a_pick_is_argued_with_by_proposing_again() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        let (_, after) = grilling
            .split_once("### After they pick")
            .expect("what a pick means is a thing the skill carries");
        let (picked, _) = after
            .split_once("### When they pick inline")
            .expect("with the three branches after it");

        assert!(
            picked.contains("does not make you"),
            "a pick lets the session proceed and never makes it: {picked}"
        );
        assert!(
            picked.contains("propose again") || picked.contains("Propose again"),
            "and the way to argue with one is another proposal: {picked}"
        );
        assert!(
            picked.contains("never do"),
            "which leaves writing a different artifact as the thing it may not \
             do — the decision the chooser exists to take out of its hands: \
             {picked}"
        );
        assert!(
            !grilling.contains("on one Set and no others"),
            "and a proposal is no longer one-per-grilling: a refused round is \
             followed by another, and so is a pick that leaves something open: \
             {grilling}"
        );
    }

    /// A task-list pick does not end the grilling: the same session writes the
    /// backlog, holding everything the grilling settled. Nothing else tells it so
    /// — no second prompt is sent, because no second session is started — so the
    /// skill it is already inside has to carry the branch and name the skill it
    /// reads on into.
    #[test]
    fn the_grilling_skill_says_to_break_the_work_down_where_a_task_list_is_picked() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        assert!(
            grilling.contains(&at(BREAKING_DOWN)),
            "the branch is a skill to read, named by the path the sandbox mounts it at: \
             {grilling}"
        );
        assert!(
            flowed("verkstead/grilling/SKILL.md").contains("Do not start task 01"),
            "the backlog is where this session stops: the tasks are the runner's, \
             a fresh session each: {grilling}"
        );
    }

    /// Nor does a roadmap pick, and for the same reason one level up: the stage
    /// briefs are worth what the context that settled them can put in them. Same
    /// branch to carry, and one thing more to say — this tail goes past the
    /// artifact to the pull request, where the breakdown's stops at the commit.
    #[test]
    fn the_grilling_skill_says_to_stage_the_work_where_a_roadmap_is_picked() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        assert!(
            grilling.contains(&at(STAGING)),
            "the branch is a skill to read, named by the path the sandbox mounts it at: \
             {grilling}"
        );
        assert!(
            grilling.contains("pull request"),
            "and this one carries the branch the rest of the way, which the session \
             has to know before it stops at the commit: {grilling}"
        );
        assert!(
            grilling.contains("Do not start stage 01"),
            "the roadmap is where this session stops: each stage is a Conversation of \
             its own, on a branch of its own: {grilling}"
        );
    }

    /// A session is pointed at the skill by the prompt, and nothing else in the
    /// sandbox says what it is for.
    #[test]
    fn a_grilling_session_is_started_by_naming_the_skill() {
        let prompt = grilling(&mounted(), "# Rate limiting\n\nThe API has none.\n");

        assert!(
            prompt.contains(&at(GRILLING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.ends_with("# Rate limiting\n\nThe API has none.\n"),
            "and the Brief is what follows, whole: {prompt:?}"
        );
    }

    /// The handoff is the whole reason an inline implementation is a fresh
    /// session, so the skill that ends a grilling has to say where it goes —
    /// and it is the path the sandbox mounts, not one an agent may improvise.
    ///
    /// On the far side of the pick, which is the other half of it: an inline
    /// pick is what the handoff is written *for*, and one written before the
    /// closing Set would be handing over an understanding the human had not yet
    /// answered.
    #[test]
    fn the_grilling_skill_says_where_the_handoff_is_written() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        assert!(
            grilling.contains(crate::handoffs::HANDOFF_INSIDE),
            "the skill has to name the path Verkstead reads the handoff back from"
        );
        assert!(
            grilling.contains("handoff"),
            "and call it what the Timeline and the workbench call it"
        );

        let (before, after) = grilling
            .split_once("### When they pick inline")
            .expect("the inline pick is a branch the skill carries");

        assert!(
            !before.contains(crate::handoffs::HANDOFF_INSIDE),
            "nothing is written before the pick: a refused proposal would cost a \
             rewrite, and the Set is meant to be cheap to send — {before}"
        );
        assert!(
            after.contains(crate::handoffs::HANDOFF_INSIDE),
            "and the inline branch is where it is written: {after}"
        );
    }

    /// And the other two pick no handoff up at all. What they settle is the
    /// artifact they commit, so a handoff on either path would be a second
    /// record of the plan that nothing downstream reads.
    #[test]
    fn the_grilling_skill_writes_no_handoff_on_the_picks_that_commit_one() {
        let grilling = skill("verkstead/grilling/SKILL.md");

        let (_, tails) = grilling
            .split_once("### When they pick a task list")
            .expect("the task-list pick is a branch the skill carries");

        let (task_list, rest) = tails
            .split_once("### When they pick a roadmap")
            .expect("and the roadmap pick is the one after it");
        let (roadmap, _) = rest
            .split_once("### When they don't accept")
            .expect("with the refusal branch after that");

        for (named, branch) in [("task list", task_list), ("roadmap", roadmap)] {
            assert!(
                !branch.contains(crate::handoffs::HANDOFF_INSIDE),
                "a {named} pick writes the plan into the repository and no handoff \
                 anywhere: {branch}"
            );
        }
    }

    /// The sessions ended on the Done signal are told to give it, and nothing in
    /// what they read says they are ended by going quiet — which is the guess
    /// the signal replaced, and a session that believed it would idle waiting to
    /// be ended. See ADR-0018.
    #[test]
    fn the_skills_ended_on_the_done_signal_say_to_give_it() {
        for name in [
            "verkstead/next-task/SKILL.md",
            "verkstead/next-stage/SKILL.md",
            "verkstead/breaking-down/SKILL.md",
            "verkstead/staging/SKILL.md",
            "verkstead/implementing/SKILL.md",
            "verkstead/instruction/SKILL.md",
            "verkstead/addressing/SKILL.md",
            "verkstead/reviewing/SKILL.md",
            "verkstead/responding/SKILL.md",
            "verkstead/submitting/SKILL.md",
            "verkstead/following-up/SKILL.md",
            "verkstead/investigating/SKILL.md",
        ] {
            let skill = skill(name);

            assert!(
                flowed(name).contains("run `verkstead done`"),
                "{name} has to tell the session to run `verkstead done`"
            );
            assert!(
                !skill.contains("go quiet") && !skill.contains("gone quiet"),
                "and nothing in {name} says quiet ends a session: {skill}"
            );
        }

        let grilling = skill("verkstead/grilling/SKILL.md");
        let (_, picked) = grilling
            .split_once("### After they pick")
            .expect("the grilling skill carries what follows a pick");

        for branch in [
            "### When they pick inline",
            "### When they pick a task list",
            "### When they pick a roadmap",
        ] {
            let (_, rest) = picked
                .split_once(branch)
                .unwrap_or_else(|| panic!("the grilling skill carries {branch:?}"));
            let this = rest.split("\n### ").next().unwrap();

            assert!(
                this.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .contains("run `verkstead done`"),
                "{branch} has to end on `verkstead done`: {this}"
            );
        }
        assert!(
            !grilling.contains("go quiet") && !grilling.contains("going quiet"),
            "and nothing in the grilling skill says quiet ends a session: {grilling}"
        );
    }

    /// Any session may run a build in the background, so every skill points at
    /// the Guide's section on declaring a wait. See ADR-0018.
    #[test]
    fn every_skill_says_to_declare_a_wait_on_background_work() {
        for name in NAMED {
            let skill = flowed(name);

            assert!(
                skill.contains("run `verkstead waiting`")
                    && skill.contains("*Waiting in the background*"),
                "{name} has to point at declaring a wait: {skill}"
            );
        }
    }

    /// The four skills whose sessions may leave a memo teach it, both
    /// invocations of it — the titled one, and what a title is for — and no
    /// other skill names the command: their sessions
    /// are refused it, and a skill that mentioned it would be sending them to a
    /// refusal. See ADR-0023.
    #[test]
    fn only_the_skills_with_a_next_session_teach_the_memo() {
        let teaching = [NEXT_TASK, IMPLEMENTING, NEXT_STAGE, INSTRUCTION];

        for name in NAMED {
            let skill = flowed(name);

            if teaching.contains(&name) {
                assert!(
                    skill.contains("## Leaving a memo for the sessions after you")
                        && skill.contains("verkstead memo 'The transfer suite flakes' <<'MD'")
                        && skill.contains("what the human reads down the Timeline")
                        && skill.contains("verkstead memo --retire 42")
                        && skill.contains("*What earlier sessions left for you*"),
                    "{name} has to teach leaving a memo and retiring one: {skill}"
                );
            } else {
                assert!(
                    !skill.contains("verkstead memo"),
                    "{name}'s session is refused a memo, so it should not mention one: {skill}"
                );
            }
        }
    }

    /// The same four skills teach suggesting a preview, with a description in
    /// the heredoc's body, and point at the Guide's section for it, and no
    /// other skill names the command: their sessions are refused it. See
    /// ADR-0024.
    #[test]
    fn only_the_building_skills_teach_the_preview() {
        let teaching = [NEXT_TASK, IMPLEMENTING, NEXT_STAGE, INSTRUCTION];

        for name in NAMED {
            let skill = flowed(name);

            if teaching.contains(&name) {
                assert!(
                    skill.contains("## Suggesting a preview")
                        && skill.contains(
                            "verkstead preview \"Build and test\" <<'SH' \
                             cargo build && cargo run -- serve \
                             Starts the server on port 8422"
                        )
                        && skill.contains("What follows a blank line is the description")
                        && skill.contains("verkstead preview --retire \"Build and test\"")
                        && skill.contains("*The previews standing*")
                        && skill.contains("The Guide's *Suggesting a preview* section"),
                    "{name} has to teach suggesting a preview and point at the Guide: {skill}"
                );
            } else {
                assert!(
                    !skill.contains("verkstead preview"),
                    "{name}'s session is refused a preview, so it should not mention one: {skill}"
                );
            }
        }
    }

    /// The sessions a run ends on are refused while their branch has no pull
    /// request open, so their skills say so, and put the push and the pull
    /// request before the signal rather than after it. See ADR-0018.
    #[test]
    fn the_skills_ended_on_a_pull_request_open_it_before_they_signal() {
        for name in [
            "verkstead/next-task/SKILL.md",
            "verkstead/implementing/SKILL.md",
            "verkstead/staging/SKILL.md",
            "verkstead/submitting/SKILL.md",
        ] {
            let skill = flowed(name);

            assert!(
                skill.contains("no open pull request"),
                "{name} has to say a signal is refused without a pull request: {skill}"
            );

            let pushed = skill
                .find("git push -u origin HEAD")
                .unwrap_or_else(|| panic!("{name} pushes the branch"));
            let signalled = skill
                .rfind("run `verkstead done`")
                .unwrap_or_else(|| panic!("{name} ends on `verkstead done`"));

            assert!(
                pushed < signalled,
                "{name} has to push and open the pull request before the signal: {skill}"
            );
        }
    }

    /// And a companion's pull request is asked for at the signal rather than
    /// once the session is over, so the session that could open a missing one is
    /// still there to — see ADR-0018. The skills that send a session into a
    /// companion say so.
    #[test]
    fn the_skills_that_list_companions_say_their_pull_requests_are_asked_for_at_the_signal() {
        for name in [
            "verkstead/next-task/SKILL.md",
            "verkstead/implementing/SKILL.md",
            "verkstead/staging/SKILL.md",
        ] {
            let skill = flowed(name);

            assert!(
                skill.contains("asks GitHub about each of them when you run `verkstead done`"),
                "{name} has to say the companions are asked about at the signal: {skill}"
            );
            assert!(
                !skill.contains("about each of them once this session is over"),
                "and not once the session that could open a missing one has gone: {skill}"
            );
        }
    }

    /// No gate anywhere in the implementation: the agent commits on its own,
    /// and feedback consolidates when the branch is reviewed as a whole.
    #[test]
    fn the_implementation_skill_says_to_commit_without_asking() {
        let implementing = skill("verkstead/implementing/SKILL.md");

        assert!(
            implementing.contains("Commit"),
            "committing is what an implementation session is for"
        );
        assert!(
            implementing.contains("Nothing waits on approval"),
            "and there is no gate in front of it: {implementing}"
        );
        assert!(
            implementing.contains("verkstead ask"),
            "the one way to the human, for the questions the handoff did not settle"
        );
    }

    /// And the inline session carries its own branch the rest of the way: pushed,
    /// and opened as a draft pull request the target repository's own way. There is
    /// no step after this one, so a skill that held the branch back would leave the
    /// run with nowhere to go.
    #[test]
    fn the_implementation_skill_opens_the_pull_request_itself() {
        let implementing = skill("verkstead/implementing/SKILL.md");

        assert!(
            implementing.contains("docs/agents/git-workflow.md")
                && implementing.contains("Finish sequence"),
            "the process is the repository's, read out of the file that records it: \
             {implementing}"
        );
        assert!(
            implementing.contains("gh stack submit --auto"),
            "a stacked branch is submitted as a stack: {implementing}"
        );
        assert!(
            implementing.contains("gh pr create --draft"),
            "and an unstacked one opens a draft PR of its own: {implementing}"
        );
        assert!(
            !implementing.contains("Do not push"),
            "nothing holds the branch back any more — the session that built the work \
             carries it to a PR: {implementing}"
        );
        assert!(
            implementing.contains("Nothing waits on approval here either"),
            "and there is no gate in front of that either, as there is in front of \
             none: {implementing}"
        );
    }

    /// And a session that arrives to find the work already committed carries that
    /// to the pull request rather than reading *nothing to build* as *nothing to
    /// do*.
    ///
    /// The case Resume makes: the first session built the work and went before it
    /// pushed, and the fresh one launched over it is the only thing left that can
    /// finish the run.
    #[test]
    fn the_implementation_skill_says_what_a_second_session_does() {
        let implementing = skill("verkstead/implementing/SKILL.md");

        assert!(
            implementing.contains("Nothing to build is not nothing to do"),
            "a session that finds the work already committed carries it on rather \
             than ending on nothing: {implementing}"
        );
    }

    /// What the breakdown produces is a `.tasks/` backlog in the repository, so
    /// the fork has to say what to write and where — Verkstead reads it back off
    /// the branch and owns none of it.
    #[test]
    fn the_breakdown_skill_says_what_a_task_list_is_made_of() {
        let breaking_down = skill("verkstead/breaking-down/SKILL.md");

        for named in [".tasks/", "TODO.md", "NN-<slug>.md"] {
            assert!(
                breaking_down.contains(named),
                "the backlog is files in the repository, and {named} is one of them"
            );
        }

        assert!(
            breaking_down.contains("sequential"),
            "the order is the dependency, which is the one rule the breakdown has"
        );
    }

    /// The fork drops what a workstation-driven flow assumes and Verkstead
    /// supplies instead: the branch is already made, the feature is already
    /// chosen, and the plan commit is not something to ask permission for.
    #[test]
    fn the_breakdown_skill_drops_what_verkstead_already_supplies() {
        let breaking_down = skill("verkstead/breaking-down/SKILL.md");

        assert!(
            breaking_down.contains("The branch is\nalready made"),
            "a session that made its own branch would leave the work off the \
             Conversation's: {breaking_down}"
        );
        assert!(
            breaking_down.contains("Nothing waits on approval"),
            "and the plan commit has no gate in front of it, as no commit here does"
        );
        assert!(
            !breaking_down.contains("/next-task") && !breaking_down.contains("/clear"),
            "nobody is at a terminal to run a slash command, and Verkstead runs the \
             backlog itself: {breaking_down}"
        );
    }

    /// One session reads this, and the skill says which: the grilling one,
    /// carrying on from the pick with everything it settled still in its
    /// context. Nothing else launches a breakdown, so a skill that offered a
    /// second way in would be describing a session nobody starts.
    #[test]
    fn the_breakdown_skill_is_read_by_the_grilling_session_carrying_on() {
        let breaking_down = skill("verkstead/breaking-down/SKILL.md");

        assert!(
            breaking_down.contains("reading on"),
            "the way in is the session that settled the work carrying on: \
             {breaking_down}"
        );
        assert!(
            breaking_down.contains("no handoff document"),
            "and there is nothing else for it to have been handed — a task list \
             writes no handoff: {breaking_down}"
        );
    }

    /// The breakdown quiz is the human's decision to make, and it reaches them
    /// the only way anything does.
    #[test]
    fn the_breakdown_skill_puts_its_quiz_through_the_cli() {
        let breaking_down = skill("verkstead/breaking-down/SKILL.md");

        assert!(
            breaking_down.contains("verkstead guide") && breaking_down.contains("verkstead ask"),
            "the quiz is an ordinary Set, asked the way every Set is: {breaking_down}"
        );
        assert!(
            !breaking_down.contains("proposal:"),
            "and ordinary ones: the `proposal` block is the grilling's closing move, \
             and this runs after one was accepted"
        );
    }

    /// What the staging produces is a `docs/roadmaps/` roadmap in the
    /// repository, so the fork has to say what to write and where — Verkstead
    /// reads it back off the branch and owns none of it.
    #[test]
    fn the_staging_skill_says_what_a_roadmap_is_made_of() {
        let staging = skill("verkstead/staging/SKILL.md");

        for named in ["docs/roadmaps/", "ROADMAP.md", "NN-<slug>.md"] {
            assert!(
                staging.contains(named),
                "the roadmap is files in the repository, and {named} is one of them"
            );
        }

        assert!(
            staging.contains("sequential"),
            "the order is the dependency here as it is in a backlog: {staging}"
        );
    }

    /// The formats are the repository's rather than Verkstead's: what this fork
    /// writes is read back by whoever starts a stage, and by a human who wrote
    /// their roadmap by hand. So the two headings the readers turn on — the
    /// `## Stages` checkbox list and the brief's sections — have to be the ones
    /// they already write.
    #[test]
    fn the_staging_skill_writes_the_formats_the_stage_readers_expect() {
        let staging = skill("verkstead/staging/SKILL.md");

        assert!(
            staging.contains("## Stages") && staging.contains("- [ ] 01: <title> — [brief]("),
            "the checkbox list is what says how far the effort has got: {staging}"
        );

        for section in [
            "## Goal",
            "## Decisions in force",
            "## Proposed tasks (provisional)",
            "## Re-verify at start",
        ] {
            assert!(
                staging.contains(section),
                "a stage brief carries {section}, because starting the stage reads it"
            );
        }
    }

    /// And the line says what the stage stands on. Verkstead reads that off the
    /// line rather than out of the brief — see [`crate::declarations`] — so the
    /// fork has to ask for one on every stage line, in the wording the reading
    /// expects, and the prose notes above the list stay as the *why* behind
    /// them rather than a substitute for them.
    #[test]
    fn the_staging_skill_asks_for_a_declaration_on_every_stage_line() {
        let staging = flowed(STAGING);

        for wording in [
            "after 01",
            "no dependencies",
            "on linux",
            "on macos",
            "on windows",
        ] {
            assert!(
                staging.contains(wording),
                "`{wording}` is wording the reading expects: {staging}"
            );
        }

        assert!(
            staging.contains("Every line carries a declaration or none of them does"),
            "all or nothing, because a bare line there cannot be told from a forgotten \
             one: {staging}"
        );
        assert!(
            staging.contains("Dependency notes"),
            "and the prose notes stay, as the why behind the declarations: {staging}"
        );
    }

    /// Three skills write the end of a stage line — `staging` writes the line,
    /// `next-stage` annotates it in progress, `next-task` ticks it off — and
    /// every example line in all three carries a declaration, an example being
    /// what an agent copies. A roadmap that has lost one line's declaration
    /// declares on some lines and not others, which is the shape
    /// [`crate::declarations::judge`] refuses.
    #[test]
    fn every_example_stage_line_the_skills_write_declares() {
        for named in [STAGING, NEXT_STAGE, NEXT_TASK] {
            let text = skill(named);
            let lines = stage_lines(&text);

            assert!(
                !lines.is_empty(),
                "{named} writes that end of a stage line, so it shows one"
            );

            for line in lines {
                let entry = crate::checklist::entry(&line)
                    .unwrap_or_else(|| panic!("{named} writes a stage line: {line}"));

                assert!(
                    crate::declarations::read(entry.after).stands_on.is_some(),
                    "{named}'s example declares what its stage stands on: {line}"
                );
            }
        }
    }

    /// A platform is written only where the work can be verified nowhere else
    /// (ADR-0029, *Declaring what the work wants*), and both planning skills
    /// say so beside the `on <os>` they describe: a line that declared a
    /// platform for every mention of one would pull work onto a device it does
    /// not need.
    #[test]
    fn both_planning_skills_say_when_a_line_declares_a_platform() {
        for named in [STAGING, BREAKING_DOWN] {
            let text = flowed(named);

            for wording in [
                "can be verified nowhere else",
                "a platform `cfg`",
                "a platform's own component",
                "a suite that only runs on that operating system",
                "Naming a platform in prose declares nothing",
                "shared code with a cross-platform suite declares nothing",
            ] {
                assert!(
                    text.contains(wording),
                    "{named} says when a line declares a platform, `{wording}` among it: \
                     {text}"
                );
            }
        }
    }

    /// And each template shows a declared line, an example being what an agent
    /// copies: the roadmap's among its stage lines, the backlog's among its
    /// task lines — the same tail, read by the same reading.
    #[test]
    fn both_planning_templates_show_a_declared_platform() {
        let staging = skill(STAGING);
        let breaking_down = skill(BREAKING_DOWN);

        let declared = |lines: Vec<String>| {
            lines.iter().any(|line| {
                crate::checklist::entry(line)
                    .is_some_and(|entry| crate::declarations::read(entry.after).platform.is_some())
            })
        };

        assert!(
            declared(stage_lines(&staging)),
            "the roadmap template shows a stage line wanting a platform: {staging}"
        );

        let task_lines = breaking_down
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("- [") && line.contains("[details]("))
            .map(|line| line.replace("] NN:", "] 07:"))
            .collect();

        assert!(
            declared(task_lines),
            "the task-list template shows a task line wanting a platform: {breaking_down}"
        );
    }

    /// A task is placed by its platform before its session starts, and the
    /// skill says so — and that the move is Verkstead's rather than a session's.
    #[test]
    fn the_breakdown_skill_says_a_task_platform_moves_the_work() {
        let breaking_down = flowed(BREAKING_DOWN);

        assert!(
            breaking_down.contains("before that task's session starts, it moves the work"),
            "Verkstead moves a declared task before it starts: {breaking_down}"
        );
        assert!(
            breaking_down.contains("No session moves itself for a declared task."),
            "and the session working it does not: {breaking_down}"
        );
    }

    /// The fork drops what a workstation-driven flow assumes and Verkstead
    /// supplies instead, and gains what only Verkstead's shape needs: the branch
    /// is already made, nobody approves the commit, and the stages are
    /// Conversations of their own rather than work to start here.
    #[test]
    fn the_staging_skill_drops_what_verkstead_already_supplies() {
        let staging = skill("verkstead/staging/SKILL.md");

        assert!(
            staging.contains("The branch is\nalready made"),
            "a session that made its own branch would leave the work off the \
             Conversation's: {staging}"
        );
        assert!(
            staging.contains("Nothing waits on approval"),
            "and the roadmap commit has no gate in front of it, as no commit here does"
        );
        assert!(
            staging.contains("Do not start stage 01"),
            "each stage is a Conversation of its own, on a branch of its own: {staging}"
        );
        assert!(
            !staging.contains("/next-stage") && !staging.contains("/to-tasks"),
            "nobody is at a terminal to run a slash command: {staging}"
        );
    }

    /// And it carries the branch the rest of the way, exactly as the next-task
    /// fork's finish does: a roadmap is work like any other work, so it goes for
    /// review like any other work. How is the target repository's own business.
    #[test]
    fn the_staging_skill_opens_the_pull_request_the_repositorys_own_way() {
        let staging = skill("verkstead/staging/SKILL.md");

        assert!(
            staging.contains("docs/agents/git-workflow.md") && staging.contains("Finish sequence"),
            "the process is the repository's, read out of the file that records it: {staging}"
        );
        assert!(
            staging.contains("gh stack submit --auto"),
            "a stacked branch is submitted as a stack: {staging}"
        );
        assert!(
            staging.contains("gh pr create --draft"),
            "and an unstacked one opens a draft PR of its own: {staging}"
        );
    }

    /// Two sessions can be reading this one too: the grilling session carrying on
    /// from the pick, and a fresh one launched because that tail was retried.
    /// They differ in what the reader has to ground itself in, so the skill has
    /// to say both.
    #[test]
    fn the_staging_skill_works_from_both_ways_in() {
        let staging = skill("verkstead/staging/SKILL.md");

        assert!(
            staging.contains("the grilling session, reading on"),
            "the ordinary way in is the session that settled the work carrying on: \
             {staging}"
        );
        assert!(
            staging.contains("a fresh session"),
            "and the other is the one Resume launches: {staging}"
        );
        assert!(
            staging.contains("no handoff document"),
            "which is grounded in the Brief and the repository — a roadmap writes \
             no handoff for it to have been handed: {staging}"
        );
    }

    /// The stage list is the human's decision to make, and it reaches them the
    /// only way anything does.
    #[test]
    fn the_staging_skill_puts_its_stage_list_through_the_cli() {
        let staging = skill("verkstead/staging/SKILL.md");

        assert!(
            staging.contains("verkstead guide") && staging.contains("verkstead ask"),
            "the stage list is an ordinary Set, asked the way every Set is: {staging}"
        );
        assert!(
            !staging.contains("proposal:"),
            "and an ordinary one: the `proposal` block is the grilling's closing move, \
             and this runs after one was accepted"
        );
    }

    /// The Brief, into the third skill. What differs is the line above it, which
    /// is the whole of what sends a session one way or another.
    #[test]
    fn a_roadmap_session_is_started_on_the_brief_inside_the_fork() {
        let prompt = staging(&mounted(), "# Rate limiting\n\nThe API has none.\n");

        assert!(
            prompt.contains(&at(STAGING)),
            "the fork is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(IMPLEMENTING)) && !prompt.contains(&at(BREAKING_DOWN)),
            "and nothing sends this session to build or slice the work instead: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none."),
            "the Brief goes in whole: {prompt:?}"
        );
        assert!(
            !prompt.contains("What the grilling settled"),
            "and nothing is said about a document a roadmap never has: {prompt:?}"
        );
    }

    /// Why a stage is planned in a session of its own rather than when the
    /// roadmap was written: the brief's chunking is provisional, and the code has
    /// moved under it since. Re-grounding it is the whole of what this fork adds.
    #[test]
    fn the_next_stage_fork_re_grounds_the_brief_against_the_code() {
        let next_stage = skill("verkstead/next-stage/SKILL.md");

        assert!(
            next_stage.contains("Re-verify at start")
                && next_stage.contains("Proposed tasks (provisional)"),
            "the two sections of a brief that say what to check and what to correct: \
             {next_stage}"
        );
        assert!(
            next_stage.contains("sequential"),
            "and what comes out is a backlog, whose order is its dependency: {next_stage}"
        );
    }

    /// The breakdown quiz, which is the one thing in a whole roadmap's run that
    /// stops it — and stops it naturally, being an ask somebody is idling on.
    #[test]
    fn the_next_stage_fork_puts_its_breakdown_to_the_human() {
        let next_stage = skill("verkstead/next-stage/SKILL.md");

        assert!(
            next_stage.contains("verkstead guide") && next_stage.contains("verkstead ask"),
            "the quiz is an ordinary Set, asked the way every Set is: {next_stage}"
        );
        assert!(
            !next_stage.contains("proposal:"),
            "and an ordinary one: the `proposal` block is the grilling's closing move, \
             and a stage has no grilling of its own"
        );
    }

    /// What it produces is a `.tasks/` backlog the runner then works, so it has
    /// to write the same files the fork of next-task reads — and the line that
    /// says this backlog is a stage's.
    #[test]
    fn the_next_stage_fork_writes_the_backlog_the_runner_works() {
        let next_stage = skill("verkstead/next-stage/SKILL.md");

        for named in [".tasks/", "TODO.md", "NN-<slug>.md", "Roadmap stage:"] {
            assert!(
                next_stage.contains(named),
                "the backlog is files in the repository, and {named} is one of them"
            );
        }

        assert!(
            next_stage.contains("Nothing waits on approval"),
            "and the plan commit has no gate in front of it, as no commit here does"
        );
        assert!(
            !next_stage.contains("Do not start on task 01\n"),
            "the task after the plan is Verkstead's to launch a session for"
        );
    }

    /// The roadmap keeps its own score, and the plan commit moves one line of
    /// it: this stage's, annotated with the branch it is being worked on — which
    /// is also what stops Verkstead starting this stage twice.
    ///
    /// **And no other line**, box included. Every stage ticks its own box in its
    /// own finish commit, and with stages worked side by side a stage annotated
    /// in progress beside this one may be a sibling still going; what says a
    /// stage is done here is [`crate::stages::done`], which reads the record
    /// first and the boxes behind it.
    #[test]
    fn the_next_stage_fork_annotates_its_own_line_and_no_other() {
        let next_stage = skill("verkstead/next-stage/SKILL.md");

        assert!(
            next_stage.contains("ROADMAP.md"),
            "the score is kept in the roadmap's index: {next_stage}"
        );
        assert!(
            next_stage.contains("*(in progress: `<branch>`)*"),
            "and the stage in flight is annotated with the branch, which is the fact \
             rather than the prose: {next_stage}"
        );
        assert!(
            !next_stage.contains("[x]"),
            "and nothing here ticks a box, this stage's or a stage above it: \
             {next_stage}"
        );

        let said = flowed(NEXT_STAGE);

        assert!(
            said.contains("Leave the line's declaration where it is"),
            "what the line already declared shares that tail, and the annotation goes \
             beside it rather than over it: {said}"
        );
        assert!(
            said.contains("leave every other stage's line alone"),
            "the stage before this one is not this session's to tick off: {said}"
        );

        let lines = stage_lines(&next_stage);
        let [annotated] = lines.as_slice() else {
            panic!("the step shows the one line it writes: {lines:?}")
        };
        let annotated = crate::checklist::entry(annotated).expect("the example is a stage line");

        assert!(
            !annotated.checked,
            "the one line it writes is this stage's, under way rather than done: {}",
            annotated.after
        );
        assert!(
            annotated.after.contains("in progress:")
                && crate::declarations::read(annotated.after)
                    .stands_on
                    .is_some(),
            "and the example carries both, a declaration written away here being the \
             mixed roadmap `verkstead done` refuses: {}",
            annotated.after
        );
    }

    /// *No other plan in flight to check for* has to stay true now that a
    /// roadmap starts every stage whose dependencies have settled: a sibling of
    /// this roadmap may well be being planned beside this session, and the
    /// sentence is true for a reason it did not have before — the sibling is in
    /// a worktree of its own and none of it is this session's to wait on.
    #[test]
    fn the_next_stage_fork_says_a_sibling_stage_is_not_its_to_wait_on() {
        let said = flowed(NEXT_STAGE);

        assert!(
            said.contains("no other plan in flight to check for"),
            "there is still nothing here to go looking for: {said}"
        );
        assert!(
            said.contains(
                "Sibling stages of this roadmap may well be being planned or built \
                 beside you"
            ),
            "and what makes that true is said, rather than left to a reader who \
             knows a roadmap now runs its stages side by side: {said}"
        );
        assert!(
            said.contains("yours to wait for"),
            "a session that waited on a sibling would idle until somebody noticed: \
             {said}"
        );
    }

    /// A stage joins its roadmap's chain at its **finish**, so the planning
    /// session registers no stack: the branch it would name is one the join is
    /// about to move this branch off.
    #[test]
    fn the_next_stage_fork_leaves_the_stack_to_the_finish() {
        let next_stage = skill("verkstead/next-stage/SKILL.md");

        assert!(
            next_stage.contains("cut from") && next_stage.contains("not registered now"),
            "the branch has a base rather than a place in the chain: {next_stage}"
        );
        assert!(
            next_stage.contains("docs/agents/git-workflow.md"),
            "and where the join is done by is the repository's own file: {next_stage}"
        );
        assert!(
            next_stage.contains("Do not rebase anything"),
            "nothing here moves a branch, the join being the one rebase a stage \
             gets: {next_stage}"
        );
        assert!(
            !next_stage.contains("/next-stage") && !next_stage.contains("/to-tasks"),
            "nobody is at a terminal to run a slash command: {next_stage}"
        );
    }

    /// A stage session is put inside the fork the same way every other session
    /// is — and primed with one document rather than two, there being no
    /// grilling of its own to have written a handoff.
    #[test]
    fn a_stage_session_is_started_on_its_brief_inside_the_fork() {
        let prompt = next_stage(
            &mounted(),
            "# 05. Roadmap direction\n\nThe third Direction.\n",
            None,
        );

        assert!(
            prompt.contains(&at(NEXT_STAGE)),
            "the fork is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The third Direction."),
            "and the stage brief is what it is primed with: {prompt:?}"
        );
        assert!(
            !prompt.contains("What the grilling settled"),
            "nothing is said about a document a stage never had: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(BREAKING_DOWN)) && !prompt.contains(&at(NEXT_TASK)),
            "and nothing sends this session to break down a feature or work a task: \
             {prompt:?}"
        );
    }

    /// Where the branch came from is the one thing about a stage the session
    /// cannot read out of the repository, so it is the one thing it is told.
    ///
    /// The **base** rather than what the stage will be stacked on: the join is
    /// at the finish, so a planning session promised a place in the chain would
    /// be promised something its own finish decides.
    #[test]
    fn a_stage_session_is_told_what_its_branch_was_cut_from() {
        let cut = next_stage(&mounted(), "# 05. Roadmap direction\n", Some("wrap-up"));

        assert!(
            cut.contains("cut from `wrap-up`"),
            "the branch it came off is named: {cut:?}"
        );
        assert!(
            !cut.contains("stacks on"),
            "and not as a place in the chain, which the finish settles: {cut:?}"
        );

        let alone = next_stage(&mounted(), "# 05. Roadmap direction\n", None);

        assert!(
            alone.contains("default branch") && !alone.contains("stacks on"),
            "and a stage off the default branch is told that plainly: {alone:?}"
        );
    }

    /// One task per session is the whole reason there is a session per task, and
    /// the fork has to say so: nothing else will. The done-signal the runner
    /// watches is the entry ticked and committed, so the box and the commit are
    /// the two things it cannot leave out.
    #[test]
    fn the_next_task_fork_works_one_task_and_commits_it() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        for named in [".tasks/", "TODO.md", "NN-<slug>.md"] {
            assert!(
                next_task.contains(named),
                "the backlog is files in the repository, and {named} is one of them"
            );
        }

        assert!(
            next_task.contains("lowest-numbered"),
            "which task is decided by the same rule the runner decides it by: {next_task}"
        );
        assert!(
            next_task.contains(r#""- [ ] NN: ..." becomes "- [x] NN: ...""#)
                && next_task.contains("git commit"),
            "the box ticked and committed is what says the task is done: {next_task}"
        );
        assert!(
            !next_task.contains("rm .tasks/NN-<slug>.md"),
            "and the task file stays where it is, going with the rest of the backlog at the \
             finish rather than one at a time: {next_task}"
        );
        assert!(
            next_task.contains("Nothing waits on approval"),
            "and there is no gate in front of that commit, as there is in front of none: \
             {next_task}"
        );
    }

    /// The finish step is the other half of what the fork decides, and the
    /// runner watches it the same way: `TODO.md` gone and committed. The whole
    /// of `.tasks/` goes with it — the task files are kept as they are worked,
    /// so the finish is the one place any of them is taken away.
    #[test]
    fn the_next_task_fork_finishes_the_feature_by_taking_the_backlog_away() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        assert!(
            next_task.contains("git rm -r .tasks/"),
            "taking the backlog away, list and task files together, is what says the feature \
             is finished: {next_task}"
        );
    }

    /// And where the backlog was a stage's, the finish is what ticks the stage
    /// off. The roadmap keeps the score of the whole effort and this is the
    /// moment the stage finished, so the box moves here rather than a step
    /// later — the box is what says a stage is done wherever Verkstead's own
    /// record says nothing about it, which is every stage worked by hand or by the
    /// old tools; see [`crate::stages::done`], which is that rule, and
    /// [`crate::continuing`], which has to tell a finished stage from one in
    /// flight.
    #[test]
    fn the_next_task_fork_ticks_the_roadmap_stage_it_finished() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        assert!(
            next_task.contains("Roadmap stage:"),
            "the line in TODO.md is what says the backlog was a stage's, and it is what the \
             fork is told to read: {next_task}"
        );
        assert!(
            next_task.contains("ROADMAP.md"),
            "and the roadmap beside the brief is where the score is kept: {next_task}"
        );
        assert!(
            next_task.contains("`- [ ]` to `- [x]`"),
            "the box is what says a stage is done, the same mark a task's box takes: \
             {next_task}"
        );
        assert!(
            next_task.contains("in progress:"),
            "and the annotation goes with it — the stage is done rather than in flight: \
             {next_task}"
        );
    }

    /// And the tick takes the annotation and nothing else. What the stage stands
    /// on is declared after that same link, so the fork's before-and-after pair
    /// is what says a declaration survives being ticked off: a roadmap that has
    /// lost one line's is refused for declaring on some lines and not others.
    #[test]
    fn the_next_task_forks_tick_leaves_the_lines_declaration_alone() {
        let next_task = skill(NEXT_TASK);
        let said = flowed(NEXT_TASK);

        assert!(
            said.contains("The annotation is all that goes"),
            "the declaration after the link is not the annotation's to take with it: \
             {said}"
        );

        let lines = stage_lines(&next_task);
        let [in_flight, ticked] = lines.as_slice() else {
            panic!("the step shows the line before the tick and after it: {lines:?}")
        };

        let in_flight = crate::checklist::entry(in_flight).expect("the example is a stage line");
        let ticked = crate::checklist::entry(ticked).expect("and so is what it becomes");

        assert!(
            !in_flight.checked && ticked.checked,
            "the box is what the tick moves: {in_flight:?} then {ticked:?}"
        );
        assert!(
            in_flight.after.contains("in progress:") && !ticked.after.contains("in progress:"),
            "and the annotation is what it takes off: {} then {}",
            in_flight.after,
            ticked.after
        );

        let declared = crate::declarations::read(in_flight.after);

        assert!(
            declared.stands_on.is_some(),
            "the line it starts from declares, or the pair says nothing about a \
             declaration: {}",
            in_flight.after
        );
        assert_eq!(
            declared,
            crate::declarations::read(ticked.after),
            "and it declares the same thing after the tick as before it"
        );
    }

    /// And it carries the branch the rest of the way: pushed, and opened as a
    /// draft pull request. How is the target repository's own business, so what
    /// the fork carries is the instruction to read and follow its process —
    /// naming both shapes, because which one applies is a fact about the branch.
    #[test]
    fn the_next_task_fork_opens_the_pull_request_the_repositorys_own_way() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        assert!(
            next_task.contains("docs/agents/git-workflow.md")
                && next_task.contains("Finish sequence"),
            "the process is the repository's, read out of the file that records it: {next_task}"
        );
        assert!(
            next_task.contains("gh stack submit --auto"),
            "a stacked branch is submitted as a stack: {next_task}"
        );
        assert!(
            next_task.contains("gh pr create --draft"),
            "and an unstacked one opens a draft PR of its own: {next_task}"
        );
        assert!(
            !next_task.contains("Do not push"),
            "nothing holds the branch back any more — the finish carries it to a PR: \
             {next_task}"
        );
        assert!(
            next_task.contains("Nothing waits on approval here either"),
            "and there is no gate in front of that either, as there is in front of none: \
             {next_task}"
        );
    }

    /// And which of the two shapes a stage is, is settled by the chain it was
    /// handed rather than by what `gh stack view` says in this worktree.
    ///
    /// `gh stack` keeps its registry per worktree and every stage is worked in a
    /// worktree of its own, so `view` errors there whatever GitHub holds — a
    /// skill that read the error as proof would send every stage there has ever
    /// been down the unstacked sequence, and the join would never happen. The
    /// repository's own block says the same thing, and this is the sentence that
    /// decides which sequence runs.
    #[test]
    fn a_stage_handed_a_chain_is_a_stacked_branch_whatever_this_worktree_says() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        assert!(
            next_task.contains(
                "**A prompt carrying a *The chain this stage joins* section is what settles it**"
            ),
            "the chain in the prompt is what says the branch is stacked: {next_task}"
        );
        assert!(
            next_task.contains("erroring here is an empty registry rather than proof of anything"),
            "and an empty registry is not an unstacked branch: {next_task}"
        );
        assert!(
            next_task.contains("Where no chain was carried, `gh stack view` naming this branch"),
            "the old reading still answering for everything that joins nothing: {next_task}"
        );
    }

    /// And what it does when the rebase that carries a stage into its roadmap's
    /// chain stops in a conflict: it resolves it. A conflict at the join is the
    /// joining session's rather than something to stop on — always stopping to
    /// ask was weighed and turned down (ADR-0021, *The chain*) — so the skill has
    /// to say that resolving is the job, and say it in the words a session sent
    /// at a stack is already told it in.
    ///
    /// The failure mode is the one nothing downstream would catch: a conflict
    /// "resolved" by taking one side wholesale rebases cleanly, passes the
    /// checks, and has thrown away work somebody did without saying so.
    #[test]
    fn a_conflict_on_the_way_into_the_chain_is_the_joining_sessions_to_resolve() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        let said = "**A conflict is two changes to reconcile**, and resolving it means keeping \
                    both. Taking one side's hunk wholesale — `--ours`, `--theirs`, or the same \
                    thing done by hand — is not a resolution: it throws away work somebody did";

        assert!(
            next_task.contains(said),
            "resolving is the job, in the words the resolution skill says it in: {next_task}"
        );
        assert!(
            flowed("verkstead/addressing/SKILL.md").contains(said),
            "which is the sentence a session sent at a stack is already told, word for word",
        );
        assert!(
            next_task.contains("an aborted rebase leaves this branch exactly as unjoined as it"),
            "and undoing it to escape it leaves the join still to do: {next_task}"
        );
    }

    /// The tree a conflicted rebase produced is one neither branch ever had, so
    /// the work is not built until the repository's own checks have been over it
    /// — and only then is anything pushed.
    #[test]
    fn a_resolved_join_runs_the_checks_again_before_anything_is_pushed() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        let again = "**Then run the repository's checks again, before anything is pushed.**";
        let built = "a rebase that compiles is not a rebase that reconciled anything";

        assert!(
            next_task.contains(again),
            "the checks run over the result, and in front of the push: {next_task}"
        );
        assert!(
            next_task.contains(built),
            "and a tree that builds is not a tree anybody reconciled: {next_task}"
        );
    }

    /// And the one thing a joining session must not do that a session sent at a
    /// stack is asked for: move a branch below this one.
    ///
    /// A stage is rebased once, before it has a pull request anybody is reading,
    /// and that promise is about the branches *under* it as much as about this
    /// one — so a session resolving a conflict on the way in touches this branch
    /// and nothing else. The sync that moves a whole stack is the other skill's,
    /// and it runs after the pull requests are open rather than before this one
    /// is.
    #[test]
    fn nothing_below_a_joining_branch_is_touched_while_its_conflict_is_resolved() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        let neither = "no branch below it is rebased, none of them is pushed, and no pull \
                       request of one changes base";

        assert!(
            next_task.contains("**Nothing below this branch is touched.**"),
            "the chain below is left where it stands: {next_task}"
        );
        assert!(
            next_task.contains(neither),
            "in all three of the ways a branch below could be moved: {next_task}"
        );
    }

    /// Where the two changes are two intentions, that is a decision rather than
    /// a reconciliation: one Question Set through the ordinary ask, rather than a
    /// guess committed on the human's behalf or a session that stopped with
    /// nothing said.
    #[test]
    fn a_conflict_it_cannot_judge_goes_to_the_human_as_one_set() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        let one_set = "one Question Set through the ordinary ask — see *When you need the human* \
                       below — saying what conflicted, what each side was doing, and the options \
                       you can see";

        assert!(
            next_task.contains("**Ask only where you cannot tell which side is meant.**"),
            "the ask is for the conflict it cannot judge and no other: {next_task}"
        );
        assert!(
            next_task.contains(one_set),
            "one Set, saying what conflicted and what each side was doing: {next_task}"
        );
        assert!(
            next_task
                .contains("rather than a guess committed and rather than a session that stopped"),
            "and neither of the two things it is instead of: {next_task}"
        );
    }

    /// And the Timeline says the join met a conflict whichever of the two
    /// happened, because a join that took a session an hour and a rebase that
    /// moved nothing should not read alike.
    ///
    /// Said by the session on its way out rather than by Verkstead: a Notice is
    /// the server's own account of a decision it took, and whether a rebase had
    /// two changes to reconcile is a fact only the session that ran it holds. So
    /// the last thing it prints is where it goes, which is what the skills that
    /// end with nothing to commit already do with the one line they owe.
    #[test]
    fn the_join_says_it_met_a_conflict_whichever_way_it_went() {
        let next_task = flowed("verkstead/next-task/SKILL.md");

        let either = "**And say the join met a conflict, whichever way it went.** As the last \
                      thing you print";

        assert!(
            next_task.contains(either),
            "said either way, and where the human reads what a session said: {next_task}"
        );
        assert!(
            next_task.contains("what conflicted, and whether you reconciled it or asked"),
            "with which of the two happened in it: {next_task}"
        );
        assert!(
            next_task.contains("what the human reads on the Timeline"),
            "which is what the Timeline carries of this session: {next_task}"
        );
    }

    /// And the finish extends to the companions. A Conversation working alongside
    /// read-write repositories ends on one pull request per repository it
    /// committed in, opened the way *that* repository says — and the three skills
    /// that end a piece of work are the only place a session is told so.
    ///
    /// Word for word across the three, the way the commit-summary block is: what a
    /// finish does about a companion is one instruction, and three wordings of it
    /// would be three things to keep true.
    #[test]
    fn the_finish_skills_carry_every_companion_they_committed_in_to_its_own_pull_request() {
        let block = companion_block("verkstead/next-task/SKILL.md");

        for named in [
            "verkstead/implementing/SKILL.md",
            "verkstead/staging/SKILL.md",
        ] {
            assert_eq!(
                companion_block(named),
                block,
                "{named} should say what a finish does about a companion in the same \
             words the others do",
            );
        }

        assert!(
            block.contains("docs/agents/git-workflow.md"),
            "the process followed is the companion's own, read out of its own file: \
         {block}"
        );
        assert!(
            block.contains("worktree"),
            "and it is followed in that companion's checkout rather than this one: \
         {block}"
        );
        assert!(
            block.contains("Only the ones holding commits"),
            "a companion nobody committed in is nothing to carry anywhere: {block}"
        );
        assert!(
            block.contains("refuses the signal"),
            "and one committed in and left without a pull request is a refusal the \
         session is still there to put right, rather than something wrap-up carries \
         on past: {block}"
        );
    }

    /// And where the finish stopped between its commit and its pull request, the
    /// session sent after it is sent for the pull request and nothing else: the
    /// work is built and committed, so a skill that read as *build the feature*
    /// would put a second run on a branch the human is about to read as finished.
    #[test]
    fn the_submitting_skill_says_the_work_is_already_built() {
        let submitting = skill("verkstead/submitting/SKILL.md");

        assert!(
            submitting.contains("already built and committed"),
            "what is missing is the pull request rather than the work: {submitting}"
        );
        assert!(
            submitting.contains("Do not start anything else"),
            "so there is nothing else for this session to pick up: {submitting}"
        );
        assert!(
            !submitting.contains("lowest-numbered"),
            "and no backlog left to work through: {submitting}"
        );
        assert!(
            submitting.contains("verkstead guide") && submitting.contains("verkstead ask"),
            "the one way to the human, for what the branch cannot settle: {submitting}"
        );
    }

    /// And it opens the pull request the same way the finish step would have —
    /// the repository's own process, both shapes named, no gate in front of it.
    /// One wording across the three, because the branch does not care which
    /// session got there.
    #[test]
    fn the_submitting_skill_opens_the_pull_request_the_repositorys_own_way() {
        let submitting = skill("verkstead/submitting/SKILL.md");

        assert!(
            submitting.contains("docs/agents/git-workflow.md")
                && submitting.contains("Finish sequence"),
            "the process is the repository's, read out of the file that records it: \
             {submitting}"
        );
        assert!(
            submitting.contains("gh stack submit --auto"),
            "a stacked branch is submitted as a stack: {submitting}"
        );
        assert!(
            submitting.contains("gh pr create --draft"),
            "and an unstacked one opens a draft PR of its own: {submitting}"
        );
        assert!(
            submitting.contains("Nothing waits on approval"),
            "and there is no gate in front of it, as there is in front of none: {submitting}"
        );
    }

    /// The session is put inside the skill the same way every other one is, and
    /// primed with the same two documents: the pull request is titled and
    /// described for work whose point is written in them rather than in the diff.
    #[test]
    fn a_submitting_session_is_started_on_the_documents_inside_the_skill() {
        let prompt = submitting(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# Handoff\n\nA fixed window.\n"),
            None,
        );

        assert!(
            prompt.contains(&at(SUBMITTING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("A fixed window."),
            "and both documents are what it is primed with: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(NEXT_TASK)) && !prompt.contains(&at(IMPLEMENTING)),
            "and nothing sends this session to work a task or build the feature again: \
             {prompt:?}"
        );
        assert!(
            !prompt.contains("open it against"),
            "and a branch cut for a run has its base in its own history, so nothing overrules \
             the repository's rule about one: {prompt:?}"
        );
    }

    /// A **Review** taken up over a bare branch says which branch to open the
    /// pull request against, because the skill's own fallback would open against
    /// the repository's default branch and the base here is the one the human
    /// picked on the panel.
    #[test]
    fn a_submitting_session_over_a_taken_up_branch_is_told_which_base_to_open_against() {
        let prompt = submitting(
            &mounted(),
            "# Rate limiting\n\nWrap the limiter branch up.\n",
            None,
            Some("release/2.1"),
        );

        assert!(
            prompt.contains("# The branch to open it against"),
            "the base is a heading of its own, under the documents: {prompt:?}"
        );
        assert!(
            prompt.contains("`release/2.1`") && prompt.contains("--base release/2.1"),
            "named, and named in the flag that opens it there: {prompt:?}"
        );
        assert!(
            prompt.contains("Not the repository's default branch"),
            "and said against the thing it would otherwise fall to: {prompt:?}"
        );
    }

    /// The fork drops what a workstation-driven flow assumes and Verkstead
    /// supplies instead: nobody is at a terminal to approve a commit, to clear a
    /// context, or to be asked whether to land the feature.
    #[test]
    fn the_next_task_fork_drops_the_gates_verkstead_supplies() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        assert!(
            !next_task.contains("/clear") && !next_task.contains("/next-task"),
            "nobody is at a terminal to clear a context or run a slash command: {next_task}"
        );
        assert!(
            !next_task.contains("OK to proceed") && !next_task.contains("Clear the context"),
            "and none of the three gates the workstation flow stops at: {next_task}"
        );
        assert!(
            next_task.contains("verkstead guide") && next_task.contains("verkstead ask"),
            "the one way to the human, for what the task file cannot settle: {next_task}"
        );
    }

    /// One skill for five callers is the whole reason it is one skill, so it
    /// has to name all five: a failed check, a review finding, a comment on the
    /// pull request, a conflict with its base and a stack that will not sync
    /// are one job, and five skills saying it would be five things to keep
    /// true.
    #[test]
    fn the_addressing_skill_is_written_for_all_five_kinds_of_feedback() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        for named in [
            "check that failed",
            "finding from the review",
            "comment",
            "merge conflict",
            "stack that will not sync",
        ] {
            assert!(
                addressing.contains(named),
                "the skill should say it serves a {named}: {addressing}"
            );
        }
    }

    /// And the one thing the fifth kind needs said that the other four say the
    /// opposite of: a stack session works every branch of the chain and its
    /// sync force-pushes each of them.
    ///
    /// The skill tells a session to touch no branch beyond the one it was sent
    /// to and never to force-push one it merged into, and both of those are
    /// true of the other four and false of this one. A skill that left them
    /// standing unqualified would be one arguing with the feedback Verkstead
    /// sends at a stack — and the way that argument ends is a session that runs
    /// `gh stack sync` and then tries to undo what it did.
    #[test]
    fn the_addressing_skill_says_a_stack_is_every_branch_of_it() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("gh stack sync"),
            "the verb that syncs a stack is named: {addressing}"
        );
        assert!(
            addressing.contains("a stack's feedback sent you to all of them"),
            "and the one branch it was sent to is every branch of the stack: \
             {addressing}"
        );
        assert!(
            addressing.contains("force-pushing branches you did not start on is what was"),
            "and the force-push the sync makes is what was asked for rather than \
             the thing never to do: {addressing}"
        );
    }

    /// What a resolution session must not do, and it is the one failure mode
    /// nothing downstream would catch: a conflict "resolved" by taking one side
    /// wholesale merges cleanly, passes the checks, and has thrown away work
    /// somebody did without saying so.
    ///
    /// And what its commit does not owe: the merge is the base branch arriving
    /// rather than anything the session set out to build, so it is bookkeeping,
    /// and a summary written for it would be a summary of somebody else's diff.
    #[test]
    fn the_addressing_skill_says_a_conflict_is_two_changes_to_reconcile() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("two changes to reconcile"),
            "neither side is the one to keep: {addressing}"
        );
        assert!(
            addressing.contains("--ours") && addressing.contains("--theirs"),
            "and the shortcuts that throw one of them away are named: {addressing}"
        );
        assert!(
            addressing.contains("commit that resolves a conflict is bookkeeping"),
            "and its commit is bookkeeping rather than a summary to fight over: \
             {addressing}"
        );
    }

    /// And what says which of the two acts on the branch a resolution session is
    /// making: the feedback, because the human has a setting for it — merge,
    /// which is pushed and never force-pushed, or rebase, which cannot be pushed
    /// any other way than with a lease.
    ///
    /// The skill has to name both and hand the choice back to the feedback. One
    /// that said *merge* outright would be a skill arguing with a Repo configured
    /// for a rebase, and a session that split the difference would either fail to
    /// push or rewrite a branch nobody asked it to.
    #[test]
    fn the_addressing_skill_leaves_merge_or_rebase_to_the_feedback() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("The feedback\n  names which of the two"),
            "which act on the branch this is, is the feedback's to say: {addressing}"
        );
        assert!(
            addressing.contains("never force-push"),
            "a merge is pushed as it stands, nothing stacked on the branch \
             breaking: {addressing}"
        );
        assert!(
            addressing.contains("--force-with-lease"),
            "and a rebase is force-pushed with a lease, having rewritten the \
             branch: {addressing}"
        );
    }

    /// What a fix session has to leave behind, and the one way it differs from
    /// every other session here: the branch is already on a pull request, so a
    /// fix that stays local is one nothing re-runs and nobody sees.
    #[test]
    fn the_addressing_skill_says_to_commit_and_push_without_asking() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("git commit") && addressing.contains("git push"),
            "the commit is the fix and the push is what puts it on the pull request: \
             {addressing}"
        );
        assert!(
            addressing.contains("Nothing waits on approval"),
            "and there is no gate in front of either, as there is in front of none: {addressing}"
        );
        assert!(
            !addressing.contains("gh pr create"),
            "the pull request already exists, and a second one would be a fix nobody \
             asked for: {addressing}"
        );
        assert!(
            addressing.contains("verkstead guide") && addressing.contains("verkstead ask"),
            "the one way to the human, for feedback the codebase cannot settle: {addressing}"
        );
    }

    /// A fix session may be sent at a pull request that is not the one in the
    /// worktree it starts in, so the skill has to say where to work.
    ///
    /// A Conversation ends on a pull request per repository it committed in, and
    /// every one of them is watched. Both `git` and `gh` read their repository
    /// from wherever they are run, so a session sent at a companion's pull
    /// request and left where it landed would ask the wrong repository how its
    /// checks were getting on — and *do not touch any other branch* would forbid
    /// exactly the branch it was sent to.
    #[test]
    fn the_addressing_skill_sends_the_session_to_the_worktree_the_feedback_names() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("worktree the feedback named")
                || addressing.contains("worktree to work in"),
            "the feedback names where to work, and the skill says to go there: \
             {addressing}"
        );
        assert!(
            addressing.contains("cd"),
            "which is a directory to change into before anything else: {addressing}"
        );
        assert!(
            addressing.contains("do not touch any branch")
                && addressing.contains("beyond the one you were sent to"),
            "and what it must leave alone is every branch but that one, rather than \
             every branch but the one it started on: {addressing}"
        );
    }

    /// The scope is the feedback and nothing beside it, which is what makes a
    /// fix reviewable against the thing that was asked for.
    #[test]
    fn the_addressing_skill_keeps_the_fix_to_the_feedback() {
        let addressing = skill("verkstead/addressing/SKILL.md");

        assert!(
            addressing.contains("Keep to the feedback"),
            "anything else it notices is somebody else's piece of feedback: {addressing}"
        );
        assert!(
            addressing.contains("Fix the cause"),
            "and the cause rather than the symptom: {addressing}"
        );
    }

    /// CI confirms; it does not discover (ADR-0029, *What the skills say*). The
    /// three skills that build say a platform's build, suite or check is run on
    /// that platform — moving where the prompt permits it, a call for one not
    /// permitted being the ask, CI alone only where there is no device of it to
    /// ask for — and
    /// point at the prompt's section and the Guide's rather than restating
    /// them. None of them takes the platform from a job's name.
    #[test]
    fn the_building_skills_say_ci_confirms_and_does_not_discover() {
        for named in [IMPLEMENTING, NEXT_TASK, ADDRESSING] {
            let text = flowed(named);

            for wording in [
                "CI confirms; it does not discover",
                "`verkstead transfer`",
                "calling for one not permitted yet asks the human for it",
                "*The devices of this cluster*",
                "*Moving the work to another device*",
                "is a name, not a declaration, and no device follows from it",
                "Only where there is no device of that operating system to ask for",
            ] {
                assert!(
                    text.contains(wording),
                    "{named} says CI confirms and does not discover, `{wording}` among it: \
                     {text}"
                );
            }
        }
    }

    /// And the addressing skill's failed check is run where its job ran, the
    /// move named before anything is fixed rather than the log read and a guess
    /// pushed.
    #[test]
    fn the_addressing_skill_reproduces_a_failed_check_where_it_ran() {
        let addressing = flowed(ADDRESSING);

        let failed = addressing
            .find("**A failed check**")
            .expect("the addressing skill has a failed-check step");
        let fixed = addressing
            .find("## 2. Fix the cause")
            .expect("the addressing skill has a fix step");
        let step = &addressing[failed..fixed];

        assert!(
            step.contains("**on the operating system the job ran on**"),
            "the failed check is run where its job ran: {step}"
        );
        assert!(
            step.contains("move there before fixing anything"),
            "and the move is named before the fix: {step}"
        );
        assert!(
            step.contains("a fix written from the log alone is a guess"),
            "never from the log alone: {step}"
        );
    }

    /// A fix session is put inside the skill the same way every other is, and
    /// primed with the documents *and* the feedback — which is the one thing
    /// only this kind of session is told.
    #[test]
    fn a_fix_session_is_started_on_the_documents_with_the_feedback_last() {
        let prompt = addressing(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            "The Rust check is failing.",
        );

        assert!(
            prompt.contains(&at(ADDRESSING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole: {prompt:?}"
        );
        assert!(
            prompt.find("In-process counter.") < prompt.find("The Rust check is failing."),
            "and the feedback comes last: it is the newest thing said and the least \
             general — {prompt:?}"
        );
    }

    /// What the reviewing skill has to be, now that the session it runs is the
    /// whole of a wrap-up: it reads the branch, it proposes, and it lands what
    /// was agreed to.
    #[test]
    fn the_reviewing_skill_proposes_and_then_fixes() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("You propose, and then you fix what was agreed to"),
            "nothing is changed before the human has said so, and everything they \
             accepted is changed here: {reviewing}"
        );
        assert!(
            reviewing.contains("git commit") && reviewing.contains("git push"),
            "which means this session lands its own work, unlike the review this \
             replaced — {reviewing}"
        );
        assert!(
            reviewing.contains("gh pr diff"),
            "what it reads is the pull request the work is on: {reviewing}"
        );
    }
    /// The half of it the human decides: one Set, a Question per finding, and
    /// every credible way to fix it offered as an Option the human picks
    /// between — with leaving it alone always among them.
    #[test]
    fn the_reviewing_skill_says_how_a_finding_becomes_work() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("Each credible way to fix it is an Option of its own"),
            "a finding is not fix-or-leave: the ways of fixing it are what the human \
             picks between — {reviewing}"
        );
        assert!(
            reviewing.contains("Leave it is always offered"),
            "and declining stays possible on every finding: {reviewing}"
        );
        assert!(
            reviewing.contains("Recommend the one you would take"),
            "with the way the review would take starred: {reviewing}"
        );
        assert!(
            reviewing.contains("Nothing else goes on the Set") && reviewing.contains("no marker"),
            "the Set is a plain Question Set, carrying no block that says which Option \
             means fix it: {reviewing}"
        );
        assert!(
            !reviewing.contains("findings:") && !reviewing.contains("fix: Q"),
            "so nothing in it teaches the findings grammar the schema no longer reads: \
             {reviewing}"
        );
        assert!(
            reviewing.contains("verkstead guide") && reviewing.contains("verkstead ask"),
            "put through the CLI like every other Set: {reviewing}"
        );
        assert!(
            !reviewing.contains("proposal:"),
            "and carrying no proposal: this runs long after a grilling ended — {reviewing}"
        );
    }

    /// The escape hatch: a finding too big for the sitting may offer to be split
    /// out instead — an Option beside the ways of fixing it, like any other —
    /// and what the session then writes for it is a backlog rather than a fix.
    #[test]
    fn the_reviewing_skill_offers_a_split_only_where_the_work_is_too_big() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("Split it out as its own work"),
            "splitting it out is an ordinary Option, worded like the rest: {reviewing}"
        );
        assert!(
            reviewing.contains("Offer it rarely, and never by default"),
            "and offered only where the work is genuinely too big — an ordinary review \
             carries no split at all: {reviewing}"
        );
        assert!(
            reviewing.contains("`.tasks/` backlog") && reviewing.contains("TODO.md"),
            "what a split pick is owed is a backlog, written here: {reviewing}"
        );
        assert!(
            reviewing.contains("Do not build any of it"),
            "and written rather than built, because a backlog is worked a session at a \
             time: {reviewing}"
        );
        assert!(
            reviewing.contains("Verkstead reads the branch rather than the"),
            "the committed backlog being the whole of what says it was split out: \
             {reviewing}"
        );
    }

    /// The other half: the session waits for the answers rather than being ended
    /// on the ask, and what it does with them is what the human wrote.
    #[test]
    fn the_reviewing_skill_waits_for_the_answers_and_acts_on_what_they_said() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("The answers are yours to wait for"),
            "nothing ends this session on the ask and nobody else is dispatched: \
             {reviewing}"
        );
        assert!(
            reviewing.contains("Waiting is the ask working"),
            "the wait being the ask working rather than the ask failing: {reviewing}"
        );
        assert!(
            reviewing.contains("part of the instruction"),
            "what they wrote beside a yes changes what is done about it: {reviewing}"
        );
        assert!(
            reviewing.contains("declined is over"),
            "and a finding they declined is left alone: {reviewing}"
        );
    }

    /// A review with nothing to raise asks nothing, and says so where the human
    /// is already looking: the last line a session prints is what its Timeline
    /// row shows. Nothing to raise is both halves, now that the comments are the
    /// other source of a decision.
    #[test]
    fn the_reviewing_skill_says_what_to_do_having_found_nothing() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("Ask nothing"),
            "a Set with no findings is a row for the human to dismiss: {reviewing}"
        );
        assert!(
            reviewing.contains("last thing you print"),
            "and what it found is said where the Timeline will show it: {reviewing}"
        );
        assert!(
            reviewing.contains("both halves"),
            "but a branch it would not have touched still proposes about what was \
             said on it: {reviewing}"
        );
    }

    /// The comments are the other half of what a review proposes about, and the
    /// only session that will ever act on them — so the skill has to say both
    /// that they are folded into the one Set and that none of them is acted on
    /// before the human has answered.
    #[test]
    fn the_reviewing_skill_folds_the_pull_requests_comments_into_its_one_set() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("What has been said on the pull request"),
            "the comments are named by the heading they arrive under: {reviewing}"
        );
        assert!(
            reviewing.contains("You are the only session that will act on these"),
            "nothing else is dispatched about them, so leaving one out answers \
             nobody: {reviewing}"
        );
        assert!(
            reviewing.contains("still a proposal until they have said yes"),
            "and a comment is not an instruction: it goes into the Set like every \
             other finding — {reviewing}"
        );
    }

    /// A check that goes red while the review waits on the human has nobody
    /// dispatched to it — the review is holding the Worktree — so the woken
    /// session deals with it itself, before its push.
    #[test]
    fn the_reviewing_skill_folds_a_red_check_into_the_woken_session() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("gh pr checks"),
            "the woken session reads the pull request's own check state: {reviewing}"
        );
        assert!(
            reviewing.contains("ask each pull request how its checks are getting on"),
            "each of them, asked where that one lives — a suite asked about from \
             the wrong worktree is somebody else's: {reviewing}"
        );
        assert!(
            reviewing.find("gh pr checks") < reviewing.find("git push"),
            "and fixes what is failing before it pushes, so the push is what puts \
             the fix back in front of the checks — {reviewing}"
        );
        assert!(
            reviewing.contains("nothing to propose about a red check"),
            "a red check is the branch being broken rather than a decision, so it \
             never becomes a finding: {reviewing}"
        );
        assert!(
            reviewing.contains("whatever they decided"),
            "and a review whose every finding was declined still fixes one: \
             {reviewing}"
        );
    }

    /// One review reads the whole of the work, and the whole of it may be a pull
    /// request per repository the Conversation was worked in — so the skill is
    /// written for several: a diff read in each worktree, each suite asked about
    /// where that pull request lives, and a push from every worktree it committed
    /// in.
    ///
    /// Both `git` and `gh` read their repository from wherever they are run, so a
    /// session that stayed in the worktree it started in would read one
    /// repository's half of the work twice and the companion's never.
    #[test]
    fn the_reviewing_skill_reads_every_pull_request_where_it_lives() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("The pull requests this work is on"),
            "the prompt's own listing is what names them, and the skill says so: \
             {reviewing}"
        );
        assert!(
            reviewing.contains("cd <the worktree that pull request is in>"),
            "each of them read where it lives, which is a directory to change into \
             first: {reviewing}"
        );
        assert!(
            reviewing.contains("Where your prompt lists none"),
            "and a Conversation that touched nothing else reviews the branch it is \
             standing in, exactly as it always did: {reviewing}"
        );
        assert!(
            reviewing.contains("push each worktree you committed in"),
            "a repository it fixed something in and did not push is a decision \
             nobody can see: {reviewing}"
        );
        assert!(
            reviewing.contains("do not touch any branch")
                && reviewing.contains("beyond the ones you were sent to"),
            "and what it must leave alone is every branch but those, rather than \
             every branch but the one it started on: {reviewing}"
        );
    }

    /// One Set across the whole of the work, whatever repositories it reached —
    /// and a finding about a companion says which repository it is about, so the
    /// Option the human picks says what would change and where.
    ///
    /// The backlog is the one thing that does not move: Verkstead reads it off the
    /// Conversation's own branch, so a list written in a companion's worktree is
    /// work nothing would ever start.
    #[test]
    fn the_reviewing_skill_puts_one_set_across_the_repositories() {
        let reviewing = skill("verkstead/reviewing/SKILL.md");

        assert!(
            reviewing.contains("One Set for the whole of the work"),
            "one review, one Set, however many repositories it read: {reviewing}"
        );
        assert!(
            reviewing.contains("names the repository it is about"),
            "with a finding about a companion saying so, so the pick says what \
             would change and where: {reviewing}"
        );
        assert!(
            reviewing.contains("In the worktree you started in"),
            "and the backlog written where Verkstead reads one from, whichever \
             repository the split-out finding is about: {reviewing}"
        );
    }

    /// The review session is put inside the skill the same way every other is,
    /// and primed with the two documents that say what the work was *for*.
    #[test]
    fn a_review_session_is_started_on_the_documents_inside_the_skill() {
        let prompt = reviewing(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            None,
            None,
        );

        assert!(
            prompt.contains(&at(REVIEWING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(ADDRESSING)) && !prompt.contains(&at(NEXT_TASK)),
            "and no other skill is named: what this session does once it has reviewed \
             is the reviewing skill's own — {prompt:?}"
        );
        assert!(
            !prompt.contains("What has been said on the pull request"),
            "a pull request nobody has written on carries no heading saying so: \
             {prompt:?}"
        );
        assert!(
            !prompt.contains("The pull requests this work is on"),
            "and a Conversation whose work touched nothing else is told what it has \
             always been told, the branch this worktree is on being the whole of it: \
             {prompt:?}"
        );
    }

    /// And what was said on the pull request goes in last, where the newest and
    /// least general thing goes in every prompt here.
    #[test]
    fn a_review_session_is_told_what_was_said_on_the_pull_request_last() {
        let prompt = reviewing(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            None,
            Some("**tobico** said on `src/window.rs` line 12:\n\nThis is the wrong way round."),
        );

        assert!(
            prompt.contains("This is the wrong way round.")
                && prompt.contains("`src/window.rs` line 12"),
            "what was said and where, whole: {prompt:?}"
        );
        assert!(
            prompt.find("In-process counter.") < prompt.find("This is the wrong way round."),
            "under the documents: they say what the work is and this says what \
             somebody has already said about it — {prompt:?}"
        );
    }

    /// A review of work that reached more than one repository is told where every
    /// one of its pull requests is, between the documents and what was said on
    /// them.
    ///
    /// One review reads the whole of the work, and a session that started in the
    /// Conversation's own worktree could not find the other half of it: `git` and
    /// `gh` both read their repository from wherever they are run.
    #[test]
    fn a_review_session_is_told_every_pull_request_the_work_is_on() {
        let prompt = reviewing(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            Some(
                "- pull request #41 of `verkstead`, at https://github.com/tobico/verkstead/pull/41 \
                 — its worktree is at `/srv/work/verkstead-rate-limiting`.\n\
                 - pull request #7 of `askance`, at https://github.com/tobico/askance/pull/7 — \
                 its worktree is at `/srv/work/askance-rate-limiting`.",
            ),
            Some(
                "**tobico** said on pull request #7 of `askance`:\n\nThis is the wrong way round.",
            ),
        );

        assert!(
            prompt.contains("#41") && prompt.contains("#7") && prompt.contains("askance"),
            "each pull request by its number and the repository it was opened in: \
             {prompt:?}"
        );
        assert!(
            prompt.contains("https://github.com/tobico/askance/pull/7")
                && prompt.contains("`/srv/work/askance-rate-limiting`"),
            "with the URL and the worktree to read it in: {prompt:?}"
        );
        assert!(
            prompt.find("In-process counter.") < prompt.find("#41"),
            "under the documents, which say what the work is: {prompt:?}"
        );
        assert!(
            prompt.find("#41") < prompt.find("This is the wrong way round."),
            "and over what was said on them, which is the newest and least general \
             thing here — {prompt:?}"
        );
    }

    /// What the responding skill has to be: the review's shape about a batch of
    /// comments, which is the whole of what stops one being acted on ungated.
    #[test]
    fn the_responding_skill_proposes_before_it_changes_anything() {
        let responding = skill("verkstead/responding/SKILL.md");

        assert!(
            responding.contains("You propose, and then you fix what was agreed to"),
            "nothing anybody wrote is acted on before the human has said so, and \
             everything they accepted is done here: {responding}"
        );
        assert!(
            responding.contains("Change nothing yet"),
            "which means the session that reads the batch changes nothing until the \
             answers arrive: {responding}"
        );
        assert!(
            responding.contains("still a proposal until they have said yes"),
            "a comment is not an instruction, however plainly it is written: \
             {responding}"
        );
        assert!(
            responding.contains("git commit") && responding.contains("git push"),
            "and then it lands its own work, which is why nothing else is \
             dispatched: {responding}"
        );
    }
    /// The half the human decides: one Set for the batch, a Question per comment
    /// worth doing something about, and every credible way of doing it offered
    /// as an Option — with leaving it alone always among them.
    #[test]
    fn the_responding_skill_says_how_a_comment_becomes_work() {
        let responding = skill("verkstead/responding/SKILL.md");

        assert!(
            responding.contains("Each credible way to do it is an Option of its own"),
            "a comment is not do-it-or-leave: the ways of doing it are what the human \
             picks between — {responding}"
        );
        assert!(
            responding.contains("Leave it is always offered"),
            "and declining stays possible on every one of them: {responding}"
        );
        assert!(
            responding.contains("Nothing else goes on the Set") && responding.contains("no marker"),
            "the Set is a plain Question Set, carrying no block that says which Option \
             means do it: {responding}"
        );
        assert!(
            !responding.contains("findings:") && !responding.contains("fix: Q"),
            "so nothing in it teaches the findings grammar the schema no longer reads: \
             {responding}"
        );
        assert!(
            responding.contains("verkstead guide") && responding.contains("verkstead ask"),
            "put through the CLI like every other Set: {responding}"
        );
        assert!(
            responding.contains("The answers are yours to wait for"),
            "and nothing ends this session on the ask, as nothing ends the review's: \
             {responding}"
        );
        assert!(
            responding.contains("Nothing is split out here"),
            "and the escape hatch is the review's alone: a batch session that split \
             something out would be owed a backlog nobody reads it for — {responding}"
        );
    }

    /// A batch that asks for nothing asks nothing, and says so where the human is
    /// already looking: the last line a session prints is what its Timeline row
    /// shows.
    #[test]
    fn the_responding_skill_says_what_to_do_with_a_batch_that_asks_for_nothing() {
        let responding = skill("verkstead/responding/SKILL.md");

        assert!(
            responding.contains("Ask nothing"),
            "a Set with nothing in it is a row for the human to dismiss: \
             {responding}"
        );
        assert!(
            responding.contains("last thing you print"),
            "and what was said is answered where the Timeline will show it: \
             {responding}"
        );
    }

    /// A batch session is put inside the skill the same way every other is, and
    /// primed with the two documents *and* the comments it is about.
    #[test]
    fn a_batch_session_is_started_on_the_documents_with_the_comments_last() {
        let prompt = responding(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            "**tobico** said on `src/window.rs` line 12:\n\nThis is the wrong way round.",
        );

        assert!(
            prompt.contains(&at(RESPONDING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole: {prompt:?}"
        );
        assert!(
            prompt.contains("This is the wrong way round.")
                && prompt.contains("`src/window.rs` line 12"),
            "and so does what was said, with where it was said: {prompt:?}"
        );
        assert!(
            prompt.find("In-process counter.") < prompt.find("This is the wrong way round."),
            "under the documents: they say what the work is and this says what \
             somebody has just said about it — {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(ADDRESSING)) && !prompt.contains(&at(REVIEWING)),
            "and no other skill is named: a batch is neither a fix nor a review — \
             {prompt:?}"
        );
    }

    /// A session is put inside the skill by its prompt, and primed with the two
    /// documents the work is described by.
    #[test]
    fn an_implementation_session_is_started_on_the_brief_and_the_handoff() {
        let prompt = implementing(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
        );

        assert!(
            prompt.contains(&at(IMPLEMENTING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole: {prompt:?}"
        );
        assert!(
            prompt.find("The API has none.") < prompt.find("In-process counter."),
            "the Brief comes first: it is what the handoff is about"
        );
    }

    /// A grilling that skipped half its closing move still leaves work to do.
    #[test]
    fn an_implementation_without_a_handoff_is_started_on_the_brief_alone() {
        let prompt = implementing(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert!(prompt.contains("The API has none."));
        assert!(
            !prompt.contains("What the grilling settled"),
            "nothing is said about a document that was never written: {prompt:?}"
        );
    }

    /// What the instruction skill has to say that no other working skill here
    /// does: the pipeline carries on from here.
    ///
    /// The whole reason it is a skill of its own. A session told that what
    /// happens to the branch next is the human's would be one that lined the
    /// work up for somebody to come and look at it, and what actually follows an
    /// instruction session is Verkstead reading the branch and starting the next
    /// thing.
    #[test]
    fn the_instruction_skill_hands_what_follows_to_the_pipeline() {
        let instruction = skill("verkstead/instruction/SKILL.md");

        assert!(
            instruction.contains("The pipeline carries on after you"),
            "what follows this session is the machine's rather than its own: {instruction}"
        );
        assert!(
            !instruction.contains("the human's to decide"),
            "rather than a branch left lined up for somebody to come and look at: \
             {instruction}"
        );
        assert!(
            !instruction.contains("gh pr create"),
            "and it does not carry the branch anywhere itself: {instruction}"
        );
    }

    /// And what it has to leave behind, which is the same thing every working
    /// skill here leaves behind: a commit, made without asking anybody.
    ///
    /// Committing is also how this one *reports*. Nothing reads what an
    /// instruction session prints to decide whether the work landed — what is
    /// read is the branch — so a session that changed files and left them
    /// uncommitted is one that stops the Conversation.
    #[test]
    fn the_instruction_skill_says_to_commit_and_then_stop() {
        let instruction = skill("verkstead/instruction/SKILL.md");

        assert!(
            instruction.contains("git commit"),
            "committing what it changed is how the session reports: {instruction}"
        );
        assert!(
            instruction.contains("Nothing waits on approval"),
            "and there is no gate in front of it, as there is in front of none: \
             {instruction}"
        );
        assert!(
            instruction.contains("Keep to what was asked"),
            "the scope is the instruction and nothing beside it: {instruction}"
        );
        assert!(
            instruction.contains("do not start the next task"),
            "and the step after this one belongs to the session Verkstead starts for \
             it: {instruction}"
        );
    }

    /// An instruction session is put inside its own skill by its prompt, and
    /// primed with the documents *and* the instruction.
    ///
    /// The documents because it works the same branch as everything before it,
    /// and the instruction last because it is the newest thing said and the
    /// least general: they say what the work is, and it says what to do about it
    /// now.
    #[test]
    fn an_instruction_session_is_started_on_the_documents_and_the_instruction() {
        let prompt = instruction(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            "Move the counter into Redis.\n",
        );

        assert!(
            prompt.contains(&at(INSTRUCTION)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(IMPLEMENTING)),
            "and not the inline implementation's, which says something else about \
             what follows: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole, this being a session on the same work as \
             every other: {prompt:?}"
        );
        assert!(
            prompt.ends_with("# What I have asked for\n\nMove the counter into Redis.\n"),
            "and the instruction is the last thing said, under them: {prompt:?}"
        );
    }

    /// The follow-up brief is the human's own words typed at this session, so it
    /// is acted on rather than put back to them — the instruction doctrine, and
    /// not responding's propose-everything-first.
    #[test]
    fn the_following_up_skill_acts_on_the_brief_rather_than_proposing_it_back() {
        let following_up = skill("verkstead/following-up/SKILL.md");

        assert!(
            following_up.contains("The brief is written to this session"),
            "the words are theirs and they are aimed here: {following_up}"
        );
        assert!(
            following_up.contains("ambiguous, destructive, or beyond"),
            "and what is asked about first is only that: {following_up}"
        );
        assert!(
            !following_up.contains("Change nothing yet"),
            "nothing is held back for a proposal round, unlike a batch of comments: \
             {following_up}"
        );
    }

    /// And what it does with the human is what every other session does: an
    /// ordinary Set, put through the CLI, with the answers they are owed leading
    /// it so that each round reaches their phone.
    #[test]
    fn the_following_up_skill_runs_rounds_of_ordinary_question_sets() {
        let following_up = skill("verkstead/following-up/SKILL.md");

        assert!(
            following_up.contains("verkstead guide") && following_up.contains("verkstead ask"),
            "the Guide is where an agent learns to ask, and the CLI is how a Set goes: \
             {following_up}"
        );
        assert!(
            following_up.contains("ordinary Question Set"),
            "nothing about this session's Sets is special: {following_up}"
        );
        assert!(
            following_up.contains("The answers lead"),
            "and what they asked, answered, is what opens each one: {following_up}"
        );
        assert!(
            following_up.contains("`postscript` is an ordinary postscript"),
            "the close of the Set is the close of any Set: {following_up}"
        );
        assert!(
            following_up.contains("go round again"),
            "and one Set is a round rather than the session: {following_up}"
        );
    }

    /// Each round's work is pushed before the next ask, so the pull request shows
    /// what has been done and its checks run while the human composes.
    #[test]
    fn the_following_up_skill_pushes_each_round_before_it_asks() {
        let following_up = skill("verkstead/following-up/SKILL.md");

        assert!(
            following_up.contains("git push"),
            "a branch that is on a pull request and stayed local is one nobody \
             can see: {following_up}"
        );
        assert!(
            following_up.contains("before you ask them anything"),
            "and it goes before the Set rather than after the answers: {following_up}"
        );
        assert!(
            !following_up.contains("gh pr create"),
            "and this session opens no pull request, whether or not there is one: \
             {following_up}"
        );
    }

    /// And a branch that is on none is read and committed to all the same: a
    /// **Tinker**'s follow-up starts on a branch cut a moment ago, so the skill
    /// asks rather than assumes, and says what a round with nothing to push to
    /// does instead.
    #[test]
    fn the_following_up_skill_says_what_to_do_on_a_branch_with_no_pull_request() {
        let following_up = skill("verkstead/following-up/SKILL.md");
        let flowed = flowed("verkstead/following-up/SKILL.md");

        assert!(
            !following_up.contains("already has a pull request open"),
            "nothing promises one any more: a follow-up may be the start of the \
             work: {following_up}"
        );
        assert!(
            following_up.contains("gh pr view"),
            "which one it is is asked rather than assumed: {following_up}"
        );
        assert!(
            flowed.contains("the branch itself is what to read"),
            "so a round with no pull request reads the branch rather than a diff \
             that is not there: {following_up}"
        );
        assert!(
            flowed.contains("the commit is the whole of it"),
            "and commits what it was asked for and carries on: {following_up}"
        );
        assert!(
            flowed.contains("nowhere to push to and no checks to set running"),
            "with no push to a branch nothing is tracking, and nothing said about \
             checks: {following_up}"
        );
        assert!(
            flowed.contains("Do not open a pull request either way"),
            "and it still opens nothing: what becomes of the branch is \
             Verkstead's: {following_up}"
        );
    }

    /// Whether a follow-up is over is the human's to say: the mark rides their
    /// Response and never reaches the agent, so the skill says only to give the
    /// Done signal when there is nothing left, and that a refusal means another
    /// round — never the mark itself, nor a mechanism of its own.
    #[test]
    fn the_following_up_skill_says_nothing_about_how_a_follow_up_ends() {
        let following_up = skill("verkstead/following-up/SKILL.md");

        assert!(
            flowed("verkstead/following-up/SKILL.md").contains("nothing to do and nothing to ask")
                && flowed("verkstead/following-up/SKILL.md").contains("run `verkstead done`"),
            "it gives the signal when it has nothing left to do or ask: {following_up}"
        );
        assert!(
            flowed("verkstead/following-up/SKILL.md")
                .contains("put the next round to them as a Set"),
            "and a refusal is the human not having finished, so it goes round again: \
             {following_up}"
        );
        for ending in ["Nothing else", "Wrapping", "Done"] {
            assert!(
                !following_up.contains(ending),
                "and {ending} is Verkstead's rather than the session's to know about: \
                 {following_up}"
            );
        }
        assert!(
            !following_up.contains("gh pr ready") && !following_up.contains("gh pr merge"),
            "nor does it wrap anything up itself: {following_up}"
        );
    }

    /// A follow-up session is put inside the skill by its prompt, primed with the
    /// two documents, and told last what the human wants followed up.
    #[test]
    fn a_follow_up_session_is_started_on_the_documents_and_the_brief() {
        let prompt = following_up(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            Some("# What we settled\n\nIn-process counter.\n"),
            "Why is the window a minute? And add a header saying when it resets.\n",
            "",
        );

        assert!(
            prompt.contains(&at(FOLLOWING_UP)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(INSTRUCTION)) && !prompt.contains(&at(RESPONDING)),
            "and no other skill is named: a follow-up is neither a one-shot \
             instruction nor a batch of comments — {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none.") && prompt.contains("In-process counter."),
            "both documents go in whole, this being a session on the same work as \
             every other: {prompt:?}"
        );
        assert!(
            prompt.ends_with(
                "# What I want to follow up on\n\nWhy is the window a minute? And add a \
                 header saying when it resets.\n"
            ),
            "and the follow-up brief is the last thing said, under them: {prompt:?}"
        );
        assert!(
            prompt.contains("follow up on this branch's pull request"),
            "and the work is on one, so that is what it is sent to follow up: \
             {prompt:?}"
        );
    }

    /// And the one a **Tinker** start opens says the Brief once, under the
    /// heading that says act on it.
    ///
    /// Nothing has been built, so there are no documents to be told the work in:
    /// a session handed the same words twice under two headings would read the
    /// second as something new the human had said about the first.
    #[test]
    fn a_tinkers_session_is_primed_with_the_brief_as_what_to_follow_up_on() {
        let prompt = following_up(
            &mounted(),
            "",
            None,
            "# Rate limiting\n\nThe API has none.\n",
            "",
        );

        assert!(
            prompt.contains(&at(FOLLOWING_UP)),
            "it is the follow-up's own session, in the follow-up's own skill: \
             {prompt:?}"
        );
        assert!(
            !prompt.contains("# The Brief this started from"),
            "and there are no documents over it: {prompt:?}"
        );
        assert!(
            !prompt.contains("# What the grilling settled"),
            "nor a handoff, a Tinker never having been grilled: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("The API has none.").count(),
            1,
            "the Brief is said once, and it is said here: {prompt:?}"
        );
        assert!(
            prompt.ends_with(
                "# What I want to follow up on\n\n# Rate limiting\n\nThe API has none.\n"
            ),
            "under the heading that says act on it: {prompt:?}"
        );
        assert!(
            prompt.contains("Nothing else in this session tells you how to reach me."),
            "with the one thing every session is told beside the skill: {prompt:?}"
        );
        assert!(
            !prompt.contains("pull request"),
            "and nothing promising a pull request the branch does not have: \
             {prompt:?}"
        );
        assert!(
            prompt.contains("follow up on the work on this branch"),
            "what it is sent to is the branch it is standing on: {prompt:?}"
        );
    }

    /// The investigating skill is the follow-up's shape with the commit
    /// obligation inverted: nothing is committed, nothing is pushed, and no
    /// pull request is opened — which is the one thing about this session that
    /// differs from every other Verkstead runs.
    #[test]
    fn the_investigating_skill_forbids_commits_pushes_and_pull_requests() {
        let investigating = skill("verkstead/investigating/SKILL.md");
        let flowed = flowed("verkstead/investigating/SKILL.md");

        assert!(
            flowed.contains("Nothing you do here is committed"),
            "said up front rather than at the end: {investigating}"
        );
        assert!(
            flowed.contains("No commits, no pushes and no pull request"),
            "and said again where a session would be about to: {investigating}"
        );
        for written in ["git commit", "git push", "gh pr create"] {
            assert!(
                investigating.contains(written),
                "{written} is named as the thing not to run: {investigating}"
            );
        }
        assert!(
            !flowed.contains("Pick a conventional-commit type"),
            "and nothing tells it how to write one: {investigating}"
        );
        assert!(
            !investigating.contains("gh pr ready") && !investigating.contains("gh pr merge"),
            "nor does it move the work anywhere itself: {investigating}"
        );
    }

    /// And the worktree is writable, because finding things out means writing
    /// probes and running them. The instruction above is the whole of what
    /// keeps commits off the branch — the session is not asked to read-only its
    /// way to an answer the way a review is.
    #[test]
    fn the_investigating_skill_writes_and_runs_whatever_answers_the_question() {
        let flowed = flowed("verkstead/investigating/SKILL.md");

        assert!(
            flowed.contains("Write the probe") && flowed.contains("Run it"),
            "writing and running is how a question is answered: {flowed}"
        );
        assert!(
            !flowed.contains("Change nothing yet"),
            "nothing is held back for a proposal round, unlike a review: {flowed}"
        );
        assert!(
            flowed.contains("fix nothing"),
            "but what is found is reported rather than fixed: {flowed}"
        );
    }

    /// And what it does with the human is what every other session does: an
    /// ordinary Set, put through the CLI, with what it found leading it so that
    /// each round reaches their phone. How an investigation *ends* is
    /// Verkstead's rather than the session's, exactly as a follow-up's is.
    #[test]
    fn the_investigating_skill_runs_rounds_of_ordinary_question_sets() {
        let investigating = skill("verkstead/investigating/SKILL.md");
        let flowed = flowed("verkstead/investigating/SKILL.md");

        assert!(
            investigating.contains("verkstead guide") && investigating.contains("verkstead ask"),
            "the Guide is where an agent learns to ask, and the CLI is how a Set \
             goes: {investigating}"
        );
        assert!(
            investigating.contains("ordinary Question Set"),
            "nothing about this session's Sets is special: {investigating}"
        );
        assert!(
            investigating.contains("The findings lead"),
            "and what they asked, answered, is what opens each one: {investigating}"
        );
        assert!(
            flowed.contains("go round again"),
            "one Set is a round rather than the session: {investigating}"
        );
        assert!(
            flowed.contains("nothing to find out and nothing to ask")
                && flowed.contains("run `verkstead done`"),
            "and the signal is given when there is nothing left: {investigating}"
        );
        for ending in ["Nothing else", "Wrapping", "Investigating"] {
            assert!(
                !investigating.contains(ending),
                "{ending} is Verkstead's rather than the session's to know about: \
                 {investigating}"
            );
        }
    }

    /// An investigating session is put inside the skill by its prompt, and the
    /// Brief is the question — said once, under the heading that says act on
    /// it, exactly as a **Tinker**'s is.
    #[test]
    fn an_investigating_session_is_primed_with_the_brief_as_the_question() {
        let prompt = investigating(&mounted(), "# Rate limiting\n\nThe API has none.\n", "");

        assert!(
            prompt.contains(&at(INVESTIGATING)),
            "the skill is named by the path it is mounted at: {prompt:?}"
        );
        assert!(
            !prompt.contains(&at(FOLLOWING_UP)) && !prompt.contains(&at(IMPLEMENTING)),
            "and no other skill is named: an investigation is neither a \
             follow-up nor the work — {prompt:?}"
        );
        assert!(
            !prompt.contains("# The Brief this started from"),
            "there are no documents over it, nothing having been built: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("The API has none.").count(),
            1,
            "the Brief is said once, and it is said here: {prompt:?}"
        );
        assert!(
            prompt.ends_with("# What I want found out\n\n# Rate limiting\n\nThe API has none.\n"),
            "under the heading that says act on it: {prompt:?}"
        );
        assert!(
            prompt.contains("Nothing else in this session tells you how to reach me."),
            "with the one thing every session is told beside the skill: {prompt:?}"
        );
        assert!(
            !prompt.contains("pull request"),
            "and nothing promising a pull request the branch does not have: \
             {prompt:?}"
        );
    }

    /// And one picked up again is the same session over: the same skill and the
    /// same question, with the rounds it has already been through under them,
    /// so that it does not open by asking what was answered an hour ago.
    #[test]
    fn a_relaunched_investigation_is_told_what_it_has_already_asked() {
        let prompt = investigating(
            &mounted(),
            "Why does the retry loop give up after four goes?\n",
            "## About the retries\n\n**Q9** Is four deliberate?\n\nNo\n",
        );

        assert!(
            prompt.contains(
                "# What I want found out\n\nWhy does the retry loop give up after four goes?"
            ),
            "the question it was opened with is what it is still about: {prompt:?}"
        );
        assert!(
            prompt.ends_with(
                "# What you have already asked, and what I said\n\n## About the retries\n\n\
                 **Q9** Is four deliberate?\n\nNo\n"
            ),
            "and the rounds already answered come last, under it: {prompt:?}"
        );
    }

    /// And the naming instruction goes on it as it goes on every first session:
    /// an investigation is cut on a name Verkstead invented, exactly as a
    /// grilling is.
    #[test]
    fn an_investigating_session_is_told_to_name_the_branch() {
        let prompt = naming(
            &investigating(&mounted(), "# Rate limiting\n\nThe API has none.\n", ""),
            true,
        );

        assert!(
            prompt.contains("# This branch has no name yet"),
            "the branch is still carrying the name nobody read: {prompt:?}"
        );
        assert!(
            prompt.contains("`git branch -m <name>`") && prompt.contains("kebab-case"),
            "said as the command and the shape, as it is everywhere: {prompt:?}"
        );
    }

    /// And the naming instruction goes on it as it goes on every first session:
    /// a Tinker is cut on a name Verkstead invented, exactly as a grilling is.
    #[test]
    fn a_tinkers_session_is_told_to_name_the_branch() {
        let prompt = naming(
            &following_up(
                &mounted(),
                "",
                None,
                "# Rate limiting\n\nThe API has none.\n",
                "",
            ),
            true,
        );

        assert!(
            prompt.contains("# This branch has no name yet"),
            "the branch is still carrying the name nobody read: {prompt:?}"
        );
        assert!(
            prompt.contains("`git branch -m <name>`") && prompt.contains("kebab-case"),
            "said as the command and the shape, as it is everywhere: {prompt:?}"
        );
    }

    /// And a follow-up picked up again is the same session over: the same skill
    /// and the same brief, with the rounds it has already been through under
    /// them, so that it does not open by asking what was answered an hour ago.
    #[test]
    fn a_relaunched_follow_up_is_told_what_it_has_already_asked() {
        let prompt = following_up(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            None,
            "Why is the window a minute?\n",
            "## About the window\n\n**Q9** Is a minute right?\n\nYes\n",
        );

        assert!(
            prompt.contains("# What I want to follow up on\n\nWhy is the window a minute?"),
            "the brief it was opened with is what it is still about: {prompt:?}"
        );
        assert!(
            prompt.ends_with(
                "# What you have already asked, and what I said\n\n## About the window\n\n\
                 **Q9** Is a minute right?\n\nYes\n"
            ),
            "and the rounds already answered come last, under it: {prompt:?}"
        );
    }

    /// A Conversation steered into Follow-up may have Deferred Answers nothing
    /// has been told about yet, and they fold in here as they do everywhere.
    #[test]
    fn deferred_answers_fold_into_a_following_up_prompt() {
        let prompt = folded(
            &following_up(
                &mounted(),
                "# Rate limiting\n\nThe API has none.\n",
                None,
                "Add a header saying when the window resets.\n",
                "",
            ),
            "## The wording\n\n**Q9** Which status?\n\n429 Too Many Requests\n",
        );

        assert!(
            prompt.contains("# What I want to follow up on"),
            "the brief the follow-up was steered with is still there: {prompt:?}"
        );
        assert!(
            prompt.ends_with("**Q9** Which status?\n\n429 Too Many Requests\n"),
            "and what the human has since decided comes last, as in every other \
             prompt: {prompt:?}"
        );
    }

    /// A grilling started again is the same grilling — the same skill and the
    /// same Brief — with the log of what has already been settled under it, so
    /// that it does not open by asking what the human answered yesterday.
    #[test]
    fn a_relaunched_grilling_is_told_what_has_already_been_settled() {
        let prompt = grilling_again(
            &mounted(),
            "# Rate limiting\n\nThe API has none.\n",
            "## How it counts\n\n**Q1** Per key or per address?\n\nPer key\n",
        );

        assert!(
            prompt.contains(&at(GRILLING)),
            "it is a grilling, started the way every grilling is: {prompt:?}"
        );
        assert!(
            prompt.contains("The API has none."),
            "on the Brief it was always about: {prompt:?}"
        );
        assert!(
            prompt.contains("# What has already been asked, and what I said"),
            "under a heading that says what the digest is: {prompt:?}"
        );
        assert!(
            prompt.ends_with("**Q1** Per key or per address?\n\nPer key\n"),
            "and the digest goes last, being the least general thing said: {prompt:?}"
        );
    }

    /// And a grilling that died before its first Set came back is the Brief
    /// alone. A heading over nothing would tell the session that something had
    /// been said, which is exactly the thing this is for.
    #[test]
    fn a_relaunched_grilling_with_nothing_answered_is_started_on_the_brief_alone() {
        let brief = "# Rate limiting\n\nThe API has none.\n";

        assert_eq!(
            grilling_again(&mounted(), brief, "   \n"),
            grilling(&mounted(), brief),
            "nothing is added to the prompt at all",
        );
    }

    /// The Answers to a Deferred Ask go where the newest and least general
    /// thing said goes: under the documents the prompt is built from.
    #[test]
    fn deferred_answers_are_folded_under_the_documents() {
        let prompt = folded(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            "## The wording\n\n**Q9** Which status?\n\n429 Too Many Requests\n",
        );

        assert!(
            prompt.contains("# The Brief this started from"),
            "the work is still what the session is being told about: {prompt:?}"
        );
        assert!(
            prompt.ends_with("**Q9** Which status?\n\n429 Too Many Requests\n"),
            "and what the human has since decided about it comes last: {prompt:?}"
        );
    }

    /// Which is every session of an ordinary run: a heading over an empty digest
    /// would tell one that something had been decided.
    #[test]
    fn a_session_with_nothing_to_fold_is_started_on_the_prompt_as_it_stands() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert_eq!(folded(&prompt, "  \n"), prompt);
    }

    /// A companion of a Conversation, made by hand: the store is where one comes
    /// from, and what the listing is written against is the shape rather than
    /// the query.
    fn companion(
        name: &str,
        mode: store::CompanionMode,
        branch: &str,
        worktree: &str,
    ) -> store::Companion {
        store::Companion {
            repo: store::Repo {
                id: 7,
                path: PathBuf::from(format!("/home/tobi/src/{name}")),
                name: name.to_owned(),
                default_branch: "main".to_owned(),
                author: None,
            },
            mode,
            base_ref: None,
            branch: branch.to_owned(),
            worktree: Some(PathBuf::from(worktree)),
            base_commit: Some(COMMIT.to_owned()),
        }
    }

    /// What a companion's base resolved to when it was checked out, which is
    /// what a detached one is named by.
    const COMMIT: &str = "6f32b11a0c4d1e8f5b3a97c2d0e4f6a8b1c3d5e7";

    /// Every standing Memo under one heading, oldest first, each in the shape
    /// the Guide quotes: its title and who left it, how to retire it — the one
    /// place its id is said — then the markdown.
    #[test]
    fn the_standing_memos_are_listed_oldest_first_under_one_heading() {
        let memo = |id: i64, title: &str, left_by: &str, markdown: &str| store::StandingMemo {
            id,
            title: Some(title.to_owned()),
            left_by: left_by.to_owned(),
            markdown: markdown.to_owned(),
        };

        let prompt = left(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            &[
                memo(
                    42,
                    "The limiter's test flakes",
                    "the session that worked task 03",
                    "The limiter's test flakes under load.\n",
                ),
                memo(
                    57,
                    "Clippy before pushing",
                    "the finish session",
                    "Run clippy before pushing.\n",
                ),
            ],
            true,
        );

        assert!(
            prompt.contains(
                "# What earlier sessions left for you\n\n\
                 **The limiter's test flakes**, left by the session that worked task 03.\n\
                 Retire it with `verkstead memo --retire 42` once it no longer holds.\n\n\
                 The limiter's test flakes under load.\n\n\
                 **Clippy before pushing**, left by the finish session.\n\
                 Retire it with `verkstead memo --retire 57` once it no longer holds.\n\n\
                 Run clippy before pushing.\n"
            ),
            "{prompt:?}"
        );
        assert!(
            !prompt.contains("**Memo 42**") && !prompt.contains("**Memo 57**"),
            "a titled memo is not named by its number: {prompt:?}"
        );
        assert!(
            prompt.find("# The Brief this started from")
                < prompt.find("# What earlier sessions left for you"),
            "under the kind's own sections: {prompt:?}"
        );
    }

    /// A Memo left before there were titles is named by its number, there being
    /// nothing else to call it.
    #[test]
    fn an_untitled_memo_is_named_by_its_number() {
        let prompt = left(
            "Read the next-task skill.\n",
            &[store::StandingMemo {
                id: 42,
                title: None,
                left_by: "the session that worked task 03".to_owned(),
                markdown: "The limiter's test flakes under load.\n".to_owned(),
            }],
            true,
        );

        assert!(
            prompt.contains(
                "**Memo 42**, left by the session that worked task 03.\n\
                 Retire it with `verkstead memo --retire 42` once it no longer holds.\n\n\
                 The limiter's test flakes under load.\n"
            ),
            "{prompt:?}"
        );
    }

    /// No Memos standing is the prompt unchanged — no heading at all.
    #[test]
    fn no_standing_memos_leave_the_prompt_unchanged() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert_eq!(left(&prompt, &[], true), prompt);
    }

    /// A session that may not retire a Memo is told the Memos without the
    /// command that would retire them: it would be refused it.
    #[test]
    fn a_session_that_may_not_retire_is_not_told_how() {
        let prompt = left(
            "Read the grilling skill.\n",
            &[store::StandingMemo {
                id: 42,
                title: Some("The limiter's test flakes".to_owned()),
                left_by: "the session that worked task 03".to_owned(),
                markdown: "The limiter's test flakes under load.\n".to_owned(),
            }],
            false,
        );

        assert!(
            prompt.contains(
                "# What earlier sessions left for you\n\n\
                 **The limiter's test flakes**, left by the session that worked task 03.\n\n\
                 The limiter's test flakes under load.\n"
            ),
            "{prompt:?}"
        );
        assert!(!prompt.contains("verkstead memo"), "{prompt:?}");
    }

    /// A Preview as the store hands it back.
    fn preview(title: &str, command: &str) -> store::Preview {
        store::Preview {
            title: title.to_owned(),
            command: command.to_owned(),
            description: None,
            left_by: "the session that worked task 01".to_owned(),
            at: "2026-10-15T09:00:00.000Z".to_owned(),
        }
    }

    /// The Previews standing, title over command in the order the store gives
    /// them, under the kind's own sections, and the shell a terminal runs named
    /// by `comm`'s name and its path. See ADR-0024.
    #[test]
    fn a_building_prompt_lists_the_standing_previews_and_names_the_shell() {
        let prompt = previewed(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            &[
                preview("Build and test", "cargo build && cargo run -- serve"),
                preview("Serve the docs", "mdbook serve docs"),
            ],
            "/run/current-system/sw/bin/fish",
            true,
        );

        assert!(
            prompt.ends_with(
                "\n\n# The previews standing\n\n\
                 **Build and test**\n\n    cargo build && cargo run -- serve\n\n\
                 **Serve the docs**\n\n    mdbook serve docs\n\n\
                 Suggest one again under its title when its command changes, and retire \
                 one that no longer runs.\n\n\
                 A terminal here runs `fish`, at `/run/current-system/sw/bin/fish`: \
                 write a preview's command for that shell. Write one that leaves the \
                 shell where it found it — a `--dir` or a `-C` over a `cd` joined by \
                 `&&` — since the up arrow replays it as written.\n"
            ),
            "{prompt:?}"
        );
        assert!(
            prompt.find("# The Brief this started from") < prompt.find("# The previews standing"),
            "under the kind's own sections: {prompt:?}"
        );
    }

    /// A Preview with a description lists it under its command, as the markdown
    /// the agent wrote, so the next session can keep it current; one with none
    /// lists as it always did.
    #[test]
    fn a_building_prompt_lists_a_previews_description_under_its_command() {
        let described = store::Preview {
            description: Some(
                "Builds the server and starts it on port 8422.\n\nOpen `localhost:8422`."
                    .to_owned(),
            ),
            ..preview("Build and test", "cargo build && cargo run -- serve")
        };

        let prompt = previewed(
            "Read the next-task skill.\n",
            &[described, preview("Serve the docs", "mdbook serve docs")],
            "/bin/sh",
            true,
        );

        assert!(
            prompt.contains(
                "# The previews standing\n\n\
                 **Build and test**\n\n    cargo build && cargo run -- serve\n\n\
                 Builds the server and starts it on port 8422.\n\nOpen `localhost:8422`.\n\n\
                 **Serve the docs**\n\n    mdbook serve docs\n\n\
                 Suggest one again under its title when its command changes, and retire \
                 one that no longer runs.\n\n"
            ),
            "{prompt:?}"
        );
    }

    /// With none standing the heading is still there, over the cue to suggest
    /// the first — unlike the Memos', the empty heading is the hint.
    #[test]
    fn a_building_prompt_with_no_previews_is_told_to_suggest_one() {
        let prompt = previewed("Read the next-task skill.\n", &[], "/bin/sh", true);

        assert_eq!(
            prompt,
            "Read the next-task skill.\n\n# The previews standing\n\n\
             None stands yet. Suggest one with `verkstead preview` as soon as there is \
             anything to try, whether or not a manual test looks called for, so it is \
             there whenever the human decides one is.\n\n\
             A terminal here runs `sh`, at `/bin/sh`: write a preview's command for \
             that shell. Write one that leaves the shell where it found it — a \
             `--dir` or a `-C` over a `cd` joined by `&&` — since the up arrow \
             replays it as written.\n"
        );
    }

    /// A session that may not suggest one is told nothing of them, with or
    /// without any standing: it would be refused the verb.
    #[test]
    fn a_session_that_may_not_suggest_a_preview_has_no_heading() {
        let prompt = "Read the grilling skill.\n";

        assert_eq!(previewed(prompt, &[], "/bin/sh", false), prompt);
        assert_eq!(
            previewed(
                prompt,
                &[preview("Build and test", "make")],
                "/bin/sh",
                false
            ),
            prompt
        );
    }

    /// Windows PowerShell is named as itself, its file's name not being one a
    /// session would write for.
    #[test]
    fn a_windows_terminal_is_named_windows_powershell() {
        let prompt = previewed("Read the next-task skill.\n", &[], "powershell.exe", true);

        assert!(
            prompt.contains(
                "A terminal here runs Windows PowerShell, at `powershell.exe`: write a \
                 preview's command for that shell."
            ),
            "{prompt:?}"
        );
    }

    /// What a session is told about the companions: where each one is, what it
    /// holds and whether it may be written to, under one heading and under
    /// whatever the prompt already said.
    #[test]
    fn every_companion_is_named_with_its_path_its_branch_and_its_write_status() {
        let prompt = alongside(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            "rate-limiting",
            &[
                companion(
                    "askance",
                    store::CompanionMode::ReadOnly,
                    "",
                    "/var/lib/verkstead/worktrees/askance-main",
                ),
                companion(
                    "tobico-skills",
                    store::CompanionMode::ReadWrite,
                    "",
                    "/var/lib/verkstead/worktrees/tobico-skills-rate-limiting",
                ),
            ],
        );

        assert!(
            prompt.contains("# The Brief this started from"),
            "the work is still what the session is being told about: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("# Companion repositories").count(),
            1,
            "one listing, whatever the prompt was built by: {prompt:?}"
        );
        assert!(
            prompt.contains(&format!(
                "- `askance` at `/var/lib/verkstead/worktrees/askance-main`, \
                 detached at `{COMMIT}`, read-only."
            )),
            "a read-only companion is detached at the commit its base came to, \
             rather than at a branch name that has moved on since: {prompt:?}"
        );
        assert!(
            prompt.contains(
                "- `tobico-skills` at \
                 `/var/lib/verkstead/worktrees/tobico-skills-rate-limiting`, on branch \
                 `rate-limiting`, read-write."
            ),
            "and a read-write one is on the branch cut for it, mirroring the \
             Conversation's: {prompt:?}"
        );
    }

    /// The first session of a Conversation nobody has named is told to name the
    /// branch, under whatever it was already being told.
    #[test]
    fn the_first_session_of_an_unnamed_conversation_is_told_to_name_the_branch() {
        let prompt = naming(
            &grilling(&mounted(), "# Rate limiting\n\nThe API has none.\n"),
            true,
        );

        assert!(
            prompt.contains("# Rate limiting"),
            "the Brief is still what the session is being grilled about: {prompt:?}"
        );
        assert!(
            prompt.contains("# This branch has no name yet"),
            "and under it, the one thing to do first: {prompt:?}"
        );
        assert!(
            prompt.contains("`git branch -m <name>`"),
            "said as the command that does it, in this worktree: {prompt:?}"
        );
        assert!(
            prompt.contains("kebab-case"),
            "and the shape of the name to pick: {prompt:?}"
        );
    }

    /// And it is told to get on with it rather than to come back about it: a
    /// rename is read off the checkout, so there is nobody to ask.
    #[test]
    fn the_naming_instruction_asks_for_nothing_back() {
        let prompt = naming(&implementing(&mounted(), "# Rate limiting\n", None), true);

        assert!(
            prompt.contains("There is nobody to ask and nothing to report"),
            "the rename reports itself: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("# This branch has no name yet").count(),
            1,
            "one instruction, whatever the prompt was built by: {prompt:?}"
        );
    }

    /// And a session on a branch nobody is waiting to see named is told nothing
    /// about it: the human typed the name, or the first session has been and
    /// gone.
    #[test]
    fn a_session_on_a_settled_branch_is_told_nothing_about_naming_it() {
        let built = implementing(
            &mounted(),
            "# Rate limiting\n",
            Some("Use a token bucket.\n"),
        );

        assert_eq!(
            naming(&built, false),
            built,
            "a heading over nothing would tell a session the name was in question",
        );
    }

    fn member(device: &str, name: &str, os: &str) -> store::Member {
        store::Member {
            device: device.to_owned(),
            name: name.to_owned(),
            os: os.to_owned(),
            addresses: vec!["192.168.1.24".to_owned()],
            fingerprint: format!("{device}-print"),
            last_seen: "2026-09-26T00:00:00Z".to_owned(),
            reachable: true,
            renewing_from: None,
            acknowledged: None,
            kept_by: None,
            direct: None,
            version: None,
            install: None,
        }
    }

    fn cluster(members: Vec<(store::Member, bool)>) -> crate::transfers::Cluster {
        crate::transfers::Cluster {
            name: "workstation".to_owned(),
            id: "11111111111111111111111111111111".to_owned(),
            os: "Linux".to_owned(),
            members: members
                .into_iter()
                .map(|(member, permitted)| crate::transfers::Placed { member, permitted })
                .collect(),
        }
    }

    /// A Conversation with devices to move to is told this device, then each
    /// other by name, id and OS — a WSL as the OS it reports — with whether it
    /// is permitted, and when to reach for the call.
    #[test]
    fn a_session_is_told_each_device_it_may_move_to_and_when() {
        let prompt = transferable(
            &implementing(&mounted(), "# Fix the Windows build\n", None),
            Some(&cluster(vec![
                (
                    member("22222222222222222222222222222222", "winvm", "Windows"),
                    true,
                ),
                (
                    member("33333333333333333333333333333333", "winvm", "Linux (WSL)"),
                    true,
                ),
            ])),
        );

        assert!(
            prompt.contains(
                "running on **workstation** (id `11111111111111111111111111111111`), Linux."
            ),
            "{prompt}"
        );
        assert!(
            prompt.contains(
                "- **winvm** (id `22222222222222222222222222222222`), Windows — permitted."
            ),
            "{prompt}"
        );
        assert!(
            prompt.contains(
                "- **winvm** (id `33333333333333333333333333333333`), Linux (WSL) — permitted."
            ),
            "{prompt}"
        );

        let said = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
        for phrase in [
            "verkstead transfer <device>",
            "something this platform cannot do",
            "by its name or its id",
            "ended once the turn is over",
            "pick another device or ask the human",
        ] {
            assert!(said.contains(phrase), "should say {phrase:?}: {said}");
        }
    }

    /// With nothing ticked, the Windows member is still named — not permitted
    /// yet, and that calling for it is a request the human is asked about
    /// (ADR-0029, *Consent stays off by default, and is told*).
    #[test]
    fn a_session_with_nothing_ticked_is_told_every_device_and_how_to_ask() {
        let prompt = transferable(
            &implementing(&mounted(), "# Fix the Windows build\n", None),
            Some(&cluster(vec![(
                member("22222222222222222222222222222222", "winvm", "Windows"),
                false,
            )])),
        );

        assert!(
            prompt.contains(
                "- **winvm** (id `22222222222222222222222222222222`), Windows — not permitted yet."
            ),
            "{prompt}"
        );

        let said = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
        for phrase in [
            "This session is running on **workstation**",
            "not permitted yet, or permitted and not awake, the call is a request",
            "Question Set of its own",
            "carries on here with a note saying the work stays",
        ] {
            assert!(said.contains(phrase), "should say {phrase:?}: {said}");
        }
    }

    /// And one on a Verkstead of one device says nothing about moving at all.
    #[test]
    fn a_session_with_nowhere_to_move_is_told_nothing_about_transfer() {
        let built = implementing(&mounted(), "# Rate limiting\n", None);

        assert_eq!(transferable(&built, None), built);
        assert!(!built.contains("transfer"), "{built}");
    }

    /// A session on a machine whose Smart App Control is enforcing is told that
    /// what it builds will not start, what is still fine, and that the setting
    /// is not its to ask about.
    ///
    /// Which is the thing this feature exists to stop costing a session: the
    /// block is the machine's and reads, by eye, exactly like a build of its own
    /// that came out broken.
    #[test]
    fn a_session_where_app_control_is_enforcing_is_told_what_will_not_start() {
        let prompt = app_controlled(
            &implementing(&mounted(), "# The tray icon\n", None),
            Some(AppControl::Enforcing),
        );

        assert!(
            prompt.contains("# What this machine will not run"),
            "{prompt}"
        );

        let said = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
        for phrase in [
            "Smart App Control is enforcing on this machine",
            "An Application Control policy has blocked this file",
            "takes no allow rule and trusts no certificate added on this machine",
            "building, testing, publishing, packaging and making an installer",
            "leave looking at the running program to the human",
            "theirs to make rather than yours to ask for",
        ] {
            assert!(said.contains(phrase), "should say {phrase:?}: {said}");
        }
    }

    /// And one on a machine where it is evaluating, or off, is told nothing:
    /// evaluation blocks nothing today, and a session spending its context on a
    /// condition that is not there is the cost this would have had.
    #[test]
    fn a_session_is_told_nothing_where_app_control_blocks_nothing() {
        let built = implementing(&mounted(), "# The tray icon\n", None);

        for quiet in [None, Some(AppControl::Evaluation)] {
            assert_eq!(app_controlled(&built, quiet), built, "{quiet:?}");
        }

        assert!(!built.contains("Smart App Control"), "{built}");
    }

    /// The listing says what is there and nothing about what to do with it. What
    /// the work is, is the Brief's to say — a prompt that told a session to go
    /// and use a repository would be Verkstead deciding the work off a
    /// configuration screen.
    #[test]
    fn the_listing_tells_a_session_nothing_about_what_to_do_with_them() {
        let prompt = alongside(
            "",
            "rate-limiting",
            &[companion(
                "askance",
                store::CompanionMode::ReadOnly,
                "",
                "/var/lib/verkstead/worktrees/askance-main",
            )],
        );

        for instructed in [
            "you should",
            "use it",
            "make sure",
            "read the",
            "nix develop",
        ] {
            assert!(
                !prompt.to_lowercase().contains(instructed),
                "the listing is neutral, and {instructed:?} is not: {prompt:?}"
            );
        }
    }

    /// A companion named with a branch of its own is on that branch rather than
    /// on the Conversation's — mirroring is what an empty name means, not what
    /// every name means.
    #[test]
    fn a_companion_with_a_branch_of_its_own_is_listed_on_it() {
        let prompt = alongside(
            "",
            "rate-limiting",
            &[companion(
                "askance",
                store::CompanionMode::ReadWrite,
                "the-typed-one",
                "/var/lib/verkstead/worktrees/askance-the-typed-one",
            )],
        );

        assert!(
            prompt.contains("on branch `the-typed-one`"),
            "a typed branch name stands on its own: {prompt:?}"
        );
    }

    /// Which is most Conversations: one repository is what most work needs, and
    /// a heading over an empty list would tell a session that something had been
    /// configured.
    #[test]
    fn a_conversation_with_no_companions_is_started_on_the_prompt_as_it_stands() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert_eq!(alongside(&prompt, "rate-limiting", &[]), prompt);
    }

    /// A file the human attached, made by hand: the store is where one comes
    /// from, and what the listing is written against is the shape rather than
    /// the query.
    fn attachment(name: &str, bytes: i64) -> store::Attachment {
        store::Attachment {
            id: 7,
            origin: store::Origin::Brief,
            name: name.to_owned(),
            bytes,
            added_at: "2026-09-04T09:15:00.000Z".to_owned(),
        }
    }

    /// Where the Conversation's directory is inside, on the platform the suite
    /// runs prompts against — see [`mounted`], which stands the skills at the
    /// path a bind makes for the same reason.
    fn attachments_inside() -> PathBuf {
        PathBuf::from(crate::attachments::INSIDE)
    }

    /// What a session is told about the attached files: where each one is and
    /// how large it is, under one heading, grouped under what it was attached
    /// to, and under whatever the prompt already said.
    #[test]
    fn every_attached_file_is_named_at_the_path_a_session_opens_it_at() {
        let prompt = attached(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            &[
                attachment("wireframe.png", 1_240_000),
                attachment("rates.csv", 4_096),
            ],
            &[],
            &attachments_inside(),
        );

        assert!(
            prompt.contains("# The Brief this started from"),
            "the work is still what the session is being told about: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("# Attached files").count(),
            1,
            "one listing, whatever the prompt was built by: {prompt:?}"
        );
        assert!(
            prompt.contains("Attached to the Brief:"),
            "grouped under what each of them was attached to: {prompt:?}"
        );
        assert!(
            prompt.contains("- `/verkstead/attachments/wireframe.png`, 1.2 MB."),
            "a file is named at the path the sandbox puts it at: {prompt:?}"
        );
        assert!(
            prompt.contains("- `/verkstead/attachments/rates.csv`, 4.1 kB."),
            "and its size beside it: {prompt:?}"
        );
    }

    /// And a file put on an Answer, which names the Set it was put on and the
    /// Question it answers.
    fn on_an_answer(name: &str, bytes: i64, set: i64, label: &str) -> store::Attachment {
        store::Attachment {
            origin: store::Origin::Answer {
                set,
                label: label.to_owned(),
            },
            ..attachment(name, bytes)
        }
    }

    /// A file put on an Answer is listed under the Set it was put on and the
    /// Question it answers, after the Brief's own group: a label alone says
    /// which of a Set's Questions and nothing about which Set, and a session
    /// reading a Conversation that has been asked all week has both to tell
    /// apart.
    #[test]
    fn an_answers_files_are_listed_under_the_set_and_the_question_they_answer() {
        let prompt = attached(
            "# The work\n",
            &[
                attachment("rates.csv", 4_096),
                on_an_answer("trace.txt", 512, 11, "Q3"),
                on_an_answer("graph.png", 2_048, 11, "Q3"),
                on_an_answer("wording.md", 64, 12, "Q9a"),
            ],
            &[
                (11, "How the limiter counts".to_owned()),
                (12, "The wording of the error".to_owned()),
            ],
            &attachments_inside(),
        );

        let listed = prompt
            .split_once("# Attached files")
            .expect("the files are listed")
            .1;

        assert!(
            listed.contains(
                "Attached to the Brief:\n\n- `/verkstead/attachments/rates.csv`, 4.1 kB.\n"
            ),
            "the Brief's group is still what it was, and comes first: {listed:?}"
        );
        assert!(
            listed.contains(
                "Attached to the Answer to Q3 of \"How the limiter counts\":\n\n\
                 - `/verkstead/attachments/trace.txt`, 512 bytes.\n\
                 - `/verkstead/attachments/graph.png`, 2.0 kB.\n"
            ),
            "an Answer's files are grouped under its Set and its Question, in the \
             order they were attached: {listed:?}"
        );
        assert!(
            listed.contains("Attached to the Answer to Q9a of \"The wording of the error\":"),
            "and a Sub-question's Answer is one like any other: {listed:?}"
        );
    }

    /// A file put at a Set's comment box is listed under the Set's title and no
    /// Question: it answers none.
    #[test]
    fn a_file_on_the_set_as_a_whole_is_listed_under_its_title_alone() {
        let prompt = attached(
            "# The work\n",
            &[store::Attachment {
                origin: store::Origin::Set { set: 11 },
                ..attachment("trace.txt", 512)
            }],
            &[(11, "How the limiter counts".to_owned())],
            &attachments_inside(),
        );

        assert!(
            prompt.contains(
                "Attached to the Question Set \"How the limiter counts\" as a whole:\n\n\
                 - `/verkstead/attachments/trace.txt`, 512 bytes.\n"
            ),
            "{prompt:?}"
        );
    }

    /// A Set nothing says the title of is one whose row has gone from under its
    /// files, which is a record that cannot be true. The label is said on its
    /// own rather than the file being left out of the listing: what the session
    /// needs is the file, and half a heading over it beats none.
    #[test]
    fn a_file_on_a_set_nothing_names_is_still_listed_under_its_question() {
        let prompt = attached(
            "# The work\n",
            &[on_an_answer("trace.txt", 512, 11, "Q3")],
            &[(12, "Another Set entirely".to_owned())],
            &attachments_inside(),
        );

        assert!(
            prompt.contains("Attached to the Answer to Q3:\n"),
            "the Question it answers is what there is to say: {prompt:?}"
        );
        assert!(
            prompt.contains("- `/verkstead/attachments/trace.txt`, 512 bytes."),
            "and the file is listed all the same: {prompt:?}"
        );
    }

    /// An Answer is headed once however the human got round to it.
    ///
    /// A Set is answered a question at a time and in no particular order: one
    /// file on Q3, one on Q9a, and then a second thought about Q3. What that
    /// leaves in the record is one origin's rows with another's between them,
    /// and the listing puts them back together rather than heading the same
    /// Answer twice.
    #[test]
    fn an_answer_returned_to_is_headed_once() {
        let prompt = attached(
            "# The work\n",
            &[
                on_an_answer("trace.txt", 512, 11, "Q3"),
                on_an_answer("wording.md", 64, 11, "Q9a"),
                on_an_answer("graph.png", 2_048, 11, "Q3"),
            ],
            &[(11, "How the limiter counts".to_owned())],
            &attachments_inside(),
        );

        assert_eq!(
            prompt
                .matches("Attached to the Answer to Q3 of \"How the limiter counts\":")
                .count(),
            1,
            "the Answer the human came back to is headed once: {prompt:?}"
        );
        assert!(
            prompt.contains(
                "Attached to the Answer to Q3 of \"How the limiter counts\":\n\n\
                 - `/verkstead/attachments/trace.txt`, 512 bytes.\n\
                 - `/verkstead/attachments/graph.png`, 2.0 kB.\n\
                 \n\
                 Attached to the Answer to Q9a of \"How the limiter counts\":\n\n\
                 - `/verkstead/attachments/wording.md`, 64 bytes.\n"
            ),
            "its files are together and in the order they were attached, and the \
             group it interrupted is still where it was first put on: {prompt:?}"
        );
    }

    /// The section is on every session prompt of the Conversation, whichever
    /// builder made it: a file is attached to the Conversation rather than to a
    /// round of it, and the directory is inside every one of its sandboxes.
    #[test]
    fn the_listing_is_on_a_grillings_prompt_and_a_wrap_ups_alike() {
        for built in [
            grilling(&mounted(), "# Rate limiting\n"),
            reviewing(&mounted(), "# Rate limiting\n", None, None, None),
        ] {
            let prompt = attached(
                &built,
                &[attachment("rates.csv", 4_096)],
                &[],
                &attachments_inside(),
            );

            assert!(
                prompt.contains("- `/verkstead/attachments/rates.csv`, 4.1 kB."),
                "the file is listed whatever the session is for: {prompt:?}"
            );
        }
    }

    /// And it says what is there and nothing about what to do with it. What a
    /// file is for, is the Brief's to say — a prompt that told a session to go
    /// and use one would be Verkstead deciding the work off an upload button.
    #[test]
    fn the_attachments_listing_tells_a_session_nothing_about_what_to_do_with_them() {
        let prompt = attached(
            "",
            &[attachment("wireframe.png", 1_240_000)],
            &[],
            &attachments_inside(),
        );

        for instructed in ["you should", "use it", "make sure", "read the", "open it"] {
            assert!(
                !prompt.to_lowercase().contains(instructed),
                "the listing is neutral, and {instructed:?} is not: {prompt:?}"
            );
        }
    }

    /// Which is most Conversations: a heading over an empty list would tell a
    /// session that something had been handed over.
    #[test]
    fn a_conversation_with_nothing_attached_is_started_on_the_prompt_as_it_stands() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert_eq!(attached(&prompt, &[], &[], &attachments_inside()), prompt);
    }

    /// The MCP servers the Conversation attached, named under a heading of
    /// their own with the one thing a session cannot work out for itself:
    /// what its harness puts in front of their tool names.
    #[test]
    fn every_attached_server_is_named_with_how_its_tools_are_named() {
        let prompt = served(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            &["docs".to_owned(), "tickets".to_owned()],
            store::AgentType::Claude,
        );

        assert!(
            prompt.contains("# The Brief this started from"),
            "the work is still what the session is being told about: {prompt:?}"
        );
        assert_eq!(
            prompt.matches("# MCP servers").count(),
            1,
            "one listing, whatever the prompt was built by: {prompt:?}"
        );
        assert!(
            prompt.contains("`mcp__<server>__<tool>`"),
            "and how Claude names their tools: {prompt:?}"
        );
        assert!(
            prompt.contains("- `docs`\n- `tickets`"),
            "each server named, in the order they were attached: {prompt:?}"
        );
    }

    /// The section is on every session prompt of the Conversation, whichever
    /// builder made it: a server is attached to the Conversation rather than to
    /// a round of it, and every session of it is launched with them.
    #[test]
    fn the_servers_are_on_a_grillings_prompt_and_a_wrap_ups_alike() {
        for built in [
            grilling(&mounted(), "# Rate limiting\n"),
            reviewing(&mounted(), "# Rate limiting\n", None, None, None),
        ] {
            let prompt = served(&built, &["docs".to_owned()], store::AgentType::Claude);

            assert!(
                prompt.contains("- `docs`"),
                "the server is named whatever the session is for: {prompt:?}"
            );
        }
    }

    /// And a Conversation with none attached is the prompt as it stands, which
    /// is most of them: a heading over an empty list would tell a session that
    /// something had been configured.
    #[test]
    fn a_conversation_with_no_servers_is_started_on_the_prompt_as_it_stands() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        for agent in [
            store::AgentType::Claude,
            store::AgentType::Codex,
            store::AgentType::Grok,
            store::AgentType::OpenCode,
        ] {
            assert_eq!(served(&prompt, &[], agent), prompt);
        }
    }

    /// Every harness is launched with them, so every harness is told — each in
    /// the naming its own tools come out under, which is the one thing about
    /// this that is not the same everywhere.
    #[test]
    fn each_harness_is_told_the_naming_its_own_tools_come_out_under() {
        let prompt = next_task(&mounted(), "# Rate limiting\n", None);

        for (agent, naming) in [
            (store::AgentType::Claude, "`mcp__<server>__<tool>`"),
            (store::AgentType::Codex, "`mcp__<server>__<tool>`"),
            (store::AgentType::Grok, "`<server>__<tool>`"),
            (store::AgentType::OpenCode, "`<server>_<tool>`"),
        ] {
            let said = served(&prompt, &["docs".to_owned()], agent);

            assert!(
                said.contains(naming),
                "{agent:?} names its tools {naming}: {said:?}"
            );
            assert!(
                said.contains("- `docs`"),
                "and the server is named whichever harness runs it: {said:?}"
            );
        }
    }

    /// And the three namings are told apart rather than one standing in for
    /// another: `<server>__<tool>` is inside `mcp__<server>__<tool>`, so a
    /// harness given the longer one would pass a test that only looked for the
    /// shorter.
    #[test]
    fn the_shorter_naming_is_not_the_longer_one_read_loosely() {
        let prompt = served("", &["docs".to_owned()], store::AgentType::Grok);

        assert!(
            !prompt.contains("mcp__"),
            "grok's tools carry no `mcp__` in front of them: {prompt:?}"
        );

        let prompt = served("", &["docs".to_owned()], store::AgentType::OpenCode);

        assert!(
            !prompt.contains("__"),
            "and opencode joins the two halves with one underscore: {prompt:?}"
        );
    }

    /// And it says what is there and nothing about what to do with it, as the
    /// two listings above it do: the human attached a server because they had a
    /// use for it, and the Brief is what says what that is.
    #[test]
    fn the_servers_listing_tells_a_session_nothing_about_what_to_do_with_them() {
        let prompt = served("", &["docs".to_owned()], store::AgentType::Claude);

        for instructed in ["you should", "use it", "make sure", "read the", "call it"] {
            assert!(
                !prompt.to_lowercase().contains(instructed),
                "the listing is neutral, and {instructed:?} is not: {prompt:?}"
            );
        }
    }

    /// A launch reading the packs waits for the installed plugins' first
    /// load, and is let through once it has held them — or once it is over
    /// with nothing held, a load that failed being over all the same.
    #[tokio::test]
    async fn the_packs_are_read_once_the_first_load_is_over() {
        let skills = mounted();

        let waiting = tokio::spawn({
            let skills = skills.clone();
            async move { skills.settled().await }
        });
        tokio::task::yield_now().await;
        assert!(!waiting.is_finished(), "nothing has loaded yet");

        skills.holding(Vec::new());
        tokio::time::timeout(std::time::Duration::from_secs(5), waiting)
            .await
            .expect("held, the wait is over")
            .unwrap();

        let failed = mounted();
        failed.settle();
        tokio::time::timeout(std::time::Duration::from_secs(5), failed.settled())
            .await
            .expect("a load over without holding anything is over too");
    }

    /// The Skill Packs a Conversation attached are listed under a heading of
    /// their own, each skill at the path of its `SKILL.md` — and none attached
    /// is the prompt as it stands, as the servers' is.
    #[test]
    fn the_packs_are_listed_with_each_skills_path_and_none_is_no_heading() {
        let prompt = next_task(&mounted(), "# Rate limiting\n", None);

        assert_eq!(packed(&prompt, &[], &mounted()), prompt);

        let said = packed(
            &prompt,
            &[LoadedPack {
                name: "rust-review".to_owned(),
                plugin: "Rust review".to_owned(),
                skills: vec!["reviewing".to_owned(), "linting".to_owned()],
            }],
            &mounted(),
        );

        assert!(said.starts_with(prompt.trim_end()), "{said:?}");
        assert!(said.contains("\n\n# Skill packs\n\n"), "{said:?}");
        assert!(
            said.contains(
                "- `rust-review`\n  \
                 - `rust-review/reviewing`: `/verkstead/skills/rust-review/reviewing/SKILL.md`\n  \
                 - `rust-review/linting`: `/verkstead/skills/rust-review/linting/SKILL.md`"
            ),
            "{said:?}"
        );
        for instructed in ["you should", "use it", "make sure", "read the"] {
            assert!(
                !said.to_lowercase().contains(instructed),
                "the listing is neutral, and {instructed:?} is not: {said:?}"
            );
        }
    }

    /// A size is said in whichever unit keeps it to a few digits, because what
    /// it is for is a session knowing what it will find rather than accounting.
    #[test]
    fn a_files_size_is_said_in_the_unit_that_reads() {
        assert_eq!(sized(0), "0 bytes");
        assert_eq!(sized(1), "1 byte");
        assert_eq!(sized(999), "999 bytes");
        assert_eq!(sized(4_096), "4.1 kB");
        assert_eq!(sized(1_240_000), "1.2 MB");
        assert_eq!(sized(32 * 1024 * 1024), "33.6 MB");
        assert_eq!(sized(2_500_000_000), "2.5 GB");
    }

    /// The workbench shows a commit's message body beside its diff, and nothing
    /// else tells a session to write one — so every skill that commits work has
    /// to say it. One wording across the seven, because seven wordings would be
    /// seven things to keep true and the human reads them as one convention.
    #[test]
    fn every_skill_that_commits_work_asks_for_the_commits_summary() {
        let block = summary_block("verkstead/next-task/SKILL.md");

        for name in [
            "verkstead/implementing/SKILL.md",
            "verkstead/instruction/SKILL.md",
            "verkstead/addressing/SKILL.md",
            "verkstead/reviewing/SKILL.md",
            "verkstead/responding/SKILL.md",
            "verkstead/following-up/SKILL.md",
        ] {
            assert_eq!(
                summary_block(name),
                block,
                "{name} should carry the same block, word for word"
            );
        }
    }

    /// And what the block says, held once: which commits get a summary, when the
    /// diagram is required, what kind of diagram it is, and that it comes after
    /// the prose.
    #[test]
    fn the_summary_block_says_which_commits_and_what_goes_in_one() {
        let block = summary_block("verkstead/next-task/SKILL.md");

        assert!(
            block.contains("delivers work") && block.contains("as its message body"),
            "the body is the summary, and it is the delivering commits that carry one: \
             {block}"
        );
        for bookkeeping in [
            "backlog commit",
            "roadmap commit",
            "the finish commit",
            "ADR",
        ] {
            assert!(
                block.contains(bookkeeping),
                "and {bookkeeping} is bookkeeping, which carries none: {block}"
            );
        }
        assert!(
            block.contains("tick rides along with the code"),
            "a task's commit is still a delivering one, the list's tick and all: {block}"
        );
        assert!(
            block.contains("more than three changed lines"),
            "the diagram is required past a threshold rather than always: {block}"
        );
        assert!(
            block.contains("delta rather than the system"),
            "and it is the delta diagram the retired gates Topic taught: {block}"
        );
        assert!(
            block.contains("Tag each node `new`, `modified`") && block.contains("`removed`"),
            "tagged with what happened to each part, which is what the viewer colours \
             from the diff's own shades: {block}"
        );
        assert!(
            block.contains("Around ten nodes"),
            "and small enough to read on a phone: {block}"
        );
        assert!(
            block.find("The prose first") < block.find("The diagram after it"),
            "the words come first and the picture is checked against them, in the block \
             as in the message: {block}"
        );
    }

    /// Every skill is read by every backend, so none of them names a mechanism
    /// only one agent has, and none of them says which channel the reader's ask
    /// is on.
    ///
    /// Holding a shell command open for hours is Claude Code's own trick and
    /// false of a backend whose shell tool yields after seconds — and *the ask
    /// blocks* is that same trick asserted rather than described. A skill saying
    /// it reaches a session whose `verkstead ask` returns at once, told by the
    /// document its own prompt names that it will not: two instructions about
    /// the one thing it has to get right, disagreeing.
    ///
    /// So what a skill keeps saying is what is true of all of them — that the
    /// human answers in their own time, that waiting is the ask working, and
    /// that `verkstead guide` says how one is run here. The Guide is tailored to
    /// the backend reading it (ADR-0011), which is where the answer can be the
    /// reader's own; a skill is one document for every backend, mounted at one
    /// neutral path with no fork per type, so it is the one place the answer
    /// cannot live.
    #[test]
    fn no_skill_says_how_to_hold_an_ask_open() {
        for name in Bundled::iter() {
            let text = flowed(&name);

            for said in [
                "background command",
                "blocking ask",
                "blocks until",
                "blocks for hours",
            ] {
                assert!(
                    !text.contains(said),
                    "{name} says {said:?}, which is one agent's way of waiting \
                     stated as every agent's — the Guide says it instead, and \
                     says it per backend:\n{text}"
                );
            }

            if !text.contains("verkstead ask") {
                continue;
            }

            assert!(
                text.contains("may be hours"),
                "{name} asks, so it says the answers may be hours away:\n{text}"
            );
            assert!(
                text.contains("Waiting is the ask working rather than the ask failing")
                    || text.contains("Waiting is this working rather than this failing"),
                "and that waiting is the ask working rather than the ask failing:\n{text}"
            );
            assert!(
                text.contains("verkstead guide"),
                "and sends the session to the Guide, which says how to run one \
                 on the backend reading it:\n{text}"
            );
        }
    }

    /// And the repository a session works in says what it says about itself in
    /// a file whichever agent is reading — so a skill that sends the session to
    /// read it names both spellings rather than only the one Claude answers to.
    #[test]
    fn every_skill_that_reads_the_repositorys_own_instructions_names_both_files() {
        for name in Bundled::iter() {
            let text = flowed(&name);

            if !text.contains("CLAUDE.md") {
                continue;
            }

            assert!(
                text.contains("`CLAUDE.md` or `AGENTS.md`"),
                "{name} points at the repository's own instructions, which are one \
                 file or the other:\n{text}"
            );
        }
    }

    /// The skills that only keep the books are left alone: a plan, a roadmap or
    /// a stage's backlog is not work delivered, and a summary over one would be
    /// a diagram of a file that was written rather than of a change.
    #[test]
    fn the_bookkeeping_skills_ask_for_no_summary() {
        for name in [
            "verkstead/breaking-down/SKILL.md",
            "verkstead/staging/SKILL.md",
            "verkstead/next-stage/SKILL.md",
        ] {
            let text = skill(name);

            assert!(
                !text.contains(SUMMARY_BLOCK),
                "{name} commits bookkeeping, which carries no summary:\n{text}"
            );
        }
    }

    /// And the one bookkeeping commit inside a working skill stays subject-only
    /// for the same reason: taking the list away delivers nothing.
    #[test]
    fn the_next_task_forks_finish_commit_stays_subject_only() {
        let next_task = skill("verkstead/next-task/SKILL.md");

        assert!(
            next_task.contains(r#"git commit -m "chore: finish <feature-name>""#),
            "the finish is a subject and nothing under it: {next_task}"
        );
    }

    /// Installing is what puts them where a sandbox can bind them.
    ///
    /// Asked of the platform whose two paths are the ones the bundled text is
    /// written with, rather than of whichever machine is running this: what is
    /// being checked is that a skill arrives whole, and on either of the other
    /// two the same file arrives with those paths rewritten — see [`said_at`],
    /// which is what [`Skills::installed`] takes a platform for.
    #[test]
    fn the_skills_are_written_out_under_the_data_directory() {
        let state = tempfile::tempdir().unwrap();

        let skills =
            Skills::installed(Platform::Linux, state.path()).expect("this binary carries skills");

        assert_eq!(skills.path(), state.path().join("skills"));
        assert_eq!(
            std::fs::read_to_string(skills.path().join("verkstead/grilling/SKILL.md")).unwrap(),
            skill("verkstead/grilling/SKILL.md"),
            "what is installed is what the binary carries"
        );
    }

    /// A skill this binary does not ship is not one a session should find,
    /// however many earlier binaries left it there.
    #[test]
    fn what_an_earlier_install_left_behind_does_not_survive() {
        let state = tempfile::tempdir().unwrap();
        let stale = state.path().join("skills/verkstead/withdrawn");
        let stray = state.path().join("skills/stray.md");

        std::fs::create_dir_all(&stale).unwrap();
        std::fs::write(stale.join("SKILL.md"), "# gone\n").unwrap();
        std::fs::write(&stray, "# gone\n").unwrap();

        Skills::installed(Platform::HERE, state.path()).expect("this binary carries skills");

        assert!(
            !stale.exists(),
            "a withdrawn skill is still installed: {}",
            stale.display()
        );
        assert!(
            !stray.exists(),
            "and so is a file nothing installed: {}",
            stray.display()
        );
    }

    /// The skills are one pack, and the directory holds a directory per pack:
    /// a skill is where its `<pack>/<skill>` name says, and not where it was
    /// before it had a pack.
    #[test]
    fn the_bundled_skills_are_installed_as_the_verkstead_pack() {
        let state = tempfile::tempdir().unwrap();
        let skills =
            Skills::installed(Platform::HERE, state.path()).expect("this binary carries skills");

        let packs: Vec<_> = std::fs::read_dir(skills.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();

        assert_eq!(packs, ["verkstead"], "one directory per pack");
        assert!(skills.path().join("verkstead/grilling/SKILL.md").is_file());
        assert!(
            !skills.path().join("grilling").exists(),
            "a skill named without its pack is not there"
        );
        assert_eq!(
            skills.named(GRILLING),
            crate::sandbox::under(skills.inside(), "verkstead/grilling/SKILL.md")
                .display()
                .to_string(),
        );
    }

    /// The note a carried conversation is primed with names the two directories a
    /// landing moves and nothing else: the Worktree, and the attached files.
    ///
    /// A resumed session is the one session that never gets the ordinary
    /// listing — see [`attached`] — so the path it is carrying for those files is
    /// the sending machine's, made of that machine's Data Directory and that
    /// machine's id for the Conversation.
    #[test]
    fn the_move_note_names_where_the_attached_files_are_now() {
        let note = moved(
            "askance",
            Path::new("/var/lib/verkstead/worktrees/verkstead-rate-limiting"),
            Some(Path::new("/state/attachments/41")),
            &[],
        );

        assert!(
            note.contains("askance"),
            "the machine the work runs on now: {note:?}",
        );
        assert!(
            note.contains("/var/lib/verkstead/worktrees/verkstead-rate-limiting"),
            "and the Worktree at a path of its own: {note:?}",
        );
        assert!(
            note.contains("/state/attachments/41"),
            "and the attached files at one: {note:?}",
        );
    }

    /// And a Conversation with nothing attached is told nothing about
    /// attachments, which is what its ordinary prompt would have said too.
    ///
    /// The note is what a session cannot know rather than everything that is
    /// true, and a heading over no files is a session told something had been
    /// configured.
    #[test]
    fn the_move_note_says_nothing_about_files_a_conversation_has_none_of() {
        let note = moved(
            "askance",
            Path::new("/var/lib/verkstead/worktrees/verkstead-rate-limiting"),
            None,
            &[],
        );

        assert!(
            !note.to_lowercase().contains("attach"),
            "nothing is said about attachments: {note:?}",
        );
    }

    /// One branch of a chain, as the runner reads it off the record.
    fn link(stage: Option<&str>, branch: &str) -> Link {
        Link {
            stage: stage.map(str::to_owned),
            branch: branch.to_owned(),
        }
    }

    /// The finish of a stage is told what the chain is, bottom to top, and the
    /// one thing the chain is told for: the rebase comes before the push.
    ///
    /// The chain is the server's to say — it recorded which stages joined and in
    /// what order, and no agent could read that off a branch — and the rebase is
    /// the session's to do, `gh stack` being a session's to run and never the
    /// server's.
    #[test]
    fn the_finish_of_a_stage_is_told_the_chain_it_joins_bottom_to_top() {
        let prompt = joining(
            &next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None),
            &[
                link(None, "rate-limiting"),
                link(Some("01"), "roadmaps/rate-limiting/01-the-counter"),
                link(Some("02"), "roadmaps/rate-limiting/02-the-window"),
            ],
        );

        assert!(
            prompt.contains("# The Brief this started from"),
            "the work is still what the session is being told about: {prompt:?}"
        );

        let chain = prompt
            .split_once("# The chain this stage joins")
            .expect("the chain is a section of its own")
            .1;

        let counter = chain
            .find("`roadmaps/rate-limiting/01-the-counter`")
            .expect("the stage below is named");
        let window = chain
            .find("`roadmaps/rate-limiting/02-the-window`")
            .expect("and so is the one above it");

        assert!(
            chain.find("`rate-limiting`").expect("and the foot") < counter && counter < window,
            "bottom to top, which is the order it is rebased through: {chain:?}"
        );
        assert!(
            chain.contains("stage 01") && chain.contains("stage 02"),
            "each named as the stage of the roadmap it is: {chain:?}"
        );
        assert!(
            chain.contains("cut from"),
            "and the foot as the branch this one came off: {chain:?}"
        );
    }

    /// The rebase comes before the push, it is onto the top of the chain, and
    /// the pull request opens against the same branch.
    ///
    /// Which is the whole instruction. How it is done is the target
    /// repository's own block, and where that records no stacking mechanism the
    /// rebase happens all the same — it is Verkstead's rather than the block's.
    #[test]
    fn the_finish_is_told_the_rebase_comes_before_the_push() {
        let prompt = joining(
            &next_task(&mounted(), "# Rate limiting\n", None),
            &[link(Some("01"), "roadmaps/rate-limiting/01-the-counter")],
        );

        assert!(
            prompt.contains(
                "**rebase this branch onto `roadmaps/rate-limiting/01-the-counter` before \
                 anything is pushed**"
            ),
            "the rebase is before the push, and onto the top: {prompt:?}"
        );
        assert!(
            prompt
                .contains("open the pull request against `roadmaps/rate-limiting/01-the-counter`"),
            "and the stage below it in the chain is what it opens against: {prompt:?}"
        );
        assert!(
            prompt.contains("docs/agents/git-workflow.md"),
            "how it is done is the target repository's own: {prompt:?}"
        );
        assert!(
            prompt.contains("records no stacking mechanism"),
            "and one that records nothing gets the rebase anyway: {prompt:?}"
        );
        assert!(
            prompt.contains("never force-pushed once its own pull request is open"),
            "rebased once, before anybody is reading one: {prompt:?}"
        );
        assert!(
            prompt.contains("is a rebase that moves nothing"),
            "and a branch already on the top is the ordinary case: {prompt:?}"
        );
    }

    /// A task session carries none of it, and neither does the finish of
    /// anything that joins no chain.
    ///
    /// The one thing the finish of a stage is told that a task session is not.
    /// A heading over an empty chain would tell a session there was one to join.
    #[test]
    fn a_session_with_no_chain_to_join_is_started_on_the_prompt_as_it_stands() {
        let prompt = next_task(&mounted(), "# Rate limiting\n\nThe API has none.\n", None);

        assert_eq!(joining(&prompt, &[]), prompt);
    }

    /// **The note a cut-off session comes back to says that it stopped and not
    /// who stopped it**, which is the same rule as saying nothing about why.
    ///
    /// Verkstead ended some of them — a sign-out, a Force stop, an account out
    /// of window, a stall — and ended neither of the two this occasion is most
    /// for: a harness that crashed or exited badly mid-turn, and a restart, a
    /// kill or a shutdown that took the process with it. Nothing here knows
    /// which, so the sentence claims neither.
    #[test]
    fn the_cut_off_note_says_the_session_stopped_and_not_who_stopped_it() {
        let note = cut_off(None, &[]);

        assert!(
            note.contains("The session that was running here stopped part way through its step"),
            "the stop is the whole of what it says happened: {note:?}",
        );
        assert!(
            !note.contains("Verkstead stopped"),
            "and nobody is named as having stopped it, a crash and a kill being \
             nobody's act: {note:?}",
        );
        assert!(
            !note.contains("Question Set") && !note.contains("verkstead answers"),
            "and a session that was idling on nothing is told nothing about \
             Sets: {note:?}",
        );
        assert!(
            !note.contains("memory"),
            "and a cut-off that was not a memory kill says nothing about one: {note:?}",
        );
    }

    /// **And the one cut-off that is told why is the memory kill**, with the
    /// ceiling it passed in the figure the device's own documents use (ADR-0032,
    /// amending ADR-0030).
    ///
    /// The sentence sits beside the one above rather than instead of it: nothing
    /// about the work changed, so the agent still needs to know it is the
    /// session it was — and it needs to know that the thing it is mid-turn in is
    /// what killed it, or it runs the same thing again.
    #[test]
    fn a_memory_kill_is_the_one_cut_off_whose_note_says_why() {
        let note = cut_off(Some(8 * 1024 * 1024 * 1024), &[]);

        assert!(
            note.contains("The session that was running here stopped part way through its step"),
            "it is still the cut-off's own note: {note:?}",
        );
        assert!(
            note.contains("passed this device's memory ceiling of 8 GB"),
            "with the ceiling named in the figure everything written about it \
             uses: {note:?}",
        );
        assert!(
            note.contains("rather than again as it was."),
            "and what to do about it, which is the whole reason this one is \
             told: {note:?}",
        );
    }

    /// And the Sets it was idling on are named under the ids it asked them
    /// under, with the line that fetches the Answers the dead wait was holding.
    #[test]
    fn the_cut_off_note_names_the_sets_it_was_idling_on_once_each() {
        let note = cut_off(None, &[7, 9]);

        assert!(
            note.contains("Set 7 is still open: `verkstead answers 7`")
                && note.contains("Set 9 is still open: `verkstead answers 9`"),
            "each under the one id it has, nothing having moved and so nothing \
             having been renumbered: {note:?}",
        );
    }
}

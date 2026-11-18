//! OpenCode.

use std::path::{Path, PathBuf};

use super::{Harness, Line, Resume, SignedOut};
use crate::platform::Platform;
use crate::store;

/// The program an OpenCode session is run as.
pub(crate) const BINARY: &str = "opencode";

/// What opencode has on its Screen while it is working, and nothing of what it
/// has there when it is waiting for a human — see [`crate::sessions::Signature::AtWork`].
///
/// Read off opencode 1.18.25 driven on a hundred-column terminal rather than
/// guessed at, and it comes out where the two before it came out: the frame
/// opencode leaves when its turn is over and the frame it draws mid-turn are
/// the same screen but for the status bar at its foot. Mid-turn that bar is a
/// progress dial and this label — `⬝⬝⬝⬝⬝■■■  esc interrupt` — and at rest it is
/// the project's path instead. The composer above it, the `Build auto ·
/// <model>` label on its border and the `tab agents` and `ctrl+p commands`
/// hints beside this one stand in both, so none of them says whether the
/// session has stopped. Across two turns of one session sampled once a second —
/// a tool call and then a streamed reply, twice — the label was in every
/// working frame and in none of the resting ones.
///
/// The label rather than the dial in front of it, which goes and comes with it:
/// the dial's cells fill and empty every frame where this does not move, and a
/// keybinding label is a harder thing to find by accident in what the session
/// printed than a run of block characters is.
///
/// Two words where codex's is three — opencode writes `esc interrupt` where
/// codex writes `esc to interrupt` — so neither backend's constant reads the
/// other's frame, which is what the tests on this reading turn on.
///
/// **And it is the same label in either interface opencode offers.** The
/// minimal one — `--mini`, which is what draws inline rather than taking the
/// alternate screen — puts it in a status bar of its own, and it goes there
/// when the turn is over exactly as it goes here. So the reading does not turn
/// on which of the two a session was started in, whatever a later stage
/// decides about the Capture (ADR-0011).
///
/// Named for the same reason [`super::codex::AT_WORK`] is, and it is the same bargain
/// the usage-limit phrase makes: the wording is opencode's and it will move,
/// and moving it costs one edit here.
const AT_WORK: &str = "esc interrupt";

/// OpenCode.
pub(crate) struct OpenCode;

impl Harness for OpenCode {
    fn binary(&self) -> &str {
        BINARY
    }

    fn named(&self) -> &str {
        "OpenCode"
    }

    /// **opencode has no such flag and takes the alternate screen**, which is a
    /// finding rather than an oversight (ADR-0011): its Screen reads either way,
    /// since the screen model tracks which buffer is in front, and what its Capture
    /// then replays to is the farewell banner opencode leaves on the ordinary
    /// buffer as it exits rather than anything the session did. The record this
    /// backend is read back from is its session store, which is what the Timeline
    /// draws from. `--mini` — the minimal interface, which draws inline and carries
    /// the same at-work label — is what to reach for the day the Capture has to be
    /// that record instead.
    ///
    /// **OpenCode's is the shortest line here, and it carries no model at all.**
    /// The Brief under `--prompt`, `--auto` for the approvals, where the other
    /// backends' bypasses sit, and `--standalone` in front of it. `--prompt`
    /// submits rather than only prefilling (measured on 2.3.0, which answered
    /// the Brief with nothing typed at the terminal), so nothing is typed in to
    /// start the session working. It has no sandbox of its own to switch off,
    /// and it takes no session id at launch: `--session` means *continue this
    /// one, or create it if it does not exist*, so a fresh name would be a
    /// session opencode opened under a name Verkstead cannot find its store row
    /// by — which is why its log is found rather than named, as codex's is.
    /// Everything else about the account is in the directories the Profile
    /// named — see [`crate::sandbox`].
    ///
    /// **`--standalone` is what keeps a sandboxed session whole in itself.**
    /// opencode 2 talks to a background service by default — one process per
    /// machine, outside any sandbox, holding every session's state — so a
    /// session left to the default would be reaching through the boundary for
    /// the thing the boundary is around. The flag runs a private server inside
    /// the session instead: opencode 2.3.0's own help, *run with a private
    /// server instead of the background service*. Every launch gets it, opening
    /// or resuming. Read off that release and driven under a pseudo-terminal,
    /// which took the line whole and started the TUI on it.
    ///
    /// **And the model is not on this line because 2.x will not take one** — see
    /// [`Line::model`], which is where that is said.
    ///
    /// **And that same flag is its resume**, the shortest line here staying the
    /// shortest: `--session <session-id>` where the name a session that took one
    /// would have gone, the prompt under its own flag exactly where it already is,
    /// and the model and the approvals unchanged. Nothing is added and nothing comes
    /// off — opencode has no equivalent of codex's question about which directory to
    /// resume in, because it does not ask: it resumes in the directory the session's
    /// own row records, which is why that row is what has to be put right. `--fork`
    /// beside the flag is what would make it a conversation branched rather than
    /// carried on, and it is never passed (opencode 1.18.31's own help, and driven to
    /// prove the rest of this).
    ///
    /// **Its id is the store's own, as Codex's is.** opencode names no session on the
    /// line, so what goes after the flag is the id the row in its store turned out to
    /// be under — read as the records reader finds that row and written onto the
    /// record there, which is what leaves a device that never ran the session able to
    /// resume it. See [`crate::transcript::found_in_the_store`].
    ///
    /// **And its store is the one that has to be written into rather than moved
    /// about.** opencode keeps a row per session in one database and the memory sync
    /// carries the file whole, so the row of a carried session lands still recording
    /// the *sending* device's Worktree — and a resume against it would open in a
    /// directory this machine has not got, the row's own directory being where
    /// opencode resumes. So that one column is brought onto this device's Worktree
    /// before the line is built at all, and a store this build cannot write leaves
    /// the row alone and falls through to Verkstead's own Resume. See
    /// [`crate::records::carried`].
    fn line(&self, _worktree: Option<&Path>, _companions: &[PathBuf]) -> Line {
        Line {
            model: None,
            prompt: Some("--prompt".to_owned()),
            names_the_session: false,
            resume: Some(Resume::Flag("--session".to_owned())),
            tail: vec!["--standalone".to_owned(), "--auto".to_owned()],
        }
    }

    fn at_work(&self) -> Option<&str> {
        Some(AT_WORK)
    }

    /// None. It retries a provider's limit internally before anything reaches
    /// the screen (ADR-0011), so nobody has watched one surface and there is no
    /// wording to be read against — which leaves such a stop landing as the
    /// ordinary stall it would have been anyway.
    fn exhausted(&self) -> Option<&str> {
        None
    }

    /// None: Verkstead cannot run an OpenCode login.
    fn signed_out(&self) -> Option<SignedOut<'_>> {
        None
    }

    fn channel(&self) -> store::Channel {
        store::Channel::Blocking
    }

    /// `<server>_<tool>`, the two joined by one underscore, read off OpenCode
    /// 1.18.31.
    fn tools_named(&self) -> &str {
        "<server>_<tool>"
    }

    /// Where its store goes, because opencode names the file after the release
    /// channel the install came from and the reader that follows a Transcript
    /// opens the path this chose.
    ///
    /// **And not how long its shell tool holds a command.** The 1.x line took
    /// `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS`, which raised the default
    /// under a session that ignored its Guide and is what a blocking ask there
    /// stood on. opencode 2 honours no such variable: with it set to a day,
    /// 2.4.2 still killed a shell call at exactly 120 s, and 2.3.0's binary does
    /// not carry the name at all — what is left of the spelling in there is the
    /// passthrough list for Claude Code's own `BASH_DEFAULT_TIMEOUT_MS`. No
    /// config key replaces it either; the 2.3.0 schema's only timeouts are MCP's
    /// and a provider's. So what stands under a blocking ask here is the Guide's
    /// instruction alone — pass a timeout, which 2.x does honour, see the CLI's
    /// `running-opencode.md` — and the loss is taken in ADR-0011's amendment.
    /// The sandbox suite asserts that variable is *unset*, so one put back by
    /// habit fails a test.
    fn environment(&self, _platform: Platform) -> Vec<(&str, &str)> {
        vec![(
            crate::sandbox::OPENCODE_DB,
            crate::sandbox::OPENCODE_DB_FILE,
        )]
    }

    fn written_in_worktree(&self) -> Option<&str> {
        None
    }
}

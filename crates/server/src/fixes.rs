//! What the host does for a **fix session** beyond launching it: telling it what
//! the ones before it came to, carrying one the kernel killed on, and giving
//! back the go it was counted as.
//!
//! **A fix session starts from nothing**, and the one after it used to start
//! from nothing as well: the same prompt, the same check, and no word of what
//! had just been tried in the same Worktree. So the second of them worked the
//! failure out again, reached the same answer, and went the way the first had —
//! with whatever the first left uncommitted sitting unexplained in front of it.
//! What each of them is told now is how the last few ended and what they last
//! said, and to look at what they left before starting over. See
//! [`crate::skills::tried`].
//!
//! **And one killed for its memory is carried on** (ADR-0032), where the launch
//! after it is about the very same feedback. That is the session that found the
//! cause, wrote the fix and went over the ceiling running the suite to prove
//! it: resumed, it knows all of that, and the note it is carried on with names
//! the ceiling it passed. The same feedback is read off a digest of the prompt,
//! which names each check and its run — so a push, or a run started again since,
//! is different feedback, and gets a session of its own that is told about this
//! one instead.
//!
//! **Its go is given back**, because the kernel ending a session is not a fix
//! that did not work. What stops a run of them is the memory kills' own brake,
//! which says what happened — see [`crate::memory_kills`].

use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::AppState;
use crate::store;

/// The skill a fix or a resolution session runs inside, as the Wrap-up names it.
pub(crate) const ADDRESSING: &str = "verkstead/addressing";

/// How many of the sessions before it a fix session is told about.
///
/// Three, being enough to show that something keeps going the same way. Each of
/// them carries the tail of what it said, and a prompt that grew with every go
/// would bury the feedback it is there for.
const TOLD_ABOUT: usize = 3;

/// One go a session was counted as, to be given back where it never had it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Counted {
    /// At a check, on the pull request it is red on.
    Check {
        repo_id: i64,
        number: i64,
        check: String,
    },
    /// At a repository's conflicts.
    Conflict { repo_id: i64 },
}

/// One earlier fix session, as the next one is told about it.
pub(crate) struct Tried {
    /// How it ended, where that was written down.
    pub(crate) ended: Option<store::Ended>,

    /// The tail of what it said, which is where what it tried is written down.
    pub(crate) said: String,
}

/// A fix session about to be launched: what it is told about the ones before it,
/// and what is written down once it is there.
pub(crate) struct Dispatching {
    repo_id: i64,
    told: String,
    tried: Vec<Tried>,
}

impl Dispatching {
    /// `prompt` with what the earlier sessions came to under it.
    pub(crate) fn under(&self, prompt: &str) -> String {
        crate::skills::tried(prompt, &self.tried)
    }

    /// Write down that the session printing into `event_id` is this fix. Best
    /// effort: what a failure costs is the next one being told less.
    pub(crate) async fn recorded(&self, pool: &SqlitePool, event_id: i64) {
        if let Err(error) =
            store::record_fix_session(pool, event_id, self.repo_id, &self.told).await
        {
            tracing::error!(error = ?error, event_id, "recording what a fix session was sent at failed, so the next one is not told about it");
        }
    }
}

/// Ready the launch of a fix or a resolution session told `told`, in the Repo
/// named `for_repo` or the Conversation's own: read what the sessions before it
/// there came to, and where the last session this Conversation had was one of
/// them, on this same feedback, and killed for its memory, have the launch carry
/// it on.
pub(crate) async fn dispatching(
    state: &AppState,
    conversation_id: i64,
    conversation: &store::Conversation,
    for_repo: Option<&str>,
    told: &str,
) -> Dispatching {
    let repo_id = conversation
        .companions
        .iter()
        .map(|companion| &companion.repo)
        .find(|repo| for_repo == Some(repo.name.as_str()) && repo.name != conversation.repo.name)
        .unwrap_or(&conversation.repo)
        .id;

    let told = digest(told);

    let before = match store::fix_sessions(&state.pool, conversation_id, repo_id, TOLD_ABOUT).await
    {
        Ok(before) => before,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, repo_id, "reading the fix sessions before this one failed, so it is told about none of them");
            Vec::new()
        }
    };

    if before.first().is_some_and(|last| {
        last.newest
            && last.told == told
            && last
                .ended
                .is_some_and(|ended| ended.memory_killed.is_some())
    }) {
        crate::resume::cut_off_at_the_launch(
            state,
            conversation_id,
            crate::runner::Again::AWayBackIn,
        )
        .await;
    }

    let mut tried = Vec::with_capacity(before.len());

    for session in before {
        tried.push(Tried {
            said: crate::stopping::session_tail(
                &state.pool,
                conversation_id,
                Some(session.event_id),
            )
            .await,
            ended: session.ended,
        });
    }

    Dispatching {
        repo_id,
        told,
        tried,
    }
}

/// Give back every go in `counted`, the session it was counted for having been
/// killed for its memory.
pub(crate) async fn given_back(state: &AppState, conversation_id: i64, counted: &[Counted]) {
    for go in counted {
        let given = match go {
            Counted::Check {
                repo_id,
                number,
                check,
            } => {
                store::give_back_fix_attempt(&state.pool, conversation_id, *repo_id, *number, check)
                    .await
            }
            Counted::Conflict { repo_id } => {
                store::give_back_conflict_fix_attempt(&state.pool, conversation_id, *repo_id).await
            }
        };

        if let Err(error) = given {
            tracing::error!(error = ?error, conversation_id, ?go, "giving back the go a killed session was counted as failed, so it stands");
        }
    }
}

/// What tells one piece of feedback from another across a restart.
fn digest(told: &str) -> String {
    format!("{:x}", Sha256::digest(told.as_bytes()))
}

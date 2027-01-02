//! The Done signal: a session saying its work is finished, by running
//! `verkstead done`.
//!
//! Every session Verkstead launches is an interactive agent, which idles when
//! its work is over rather than exiting, so something has to end it. What used
//! to was a guess read from outside — the work on the branch plus a few seconds
//! of quiet — and an agent that waits on something in the background wears
//! exactly that shape while it is still at work. So the agent says it is done,
//! and that is what ends it. See ADR-0018.
//!
//! **The repository is still read, at that moment and only then.** What *done*
//! means is the kind's own reading, unchanged — see [`Evidence`] and
//! [`crate::runner::Landing`] — and what it is for now is the check on a signal
//! rather than the trigger for an ending. A signal the evidence does not bear
//! out is refused, naming what is missing, and the session stays alive to put
//! it right in the same turn.
//!
//! **The signal is a bare verb**, because the server already knows which
//! session is running in the Conversation and what it was sent for: whatever is
//! seeing that session out writes down here what it is waiting for — see
//! [`Signals::expecting`] — and the route reads it back. A session nothing has
//! written anything down for is refused by name: one still grilling with no
//! Direction picked has no artifact to have finished.
//!
//! The ending is the driver's rather than the route's. An accepted signal is
//! remembered against the session, and the driver seeing it out ends it once it
//! is next idle — so the closing words an agent prints after the command reach
//! the Transcript. See [`crate::runner`]'s `see_out`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use tokio::sync::watch;
use verkstead_schema::{ApiError, Direction};

use crate::AppState;
use crate::memos::Building;
use crate::reply::yaml;
use crate::runner::Landing;
use crate::store;

/// What each Conversation's running session is being seen out for, where a
/// driver is seeing one out on the Done signal.
///
/// Cloned into [`crate::AppState`] the way the other registers are, and shared
/// by every clone: what a session was sent for is a fact about the process
/// rather than about any one handler.
#[derive(Clone, Default)]
pub(crate) struct Signals {
    expected: Arc<Mutex<HashMap<i64, Expected>>>,

    /// Which registration is which, so that one taken off the register is only
    /// ever the one that put itself there — see [`Expecting`].
    issued: Arc<AtomicU64>,
}

/// One session's entry: which session, what landed looks like for it, and the
/// word that it signalled and was believed.
struct Expected {
    token: u64,
    event_id: i64,
    evidence: Evidence,
    ends: Ends,

    /// What it was sent for, where that is building and so may leave a Memo —
    /// see [`crate::memos`].
    building: Option<Building>,

    given: watch::Sender<bool>,
}

/// What a session's Done signal is checked against: the kind's own reading of
/// what *done* is, unchanged from when it was the trigger for an ending.
#[derive(Debug, Clone)]
pub(crate) enum Evidence {
    /// A backlog step, the finish, a stage's planning or a grilling's tail after
    /// a pick: `landing` in `worktree` — see [`crate::runner::Landing`].
    Landed { worktree: PathBuf, landing: Landing },

    /// An inline run or an instruction: the Conversation's commits standing past
    /// `already`, where they stood when the session started — see
    /// [`crate::runner::committed_since`]. There is no path to watch for either,
    /// and a commit is the one report an agent cannot half make. An inline run
    /// sent onto a branch already holding its work is the exception, whose
    /// report is the pull request instead — see [`missing`].
    Committed { already: i64 },

    /// A fix session, which has nothing to show. What judges a fix is the check
    /// on GitHub, asked again once the session is over, and a rule that demanded
    /// a commit would leave a fix with nothing to fix unable to end.
    Nothing,

    /// A follow-up, whose end is the human's to say rather than the session's:
    /// the newest round they answered carries the Nothing-else mark — see
    /// [`crate::activities::follow_up_rounds::marked`]. What it commits is
    /// theirs to have asked for, and a round that was a question and an answer
    /// commits nothing at all, so there is nothing on the branch to read
    /// instead.
    NothingElse,

    /// An investigation, which is the same mark read in Investigating's own
    /// window — and two differences the rules here carry.
    ///
    /// **Uncommitted changes do not refuse it.** Finding something out means
    /// writing probes and running them, and the skill's instruction is to commit
    /// none of it: the scratch left behind is the point rather than work stopped
    /// short of, every Set's Diff has already shown it to the human, and the
    /// Worktree goes with the close. This is the one kind that passes the check
    /// by — see [`Evidence::over_scratch`], which is why it stays a step of its
    /// own rather than a check that softens for everybody.
    ///
    /// **And the session ends with its work.** Nothing is ever committed, so
    /// there is nothing to push and no pull request to open, here or in any
    /// companion: every driver that writes this one writes
    /// [`Ends::WithItsWork`] beside it.
    Investigated,
}

impl Evidence {
    /// What a signal of this kind is refused with where the human has not said
    /// there is nothing else — or `None` where what says the work is done is on
    /// the branch rather than in their hands.
    ///
    /// Two kinds are the human's to end and each is refused in its own words: a
    /// follow-up is not over, and an investigation has more to find out. The
    /// mechanism is one and the sentences are two, because an agent acts on the
    /// sentence.
    fn unmarked(&self) -> Option<&'static str> {
        match self {
            Evidence::NothingElse => Some(
                "the human has not said there is nothing else, so this follow-up is not over: \
                 put the next round to them as a Set with `verkstead ask`",
            ),
            Evidence::Investigated => Some(
                "the human has not said there is nothing else, so there is more they want found \
                 out: put the next round to them as a Set with `verkstead ask`",
            ),
            Evidence::Landed { .. } | Evidence::Committed { .. } | Evidence::Nothing => None,
        }
    }

    /// Whether what a session of this kind leaves uncommitted is what it was
    /// sent to do rather than work it stopped short of committing.
    ///
    /// True for an investigation alone — see [`Evidence::Investigated`].
    fn over_scratch(&self) -> bool {
        matches!(self, Evidence::Investigated)
    }
}

/// Whether a session is done with its work alone, or only once its branch is on
/// a pull request as well.
///
/// The second is every session a run ends on: a backlog's finish step, an inline
/// implementation, a roadmap's own session, and the session sent to open the
/// pull request one of those did not. Each commits its work and then pushes and
/// opens the pull request, so each can land everything it was sent for and stop
/// short of the one act that makes the work reviewable. Refused there, that is
/// caught in the same turn rather than by a second session sent afterwards — see
/// [`crate::runner`]'s `to_a_pull_request`, which stays as the net under a
/// session that exits without signalling.
///
/// **Every companion the work committed in, beside the Conversation's own** —
/// see [`uncovered`]. The finish sequence covers each of them in that
/// repository's own words, so each is a pull request that can be stopped short
/// of, and the wrap-up stops the run over one a session later. It is the same
/// reading uncommitted changes are looked for by: what a session may write in
/// is what it is asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ends {
    WithItsWork,
    OnAPullRequest,
}

/// A driver's hold on its entry, for as long as it is seeing the session out.
///
/// A guard rather than a pair of calls, for the reason [`crate::drivers`]'s
/// registration is one: a driver cancelled mid-watch — a later pick superseding
/// the one that armed it, above all — has to take its entry with it, or a
/// signal would be checked against an artifact nobody is waiting for any more.
pub(crate) struct Expecting {
    signals: Signals,
    conversation_id: i64,
    token: u64,
    given: watch::Receiver<bool>,
}

/// Whether a session has given the Done signal, as whoever is waiting on it
/// holds that.
#[derive(Debug, Clone)]
pub(crate) struct Signal {
    given: watch::Receiver<bool>,
}

impl Signals {
    pub(crate) fn new() -> Signals {
        Signals::default()
    }

    /// Write down that the session printing into `event_id` is to be ended on
    /// its Done signal, once `evidence` bears it out — and, where it `ends` on
    /// one, once its branch has a pull request open.
    ///
    /// Replaces whatever the Conversation had written down: one Worktree holds
    /// one session, and the driver seeing it out now is the one that knows what
    /// it was sent for.
    ///
    /// **And a signal already given is carried over**, where what is being
    /// replaced is this very session's entry — one driver taking a session over
    /// from another's watch, which is what [`crate::lending::Lent::wait`] does
    /// when an Activity stops polling and settles down to see its session out.
    /// Having signalled is a fact about the session rather than about whoever
    /// was holding the entry when it did: an agent told *accepted* never says it
    /// again, so an entry that started afresh would be a session waiting for a
    /// second signal nothing will ever send — left running for ever, holding the
    /// Worktree, and spoken to by the rescue for having finished.
    pub(crate) fn expecting(
        &self,
        conversation_id: i64,
        event_id: i64,
        evidence: Evidence,
        ends: Ends,
        building: Option<Building>,
    ) -> Expecting {
        let token = self.issued.fetch_add(1, Ordering::Relaxed);
        let mut register = self.register();

        // The entry it stands in for, and only where that entry is the same
        // session's: a driver written down for the session that is running now
        // has nothing to learn from what the one before it signalled.
        let signalled = register
            .get(&conversation_id)
            .is_some_and(|expected| expected.event_id == event_id && *expected.given.borrow());

        let (given, receiver) = watch::channel(signalled);

        register.insert(
            conversation_id,
            Expected {
                token,
                event_id,
                evidence,
                ends,
                building,
                given,
            },
        );

        drop(register);

        Expecting {
            signals: self.clone(),
            conversation_id,
            token,
            given: receiver,
        }
    }

    fn register(&self) -> std::sync::MutexGuard<'_, HashMap<i64, Expected>> {
        self.expected
            .lock()
            .expect("the done signals register is not poisoned")
    }
}

impl Expecting {
    /// The signal this entry is waiting on, to be handed to whatever waits.
    pub(crate) fn signal(&self) -> Signal {
        Signal {
            given: self.given.clone(),
        }
    }
}

impl Drop for Expecting {
    fn drop(&mut self) {
        let mut register = self.signals.register();

        if register
            .get(&self.conversation_id)
            .is_some_and(|expected| expected.token == self.token)
        {
            register.remove(&self.conversation_id);
        }
    }
}

impl Signal {
    /// Whether the signal has been given and accepted yet.
    pub(crate) fn given(&self) -> bool {
        *self.given.borrow()
    }

    /// Wait until it has been. Never returns where it never is, which is what
    /// makes it an arm of a `select!`.
    pub(crate) async fn arrived(mut self) {
        if self.given.wait_for(|given| *given).await.is_err() {
            // The entry went without the signal ever being given: nothing will
            // give it now, and nothing is waiting for this to say otherwise.
            std::future::pending::<()>().await;
        }
    }
}

/// What the route answers with, either way.
enum Verdict {
    Accepted,
    Refused(String),
}

/// `POST /conversations/{conversation}/api/v1/done` — the session running in
/// this Conversation says its work is finished.
///
/// 200 where the work has landed by its kind's own reading, and the session is
/// ended once it is next idle. 409 otherwise, with the reason in words the agent
/// can act on in the same turn: what is missing, no session here to end, no
/// Direction picked yet, a follow-up or an investigation the human has not said
/// is over, or a session a run ends on whose branch — or whose companion's — has
/// no pull request open. The session is left exactly as it was.
pub(crate) async fn signal(
    State(state): State<AppState>,
    Path(conversation_id): Path<i64>,
) -> Response {
    match verdict(&state, conversation_id).await {
        Verdict::Accepted => {
            tracing::info!(
                conversation_id,
                "a session said it is done and its work bears that out, so it is to be ended"
            );

            (StatusCode::OK, "accepted\n").into_response()
        }
        Verdict::Refused(why) => {
            tracing::info!(
                conversation_id,
                why,
                "a session said it is done and was refused"
            );

            yaml(StatusCode::CONFLICT, &ApiError::new(why))
        }
    }
}

/// Decide a signal: check it against what the session was sent for, and
/// remember it where it holds.
async fn verdict(state: &AppState, conversation_id: i64) -> Verdict {
    let Some(event_id) = state.sessions.writing(conversation_id) else {
        return Verdict::Refused(
            "there is no session running in this Conversation, so there is nothing here to end"
                .to_owned(),
        );
    };

    let Some((token, evidence, ends, _)) = registered(state, conversation_id, event_id).await
    else {
        return Verdict::Refused(unexpected(state, conversation_id).await);
    };

    // Not a gap the session can close by itself, so not said as one: whether
    // there is anything else is the human's, and the move that asks them is a
    // Set. Read inside the window of the state the kind is had in, because a
    // Conversation can have been through more than one of them — see
    // [`Evidence::mark`].
    if let Some(unmarked) = evidence.unmarked()
        && !crate::activities::follow_up_rounds::marked(state, conversation_id).await
    {
        return Verdict::Refused(unmarked.to_owned());
    }

    if let Some(missing) = missing(state, conversation_id, &evidence, ends).await {
        return Verdict::Refused(format!(
            "this session is not done yet: {missing}. Put that right, then run `verkstead done` \
             again"
        ));
    }

    // A step of its own that one kind passes by, rather than a check that
    // softens: an investigation's scratch is what it was sent to write — see
    // [`Evidence::over_scratch`].
    if !evidence.over_scratch()
        && let Some(uncommitted) = uncommitted(state, conversation_id).await
    {
        return Verdict::Refused(uncommitted);
    }

    // After the commit rather than before it, which is the order the work goes
    // in: a pull request is opened on what was committed and pushed. The
    // Conversation's own branch first, and then every companion the work
    // committed in, because the finish sequence covers both.
    if ends == Ends::OnAPullRequest {
        if let Some(unopened) = unopened(state, conversation_id).await {
            return Verdict::Refused(unopened);
        }

        if let Some(uncovered) = uncovered(state, conversation_id).await {
            return Verdict::Refused(uncovered);
        }
    }

    // The same entry the check was made for, rather than whichever is there now:
    // one put there in the meantime is a driver waiting on something else.
    let taken = match state
        .signals
        .register()
        .get(&conversation_id)
        .filter(|expected| expected.token == token)
    {
        Some(expected) => {
            expected.given.send_replace(true);
            true
        }
        None => false,
    };

    if !taken {
        return Verdict::Refused(
            "what this session was sent for changed while the signal was being checked, so run \
             `verkstead done` again"
                .to_owned(),
        );
    }

    abandoned(state, conversation_id, event_id).await;

    // A signal clears a wait: the session has said it is finished, so it is
    // ended once it is next idle by its backend's own reading.
    if let Some(session) = state.sessions.following(conversation_id)
        && session.event_id == event_id
    {
        session.idle.done_waiting();
    }

    Verdict::Accepted
}

/// How long a signal from a running session waits for its driver to write down
/// what it is to be checked against, before it is refused as unexpected.
///
/// A driver writes its entry once the session it launched is running, so there
/// is a moment in which a session is on the register and nothing is waiting on
/// it yet. An agent that signals in that moment is not wrong, and refusing it as
/// a session Verkstead ends by itself would send it off believing that. A few
/// seconds covers the moment on a loaded machine.
const REGISTERING: Duration = Duration::from_secs(5);

/// The entry waiting on the session printing into `event_id`, as its token and
/// what it is checked against — waited for up to [`REGISTERING`].
///
/// Read under the lock and checked outside it: the check is git, and a lock
/// held across a process would hold every other Conversation's signal behind it.
async fn registered(
    state: &AppState,
    conversation_id: i64,
    event_id: i64,
) -> Option<(u64, Evidence, Ends, Option<Building>)> {
    let deadline = Instant::now() + REGISTERING;

    loop {
        let found = state
            .signals
            .register()
            .get(&conversation_id)
            .filter(|expected| expected.event_id == event_id)
            .map(|expected| {
                (
                    expected.token,
                    expected.evidence.clone(),
                    expected.ends,
                    expected.building,
                )
            });

        // Given up on once the session is no longer the one running, too: a
        // session that has ended is not one anything will start waiting on.
        if found.is_some()
            || Instant::now() >= deadline
            || state.sessions.writing(conversation_id) != Some(event_id)
        {
            return found;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

/// What the session printing into `event_id` was sent for, where it may leave a
/// Memo — read off the same entry, waited for the same way, as a Done signal.
///
/// `None` for a session nothing has written down, and for one written down as
/// sent for anything but building.
pub(crate) async fn building(
    state: &AppState,
    conversation_id: i64,
    event_id: i64,
) -> Option<Building> {
    registered(state, conversation_id, event_id)
        .await
        .and_then(|(_, _, _, building)| building)
}

/// What `evidence` is still missing, in words an agent can act on, or `None`
/// where it bears the signal out.
///
/// `ends` matters to one reading. An inline run sent again onto a branch that
/// already holds its work — the one before it built and committed it, and went
/// before the push — has nothing left to commit, and is sent to carry that work
/// to a pull request. What it did is the pull request rather than a commit, so
/// with commits already on the branch its signal is left to that check instead.
/// An instruction ends with its work, and has no pull request to fall back on.
async fn missing(
    state: &AppState,
    conversation_id: i64,
    evidence: &Evidence,
    ends: Ends,
) -> Option<String> {
    match evidence {
        Evidence::Landed { worktree, landing } => crate::runner::missing(worktree, landing).await,
        Evidence::Committed { already } => {
            // Swept first rather than read as the watcher last left it: a
            // session's `verkstead done` usually comes straight after its
            // commit, and the watcher looks at the branch only every few
            // seconds.
            crate::commits::sweep_now(state, conversation_id).await;

            let carried_on = ends == Ends::OnAPullRequest && *already > 0;

            (!carried_on && !crate::runner::committed_since(state, conversation_id, *already).await)
                .then(|| "nothing has been committed since this session began".to_owned())
        }
        // Read in [`verdict`], where their refusals are said in words of their
        // own.
        Evidence::Nothing | Evidence::NothingElse | Evidence::Investigated => None,
    }
}

/// How many uncommitted paths a refusal names before it says how many more
/// there are: enough to act on, few enough that the agent reads to the end.
const NAMED: usize = 10;

/// Why a signal is refused over uncommitted changes, or `None` where every
/// repository the session may write in is clean.
///
/// The repositories are the Diff's — see [`crate::diffs::writable`]: the
/// Worktree, then each read-write companion. A read-only companion is not looked
/// at, because nothing a session did can be in it. Read through
/// [`crate::repos::git`], without optional locks, because the session may be
/// committing at this very moment.
///
/// A repository that will not answer refuses the signal, saying so: the session
/// is alive and can simply signal again, where a signal taken over a Worktree
/// nobody could read would end a session over work nobody saw committed.
async fn uncommitted(state: &AppState, conversation_id: i64) -> Option<String> {
    let conversation = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return None,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "reading a Conversation to check its session's signal failed"
            );
            return Some(
                "Verkstead could not read this Conversation to check for uncommitted changes, \
                 so run `verkstead done` again in a moment"
                    .to_owned(),
            );
        }
    };

    let readings = crate::diffs::writable(&conversation);

    let found = tokio::task::spawn_blocking(move || {
        readings
            .into_iter()
            .filter_map(|reading| {
                let place = if reading.own {
                    "the Worktree".to_owned()
                } else {
                    format!("the companion repo `{}`", reading.repo)
                };

                match changed(&reading.worktree) {
                    Some(paths) if paths.is_empty() => None,
                    Some(paths) => Some(format!(
                        "{place} has uncommitted changes: {}",
                        listed(&paths)
                    )),
                    None => Some(format!(
                        "git would not say whether {place} has uncommitted changes"
                    )),
                }
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_else(|_| vec!["git would not say whether there are uncommitted changes".to_owned()]);

    (!found.is_empty()).then(|| {
        format!(
            "this session is not done yet: {}. Commit those changes or discard them, then run \
             `verkstead done` again",
            found.join("; ")
        )
    })
}

/// Every path git sees as changed in `worktree` — modified, staged, or untracked
/// and not ignored — or `None` where git will not answer.
///
/// Where a change is now rather than both ends of it: a rename is one change, and
/// the path it went to is the one the human has to go and look at. Read through
/// [`crate::diffs::changed`], which is the one parse of `git status` here.
fn changed(worktree: &std::path::Path) -> Option<Vec<String>> {
    Some(
        crate::diffs::changed(worktree)?
            .into_iter()
            .map(|change| change.path)
            .collect(),
    )
}

/// `paths` as a refusal names them: in backticks, cut short after [`NAMED`].
fn listed(paths: &[String]) -> String {
    let mut said = paths
        .iter()
        .take(NAMED)
        .map(|path| format!("`{path}`"))
        .collect::<Vec<_>>()
        .join(", ");

    if paths.len() > NAMED {
        said.push_str(&format!(" and {} more", paths.len() - NAMED));
    }

    said
}

/// Why a signal is refused over a branch with no pull request open, or `None`
/// where it has one — or where GitHub could not be asked.
///
/// Asked the way the runner asks once one of these sessions is over — see
/// [`crate::wrapping::asked`] — in the Conversation's repository and under the
/// name the branch was pushed as, so that in a stack it is this branch's own
/// pull request that is asked about.
///
/// **GitHub out of reach reads as accepted.** No account, no remote, a
/// rate limit or an answer nobody can read: none of them is GitHub saying there
/// is no pull request, and a session is not to be held hostage by somebody
/// else's outage. What comes after the session asks again either way.
async fn unopened(state: &AppState, conversation_id: i64) -> Option<String> {
    let Some((_, branch, found)) = crate::wrapping::asked(state, conversation_id).await else {
        tracing::warn!(
            conversation_id,
            "whether the branch has a pull request could not be checked, so the Done signal is \
             taken without it"
        );
        return None;
    };

    match found {
        Ok(_) => None,
        // A Repo on no Forge has no pull request to open, so the signal is
        // taken as it stands.
        Err(crate::forges::Trouble::NoForge(_)) => None,
        Err(crate::forges::Trouble::NoPullRequest) => Some(format!(
            "this session is not done yet: the branch `{branch}` has no open pull request. Push \
             it and open one the way the repository's own review process says, then run \
             `verkstead done` again"
        )),
        Err(trouble) => {
            tracing::warn!(
                conversation_id,
                branch,
                why = trouble.why(),
                "whether the branch has a pull request could not be checked, so the Done signal \
                 is taken without it"
            );
            None
        }
    }
}

/// Why a signal is refused over a companion repository the work committed in
/// that has no pull request open, or `None` where every one of them has one.
///
/// **The finish sequence covers the companions too**, in each repository's own
/// words, so a session that can stop short of its own pull request can stop
/// short of theirs — and [`crate::wrapping::covering`] stops the run over one, a
/// session later, with the session that could have put it right already gone.
/// That second session is what the signal exists to save, so the same reading is
/// made here: which companions are asked about is
/// [`crate::wrapping::committed_in`]'s, shared with the wrap-up so the two
/// cannot come to disagree about one repository.
///
/// **GitHub out of reach reads as accepted**, exactly as it does for the
/// Conversation's own branch — see [`unopened`] — and so does a reading that
/// fell over: none of them is GitHub saying there is no pull request, and a
/// session is not to be held hostage by somebody else's outage. The wrap-up asks
/// again either way.
async fn uncovered(state: &AppState, conversation_id: i64) -> Option<String> {
    let conversation = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return None,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "reading a Conversation to check its companions' pull requests failed"
            );
            return None;
        }
    };

    let committed = crate::wrapping::committed_in(state, &conversation).await?;
    let mut missing = Vec::new();

    for companion in committed {
        // On no Forge, there is no pull request to hold the signal for.
        if let crate::forges::Matched::Unmatched { .. } =
            crate::forges::of(state, &companion.path).await
        {
            continue;
        }

        let asked = {
            let gh = state.github.as_author(companion.author.as_deref());
            let repo = companion.path.clone();
            let head = companion.head.clone();

            // Off the runtime's threads: a Forge call blocks, and one that goes to
            // the network.
            tokio::task::spawn_blocking(move || gh.pull_request(&repo, &head)).await
        };

        match asked {
            Ok(Ok(_)) => {}
            Ok(Err(crate::forges::Trouble::NoPullRequest)) => missing.push(format!(
                "`{}`, where the branch is `{}`",
                companion.name, companion.head
            )),
            Ok(Err(trouble)) => tracing::warn!(
                conversation_id,
                repo = companion.name,
                branch = companion.branch,
                why = trouble.why(),
                "whether a companion has a pull request could not be checked, so the Done \
                 signal is taken without it"
            ),
            Err(error) => tracing::error!(
                error = ?error,
                conversation_id,
                repo = companion.name,
                "asking the Forge for a companion's pull request failed, so the Done signal is taken \
                 without it"
            ),
        }
    }

    (!missing.is_empty()).then(|| {
        format!(
            "this session is not done yet: the work is committed in {} with no open pull \
             request. Open one in each, the way that repository's own review process says, \
             then run `verkstead done` again",
            missing.join("; ")
        )
    })
}

/// Lock the Sets the session that signalled was idling on, now that nothing will
/// read their Answers.
///
/// Its own, read the way the runner reads them — every Set that landed after the
/// session's Event, one Worktree holding one agent — and the ones it was idling
/// on: a Blocking Ask, and a store-and-nudge one it stood behind. A Deferred Ask
/// is left standing, nothing having ever waited on one, and its Answers reach a
/// later session by design. The locking is [`crate::sets::lock`], the same a
/// relaunched grilling does, so the human sees one kind of locked Set.
async fn abandoned(state: &AppState, conversation_id: i64, event_id: i64) {
    let timeline = match store::timeline(&state.pool, conversation_id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation_id,
                "reading what a session that said it is done left open failed"
            );
            return;
        }
    };

    let since = timeline
        .into_iter()
        .filter(|event| event.id > event_id)
        .collect::<Vec<_>>();

    crate::sets::lock(
        state,
        conversation_id,
        &crate::sets::open(&since, crate::sets::Open::Idled),
        "the session that asked it said it is done",
    )
    .await;
}

/// Why a session nothing is waiting on a signal from was refused.
///
/// A grilling that has not been picked on is the one said by name: it has no
/// artifact to have finished, and the move that gives it one is the human's. A
/// Direction picked a moment ago is the interview's wait not yet moved onto its
/// artifact, and says so — unless it is one the interview does not offer, which
/// it never moves onto, and that is said with what it does offer.
async fn unexpected(state: &AppState, conversation_id: i64) -> String {
    let grilling = crate::processes::interviewing(state, conversation_id).await;

    if !grilling {
        return "Verkstead ends this session by itself once its work is there, so there is \
                nothing for `verkstead done` to say"
            .to_owned();
    }

    let offered = state
        .followers
        .offered(conversation_id)
        .unwrap_or_else(|| Direction::ALL.to_vec());

    match store::picked_direction(&state.pool, conversation_id).await {
        // A Direction the interview does not offer is never taken up, so there
        // is no artifact of it to have finished — which is said, with what is.
        Ok(Some(picked)) if !offered.contains(&picked) => {
            format!(
                "`{}` was picked, but this interview offers only {}, so there is nothing \
                 of it for this session to have finished — propose one of those with \
                 `verkstead ask`",
                picked.word(),
                Direction::listed(&offered),
            )
        }
        Ok(Some(_)) => "the Direction the human picked is still being taken up, so run \
                        `verkstead done` again in a moment"
            .to_owned(),
        _ => "no Direction has been picked yet, so there is nothing for this session to have \
              finished — propose one with `verkstead ask` and write what the human picks"
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(signals: &Signals, event_id: i64) -> Expecting {
        signals.expecting(
            7,
            event_id,
            Evidence::Landed {
                worktree: PathBuf::from("/nowhere"),
                landing: Landing::Ticked(1),
            },
            Ends::WithItsWork,
            Some(Building::Task(1)),
        )
    }

    /// Dropping a hold takes its entry off the register, which is what keeps a
    /// cancelled driver's artifact from being checked against.
    #[test]
    fn a_hold_let_go_of_takes_its_entry_with_it() {
        let signals = Signals::new();

        drop(entry(&signals, 1));

        assert!(signals.register().get(&7).is_none());
    }

    /// And never somebody else's: a driver that replaced it owns the entry now.
    #[test]
    fn a_superseded_hold_leaves_the_entry_that_replaced_it() {
        let signals = Signals::new();

        let first = entry(&signals, 1);
        let _second = entry(&signals, 2);

        drop(first);

        assert_eq!(signals.register().get(&7).map(|e| e.event_id), Some(2));
    }

    /// A long list of uncommitted paths is cut short, saying how many more.
    #[test]
    fn a_long_list_of_changes_is_cut_short_saying_how_many_more() {
        let paths = (1..=13).map(|n| format!("{n}.md")).collect::<Vec<_>>();

        let said = listed(&paths);

        assert!(said.starts_with("`1.md`, `2.md`"), "{said}");
        assert!(said.contains("`10.md`"), "{said}");
        assert!(!said.contains("`11.md`"), "{said}");
        assert!(said.ends_with(" and 3 more"), "{said}");
    }

    /// Git's reading of a Worktree: modified, staged, untracked and renamed each
    /// named once, and an ignored file not at all.
    #[test]
    fn every_kind_of_uncommitted_change_is_read_and_an_ignored_file_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path();
        let run = |args: &[&str]| crate::repos::run(at, args).unwrap();

        run(&["init", "--quiet"]);
        std::fs::write(at.join(".gitignore"), "*.log\n").unwrap();
        std::fs::write(at.join("kept.md"), "kept\n").unwrap();
        std::fs::write(at.join("moved.md"), "moved\n").unwrap();
        run(&["add", "-A"]);
        run(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "--quiet",
            "-m",
            "first",
        ]);

        assert_eq!(changed(at), Some(Vec::new()), "a clean Worktree has none");

        std::fs::write(at.join("kept.md"), "changed\n").unwrap();
        std::fs::write(at.join("staged.md"), "staged\n").unwrap();
        run(&["add", "staged.md"]);
        run(&["mv", "moved.md", "renamed.md"]);
        std::fs::write(at.join("stray.md"), "stray\n").unwrap();
        std::fs::write(at.join("build.log"), "noise\n").unwrap();

        let mut found = changed(at).unwrap();
        found.sort();

        assert_eq!(found, ["kept.md", "renamed.md", "staged.md", "stray.md"]);
    }

    /// A signal given reaches whoever holds a copy of it.
    #[tokio::test]
    async fn a_given_signal_arrives() {
        let signals = Signals::new();
        let hold = entry(&signals, 1);
        let signal = hold.signal();

        assert!(!signal.given());

        signals.register().get(&7).unwrap().given.send_replace(true);

        assert!(signal.given());
        tokio::time::timeout(std::time::Duration::from_secs(1), signal.arrived())
            .await
            .expect("the signal arrives once given");
    }

    /// And goes on being given to the driver that takes the session over.
    ///
    /// An agent runs `verkstead done` once: told *accepted*, it says no more.
    /// So a driver that writes itself down over the entry the signal was taken
    /// against has to be handed it, or it would see out a session that has
    /// already finished by waiting for a second signal nothing will send.
    #[test]
    fn a_signal_given_is_carried_onto_the_entry_that_takes_the_session_over() {
        let signals = Signals::new();

        let watching = entry(&signals, 1);
        signals.register().get(&7).unwrap().given.send_replace(true);

        let taking_over = entry(&signals, 1);
        drop(watching);

        assert!(
            taking_over.signal().given(),
            "the session had said it was done, and the entry says so still",
        );
    }

    /// And never onto the next session's: what the one before it signalled says
    /// nothing about the one running now.
    #[test]
    fn a_signal_given_is_not_carried_onto_another_sessions_entry() {
        let signals = Signals::new();

        let first = entry(&signals, 1);
        signals.register().get(&7).unwrap().given.send_replace(true);

        let second = entry(&signals, 2);
        drop(first);

        assert!(!second.signal().given());
    }
}

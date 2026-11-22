//! Where driving stops, and what the human is told about it.
//!
//! A stop is Verkstead saying *nothing is driving this Conversation any more*.
//! It is two things written together: durable state on the Conversation — see
//! [`store::stop`] — and an ordinary **Notice** on its Timeline saying what
//! stopped, why, and what the evidence was. The state is what the *blocked on
//! you* badge is drawn from and what a restart reads; the Notice is what the
//! human reads.
//!
//! **One stop, however the run stopped.** A session that fell over, checks that
//! would not go green, the human's press, a driver a crash took away, an account
//! out of window — all of them come through here and leave the same record, so
//! everything that reads it asks one question about one thing.
//!
//! The evidence is gathered at the moment the run stopped, because all of it
//! moves on: a Worktree is a directory the human also has, and a session's
//! output belongs to a process that has gone. It goes into the Notice as
//! markdown rather than into columns of its own — a Notice is prose somebody
//! reads on a phone, and what a stop needs to say is a paragraph and two blocks
//! of terminal text.
//!
//! **A stop Verkstead decided on also reaches a phone.** The Notice is what
//! says it in full, and it says it to somebody who is looking; a run that
//! stopped is a run that stays stopped until Resume is pressed, so a stop
//! nobody is told about is one found days late. A stop nobody chose sends
//! nothing, a restart being free to pick that one up unasked — and a stop the
//! human pressed for sends nothing either, they being the one person a
//! notification about it would be telling their own news. See [`Decided`], which
//! is the whole of that rule, and [`crate::push::News`].
//!
//! Nothing here reverts, resets or stashes anything, and nothing here starts
//! anything either. The repository is left exactly as the session left it, and
//! getting going again is Resume's — one press, recomputed from the state the
//! Conversation is in now rather than from what stopped.

use std::path::Path;

use anyhow::Result;
use sqlx::SqlitePool;
use verkstead_schema::Nudge;

use crate::AppState;
use crate::nudge::Nudges;
use crate::repos::git;
use crate::store;

/// Who stopped it, which decides the three things that follow from a stop:
/// whether a restart takes the Conversation up unasked, whether a phone is told,
/// and what it is told.
///
/// The first two are really one question — *is anybody waiting on this?* — asked
/// of the record and of a pocket. Verkstead pulling the brake is waited on by
/// nobody until they are told, so it is pushed and it waits for a press. A stop
/// nobody chose is waited on by nothing at all: the next server up carries the
/// work on. And a stop the human pressed for waits for their press like the
/// first, but tells them nothing, because they are the one person who already
/// knows.
///
/// Borrowed rather than owned, so that this stays the small copied thing every
/// caller passes by value: what an out-of-window stop carries is read off the
/// session that printed it and lives exactly as long as the call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decided<'a> {
    /// Verkstead pulled the brake: a session that fell over, checks that would
    /// not go green, a finish step that left no pull request.
    Verkstead,

    /// Verkstead pulled the brake because the account the run was spending is
    /// out of window — see [`crate::limits`].
    ///
    /// A decision like the one above it and pushed like it, in words of its own:
    /// which account ran out and when it comes back are the two things that
    /// decide whether the human gets up for it.
    OutOfWindow {
        /// What the Agent Profile whose account ran out is called.
        profile: &'a str,

        /// When the window comes back, as the stop shows it — and `None` where
        /// what the session printed said no such thing.
        resets: Option<&'a str>,
    },

    /// Verkstead pulled the brake because the account the run was spending has
    /// signed out — see [`crate::signouts`].
    ///
    /// Pushed like the two above, and recorded with the Profile it is waiting
    /// on, which is what the Notice's Log in press opens and what a login on
    /// that Profile looks for.
    SignedOut {
        /// The Profile, by its uuid.
        id: &'a str,

        /// And what it is called, which is what the push names.
        profile: &'a str,
    },

    /// The human pressed Stop or Force stop.
    Human,

    /// Nobody: a restart or a crash took the driver away.
    Nobody,
}

impl<'a> Decided<'a> {
    /// What the record keeps — see [`store::Decision`], which is the same four
    /// words with the account that ran out folded back into Verkstead's brake:
    /// what a stop *shows* about a window coming back is `resets` below, and
    /// who pulled the brake is Verkstead either way.
    ///
    /// Verkstead and the human are one thing to a restart, both being decisions
    /// and neither a server's to overturn. They are two to the waiting marks,
    /// which is why the record keeps them apart rather than folding them the
    /// way it once did.
    fn decision(self) -> store::Decision {
        match self {
            Self::Verkstead | Self::OutOfWindow { .. } | Self::SignedOut { .. } => {
                store::Decision::Verkstead
            }
            Self::Human => store::Decision::Human,
            Self::Nobody => store::Decision::Circumstance,
        }
    }

    /// What the stop shows about a window coming back, which is an out-of-window
    /// stop's alone.
    fn resets(self) -> Option<&'a str> {
        match self {
            Self::OutOfWindow { resets, .. } => resets,
            Self::Verkstead | Self::SignedOut { .. } | Self::Human | Self::Nobody => None,
        }
    }

    /// And the Profile a login is waiting on, which is a signed-out stop's alone.
    fn signed_out(self) -> Option<&'a str> {
        match self {
            Self::SignedOut { id, .. } => Some(id),
            Self::Verkstead | Self::OutOfWindow { .. } | Self::Human | Self::Nobody => None,
        }
    }

    /// And what the human's devices are told, or `None` where they are told
    /// nothing.
    ///
    /// `stopped` is what ought to have been happening with its first letter up,
    /// so that the phone and the Timeline open with the same words about the
    /// same stop.
    fn told(self, stopped: &str) -> Option<crate::push::News> {
        match self {
            Self::Verkstead => Some(crate::push::News::Stopped {
                stopped: stopped.to_owned(),
            }),
            Self::OutOfWindow { profile, resets } => Some(crate::push::News::OutOfWindow {
                profile: profile.to_owned(),
                resets: resets.map(str::to_owned),
            }),
            Self::SignedOut { profile, .. } => Some(crate::push::News::SignedOut {
                profile: profile.to_owned(),
            }),
            Self::Human | Self::Nobody => None,
        }
    }
}

/// Whether driving has already stopped, which is what nothing may advance past.
///
/// Asked wherever a session is about to be launched — the runner's one launch
/// in turn, which every step of a run goes through, and each of the wrap-up's
/// watchers before it dispatches — so that a Conversation the human has to press
/// Resume on does not quietly get another agent spent on it. The one stop per
/// Conversation makes a second stop impossible; this makes a session behind the
/// first one impossible too.
///
/// A Stop the human pressed while a session was running lands here: this is the
/// next launch it asked to come before, so the stop is written and the launch
/// does not happen — see [`crate::stops::asked`].
///
/// One question about one thing, an account out of window included. A run
/// waiting a window out is stopped on purpose and stopped the same way, so there
/// is nothing extra to ask: launching over one would spend an account that has
/// nothing left to spend, and what says so is the stop on the Conversation.
///
/// Which leaves one thing that is *not* a stop and stops a launch just the same:
/// a Conversation in a state nothing drives. See [`undriven`] — a steer is what
/// puts one there while something is still running, and there is no stop on the
/// far side of that to find.
///
/// A store that will not answer reads as *stopped*, which is the right way round
/// for the one thing this decides: what is on the other side of it is launching
/// an agent, and something that could not tell whether the run had stopped
/// should wait rather than spend an account guessing.
pub(crate) async fn stopped(state: &AppState, conversation_id: i64) -> bool {
    if crate::stops::asked(state, conversation_id).await {
        return true;
    }

    // And the other press that stops a launch without stopping the run: the work
    // is being moved onto another device, so whatever is running is being seen
    // out and nothing is to be started behind it (ADR-0020, *Transfer*). A copy
    // the work has already left is the same answer for a stronger reason —
    // nothing writes to a tombstone. See [`crate::transfers::going`].
    if crate::transfers::going(state, conversation_id).await {
        return true;
    }

    if undriven(state, conversation_id).await {
        return true;
    }

    match store::stopped(&state.pool, conversation_id).await {
        Ok(Some(stopped)) => {
            tracing::info!(
                conversation_id,
                notice = stopped.notice,
                "driving has stopped, so nothing was launched"
            );
            true
        }
        Ok(None) => false,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading whether driving had stopped failed");
            true
        }
    }
}

/// Whether the Conversation is in a state nothing drives, which is the other
/// way there is nothing left to advance.
///
/// Drafting, done and closed: the three the button beside this one refuses on
/// too — see [`crate::resume::resume`] — because nothing was ever supposed to be
/// driving any of them. Ordinarily nothing asks: a run is launched from inside
/// the state it belongs to, and the state does not move underneath it.
///
/// A Steer is what moves it underneath one. The human steers a Conversation into
/// Done while a session is still running, that session is seen out rather than
/// cut off, and what was following it goes to its next launch with the stop
/// already taken away — because the steer took it away, a Conversation Verkstead
/// has finished with being no place for a badge nothing can answer. So *nothing
/// new launches* has to be a fact about where the work now stands rather than a
/// stop somebody remembered to leave behind.
///
/// A store that will not answer reads as *driven*, which is the opposite of how
/// its neighbour reads its failures and right for the same reason: the caller
/// stops on either `true`, and the stop below is the one that has evidence to
/// say so.
pub(crate) async fn undriven(state: &AppState, conversation_id: i64) -> bool {
    let lifecycle = match store::load_conversation(&state.pool, conversation_id).await {
        Ok(Some(conversation)) => conversation.state,
        // Nothing to launch into and nothing to say about it: whatever took the
        // Conversation away has said so already.
        Ok(None) => return true,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading where a Conversation had got to before a launch failed");
            return false;
        }
    };

    if matches!(
        lifecycle,
        store::Lifecycle::Grilling
            | store::Lifecycle::Implementing
            | store::Lifecycle::Wrapping
            | store::Lifecycle::FollowUp
            | store::Lifecycle::Investigating
            | store::Lifecycle::Declared
    ) {
        return false;
    }

    tracing::info!(
        conversation_id,
        state = ?lifecycle,
        "the Conversation is in a state nothing drives, so nothing was launched",
    );

    true
}

/// How much of what git made of the Worktree to keep.
///
/// A session that went wrong mid-refactor can leave hundreds of paths pending,
/// and this is read on a phone. Forty is more than enough to see *what kind of
/// mess* — which is the question the evidence is answering — and what is dropped
/// is said rather than silently cut.
pub(crate) const STATUS_LINES: usize = 40;

/// And how much of what the session last said.
///
/// The tail rather than the whole: what went wrong is at the end, and the whole
/// of it is on the Timeline already as the session's own Event, one row up from
/// this one.
pub(crate) const TAIL_LINES: usize = 40;

/// Stop driving: gather what happened and put the stop and its Notice on the
/// Timeline.
///
/// `what` is what ought to have been happening — "implementing the work" — and
/// `how` is why it is not, in the words the log uses. `writing` is the Timeline
/// Event the last session was printing into, which is where the tail comes
/// from; `None` where there was no session to read.
///
/// The pool and the Nudges rather than the whole of the server, because that is
/// all of it this needs — and because one caller has no more than those: the
/// watcher that recognises an exhausted window runs inside a session's own relay
/// task. See [`crate::limits`].
///
/// The Notice it became, or `None` where nothing was written. Neither way of
/// getting `None` is a failure: a Conversation already stopped has already
/// stopped, and the first Notice is the one that explains it — the sweep looking
/// again a minute later finds the same Conversation standing just as still, and
/// an out-of-window banner is redrawn twice a second for as long as the wait
/// lasts. A Conversation that has gone has nobody left to tell.
///
/// A stop that was written and that Verkstead decided on is also pushed to the
/// human's devices — see [`Decided`], which says which stops those are and in
/// what words. The `None` above is what keeps that to one push per stop: the
/// sweep that finds the same Conversation standing still writes nothing, so
/// there is nothing here to tell anybody about twice.
pub(crate) async fn stop(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    decided: Decided<'_>,
    what: &str,
    how: &str,
    writing: Option<i64>,
) -> Result<Option<i64>> {
    Ok(
        match land(
            pool,
            nudges,
            conversation_id,
            decided,
            what,
            how,
            writing,
            Standing::Whatever,
        )
        .await?
        {
            store::Stopping::Stopped(notice) => Some(notice),
            store::Stopping::Already | store::Stopping::Withdrawn | store::Stopping::Driven => None,
        },
    )
}

/// The same, for the stop the human asked for while a session was still
/// running: written only while they are still asking for it.
///
/// [`store::stop_as_asked`]'s half of the server, and its doc is where the
/// reason lives. What comes back says which of the three happened, because the
/// caller has a decision to make about the one that is new: a request that was
/// withdrawn is not a stop, and the launch it was in front of is one to let
/// through. See [`crate::stops::asked`].
pub(crate) async fn stop_as_asked(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    decided: Decided<'_>,
    what: &str,
    how: &str,
    writing: Option<i64>,
) -> Result<store::Stopping> {
    land(
        pool,
        nudges,
        conversation_id,
        decided,
        what,
        how,
        writing,
        Standing::Asked,
    )
    .await
}

/// The same, for the stall sweep's stop: written only while `driven` still
/// answers that nothing is driving the Conversation.
///
/// [`store::stop_undriven`]'s half of the server, and its doc is where the
/// reason lives: the sweep's verdict is taken before the evidence is gathered,
/// and a Resume pressed while it is being gathered has taken the Conversation
/// up by the time the stop is written.
pub(crate) async fn stall(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    what: &str,
    how: &str,
    writing: Option<i64>,
    driven: &(dyn Fn() -> bool + Sync),
) -> Result<store::Stopping> {
    land(
        pool,
        nudges,
        conversation_id,
        Decided::Nobody,
        what,
        how,
        writing,
        Standing::Undriven(driven),
    )
    .await
}

/// Which of the store's stops [`land`] writes — see [`store::stop_as_asked`]
/// and [`store::stop_undriven`] for the two that stand on something.
#[derive(Clone, Copy)]
enum Standing<'a> {
    Whatever,
    Asked,
    Undriven(&'a (dyn Fn() -> bool + Sync)),
}

/// All three of the above: gather the evidence, write the stop, and tell whoever is
/// watching. `standing` is what the write is conditional on, where anything —
/// see [`stop_as_asked`] and [`stall`].
#[allow(clippy::too_many_arguments)]
async fn land(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    decided: Decided<'_>,
    what: &str,
    how: &str,
    writing: Option<i64>,
    standing: Standing<'_>,
) -> Result<store::Stopping> {
    // What the session's records hold, and how it ended where that was written
    // down — see [`ended_instead`]. Which of the two the evidence block is
    // drawn from is [`said`]'s, so that the whole of that reading is one thing
    // and a testable one.
    let tail = session_tail(pool, conversation_id, writing).await;
    let ended = ended_instead(pool, conversation_id, writing).await;

    let said = said(
        what,
        how,
        &worktree_status(pool, conversation_id).await,
        &tail,
        ended.as_ref(),
    );

    let stopped = match standing {
        Standing::Asked => {
            store::stop_as_asked(
                pool,
                conversation_id,
                decided.decision(),
                &said,
                decided.resets(),
            )
            .await?
        }
        Standing::Undriven(driven) => {
            store::stop_undriven(pool, conversation_id, decided.decision(), &said, driven).await?
        }
        Standing::Whatever => match match decided.signed_out() {
            Some(profile) => store::stop_signed_out(pool, conversation_id, &said, profile).await?,
            None => {
                store::stop(
                    pool,
                    conversation_id,
                    decided.decision(),
                    &said,
                    decided.resets(),
                )
                .await?
            }
        } {
            Some(notice) => store::Stopping::Stopped(notice),
            None => store::Stopping::Already,
        },
    };

    match stopped {
        store::Stopping::Stopped(notice) => {
            tracing::warn!(
                conversation_id,
                notice,
                decided = ?decided,
                how,
                "driving stopped, so the Conversation is blocked on the human"
            );

            // The Timeline has something on it that is waiting on the human, and
            // an open page should say so without being reloaded.
            nudges.announce(Nudge::Conversation {
                conversation: conversation_id,
            });

            // And a phone, where Verkstead decided to stop. Behind the Nudge
            // rather than in front of it, both being handed to the runtime
            // either way: the page somebody is looking at should not wait on a
            // push service to redraw. See [`crate::push`] for why a stop nobody
            // chose sends nothing, and [`Decided`] for why the human's own press
            // sends nothing either.
            if let Some(news) = decided.told(&opening(what)) {
                crate::push::told(pool, conversation_id, news);
            }
        }
        store::Stopping::Already => tracing::info!(
            conversation_id,
            how,
            "driving stopped where it had stopped already, so the first stop stands"
        ),

        store::Stopping::Withdrawn => tracing::info!(
            conversation_id,
            how,
            "the stop the human asked for was taken back before it landed, so nothing stopped"
        ),

        store::Stopping::Driven => tracing::info!(
            conversation_id,
            how,
            "something took the Conversation up before the stall was written, so nothing stopped"
        ),
    }

    Ok(stopped)
}

/// What the Notice says: the stop, the reason, and the two pieces of evidence.
///
/// The evidence is indented rather than fenced, which is the one thing here
/// that is not the obvious way round. What goes in it is a terminal's output
/// and an agent's own prose, and an agent's prose is full of fences: a fenced
/// block would end wherever the tail happened to hold three backticks, and the
/// rest of the evidence would render as markdown of somebody else's.
///
/// Both blocks are always drawn, empty or not, and an empty one says why it is
/// empty. Evidence the human cannot tell is missing is worse than none: a stop
/// with no *Worktree* heading reads as a stop nobody looked into.
///
/// `tail` is what the session's records hold and `ended` is how it ended, where
/// that was written down — see [`ended_instead`]. Which of the two the evidence
/// block is drawn from is decided here, because it is one reading rather than
/// two facts that happen to arrive together.
///
/// **A session that printed nothing left nothing here, whatever its records
/// hold.** A Capture is not the session's alone: on the platform whose boundary
/// is written, Verkstead opens one with two lines of its own about the boundary
/// before the agent has a terminal at all — see
/// [`crate::sessions::verkstead_says`] — so the Windows session this whole
/// sentence exists for is one whose Capture is not empty and whose evidence is
/// not its own. What says which is [`store::Ended::printed`], the relay's
/// reading of the session's own bytes, rather than an empty record.
///
/// The whole `tail` rather than its Capture half, because a session that
/// printed no bytes kept no Transcript either: an agent writes one as it prints
/// the other, having got as far as working.
fn said(
    what: &str,
    how: &str,
    git_status: &str,
    tail: &str,
    ended: Option<&store::Ended>,
) -> String {
    format!(
        "**{}** stopped.\n\n{how}\n\n{}",
        opening(what),
        evidence(git_status, tail, ended),
    )
}

/// The two pieces of evidence under their headings, for a Notice that is not a
/// stop's and carries what one does — see [`crate::rescues`], which tells the
/// human about a session it could not talk round.
///
/// `ended` is how the session ended where that was written down, which is what
/// tells a session that left nothing of its own from one Verkstead never heard
/// print at all: a caller whose session is still running has none to hand over.
pub(crate) fn evidence(git_status: &str, tail: &str, ended: Option<&store::Ended>) -> String {
    let itself = match ended.is_none_or(|ended| ended.printed) {
        true => tail,
        false => "",
    };

    // So how it ended stands in the block wherever the session left nothing of
    // its own, and the sentence that points nowhere only where there is no
    // ending on the record either.
    let nothing = match itself.is_empty() {
        true => ended.map(how_it_ended),
        false => None,
    };

    format!(
        "### The worktree\n\n{}\n\n### What the last session said\n\n{}\n",
        indented(
            git_status,
            "Git had nothing pending, or the repository would not answer.",
        ),
        indented(itself, nothing.as_deref().unwrap_or(SAID_NOTHING)),
    )
}

/// What stands in the evidence block where the session said nothing at all and
/// nothing was written down about how it ended.
///
/// Every session before [`store::end_session`] existed, every one Verkstead
/// ended itself, and every stop with no session behind it at all.
const SAID_NOTHING: &str = "It said nothing at all.";

/// And how the last session ended, where that was written down: what stands in
/// the evidence block, in place of the sentence above, wherever the session
/// left nothing of its own there.
///
/// *It said nothing at all* is true of a session that printed nothing and
/// points nowhere. A desktop-app launcher starts, prints nothing and exits
/// immediately, and the reporter who met one spent an hour on it: everything
/// wrong was in the exit code and the tenths of a second, and neither reached
/// the Notice. An instant exit named as an instant exit points at the binary.
///
/// Only where the session said nothing, and never over what it did say: an
/// agent's own prose is better evidence than an exit code, and this displaces
/// none of it. **And the row is what says which** — see
/// [`store::Ended::printed`], the relay's reading of the session's own bytes —
/// rather than an empty Capture, a Capture being a record Verkstead writes into
/// as well. And only in the evidence block — the reason the Notice opens with
/// is the same sentence it has always been, worded where the ways of ending
/// badly are still told apart. See [`crate::sessions::Ended::badly`].
///
/// `None` where there is no ending on the record, which is [`SAID_NOTHING`]'s
/// three cases — and where the store would not answer, a stop being written
/// either way.
async fn ended_instead(
    pool: &SqlitePool,
    conversation_id: i64,
    writing: Option<i64>,
) -> Option<store::Ended> {
    let event_id = writing?;

    match store::session_ending(pool, conversation_id, event_id).await {
        Ok(ended) => ended,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, event_id, "reading how a stopped session ended failed");
            None
        }
    }
}

/// The ending in a sentence: what it exited with, how long it lived, and that
/// it printed nothing.
///
/// Seconds to a decimal place, the way every other span a person reads here is
/// said — an instant exit reads as *0.4 s* and a session that ran for a while
/// before going quietly reads as the minutes it was.
///
/// A process something else killed has no code to name, and neither has a relay
/// that could not reap one at all: what is true of both is that it was not the
/// session's own choosing, and the lifetime is the half of it that still says
/// something.
fn how_it_ended(ended: &store::Ended) -> String {
    let lived = ended.lived.as_secs_f64();

    match ended.code {
        Some(code) => {
            format!("It exited with code {code} after {lived:.1} s, having printed nothing.")
        }
        None => format!("It was killed after {lived:.1} s, having printed nothing."),
    }
}

/// Why a run stopped when the account it was spending ran out: which account,
/// and the line the session printed about it.
///
/// The `how` of that stop — see [`said`] — and here rather than where the stop
/// is written, because it is read as well as written. A Pause a Verkstead of
/// before put on a Timeline is the same two facts, and drawing it in the same
/// sentence is what makes the record read as one kind of stopped thing rather
/// than two: see the Timeline's own read, which is the other caller.
pub(crate) fn out_of_window(profile: &str, said: &str) -> String {
    format!(
        "The **{profile}** account is out of window. The session said: {}",
        ended(said)
    )
}

/// Why a run stopped when the account it was spending signed out: which
/// account, the line the session printed, and where the login is made.
///
/// `home` is the device the account of a Profile not bound here was fetched
/// from, by the name it is shown under — a device it is bound on, where its
/// login can be made (ADR-0022). `None` is a Profile bound here, whose Notice
/// carries the Log in press instead.
pub(crate) fn signed_out(profile: &str, said: &str, home: Option<&str>) -> String {
    let login = match home {
        None => "Log in, and the run carries on by itself.".to_owned(),
        Some(home) => format!(
            "The account is bound on **{home}**, so log in there, then press **Resume** here."
        ),
    };

    format!(
        "The **{profile}** account has signed out. The session said: {}\n\n{login}",
        ended(said)
    )
}

/// Why a run stopped when its session signed out on a login that had already
/// been replaced: which account, the line the session printed, and that the
/// run carries on with the new login without anybody doing anything.
pub(crate) fn signed_out_since(profile: &str, said: &str) -> String {
    format!(
        "The **{profile}** account signed out in this session. The session said: {}\n\n\
         It was logged in again after the session started, so the run carries on by itself \
         with the new login.",
        ended(said)
    )
}

/// The stop with its first letter up, because it opens the sentence the Notice
/// is. Every caller names it the way the log does — "implementing the work" —
/// and a Notice opening in lower case would read as half a line.
pub(crate) fn opening(what: &str) -> String {
    let mut letters = what.chars();

    match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    }
}

/// A reason as a sentence of its own: its first letter up, and a full stop where
/// it ends without one.
///
/// For a reason that can arrive as either an error's own text or a sentence
/// somebody already wrote, so that what the Notice says reads as sentences
/// whichever way it came.
pub(crate) fn sentence(why: &str) -> String {
    ended(&opening(why.trim()))
}

/// Words somebody else wrote, ended as a sentence where they were not already:
/// the words themselves are left as they came, and only the full stop the
/// screen wants is added.
///
/// [`sentence`] is this with the first letter raised, for a reason that may be
/// a fragment of Verkstead's own; this is for words that are quoted, where a
/// raised letter would change what was said.
pub(crate) fn ended(said: &str) -> String {
    let said = said.trim_end();

    match said.ends_with(['.', '?', '!', '…']) {
        true => said.to_owned(),
        false => format!("{said}."),
    }
}

/// A block of terminal output as markdown holds it: every line indented by
/// four, which is the one form nothing inside it can break out of.
///
/// `empty` is the sentence that stands in its place where there is nothing to
/// show, and it is prose rather than a block: there is nothing to preserve the
/// columns of.
fn indented(said: &str, empty: &str) -> String {
    let block: Vec<String> = said.lines().map(|line| format!("    {line}")).collect();

    if block.is_empty() {
        return empty.to_owned();
    }

    block.join("\n")
}

/// What git makes of the Conversation's Worktree, as `git status` says it.
///
/// Read now and kept, for the reason a commit's summary is kept: this is a
/// reading of a directory at the moment it went wrong, and the directory moves on
/// — not least because the human is being handed it to work in.
///
/// Empty where there is nothing to say: a Conversation with no Worktree left, a
/// repository that will not answer, or a Worktree with nothing pending in it —
/// which is itself worth seeing, since it means the session left no work behind.
pub(crate) async fn worktree_status(pool: &SqlitePool, conversation_id: i64) -> String {
    let worktree = match store::load_conversation(pool, conversation_id).await {
        Ok(Some(conversation)) => conversation.worktree,
        Ok(None) => None,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading a Conversation to ask git about failed");
            None
        }
    };

    let Some(worktree) = worktree else {
        return String::new();
    };

    let said = tokio::task::spawn_blocking(move || status(&worktree)).await;

    match said {
        Ok(said) => said,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "asking git about a Worktree failed");
            String::new()
        }
    }
}

/// The same, blocking: `git status` short, capped, and honest about the cap.
///
/// `--short --branch` rather than `--porcelain`, because this is read by a human
/// rather than parsed — the branch line is the first thing worth knowing about a
/// Worktree a run stopped in. Through [`git`], so it passes `--no-optional-locks`
/// like every other read here: the session may have died holding `index.lock`,
/// and a reader that waited on one would gather no evidence at all.
fn status(worktree: &Path) -> String {
    let Some(said) = git(worktree, &["status", "--short", "--branch"]) else {
        return String::new();
    };

    shorten(&said, STATUS_LINES, "path")
}

/// The tail of what the last session said, for the human reading the Notice on
/// a phone.
///
/// The agent's own prose off its Transcript where it kept one. That is the
/// evidence somebody wants: an agent that gave up says why in a sentence, and
/// the terminal underneath that sentence is a display of it — boxes, colours and
/// a status bar — that says the same thing at ten times the length.
///
/// The Capture where there is no Transcript, tidied of the terminal's own
/// sequences. That is every session on a backend keeping no log, and for those
/// it is the whole record rather than a lesser one.
///
/// Empty where there is nothing to read at all: a step nothing could be launched
/// for, or a session that went without a word.
pub(crate) async fn session_tail(
    pool: &SqlitePool,
    conversation_id: i64,
    writing: Option<i64>,
) -> String {
    let Some(event_id) = writing else {
        return String::new();
    };

    match store::transcript(pool, conversation_id, event_id).await {
        Ok(Some(lines)) => {
            let said = verkstead_render::statements(&lines);

            if !said.is_empty() {
                // A blank line between statements, because that is what they
                // are: an agent's turns are paragraphs of markdown and running
                // two of them together would read as one.
                return shorten(&said.join("\n\n"), TAIL_LINES, "line");
            }
        }
        Ok(None) => return String::new(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, event_id, "reading a stopped session's Transcript failed");
        }
    }

    match store::capture(pool, conversation_id, event_id).await {
        Ok(Some(capture)) => crate::capture::tail(&capture, TAIL_LINES),
        Ok(None) => String::new(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, event_id, "reading what a stopped session said failed");
            String::new()
        }
    }
}

/// The last `keep` lines of `said`, with a line above them saying what was left
/// out.
///
/// Said rather than silently cut. Evidence the human cannot tell is partial is
/// worse than less of it: a status showing forty paths reads as *forty paths
/// changed* unless it says otherwise.
pub(crate) fn shorten(said: &str, keep: usize, what: &str) -> String {
    let lines: Vec<&str> = said.lines().collect();

    if lines.len() <= keep {
        return lines.join("\n");
    }

    let dropped = lines.len() - keep;
    let plural = if dropped == 1 { "" } else { "s" };

    std::iter::once(format!("… and {dropped} earlier {what}{plural}"))
        .chain(lines[dropped..].iter().map(|line| (*line).to_owned()))
        .collect::<Vec<String>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// A signed-out stop under a Profile bound here says to log in, the press
    /// being on the Notice; one not bound here names the device it is bound on
    /// and says to log in there, there being no press (ADR-0022).
    #[test]
    fn a_signed_out_stop_says_where_the_login_is_made() {
        assert_eq!(
            signed_out("fable", "Login expired · Please run /login", None),
            "The **fable** account has signed out. The session said: Login expired · Please run \
             /login.\n\n\
             Log in, and the run carries on by itself.",
        );
        assert_eq!(
            signed_out(
                "theirs",
                "Login expired · Please run /login",
                Some("laptop")
            ),
            "The **theirs** account has signed out. The session said: Login expired · Please run \
             /login.\n\n\
             The account is bound on **laptop**, so log in there, then press **Resume** here.",
        );
    }

    /// Evidence the human cannot tell is partial is worse than less of it, so
    /// what was left out is said rather than silently cut.
    #[test]
    fn a_long_status_keeps_its_end_and_says_what_it_dropped() {
        let said: String = (1..=45).map(|n| format!(" M file{n}.rs\n")).collect();

        let shortened = shorten(&said, STATUS_LINES, "path");
        let lines: Vec<&str> = shortened.lines().collect();

        assert_eq!(
            lines.len(),
            STATUS_LINES + 1,
            "the cap, and one line saying what is missing",
        );
        assert_eq!(lines[0], "… and 5 earlier paths");
        assert_eq!(
            lines[1], " M file6.rs",
            "the end of it is what is kept: the last thing that happened",
        );
        assert_eq!(lines[STATUS_LINES], " M file45.rs");
    }

    /// The ordinary case, which is nearly every one: a session that stopped
    /// having touched a handful of files.
    #[test]
    fn a_short_status_is_left_exactly_as_git_said_it() {
        let said = "## rate-limiting\n M crates/limiter/src/lib.rs\n?? notes.md\n";

        assert_eq!(
            shorten(said, STATUS_LINES, "path"),
            "## rate-limiting\n M crates/limiter/src/lib.rs\n?? notes.md",
        );
    }

    /// One dropped line is one path, not one paths.
    #[test]
    fn what_was_dropped_is_counted_in_words_that_agree() {
        let said: String = (1..=STATUS_LINES + 1).map(|n| format!("{n}\n")).collect();

        assert!(
            shorten(&said, STATUS_LINES, "path").starts_with("… and 1 earlier path\n"),
            "{}",
            shorten(&said, STATUS_LINES, "path"),
        );
    }

    /// What the human reads: the stop, why, and both pieces of evidence set
    /// apart from the prose around them.
    #[test]
    fn the_notice_says_what_stopped_why_and_what_the_evidence_was() {
        let said = said(
            "implementing the work",
            "Nothing is driving it. No session is running.",
            "## rate-limiting\n M limiter.md",
            "the task is beyond me",
            None,
        );

        assert_eq!(
            said,
            "**Implementing the work** stopped.\n\n\
             Nothing is driving it. No session is running.\n\n\
             ### The worktree\n\n\
             \x20   ## rate-limiting\n    \x20M limiter.md\n\n\
             ### What the last session said\n\n\
             \x20   the task is beyond me\n",
        );
    }

    /// A tail that holds a fence of its own is still the tail. An agent's prose
    /// is full of them, and a block that ended at the first one would let the
    /// rest of the evidence render as markdown of somebody else's.
    #[test]
    fn evidence_holding_a_fence_stays_inside_its_own_block() {
        let said = said(
            "wrapping the work up",
            "The checks are red.",
            "",
            "```\nrm -rf\n```",
            None,
        );

        assert!(
            said.contains("    ```\n    rm -rf\n    ```\n"),
            "every line of it is indented, fences and all: {said:?}",
        );
    }

    /// And where there was nothing to gather, the block says so rather than
    /// being left out: a stop with no *Worktree* heading reads as a stop nobody
    /// looked into.
    #[test]
    fn evidence_nobody_could_gather_says_that_it_is_missing() {
        let said = said("grilling the work", "Nothing is driving it.", "", "", None);

        assert!(
            said.contains("Git had nothing pending, or the repository would not answer."),
            "{said:?}",
        );
        assert!(said.contains("It said nothing at all."), "{said:?}");
    }

    /// And where the ending was written down, that stands in its place: an
    /// instant exit named as an instant exit points at the binary, where *it
    /// said nothing at all* points nowhere.
    #[test]
    fn a_session_that_printed_nothing_says_how_it_ended_instead() {
        let said = said(
            "implementing the work",
            "The session exited with status 1.",
            "## rate-limiting",
            "",
            Some(&store::Ended {
                code: Some(1),
                lived: Duration::from_millis(400),
                printed: false,
                memory_killed: None,
            }),
        );

        assert!(
            said.contains("It exited with code 1 after 0.4 s, having printed nothing.\n"),
            "the exit code and the lifetime, in prose rather than in a block: {said:?}",
        );
        assert!(
            !said.contains("It said nothing at all."),
            "in place of the sentence that pointed nowhere, rather than beside it: {said:?}",
        );
        assert!(
            said.contains("The session exited with status 1."),
            "and the reason the Notice opens with is the one it always was: {said:?}",
        );
    }

    /// And a Capture holding nothing but Verkstead's own lines is a session
    /// that said nothing, however full it looks.
    ///
    /// **Which is the Windows session this sentence was written for.** A
    /// boundary being written puts two lines of Verkstead's own into a Capture
    /// before the agent has a terminal at all — see
    /// [`crate::sessions::verkstead_says`] — so the launcher that starts, prints
    /// nothing and exits leaves a record that is not empty and evidence that is
    /// not its own. Read as the session's, it would put the boundary in the
    /// evidence block and the exit code nowhere, which is the hour of diagnosis
    /// this was all for.
    #[test]
    fn a_capture_holding_only_verksteads_own_lines_is_still_a_session_that_said_nothing() {
        let said = said(
            "implementing the work",
            "The session exited with status 1.",
            "",
            "Verkstead is writing this session's boundary: 60 access-control entries on this \
             machine's own directories. The agent starts once they are written.\n\
             Verkstead wrote this session's boundary in 112.0 s.",
            Some(&store::Ended {
                code: Some(1),
                lived: Duration::from_millis(400),
                printed: false,
                memory_killed: None,
            }),
        );

        assert!(
            said.contains("It exited with code 1 after 0.4 s, having printed nothing.\n"),
            "the ending stands in the block: {said:?}",
        );
        assert!(
            !said.contains("boundary"),
            "and Verkstead's own account of the launch is not the session's account of \
             itself, so it is not what the evidence block shows: {said:?}",
        );
    }

    /// And a session that *did* print keeps its own words, whatever else is in
    /// the record beside them: an agent's prose is better evidence than an exit
    /// code, and this displaces none of it.
    #[test]
    fn a_session_that_spoke_keeps_its_own_words() {
        let said = said(
            "implementing the work",
            "The session exited with status 1.",
            "",
            "the task is beyond me",
            Some(&store::Ended {
                code: Some(1),
                lived: Duration::from_secs(90),
                printed: true,
                memory_killed: None,
            }),
        );

        assert!(said.contains("    the task is beyond me\n"), "{said:?}");
        assert!(
            !said.contains("having printed nothing"),
            "said of a session that printed something, it would be false: {said:?}",
        );
    }

    /// A process something else killed has no code to name, and the half of the
    /// account that is left is still worth having.
    #[test]
    fn a_session_nothing_could_read_a_code_off_says_the_rest_of_it() {
        assert_eq!(
            how_it_ended(&store::Ended {
                code: None,
                lived: Duration::from_secs(95),
                printed: false,
                memory_killed: None,
            }),
            "It was killed after 95.0 s, having printed nothing.",
        );
    }
}

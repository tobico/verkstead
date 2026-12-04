//! How each session ended: what its process exited with, how long it lived,
//! whether it ever printed a byte, and whether the kernel killed it for passing
//! its **Memory Ceiling** — by the Timeline Event that session printed into.
//!
//! Four facts the relay has in hand at the moment it reaps a child and nothing
//! else ever has again — the process is gone, a restarted server has no sessions
//! at all, and the cgroup the fourth of them is read off goes with the session.
//!
//! The first three are written down here because of where they are read:
//! a stop's Notice draws its evidence from what the session *said*, and a
//! session that said nothing leaves the human a block that reads *It said
//! nothing at all* — true, and pointing nowhere. An instant exit named as an
//! instant exit points at the binary. See the server's `stopping` module, which
//! is what puts it into a sentence.
//!
//! **And `printed` is what says the session is the one with nothing to show**,
//! rather than an empty Capture. A Capture is no longer the session's alone: on
//! the platform whose boundary is written, Verkstead opens one with two lines of
//! its own about the boundary before the agent has a terminal at all — see the
//! server's `sessions::verkstead_says` — so a Windows session that printed
//! nothing leaves a Capture that is not empty and evidence that is not its own.
//! The relay is the one thing that ever knows the difference, because it is what
//! reads the session's own bytes, and this is where it says so.
//!
//! **And the fourth is written down here because nothing else can read it
//! afterwards at all.** A session the kernel killed for memory exits by signal
//! with no code, which is the shape of every other signal kill as well; what
//! tells them apart is a count in the cgroup that session ran in, and that
//! cgroup is torn down the moment the session ends. So the relay reads it at the
//! reap and puts it on the row — see [`Ended::memory_killed`], and the server's
//! `sandbox::ceiling`. What acts on it is the carry-on rather than a stop's
//! Notice: a **Memory Kill** is driven on by the server itself, and three in a
//! row are what stop a Conversation for the human instead — see
//! [`memory_kills_in_a_row`], which is how the row of them is read (ADR-0032).
//!
//! **Beside the Event rather than threaded through the stop.** Every caller
//! that writes a stop already says which Event the last session was printing
//! into, and the evidence is read off that Event; a stop that had to be handed
//! how its session ended would be an argument added to every one of them for
//! the sake of the one case where there is nothing else to show.
//!
//! A table of its own rather than a column on the Capture, for the reason
//! [`super::session_names`] is one: there is no migration machinery here, and a
//! fact that arrived after the Capture did can be added beside it without one.
//! One row per Event, because one Event is one session.
//!
//! **And no row for a session Verkstead ended itself**, which is the one ending
//! that is not a session going wrong: its step had landed, or the human pressed
//! something, and how it exited says nothing about either. An Event with no row
//! is that, or a session from before any of this was written down, or one still
//! running — a stop's Notice shows all three the way it always showed a session
//! that said nothing.
//!
//! **Which makes the absence a reading of its own**, and the second reader is
//! after that one: a session no longer running with nothing written down about
//! how it ended is one Verkstead ended rather than one that exited on its own
//! account, and that is mostly the live kill — force-stopped, signed out, out of
//! window. Which is what says a follow-up's round was cut off mid-sentence
//! rather than having finished the turn it was having. See [`the_last_ending`],
//! which is where the *mostly* is spelled out, and the server's `resume` module.
//!
//! **And the row that is there is read for the same question**, because a
//! session that exited of its own account may have fallen over doing it — which
//! is a turn stopped in the middle by another route. So the one ending of the
//! three that leaves a conversation nobody is mid-sentence in is the clean
//! exit: see [`Ended::fell_over`].

use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::SqlitePool;

/// One ending's row as a **left** join reads it: the code, how long it lived in
/// milliseconds, whether it printed a byte, and the ceiling a **Memory Kill**
/// passed.
///
/// Every one of them optional, which is the join rather than the columns: two of
/// these are nullable and two are not, and a session with no ending row at all
/// answers nothing for any of them. See [`the_last_ending`], the one read that
/// wants it that way — and where `lived_ms`, the column that cannot be null, is
/// what says there was a row to read.
type Row = (Option<i64>, Option<i64>, Option<bool>, Option<i64>);

/// How one session ended, as the relay that reaped it saw.
///
/// `Ended` rather than `Ending`, which is what everything else here calls an
/// outcome: [`Ending`](super::Ending) is what became of ending a follow-up, and
/// one word for two questions in one crate is a word that answers neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended {
    /// What the process exited with.
    ///
    /// `None` where there was no code to read: a process something else killed
    /// exits by a signal, and a relay that could not reap one at all has
    /// nothing to say about how it went.
    pub code: Option<i64>,

    /// And how long it lived, from the moment it was spawned to the moment it
    /// was reaped.
    ///
    /// The whole of the session rather than the part of it that was working:
    /// what the number is for is telling an agent that ran and gave up from a
    /// launcher that was never going to run at all, and tenths of a second is
    /// the answer to that.
    pub lived: Duration,

    /// And whether the session itself ever printed a byte.
    ///
    /// The relay's own reading — see the server's `Idle::said_anything`, where
    /// every byte counts whatever the idle judgement makes of it. What it is for
    /// is telling the session's evidence from Verkstead's: a Capture may hold
    /// lines of Verkstead's own about the launch, so a session that printed
    /// nothing has nothing in its Capture worth showing the human however full
    /// that Capture looks.
    pub printed: bool,

    /// And the **Memory Ceiling** the kernel killed it for passing, in bytes,
    /// where that is what ended it — which is what makes this ending a **Memory
    /// Kill** rather than one of the crashes beside it.
    ///
    /// `None` is every other ending: a clean exit, a status the harness chose,
    /// a process something else killed, a relay that could not reap one at all,
    /// and every session on a machine with no ceiling to pass. An exit status
    /// cannot tell the one from the others — a process killed for memory exits
    /// by signal with no code, which is the shape of every other signal kill as
    /// well — so what is written here is read off the cgroup the session ran in,
    /// at the reap and before that cgroup goes. See the server's
    /// `sandbox::ceiling::Ceiling::passed`.
    ///
    /// **The figure as well as the fact**, because the two are read in the same
    /// breath and only one of them can be had afterwards: the ceiling a session
    /// passed is a fact about the cgroup it ran in, and the device's own figure
    /// may have been changed from a phone between that session and whoever
    /// reads this.
    pub memory_killed: Option<u64>,
}

impl Ended {
    /// Whether the session **fell over**: it ended badly rather than running
    /// its turn out.
    ///
    /// What a row here is written for is a session that ended on its own
    /// account, and an exit code of zero is the one of those that went to plan
    /// — which is not the same as *did the work*, an agent that decides there
    /// is nothing to do exiting zero as well. Everything else is a harness that
    /// fell over: a status it chose, a process something else killed, and a
    /// relay that could not reap one at all — the last two having no code to
    /// read, and no account of themselves either.
    ///
    /// Read beside the absence of a row, which is Verkstead having ended the
    /// session and mostly the live kill — see [`the_last_ending`], which says
    /// where the *mostly* is. The two together are what say a session was taken
    /// away part way through its turn rather than having finished it, the clean
    /// exit being the one ending of the three that was not. See the server's
    /// `resume` module, where that is decided.
    ///
    /// `fell_over` rather than *badly*, for the reason [`Ended`] is not called
    /// `Ending`: the server has an `Ended::badly` of its own that answers a
    /// different question — what a stop's Notice calls this ending — and the
    /// server is where both are read.
    pub fn fell_over(&self) -> bool {
        self.code != Some(0)
    }
}

/// The table the endings live in.
pub(crate) async fn apply_schema(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS session_endings (
             event_id      INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             code          INTEGER,
             lived_ms      INTEGER NOT NULL,
             printed       INTEGER NOT NULL,
             memory_killed INTEGER
         ) STRICT",
    )
    .execute(pool)
    .await
    .context("creating the session_endings table")?;

    // And the ceiling a **Memory Kill** passed, through `ALTER TABLE` as well as
    // in the statement above, so that a database made this morning and one made
    // before there was a ceiling at all end up the same shape. A session
    // recorded before this column existed is one nothing knows that about,
    // which reads as *not a memory kill* — and every session before the ceiling
    // was one.
    let there: Option<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('session_endings') WHERE name = ?")
            .bind("memory_killed")
            .fetch_optional(pool)
            .await
            .context("looking for the column naming the ceiling a memory kill passed")?;

    if there.is_none() {
        sqlx::query("ALTER TABLE session_endings ADD COLUMN memory_killed INTEGER")
            .execute(pool)
            .await
            .context("adding the column naming the ceiling a memory kill passed")?;
    }

    Ok(())
}

/// Write down how the session printing into `event_id` ended.
///
/// Milliseconds on the row and a [`Duration`] either side of it: what is stored
/// is an integer because the column is, and what is passed and read back is the
/// span itself, so nobody outside here has a unit to remember.
///
/// The first ending is the one that counts and a second is ignored rather than
/// refused, for the reason a delivery's is — see [`super::record_delivery`]. A
/// session ends once, and a row already there is this having been said twice
/// about the same ending rather than a second ending to record.
pub async fn end_session(
    pool: &SqlitePool,
    event_id: i64,
    code: Option<i32>,
    lived: Duration,
    printed: bool,
    memory_killed: Option<u64>,
) -> Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO session_endings \
             (event_id, code, lived_ms, printed, memory_killed) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(event_id)
    .bind(code.map(i64::from))
    .bind(i64::try_from(lived.as_millis()).unwrap_or(i64::MAX))
    .bind(printed)
    .bind(memory_killed.map(|bytes| i64::try_from(bytes).unwrap_or(i64::MAX)))
    .execute(pool)
    .await
    .with_context(|| format!("recording how the session of Event {event_id} ended"))?;

    Ok(())
}

/// How the session that printed into `event_id` ended, or `None` where nothing
/// was written down about it.
///
/// The Conversation is part of the question rather than trusted from the path,
/// for the reason a Capture's reading takes one — see [`super::capture`]: an
/// Event id that belongs to another Conversation names nothing here.
pub async fn session_ending(
    pool: &SqlitePool,
    conversation_id: i64,
    event_id: i64,
) -> Result<Option<Ended>> {
    let found: Option<(Option<i64>, i64, bool, Option<i64>)> = sqlx::query_as(
        "SELECT s.code, s.lived_ms, s.printed, s.memory_killed
         FROM session_endings s
         JOIN timeline_events e ON e.id = s.event_id
         WHERE s.event_id = ? AND e.conversation_id = ?",
    )
    .bind(event_id)
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
    .with_context(|| format!("reading how the session of Event {event_id} ended"))?;

    Ok(found.map(|(code, lived_ms, printed, memory_killed)| Ended {
        code,
        lived: Duration::from_millis(lived_ms.unsigned_abs()),
        printed,
        memory_killed: memory_killed.map(i64::unsigned_abs),
    }))
}

/// How the **newest** session of `conversation_id` ended, where anything was
/// written down about it.
///
/// `None` is half of what its readers are after: **a session that was taken
/// away while it was running**. A row is written for a session that ended on its
/// own account and never for one Verkstead ended itself, so the absence of one
/// over a session that is no longer running is Verkstead having ended it. See
/// the server's `resume` module, which asks this about a follow-up and about an
/// investigation: a round's session taken away mid-sentence is one with a
/// conversation to carry on.
///
/// **And *Verkstead ended it* is wider than the live kill**, which is the one
/// thing to know before reading `None` as one. A force stop, the Conversation
/// closed, a sign-out and an account out of window are the kills, and they are
/// what this is for. Two more leave no row and are not kills: a session that had
/// **said it was done** and gone quiet since, and one that had **asked for the
/// work to be moved** and gone quiet since — see the server's `Ended::on_purpose`,
/// which is the one place the ways in are counted.
///
/// Both of those cost the readers nothing, for two different reasons. The move
/// is never asked about: whatever carries a Transfer out writes its own row for
/// the session that crossed, and the launch reads that rather than this. A
/// session that had said it was done is a round that was over, and the states
/// those readers ask from are left behind as the ending lands — so the window
/// where one is still read here is the gap between a round's session being ended
/// and the ending's own next launch, and what it costs is one session carried on
/// that had nothing left to say. Told apart properly it would want a row of its
/// own, which is a change to what this table is for rather than to how it is
/// read.
///
/// And the other half is [`Ended::fell_over`] over the row that is there: a
/// session that exited of its own account had the turn it was having **unless it
/// fell over in the middle of it**, which is the same cut-off by another route.
/// So one ending of the three leaves a conversation that was finished with, and
/// it is the clean exit.
///
/// Which is why the two other ways `None` comes out cost nothing here. A
/// Conversation with no sessions at all is asked about by nobody — the launch
/// reads [`super::newest_agent`] first, and says nothing where no session ever
/// ran — and a session from before any of this was recorded is read as the live
/// kill, which is the way round every part of this decision falls.
///
/// The newest by the Event its session printed into, which is the order
/// [`super::the_last_session`] reads them in and for its reason: the last of them
/// is the conversation the agent was having.
pub async fn the_last_ending(pool: &SqlitePool, conversation_id: i64) -> Result<Option<Ended>> {
    // Left, so that the newest session is still the newest where nothing was
    // written down about how it ended: an inner join would answer with the one
    // before it, which is a session whose ending says nothing about this one.
    let found: Option<Row> = sqlx::query_as(
        "SELECT s.code, s.lived_ms, s.printed, s.memory_killed
         FROM session_agents a
         JOIN timeline_events e ON e.id = a.event_id
         LEFT JOIN session_endings s ON s.event_id = a.event_id
         WHERE e.conversation_id = ?
         ORDER BY a.event_id DESC
         LIMIT 1",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
    .with_context(|| {
        format!("reading how the newest session of Conversation {conversation_id} ended")
    })?;

    // `lived_ms` is the column that cannot be null, so it is what says there was
    // a row to read at all.
    let Some((code, Some(lived_ms), printed, memory_killed)) = found else {
        return Ok(None);
    };

    Ok(Some(Ended {
        code,
        lived: Duration::from_millis(lived_ms.unsigned_abs()),
        printed: printed.unwrap_or(false),
        memory_killed: memory_killed.map(i64::unsigned_abs),
    }))
}

/// How many of the Conversation's **newest** sessions, counting back from the
/// last of them, the kernel killed for passing their **Memory Ceiling** — never
/// looking further back than `most`.
///
/// What this is for is the brake: a memory kill carries the Conversation on by
/// itself, and three in an unbroken row stop it for the human instead
/// (ADR-0032). So the question is *how long is the run of kills that ends at the
/// newest session*, and the first session counting back that is not one is where
/// the answer stops.
///
/// **A session with no ending row breaks the run**, which is the one reading
/// worth saying outright. No row is Verkstead having ended the session itself —
/// its step had landed, or the human pressed something — see [`the_last_ending`],
/// and a session Verkstead ended on purpose is not one that ran out of memory.
/// Nor is a clean exit, nor an ordinary crash: the run is kills and nothing else.
///
/// **`most` rather than the whole Conversation**, because the caller's question
/// never goes further back than its own threshold and a Conversation may have
/// hundreds of sessions behind it. Three rows is the whole of the read, and an
/// answer of `most` means *at least this many*.
pub async fn memory_kills_in_a_row(
    pool: &SqlitePool,
    conversation_id: i64,
    most: usize,
) -> Result<usize> {
    // Left, for the reason [`the_last_ending`]'s is: a session with no ending
    // row is still one of the Conversation's sessions, and an inner join would
    // read straight past it to the kill before it — which is the one mistake
    // that would turn an occasional kill into a stop.
    let found: Vec<(Option<i64>,)> = sqlx::query_as(
        "SELECT s.memory_killed
         FROM session_agents a
         JOIN timeline_events e ON e.id = a.event_id
         LEFT JOIN session_endings s ON s.event_id = a.event_id
         WHERE e.conversation_id = ?
         ORDER BY a.event_id DESC
         LIMIT ?",
    )
    .bind(conversation_id)
    .bind(i64::try_from(most).unwrap_or(i64::MAX))
    .fetch_all(pool)
    .await
    .with_context(|| {
        format!(
            "counting how many sessions of Conversation {conversation_id} in a row were killed \
             for passing their memory ceiling"
        )
    })?;

    Ok(found
        .iter()
        .take_while(|(memory_killed,)| memory_killed.is_some())
        .count())
}

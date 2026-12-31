//! What each session ran under: the name of the Agent Profile it was launched
//! from, the id of the model it was launched on and the agent that ran it, by
//! the Timeline Event that session printed into.
//!
//! Written down rather than looked up, because it is history rather than
//! status. The server has the Pairing in hand at the moment it starts a session
//! and nowhere else: a Conversation's Pairing is a thing the human can change,
//! a Profile can be renamed or deleted, and a Verkstead that has been restarted
//! has no sessions at all — so a record that asked the Conversation what its
//! sessions ran under would answer for the next one rather than for the one it
//! was asked about.
//!
//! A table of its own rather than a column on the Capture, for the reason
//! [`super::session_names`] is one: there is no migration machinery here, and a
//! fact that arrived after the Capture did can be added beside it without one.
//! One row per Event, because one Event is one session.
//!
//! Which agent ran it is a second table beside that one, for the same reason
//! once more: it is a fact that arrived after the pairing did. Written in the
//! same transaction, so an Event carries the whole of what its session ran
//! under or none of it. And which **release** of that agent is a third beside
//! those two, for the same reason a third time.
//!
//! An Event with no row is a session started before any of this was written
//! down, and it is not an error anywhere: what it means is a session whose
//! pairing was never recorded, which every reader shows as nothing rather than
//! as a guess. A row whose name is null reads the same way, and is either a
//! session from before the name was written down or one launched under a
//! Profile nobody named — see [`RanUnder::profile`]. An Event with a pairing
//! and no agent type is that one table later — a session from after the pairing
//! was written down and before the agent was — and it reads the same way. An
//! Event with no release is the ordinary case rather than an old one: four of
//! the five harnesses have no release Verkstead reads, so a row there is the
//! exception and its absence says nothing at all.

use std::collections::HashMap;

use anyhow::{Context, Result};
use sqlx::SqlitePool;

/// What one session was launched under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RanUnder {
    /// The Agent Profile's name as it read when the session started. A copy
    /// rather than the Profile's id: what the record is for is saying what ran,
    /// and a Profile that has since been renamed or deleted would take the
    /// answer with it.
    ///
    /// `None` twice over: a session started before Verkstead wrote this down,
    /// and one launched under a Profile nobody named. Both are a record with no
    /// name to say, and every reader shows them the same way — as the harness
    /// and the model alone.
    pub profile: Option<String>,

    /// The model id it was launched on, raw — `claude-opus-5` rather than
    /// "Opus 5". Prettifying is the viewer's, so an id nothing here has heard
    /// of still reaches the human as the id.
    ///
    /// `None` where the Pairing named no model at all, which is a Profile
    /// somebody left without one: the session was launched on whatever its
    /// agent defaults to, and there is nothing true to write down.
    pub model: Option<String>,

    /// And which agent ran it: the harness rather than the model, which is what
    /// says whose mark goes beside the reading.
    ///
    /// A copy for the name's reason. What a Profile runs is the shape of the
    /// account it holds, so a Profile retyped or deleted since would take this
    /// answer with it too.
    ///
    /// `None` for a session started before this was written down.
    pub agent_type: Option<super::AgentType>,

    /// And which release of that harness ran it: `2.3.0` for an OpenCode
    /// session launched on opencode 2.3.0.
    ///
    /// A copy for the two copies above's reason, and the fact that goes
    /// staler than either: the install it names is upgraded under Verkstead's
    /// feet, so what ran a session is knowable at the launch and nowhere
    /// afterwards. It is what makes a behaviour measured off a transcript —
    /// an escape sequence, a store schema — attributable to a release later.
    ///
    /// `None` wherever there was nothing true to write: a harness whose
    /// release Verkstead does not read, one that would not say which it was,
    /// and a session from before this was written down.
    pub release: Option<String>,
}

/// The table the pairings live in, and the one the agents do.
pub(crate) async fn apply_schema(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS session_pairings (
             event_id INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             profile  TEXT,
             model    TEXT
         ) STRICT",
    )
    .execute(pool)
    .await
    .context("creating the session_pairings table")?;

    // Beside that one rather than a column in it: the pairing was written down
    // first and there is no migration machinery here to widen its row with. The
    // word is [`super::AgentType::word`]'s, which is the one spelling a
    // Profile's own column is written in.
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS session_agents (
             event_id   INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             agent_type TEXT NOT NULL
         ) STRICT",
    )
    .execute(pool)
    .await
    .context("creating the session_agents table")?;

    // And a third beside the two, for the reason the second is beside the
    // first: the release a session's harness was on is a fact that arrived
    // after the agent did, and there is no migration machinery here to widen a
    // row with. The version as the harness printed it, with whatever it put in
    // front of that taken off — see [`RanUnder::release`].
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS session_releases (
             event_id INTEGER PRIMARY KEY REFERENCES timeline_events(id),
             release  TEXT NOT NULL
         ) STRICT",
    )
    .execute(pool)
    .await
    .context("creating the session_releases table")?;

    Ok(())
}

/// Write down what the session printing into `event_id` was launched under.
///
/// Takes a connection rather than the pool, for [`super::session_names`]'s
/// reason: this happens inside the transaction that opens the Capture, so the
/// Event and what its session runs under arrive together or not at all. Both
/// rows in the one call for the same reason again — a Pairing and the agent
/// running it are one fact written in two tables.
pub(crate) async fn pair_session(
    conn: &mut sqlx::SqliteConnection,
    event_id: i64,
    ran_under: &super::Pairing,
    release: Option<&str>,
) -> Result<()> {
    sqlx::query("INSERT INTO session_pairings (event_id, profile, model) VALUES (?, ?, ?)")
        .bind(event_id)
        .bind(&ran_under.profile.name)
        .bind(ran_under.runs_on())
        .execute(&mut *conn)
        .await
        .with_context(|| format!("recording what the session of Event {event_id} ran under"))?;

    sqlx::query("INSERT INTO session_agents (event_id, agent_type) VALUES (?, ?)")
        .bind(event_id)
        .bind(ran_under.profile.agent_type().word())
        .execute(&mut *conn)
        .await
        .with_context(|| format!("recording which agent ran the session of Event {event_id}"))?;

    // A row only where there is a release to name: a harness whose release
    // Verkstead does not read, and one that would not say which it was, write
    // nothing rather than a null — the absent row and the null would read
    // alike, and the table with no nulls in it is the one that cannot lie.
    if let Some(release) = release {
        sqlx::query("INSERT INTO session_releases (event_id, release) VALUES (?, ?)")
            .bind(event_id)
            .bind(release)
            .execute(conn)
            .await
            .with_context(|| {
                format!("recording which release ran the session of Event {event_id}")
            })?;
    }

    Ok(())
}

/// Which harness the newest session of a Conversation ran, or `None` where
/// none of its sessions had theirs written down.
///
/// What a Response handed to a waiting agent names an MCP server's tools by:
/// the agent waiting is the newest session's, and the prefix in front of a
/// tool is its harness's.
pub async fn newest_agent(
    pool: &sqlx::SqlitePool,
    conversation_id: i64,
) -> Result<Option<super::AgentType>> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT a.agent_type
         FROM session_agents a
         JOIN timeline_events e ON e.id = a.event_id
         WHERE e.conversation_id = ?
         ORDER BY a.event_id DESC
         LIMIT 1",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
    .with_context(|| {
        format!("reading which agent ran the newest session of Conversation {conversation_id}")
    })?;

    Ok(row.map(|(word,)| super::AgentType::read(&word)))
}

/// The Timeline Event the Conversation's newest session printed into, which is
/// what says whether a particular one is still the last to have run. `None` where
/// none ever has.
pub async fn newest_session(pool: &sqlx::SqlitePool, conversation_id: i64) -> Result<Option<i64>> {
    let (newest,): (Option<i64>,) = sqlx::query_as(
        "SELECT MAX(a.event_id)
         FROM session_agents a
         JOIN timeline_events e ON e.id = a.event_id
         WHERE e.conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_one(pool)
    .await
    .with_context(|| {
        format!("reading which session of Conversation {conversation_id} is the newest")
    })?;

    Ok(newest)
}

/// One row of the join below: the Event, the Profile's name, the model, the
/// word the agent was written down as, and the release it was on — every one
/// of them nullable but the Event, each for a reason [`RanUnder`]'s own fields
/// give.
type Row = (
    i64,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// What every session on a Conversation's Timeline ran under, by the Event each
/// one printed into.
///
/// Read for the whole Timeline rather than per Event, for the Capture
/// summaries' reason — see [`super::captures::on_timeline`]. An Event with no
/// row is simply absent from the map, and one whose agent was never written down
/// is in it without one.
pub(crate) async fn on_timeline(
    connection: &mut sqlx::SqliteConnection,
    conversation_id: i64,
) -> Result<HashMap<i64, RanUnder>> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT p.event_id, p.profile, p.model, a.agent_type, r.release
         FROM session_pairings p
         JOIN timeline_events e ON e.id = p.event_id
         LEFT JOIN session_agents a ON a.event_id = p.event_id
         LEFT JOIN session_releases r ON r.event_id = p.event_id
         WHERE e.conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_all(&mut *connection)
    .await
    .with_context(|| {
        format!("reading what the sessions of Conversation {conversation_id} ran under")
    })?;

    rows.into_iter()
        .map(|(event_id, profile, model, agent_type, release)| {
            // Read back into the type rather than passed along as the word. An
            // id no harness here has is read as itself, a harness since removed
            // having run the session no less.
            let agent_type = agent_type.as_deref().map(super::AgentType::read);

            Ok((
                event_id,
                RanUnder {
                    profile,
                    model,
                    agent_type,
                    release,
                },
            ))
        })
        .collect()
}

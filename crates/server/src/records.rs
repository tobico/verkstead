//! The store an OpenCode session keeps of itself, read from outside the program
//! that is writing it.
//!
//! Three backends before this one keep a log: a file of lines, appended to
//! while the session runs, followed by remembering a byte offset and splitting
//! whole lines off the end of what has arrived since (see [`crate::transcript`]).
//! opencode keeps a database instead — one per account, under the account's own
//! data directory, in write-ahead-log mode — with a row per session and a row
//! per message within it. None of a byte offset survives that.
//!
//! What does survive is the idea. The store numbers every message within its
//! session, so the cursor is the highest sequence already taken and each poll
//! takes what has arrived past it. That is the file follower's bargain in the
//! store's own terms, and it is the whole of what following means here.
//!
//! **Read off a real opencode 2.3.0 on Linux and a real 2.4.2 on Windows**,
//! each driven until a session's whole shape — a turn put to it, its thinking,
//! its prose, a tool that answered and a tool that failed — had been written by
//! opencode itself rather than described. What those stores hold is
//! `session_v2`, a row per session, `session_message`, a row per message, and
//! `session_part`, a row per thing said inside one. The `session` and `event`
//! tables the 1.x reader asked for are gone; `event` is still there and nothing
//! writes to it.
//!
//! **And where the conversation itself is moved between the two.** On 2.3.0 it
//! was the `content` of the message row and `session_part` stayed empty, filled
//! only under an `experimental.part_rows` flag. On 2.4.2 that flag is how a
//! release writes a conversation down: every assistant row's `content` is `[]`
//! and what the model said is a part apiece beside it. So a message is handed
//! over with its parts, and both shapes go on being read — see [`parted`].
//! Neither is parsed on the way through, which is what keeps that two readings
//! of a store rather than two renderings of a conversation.
//!
//! **A message is written over and over, and the finished one is the message.**
//! opencode writes an assistant message as the model starts the step and
//! rewrites that one row as the words stream, as each tool is called and as
//! each answers — so where 1.x appended a record per growth, 2.x moves
//! `time_updated` on a row that was already there. A poll that handed the row
//! over as it found it would put half a sentence on the Transcript and, the
//! poll after, the whole of it again. So what is handed over is the row the
//! session has finished writing, said by `time.completed` being there, and the
//! reading stops at the first row that has not — see [`past`].
//!
//! **One row per step, which is what keeps it live.** An opencode turn is
//! several assistant messages rather than one: the model stops at every tool
//! call, so each step's message finishes as its tools answer and lands on the
//! Transcript then. The turn put to the session, being written once, lands at
//! once.
//!
//! **ADR-0006 is unchanged, which is why it survives the change of medium.**
//! Every message's payload is JSON, so a message reaches the Transcript
//! verbatim and is parsed at render time exactly as a Claude line or a Codex
//! rollout line is. What is stored is the payload byte for byte, with the
//! message's own kind and its place in the session's sequence around it — the
//! two things the renderer needs and nothing this invented on the way in.
//! Nothing here parses a payload: the one question asked *of* a payload is
//! asked of the store, in SQL, and it is which rows this poll may take rather
//! than what any of them says.
//!
//! **The session is found rather than named.** opencode takes no session id at
//! launch, so nothing Verkstead knows beforehand names its session; what
//! identifies it is what the session wrote about itself. That is the directory
//! it opened in — the Conversation's Worktree, bound into the sandbox at the
//! path it has outside one, so the two are the same string — and the moment it
//! was created. The rule is the Codex rollout finder's; only the mechanism
//! differs.
//!
//! **Read as an outsider.** The database belongs to a program that is writing
//! it while this reads, so it is opened read-only and never written to. A poll
//! that cannot read is a poll that looks again on the next cadence, rather than
//! a failure: the store is not there for the first seconds of a session, and
//! the writer holds the lock from time to time after that.
//!
//! **With one exception, which is an arrival** — see [`carried`]. The memory
//! sync carries this store whole, so the row of a session whose conversation is
//! to be carried on lands still recording the *sending* device's Worktree, and
//! opencode resumes a session in the directory that row names — measured on
//! 2.3.0, which came up in the directory the row named rather than the one it
//! was started in. So that one column is brought onto this device's Worktree
//! before the harness is started, and nothing else in the database is written,
//! ever. It is a write made between two sessions rather than beside one: the
//! session that wrote the row is on the machine the work has left, and the
//! session about to read it has not been launched.
//!
//! **And a store this build cannot read leaves the session Capture-only.** The
//! layout is opencode's own and it moves between releases — a table renamed, a
//! column gone. None of that may fail a session, because the Capture is a
//! complete record on its own and a session with no Transcript has always been
//! an ordinary thing here (ADR 0006). So it is the deliberate failure mode:
//! this stops reading, says so in the log, and the session runs on untouched.
//! That covers the 1.x store this reader has left behind as much as the 3.x one
//! it has not met: neither holds the tables this asks for, and a Profile whose
//! opencode is still 1.x is refused at Start by name rather than read wrongly
//! here.
//!
//! **But not on the first refusal.** A store opencode has made and not yet
//! written its schema into refuses in the very words one whose shape has moved
//! does, and that store is a session's own a moment before it fills up — so
//! what is read as the shape is a store going on saying the same thing across
//! several polls, and one poll saying it is the moment. See [`GIVING_UP`].

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;
use serde_json::value::RawValue;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// One OpenCode session's records, read as far as they have been written.
pub(crate) struct Reader {
    /// The store itself: the database under the Profile's data directory, whose
    /// name the sandbox pinned so that this opens a file Verkstead chose rather
    /// than guessing which of opencode's several it is — see
    /// [`crate::sandbox`].
    database: PathBuf,

    /// The Worktree this Conversation's session was launched in, which is half
    /// of what says which session in the store is this one.
    worktree: PathBuf,

    /// And the moment it was launched, which is the other half — as
    /// milliseconds since the epoch, which is how the store keeps its own
    /// times.
    launched: i64,

    /// The connection, once one has been made. Lazy, so that a store which is
    /// not there yet costs nothing and an unreachable one fails at the query
    /// rather than at the open.
    reading: Option<SqlitePool>,

    /// Which of the store's sessions is this one, once it has been found.
    ///
    /// `None` for the first polls of a session's life, which is the store not
    /// existing yet and then the session row not being in it yet.
    session: Option<String>,

    /// And whether that id has been handed over yet — see
    /// [`Reader::found_itself`], which is what puts it on the record.
    ///
    /// True from the start for a reader made to **carry a session on**, whose id
    /// was on the record before this session was launched and is what the
    /// harness was told to resume.
    named: bool,

    /// The highest sequence number already taken, which is the cursor.
    taken: i64,

    /// How many polls running have found the store refusing the questions this
    /// build asks of it — see [`GIVING_UP`], which is what it takes for that to
    /// be the store's shape rather than the moment it was asked in.
    refused: u32,

    /// Whether this store turned out to be a shape this build cannot read, in
    /// which case nothing is asked of it again and the Capture is the whole
    /// record.
    unreadable: bool,
}

/// What the cursor is before anything has been taken.
///
/// One below the store's first message rather than zero: the sequence a
/// session's messages are numbered in is the session's own event count, which
/// starts at zero — so zero is a message that may have arrived rather than a
/// session nothing has been read from. (2.3.0 numbered the first message of a
/// session four, the three before it being events that are not messages, and a
/// cursor that assumed either number would be a cursor making opencode a
/// promise.)
const NOTHING_TAKEN: i64 = -1;

/// How many polls running have to be refused before the store is given up on.
///
/// **Because a store with nothing in it yet refuses exactly as one whose shape
/// has moved does.** SQLite answers a question about a table that is not there
/// under the same generic code as one about a table that was renamed — see
/// [`unknown_shape`] — and a database file exists from the moment opencode
/// opens it, which is a little before the schema inside it is committed. A
/// reader that gave up on the first refusal would land in that window on the
/// first session under a fresh Profile and leave it Capture-only for the whole
/// of its life, over a condition that was over in milliseconds.
///
/// So that window is waited out, and the polls behind it are what say this is
/// the store rather than the moment: they are half a second apart, so this is a
/// couple of seconds of a store going on saying the same thing. A shape that
/// really has moved says it on every poll there will ever be, and is given up
/// on two seconds later than it would have been — which costs a session nothing
/// at all, the records those polls would have taken not being there to take.
const GIVING_UP: u32 = 5;

impl Reader {
    /// Read the session that opened in `worktree` at or after `launched`, out
    /// of the store at `database`.
    pub(crate) fn of(database: PathBuf, worktree: PathBuf, launched: SystemTime) -> Reader {
        Reader {
            database,
            worktree,
            launched: to_the_second(launched),
            reading: None,
            session: None,
            named: false,
            taken: NOTHING_TAKEN,
            refused: 0,
            unreadable: false,
        }
    }

    /// And read the session `session` of that store, **past the record `taken`**
    /// — the reader of a session whose conversation is being carried on.
    ///
    /// Nothing is looked for: the session is the one the launch proved was in the
    /// store, and the cursor is where the session on the other machine left off,
    /// read before this one started (see [`crate::transcript::Carried`]). A reader
    /// that began at the store's first record would draw the whole of the crossed
    /// conversation onto this Event a second time.
    ///
    /// So the Worktree and the moment are nothing to it, neither being asked of a
    /// store whose session is in hand, and the name is already on the record: it
    /// is what the harness was told to resume.
    pub(crate) fn resuming(database: PathBuf, session: String, taken: i64) -> Reader {
        Reader {
            database,
            worktree: PathBuf::new(),
            launched: 0,
            reading: None,
            session: Some(session),
            named: true,
            taken,
            refused: 0,
            unreadable: false,
        }
    }

    /// The session said which row of the store is its own, so there is nothing
    /// to find — see [`crate::escapes`], and [`Reader::found_itself`], which is
    /// what goes on to put it on the record.
    ///
    /// **The finder stays**, and this is why it is not replaced: what says a
    /// session's own word is better than the finder's answer is that it is
    /// earlier and it is certain, rather than that the finder was wrong. A
    /// build that stops saying it, and an interface of one that never did, are
    /// a session the finder answers for exactly as it did before — see
    /// [`whose`].
    ///
    /// Ignored where a row is already in hand, which is the session being
    /// carried on: that one's row was settled before it was launched and the
    /// cursor into it with it, and a reader re-pointed at the row it is already
    /// reading would be told nothing it does not know. The word arrives on
    /// every report a session makes, so this is said many times over and takes
    /// the first.
    pub(crate) fn said_to_be(&mut self, session: &str) {
        if self.session.is_none() {
            self.session = Some(session.to_owned());
        }
    }

    /// The id the store turned out to have this session under, **the once**.
    ///
    /// opencode takes no session id at launch, so the Capture was opened under a
    /// name nothing ever uses and what identifies the session is the row it is
    /// in. The moment [`whose`] answers — or the session says so itself, which
    /// is sooner and surer, see [`Reader::said_to_be`] — that row's id is the
    /// session's name, the id `opencode --session` takes, and the caller puts it
    /// on the record. Which is what leaves a device that never ran the session
    /// able to carry its conversation on.
    ///
    /// `None` on every poll but that one: before the store answers there is no
    /// name to give, and afterwards it has already been written down.
    pub(crate) fn found_itself(&mut self) -> Option<String> {
        let session = self.session.clone().filter(|_| !self.named)?;

        self.named = true;

        Some(session)
    }

    /// Take whatever the session has written since the last poll, as the lines
    /// it goes on the Transcript as.
    ///
    /// Empty is the ordinary answer rather than a fault: a store that is not
    /// there yet, a session that has not been created in it yet, a poll the
    /// writer's lock came out on top of, a session that simply said nothing in
    /// the last half-second, and a session part way through saying something
    /// all come back with nothing.
    pub(crate) async fn take(&mut self) -> Vec<String> {
        if self.unreadable {
            return Vec::new();
        }

        match self.arrived().await {
            Ok(arrived) => {
                // Anything but a refusal is the store answering the questions
                // this build asks of it, so the polls that were refused before
                // it were the moment rather than the shape — see [`GIVING_UP`].
                self.refused = 0;

                arrived
            }
            Err(error) if unknown_shape(&error) => {
                self.refused += 1;

                if self.refused < GIVING_UP {
                    // A store opencode has made and not yet put its schema into
                    // refuses exactly as one whose shape has moved does, and
                    // that one is over in milliseconds — so what says which
                    // this is is whether it goes on saying it.
                    tracing::debug!(
                        error = ?error,
                        database = %self.database.display(),
                        refused = self.refused,
                        "an OpenCode session's store refused the questions this build asks \
                         of it, which is not yet its shape",
                    );

                    return Vec::new();
                }

                self.unreadable = true;

                tracing::warn!(
                    error = ?error,
                    database = %self.database.display(),
                    "this OpenCode session's store is not a shape this build can read, so \
                     the session's own record is its Capture alone",
                );

                Vec::new()
            }
            Err(error) => {
                // The writer holding the lock, or the file half-made. Both are
                // conditions of the moment rather than of the store, and the
                // next poll asks again.
                tracing::debug!(
                    error = ?error,
                    database = %self.database.display(),
                    "an OpenCode session's store could not be read this poll",
                );

                Vec::new()
            }
        }
    }

    /// The same, with what went wrong left to the caller to judge.
    async fn arrived(&mut self) -> Result<Vec<String>, sqlx::Error> {
        if !is_file(&self.database).await {
            // opencode makes its store when it starts rather than when it is
            // installed, and a Profile that has never run a session has none.
            // Nothing to say about it: the next poll looks again.
            return Ok(Vec::new());
        }

        let reading = match &self.reading {
            Some(reading) => reading.clone(),
            None => self.reading.insert(opened(&self.database)).clone(),
        };

        if self.session.is_none() {
            self.session = whose(&reading, &self.worktree, self.launched).await?;

            if let Some(session) = &self.session {
                tracing::debug!(
                    session,
                    worktree = %self.worktree.display(),
                    "an OpenCode session was found in its account's store",
                );
            }
        }

        let Some(session) = self.session.clone() else {
            return Ok(Vec::new());
        };

        let arrived = past(&reading, &session, self.taken).await?;

        if let Some(last) = arrived.last() {
            self.taken = last.seq;
        }

        Ok(arrived.iter().map(record).collect())
    }
}

/// Open the store to read it and nothing else.
///
/// **Read-only, and never opened eagerly.** Read-only because the database is
/// somebody else's and Verkstead is a reader of it (ADR 0006); lazily because
/// the store of a Profile whose first session is still starting does not exist
/// yet, and a connection made when there is something to read is one fewer
/// thing to get wrong when there is not.
///
/// One connection, because one poll of one session reads it and they are half a
/// second apart. And short waits on both halves of getting that connection,
/// because the loop that polls this is the loop that flushes the session's
/// Capture: a poll that waited out the default would stop a watched terminal
/// from moving for as long as it waited, where a poll that gives up asks again
/// on the next cadence and costs half a second.
fn opened(database: &Path) -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(database)
        .read_only(true)
        .create_if_missing(false)
        .busy_timeout(WAIT_FOR_THE_WRITER);

    SqlitePoolOptions::new()
        .max_connections(1)
        .acquire_timeout(WAIT_FOR_THE_WRITER)
        .connect_lazy_with(options)
}

/// How long a poll waits on a store somebody else is writing before it gives up
/// and asks again.
///
/// Under the cadence it is polled on, so that a poll blocked all the way
/// through is a poll that has finished by the time the next one is due.
const WAIT_FOR_THE_WRITER: Duration = Duration::from_millis(250);

/// The session `session` of the store at `database`, **brought onto this
/// device's `worktree`** and read as something a resume could carry on from:
/// the last record of it that crossed.
///
/// **The one write this module makes, and the only one Verkstead makes into
/// opencode's store.** Everything else here is a reader of somebody else's
/// database (ADR-0006), and this is the exception the arriving half of a
/// transfer needs: the memory sync carries the whole store, so the row for a
/// carried session lands still recording the *sending* device's Worktree — and
/// opencode resumes a session **in the directory that row names**. A resume
/// left alone would open in a directory this machine has not got.
///
/// **Measured on opencode 2.3.0, against the two other directories that store
/// records.** A session created in one directory, its row rewritten to a
/// second, was resumed by `--session` from a *third* — and it came up in the
/// second: the directory the row names beat both the directory opencode was
/// started in and the one the `project` row the session hangs off still named.
/// opencode said which itself, in the working directory of the environment
/// notice it wrote into the conversation and in what `pwd` answered under its
/// own shell tool. The 1.18.31 reading this replaces said the same, and now it
/// is this release's.
///
/// **One column, because one column is what says where the work is.** The row
/// keeps a second, relative spelling of its directory beside this one —
/// `path`, which 2.3.0 fills with the session's directory relative to its
/// project's worktree and leaves empty for a session at that root, which every
/// session Verkstead launches is. It is a key sessions are listed under rather
/// than a home: the same resume, run with a `path` left disagreeing with the
/// column beside it, came up where `directory` said and left `path` exactly as
/// it found it. So what is written is the column [`whose`] reads and nothing
/// else — the write has to land there, or an arrival would re-home a row
/// nothing goes on to look at. A narrower write is a smaller claim to know
/// somebody else's schema.
///
/// **And the cursor comes back with it**, read here rather than measured when
/// the store is first polled, for the reason a log's length is: a cursor taken
/// at the first poll would already have this session's own opening records
/// behind it, and the Transcript would begin part way through the turn.
///
/// `None` is every way this is not the resume's to make, and each of them is
/// Verkstead's own Resume with nothing written: a store that did not come
/// across, a store whose shape this build does not recognise — the failure mode
/// the whole module has, said here as a write refused rather than a read — and a
/// store holding no row of that id at all.
pub(crate) async fn carried(database: &Path, session: &str, worktree: &Path) -> Option<i64> {
    if !is_file(database).await {
        return None;
    }

    let writing = opened_to_write(database);
    let brought = brought(&writing, session, worktree).await;

    // Closed rather than dropped, because what comes next is opencode opening
    // the same database: a connection still open is a writer still holding it.
    writing.close().await;

    match brought {
        Ok(taken) => taken,

        Err(error) => {
            tracing::info!(
                error = ?error,
                database = %database.display(),
                session,
                "the store of a carried OpenCode session is not a shape this build can bring \
                 onto this device's Worktree, so the session is re-primed rather than resumed",
            );

            None
        }
    }
}

/// The write itself, with what went wrong left to the caller to judge — see
/// [`carried`], whose middle this is.
async fn brought(
    writing: &SqlitePool,
    session: &str,
    worktree: &Path,
) -> Result<Option<i64>, sqlx::Error> {
    // opencode's own spelling again, and the same column [`whose`] reads: the
    // day it moves is the day this write is refused and the resume falls
    // through, which is the failure this is written to have.
    //
    // And the path written the way opencode writes one — see [`as_opencode`].
    // A Windows row rewritten with this platform's own separators resumes
    // perfectly well (measured on 2.4.2, where a session re-homed onto a
    // backslashed path came up there and said so under its shell tool), so
    // this is not what makes the resume work: it is what leaves the row
    // reading as the rows opencode writes itself, beside the `project` and
    // `worktree` rows it is listed against.
    let brought = sqlx::query("UPDATE session_v2 SET directory = ? WHERE id = ?")
        .bind(as_opencode(worktree))
        .bind(session)
        .execute(writing)
        .await?;

    if brought.rows_affected() == 0 {
        // A store with no row of that id: the sync did not reach it, or the
        // session was never written down. Nothing was touched, there being
        // nothing to touch.
        return Ok(None);
    }

    let (taken,): (Option<i64>,) =
        sqlx::query_as("SELECT MAX(seq) FROM session_message WHERE session_id = ?")
            .bind(session)
            .fetch_one(writing)
            .await?;

    // A session whose messages did not cross is one whose whole conversation is
    // still to come, which is where a reader of it starts anyway.
    Ok(Some(taken.unwrap_or(NOTHING_TAKEN)))
}

/// Open the store to make that one write.
///
/// [`opened`]'s options but for the one that matters, and made in its own call
/// rather than by relaxing that one: a reader that could be handed a writable
/// connection by mistake is a reader that could write, and the whole of this
/// module but [`carried`] is a reader.
fn opened_to_write(database: &Path) -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(database)
        .read_only(false)
        .create_if_missing(false)
        .busy_timeout(WAIT_FOR_THE_WRITER);

    SqlitePoolOptions::new()
        .max_connections(1)
        .acquire_timeout(WAIT_FOR_THE_WRITER)
        .connect_lazy_with(options)
}

/// Which of the store's sessions is the one launched in `worktree` at or after
/// `launched`.
///
/// Two tests rather than one, because neither is enough on its own — this is
/// the Codex rollout finder's rule, said in SQL. The Worktree alone would find
/// whatever earlier session last worked in it, and the moment alone would find
/// whichever Conversation happened to start a session at the same time.
/// Together they are one session: one Conversation per Worktree and one session
/// per Conversation.
///
/// The newest of them where more than one matches, for the reason the rollout
/// finder takes the newest — see [`to_the_second`].
///
/// **And the session opencode started for itself, rather than one it started
/// under that.** A sub-agent's session records the same directory and is newer
/// than the session that spawned it, so it would win a race it is not in.
async fn whose(
    reading: &SqlitePool,
    worktree: &Path,
    launched: i64,
) -> Result<Option<String>, sqlx::Error> {
    // opencode's own spelling of its own store, which is why it is written out
    // rather than built: what this asks for is the columns that program named,
    // and the day one of them moves is the day this build stops recognising the
    // store — see [`unknown_shape`].
    let found: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM session_v2
          WHERE directory IN (?, ?) AND parent_id IS NULL AND time_created >= ?
          ORDER BY time_created DESC, id DESC
          LIMIT 1",
    )
    .bind(worktree.to_string_lossy().into_owned())
    .bind(as_opencode(worktree))
    .bind(launched)
    .fetch_optional(reading)
    .await?;

    Ok(found.map(|(id,)| id))
}

/// `worktree` written the way opencode writes a directory down.
///
/// **A path with the separators opencode uses rather than the ones this
/// platform does**, which on the two Unixes is the same string and on Windows
/// is not: measured on **2.4.2 on Windows**, a session started in
/// `C:\…\oc-probe\proj` recorded its directory as `C:/…/oc-probe/proj`, and
/// the `project` and `worktree` rows it hangs off spell it the same way. So a
/// finder holding this platform's spelling against that column matched nothing
/// there, for every session on the platform, silently.
///
/// Said as a second spelling to look for rather than as the only one, in both
/// places that ask. What opencode writes is opencode's to change, and a build
/// that knows only the shape it was read off is a build that stops finding
/// anything the day it changes — where one that asks for either goes on
/// finding the session whichever way the next release spells it.
///
/// Nothing here normalises what the *store* holds, which is the other way this
/// could have been written and is a claim this has no business making: two
/// directories of this machine that differ only in a separator are two
/// directories, and a query that rubbed that out would answer for the wrong
/// one.
fn as_opencode(worktree: &Path) -> String {
    worktree
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/")
}

/// The messages of `session` past the sequence number `taken`, in the order the
/// session wrote them — **as far as the first one it has not finished writing**.
///
/// Everything that has arrived rather than a page of it: what bounds a poll is
/// that the one before it was half a second ago.
///
/// **The stop is what makes the cursor honest**, and it is the whole of what a
/// store that rewrites a row costs. A row is handed over the once, so the poll
/// that catches a reply half-streamed has to hand over nothing rather than the
/// half of it — and it has to stop there rather than skip it, because a turn
/// typed at the prompt while the agent works is a settled row of a *higher*
/// sequence, and a cursor that jumped to it would leave the reply behind for
/// good.
///
/// **Which rows those are is asked of the store rather than worked out here.**
/// The payload still reaches the Transcript byte for byte and nothing here
/// reads one (ADR 0006): what the `CASE` adds is a column saying whether the
/// row is finished, which is the same kind of question as [`whose`]'s — which
/// rows are this poll's to take. The branches are tried in order, so a row that
/// is not an assistant's is never asked to be JSON at all.
///
/// **And a payload that is not JSON is finished**, which is the `json_valid`
/// branch and is there to keep this module's promise where it is hardest to
/// keep: `json_extract` does not answer null for one, it raises *malformed
/// JSON* — `SQLITE_ERROR`, which [`Reader::unknown_shape`] cannot tell from a
/// schema that has moved. Without the branch a single such row failed the whole
/// poll, so the records beside it were lost too, and five polls later the
/// session was Capture-only for the rest of its life over a store this build
/// reads perfectly well. Nothing has been seen writing one. What it answers is
/// that a record can arrive in a shape nothing knows how to draw and still
/// never be lost on the way in (ADR 0006) — a row nobody can parse is a row
/// nobody is waiting on either, so handing it over is also the right answer.
async fn past(
    reading: &SqlitePool,
    session: &str,
    taken: i64,
) -> Result<Vec<Message>, sqlx::Error> {
    let arrived: Vec<(String, i64, String, String, i64)> = sqlx::query_as(
        "SELECT id, seq, type, data,
                CASE WHEN type <> 'assistant' THEN 1
                     WHEN NOT json_valid(data) THEN 1
                     WHEN json_extract(data, '$.time.completed') IS NOT NULL THEN 1
                     ELSE 0 END
           FROM session_message
          WHERE session_id = ? AND seq > ?
          ORDER BY seq",
    )
    .bind(session)
    .bind(taken)
    .fetch_all(reading)
    .await?;

    let mut arrived: Vec<Message> = arrived
        .into_iter()
        .take_while(|(_, _, _, _, finished)| *finished == FINISHED)
        .map(|(id, seq, kind, payload, _)| Message {
            id,
            seq,
            kind,
            payload,
            parts: Vec::new(),
        })
        .collect();

    let Some(last) = arrived.last().map(|message| message.seq) else {
        return Ok(arrived);
    };

    for (message, part) in parted(reading, session, taken, last).await? {
        if let Some(whose) = arrived.iter_mut().find(|held| held.id == message) {
            whose.parts.push(part);
        }
    }

    Ok(arrived)
}

/// The parts of the messages this poll is taking — `taken` exclusive to `last`
/// inclusive — each with the message it belongs to, in the order opencode put
/// them in.
///
/// **Because the conversation moved out of the message row.** Read off
/// opencode **2.4.2 on Windows**, driven on the line Verkstead builds: an
/// assistant row's `content` is `[]` on every step, and what the model said is
/// a row of `session_part` apiece — a `reasoning`, a `text`, a `tool` carrying
/// its input and its answer or its error. 2.3.0 put all three inside the
/// message and left this table empty, which is what [`super::records`]'s own
/// header said; the table filling up is that release's `experimental.part_rows`
/// become how a release writes a conversation down.
///
/// So both shapes are read, and which a store holds is not something anybody
/// has to say: a release that writes parts has them here, one that does not
/// leaves this empty, and the renderer draws whichever it was handed. Neither
/// is parsed on the way through — a part's payload reaches the Transcript byte
/// for byte beside its message's, exactly as ADR-0006 asks.
///
/// **Bounded by the rows this poll took**, which is what keeps the stop in
/// [`past`] honest: a message still being written is left for the next poll,
/// and its parts are left with it rather than arriving under a step that is
/// not on the Transcript yet.
async fn parted(
    reading: &SqlitePool,
    session: &str,
    taken: i64,
    last: i64,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT part.message_id, part.data
           FROM session_part AS part
           JOIN session_message AS message ON message.id = part.message_id
          WHERE part.session_id = ? AND message.seq > ? AND message.seq <= ?
          ORDER BY message.seq, part.ordinal",
    )
    .bind(session)
    .bind(taken)
    .bind(last)
    .fetch_all(reading)
    .await
}

/// What the column above says about a row the session has finished writing.
const FINISHED: i64 = 1;

/// One message of the store, as far as this poll takes one.
struct Message {
    /// opencode's own id for it, which is what its parts are filed under. Not
    /// on the Transcript: what names a record there is its place in the
    /// session's sequence.
    id: String,

    /// Where it falls in the session's sequence, which is the cursor.
    seq: i64,

    /// The kind opencode filed it under.
    kind: String,

    /// Its payload, exactly as the store holds it.
    payload: String,

    /// And the payloads of its parts, in opencode's own order — empty on a
    /// release that keeps the conversation in the message. See [`parted`].
    parts: Vec<String>,
}

/// One record as it goes on the Transcript.
///
/// The payload exactly as the store holds it, with the two things around it
/// that a reader of the Transcript cannot work out for itself: the kind
/// opencode filed the record under, and its place in the session's sequence.
///
/// **The kind is the message's own `type` column** — `user`, `assistant`,
/// `idle` and the eight beside them — which is opencode's own word for the row
/// as `event.type` was before it. The two that are the conversation are the
/// two words Claude's lines carry, and the renderer is keyed on which *key* a
/// line writes its kind under rather than on the word, which is what leaves
/// that a collision of vocabularies and not of lines. None of the 1.x kinds,
/// which are all dotted, is any of these.
///
/// **The payload is spliced rather than parsed and written out again.** JSON
/// read into a value and serialised back is the same document and not the same
/// bytes — the keys come back in another order — and verbatim is the whole
/// bargain ADR 0006 makes. A payload that is not JSON at all is kept as the
/// text it is, for the other half of that bargain: a record can arrive in a
/// shape nothing knows how to draw, and it can never be lost on the way in.
fn record(message: &Message) -> String {
    let parts: Vec<Box<RawValue>> = message.parts.iter().map(|part| spliced(part)).collect();

    serde_json::to_string(&Record {
        kind: &message.kind,
        seq: message.seq,
        record: &spliced(&message.payload),
        parts: &parts,
    })
    .expect("a record of borrowed JSON serialises")
}

/// One payload as it goes on the line: the JSON it is, or the text it is where
/// it is not JSON at all — see [`record`], whose bargain this is.
fn spliced(payload: &str) -> Box<RawValue> {
    serde_json::from_str::<Box<RawValue>>(payload).unwrap_or_else(|_| {
        serde_json::value::to_raw_value(payload).expect("a string is a JSON document of its own")
    })
}

/// The line a record is written as — and the only thing this crate says about
/// the shape of an OpenCode Transcript, everything else about it being the
/// renderer's.
///
/// No `type` of its own, deliberately. The three backends before this one are
/// told apart by what their own lines carry, so a key of that name here would
/// be a fourth backend answering to the same question with somebody else's
/// vocabulary — see the render crate's `transcript` module.
#[derive(Serialize)]
struct Record<'a> {
    kind: &'a str,
    seq: i64,
    record: &'a RawValue,

    /// What the message is made of, where this release of opencode keeps that
    /// beside the message rather than inside it — see [`parted`].
    ///
    /// **Left off the line entirely where there are none**, which is what
    /// keeps a 2.3.0 store's lines the lines they were: the renderer reads the
    /// message's own content where no parts arrived, so a release that writes
    /// neither key draws exactly as it did before this.
    #[serde(skip_serializing_if = "<[Box<RawValue>]>::is_empty")]
    parts: &'a [Box<RawValue>],
}

/// Whether what came back says the store is a shape this build does not know,
/// rather than one it could not read at this moment.
///
/// The distinction is the whole of the Capture-only rule: a store that is
/// locked, half-made or not there yet is looked at again on the next poll, and
/// a store whose tables are not the tables this asks about is one to stop
/// asking. Both arrive as an error and only one of them is final.
///
/// **SQLite's own answer is what decides it.** A statement this build knows is
/// well formed, refused by the database itself — a table renamed, a column gone
/// — comes back under the generic error code, and every other code is a
/// condition rather than a shape: the file is not there, the writer holds the
/// lock, the disk said no. A column that is there but holds something this
/// cannot read out of it is the same finding said by the driver instead.
fn unknown_shape(error: &sqlx::Error) -> bool {
    match error {
        sqlx::Error::Database(refused) => primary(refused.code().as_deref()) == Some(SQLITE_ERROR),
        sqlx::Error::ColumnDecode { .. } | sqlx::Error::ColumnNotFound(_) => true,
        _ => false,
    }
}

/// The primary result code inside an extended one, which is its low byte.
///
/// The driver hands the code back as the decimal text of SQLite's *extended*
/// result code, and the extended codes are the primary one with a reason in the
/// high bits. What is being asked here is the primary question.
fn primary(code: Option<&str>) -> Option<i32> {
    Some(code?.parse::<i32>().ok()? & 0xff)
}

/// SQLite's generic error, which is what a statement no schema can answer comes
/// back as.
const SQLITE_ERROR: i32 = 1;

/// A moment in the milliseconds the store keeps its own times in, floored to
/// the whole second it fell in.
///
/// The second of slack is the rollout finder's, for the same reason and against
/// a different clock: there, a coarse filesystem stamps a log written a moment
/// after launch with the second the session started in. Here the two clocks are
/// the same machine's, and the slack costs nothing while keeping the two
/// finders reading alike. What it can let in is a session of this Worktree's
/// that ended in the very second this one started, and the finder takes the
/// newest of what it finds anyway.
fn to_the_second(moment: SystemTime) -> i64 {
    match moment.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(since) => (since.as_secs() as i64) * 1_000,
        // A clock before the epoch is a machine with no clock set. Nothing in
        // the store can be older than that, so everything in it is this
        // session's to consider and the Worktree is left to say which.
        Err(_) => 0,
    }
}

/// Whether there is a file at `path`, asked without blocking the loop doing the
/// asking.
async fn is_file(path: &Path) -> bool {
    tokio::fs::metadata(path)
        .await
        .is_ok_and(|found| found.is_file())
}

#[cfg(test)]
mod tests {
    use sqlx::Executor;
    use sqlx::sqlite::SqliteJournalMode;

    use super::*;

    /// A store shaped the way opencode 2 shapes one, as far as this reads it:
    /// the row per session, the row per message within it, and the row per
    /// piece of a message beside that.
    ///
    /// **The parts table is here whichever release a test is standing in for**,
    /// because it is there in both: 2.3.0 ships it empty and 2.4.2 fills it, so
    /// a fixture without it would be a store neither release writes and would
    /// prove the parts query against nothing. Which release a test is about is
    /// said by whether it puts rows in it.
    ///
    /// The columns this asks for, and one it does not: `path`, the relative
    /// spelling of a session's directory that 2.3.0 keeps beside the absolute
    /// one. It is here because the one write this module makes has to be proved
    /// to leave the rest of a row alone, and a column beside the written one is
    /// the detectable form of that — see
    /// [`the_one_write_an_arrival_makes_names_one_column`]. Nothing beyond those:
    /// what the rest of that database holds is opencode's business, and a
    /// fixture that copied it would be this build claiming to know more of
    /// somebody else's schema than it reads.
    async fn store(at: &Path) -> SqlitePool {
        let writing = SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(at)
                .create_if_missing(true)
                // The mode opencode keeps its own store in, so that what these
                // read is a database of the shape the real one is.
                .journal_mode(SqliteJournalMode::Wal),
        )
        .await
        .unwrap();

        writing
            .execute(
                "CREATE TABLE session_v2 (
                     id           TEXT PRIMARY KEY,
                     parent_id    TEXT,
                     directory    TEXT NOT NULL,
                     path         TEXT,
                     time_created INTEGER NOT NULL
                 );
                 CREATE TABLE session_message (
                     id         TEXT PRIMARY KEY,
                     session_id TEXT NOT NULL,
                     type       TEXT NOT NULL,
                     seq        INTEGER NOT NULL,
                     data       TEXT NOT NULL
                 );
                 CREATE TABLE session_part (
                     message_id TEXT NOT NULL,
                     session_id TEXT NOT NULL,
                     ordinal    INTEGER NOT NULL,
                     type       TEXT NOT NULL,
                     call_id    TEXT,
                     data       TEXT NOT NULL,
                     PRIMARY KEY (message_id, ordinal)
                 );",
            )
            .await
            .unwrap();

        writing
    }

    /// A session opencode opened in `directory` at `created`.
    async fn opened(writing: &SqlitePool, session: &str, directory: &Path, created: i64) {
        sqlx::query(
            "INSERT INTO session_v2 (id, parent_id, directory, time_created)
             VALUES (?, NULL, ?, ?)",
        )
        .bind(session)
        .bind(directory.to_string_lossy().into_owned())
        .bind(created)
        .execute(writing)
        .await
        .unwrap();
    }

    /// And the relative spelling of its directory, which 2.3.0 fills in for a
    /// session opened under a project's root rather than at it.
    ///
    /// Written on its own because no session Verkstead launches has one — a
    /// Worktree is a project root — and what it is here for is the rest of the
    /// row: see [`the_one_write_an_arrival_makes_names_one_column`].
    async fn stale(writing: &SqlitePool, session: &str, path: &str) {
        sqlx::query("UPDATE session_v2 SET path = ? WHERE id = ?")
            .bind(path)
            .bind(session)
            .execute(writing)
            .await
            .unwrap();
    }

    /// And a message it wrote inside one.
    async fn wrote(writing: &SqlitePool, session: &str, seq: i64, kind: &str, data: &str) {
        sqlx::query(
            "INSERT INTO session_message (id, session_id, type, seq, data) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(format!("msg_{session}_{seq}"))
        .bind(session)
        .bind(kind)
        .bind(seq)
        .bind(data)
        .execute(writing)
        .await
        .unwrap();
    }

    /// And a piece of one, written beside it the way opencode 2.4.2 writes what
    /// the model said.
    async fn said_inside(writing: &SqlitePool, session: &str, seq: i64, ordinal: i64, data: &str) {
        sqlx::query(
            "INSERT INTO session_part (message_id, session_id, ordinal, type, data)
             VALUES (?, ?, ?, json_extract(?, '$.type'), ?)",
        )
        .bind(format!("msg_{session}_{seq}"))
        .bind(session)
        .bind(ordinal)
        .bind(data)
        .bind(data)
        .execute(writing)
        .await
        .unwrap();
    }

    /// And the row rewritten where it stands, which is how opencode writes an
    /// assistant message as the step it records goes on.
    async fn rewrote(writing: &SqlitePool, session: &str, seq: i64, data: &str) {
        sqlx::query("UPDATE session_message SET data = ? WHERE session_id = ? AND seq = ?")
            .bind(data)
            .bind(session)
            .bind(seq)
            .execute(writing)
            .await
            .unwrap();
    }

    /// An assistant message part way through a step, and the same one finished:
    /// what says which it is is `time.completed`, and nothing else in it has
    /// to differ for the reader to tell them apart.
    const STREAMING: &str =
        r#"{"time":{"created":1795865422575},"content":[{"type":"text","text":"Two files: "}]}"#;
    const FINISHED_STEP: &str = r#"{"time":{"created":1795865422575,"completed":1795865424337},"content":[{"type":"text","text":"Two files: 04-render.md and 05-summaries.md."}]}"#;

    /// The moment a session under test was launched, and the same moment in the
    /// milliseconds the store keeps.
    fn launched() -> (SystemTime, i64) {
        let launched = SystemTime::now();
        let millis = launched
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;

        (launched, millis)
    }

    /// Two OpenCode sessions started near-together in two Worktrees write into
    /// one store, and each reader takes its own.
    ///
    /// Which is the whole of what identifying a session is for. Verkstead runs
    /// as many sessions at once as the machine will take, and a Profile is one
    /// account — so two of them writing into the same database, seconds apart,
    /// is the ordinary case rather than the awkward one.
    #[tokio::test]
    async fn two_sessions_in_two_worktrees_each_take_their_own_records() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();

        let rate = PathBuf::from("/srv/worktrees/rate-limiting");
        let tables = PathBuf::from("/srv/worktrees/tables");

        opened(&writing, "ses_rate", &rate, now).await;
        opened(&writing, "ses_tables", &tables, now + 20).await;

        wrote(&writing, "ses_rate", 4, "user", r#"{"text":"Of rate."}"#).await;
        wrote(
            &writing,
            "ses_tables",
            4,
            "user",
            r#"{"text":"Of tables."}"#,
        )
        .await;

        let mut of_rate = Reader::of(database.clone(), rate, launched);
        let mut of_tables = Reader::of(database, tables, launched);

        assert_eq!(
            of_rate.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"Of rate."}}"#.to_owned()],
            "the session in the rate-limiting Worktree should take the messages of \
             the session opened there",
        );
        assert_eq!(
            of_tables.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"Of tables."}}"#.to_owned()],
            "and the one beside it should take the other's",
        );
    }

    /// And a Worktree worked in before is not this session's: the same
    /// Conversation resumed is a second session in the same directory, and what
    /// tells the two apart is when each of them was created.
    #[tokio::test]
    async fn a_session_from_before_this_one_started_is_not_the_one_followed() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_earlier", &worktree, now - 600_000).await;
        wrote(
            &writing,
            "ses_earlier",
            4,
            "user",
            r#"{"text":"An hour ago."}"#,
        )
        .await;

        let mut reader = Reader::of(database.clone(), worktree.clone(), launched);

        assert!(
            reader.take().await.is_empty(),
            "a session that was already in the store when this one started is not \
             the session this one is writing",
        );

        opened(&writing, "ses_now", &worktree, now).await;
        wrote(&writing, "ses_now", 4, "user", r#"{"text":"Just now."}"#).await;

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"Just now."}}"#.to_owned()],
            "and the one created after it is",
        );
    }

    /// A session opencode started under this one is not this one. It records the
    /// same directory and is newer, so nothing but its parentage keeps it out of
    /// a race it is not in.
    #[tokio::test]
    async fn a_session_started_under_this_one_is_not_the_one_followed() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;
        wrote(&writing, "ses_own", 4, "user", r#"{"text":"My own."}"#).await;

        sqlx::query(
            "INSERT INTO session_v2 (id, parent_id, directory, time_created)
             VALUES (?, ?, ?, ?)",
        )
        .bind("ses_under")
        .bind("ses_own")
        .bind(worktree.to_string_lossy().into_owned())
        .bind(now + 1_000)
        .execute(&writing)
        .await
        .unwrap();

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"My own."}}"#.to_owned()],
            "the session Verkstead launched is the one followed, rather than the \
             newer one it started under itself",
        );
    }

    /// The cursor: each poll takes what has arrived past the highest sequence
    /// already taken, and nothing it has taken before.
    #[tokio::test]
    async fn a_second_poll_takes_only_the_records_that_arrived_since_the_first() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;
        wrote(&writing, "ses_own", 0, "user", r#"{"at":0}"#).await;
        wrote(&writing, "ses_own", 1, "idle", r#"{"at":1}"#).await;

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![
                r#"{"kind":"user","seq":0,"record":{"at":0}}"#.to_owned(),
                r#"{"kind":"idle","seq":1,"record":{"at":1}}"#.to_owned(),
            ],
            "the first poll takes the session's messages from its beginning, which \
             is the message numbered zero rather than the one numbered one",
        );

        assert!(
            reader.take().await.is_empty(),
            "a poll that arrived before the session said anything more takes \
             nothing rather than the message again",
        );

        wrote(&writing, "ses_own", 2, "user", r#"{"at":2}"#).await;

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":2,"record":{"at":2}}"#.to_owned()],
            "and the poll after that takes what arrived since, and only that",
        );
    }

    /// A reply the session is still writing is not a turn yet, and the poll
    /// that catches it takes nothing rather than half of it.
    ///
    /// Which is the whole of what a store that rewrites a row costs. opencode
    /// writes an assistant message as the step opens and rewrites that one row
    /// as the words stream and as each tool answers, so a reader that handed
    /// the row over as it found it would put a fragment on the Transcript and
    /// then the whole sentence again beside it.
    #[tokio::test]
    async fn a_reply_the_session_is_still_writing_is_not_taken_until_it_is_finished() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;
        wrote(
            &writing,
            "ses_own",
            4,
            "user",
            r#"{"text":"The task files?"}"#,
        )
        .await;
        wrote(&writing, "ses_own", 7, "assistant", STREAMING).await;

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"The task files?"}}"#.to_owned()],
            "the turn put to the session is written once and lands at once, and \
             the reply being streamed after it is not on the Transcript yet",
        );

        rewrote(&writing, "ses_own", 7, FINISHED_STEP).await;

        assert_eq!(
            reader.take().await,
            vec![format!(
                r#"{{"kind":"assistant","seq":7,"record":{FINISHED_STEP}}}"#
            )],
            "and the poll after the step finished takes it, the once",
        );

        assert!(
            reader.take().await.is_empty(),
            "a row already taken is not taken again",
        );
    }

    /// And the reading **stops** at the reply rather than stepping over it: a
    /// turn typed at the prompt while the agent works is a finished row of a
    /// higher sequence, and a cursor that jumped to it would leave the reply
    /// behind for good.
    #[tokio::test]
    async fn a_turn_put_while_a_reply_is_unfinished_does_not_carry_the_cursor_past_it() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;
        wrote(&writing, "ses_own", 7, "assistant", STREAMING).await;
        wrote(
            &writing,
            "ses_own",
            9,
            "user",
            r#"{"text":"And the summaries?"}"#,
        )
        .await;

        let mut reader = Reader::of(database, worktree, launched);

        assert!(
            reader.take().await.is_empty(),
            "the turn put while the reply was still being written waits with it, \
             rather than being drawn before the reply it answers",
        );

        rewrote(&writing, "ses_own", 7, FINISHED_STEP).await;

        assert_eq!(
            reader.take().await,
            vec![
                format!(r#"{{"kind":"assistant","seq":7,"record":{FINISHED_STEP}}}"#),
                r#"{"kind":"user","seq":9,"record":{"text":"And the summaries?"}}"#.to_owned(),
            ],
            "and the poll after the reply finished takes the two in the order the \
             session wrote them",
        );
    }

    /// A step whose pieces opencode wrote as rows of their own takes them with
    /// it, in the order they were written — which is the whole conversation on
    /// a 2.4.x store, the message row itself holding an empty `content`.
    #[tokio::test]
    async fn a_step_whose_pieces_are_rows_of_their_own_takes_them_with_it() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;

        wrote(&writing, "ses_own", 4, "user", r#"{"text":"How many?"}"#).await;
        wrote(&writing, "ses_own", 5, "assistant", EMPTY_STEP).await;

        said_inside(
            &writing,
            "ses_own",
            5,
            0,
            r#"{"type":"reasoning","text":"Counting them."}"#,
        )
        .await;
        said_inside(
            &writing,
            "ses_own",
            5,
            1,
            r#"{"type":"text","text":"Two of them."}"#,
        )
        .await;

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![
                r#"{"kind":"user","seq":4,"record":{"text":"How many?"}}"#.to_owned(),
                format!(
                    r#"{{"kind":"assistant","seq":5,"record":{EMPTY_STEP},"parts":[{{"type":"reasoning","text":"Counting them."}},{{"type":"text","text":"Two of them."}}]}}"#
                ),
            ],
            "the step's own pieces should ride on its line, in opencode's order, \
             and the turn beside it should carry none",
        );
    }

    /// And the pieces of a step the session is still writing stay behind with
    /// it: a part is taken when the message it is part of is, so a step still
    /// streaming cannot put half its words on the Transcript ahead of itself.
    #[tokio::test]
    async fn the_pieces_of_an_unfinished_step_wait_with_it() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_own", &worktree, now).await;

        wrote(&writing, "ses_own", 5, "assistant", STREAMING).await;
        said_inside(
            &writing,
            "ses_own",
            5,
            0,
            r#"{"type":"text","text":"Two files: "}"#,
        )
        .await;

        let mut reader = Reader::of(database, worktree, launched);

        assert!(
            reader.take().await.is_empty(),
            "a step still being written is not taken, and neither is the piece of \
             it that has arrived",
        );

        rewrote(&writing, "ses_own", 5, EMPTY_STEP).await;
        said_inside(
            &writing,
            "ses_own",
            5,
            1,
            r#"{"type":"text","text":"04 and 05."}"#,
        )
        .await;

        assert_eq!(
            reader.take().await,
            vec![format!(
                r#"{{"kind":"assistant","seq":5,"record":{EMPTY_STEP},"parts":[{{"type":"text","text":"Two files: "}},{{"type":"text","text":"04 and 05."}}]}}"#
            )],
            "and the poll after it finished takes the step with both of them",
        );
    }

    /// A session whose directory opencode wrote in its own spelling is still
    /// this session's.
    ///
    /// **Which on Windows is not this platform's spelling.** Read off opencode
    /// **2.4.2 there**: a session started in `C:\…\proj` records
    /// `C:/…/proj`, so a finder holding a Windows `PathBuf` against that column
    /// matched nothing at all, for every session on the platform. See
    /// [`as_opencode`].
    #[cfg(windows)]
    #[tokio::test]
    async fn a_session_opencode_spelled_its_directory_its_own_way_is_still_found() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from(r"C:\srv\worktrees\rate-limiting");

        // opencode's own, rather than this platform's: the row as 2.4.2 writes
        // one.
        opened(
            &writing,
            "ses_own",
            Path::new("C:/srv/worktrees/rate-limiting"),
            now,
        )
        .await;

        wrote(&writing, "ses_own", 4, "user", r#"{"text":"Of rate."}"#).await;

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"Of rate."}}"#.to_owned()],
            "the session should be found whichever way opencode spelled the \
             directory it opened in",
        );
    }

    /// An assistant step as opencode 2.4.2 writes one: everything about the
    /// step, and an empty `content`, what was said being the rows beside it.
    const EMPTY_STEP: &str = r#"{"time":{"created":1795865422575,"completed":1795865424337},"agent":"build","content":[]}"#;

    /// A payload reaches the Transcript byte for byte, keys in the order the
    /// store wrote them, which is what parsing it and writing it out again would
    /// have lost.
    #[test]
    fn a_records_payload_goes_on_the_transcript_as_the_store_holds_it() {
        let payload = r#"{"time":{"created":1795865422575},"agent":"build","content":[{"type":"text","text":"Reading the brief."}]}"#;

        assert_eq!(
            record(&message(9, "assistant", payload, &[])),
            format!(r#"{{"kind":"assistant","seq":9,"record":{payload}}}"#),
            "and a message whose release keeps its pieces inside it carries no \
             `parts` key at all",
        );
    }

    /// And a message whose pieces are rows of their own carries them beside it,
    /// each byte for byte and in opencode's own order — which is how a 2.4.x
    /// store's conversation reaches the Transcript at all.
    #[test]
    fn the_parts_of_a_message_go_on_the_line_beside_it() {
        let payload = r#"{"time":{"created":1,"completed":2},"agent":"build","content":[]}"#;
        let reasoning = r#"{"type":"reasoning","text":"Two files to read."}"#;
        let text = r#"{"type":"text","text":"Two files: 04 and 05."}"#;

        assert_eq!(
            record(&message(7, "assistant", payload, &[reasoning, text])),
            format!(
                r#"{{"kind":"assistant","seq":7,"record":{payload},"parts":[{reasoning},{text}]}}"#
            ),
        );
    }

    /// And a payload that is not JSON at all is kept as the text it is. A record
    /// can arrive in a shape nothing knows how to draw; it can never be lost on
    /// the way in (ADR 0006).
    #[test]
    fn a_payload_that_is_not_json_is_kept_rather_than_dropped() {
        assert_eq!(
            record(&message(9, "idle", "not json at all", &[])),
            r#"{"kind":"idle","seq":9,"record":"not json at all"}"#,
        );
    }

    /// One message as the store handed it over, for the three tests above.
    fn message(seq: i64, kind: &str, payload: &str, parts: &[&str]) -> Message {
        Message {
            id: format!("msg_{seq}"),
            seq,
            kind: kind.to_owned(),
            payload: payload.to_owned(),
            parts: parts.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    /// And the same payload **through the store**, which is where it has to
    /// hold: the test above hands [`record`] a message the reader already took,
    /// and what takes one asks SQLite which rows are finished.
    ///
    /// `json_extract` does not answer null for a payload that is not JSON — it
    /// raises *malformed JSON*, which is `SQLITE_ERROR`, which
    /// [`Reader::unknown_shape`] reads as a schema that has moved. So one such
    /// row would take the whole session Capture-only for the rest of its life
    /// and name it in the log as a store this build cannot read, against this
    /// module's own promise. Nothing has been seen writing one; the promise is
    /// what is under test.
    #[tokio::test]
    async fn an_assistant_row_that_is_not_json_is_handed_over_rather_than_read_as_a_moved_shape() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_rate", &worktree, now).await;
        wrote(&writing, "ses_rate", 4, "user", r#"{"text":"Of rate."}"#).await;
        wrote(&writing, "ses_rate", 5, "assistant", "not json at all").await;

        let mut reader = Reader::of(database, worktree, launched);

        assert_eq!(
            reader.take().await,
            vec![
                r#"{"kind":"user","seq":4,"record":{"text":"Of rate."}}"#.to_owned(),
                r#"{"kind":"assistant","seq":5,"record":"not json at all"}"#.to_owned(),
            ],
            "a row whose payload is not JSON is handed over as the text it is, \
             and the records beside it with it",
        );

        for _ in 0..GIVING_UP {
            assert!(
                reader.take().await.is_empty(),
                "and taken once, so there is nothing left to take",
            );
        }

        assert!(
            !reader.unreadable,
            "and it is not a store of a shape nobody knows",
        );
    }

    /// A store of a shape this build does not know leaves the session
    /// Capture-only: nothing is taken, nothing is asked of it again, and the
    /// session itself is untouched.
    #[tokio::test]
    async fn a_store_this_build_cannot_read_leaves_the_session_capture_only() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");

        let writing = SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(&database)
                .create_if_missing(true),
        )
        .await
        .unwrap();

        // The store opencode 1.x kept, which is the whole class said as the one
        // shape this build will actually meet: the database is there and
        // readable, its tables are named a release ago, and the questions this
        // asks of it have no answer. A Profile still on that opencode is
        // refused at Start by name; a store left behind by one is this.
        writing
            .execute(
                "CREATE TABLE session (
                     id           TEXT PRIMARY KEY,
                     parent_id    TEXT,
                     directory    TEXT NOT NULL,
                     time_created INTEGER NOT NULL
                 );
                 CREATE TABLE event (
                     id           TEXT PRIMARY KEY,
                     aggregate_id TEXT NOT NULL,
                     seq          INTEGER NOT NULL,
                     type         TEXT NOT NULL,
                     data         TEXT NOT NULL
                 );",
            )
            .await
            .unwrap();

        let (launched, _) = launched();
        let mut reader = Reader::of(
            database,
            PathBuf::from("/srv/worktrees/rate-limiting"),
            launched,
        );

        assert!(
            reader.take().await.is_empty(),
            "a store whose shape this build does not know hands back no records",
        );
        assert!(
            !reader.unreadable,
            "and one poll saying so is not the shape yet — see [`GIVING_UP`], and \
             the test below this one for what that poll is otherwise",
        );

        for _ in 1..GIVING_UP {
            assert!(reader.take().await.is_empty());
        }

        assert!(
            reader.unreadable,
            "but a store going on saying it is, and is not asked again — the \
             Capture being the session's whole record from here",
        );
    }

    /// And the reason it takes more than one: the store opencode has just made
    /// and not yet put its schema into refuses in the very words the store above
    /// does.
    ///
    /// That is every session's own store for the moment between opencode opening
    /// the file and committing what goes in it, and a reader that gave up there
    /// would leave the first session under a fresh Profile Capture-only for the
    /// whole of its life over a condition that was over in milliseconds.
    #[tokio::test]
    async fn a_store_with_nothing_in_it_yet_is_not_a_store_of_a_shape_nobody_knows() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");

        // The file as opencode leaves it in the instant after opening it: there,
        // readable, and holding none of the tables that are about to go in.
        SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(&database)
                .create_if_missing(true),
        )
        .await
        .unwrap();

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let mut reader = Reader::of(database.clone(), worktree.clone(), launched);

        assert!(
            reader.take().await.is_empty(),
            "there is nothing in it to read",
        );
        assert!(
            !reader.unreadable,
            "and a store the schema has not landed in yet is not one this build \
             cannot read",
        );

        let writing = store(&database).await;
        opened(&writing, "ses_own", &worktree, now).await;
        wrote(&writing, "ses_own", 4, "user", r#"{"text":"My own."}"#).await;

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"My own."}}"#.to_owned()],
            "so the poll after the schema landed reads the session, as it would \
             have if this one had never looked early",
        );
    }

    /// Where a store that is not there yet is asked again on the next poll. That
    /// is every session's first seconds — opencode writes its database when it
    /// starts rather than when it is installed.
    #[tokio::test]
    async fn a_store_that_is_not_there_yet_is_looked_at_again() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");

        let (launched, now) = launched();
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let mut reader = Reader::of(database.clone(), worktree.clone(), launched);

        assert!(
            reader.take().await.is_empty(),
            "there is nothing to read before opencode has written anything",
        );
        assert!(
            !reader.unreadable,
            "and a store that has not appeared yet is not a store of a shape this \
             build cannot read",
        );

        let writing = store(&database).await;
        opened(&writing, "ses_own", &worktree, now).await;
        wrote(&writing, "ses_own", 4, "user", r#"{"text":"My own."}"#).await;

        assert_eq!(
            reader.take().await,
            vec![r#"{"kind":"user","seq":4,"record":{"text":"My own."}}"#.to_owned()],
            "and the poll after it appeared reads it",
        );
    }

    /// The whole of a session's row, as a test that cares what the one write
    /// left behind reads it: where opencode says the work is, and the relative
    /// spelling it keeps beside that.
    ///
    /// Through the module's own read-only opener, `super::opened` — the name is
    /// taken in here by the helper that writes a row, which is why it is
    /// spelled out.
    async fn homed(database: &Path, session: &str) -> (String, Option<String>) {
        let reading = super::opened(database);
        let found: (String, Option<String>) =
            sqlx::query_as("SELECT directory, path FROM session_v2 WHERE id = ?")
                .bind(session)
                .fetch_one(&reading)
                .await
                .unwrap();

        reading.close().await;

        found
    }

    /// **The one write an arrival makes names one column**, and the cursor comes
    /// back with it: a carried session's row is brought onto this device's
    /// Worktree, and the resume that follows opens where the work now is.
    ///
    /// The row lands as the memory sync leaves it — recording the Worktree on
    /// the machine the work has left, which is a directory this device has not
    /// got — and what comes back is the highest sequence that crossed, so the
    /// Transcript of the session about to be launched opens after the
    /// conversation it is picking up rather than repeating it.
    ///
    /// **And `path` is what says the write is narrow.** 2.3.0 keeps the
    /// session's directory relative to its project's worktree there, and it is
    /// a key sessions are listed under rather than a home: a resume reads the
    /// column beside it, and one run with the two disagreeing came up where
    /// `directory` said. So it stands here for the rest of the row — a column
    /// the write would be touching if it named more than the one it does.
    #[tokio::test]
    async fn the_one_write_an_arrival_makes_names_one_column() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (_, now) = launched();
        let left = PathBuf::from("/srv/worktrees/rate-limiting");
        let landed = PathBuf::from("/home/you/worktrees/verkstead-rate-limiting");

        opened(&writing, "ses_carried", &left, now).await;
        stale(&writing, "ses_carried", "crates/server").await;
        wrote(
            &writing,
            "ses_carried",
            4,
            "user",
            r#"{"text":"Rate limiting"}"#,
        )
        .await;
        wrote(
            &writing,
            "ses_carried",
            7,
            "assistant",
            r#"{"time":{"created":1,"completed":2},"content":[]}"#,
        )
        .await;
        writing.close().await;

        assert_eq!(
            carried(&database, "ses_carried", &landed).await,
            Some(7),
            "the cursor that crossed is the highest sequence in the row, so the \
             resumed session's Transcript opens after the conversation it is \
             carrying on",
        );

        assert_eq!(
            homed(&database, "ses_carried").await,
            (
                landed.display().to_string(),
                Some("crates/server".to_owned()),
            ),
            "and the row says the Worktree the work is now in — the one column a \
             resume is resolved against, with the relative spelling beside it \
             exactly as opencode left it",
        );
    }

    /// And the Worktree it writes there is spelled the way opencode spells one.
    ///
    /// **Which is a Windows question**, this platform's separator being the one
    /// opencode does not use: measured on **2.4.2**, every row it writes itself
    /// spells a directory with forward slashes, and so do the `project` and
    /// `worktree` rows the session is listed against. A row rewritten with
    /// backslashes resumes perfectly well — the same 2.4.2 came up in a
    /// backslashed directory and said so under its shell tool — so this is the
    /// row reading as opencode's own rather than the resume depending on it.
    #[cfg(windows)]
    #[tokio::test]
    async fn an_arrival_spells_the_worktree_the_way_opencode_spells_one() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (_, now) = launched();
        let landed = PathBuf::from(r"C:\srv\worktrees\verkstead-rate-limiting");

        opened(
            &writing,
            "ses_carried",
            Path::new("D:/elsewhere/rate-limiting"),
            now,
        )
        .await;
        writing.close().await;

        assert_eq!(
            carried(&database, "ses_carried", &landed).await,
            Some(NOTHING_TAKEN),
            "a session whose messages did not cross is one whose conversation is \
             still to come",
        );

        assert_eq!(
            homed(&database, "ses_carried").await.0,
            "C:/srv/worktrees/verkstead-rate-limiting",
            "and the row names this device's Worktree in opencode's own spelling",
        );
    }

    /// And a store the sync did not reach is a store nothing is written into:
    /// no row of that id is Verkstead's own Resume with the session re-primed,
    /// which is what every other way of not finding a record comes to.
    #[tokio::test]
    async fn a_store_holding_no_row_of_that_session_is_left_as_it_is() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (_, now) = launched();
        let left = PathBuf::from("/srv/worktrees/rate-limiting");

        opened(&writing, "ses_somebody_elses", &left, now).await;
        writing.close().await;

        assert_eq!(
            carried(
                &database,
                "ses_never_crossed",
                Path::new("/home/you/worktrees/verkstead-rate-limiting"),
            )
            .await,
            None,
            "a session the store holds no row of is one there is nothing to \
             resume against",
        );

        assert_eq!(
            homed(&database, "ses_somebody_elses").await,
            (left.display().to_string(), None),
            "and the rows that are there are untouched: the write names a session \
             rather than a store",
        );
    }

    /// And a store whose shape this build does not know is one the write is
    /// refused against, which leaves the row alone and the session re-primed.
    #[tokio::test]
    async fn a_store_this_build_cannot_write_leaves_the_row_alone() {
        let account = tempfile::tempdir().unwrap();
        let database = account.path().join("opencode.db");
        let writing = store(&database).await;

        let (_, now) = launched();

        opened(
            &writing,
            "ses_carried",
            Path::new("/srv/worktrees/rate-limiting"),
            now,
        )
        .await;

        // The one change that is the whole class: the column the resume is
        // resolved against, under a name this build does not ask for.
        writing
            .execute("ALTER TABLE session_v2 RENAME COLUMN directory TO cwd")
            .await
            .unwrap();
        writing.close().await;

        assert_eq!(
            carried(
                &database,
                "ses_carried",
                Path::new("/home/you/worktrees/verkstead-rate-limiting"),
            )
            .await,
            None,
            "a store this build cannot bring onto this device's Worktree is one \
             the resume falls through on rather than one it writes into blind",
        );
    }
}

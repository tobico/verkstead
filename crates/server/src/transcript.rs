//! Following the record a session keeps of its own conversation, and putting
//! every line of it on the Transcript as it is written.
//!
//! The record is the agent's own, in the agent's own format, and Verkstead is a
//! reader of it rather than a party to it. So it is found rather than computed:
//! working out where the backend would have put it means reimplementing a
//! private algorithm belonging to somebody else's program (ADR 0006).
//!
//! **Four of the five backends keep a file of lines, and one keeps a
//! database** — see [`Following`]. What that changes is the bookkeeping and
//! nothing else: a file is followed by remembering how far into it the reading
//! got, a store by remembering the last record taken, and both take what has
//! arrived since the last poll. opencode's half of it is [`crate::records`].
//!
//! **How it is found is the backend's own** — see [`Search`]. Claude Code takes
//! the name Verkstead gave the session before it started it (see
//! [`crate::sessions`]) and writes a file called that, so its log is a lookup
//! inside the Agent Profile's `projects` directory, or the session root's own
//! where the Profile shares no memory. Codex takes no session id at
//! all, so nothing known before it starts names its log: what identifies a
//! rollout is what the session wrote in it about itself, which is the Worktree
//! it opened in — so the session's log is the one naming this Worktree that
//! appeared after this session was launched. Grok Build takes one too, so its
//! log is a lookup again — of a directory called the name, inside a directory
//! grok named by encoding the working directory, which is why the store is
//! walked rather than the encoding reproduced. opencode takes none either and
//! keeps no file: the session to follow is the row of its account's database
//! that records this Worktree and was created after this session was launched,
//! which is Codex's rule against a store of another shape. And the Antigravity
//! CLI takes none and keeps both: an index of its conversations, asked as
//! opencode's store is, and a file of lines per conversation named for the id
//! the index answers — see [`Brain`] and [`crate::summaries`].
//!
//! **A harness a plugin declares finds and reads its own**: its component's
//! `parse-transcript` is handed the account's root, the session id where the
//! line named one, the Worktree and the launch, and a cursor, and answers with
//! what is past the cursor in the kinds the Transcript pane draws and a cursor
//! to carry on from — see [`crate::harness::plugged::Entries`]. Those go to
//! the store as lines the render crate wrote the shape of rather than any
//! harness's own.
//!
//! **And what the search finds is what gives the two unnamed backends their
//! names.** Codex and opencode each choose their own, so the Capture is opened
//! under a name nothing ever uses — and a rollout names *itself*, in the line the
//! finder is reading anyway, while a store answers with the id of the row the
//! finder matched. A plugin harness taking none is the same again, its
//! component answering with the id its record gives. So the moment the record is found, the id it turns out to be
//! of goes on the record beside the session, where the id Verkstead picked would
//! have gone for the backends that take one. Which is what lets a machine that
//! never ran the session carry its conversation on: the resume is by that id and
//! nothing else. See [`names_itself`] and [`found_in_the_store`].
//!
//! **And a session continuing an earlier one's conversation is followed from
//! where that one left off.** A resumed session appends to the log it is resuming,
//! so nothing is looked for at all: the log is the one the launch proved was
//! there, and the following of it opens at the end of what crossed — see
//! [`Carried`]. Each Event holds its own session's words, so a Tail that began at
//! the top would draw the same conversation twice across the two machines.
//!
//! **Which is the one thing here that writes into a harness's own store**, and it
//! is two of the four that need it. A store keyed by the directory a session ran
//! in arrives from another machine still keyed by that machine's own path for it,
//! and a harness that resolves a resume against that path would never look where
//! the sync put the record — so before the log of a carried Grok session is
//! anything to resume against, the directory holding it is moved under this
//! store's own name for this Worktree (see [`relocated`]), and before a carried
//! OpenCode session is, the directory its row records is brought onto this
//! device's Worktree (see [`records::carried`]). Grok's is still the store's own
//! directories saying which name to use: what the reader never does is compute
//! one. opencode's is one column of one row, and nothing else of that database is
//! ever written.
//!
//! Lines go to the store exactly as they were written, and nothing here parses
//! one — a database's records included, which reach it as their payload
//! verbatim with the kind and the sequence the store filed them under around
//! it. That is what holds the coupling to somebody else's file format down to
//! whoever renders it: a format that changes can leave a line nothing knows how
//! to draw, and it can never lose what was said. What is read back out of a
//! batch on its way past is the two things the Timeline row is summarised by —
//! the last thing the agent said, and how many turns the batch was — and both
//! are read by the crate with the parser in it rather than here. So is the one
//! line of a rollout that says whose session it is, for the same reason: the
//! shape of somebody else's file is known in one place.
//!
//! Both are kept as the log is followed rather than worked out when the row is
//! read. A Timeline is read every time an open page hears the world moved, and
//! a count taken then would be every line of every session's log parsed to draw
//! one row of it.
//!
//! Following is plain polling, on the cadence the byte relay already flushes on
//! — the relay is awake on that interval anyway, and a file watcher would be a
//! second mechanism to get wrong for a file the same loop is already waiting on.
//!
//! A session that writes no record is followed the same way and stores nothing.
//! That is the stub agents the test suite runs, every backend that keeps no such
//! record, every session Verkstead could not name, and every store of a shape
//! this build cannot read: all of them are read back off the Capture instead,
//! which is a complete record on its own.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sqlx::SqlitePool;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, BufReader};
use verkstead_schema::Nudge;

use crate::nudge::Nudges;
use crate::records;
use crate::store;

/// One session's record, read as far as it has been written.
///
/// The whole of what following means is remembering where it got to: the record
/// is added to while a session runs, and each poll takes what has arrived since
/// the last one.
pub(crate) struct Tail {
    /// Whose session it is. Kept because what a Nudge about the Transcript has
    /// to say is where it moved (ADR-0009), and the log itself says nothing
    /// about that.
    conversation: i64,

    /// How this session's record is found — see [`Search`].
    search: Search,

    /// The record itself, once it has been found, and how far it has been
    /// followed — see [`Following`]. A session writes its record when it starts
    /// talking rather than when it starts, so the first few polls of a real
    /// session ordinarily find nothing.
    following: Following,

    /// Lines that are whole and not yet stored. Kept rather than dropped where
    /// the store refuses them, for the reason the Capture's flush keeps its own:
    /// a store that is briefly unwritable should cost latency rather than a hole
    /// in a record nothing can go back and fill.
    pending: Vec<String>,

    /// The last thing the agent said in its own words, as far as the log has
    /// been followed. What the Timeline row reads — see
    /// [`crate::capture::Reading::summary`].
    ///
    /// `None` until it says something, which is most of a session's first
    /// minute and the whole of a session whose backend keeps no log.
    latest: Option<String>,

    /// How many turns the conversation has taken, as far as the log has been
    /// followed — the other half of what the row reads.
    ///
    /// Kept as it goes rather than counted on the way out, for the reason the
    /// line count is: a Timeline is read every time an open page hears the
    /// world moved, and a count worked out then would be every line of every
    /// session's log parsed to draw one row. Each batch is read once, here, by
    /// the loop that was following the log anyway.
    ///
    /// `None` until a line reaches the Transcript, which is what says there is
    /// no Transcript to count: a session whose backend keeps no log stays at
    /// `None` for its whole life, and its row shows no metric at all.
    turns: Option<i64>,

    /// The name the session said for itself before there was anything to tell
    /// it to — see [`Tail::said_its_name`].
    ///
    /// A session reports its state as it starts and its record is looked for
    /// half a second later, so the first report may well land before there is a
    /// reader to hand it to. Held here until the next poll rather than dropped,
    /// because the whole point of the word is that it is early.
    said: Option<String>,
}

/// How a session's own record of itself is found.
///
/// Five backends, five answers, and the difference between them is not an
/// implementation detail. Claude takes the name Verkstead gave the session and
/// writes a file called that, so its log is a lookup. Codex takes no session id
/// at launch at all — so nothing Verkstead knows before the session starts
/// names its log, and what identifies it afterwards is what the session wrote
/// about itself: the Worktree it opened in, in a file that appeared after it
/// was launched. Grok Build takes one as Claude does, so its log is named again
/// — but it is a file of a fixed name inside a directory called the name, and
/// what that directory sits in is grok's own encoding of the working directory.
/// opencode takes none either, and keeps no log at all: it writes its sessions
/// into a database, and the one to follow is found in it the way a rollout is —
/// see [`crate::records`]. **Or it is not found but said**, opencode being the
/// one backend that reports which row is its own on its terminal, which is
/// sooner and surer than any finder: see [`Tail::said_its_name`], and
/// [`crate::escapes`]. The Antigravity CLI takes none and finds its
/// conversation as opencode's is found, in an index, and then keeps a log
/// named for it as Claude does — see [`Brain`].
pub(crate) enum Search {
    /// Claude's: the Profile's directory of projects, and the name Verkstead
    /// gave the session, which is what the file is called.
    Named {
        projects: PathBuf,
        session: String,

        /// And where the copy under this Worktree's own entry would be, which
        /// is the copy preferred where the store holds more than one of them —
        /// see [`named`]. Empty for a session with no Worktree, which is a
        /// session that never starts.
        belongs: PathBuf,
    },

    /// Codex's: the account's store of rollouts, the Worktree this session is
    /// working in, and the moment it was launched — see [`rollout`].
    Rollout {
        sessions: PathBuf,
        worktree: PathBuf,
        launched: SystemTime,
    },

    /// Grok Build's: the account's store of sessions, and the name Verkstead
    /// gave this one, which is what the directory holding its log is called —
    /// see [`updates`].
    Updates { sessions: PathBuf, session: String },

    /// OpenCode's: the database its account or its root keeps its sessions in,
    /// the Worktree this session is working in, and the moment it was launched.
    /// Codex's rule against a store that is not a file of lines — see
    /// [`crate::records`]. The last two are what the reader falls back on: a
    /// session that said which row is its own is read out of that row and these
    /// are never asked.
    Records {
        database: PathBuf,
        worktree: PathBuf,
        launched: SystemTime,
    },

    /// The Antigravity CLI's: the conversation is found as opencode's session
    /// is, by its Worktree and its moment in an index agy keeps, and its log is
    /// then a lookup by the id the index answered with — see [`Brain`].
    Brain(Brain),

    /// A plugin harness's: whatever its component's `parse-transcript` answers
    /// for the session, the finding as well as the reading being the export's
    /// — see [`crate::harness::plugged::Entries`].
    Parsed(crate::harness::plugged::Reader),

    /// And nowhere at all, for a session there is nothing to look for. Nothing
    /// is looked for and the Capture is the whole record, which is ADR-0006's
    /// rule for a session with no log, unchanged.
    Nowhere,
}

/// What codex calls the directory it keeps its rollouts under, inside the one
/// directory its account is.
///
/// Named because it is somebody else's spelling, the same bargain the
/// usage-limit phrase and the idle signature make: one place to edit when it
/// moves.
const ROLLOUTS: &str = "sessions";

/// And what grok calls the directory it keeps its sessions under, inside the one
/// directory its account is.
///
/// The same word as [`ROLLOUTS`] and a constant of its own, because it is a
/// second backend's spelling of its own store rather than the same store: one of
/// the two moving is not both of them moving.
const SESSIONS: &str = "sessions";

/// What grok calls the log itself, inside the directory named for the session.
///
/// The authoritative record of the conversation, and the only file in there that
/// is: `summary.json` beside it is the store's index entry, and the rest is the
/// session's own furniture — its plan, its rewind points, its raw chat history.
const UPDATES: &str = "updates.jsonl";

/// And what grok leaves the working directory itself in, beside the sessions it
/// grouped under it, where the group's own name could not be the encoded path.
///
/// Read in one place — [`stands_for`], which is what says which group a Worktree's
/// sessions belong in — and named here beside the two spellings above it for their
/// reason: it is somebody else's, and one place to edit when it moves.
const CWD: &str = ".cwd";

impl Tail {
    /// Follow the record of the session named `session`, run under `profile`
    /// for `conversation` in `worktree`, and started at `launched`.
    ///
    /// The last two are what the two backends that take no session id are found
    /// *by*, and are nothing to the two that name their own: a Codex or an
    /// OpenCode session with neither is a session with nothing to look for —
    /// see [`Search`]. `home` is the Conversation's own, which is where a root
    /// a session was built is on the host — see [`crate::sandbox::Home`].
    ///
    /// **And `carried` is the record a resumed session is already part way
    /// through** — see [`Carried`]. A session continuing the conversation an
    /// earlier one was having appends to that one's log, so nothing is looked
    /// for: the log is the one the launch proved was there, and the following of
    /// it opens at the end of what the session on the other machine wrote. Each
    /// Event holds its own session's words, and a Tail that began at the top
    /// would write the whole of the crossed conversation onto this one.
    pub(crate) fn of(
        conversation: i64,
        profile: &store::Profile,
        session: &str,
        worktree: Option<&Path>,
        launched: SystemTime,
        home: &crate::sandbox::Home,
        carried: Option<Carried>,
    ) -> Tail {
        if let Some(carried) = carried {
            return Tail {
                conversation,
                // Nothing to look for, the record being in hand: the search is
                // what finds one, and this one was found before the session
                // started.
                search: Search::Nowhere,
                following: match carried {
                    Carried::Log { log, read } => Following::Log(Log {
                        log,
                        read,
                        partial: Vec::new(),
                    }),

                    Carried::Records {
                        database,
                        session,
                        taken,
                    } => Following::Records(records::Reader::resuming(database, session, taken)),

                    // Read again by the export, by the id it was found under
                    // and past where it read to before the session started.
                    Carried::Entries { session, cursor } => {
                        match search(profile, &session, worktree, launched, home) {
                            Search::Parsed(reader) => Following::Entries(Box::new(
                                crate::harness::plugged::Entries::resuming(
                                    reader,
                                    session,
                                    Some(cursor),
                                ),
                            )),
                            _ => Following::Looking,
                        }
                    }
                },
                pending: Vec::new(),
                latest: None,
                turns: None,
                said: None,
            };
        }

        Tail {
            conversation,
            search: search(profile, session, worktree, launched, home),
            following: Following::Looking,
            pending: Vec::new(),
            latest: None,
            turns: None,
            said: None,
        }
    }

    /// The last thing the agent said, for whoever is summarising the session.
    pub(crate) fn latest(&self) -> Option<&str> {
        self.latest.as_deref()
    }

    /// How many turns are on the Transcript, for the same summary — `None`
    /// where there is no Transcript at all.
    pub(crate) fn turns(&self) -> Option<i64> {
        self.turns
    }

    /// The session said what its harness is keeping it under, which on the one
    /// backend that says so is how its record is identified — see
    /// [`crate::escapes`].
    ///
    /// Said to the reader of the store, which is what both finds the row and
    /// hands the id over to be written down; held until there is one where the
    /// first report arrived before the first poll. Nothing to any other
    /// backend: four of the five either name their own session or find it in a
    /// file, and none of them says a word about it on its terminal.
    pub(crate) fn said_its_name(&mut self, session: &str) {
        match &mut self.following {
            Following::Records(records) => records.said_to_be(session),
            Following::Looking => self.said = Some(session.to_owned()),
            Following::Log(_) => {}
            // And nothing to a plugin harness either: its component answers with
            // the session it read, so there is nothing here to hold for it.
            Following::Entries(_) => {}
        }
    }

    /// Take whatever the session has written since the last poll, and put the
    /// whole lines of it on the Transcript.
    ///
    /// Whether [`Tail::latest`] moved on, so that whoever is summarising the
    /// session writes a row only where there is a new one to write.
    pub(crate) async fn poll(&mut self, pool: &SqlitePool, nudges: &Nudges, event_id: i64) -> bool {
        if matches!(self.following, Following::Looking) {
            self.following = self.find(pool, event_id).await;

            // And the moment a rollout is found is the moment its session has a
            // name: codex takes none at launch, so the log is found rather than
            // named, and the id it turns out to be of is written down here — see
            // [`declares`]. Once, because a Tail looks only until it finds one.
            if let (Search::Rollout { .. }, Following::Log(log)) = (&self.search, &self.following) {
                names_itself(pool, event_id, &log.log).await;
            }

            // And a name the session said before there was a reader to say it
            // to goes to the one that has just been made — see
            // [`Tail::said_its_name`]. Dropped where what was made reads
            // something other than a store, there being no row for it to name.
            let said = self.said.take();

            if let (Some(said), Following::Records(records)) = (said, &mut self.following) {
                records.said_to_be(&said);
            }
        }

        let arrived = match &mut self.following {
            Following::Looking => Vec::new(),
            Following::Log(log) => log.take().await,
            Following::Entries(entries) => {
                let arrived = entries.take().await;

                // And a plugin harness that names itself has a name the
                // moment its record says what it is — the same once.
                if let Some(session) = entries.found_itself() {
                    named_by_its_harness(pool, event_id, &session).await;
                }

                arrived
            }

            Following::Records(records) => {
                let arrived = records.take().await;

                // And the moment the store answers to a session is the moment
                // that session has a name: opencode takes none at launch either,
                // so the row is found rather than named and the id it turns out
                // to be under is written down here. Once, the reader saying so
                // on the poll that found it and no other.
                if let Some(session) = records.found_itself() {
                    found_in_the_store(pool, event_id, &session).await;
                }

                arrived
            }
        };

        self.pending.extend(arrived);

        self.store(pool, nudges, event_id).await
    }

    /// Look for the session's own record, and hand back the following of it.
    ///
    /// [`Following::Looking`] is the ordinary answer for most of a session's
    /// life: it is a session that has not written anything yet, a backend whose
    /// record is not looked for, and a Profile directory that has never been
    /// used. None of the three is worth saying anything about, which is why
    /// nothing here is logged.
    ///
    /// A store is the exception, and it is not one: there is nothing to look
    /// for, because what is looked for is inside the database rather than
    /// beside it, and the reader does its own finding on every poll until it
    /// finds its session — see [`crate::records`].
    async fn find(&mut self, pool: &SqlitePool, event_id: i64) -> Following {
        match &mut self.search {
            Search::Nowhere => Following::Looking,
            Search::Named {
                projects,
                session,
                belongs,
            } => following(named(projects, session, belongs).await),
            Search::Rollout {
                sessions,
                worktree,
                launched,
            } => following(rollout(sessions, worktree, *launched).await),
            Search::Updates { sessions, session } => following(updates(sessions, session).await),
            Search::Brain(brain) => following(brain.looked(pool, event_id).await),
            // Nothing to look for, the export doing its own finding on every
            // poll — as a store's reader does.
            Search::Parsed(reader) => Following::Entries(Box::new(
                crate::harness::plugged::Entries::of(reader.clone()),
            )),
            Search::Records {
                database,
                worktree,
                launched,
            } => Following::Records(records::Reader::of(
                database.clone(),
                worktree.clone(),
                *launched,
            )),
        }
    }
}

/// How the record of `session`, run under `profile`, is found — see
/// [`Tail::of`].
///
/// Asked of the harness rather than assumed of every one: where a backend puts
/// its record, and what it calls it, is that backend's own business, and a
/// backend arriving with an answer of its own gives it there — see
/// [`crate::harness::Harness::search`].
///
/// Nowhere for a harness this server has not got, whose sessions it never
/// launches.
fn search(
    profile: &store::Profile,
    session: &str,
    worktree: Option<&Path>,
    launched: SystemTime,
    home: &crate::sandbox::Home,
) -> Search {
    crate::harness::of(profile.agent_type()).map_or(Search::Nowhere, |harness| {
        harness.search(
            harness.directory(&profile.account),
            profile.memory,
            home,
            session,
            worktree,
            launched,
        )
    })
}

/// What a session's own record turned out to be, and how far it has been
/// followed.
///
/// The two shapes a backend keeps one in. Three of the four write a file of
/// lines and are followed by remembering how far into it the reading got; the
/// fourth writes a database and is followed by remembering which record was the
/// last taken. Both are the same bargain — take what has arrived since last
/// time — and neither's bookkeeping means anything to the other.
enum Following {
    /// Nothing found yet, which every poll looks again for.
    Looking,

    /// A log file, and how far into it has been read.
    Log(Log),

    /// A session inside a store, and how far its records have been taken.
    Records(records::Reader),

    /// A plugin harness's record as its component reads it, and how many of
    /// its entries have been taken.
    Entries(Box<crate::harness::plugged::Entries>),
}

/// A found log, read as far as it has been written.
struct Log {
    /// The file itself.
    log: PathBuf,

    /// How much of it has been read.
    read: u64,

    /// The beginning of a line whose end has not been written yet.
    ///
    /// A poll lands wherever the session had got to, which is regularly the
    /// middle of a line — and half a line is not something to keep, because a
    /// reader would take it for a whole one. Held in bytes rather than text
    /// because the same cut goes through characters as well as lines.
    ///
    /// Nothing bounds it but the line itself. A cap would have to either lose
    /// bytes or store a torn line, and both are worse than holding one line of
    /// a file the agent wrote.
    partial: Vec<u8>,
}

/// A log that was looked for, as something to follow.
fn following(found: Option<PathBuf>) -> Following {
    match found {
        Some(log) => Following::Log(Log {
            log,
            read: 0,
            partial: Vec::new(),
        }),
        None => Following::Looking,
    }
}

impl Log {
    /// Read what has been appended since last time, and hand back the lines of
    /// it that are finished.
    async fn take(&mut self) -> Vec<String> {
        let Ok(mut file) = tokio::fs::File::open(&self.log).await else {
            // The file was there when it was found and is not now, which is a
            // Profile directory something else is tidying. The next poll looks
            // again.
            return Vec::new();
        };

        if file
            .seek(std::io::SeekFrom::Start(self.read))
            .await
            .is_err()
        {
            return Vec::new();
        }

        let mut arrived = Vec::new();

        if let Err(error) = file.read_to_end(&mut arrived).await {
            tracing::warn!(
                error = ?error,
                log = %self.log.display(),
                "reading a session's log failed",
            );
            return Vec::new();
        }

        self.read += arrived.len() as u64;
        self.partial.extend_from_slice(&arrived);

        let mut lines = Vec::new();

        // A line ends at its newline, and the newline is the framing rather than
        // anything the agent said — so it is what the line is split on and the
        // only byte not kept. Decoded a whole line at a time, which is also what
        // keeps a character the read cut in half out of the store.
        while let Some(ends) = self.partial.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.partial.drain(..=ends).collect();

            lines.push(String::from_utf8_lossy(&line[..ends]).into_owned());
        }

        lines
    }
}

impl Tail {
    /// Put the finished lines on the Transcript, and tell whoever is watching
    /// that they are there.
    ///
    /// One Nudge for the batch, because that is all there is to say: it names
    /// the Transcript and the Conversation it moved in, and a second one would
    /// name the same two things again.
    ///
    /// Whether the batch moved what the Timeline row shows — something the
    /// agent said, or turns to add to the count. A batch of nothing but the
    /// backend's own bookkeeping has moved neither.
    async fn store(&mut self, pool: &SqlitePool, nudges: &Nudges, event_id: i64) -> bool {
        if self.pending.is_empty() {
            return false;
        }

        match store::append_transcript(pool, event_id, &self.pending).await {
            Err(error) => {
                tracing::error!(error = ?error, event_id, "keeping a session's Transcript failed");
                false
            }
            Ok(()) => {
                let said = latest(&self.pending);
                let counted = verkstead_render::turns(&self.pending) as i64;

                // The count starts at the first batch that lands rather than at
                // the Tail: what `Some` says is that there is a Transcript, and
                // there is one from the moment a line is on it.
                *self.turns.get_or_insert(0) += counted;

                let moved = said.is_some() || counted > 0;

                if said.is_some() {
                    self.latest = said;
                }

                self.pending.clear();
                nudges.announce(Nudge::Transcript {
                    conversation: self.conversation,
                });

                moved
            }
        }
    }
}

/// The record a **resumed** session is already part way through: the log the
/// harness goes on appending to, and how much of it the session on the other
/// machine wrote.
///
/// Read before the session starts rather than measured when the log is first
/// polled, and that is the whole point of it being a value: a length taken at the
/// first poll would already have this session's opening lines in it, and the
/// Transcript would begin part way through the turn.
///
/// **And it is what keeps the account watchers honest across a carry-on.** The
/// sign-out a run stopped on and the window it ran out in are both written in
/// the log the resumed session is appending to, and both are read there — so an
/// offset is the difference between a session reading what it said and a session
/// reading what the one before it said. See [`crate::signouts`] and
/// [`crate::limits`].
///
/// **What it cannot answer for is a line drawn afresh into the opening**, which
/// is in front of every reading however that reading began. The sign-out's is
/// read in the log alone and is therefore the offset's to answer; the window's
/// banner is read on the terminal and the frame besides, and is answered by the
/// watcher's own latch instead — see [`crate::limits::Having`].
///
/// **Two shapes, for the two shapes a backend keeps a record in** — see
/// [`Following`], whose pair these are the crossed halves of. A file of lines is
/// carried on from a byte offset into it; a store is carried on from the last
/// record of the session that crossed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Carried {
    /// A log file, where the launch found it, and how far into it the session on
    /// the other machine had got.
    Log {
        /// The log itself.
        log: PathBuf,

        /// And how much of it crossed, which is where this session's Transcript
        /// opens.
        read: u64,
    },

    /// A session inside a store, and the last record of it that crossed.
    Records {
        /// The database, where the launch proved the session was in it.
        database: PathBuf,

        /// Which session of that store it is, which is the id the harness is
        /// told to resume.
        session: String,

        /// And the highest sequence number already in it, which is where this
        /// session's Transcript opens.
        taken: i64,
    },

    /// A plugin harness's record, read by its component, and where its
    /// reading of it had got to before the session started — see
    /// [`crate::harness::plugged::Entries`].
    Entries {
        /// The id the record was found under, which is the one the harness is
        /// told to resume.
        session: String,

        /// And the cursor its last answer gave, which is where this session's
        /// Transcript opens.
        cursor: String,
    },
}

/// Why a carried conversation has no record to be resumed against — see
/// [`carried`].
///
/// **Both are Verkstead's own Resume, and they are not the same sentence.** What
/// the human sees either way is a session appearing, so the arrival says on the
/// Timeline which of the two it was: a record that is not there and a record
/// that is there more than once are one outcome and two reasons. See
/// [`crate::carrying::Instead`], which writes each of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Missing {
    /// Nowhere the harness's own resume would read it: a store that did not come
    /// across, a session nothing in the store answers to, and a log the
    /// filesystem would not move under the entry it has to be under.
    Nowhere,

    /// There more than once, and nothing says which of the copies is the
    /// conversation — ones that have gone different ways, and ones a copy of
    /// which could not be read — so nothing here picks one of them to be
    /// carried on. See [`the_whole_of_it`].
    Diverged,
}

/// The log of the session named `session`, as something a session launched under
/// `profile` could carry on from — see [`Carried`].
///
/// **Four harnesses, and each looks for its record the way its own resume does.**
/// Claude's is the lookup the Transcript makes, and filed under this Worktree's
/// own entry where it is under another one — see [`filed`]. Grok Build's arrives
/// still filed under the *sending* device's name for the *sending* device's
/// Worktree, so it is relocated before there is anything here to resume against
/// — see [`relocated`]. Codex's is filed
/// by the date it was written rather than by anywhere, so it crosses to the same
/// relative path it left and nothing has to be put right — but nothing names it
/// either, codex having taken no session id at launch, so it is **searched for by
/// the id it gives itself**: see [`declares`], and [`in_the_store`]. And
/// OpenCode's is not a log at all but a row of the one database its account keeps,
/// which crosses whole — so what is looked for is the row, and what has to be put
/// right is the directory it records, opencode resuming a session in the directory
/// its row names rather than in the one it was started in. See
/// [`records::carried`].
///
/// **[`Missing::Nowhere`] is a log that is not there**, and that is the answer a
/// Conversation whose store did not come across gets. Claude's store crosses as a
/// labelled part that each machine names its own path for, so it usually lands
/// under this device's own encoding of this device's Worktree path with nothing
/// further to do — and where this device's Worktree is named differently from the
/// one the session ran in, the part the device holding the account answered with
/// is the entry *its* store keeps this Conversation's logs under, so the log
/// lands here under this Worktree's entry all the same — see
/// [`crate::peer::memory`]. Proved rather than assumed, which is what this call
/// is, and filed under this Worktree's entry where it is anywhere else — see
/// [`filed`]. Grok's answer is the same word with its own relocation in front of
/// it.
///
/// **And [`Missing::Diverged`] is a log that is there more than once**, which is
/// a store an older Verkstead wrote: a copy carried home under the entry for one
/// name while the device that ran it kept its own under another. One that holds
/// every other is the conversation and is carried on from; copies nothing says
/// that of are Verkstead's own Resume, with the Timeline saying no more than
/// that — see [`the_whole_of_it`].
///
/// **The entry rather than the whole of `projects/`**, though claude itself would
/// look further: a session id is resolved across every entry claude can see
/// (checked against claude 2.1.330, which resumes a log filed under another
/// directory's entry). What it can see from inside the sandbox is the two entries
/// the root joins, the Repo's and this Worktree's, so the account's other entries
/// are the account's and not the session's — and a log proved to be there that
/// claude then cannot find is a launch that dies, where one found to be missing is
/// Verkstead's own Resume started straight away. Grok is stricter again, and that
/// is what its relocation is for: it resolves a resume against the directory it is
/// started in, so a log filed anywhere else in the store is a log it will not find.
/// Codex is Claude's way and further: a rollout named on its line is read out of
/// the store wherever it sits and whatever directory it records — checked against
/// codex 0.155.1, which resumed a rollout recording another machine's path from a
/// directory that machine never had.
///
/// `worktree` is the directory the session about to be launched runs in, which is
/// the path the relocation names its destination by. A Conversation with none never
/// reaches a launch at all — see [`crate::sessions::Sessions::start`].
pub(crate) async fn carried(
    profile: &store::Profile,
    session: &str,
    worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    // A harness this server has not got is a record there is nothing here to
    // look for at all — read as nowhere, which is where every other record
    // nothing can find falls.
    let Some(harness) = crate::harness::of(profile.agent_type()) else {
        return Err(Missing::Nowhere);
    };

    harness
        .carried(
            harness.directory(&profile.account),
            profile.memory,
            session,
            worktree,
            home,
        )
        .await
}

/// Claude's log of `session`, under the account at `claude_dir` — see
/// [`carried`], which is every harness's.
///
/// Filed under this Worktree's own entry, which is what tells one copy of the
/// log from another where the store holds more than one — see [`filed`], whose
/// [`Missing`] says whether there was no record at all or one that diverged.
pub(crate) async fn claude_carried(
    claude_dir: &Path,
    memory: bool,
    session: &str,
    worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    as_far_as_it_got(
        filed(
            &claude_projects(claude_dir, memory, home),
            session,
            &crate::sandbox::root::worktree_entry(crate::platform::Platform::HERE, worktree),
        )
        .await?,
    )
    .await
}

/// Grok Build's, moved under this Worktree's own name for it first.
pub(crate) async fn grok_carried(
    account: &Path,
    memory: bool,
    session: &str,
    worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    as_far_as_it_got(
        relocated(&grok_sessions(account, memory, home), session, worktree)
            .await
            .ok_or(Missing::Nowhere)?,
    )
    .await
}

/// Codex's, picked out of the one flat directory of rollouts by the id it
/// names for itself.
pub(crate) async fn codex_carried(
    account: &Path,
    memory: bool,
    session: &str,
    _worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    as_far_as_it_got(
        in_the_store(&codex_rollouts(account, memory, home), session)
            .await
            .ok_or(Missing::Nowhere)?,
    )
    .await
}

/// OpenCode's, which is rows in a store rather than a log: the row is brought
/// onto this device's Worktree before anything resumes against it — see
/// [`records::carried`].
pub(crate) async fn opencode_carried(
    account: &Path,
    memory: bool,
    session: &str,
    worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    let database = opencode_database(account, memory, home);
    let taken = records::carried(&database, session, worktree)
        .await
        .ok_or(Missing::Nowhere)?;

    Ok(Carried::Records {
        database,
        session: session.to_owned(),
        taken,
    })
}

/// The Antigravity CLI's, whose conversation database has to be there before
/// its log is worth reading.
pub(crate) async fn agy_carried(
    account: &Path,
    memory: bool,
    session: &str,
    _worktree: &Path,
    home: &crate::sandbox::Home,
) -> Result<Carried, Missing> {
    let store = agy_store(account, memory, home);

    if !is_file(&store.join(AGY_CONVERSATIONS).join(format!("{session}.db"))).await {
        return Err(Missing::Nowhere);
    }

    as_far_as_it_got(agy_log(&store, session)).await
}

/// A log that is there, as the record a resumed session is already part way
/// through: the file and how much of it crossed.
///
/// The length is taken here rather than at the first poll for [`Carried`]'s
/// reason. [`Missing::Nowhere`] is a log that went between being found and being
/// measured, which is the fallback like every other way of not finding one.
async fn as_far_as_it_got(log: PathBuf) -> Result<Carried, Missing> {
    let read = tokio::fs::metadata(&log)
        .await
        .map_err(|_| Missing::Nowhere)?
        .len();

    Ok(Carried::Log { log, read })
}

/// The log of a carried Claude session, **under the entry of `projects` this
/// Worktree's sessions are filed under** — moved there first where it is under
/// another one.
///
/// **Because inside the sandbox that entry and the Repo's are all there is.** The
/// root joins two entries of the account's `projects/` and no others — see
/// [`crate::sandbox::root`] — so a log under any third one is in the account and
/// nowhere claude can see it, and `--resume` refuses with *No conversation found*.
/// It is where a log lands whenever the Worktree here is named differently from
/// the one the session ran in: the bound device names the part it is sent off
/// the stem the *sending* device's Worktree carries, and a branch renamed after
/// its Worktree was cut lands as a checkout named for the new name. So the
/// session ran in `worktrees/verkstead-limits`, its log came home under that
/// entry, and the work landed in `worktrees/verkstead-rate-limiting`.
///
/// **The log moves rather than being copied**, as Grok's does: a log in two places
/// is a conversation appended to in one of them, and the Tail that writes the
/// Transcript down looks the log up by name wherever in the store it is, which
/// is [`named`]. The session's own directory beside the log, its subagents'
/// logs and the tool output it kept, goes with it where there is one — over the
/// directory this entry already holds, which is the opening's and holds nothing
/// the one coming does, see [`beside_the_log`]; one that will not move is said
/// in the log and left, the resume standing on the log alone.
///
/// **And one log is what the store is left holding**, which is the other half of
/// the same rule. A store written by an older Verkstead holds two: the copy a
/// session wrote here before the work moved, and the one that came home under the
/// entry for the name the Worktree had on the machine it ran on. So every copy of
/// it is looked for rather than the first one taken — [`the_whole_of_it`] says
/// which of them is the conversation, the rest being its opening and nothing
/// more — and once the one kept is under this Worktree's entry, the others are
/// taken away, each with the directory beside it. Not for tidiness: a resumed
/// claude appends to the copy the resume named, so a copy left lying about is one
/// the Tail may follow instead — a Transcript stopping where that copy stopped.
/// [`named`] makes the same reading for that reason, and a store left holding one
/// copy is what keeps the two answers the same whatever either is asked first.
///
/// `entry` is this Worktree's name in `projects`, as the root names it — see
/// [`crate::sandbox::root::worktree_entry`]. [`Missing::Nowhere`] is a log that
/// is not in the store at all, and one the filesystem would not move;
/// [`Missing::Diverged`] is copies that have gone different ways. Each is
/// Verkstead's own Resume, which is what [`crate::sessions`] does with either.
async fn filed(projects: &Path, session: &str, entry: &str) -> Result<PathBuf, Missing> {
    let entry = projects.join(entry);
    let belongs = entry.join(format!("{session}.jsonl"));
    let copies = copies_of(projects, session).await;

    if copies.is_empty() {
        return Err(Missing::Nowhere);
    }

    // Which of them is the conversation — the one already under this Worktree's
    // entry where they are the same file twice, so that the ordinary case is the
    // log the resume would have read anyway.
    let Some(held) = the_whole_of_it(&copies, &belongs).await else {
        tracing::info!(
            session = %session,
            copies = copies.len(),
            "this account holds the carried log of a Claude session more than once and nothing \
             says which of the copies is the conversation, so the session is re-primed rather \
             than resumed against one of them",
        );

        return Err(Missing::Diverged);
    };

    if held != belongs {
        let moved = async {
            tokio::fs::create_dir_all(&entry).await?;
            tokio::fs::rename(&held, &belongs).await
        };

        if let Err(error) = moved.await {
            tracing::info!(
                error = ?error,
                from = %held.display(),
                to = %belongs.display(),
                "the carried log of a Claude session could not be filed under this Worktree's \
                 own entry, which is the one claude can see from inside its sandbox, so the \
                 session is re-primed rather than resumed",
            );

            return Err(Missing::Nowhere);
        }

        // And the directory claude keeps beside a log, named for the session —
        // over whatever this entry holds under that name, which is the opening's.
        if let Some(alongside) = held.parent().map(|under| under.join(session))
            && is_directory(&alongside).await
            && let Err(error) = beside_the_log(&alongside, &entry.join(session)).await
        {
            tracing::info!(
                error = ?error,
                from = %alongside.display(),
                "the directory beside the carried log of a Claude session could not be moved \
                 with it, so the resumed session goes on without the subagents' logs and kept \
                 tool output that came back with the log",
            );
        }
    }

    // And every other copy of it goes, each being the opening of the one kept and
    // holding nothing it does not. The one the move landed on top of is gone
    // already, and the one that moved is not where it was.
    for stale in copies
        .iter()
        .filter(|copy| **copy != held && **copy != belongs)
    {
        if let Err(error) = tokio::fs::remove_file(stale).await {
            tracing::info!(
                error = ?error,
                at = %stale.display(),
                "a copy of the carried log of a Claude session could not be taken off this \
                 account, so a reader looking the log up by name may find that one instead",
            );
        }

        // And the directory beside it, which holds nothing the kept one's does
        // either. Never this entry's own, which is the one the resume reads, and
        // never one named off `projects` itself, where a copy beside the project
        // directories has no entry of its own to be under.
        if let Some(beside) = stale
            .parent()
            .filter(|under| *under != projects && *under != entry.as_path())
            .map(|under| under.join(session))
            && is_directory(&beside).await
            && let Err(error) = tokio::fs::remove_dir_all(&beside).await
        {
            tracing::info!(
                error = ?error,
                at = %beside.display(),
                "the directory beside a copy of the carried log of a Claude session could not \
                 be taken off this account, so its subagents' logs and kept tool output are \
                 left under an entry nothing reads",
            );
        }
    }

    Ok(belongs)
}

/// Move the directory claude keeps beside a log — its subagents' logs and the
/// tool output it kept — from `alongside` to `under`, **over whatever is there**.
///
/// **Because what is there is the opening's.** A destination already holding one
/// is this entry's own copy of the log having been the shorter of the two, and
/// the directory beside a copy that is only the opening of another holds nothing
/// that one does not: it crossed with the log, and the session on the far device
/// went on writing into it. So the one that came back supersedes it.
///
/// Said as a move onto an occupied name rather than left to the rename, which
/// will not make one: a directory that exists stops it with `ENOTEMPTY` on Unix
/// and refuses it outright on Windows. So the one there is put aside first and
/// taken away once the move is made, and a move that fails all the same puts it
/// back — the resume then going on with what this device already had, which is
/// what the line beside the call says.
async fn beside_the_log(alongside: &Path, under: &Path) -> std::io::Result<()> {
    if !is_directory(under).await {
        return tokio::fs::rename(alongside, under).await;
    }

    let aside = crate::mirroring::aside(under);

    tokio::fs::rename(under, &aside).await?;

    match tokio::fs::rename(alongside, under).await {
        Ok(()) => {
            let _ = tokio::fs::remove_dir_all(&aside).await;

            Ok(())
        }

        Err(error) => {
            let _ = tokio::fs::rename(&aside, under).await;

            Err(error)
        }
    }
}
/// Every copy of the log of `session` in the store at `projects`.
///
/// **Everywhere claude keeps one**: beside the project directories as well as
/// inside one of them, which of the two being the backend's business. What
/// [`named`] reads as well as what the filing does, so that the Tail and the
/// resume cannot land on two different copies of one log.
///
/// More than one is a store written before a carried log was filed under one
/// entry — see [`filed`] — and the ordinary answer is the one copy or none at
/// all.
async fn copies_of(projects: &Path, session: &str) -> Vec<PathBuf> {
    let named_as = format!("{session}.jsonl");
    let mut copies = Vec::new();

    let beside = projects.join(&named_as);

    if is_file(&beside).await {
        copies.push(beside);
    }

    let Ok(mut entries) = tokio::fs::read_dir(projects).await else {
        return copies;
    };

    while let Ok(Some(entry)) = entries.next_entry().await {
        let inside = entry.path().join(&named_as);

        if is_file(&inside).await {
            copies.push(inside);
        }
    }

    copies
}

/// Which of `copies` is the conversation itself: the one every other of them is
/// the opening of.
///
/// **Read off the bytes rather than off a length or a time.** Claude Code appends
/// to a log in place rather than rewriting it — the file growing on the same
/// inode, and what was in it a moment ago still the opening of it byte for byte,
/// checked on 2.1.329 on Linux — so one copy of a log holding another is the
/// ordinary shape of two. But *which was written later* is a fact about a release
/// and a filesystem, where *whether one holds everything the other does* is a
/// fact about two files' bytes, and the second is the one that says nothing is
/// lost by carrying on from it. So the bytes are what is asked: nothing here
/// turns on how a release writes, and nothing has to be measured again when one
/// changes.
///
/// Only the longest can be the answer, being the only one long enough to hold the
/// rest — so it is the only one tried, and `preferred` is what settles it between
/// copies of the same length, which are the same file twice wherever they are an
/// answer at all.
///
/// `None` is nothing that can be said to hold the rest: copies that have gone
/// different ways, which is two sessions that resumed one id against two logs
/// and what an older Verkstead left behind, and copies one of which could not be
/// read, a file nothing can be read of being one nothing can be said about.
/// Neither is the conversation and nothing here chooses — see
/// [`Missing::Diverged`], which says no more than that on the Timeline.
async fn the_whole_of_it(copies: &[PathBuf], preferred: &Path) -> Option<PathBuf> {
    let mut held = Vec::new();

    for copy in copies {
        // A copy that went between the listing and here is one there is nothing
        // to compare, which is the ordinary race over a store two things read.
        if let Ok(found) = tokio::fs::metadata(copy).await {
            held.push((found.len(), copy.clone()));
        }
    }

    held.sort_by_key(|(length, copy)| (std::cmp::Reverse(*length), copy.as_path() != preferred));

    let (_, whole) = held.first()?.clone();

    for (_, opening) in held.iter().skip(1) {
        if !opens(opening, &whole).await {
            return None;
        }
    }

    Some(whole)
}

/// Whether the file at `opening` is the first bytes of the file at `whole`, byte
/// for byte.
///
/// A read that will not finish is `false`: a copy nothing can be read of is one
/// nothing can be said about, and the resume not made is the honest answer to
/// that.
async fn opens(opening: &Path, whole: &Path) -> bool {
    let (Ok(mut opening), Ok(mut whole)) = (
        tokio::fs::File::open(opening).await,
        tokio::fs::File::open(whole).await,
    ) else {
        return false;
    };

    let mut theirs = vec![0u8; AT_A_TIME];
    let mut ours = vec![0u8; AT_A_TIME];

    loop {
        let Ok(read) = opening.read(&mut theirs).await else {
            return false;
        };

        if read == 0 {
            return true;
        }

        if whole.read_exact(&mut ours[..read]).await.is_err() || theirs[..read] != ours[..read] {
            return false;
        }
    }
}

/// How much of two logs is read at a time to say whether one is the opening of
/// the other: **sixty-four kilobytes**.
///
/// Read in hand-sized pieces rather than whole, a transcript running to
/// megabytes being the ordinary one and this being asked on the way into a
/// launch.
const AT_A_TIME: usize = 64 * 1024;

/// Which entry of the Claude store at `projects` holds the conversation of
/// `sessions` — **what the device the account is on names the Worktree's part of
/// the memory sync off**, where it is not the entry the stem names.
///
/// **Because a checkout keeps the name it was cut under.** The sync names the
/// Worktree's part off a stem — the name this Conversation's Worktree directory
/// carries on the device about to run it — and each end joins that stem onto its
/// own worktrees directory. Which is one name on a device that cut its checkout
/// before the branch was renamed and another on a device that cut it after, so an
/// account whose logs are under the first is asked for an entry that does not
/// hold them: nothing crosses, the session starts new, and what that account is
/// then handed back is a second conversation under one id. So this is asked of
/// the store instead of the stem: whichever entry the logs are actually under is
/// the one the part is named off, and the entry the asking device names is the
/// one they land in — that being where claude will look for them there.
///
/// **The newest session's**, which is the conversation a carried one is picked up
/// from: `sessions` is this Conversation's in the order it had them, so this
/// walks them backwards and the first answer is the last session's. The older
/// sessions' logs are under the same entry wherever nothing was renamed, and
/// where something was, theirs is not the log a resume is made against.
///
/// `None` is a store with no log of this Conversation in it — an account no
/// session of it has ever run under — and one that holds a session's log more
/// than once with the copies gone different ways. Both leave the stem to name the
/// entry, as it always did.
pub(crate) async fn entry_holding(projects: &Path, sessions: &[String]) -> Option<String> {
    for session in sessions.iter().rev() {
        let copies = copies_of(projects, session).await;

        if copies.is_empty() {
            continue;
        }

        let held = the_whole_of_it(&copies, Path::new("")).await?;

        return held
            .parent()
            .filter(|under| *under != projects)
            .and_then(|under| under.file_name())
            .map(|entry| entry.to_string_lossy().into_owned());
    }

    None
}

/// The log of a carried Grok session, **under this device's own name for this
/// device's Worktree** — moved there first where it arrived under somebody else's.
///
/// Grok files a session's directory under its own encoding of the working directory
/// the session ran in, and the memory sync carries that directory verbatim: what it
/// picks out of a store is the session directories called one of the ids Verkstead
/// named, and what it sends is each one under its path relative to the store — see
/// [`crate::sandbox::root::Whose::Called`]. So the log arrives on this device still
/// filed under the sending device's name for the sending device's Worktree, which is
/// a directory grok will never look in when it is started in this one.
///
/// **The destination is what this store already calls this Worktree**, rather than
/// what grok would have called it. Which name that is, is grok's own arithmetic over
/// a path — URL-encoded where that fits and a slug with a hash of it where it does
/// not — and reproducing somebody else's private scheme is what ADR 0006 is about.
/// So the store's own directories are asked instead: each of them says which
/// directory it stands for, and the one that says this Worktree is where the session
/// belongs. See [`stands_for`].
///
/// **`None` is the fallback rather than a failure**, and there are three ways to it:
/// a store with no directory of this Worktree's, which is a device that has never
/// run grok in it — the first session of an arriving Conversation, whose Resume is
/// Verkstead's own and whose own run leaves the directory there for the visit after
/// it; a session directory that did not come across; and a move the filesystem
/// refused. Each of them is a re-prime, which is what [`crate::sessions`] does with
/// a `None` from here.
///
/// **Already where it belongs is the ordinary case on the way home**: the store this
/// Conversation was first grilled in holds that session under its own name for the
/// Worktree, and only the sessions that ran on another machine have to be moved.
async fn relocated(sessions: &Path, session: &str, worktree: &Path) -> Option<PathBuf> {
    let group = stands_for(sessions, worktree).await?;
    let held = holding(sessions, session).await?;

    let belongs = group.join(session);

    if held != belongs
        && let Err(error) = tokio::fs::rename(&held, &belongs).await
    {
        tracing::info!(
            error = ?error,
            from = %held.display(),
            to = %belongs.display(),
            "the carried session directory of a Grok session could not be filed under this \
             device's own name for the Worktree, so the session is re-primed rather than \
             resumed",
        );

        return None;
    }

    let log = belongs.join(UPDATES);

    is_file(&log).await.then_some(log)
}

/// The directory of `sessions` that this store groups a session working in
/// `worktree` under, as the store itself says it.
///
/// **Two spellings, and both are read rather than computed.** grok names a group
/// directory by URL-encoding the working directory, and where that name would run
/// past what a filesystem takes it uses a slug with a hash of the path instead and
/// leaves the path itself in a `.cwd` file inside the group — grok 1.0.34's own
/// account of its store, which ships inside the binary. So the file is what is asked
/// first and the directory's name read back as the encoding of a path second, which
/// is a reading either way: nothing here has to know where the one spelling gives
/// out and the other begins, or how the hash is taken.
///
/// `None` is a store with no group of this Worktree's — one that has never had grok
/// run in this directory, and one whose group is spelled some third way this cannot
/// read.
async fn stands_for(sessions: &Path, worktree: &Path) -> Option<PathBuf> {
    for group in directories(sessions).await {
        let stands_for = match tokio::fs::read_to_string(group.join(CWD)).await {
            Ok(said) => Some(PathBuf::from(said.trim_end_matches(['\n', '\r']))),

            // No `.cwd` beside the sessions is the ordinary group, whose own name
            // is the encoding of the path. A name that is not valid text, or not a
            // percent-encoding, is a group this cannot name and so is not this one.
            Err(_) => group
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(decoded)
                .map(PathBuf::from),
        };

        if stands_for.as_deref() == Some(worktree) {
            return Some(group);
        }
    }

    None
}

/// Where a session directory called `session` is under `sessions`, wherever the
/// sync happened to land it.
///
/// [`updates`]'s own walk without the log at the end of it: directly under the
/// store and one level down, because which of the two grok grouped a session under
/// is grok's business and what crosses a link is whatever was there.
async fn holding(sessions: &Path, session: &str) -> Option<PathBuf> {
    let beside = sessions.join(session);

    if is_directory(&beside).await {
        return Some(beside);
    }

    for group in directories(sessions).await {
        let inside = group.join(session);

        if is_directory(&inside).await {
            return Some(inside);
        }
    }

    None
}

/// A percent-encoded name read back as the text it stands for, or `None` where it
/// is not one.
///
/// The inverse of somebody else's encoding rather than a second copy of it, which is
/// what keeps [`stands_for`] a reading: a `%` and two hexadecimal digits are the
/// byte they spell, every other byte is itself, and a `%` with anything else after
/// it is a name this cannot read.
pub(crate) fn decoded(name: &str) -> Option<String> {
    let spelt = name.as_bytes();
    let mut read = Vec::with_capacity(spelt.len());
    let mut at = 0;

    while at < spelt.len() {
        if spelt[at] == b'%' {
            let digits = spelt.get(at + 1..at + 3)?;

            read.push(u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?);
            at += 3;
            continue;
        }

        read.push(spelt[at]);
        at += 1;
    }

    String::from_utf8(read).ok()
}

/// The arguments every search below is made of: the account's directory, the
/// Profile's memory switch, the Conversation's own home, the session id
/// Verkstead named, the Worktree the session runs in and the moment it was
/// launched. Each harness's search reads the ones its record is found by and
/// none of the rest — see [`Tail::of`].
///
/// Where Claude Code keeps its logs: under the directory the account is where
/// the Profile shares its memory, and under the session's own root on the host
/// where it does not. A shared entry is a join, and on Linux a join is a bind
/// inside the namespace only, so on the host the log is in the account; an
/// unshared `projects/` is the root's own directory, so the log is there and
/// nowhere else.
pub(crate) fn claude_search(
    claude_dir: &Path,
    memory: bool,
    home: &crate::sandbox::Home,
    session: &str,
    worktree: Option<&Path>,
    _launched: SystemTime,
) -> Search {
    let projects = claude_projects(claude_dir, memory, home);

    Search::Named {
        // And which copy of the log is the conversation where the store holds
        // more than one, settled the way the filing settles it — see [`named`].
        belongs: worktree
            .map(|worktree| {
                projects
                    .join(crate::sandbox::root::worktree_entry(
                        crate::platform::Platform::HERE,
                        worktree,
                    ))
                    .join(format!("{session}.jsonl"))
            })
            .unwrap_or_default(),
        projects,
        session: session.to_owned(),
    }
}

/// And where codex keeps its rollouts: under the one directory its account is
/// where the Profile shares its memory, and under the session's own root on the
/// host where it does not — for Claude's reason above, `sessions/` being joined
/// whole rather than by entry.
///
/// A Codex session with no Worktree has nothing to match a rollout against,
/// and a session with no Worktree never starts — see
/// [`crate::sessions::Sessions::start`]. So that is a case that cannot happen
/// rather than one that is given up on, and it is given up on rather than
/// guessed at.
pub(crate) fn codex_search(
    account: &Path,
    memory: bool,
    home: &crate::sandbox::Home,
    _session: &str,
    worktree: Option<&Path>,
    launched: SystemTime,
) -> Search {
    let Some(worktree) = worktree else {
        return Search::Nowhere;
    };

    Search::Rollout {
        sessions: codex_rollouts(account, memory, home),
        worktree: worktree.to_owned(),
        launched: to_the_second(launched),
    }
}

/// And where grok keeps its sessions: under the one directory its account is
/// where the Profile shares its memory, and under the session's own root on the
/// host where it does not, for Codex's reason. Grok Build names its session at
/// launch, so the log is named rather than found — the Worktree and the moment
/// are nothing to it.
pub(crate) fn grok_search(
    account: &Path,
    memory: bool,
    home: &crate::sandbox::Home,
    session: &str,
    _worktree: Option<&Path>,
    _launched: SystemTime,
) -> Search {
    Search::Updates {
        sessions: match memory {
            true => account.join(SESSIONS),
            false => home.grok_sessions(),
        },
        session: session.to_owned(),
    }
}

/// And where opencode keeps its sessions, which is one database under the data
/// half of the two directories its account is where the Profile shares its
/// memory, and in the session's own root on the host where it does not — the
/// data directory being joined whole, for Codex's reason. The name of the file
/// is the one the sandbox pinned rather than the one opencode would have chosen
/// for itself — see [`crate::sandbox`].
///
/// And an OpenCode session with no Worktree has nothing to match a session in
/// that store against, which is the Codex case word for word: it cannot
/// happen, and it is given up on rather than guessed at.
pub(crate) fn opencode_search(
    account: &Path,
    memory: bool,
    home: &crate::sandbox::Home,
    _session: &str,
    worktree: Option<&Path>,
    launched: SystemTime,
) -> Search {
    let Some(worktree) = worktree else {
        return Search::Nowhere;
    };

    Search::Records {
        database: opencode_database(account, memory, home),
        worktree: worktree.to_owned(),
        launched,
    }
}

/// And where agy keeps its conversations: under the one directory of the
/// account it writes in where the Profile shares its memory, and under the
/// session's own root on the host where it does not, for Codex's reason. Found
/// by Worktree and moment, as opencode's are.
///
/// An agy session with no Worktree is the Codex case word for word.
pub(crate) fn agy_search(
    account: &Path,
    memory: bool,
    home: &crate::sandbox::Home,
    _session: &str,
    worktree: Option<&Path>,
    launched: SystemTime,
) -> Search {
    let Some(worktree) = worktree else {
        return Search::Nowhere;
    };

    Search::Brain(Brain {
        store: agy_store(account, memory, home),
        index: agy_index(account, memory, home),
        worktree: worktree.to_owned(),
        launched,
        conversation: None,
        unwritten: 0,
    })
}

/// Where Claude Code keeps its logs for a session run under a Profile: under the
/// directory the account is where that Profile shares its memory, and under the
/// session's own root on the host where it does not.
///
/// One answer for the two callers rather than one apiece — the Tail that follows
/// a session's log, and [`carried`], which asks whether the log of an earlier one
/// is here — because a resume that looked somewhere else would be resuming
/// against a log nothing then followed.
fn claude_projects(claude_dir: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory {
        true => claude_dir.join("projects"),
        false => home.claude_projects(),
    }
}

/// And where Codex keeps its rollouts for one, which is the same two answers for
/// the same reason — see [`claude_projects`].
fn codex_rollouts(account: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory {
        true => account.join(ROLLOUTS),
        false => home.codex_sessions(),
    }
}

/// And where Grok Build keeps its sessions for one, which is the same two answers
/// for the same reason — see [`claude_projects`], and [`Tail::of`]'s own reading of
/// the switch, which this is the other caller of.
fn grok_sessions(account: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory {
        true => account.join(SESSIONS),
        false => home.grok_sessions(),
    }
}

/// And where OpenCode keeps the one database it writes every session of an
/// account into, which is the same two answers again — see [`claude_projects`].
///
/// The name of the file is the one the sandbox pinned rather than the one
/// opencode would have chosen for itself, so that this opens a store Verkstead
/// chose rather than guessing which of opencode's several it is — see
/// [`crate::sandbox`].
fn opencode_database(account: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory {
        true => account
            .join(crate::sandbox::OPENCODE_DATA_INSIDE_HOME)
            .join(crate::sandbox::OPENCODE_DB_FILE),
        false => home.opencode_database(),
    }
}

/// And where the Antigravity CLI keeps its conversations for one — the
/// directory of `~/.gemini` that is agy's own — which is the same two answers
/// again, for the same reason: see [`claude_projects`].
fn agy_store(account: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory {
        true => account.join(AGY_CLI),
        false => home.agy_store(),
    }
}

/// And where its index of conversations is, which is in that store but on a
/// Mac: there the database is the root's own whatever the switch says, agy
/// refusing to open it through the link a join would be — see
/// `sandbox::root::AGY_SUMMARIES_JOINED`.
fn agy_index(account: &Path, memory: bool, home: &crate::sandbox::Home) -> PathBuf {
    match memory && !cfg!(target_os = "macos") {
        true => account.join(AGY_CLI),
        false => home.agy_store(),
    }
    .join(AGY_SUMMARIES)
}

/// The log agy keeps of the conversation `conversation`, inside its store.
fn agy_log(store: &Path, conversation: &str) -> PathBuf {
    store.join(AGY_BRAIN).join(conversation).join(AGY_LOG)
}

/// An Antigravity CLI session's search: which conversation agy is having, and
/// then the log of it.
///
/// **Two steps, because the two halves are in two places.** agy takes no
/// conversation id at launch, so the conversation is found in its summaries
/// index by the Worktree and the moment — see [`crate::summaries`]. That id is
/// then the whole of where the log is: agy writes each conversation's
/// transcript under `brain/<id>/`, appended to as each step finishes.
///
/// **The id goes on the record the moment it is found**, before the log is,
/// for the reason Codex's and opencode's do: it is what a device that never ran
/// this session resumes by, and a conversation can be resumed whether or not
/// its log was ever written.
pub(crate) struct Brain {
    /// agy's own directory inside the account, or the root's on the host.
    store: PathBuf,

    /// Its index of conversations — see [`agy_index`].
    index: PathBuf,

    /// The Worktree the session was launched in, and when — what the index is
    /// asked by.
    worktree: PathBuf,
    launched: SystemTime,

    /// The conversation, once the index has named it.
    conversation: Option<String>,

    /// How many polls have found the conversation and no log of it — see
    /// [`UNWRITTEN`].
    unwritten: u32,
}

impl Brain {
    /// The log, where it is there to follow yet.
    async fn looked(&mut self, pool: &SqlitePool, event_id: i64) -> Option<PathBuf> {
        let conversation = match &self.conversation {
            Some(conversation) => conversation.clone(),
            None => {
                let found =
                    crate::summaries::conversation(&self.index, &self.worktree, self.launched)
                        .await?;

                if let Err(error) = store::found_as(pool, event_id, &found).await {
                    tracing::error!(error = ?error, event_id, conversation = found, "writing down which conversation an Antigravity CLI session is having failed, so nothing on another device could carry it on");
                }

                self.conversation = Some(found.clone());
                found
            }
        };

        let log = agy_log(&self.store, &conversation);

        if is_file(&log).await {
            return Some(log);
        }

        // A conversation agy is having and writing no transcript of, which is
        // a session the Capture alone records. Said once, and looked for still:
        // a log that turns up late is followed from its first line.
        self.unwritten += 1;

        if self.unwritten == UNWRITTEN {
            tracing::info!(
                event_id,
                conversation,
                log = %log.display(),
                "the Antigravity CLI is writing no transcript of this session's conversation, so \
                 the session is Capture-only",
            );
        }

        None
    }
}

/// How many polls a found conversation may go without a log before the session
/// is said to be Capture-only: half a minute at the cadence it is followed on.
/// agy 1.4.12 writes the log with the first step, in the same moment as the
/// index's row, so a log still missing by then is one that is not coming.
const UNWRITTEN: u32 = 60;

/// agy's own directory inside `~/.gemini`, and the three things of it the
/// Transcript reads: the index of conversations, the directory of each
/// conversation's brain, and the database `--conversation` resumes from.
/// Somebody else's spellings, read off agy 1.4.12, kept in one place.
const AGY_CLI: &str = "antigravity-cli";
const AGY_SUMMARIES: &str = "conversation_summaries.db";
const AGY_BRAIN: &str = "brain";
const AGY_CONVERSATIONS: &str = "conversations";

/// And the log itself, inside a conversation's brain directory.
///
/// **The full transcript rather than the compact one beside it.** agy 1.4.12
/// writes both, a line per step as the step finishes: `transcript.jsonl`
/// truncates large content and writes every tool argument as a JSON string of
/// itself, where `transcript_full.jsonl` holds the step as it was. The record is
/// the ground truth (ADR 0006), so it is the full one.
const AGY_LOG: &str = ".system_generated/logs/transcript_full.jsonl";

/// The log Claude Code keeps of a session, which is the file named for the name
/// Verkstead gave it — **the copy of it that is the conversation**, where the
/// store holds more than one.
///
/// **The same reading the filing makes**, through [`copies_of`] and
/// [`the_whole_of_it`] — see [`filed`], which is what leaves a store holding one
/// copy or none. The two cannot be allowed to disagree: a resumed claude appends
/// to the log the resume named, so a Tail that followed another copy of it would
/// be following a file nothing writes to any more, and the Transcript would stop
/// where that copy stopped. Which copy is which is read off the bytes, so the
/// answer is the one holding everything the others do, and `belongs` settles it
/// between copies that are the same file twice — the one under this Worktree's
/// own entry, which is the one claude is writing.
///
/// `None` is no copy of it in the store, as it always was, and copies that have
/// gone different ways: neither is the conversation, and a Tail that followed
/// one would be writing down a branch of it as though it were the whole.
async fn named(projects: &Path, session: &str, belongs: &Path) -> Option<PathBuf> {
    the_whole_of_it(&copies_of(projects, session).await, belongs).await
}

/// The rollout a Codex session is keeping of itself: the log under the
/// account's session store whose first line names `worktree` and which has been
/// written to since `launched`.
///
/// Two tests rather than one, because neither is enough on its own. The
/// Worktree alone would find whatever earlier session last worked in it, and
/// the moment alone would find whichever Conversation happened to start a
/// session at the same time — Verkstead runs as many at once as the machine
/// will take. Together they are one session: one Conversation per Worktree and
/// one session per Conversation, so a rollout that names this Worktree and
/// appeared after this session started is this session's.
///
/// The newest of them where there is more than one, because the moment is only
/// as fine as the filesystem's clock — see [`to_the_second`].
async fn rollout(sessions: &Path, worktree: &Path, launched: SystemTime) -> Option<PathBuf> {
    let mut found: Option<(SystemTime, PathBuf)> = None;

    for day in days(sessions, launched).await {
        let Ok(mut entries) = tokio::fs::read_dir(&day).await else {
            continue;
        };

        while let Ok(Some(entry)) = entries.next_entry().await {
            let log = entry.path();

            if !is_rollout(&log) {
                continue;
            }

            let Some(written) = written(&log).await.filter(|written| *written >= launched) else {
                continue;
            };

            // The two cheap tests first, and the file opened only for what
            // survives them: reading somebody else's first line is the
            // expensive one, and by here it is being read of this session's own
            // log and hardly anything else.
            if found.as_ref().is_some_and(|(newest, _)| *newest >= written) {
                continue;
            }

            if names(&log, worktree).await {
                found = Some((written, log));
            }
        }
    }

    found.map(|(_, log)| log)
}

/// The day directories of `sessions` written into since `launched`, which is
/// everywhere a log of a session launched then can be.
///
/// Codex files its rollouts by date, `sessions/YYYY/MM/DD`, and creating a file
/// touches the directory it lands in — so the day this session's log was
/// written in is a directory at least as new as the log, and every other day in
/// the store is a day the log is not in. The dates themselves are never read:
/// which day codex thinks it is, in which timezone, is codex's business.
///
/// The years and the months above them are walked whole, because the same trick
/// does not work on them: a day directory created this morning left this
/// month's directory older than a session launched this afternoon. There are
/// twelve months in a year and a handful of years in a store, so what that
/// costs is a directory listing of a directory of directories.
async fn days(sessions: &Path, launched: SystemTime) -> Vec<PathBuf> {
    let mut days = Vec::new();

    for year in directories(sessions).await {
        for month in directories(&year).await {
            for day in directories(&month).await {
                if written(&day)
                    .await
                    .is_some_and(|written| written >= launched)
                {
                    days.push(day);
                }
            }
        }
    }

    days
}

/// The rollout under `sessions` that says it is the session called `session`, as
/// something a resume could be asked against.
///
/// **The one search here with nothing but a name to go on.** The Transcript's own
/// finder has a Worktree and a moment, because it is looking for the log of a
/// session it just launched; this is looking for the log of a session that ran on
/// another machine, whose Worktree was that machine's path and whose moment was
/// before the move. What is left is the id, which is the id codex chose and wrote
/// in its own opening line — so every rollout in the store is asked what it is
/// until one of them answers to it. See [`declares`].
///
/// **Its own line rather than its name.** A rollout's filename carries the id too,
/// and reading it off there would be resting on codex's spelling of a filename
/// rather than on what the file says about itself (ADR 0006) — and on a store that
/// has compressed or renamed a log it would be reading a name that is no longer
/// the one codex would write.
///
/// What it costs is one small read per rollout, once per arrival: the opening line
/// and no more of a file that runs to megabytes. The store it is walked on is
/// nearly always the arriving one, which holds this Conversation's rollouts and
/// nothing else — the memory sync picks them out by the Worktree they name — and on
/// the way home it is an account's whole store, read once as the session starts.
///
/// `None` is every way the log is not here: a store the sync did not reach, a
/// rollout that was never written, and an id nothing in the store answers to —
/// which is what a session whose own name was never found has. Each of them is
/// Verkstead's own Resume.
async fn in_the_store(sessions: &Path, session: &str) -> Option<PathBuf> {
    for year in directories(sessions).await {
        for month in directories(&year).await {
            for day in directories(&month).await {
                let Ok(mut entries) = tokio::fs::read_dir(&day).await else {
                    continue;
                };

                while let Ok(Some(entry)) = entries.next_entry().await {
                    let log = entry.path();

                    if !is_rollout(&log) {
                        continue;
                    }

                    if declares(&log).await.as_deref() == Some(session) {
                        return Some(log);
                    }
                }
            }
        }
    }

    None
}

/// Whether the first line of `log` says its session was working in `worktree`.
///
/// A rollout opens with the session's own metadata, and in it is the directory
/// codex was launched in — which for a Verkstead session is the Conversation's
/// Worktree, bound into the sandbox at the path it has outside one so that the
/// two are the same string.
///
/// One line rather than the file, because one line is the whole of what
/// identifies a rollout and the rest of it is the Transcript's to keep and the
/// renderer's to read. Bounded, because this runs against a file somebody else
/// is writing: a poll can land before the first line has its newline, which is
/// a rollout that is not identifiable *yet* and the next poll asks again. A
/// first line longer than the bound is one that never becomes identifiable, and
/// that session stays Capture-only — the same answer as a log that never
/// appeared.
async fn names(log: &Path, worktree: &Path) -> bool {
    let Some(opening) = opening(log).await else {
        return false;
    };

    verkstead_render::rollout_cwd(&opening).is_some_and(|cwd| Path::new(&cwd) == worktree)
}

/// And the id that same line gives the session, which is what `codex resume`
/// takes — see [`verkstead_render::rollout_session`].
///
/// `None` for a rollout whose opening line has not been written yet, one that is
/// not a rollout at all, and one whose line this build cannot read. Each of them
/// is a session with no name on the record, which is Verkstead's own Resume
/// wherever that session's conversation is asked to be carried on.
async fn declares(log: &Path) -> Option<String> {
    verkstead_render::rollout_session(&opening(log).await?)
}

/// The line a rollout opens with, which is the whole of what says what it is.
///
/// One line rather than the file, for [`names`]'s reason, and bounded for its
/// reason too: this runs against a file somebody else is writing, and a poll can
/// land before the first line has its newline.
async fn opening(log: &Path) -> Option<String> {
    let file = tokio::fs::File::open(log).await.ok()?;
    let mut first = Vec::new();

    BufReader::new(file.take(FIRST_LINE))
        .read_until(b'\n', &mut first)
        .await
        .ok()?;

    Some(String::from_utf8_lossy(&first).into_owned())
}

/// Put the id a found rollout gives itself on the record beside the session that
/// wrote it — see [`store::found_as`].
///
/// **Which is the only moment Verkstead learns a Codex session's name.** It takes
/// no session id at launch, so the Capture was opened under a name nothing ever
/// used; what the log turns out to be of is read out of the log itself, and from
/// here on it is a name like any other — the id a device that never ran this
/// session is told to resume by.
///
/// Every way of failing is the same one: the session keeps the name the Capture
/// opened with, which no harness answers to, and a resume of it finds no log and
/// falls through to Verkstead's own Resume. Said in the log rather than to the
/// human, this being about a Transcript rather than about the work.
async fn names_itself(pool: &SqlitePool, event_id: i64, log: &Path) {
    let Some(session) = declares(log).await else {
        tracing::info!(
            event_id,
            log = %log.display(),
            "the rollout this session's Transcript is read from does not say which session \
             it is of, so nothing on another device could carry its conversation on",
        );

        return;
    };

    if let Err(error) = store::found_as(pool, event_id, &session).await {
        tracing::error!(error = ?error, event_id, session, "writing down what a Codex session calls itself failed, so nothing on another device could carry its conversation on");
    }
}

/// And the same for an OpenCode session, whose name is the id its own row in the
/// store turned out to be under — see [`records::Reader::found_itself`].
///
/// **The other backend Verkstead cannot name**, and the same answer as Codex's
/// for the same reason: the session id is opencode's own, so the Capture was
/// opened under a name nothing ever uses and the row the reader is on is where
/// the real one is read. From here on it is a name like any other — the id
/// `opencode --session` takes, and the one a device that never ran this session
/// is told to resume by.
///
/// No reading of somebody else's format, which is the difference: the row is
/// either the one the session said was its own — see [`Tail::said_its_name`] —
/// or the one the store answered the finder with, and both are an id rather
/// than a payload to parse. What can fail is the write, and it fails the way
/// Codex's does — the session keeps a name no harness answers to, and a resume
/// of it finds no row and falls through to Verkstead's own Resume.
async fn found_in_the_store(pool: &SqlitePool, event_id: i64, session: &str) {
    if let Err(error) = store::found_as(pool, event_id, session).await {
        tracing::error!(error = ?error, event_id, session, "writing down which session of its store an OpenCode session is failed, so nothing on another device could carry its conversation on");
    }
}

/// And the same for a plugin harness that names itself, whose name is the id
/// its component's `parse-transcript` answered with — see
/// [`crate::harness::plugged::Entries::found_itself`].
///
/// Codex's bargain in a plugin's hands: the component finds the record and says
/// what it is of, and from here on that is the session's name, which a resume
/// is by.
async fn named_by_its_harness(pool: &SqlitePool, event_id: i64, session: &str) {
    if let Err(error) = store::found_as(pool, event_id, session).await {
        tracing::error!(error = ?error, event_id, session, "writing down what a plugin harness's session calls itself failed, so nothing on another device could carry its conversation on");
    }
}

/// How much of a rollout is read to identify it. Generous against the eighteen
/// kilobytes codex 0.149.0 opens one with — the session's whole system prompt
/// is in there — and small against a log that runs to megabytes.
const FIRST_LINE: u64 = 256 * 1024;

/// Whether `log` is a rollout being written rather than one of the other things
/// codex keeps beside them.
///
/// The store holds more than the live logs: codex compresses the older ones,
/// and it is moving its index of them into SQLite in the same tree. What this
/// needs is to ignore whatever is not a plain JSONL rollout, rather than to keep
/// up with either.
fn is_rollout(log: &Path) -> bool {
    log.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(ROLLOUT) && name.ends_with(ROLLOUT_SUFFIX))
}

/// What codex calls one: `rollout-<timestamp>-<uuid>.jsonl`. Named for the
/// reason [`ROLLOUTS`] is.
const ROLLOUT: &str = "rollout-";
const ROLLOUT_SUFFIX: &str = ".jsonl";

/// A moment as the coarsest filesystem would have recorded it — the whole
/// second it fell in.
///
/// What the finder compares a rollout's modification time against, and that
/// comparison is only as fine as the clock the filesystem stamped it with. A
/// store on a filesystem keeping whole seconds would stamp a rollout written a
/// moment after launch with the second the session started in, and the
/// session's own log would then look older than the session.
///
/// A second of slack costs nothing. What it can let in is the rollout of an
/// earlier session in the same Worktree that ended in the very second this one
/// started, and [`rollout`] takes the newest of what it finds anyway.
fn to_the_second(moment: SystemTime) -> SystemTime {
    match moment.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(since) => SystemTime::UNIX_EPOCH + Duration::from_secs(since.as_secs()),
        Err(_) => moment,
    }
}

/// The log a Grok session keeps of itself: the `updates.jsonl` inside the
/// directory named for the session id Verkstead gave it.
///
/// Grok organises its store by working directory and then by session — one
/// directory per directory it has been run in, and one per session inside that.
/// **What it calls the outer one is grok's own encoding of the path**: URL-
/// encoded where that fits and a slug with a hash of it where it does not, with
/// the original path left in a `.cwd` file beside the sessions. Working out
/// which of those a Worktree's path would have come out as means reimplementing
/// somebody else's private scheme (ADR 0006), and it would come apart the first
/// time either half of it moved.
///
/// So the store's own directories are what say where to look, and the session id
/// is what identifies the log inside them: one level of walking, and a name
/// Verkstead chose at the end of it. Beside them as well as inside one, for the
/// reason Claude's log is looked for both places — whether grok grouped this
/// session under an encoded directory at all is grok's business, and what
/// Verkstead knows is the store and the name it gave the session.
///
/// `None` while the session has not written it yet, which is every poll of its
/// first seconds: grok makes the directory when it starts talking rather than
/// when it starts.
async fn updates(sessions: &Path, session: &str) -> Option<PathBuf> {
    let beside = sessions.join(session).join(UPDATES);

    if is_file(&beside).await {
        return Some(beside);
    }

    for encoded in directories(sessions).await {
        let inside = encoded.join(session).join(UPDATES);

        if is_file(&inside).await {
            return Some(inside);
        }
    }

    None
}

/// The directories directly under `under`, and nothing else that is there.
async fn directories(under: &Path) -> Vec<PathBuf> {
    let Ok(mut entries) = tokio::fs::read_dir(under).await else {
        return Vec::new();
    };

    let mut directories = Vec::new();

    while let Ok(Some(entry)) = entries.next_entry().await {
        if entry.file_type().await.is_ok_and(|kind| kind.is_dir()) {
            directories.push(entry.path());
        }
    }

    directories
}

/// When `path` was last written to, asked without blocking the loop doing the
/// asking.
async fn written(path: &Path) -> Option<SystemTime> {
    tokio::fs::metadata(path).await.ok()?.modified().ok()
}

/// The newest thing the agent said in a batch of Transcript lines, or `None`
/// where the batch was all tools, thinking and bookkeeping.
///
/// The last line of the last statement rather than the whole of it. What reads
/// this is one row of a Timeline, and an agent that wrote three paragraphs
/// before asking a question has the question at the end of them — which is the
/// half somebody glancing at the row came for.
fn latest(lines: &[String]) -> Option<String> {
    verkstead_render::statements(lines)
        .last()?
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Whether there is a file at `path`, asked without blocking the loop doing the
/// asking.
async fn is_file(path: &Path) -> bool {
    tokio::fs::metadata(path)
        .await
        .is_ok_and(|found| found.is_file())
}

/// And whether there is a directory at it, asked the same way.
async fn is_directory(path: &Path) -> bool {
    tokio::fs::metadata(path)
        .await
        .is_ok_and(|found| found.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An agent writes what it is about to do, does it, and says how it went.
    /// The row reads the last of those, and the end of it: what a session is
    /// waiting on is the last thing it wrote, not the first.
    #[test]
    fn the_last_thing_said_is_the_end_of_the_last_thing_said() {
        let lines = vec![
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Reading the brief."}]}}"#.to_owned(),
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"The counter has no home.\n\nWhere should it live?"}]}}"#.to_owned(),
        ];

        assert_eq!(latest(&lines).as_deref(), Some("Where should it live?"));
    }

    #[test]
    fn a_batch_of_nothing_but_tools_has_not_moved_what_was_said() {
        let lines = vec![
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"ls"}}]}}"#.to_owned(),
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t1","content":"limiter.md"}]}}"#.to_owned(),
        ];

        assert_eq!(latest(&lines), None);
    }

    #[test]
    fn a_session_that_keeps_no_log_has_nothing_to_say_for_itself() {
        assert_eq!(latest(&[]), None);
    }

    /// A rollout as codex opens one, naming the session it is of and the
    /// directory that session was launched in — the two things a rollout says
    /// about itself, and the two things anything here reads off one.
    fn meta(session: &str, cwd: &Path) -> String {
        format!(
            r#"{{"timestamp":"2026-08-30T07:47:01.017Z","ordinal":0,"type":"session_meta","payload":{{"session_id":"{session}","cwd":"{}"}}}}"#,
            cwd.display()
        )
    }

    /// One written into the day directory of a session store, under a name
    /// codex would have given it — and saying inside it that it is that
    /// session's, the way codex's own does.
    fn wrote(sessions: &Path, day: &str, uuid: &str, cwd: &Path) -> PathBuf {
        let directory = sessions.join(day);
        std::fs::create_dir_all(&directory).unwrap();

        let log = directory.join(format!("rollout-2026-08-30T17-47-00-{uuid}.jsonl"));
        std::fs::write(&log, format!("{}\n", meta(uuid, cwd))).unwrap();

        log
    }

    /// A moment before anything the test wrote, which is what a session
    /// launched before its own log has.
    fn a_moment_ago() -> SystemTime {
        SystemTime::now() - Duration::from_secs(60)
    }

    /// A file or a directory made to look as though it was last written to `by`
    /// ago, which is what the store of a machine with history on it holds.
    fn aged(path: &Path, by: Duration) {
        let times = std::fs::FileTimes::new().set_modified(SystemTime::now() - by);

        let mut open = std::fs::OpenOptions::new();

        open.read(true);

        // Both of which Windows wants asked for by name, and a Unix `open`
        // needs neither: a read handle there carries no right to write the
        // attributes a timestamp lives in, and a directory cannot be opened at
        // all without backup semantics — and one of the two things aged here is
        // a directory.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;

            const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
            const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

            open.access_mode(FILE_WRITE_ATTRIBUTES)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
        }

        open.open(path).unwrap().set_times(times).unwrap();
    }

    /// Two Codex sessions started near-together in two Worktrees write their
    /// rollouts into one store, and each finder takes its own.
    ///
    /// Which is the whole of what identifying a rollout is for. Verkstead runs
    /// as many sessions at once as the machine will take, and a Profile is one
    /// account — so two of them writing into the same day of the same store,
    /// seconds apart, is the ordinary case rather than the awkward one.
    #[tokio::test]
    async fn two_sessions_in_two_worktrees_each_find_their_own_rollout() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        let launched = a_moment_ago();

        let rate = PathBuf::from("/srv/worktrees/rate-limiting");
        let tables = PathBuf::from("/srv/worktrees/tables");

        let of_rate = wrote(&sessions, "2026/08/30", "aaaa", &rate);
        let of_tables = wrote(&sessions, "2026/08/30", "bbbb", &tables);

        assert_eq!(
            rollout(&sessions, &rate, launched).await,
            Some(of_rate),
            "the session in the rate-limiting Worktree should follow the rollout \
             naming it"
        );
        assert_eq!(
            rollout(&sessions, &tables, launched).await,
            Some(of_tables),
            "and the one beside it should follow the other"
        );
    }

    /// And a Worktree worked in before is not this session's log: the same
    /// Conversation resumed is a second session in the same directory, and what
    /// tells the two apart is when each of their logs appeared.
    #[tokio::test]
    async fn a_rollout_written_before_the_session_started_is_a_previous_sessions() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let earlier = wrote(&sessions, "2026/08/30", "aaaa", &worktree);

        // Only the log is made old. The day directory is left as new as this
        // session, because a session launched today lands in a directory
        // today's earlier sessions already made.
        let launched = to_the_second(SystemTime::now());
        aged(&earlier, Duration::from_secs(600));

        assert_eq!(
            rollout(&sessions, &worktree, launched).await,
            None,
            "a log that was already there when the session started is not the log \
             the session is writing"
        );

        let now = wrote(&sessions, "2026/08/30", "bbbb", &worktree);

        assert_eq!(
            rollout(&sessions, &worktree, launched).await,
            Some(now),
            "and the one that appeared after it is"
        );
    }

    /// The store holds more than the logs being written — codex compresses the
    /// older ones and keeps an index of them in SQLite beside them — and a
    /// session whose own rollout is not there yet finds none of it.
    #[tokio::test]
    async fn nothing_in_the_store_but_a_rollout_is_taken_for_one() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let day = sessions.join("2026/08/30");
        std::fs::create_dir_all(&day).unwrap();

        for beside in [
            "rollout-2026-08-30T17-47-00-aaaa.jsonl.zst",
            "rollout-2026-08-30T17-47-00-aaaa.jsonl.gz",
            "sessions.sqlite",
            "sessions.sqlite-wal",
        ] {
            std::fs::write(day.join(beside), format!("{}\n", meta("aaaa", &worktree))).unwrap();
        }

        assert_eq!(
            rollout(&sessions, &worktree, a_moment_ago()).await,
            None,
            "only a plain JSONL rollout is a log to follow"
        );
    }

    /// A rollout whose first line has not been finished yet is one that cannot
    /// be identified yet, and the poll after it asks again.
    #[tokio::test]
    async fn a_rollout_caught_mid_first_line_is_read_again_rather_than_guessed_at() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let day = sessions.join("2026/08/30");
        std::fs::create_dir_all(&day).unwrap();

        let log = day.join("rollout-2026-08-30T17-47-00-aaaa.jsonl");
        let whole = meta("aaaa", &worktree);
        std::fs::write(&log, &whole[..40]).unwrap();

        assert_eq!(rollout(&sessions, &worktree, a_moment_ago()).await, None);

        std::fs::write(&log, format!("{whole}\n")).unwrap();

        assert_eq!(
            rollout(&sessions, &worktree, a_moment_ago()).await,
            Some(log)
        );
    }

    /// The store is filed by date, and which date is codex's own business —
    /// what the finder reads is which day directory has been written into since
    /// the session started, rather than what any of them is called.
    #[tokio::test]
    async fn a_rollout_is_found_whatever_day_codex_filed_it_under() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        // Every day but this one left older than the session, which is what a
        // store with history in it looks like.
        let launched = to_the_second(SystemTime::now());
        let a_day = Duration::from_secs(86_400);

        for old in ["2025/12/31", "2026/07/14", "2026/08/29"] {
            let day = sessions.join(old);
            std::fs::create_dir_all(&day).unwrap();
            aged(&day, a_day);
        }

        let tomorrow = wrote(&sessions, "2026/08/31", "aaaa", &worktree);

        assert_eq!(
            rollout(&sessions, &worktree, launched).await,
            Some(tomorrow)
        );
    }

    /// And what a found rollout is *called*, which is the only place a Codex
    /// session's name is written down at all: codex takes none at launch, so the
    /// id it chose for itself is read out of the line it opened its log with.
    #[tokio::test]
    async fn a_rollout_says_which_session_it_is_of() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let log = wrote(
            &sessions,
            "2026/08/30",
            "01a0f0e9-3280-7900-9dda-c7d0920b0735",
            &worktree,
        );

        assert_eq!(
            declares(&log).await.as_deref(),
            Some("01a0f0e9-3280-7900-9dda-c7d0920b0735"),
        );
    }

    /// And a log that says nothing of the kind has no name to give: one caught
    /// before its opening line was finished, and one that is not a rollout at all.
    ///
    /// Each of them is a session that stays nameless, which is a conversation no
    /// other device can be told to carry on — Verkstead's own Resume there, and
    /// nothing lost here.
    #[tokio::test]
    async fn a_log_that_names_no_session_gives_no_name() {
        let store = tempfile::tempdir().unwrap();
        let day = store.path().join("sessions/2026/08/30");
        std::fs::create_dir_all(&day).unwrap();

        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");
        let whole = meta("aaaa", &worktree);

        let torn = day.join("rollout-2026-08-30T17-47-00-aaaa.jsonl");
        std::fs::write(&torn, &whole[..40]).unwrap();

        assert_eq!(
            declares(&torn).await,
            None,
            "half an opening line says nothing"
        );

        let other = day.join("rollout-2026-08-30T17-47-00-bbbb.jsonl");
        std::fs::write(&other, "{\"type\":\"turn_context\"}\n").unwrap();

        assert_eq!(
            declares(&other).await,
            None,
            "and neither does another line"
        );

        assert_eq!(
            declares(&day.join("rollout-2026-08-30T17-47-00-cccc.jsonl")).await,
            None,
            "and a log that is not there says nothing either",
        );
    }

    /// **A carried rollout is found by the id it names**, wherever in the store
    /// it sits and whatever directory it records — which is what makes a Codex
    /// conversation resumable on a device that never ran it.
    ///
    /// Codex files its rollouts by the date they were written, so what crosses
    /// lands at the relative path it left and nothing has to be put right. What
    /// there is none of is a name: the search has the id and nothing else, so
    /// every rollout in the store is asked what it is.
    #[tokio::test]
    async fn a_carried_rollout_is_found_by_the_id_it_names_for_itself() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        // The Worktree the session ran in on the other machine, which is a path
        // this device does not have — and which nothing here reads.
        let over_there = PathBuf::from("/var/lib/verkstead/worktrees/rate-limiting");

        let beside = wrote(&sessions, "2026/08/29", "aaaa", &over_there);
        let carried = wrote(&sessions, "2026/08/30", "bbbb", &over_there);

        assert_eq!(
            in_the_store(&sessions, "bbbb").await,
            Some(carried),
            "the rollout naming that session is the one to resume against",
        );
        assert_eq!(
            in_the_store(&sessions, "aaaa").await,
            Some(beside),
            "and the one beside it under another day is found the same way",
        );
    }

    /// And an id nothing in the store answers to is the fallback: a rollout that
    /// did not cross, and a session whose own name was never read off its log.
    ///
    /// Which is Verkstead's own Resume, and nothing lost.
    #[tokio::test]
    async fn a_rollout_that_did_not_cross_carries_nothing_on() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        assert_eq!(
            in_the_store(&sessions, "bbbb").await,
            None,
            "a store the sync never reached holds nothing to resume",
        );

        wrote(&sessions, "2026/08/30", "aaaa", &worktree);

        assert_eq!(
            in_the_store(&sessions, "bbbb").await,
            None,
            "and a store holding somebody else's rollouts holds nothing of this \
             session's",
        );
    }

    /// And nothing in the store but a rollout is searched: codex compresses its
    /// older logs and keeps an index of them beside them, and neither is a log to
    /// resume against.
    #[tokio::test]
    async fn nothing_beside_a_rollout_is_taken_for_one_when_the_id_is_searched() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = PathBuf::from("/srv/worktrees/rate-limiting");

        let day = sessions.join("2026/08/30");
        std::fs::create_dir_all(&day).unwrap();

        for beside in [
            "rollout-2026-08-30T17-47-00-aaaa.jsonl.zst",
            "rollout-2026-08-30T17-47-00-aaaa.jsonl.gz",
            "sessions.sqlite",
        ] {
            std::fs::write(day.join(beside), format!("{}\n", meta("aaaa", &worktree))).unwrap();
        }

        assert_eq!(in_the_store(&sessions, "aaaa").await, None);
    }

    /// A Grok session's log where grok keeps one: `updates.jsonl` inside a
    /// directory named for the session, inside the directory grok named by
    /// encoding the working directory.
    fn kept(sessions: &Path, encoded: &str, session: &str) -> PathBuf {
        let directory = sessions.join(encoded).join(session);
        std::fs::create_dir_all(&directory).unwrap();

        let log = directory.join("updates.jsonl");
        std::fs::write(&log, format!("{A_LINE}\n")).unwrap();

        log
    }

    /// One line of one, as grok writes them: the stream of session updates its
    /// own agent protocol is spoken in. What any of it means is the renderer's,
    /// and nothing here reads a line at all.
    const A_LINE: &str = r#"{"sessionUpdate":"agent_message_chunk"}"#;

    /// Two Grok sessions running at once in two Worktrees write into the one
    /// store their account keeps, and each finder takes its own.
    ///
    /// Which is what naming a session at launch buys: the two logs are told
    /// apart by the name Verkstead gave each of them, so neither the directory
    /// grok grouped them under nor the moment either started has to be read.
    #[tokio::test]
    async fn two_sessions_in_two_worktrees_each_find_their_own_log() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        let rate = "%2Fsrv%2Fworktrees%2Frate-limiting";
        let tables = "%2Fsrv%2Fworktrees%2Ftables";

        let of_rate = kept(&sessions, rate, "aaaa-1111");
        let of_tables = kept(&sessions, tables, "bbbb-2222");

        // And the session that worked in the rate-limiting Worktree yesterday,
        // beside today's in the same directory: one Worktree is worked in
        // session after session, and only one of them is this one.
        let yesterday = kept(&sessions, rate, "cccc-3333");

        assert_eq!(
            updates(&sessions, "aaaa-1111").await,
            Some(of_rate),
            "the log under the name Verkstead gave this session is the one followed"
        );
        assert_eq!(
            updates(&sessions, "bbbb-2222").await,
            Some(of_tables),
            "and the session beside it follows its own, in the directory grok \
             grouped that Worktree under"
        );
        assert!(
            yesterday.is_file(),
            "the earlier session's log is still there and was followed by neither"
        );
    }

    /// What the directory a session is grouped under is called is grok's own
    /// encoding of the working directory, and nothing here reads it: a path that
    /// URL-encodes to more than grok's limit is kept under a slug and a hash
    /// instead, with the path itself left in a `.cwd` file beside the sessions.
    ///
    /// So the store's directories are walked rather than the encoding
    /// reproduced, and a session grouped under no directory at all is found the
    /// same way — which of the two grok does is grok's business.
    #[tokio::test]
    async fn a_log_is_found_whatever_grok_encoded_the_working_directory_as() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        let hashed = "srv-worktrees-verkstead-rate-limiting-8f2c1d9e";
        let log = kept(&sessions, hashed, "aaaa-1111");
        std::fs::write(
            sessions.join(hashed).join(".cwd"),
            "/srv/worktrees/verkstead-rate-limiting\n",
        )
        .unwrap();

        assert_eq!(
            updates(&sessions, "aaaa-1111").await,
            Some(log),
            "a group directory named however grok had to name it holds the log all \
             the same"
        );

        let beside = sessions.join("bbbb-2222");
        std::fs::create_dir_all(&beside).unwrap();
        let unencoded = beside.join("updates.jsonl");
        std::fs::write(&unencoded, "{}\n").unwrap();

        assert_eq!(
            updates(&sessions, "bbbb-2222").await,
            Some(unencoded),
            "and a session the store held directly is found as well"
        );
    }

    /// Nothing in the session's own directory but the log is taken for the log.
    ///
    /// A Grok session fills that directory with the store's own furniture — the
    /// index entry, the raw chat history it sent the model, its plan, its rewind
    /// points — and one file of it is the conversation.
    #[tokio::test]
    async fn nothing_beside_the_log_is_taken_for_it() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        let directory = sessions.join("%2Fsrv%2Fworktrees%2Ftables/aaaa-1111");
        std::fs::create_dir_all(&directory).unwrap();

        for beside in [
            "summary.json",
            "chat_history.jsonl",
            "plan.json",
            "rewind_points.jsonl",
            "signals.json",
        ] {
            std::fs::write(directory.join(beside), "{}\n").unwrap();
        }

        std::fs::create_dir_all(directory.join("subagents")).unwrap();

        assert_eq!(
            updates(&sessions, "aaaa-1111").await,
            None,
            "the conversation is `updates.jsonl` and nothing else in there is it"
        );
    }

    /// And a session that has not written anything yet is a session with nothing
    /// to follow, which is every poll of its first seconds.
    #[tokio::test]
    async fn a_session_that_has_written_nothing_yet_has_no_log_to_follow() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        assert_eq!(
            updates(&sessions, "aaaa-1111").await,
            None,
            "a store that has never been written in holds no log"
        );

        let log = kept(&sessions, "%2Fsrv%2Fworktrees%2Ftables", "aaaa-1111");

        assert_eq!(
            updates(&sessions, "aaaa-1111").await,
            Some(log),
            "and the poll after the session started talking finds it"
        );
    }

    /// **A carried session's directory is filed under this store's own name for
    /// this Worktree**, whatever the machine it came from called the directory it
    /// ran in.
    ///
    /// Which is the whole of the relocation: the sync lands the session where the
    /// sending device had it, and grok resolves a resume against the directory it
    /// is started in — so what the launch resumes against is a log under the name
    /// *this* store uses, and the log it was sent is where it goes.
    #[tokio::test]
    async fn a_carried_session_is_moved_under_this_store_s_own_name_for_the_worktree() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = Path::new("/var/lib/verkstead/worktrees/verkstead-rate-limiting");

        // What this device's store already calls that Worktree, which is the
        // session it ran there before the work went away.
        kept(
            &sessions,
            "%2Fvar%2Flib%2Fverkstead%2Fworktrees%2Fverkstead-rate-limiting",
            "aaaa-1111",
        );

        // And what arrived: the session that was running on the other machine,
        // still under that machine's own name for its own Worktree.
        kept(
            &sessions,
            "%2Fsrv%2Fwork%2Fverkstead-rate-limiting",
            "bbbb-2222",
        );

        assert_eq!(
            relocated(&sessions, "bbbb-2222", worktree).await,
            Some(
                sessions
                    .join("%2Fvar%2Flib%2Fverkstead%2Fworktrees%2Fverkstead-rate-limiting")
                    .join("bbbb-2222")
                    .join(UPDATES)
            ),
            "the carried session is where this store files a session working in \
             this Worktree, which is where grok will look for it",
        );

        assert!(
            !sessions
                .join("%2Fsrv%2Fwork%2Fverkstead-rate-limiting")
                .join("bbbb-2222")
                .exists(),
            "and nowhere else: a log in two places is a conversation appended to in \
             one of them",
        );

        assert_eq!(
            relocated(&sessions, "bbbb-2222", worktree).await,
            Some(
                sessions
                    .join("%2Fvar%2Flib%2Fverkstead%2Fworktrees%2Fverkstead-rate-limiting")
                    .join("bbbb-2222")
                    .join(UPDATES)
            ),
            "and a session already where it belongs is answered without being moved, \
             which is every session that ran on this machine",
        );
    }

    /// A Claude log as the memory sync leaves one: `{session}.jsonl` under an
    /// entry of `projects`, with the directory claude keeps beside it.
    fn logged(projects: &Path, entry: &str, session: &str, said: &str) -> PathBuf {
        let under = projects.join(entry);
        std::fs::create_dir_all(under.join(session).join("subagents")).unwrap();

        let log = under.join(format!("{session}.jsonl"));
        std::fs::write(&log, said).unwrap();

        log
    }

    /// **A carried Claude log is filed under this Worktree's own entry**, where it
    /// came home under the entry for the name the Worktree had on the machine it
    /// ran on — a branch renamed after its Worktree was cut.
    ///
    /// Which is the entry the sandbox joins: claude resumes by id across what it
    /// can see, and inside the sandbox that is this entry and the Repo's alone.
    #[tokio::test]
    async fn a_carried_claude_log_is_moved_under_this_worktree_s_own_entry() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let there = "C--Users-ada-AppData-Roaming-Verkstead-worktrees-verkstead-limits";
        let here = "C--Users-ada-AppData-Roaming-Verkstead-worktrees-verkstead-rate-limiting";

        logged(&projects, there, "bbbb-2222", "{\"said\":\"so far\"}\n");

        // And nothing has made this Worktree's entry yet: the carrying decision
        // is asked before the sandbox is built, so the root makes it after this
        // — and on the device the account is on there is no memory sync to have
        // made it either. The move is what makes it.
        assert!(!projects.join(here).exists());

        let belongs = projects.join(here).join("bbbb-2222.jsonl");

        assert_eq!(
            filed(&projects, "bbbb-2222", here).await,
            Ok(belongs.clone()),
            "the log is where claude can see it from inside the sandbox",
        );
        assert_eq!(
            std::fs::read_to_string(&belongs).unwrap(),
            "{\"said\":\"so far\"}\n"
        );
        assert!(
            projects
                .join(here)
                .join("bbbb-2222")
                .join("subagents")
                .is_dir(),
            "and the directory beside it went with it",
        );
        assert!(
            !projects.join(there).join("bbbb-2222.jsonl").exists()
                && !projects.join(there).join("bbbb-2222").exists(),
            "and nowhere else: a log in two places is a conversation appended to in \
             one of them",
        );
    }

    /// A log already under this Worktree's entry is answered where it is, which is
    /// every session that ran in this Worktree — and a copy of it elsewhere in the
    /// store that is its opening and nothing more goes, so that nothing looking
    /// the log up by name can find that one instead.
    #[tokio::test]
    async fn a_claude_log_already_under_this_worktree_s_entry_is_answered_where_it_is() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";

        let log = logged(
            &projects,
            here,
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
        );
        let stale = logged(
            &projects,
            "-srv-elsewhere",
            "bbbb-2222",
            "{\"said\":\"so far\"}\n",
        );

        assert_eq!(filed(&projects, "bbbb-2222", here).await, Ok(log.clone()));
        assert_eq!(
            std::fs::read_to_string(&log).unwrap(),
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
            "the log is left exactly as it was",
        );
        assert!(
            !stale.exists(),
            "and the copy that was its opening is not in the store any more",
        );
        assert!(
            !projects.join("-srv-elsewhere").join("bbbb-2222").exists(),
            "nor the directory beside it, which held nothing this one's does not",
        );
        assert!(
            projects
                .join(here)
                .join("bbbb-2222")
                .join("subagents")
                .is_dir(),
            "and this entry's own is untouched, being the one the resume reads",
        );
    }

    /// **And the directory that came back with the log is the one the resume
    /// gets**, over the one this entry already held.
    ///
    /// The copy here was the opening of the one that came home, so the directory
    /// beside it is the opening's too: it crossed with the log and the session on
    /// the far device went on writing into it, so what came back holds everything
    /// this one did. A rename will not land on a directory that exists, so the
    /// one here is put aside for the move — see [`beside_the_log`].
    #[tokio::test]
    async fn the_directory_that_came_back_with_a_claude_log_is_the_one_kept() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";
        let there = "-srv-worktrees-verkstead-limits";

        let ours = logged(&projects, here, "bbbb-2222", "{\"said\":\"so far\"}\n");
        logged(
            &projects,
            there,
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
        );

        // What each of them kept beside its copy: this device's own from before
        // the work moved, and the one that came back with the log, which holds
        // that and what the session over there added to it.
        let kept = |entry: &str, named: &str| {
            projects
                .join(entry)
                .join("bbbb-2222")
                .join("subagents")
                .join(named)
        };

        std::fs::write(kept(here, "one.jsonl"), "{}\n").unwrap();
        std::fs::write(kept(there, "one.jsonl"), "{}\n").unwrap();
        std::fs::write(kept(there, "two.jsonl"), "{}\n").unwrap();

        assert_eq!(filed(&projects, "bbbb-2222", here).await, Ok(ours));

        assert!(
            kept(here, "one.jsonl").is_file() && kept(here, "two.jsonl").is_file(),
            "the resumed session reads every subagent log and every kept tool \
             output the conversation has, this side of the move and the other",
        );
        assert!(
            !projects.join(there).join("bbbb-2222").exists(),
            "and nothing of it is left under the entry it came home under",
        );

        let mut left: Vec<String> = std::fs::read_dir(projects.join(here))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();

        assert_eq!(
            left,
            ["bbbb-2222", "bbbb-2222.jsonl"],
            "and what was put aside for the move was taken away with it",
        );
    }

    /// And where the copy under another entry is the longer of the two, that is
    /// the conversation: a session that ran on this device before the work moved
    /// left the shorter one, and what came home is where it got to.
    ///
    /// Which copy is the conversation is read off the bytes rather than off a time
    /// or a name — the shorter one being the opening of the longer, byte for byte.
    #[tokio::test]
    async fn the_claude_log_the_other_copy_is_the_opening_of_is_the_one_filed_here() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";
        let there = "-srv-worktrees-verkstead-limits";

        let ours = logged(&projects, here, "bbbb-2222", "{\"said\":\"so far\"}\n");
        let came_home = logged(
            &projects,
            there,
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
        );

        assert_eq!(
            filed(&projects, "bbbb-2222", here).await,
            Ok(ours.clone()),
            "the one that holds the other is filed under this Worktree's entry",
        );
        assert_eq!(
            std::fs::read_to_string(&ours).unwrap(),
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
            "which is every turn the conversation has had",
        );
        assert!(!came_home.exists(), "and it moved rather than being copied",);
    }

    /// Two copies that have gone different ways are two branches of one
    /// conversation, and neither is picked up: the session is re-primed, and the
    /// store is left exactly as it was for somebody to look at.
    #[tokio::test]
    async fn claude_logs_that_have_gone_different_ways_carry_nothing_on() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";

        let ours = logged(
            &projects,
            here,
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"one way\"}\n",
        );
        let theirs = logged(
            &projects,
            "-srv-worktrees-verkstead-limits",
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"the other\"}\n",
        );

        assert_eq!(
            filed(&projects, "bbbb-2222", here).await,
            Err(Missing::Diverged),
        );
        assert!(
            ours.is_file() && theirs.is_file(),
            "and both are where they were",
        );
    }

    /// A log that is nowhere in the store carries nothing on, and nothing is made
    /// for it: the fallback is Verkstead's own Resume, started straight away.
    #[tokio::test]
    async fn a_claude_log_that_did_not_cross_carries_nothing_on() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";

        logged(&projects, "-srv-elsewhere", "aaaa-1111", "{}\n");

        assert_eq!(
            filed(&projects, "bbbb-2222", here).await,
            Err(Missing::Nowhere),
        );
        assert!(!projects.join(here).exists());
    }

    /// **The Tail follows the copy the resume reads.** A store holding a log
    /// twice over answers with the one that holds the other rather than with
    /// whichever copy the directory happens to list first: a resumed claude
    /// appends to the copy the resume named, so a Tail following the opening
    /// would be writing down a Transcript that stops where that copy stopped.
    #[tokio::test]
    async fn the_claude_log_the_tail_follows_is_the_copy_the_resume_reads() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let here = "-srv-worktrees-verkstead-rate-limiting";

        let opening = logged(
            &projects,
            "-srv-elsewhere",
            "bbbb-2222",
            "{\"said\":\"so far\"}\n",
        );
        let whole = logged(
            &projects,
            here,
            "bbbb-2222",
            "{\"said\":\"so far\"}\n{\"said\":\"and the rest\"}\n",
        );

        assert_eq!(
            named(&projects, "bbbb-2222", &whole).await,
            Some(whole.clone()),
            "the copy every turn of the conversation is in",
        );
        assert_eq!(
            named(&projects, "bbbb-2222", &opening).await,
            Some(whole),
            "and the same answer whichever is preferred: the bytes say which of \
             them is the conversation, and no tiebreak is reached",
        );

        std::fs::write(
            &opening,
            "{\"said\":\"so far\"}\n{\"said\":\"the other way\"}\n",
        )
        .unwrap();

        assert_eq!(
            named(&projects, "bbbb-2222", Path::new("")).await,
            None,
            "and copies that have gone different ways are followed in neither \
             branch, the resume being refused for the same reason",
        );
    }

    /// **The entry the device holding the account answers the sync with is the one
    /// its own store keeps this Conversation's logs under**, whatever this
    /// Conversation's Worktree is called on the device about to run it.
    ///
    /// Which is the whole of the way back: the stem that device sends names an
    /// entry here that a renamed branch left empty, and the logs are under the
    /// name this checkout was cut with.
    #[tokio::test]
    async fn the_entry_answered_for_is_the_one_holding_this_conversations_logs() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");
        let cut_as = "-srv-worktrees-verkstead-mellow-quarry";

        logged(&projects, cut_as, "aaaa-1111", "{}\n");
        logged(&projects, cut_as, "bbbb-2222", "{}\n");

        assert_eq!(
            entry_holding(&projects, &["aaaa-1111".to_owned(), "bbbb-2222".to_owned()]).await,
            Some(cut_as.to_owned()),
        );
    }

    /// And it is the newest session's, that being the conversation a carried one
    /// is picked up from: an older session's log under another entry is not what a
    /// resume is made against.
    #[tokio::test]
    async fn the_entry_answered_for_is_the_newest_sessions() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");

        logged(
            &projects,
            "-srv-worktrees-verkstead-mellow-quarry",
            "aaaa-1111",
            "{}\n",
        );
        logged(
            &projects,
            "-srv-worktrees-verkstead-opencode-2",
            "bbbb-2222",
            "{}\n",
        );

        assert_eq!(
            entry_holding(&projects, &["aaaa-1111".to_owned(), "bbbb-2222".to_owned()]).await,
            Some("-srv-worktrees-verkstead-opencode-2".to_owned()),
        );
    }

    /// A store with nothing of this Conversation in it names no entry, and neither
    /// does one whose copies of a session's log have gone different ways: both
    /// leave the stem to name it, as it always did.
    #[tokio::test]
    async fn a_store_with_nothing_of_this_conversation_in_it_names_no_entry() {
        let store = tempfile::tempdir().unwrap();
        let projects = store.path().join("projects");

        logged(
            &projects,
            "-srv-worktrees-something-else",
            "cccc-3333",
            "{}\n",
        );

        assert_eq!(
            entry_holding(&projects, &["bbbb-2222".to_owned()]).await,
            None,
        );

        logged(
            &projects,
            "-srv-one",
            "bbbb-2222",
            "{\"said\":\"one way\"}\n",
        );
        logged(
            &projects,
            "-srv-other",
            "bbbb-2222",
            "{\"said\":\"the other\"}\n",
        );

        assert_eq!(
            entry_holding(&projects, &["bbbb-2222".to_owned()]).await,
            None,
            "and copies that have gone different ways name none of them",
        );
    }

    /// The directory grok grouped a Worktree's sessions under is read off the
    /// store rather than worked out, and there are two spellings of it.
    ///
    /// A path short enough to URL-encode is the group's own name; a longer one is a
    /// slug with a hash of it and the path itself in a `.cwd` file beside the
    /// sessions. Nothing here has to know where the one gives out and the other
    /// begins — the file first, the name read back second.
    #[tokio::test]
    async fn the_group_a_worktree_s_sessions_are_under_is_read_either_way_it_is_spelled() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");

        let encoded = "%2Fsrv%2Fworktrees%2Ftables";
        kept(&sessions, encoded, "aaaa-1111");

        let hashed = "srv-worktrees-verkstead-rate-limiting-8f2c1d9e";
        kept(&sessions, hashed, "bbbb-2222");
        std::fs::write(
            sessions.join(hashed).join(CWD),
            "/srv/worktrees/verkstead-rate-limiting\n",
        )
        .unwrap();

        assert_eq!(
            stands_for(&sessions, Path::new("/srv/worktrees/tables")).await,
            Some(sessions.join(encoded)),
            "the encoded name is read back as the path it stands for",
        );
        assert_eq!(
            stands_for(
                &sessions,
                Path::new("/srv/worktrees/verkstead-rate-limiting")
            )
            .await,
            Some(sessions.join(hashed)),
            "and a group grok could not name that way says so in its own file",
        );
        assert_eq!(
            stands_for(&sessions, Path::new("/srv/worktrees/rate-limiting")).await,
            None,
            "and a Worktree no group of this store stands for is a Worktree grok \
             has never run in here",
        );
    }

    /// A store with no group of this Worktree's is the fallback rather than a
    /// guess: nothing is created, nothing is moved, and the launch re-primes.
    ///
    /// Which is a device that has never had grok run in this Worktree — the first
    /// session of an arriving Conversation, whose own run leaves the group behind
    /// for the visit after it.
    #[tokio::test]
    async fn a_store_that_has_never_run_grok_in_this_worktree_carries_nothing_on() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = Path::new("/var/lib/verkstead/worktrees/verkstead-rate-limiting");

        let arrived = kept(
            &sessions,
            "%2Fsrv%2Fwork%2Fverkstead-rate-limiting",
            "bbbb-2222",
        );

        assert_eq!(
            relocated(&sessions, "bbbb-2222", worktree).await,
            None,
            "there is nowhere in this store a session of this Worktree's belongs, \
             so there is nothing to resume against",
        );

        assert!(
            arrived.is_file(),
            "and what arrived is left exactly where the sync put it: the next \
             session's Transcript still follows it, and the visit after this one \
             has a group to be moved into",
        );
    }

    /// And a session directory that did not come across at all is the same answer,
    /// which is a memory sync that carried nothing.
    #[tokio::test]
    async fn a_session_whose_directory_did_not_cross_carries_nothing_on() {
        let store = tempfile::tempdir().unwrap();
        let sessions = store.path().join("sessions");
        let worktree = Path::new("/srv/worktrees/tables");

        kept(&sessions, "%2Fsrv%2Fworktrees%2Ftables", "aaaa-1111");

        assert_eq!(
            relocated(&sessions, "bbbb-2222", worktree).await,
            None,
            "the group is here and the session is not",
        );
    }

    /// A percent-encoded name reads back as the path it spells, and a name that is
    /// not one reads back as nothing.
    ///
    /// The inverse of somebody else's encoding rather than a second copy of it:
    /// what it has to get right is the escape and the byte it stands for, and a
    /// name it cannot read is a group this does not claim.
    #[test]
    fn an_encoded_name_reads_back_as_the_path_it_spells() {
        assert_eq!(
            decoded("%2Fsrv%2Fworktrees%2Ftables").as_deref(),
            Some("/srv/worktrees/tables"),
        );
        assert_eq!(
            decoded("srv-worktrees-tables").as_deref(),
            Some("srv-worktrees-tables"),
            "a name with nothing escaped in it is itself",
        );
        assert_eq!(
            decoded("%C3%A5rsrapport").as_deref(),
            Some("årsrapport"),
            "and a character escaped a byte at a time is the character",
        );
        assert_eq!(decoded("%2").as_deref(), None, "a cut escape is not a name");
        assert_eq!(
            decoded("%zz").as_deref(),
            None,
            "and nor is one that is not hexadecimal",
        );
    }
}

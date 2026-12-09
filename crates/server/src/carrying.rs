//! Which of the two an arrival's session turned out to be — the harness's own
//! resume of the conversation that crossed, or Verkstead's own Resume — said on
//! the Timeline (ADR-0020, *Transfer*).
//!
//! **Because the human sees one press and two outcomes.** *Transfer to…* lands
//! the work on another machine and something starts there; what starts is either
//! a **Carried Conversation**, which picks up mid-sentence, or Verkstead's own
//! **Resume**, which starts the state again from the record. Both are complete
//! ways to take up work that has arrived and neither is a failure — and from the
//! outside they are one session appearing on the Timeline. So each of them says
//! which it was, and the second says why it was not the first.
//!
//! **Every reason is a real situation rather than an error**, which is why each
//! is a sentence of its own rather than one about a resume that did not happen:
//! a Profile that shares no memory carried no store, a Profile changed under the
//! Conversation left a record no other backend can read, a Conversation moved
//! before it had ever run a session has nothing to carry on. Nothing about any of
//! them is the human's to put right, and nothing waits on one: whatever the
//! arrival takes the work up with is already on its way by the time the Notice is
//! written.
//!
//! **Where it is written is where it is known**, and the six reasons are known
//! in three places. The arrival knows there is no session on the record, before
//! anything is launched — see [`crate::peer::transfers`]; so does the launch that
//! reads a cut-off for itself, which is the same absence found at the other end
//! — see [`crate::resume`]. The launch knows the other four, the last of them
//! only once the memory sync it runs has had its say — see
//! [`crate::sessions::continuing`]. And the refusal is known only
//! after the harness has been asked and has said no, which is the relay reading
//! the ending of a session that never added a line to the record it was resuming
//! — see [`crate::sessions::relay`].

use sqlx::SqlitePool;

use crate::nudge::Nudges;
use crate::store::{self, AgentType};

/// What left a conversation standing to be carried on: the work arriving from
/// another machine, an answer that widened the sandbox the agent was waiting in
/// (ADR-0028, *The carrying-on is the Carried Conversation's, on this device*),
/// the session being cut off part way through its step, or the kernel killing it
/// for passing its **Memory Ceiling** (ADR-0032).
///
/// The machinery is one and the occasion is what the human is told: an arrival
/// says where the work came from, an answer says which question set ended the
/// session to add to it, a cut-off says the session that stopped here is the one
/// that has been picked up — and nothing about why it stopped, the stop's own
/// Notice having said that already — and a memory kill says what stopped it,
/// which is the one of the five Verkstead knows and has already said in a Notice
/// of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Occasion {
    /// A Transfer landed the work here.
    Arrived,

    /// Answering this Set added to the sandbox, so the session waiting on it was
    /// ended to be carried on in a wider one.
    Widened(i64),

    /// This Set of Verkstead's own, asked for the session's call to move the
    /// work, was answered *Keep it here*: the session that called was ended for
    /// the move and is carried on where it is (ADR-0029).
    Kept(i64),

    /// The session was **cut off**: stopped part way through its step rather than
    /// finishing it, so what it had in its head is what the launch after it is
    /// for.
    ///
    /// **The one occasion with nothing beside it**, where the other three carry
    /// the arrival or the Set that is the whole of what the human needs told. A
    /// stop said why it stopped in a Notice of its own at the time, so this says
    /// only which of the two resumes the session in front of them is.
    CutOff,

    /// And the fifth: the session was **killed by the kernel for passing its
    /// Memory Ceiling**, carrying the figure it passed (ADR-0032).
    ///
    /// An [`Occasion::CutOff`] by every mechanism — nobody ended it, its step
    /// did not finish, and what the launch picks up is the turn it was having —
    /// and an occasion of its own for two reasons. The Timeline says what
    /// stopped it, because here Verkstead knows: a kernel kill is not the
    /// silence a crash or a shutdown leaves, and the Notice written at the kill
    /// said the Conversation was being carried on, so the clause beside the
    /// session says which carrying on it turned out to be. And the note the
    /// carried session is primed with names the ceiling, which is the one place
    /// ADR-0032 amends ADR-0030's rule that a carried session is told nothing
    /// about why it stopped: this session is mid-turn in the thing that killed
    /// it, and it is the one reader the silence is wrong for.
    RanOutOfMemory(u64),
}

impl Occasion {
    /// The occasion a row of the record names — see
    /// [`store::Continued::widened_by`].
    pub(crate) fn of(continued: &store::Continued) -> Self {
        match (
            continued.widened_by,
            continued.kept_here_by,
            continued.cut_off,
            continued.memory_killed,
        ) {
            (Some(set), _, _, _) => Self::Widened(set),
            (None, Some(set), _, _) => Self::Kept(set),
            (None, None, true, memory_killed) => Self::cut_off(memory_killed),
            (None, None, false, _) => Self::Arrived,
        }
    }

    /// The occasion a session cut off part way through its step is said under:
    /// the kill where the kernel is what cut it off, and the ordinary cut-off
    /// where it is not (ADR-0032).
    ///
    /// **One reading for the two callers**, which is the whole of why it is a
    /// call rather than a match written twice. [`Occasion::of`] above reads it
    /// off a row the launch is about to spend, and [`crate::resume`] reads it
    /// off the ceiling it has just taken from the killed session's own ending —
    /// the same question, a moment apart, and a Timeline that answered it two
    /// ways would say a kill was an ordinary stop in whichever of the two
    /// nobody had thought about.
    pub(crate) fn cut_off(memory_killed: Option<u64>) -> Self {
        match memory_killed {
            Some(bytes) => Self::RanOutOfMemory(bytes),
            None => Self::CutOff,
        }
    }

    /// The opening clause both outcomes say it in.
    fn opening(self) -> String {
        match self {
            Self::Arrived => "This conversation arrived part way through".to_owned(),
            Self::Widened(set) => format!(
                "Answering question set {set} added to the sandbox, so the session waiting on \
                 it was ended part way through"
            ),
            Self::Kept(set) => format!(
                "Question set {set} kept the work here, so the session that asked to move it was \
                 ended part way through"
            ),
            Self::CutOff => "The session that stopped here was part way through".to_owned(),

            // No figure in it, unlike the note and unlike the Notice the kill
            // wrote a row up this Timeline: the human has read what the session
            // passed, and what this clause is for is which of the two resumes
            // the session in front of them is.
            Self::RanOutOfMemory(_) => {
                "The session that ran out of memory here was part way through".to_owned()
            }
        }
    }
}

/// Why the session started for an arriving Conversation is Verkstead's own
/// Resume rather than the harness's resume of the conversation that crossed.
///
/// One variant per real situation, each carrying what its sentence names. None
/// of them is an error and none of them is refused for: the session starts
/// either way, and what this settles is what the Timeline says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Instead {
    /// The Conversation arrived before it had ever run a session — or its
    /// sessions ran on a backend that named none and whose own id was never
    /// written down. Known at the arrival, there being nothing to carry on.
    NoSession,

    /// The Pairing this session runs under is another harness than the one that
    /// conversation was had on, a Profile having been changed under the
    /// Conversation.
    AnotherHarness {
        /// The harness whose record crossed.
        ran: AgentType,

        /// And the one this session runs on, which cannot read it.
        running: AgentType,
    },

    /// Verkstead has no resume line for that harness. None of the four is this
    /// today, and a fifth landing without one is.
    NoResumeLine(AgentType),

    /// The Profile's memory switch is off, so nothing of the harness's store
    /// travelled with the work: a session that runs from a copy starts new exactly
    /// as it does where the Profile is bound, and this is that rule reaching the
    /// arrival.
    MemoryOff(AgentType),

    /// No record where the memory sync should have left one — the part came over
    /// empty, the Worktree's stem came out differently on this device, or the
    /// relocation could not name a destination on it.
    NoRecord(AgentType),

    /// The record is there more than once and nothing says which of the copies
    /// is the conversation, which is what an account written by an older
    /// Verkstead holds. Resuming one of them would pick a conversation up where
    /// it was not left, so none of them is — see
    /// [`crate::transcript::Missing::Diverged`].
    Diverged(AgentType),

    /// The harness was asked and would not: the one reason known after the
    /// launch rather than before it.
    Refused {
        /// Which harness said no.
        harness: AgentType,

        /// And the session it was told to resume, which is the name the record
        /// knows that conversation by.
        session: String,
    },
}

impl Instead {
    /// The Notice, whole.
    ///
    /// Two sentences either way: what was started, and why it was that rather
    /// than the other. The reason is the clause [`Instead::because`] writes, and
    /// the frame around it is the same for all of them but the first — a
    /// Conversation with no session on its record arrived part way through
    /// nothing, so there is no conversation to name and no harness to name it by.
    fn saying(&self, occasion: Occasion) -> String {
        let Some(harness) = self.harness() else {
            return match occasion {
                Occasion::Arrived => {
                    "This conversation arrived with no session on its record to carry on from. \
                     What starts here is Verkstead's own resume, primed from this timeline."
                        .to_owned()
                }
                Occasion::Widened(set) => format!(
                    "Answering question set {set} added to the sandbox, and there's no session on \
                     the record to carry on from. What starts now is Verkstead's own resume, \
                     primed from this timeline."
                ),
                Occasion::Kept(set) => format!(
                    "Question set {set} kept the work here, and there's no session on the record \
                     to carry on from. What starts now is Verkstead's own resume, primed from \
                     this timeline."
                ),
                Occasion::CutOff => "The session that stopped here isn't named on the record, so \
                                     there's no conversation to carry on from. What starts now \
                                     is Verkstead's own resume, primed from this timeline."
                    .to_owned(),
                Occasion::RanOutOfMemory(_) => "The session that ran out of memory here isn't \
                                                named on the record, so there's no conversation \
                                                to carry on from. What starts now is Verkstead's \
                                                own resume, primed from this timeline."
                    .to_owned(),
            };
        };

        format!(
            "{opening} a conversation with {harness}. The session here is Verkstead's own resume, \
             started again from this timeline, because {because}.",
            opening = occasion.opening(),
            harness = harness.word(),
            because = self.because(occasion),
        )
    }

    /// The clause that says which situation this was — in the middle of the
    /// sentence above, and the whole of what the log says.
    fn because(&self, occasion: Occasion) -> String {
        match self {
            Self::NoSession => "there's no session on the record to carry on from".to_owned(),

            Self::AnotherHarness { ran, running } => format!(
                "that conversation was on {ran} and this session runs on {running}, and one \
                 harness can't read another's record",
                ran = ran.word(),
                running = running.word(),
            ),

            Self::NoResumeLine(harness) => format!(
                "Verkstead doesn't carry a conversation on from a {harness} session",
                harness = harness.word(),
            ),

            Self::MemoryOff(harness) => format!(
                "this agent profile doesn't share its account's memory, so {harness}'s record of \
                 that conversation didn't travel with the work",
                harness = harness.word(),
            ),

            Self::NoRecord(harness)
                if matches!(
                    occasion,
                    Occasion::Widened(_)
                        | Occasion::Kept(_)
                        | Occasion::CutOff
                        | Occasion::RanOutOfMemory(_)
                ) =>
            {
                format!(
                    "{harness}'s record of that conversation isn't where {harness} looks for it \
                     under this worktree's path",
                    harness = harness.word(),
                )
            }

            Self::NoRecord(harness) => format!(
                "{harness}'s record of that conversation isn't on this device under this \
                 worktree's path. The memory sync carried none of it, or it landed where \
                 {harness} won't look",
                harness = harness.word(),
            ),

            Self::Diverged(harness) => format!(
                "this account holds {harness}'s record of that conversation more than once, and \
                 there's no telling which of them is the conversation",
                harness = harness.word(),
            ),

            Self::Refused { harness, session } => format!(
                "{harness} wouldn't resume session `{session}`",
                harness = harness.word(),
            ),
        }
    }

    /// Which harness this is about, where it is about one. `None` is
    /// [`Instead::NoSession`] alone, there being no conversation and so no
    /// harness that had it — which is also what gives that one a sentence of its
    /// own above.
    fn harness(&self) -> Option<AgentType> {
        match self {
            Self::NoSession => None,
            Self::AnotherHarness { ran, .. } => Some(*ran),
            Self::NoResumeLine(harness)
            | Self::MemoryOff(harness)
            | Self::NoRecord(harness)
            | Self::Diverged(harness)
            | Self::Refused { harness, .. } => Some(*harness),
        }
    }

    /// And the same reason for the log, where every one of these is said too — a
    /// server's operator reads the log and the human reads the Timeline.
    pub(crate) fn logged(&self, occasion: Occasion) -> String {
        self.because(occasion)
    }
}

/// Say on `conversation_id`'s Timeline that what was started for it is
/// Verkstead's own Resume, and which of the reasons it was.
///
/// Written whether or not anybody is looking and never refused for: what the
/// arrival is taking the work up with is settled by the time this is called, and
/// a Notice that could not be written costs the telling rather than the work.
///
/// **Which is not to say a session is running.** Two of the three callers are in
/// front of one — the arrival that found no session on the record, and the launch
/// that found it could not resume — and what they are saying is what the session
/// they are about to start, or have just declined to make a resume of, is going to
/// be. The third reads it off a session that has ended.
pub(crate) async fn instead(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    occasion: Occasion,
    why: &Instead,
) {
    tracing::info!(
        conversation_id,
        ?occasion,
        "the conversation this Conversation was part way through is not being carried on, so \
         what was started for it is Verkstead's own Resume: {}",
        why.logged(occasion),
    );

    noted(pool, nudges, conversation_id, &why.saying(occasion)).await;
}

/// And the other outcome: the session started here *is* the harness's resume of
/// the conversation that crossed.
///
/// Said for the reason the refusals are said. A resumed agent picks up
/// mid-sentence and a re-primed one starts again from the record, and the human
/// pressing *Transfer to…* sees a session either way — so the one that worked
/// says so as plainly as the ones that did not.
///
/// **And said once there is a process**, unlike any of them: this is the only one
/// of the two outcomes that a launch can still fail its way out of after it has
/// been decided on, so it is written where a session is certain rather than where
/// the decision was made. See [`crate::sessions::continuing`], which decides it.
pub(crate) async fn carried_on(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    occasion: Occasion,
    harness: AgentType,
    session: &str,
) {
    noted(
        pool,
        nudges,
        conversation_id,
        &carrying_it_on(occasion, harness, session),
    )
    .await;
}

/// The Notice [`carried_on`] writes, whole — parted from the writing so that
/// what the human reads can be read by a test.
fn carrying_it_on(occasion: Occasion, harness: AgentType, session: &str) -> String {
    let from = match occasion {
        Occasion::Arrived => " from the record the memory sync brought over",
        Occasion::Widened(_) => " in the wider sandbox",

        // A session kept here, one cut off here and one the kernel killed here
        // all stayed where they were, so there is nowhere to name and nothing
        // was put right first.
        Occasion::Kept(_) | Occasion::CutOff | Occasion::RanOutOfMemory(_) => "",
    };

    format!(
        "{opening} a conversation with {harness}, and the session started here carries it \
         on. Verkstead told {harness} to resume session `{session}`{from}.",
        opening = occasion.opening(),
        harness = harness.word(),
    )
}

/// And the one thing a fallback costs that the reasons above do not say: the
/// **Answers** to a Question Set the gone session had already been given, which
/// nothing now is going to read.
///
/// The Set was answered and the session that was to act on those answers is the
/// one not being carried on, so what the human decided reaches nobody: the
/// session that had their picks is gone, and whatever starts instead begins from
/// the record, which holds the decisions and nothing about how far the doing had
/// got. Said because they made those decisions and would otherwise watch the
/// work start again over the top of them with the Timeline saying only that a
/// resume could not be made.
///
/// **Beside [`instead`] rather than inside it**, because the two are different
/// facts and only one of them is every fallback's: a Conversation carried on
/// over a Set nobody had answered loses nothing here, the question still being
/// the human's to answer. So this is written by the caller that knows the Set was
/// answered, and the reason the resume could not be made is [`instead`]'s to say
/// in the Notice beside it.
///
/// Written whether or not anybody is looking and never refused for, as every
/// Notice in this module is: what starts is settled by the time this is called,
/// and one that could not be written costs the telling rather than the work.
pub(crate) async fn stranded(
    pool: &SqlitePool,
    nudges: &Nudges,
    conversation_id: i64,
    set_id: i64,
) {
    tracing::info!(
        conversation_id,
        set_id,
        "the session that was to act on this Set's Answers is not being carried on, so \
         nothing here has read them",
    );

    noted(pool, nudges, conversation_id, &nobody_read(set_id)).await;
}

/// The Notice [`stranded`] writes, whole — parted from the writing for
/// [`carrying_it_on`]'s reason.
fn nobody_read(set_id: i64) -> String {
    format!(
        "You answered question set {set_id}, and the session that was to act on your answers \
         isn't being carried on, so nothing here has read them. What runs now starts from this \
         timeline instead."
    )
}

/// One sentence on the Conversation's Timeline, and the pages told it is there.
///
/// [`crate::mirroring::memory`]'s own write beside the sync these are mostly
/// about: a Notice rather than a refusal, every time.
async fn noted(pool: &SqlitePool, nudges: &Nudges, conversation_id: i64, line: &str) {
    match store::note(pool, conversation_id, line).await {
        Ok(_) => nudges.announce(verkstead_schema::Nudge::Conversation {
            conversation: conversation_id,
        }),

        Err(error) => tracing::error!(
            error = ?error,
            conversation_id,
            "saying on the Timeline which resume an arriving Conversation was taken up with failed",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each reason names itself, and names the harness it is about: what the
    /// human is reading is why the session in front of them is not the one that
    /// was mid-sentence on the other machine.
    #[test]
    fn every_reason_says_which_one_it_was() {
        let said = Instead::MemoryOff(AgentType::CLAUDE).saying(Occasion::Arrived);

        assert!(
            said.contains("doesn't share its account's memory"),
            "the memory switch is named: {said:?}",
        );
        assert!(
            said.contains("Verkstead's own resume"),
            "and what was started instead: {said:?}",
        );

        let said = Instead::AnotherHarness {
            ran: AgentType::CLAUDE,
            running: AgentType::CODEX,
        }
        .saying(Occasion::Arrived);

        assert!(
            said.contains("claude") && said.contains("codex"),
            "both harnesses are named, the record's and the session's: {said:?}",
        );

        let said = Instead::NoRecord(AgentType::GROK).saying(Occasion::Arrived);

        assert!(
            said.contains("grok") && said.contains("isn't on this device"),
            "the record that is not here is named by the harness that keeps it: {said:?}",
        );

        let said = Instead::Diverged(AgentType::CLAUDE).saying(Occasion::Arrived);

        assert!(
            said.contains("more than once")
                && said.contains("no telling which of them is the conversation"),
            "the record being there more than once is named, and not a count or a \
             cause nothing here knows: {said:?}",
        );

        let said = Instead::Refused {
            harness: AgentType::OPENCODE,
            session: "ses_01".to_owned(),
        }
        .saying(Occasion::Arrived);

        assert!(
            said.contains("opencode wouldn't resume session `ses_01`"),
            "and a refusal names the session it was refused for: {said:?}",
        );
    }

    /// And the one with no conversation behind it says that instead of naming a
    /// harness that never ran.
    #[test]
    fn a_conversation_with_no_session_says_there_was_nothing_to_carry_on() {
        let said = Instead::NoSession.saying(Occasion::Arrived);

        assert!(
            said.contains("no session on its record to carry on from"),
            "the reason is the absence itself: {said:?}",
        );
        assert!(
            !said.contains("claude") && !said.contains("an agent"),
            "and no harness is named, there being no conversation to have had one: {said:?}",
        );
    }

    /// **An answer that widened the sandbox names its question set** rather than
    /// a move: the human answered on this device and nothing arrived (ADR-0028).
    #[test]
    fn a_widened_sandbox_names_the_question_set_rather_than_a_move() {
        let said = Instead::Refused {
            harness: AgentType::CLAUDE,
            session: "ses_01".to_owned(),
        }
        .saying(Occasion::Widened(7));

        assert!(
            said.contains("Answering question set 7 added to the sandbox"),
            "the question set is named: {said:?}",
        );
        assert!(
            said.contains("claude wouldn't resume session `ses_01`"),
            "and the reason as a move says it: {said:?}",
        );
        assert!(
            !said.contains("arrived"),
            "and no move is claimed: {said:?}"
        );

        let said = Instead::NoSession.saying(Occasion::Widened(7));

        assert!(
            said.contains("question set 7") && said.contains("no session on the record"),
            "a widened sandbox with nothing to carry on says both: {said:?}",
        );
    }

    /// **And *Keep it here* names its question set and keeps the work where it
    /// is**: nothing moved and nothing arrived (ADR-0029).
    #[test]
    fn keeping_the_work_here_names_the_question_set_and_no_move() {
        let said = Instead::NoRecord(AgentType::CLAUDE).saying(Occasion::Kept(9));

        assert!(
            said.contains("Question set 9 kept the work here"),
            "the question set is named: {said:?}",
        );
        assert!(
            said.contains("isn't where claude looks for it"),
            "and the record is looked for where the work never left: {said:?}",
        );
        assert!(
            !said.contains("arrived") && !said.contains("memory sync"),
            "and no move is claimed: {said:?}"
        );
    }

    /// **And a session that was cut off says only which resume this is**: why it
    /// stopped was said by the stop's own Notice at the time, and a second
    /// telling would be the human reading the same bad news twice.
    #[test]
    fn a_cut_off_session_says_which_resume_it_is_and_not_why_it_stopped() {
        let said = Instead::NoResumeLine(AgentType::CLAUDE).saying(Occasion::CutOff);

        assert!(
            said.contains("The session that stopped here was part way through"),
            "the occasion is the stop itself: {said:?}",
        );
        assert!(
            said.contains("Verkstead's own resume"),
            "and what was started instead: {said:?}",
        );
        assert!(
            !said.contains("arrived") && !said.contains("question set"),
            "and neither a move nor a Set is claimed: {said:?}",
        );

        let said = Instead::NoSession.saying(Occasion::CutOff);

        assert!(
            said.contains("isn't named on the record"),
            "a session Verkstead can't name is the absence itself: {said:?}",
        );
    }

    /// And the one that worked names the session it resumed, with nothing about
    /// where it came from: a cut-off session never went anywhere.
    #[test]
    fn a_cut_off_carried_on_names_the_session_and_no_journey() {
        let said = carrying_it_on(Occasion::CutOff, AgentType::CLAUDE, "ses_01");

        assert!(
            said.contains(
                "The session that stopped here was part way through a conversation with claude"
            ),
            "the stop is the occasion: {said:?}",
        );
        assert!(
            said.contains("carries it on") && said.contains("resume session `ses_01`"),
            "and the session it was told to resume is named: {said:?}",
        );
        assert!(
            !said.contains("memory sync") && !said.contains("wider sandbox"),
            "and nothing of a move or a widening, a cut-off session never having gone \
             anywhere: {said:?}",
        );
    }

    /// **And the fifth occasion says what stopped it**, which is the one of the
    /// five Verkstead knows: a session the kernel killed for passing its ceiling
    /// was not a stop anybody decided on and not the silence a crash leaves
    /// (ADR-0032).
    ///
    /// The figure is not in this clause. The Notice written at the kill named it
    /// a row up the same Timeline, and what this one is for is which of the two
    /// resumes the session in front of the human is.
    #[test]
    fn a_memory_kill_says_what_stopped_the_session_and_not_the_figure() {
        let said = carrying_it_on(
            Occasion::RanOutOfMemory(8 * 1024 * 1024 * 1024),
            AgentType::CLAUDE,
            "ses_01",
        );

        assert!(
            said.contains(
                "The session that ran out of memory here was part way through a conversation \
                 with claude"
            ),
            "the kill is the occasion: {said:?}",
        );
        assert!(
            said.contains("carries it on") && said.contains("resume session `ses_01`"),
            "and the session it was told to resume is named: {said:?}",
        );
        assert!(
            !said.contains("8 GB") && !said.contains("ceiling"),
            "and the figure is the Notice's rather than this clause's: {said:?}",
        );

        let said = Instead::NoSession.saying(Occasion::RanOutOfMemory(8 * 1024 * 1024 * 1024));

        assert!(
            said.contains("The session that ran out of memory here isn't named on the record"),
            "and a session Verkstead can't name is still the kill's own absence: {said:?}",
        );
    }

    /// And the occasion is read off the row the launch spends: the flag says the
    /// session was cut off part way through its step, and the figure beside it
    /// says the kernel is what cut it off.
    #[test]
    fn the_occasion_a_row_names_is_read_off_its_own_columns() {
        let standing = |cut_off, memory_killed| store::Continued {
            session_id: "ses_01".to_owned(),
            agent_type: AgentType::CLAUDE,
            widened_by: None,
            kept_here_by: None,
            cut_off,
            memory_killed,
        };

        assert_eq!(
            Occasion::of(&standing(true, Some(8 * 1024 * 1024 * 1024))),
            Occasion::RanOutOfMemory(8 * 1024 * 1024 * 1024),
        );
        assert_eq!(Occasion::of(&standing(true, None)), Occasion::CutOff);
        assert_eq!(Occasion::of(&standing(false, None)), Occasion::Arrived);
    }

    /// And the other reader of that figure reads it the same way, which is what
    /// [`Occasion::cut_off`] is for: `crate::resume` has the ceiling in hand
    /// before there is a row to read it off, and says the clause out of it where
    /// it cannot write the row at all.
    ///
    /// Said as its own test because the two callers are a seam: a kill the row
    /// called a kill and the sentence called an ordinary stop would be one
    /// Timeline contradicting itself about the same session.
    #[test]
    fn the_occasion_a_cut_off_is_said_under_is_one_reading_for_both_its_readers() {
        assert_eq!(
            Occasion::cut_off(Some(8 * 1024 * 1024 * 1024)),
            Occasion::RanOutOfMemory(8 * 1024 * 1024 * 1024),
        );
        assert_eq!(Occasion::cut_off(None), Occasion::CutOff);

        let standing = |memory_killed| store::Continued {
            session_id: "ses_01".to_owned(),
            agent_type: AgentType::CLAUDE,
            widened_by: None,
            kept_here_by: None,
            cut_off: true,
            memory_killed,
        };

        for memory_killed in [Some(8 * 1024 * 1024 * 1024), None] {
            assert_eq!(
                Occasion::of(&standing(memory_killed)),
                Occasion::cut_off(memory_killed),
                "a row and a figure in hand are the one occasion: {memory_killed:?}",
            );
        }
    }
}

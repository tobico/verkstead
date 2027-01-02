//! What a session says about itself in an escape sequence on its own terminal:
//! the state it is in, and the name its harness gave it.
//!
//! **OpenCode's, and nothing else's so far.** opencode 2 writes an operating
//! system command numbered 7501 whenever what it is doing changes — a terminal
//! that understands one draws a spinner on its tab off it — and in doing so it
//! answers the two questions Verkstead was otherwise reading off the screen and
//! out of the store. Measured against opencode **2.3.0** on Linux, driven under
//! a pseudo-terminal:
//!
//! ```text
//! ESC ] 7501 ; state=idle:app=opencode ESC \
//! ESC ] 7501 ; state=working:app=opencode:title=R3JlZXRpbmc= ESC \
//! ESC ] 7501 ; state=working:id=ses_dddf2a62cffeBPZywTtkczzkHj:app=opencode:title=R3JlZXRpbmc= ESC \
//! ESC ] 7501 ; state=clear:id=ses_dddf2a62cffeBPZywTtkczzkHj ESC \
//! ```
//!
//! The payload is colon-separated `key=value` fields, and the keys 2.3.0's own
//! emitter carries are `state`, `id`, `app`, `title`, `msg`, `progress` and
//! `kind` — `title` and `msg` base64, which is what keeps a colon out of a
//! value. Two of the seven are read here and the rest are decoration: the
//! `state`, which is [`State`], and the `id`, which is the row the session
//! turned out to be in its store and the id `opencode --session` takes.
//!
//! **It is unconditional.** The sequence is also a query — opencode writes
//! `ESC ] 7501 ; ? ESC \` on startup, and a terminal that handles it answers
//! with the states it supports — and a reader might expect the reports to wait
//! on that answer. They do not: Verkstead's pseudo-terminal answers nothing,
//! and 2.3.0 reported throughout anyway. The query itself carries no `state`,
//! so it reads as nothing to say.
//!
//! **Nothing here is about which session wrote it.** What arrives on a
//! session's terminal is the session and whatever its tools started, so a
//! nested agent reporting a state of its own would be read as this session's.
//! That costs nothing in either direction: a nested `working` is a session
//! whose tool is working, which is a session at work; and a nested `idle` is
//! still behind the three-second quiet the judgement asks for beside the
//! report, which an outer opencode repainting its own frames never meets. See
//! [`crate::sessions::Idle`], which is where the two are put together.
//!
//! The same bargain the usage-limit phrase and the idle signature make — see
//! [`crate::limits`]: the sequence is the backend's and will move, so it is
//! read in one place and costs one edit when it does.

use crate::store;

/// One session, read for what it says about itself.
///
/// Held by the relay and fed everything the session printed, because that is
/// where it arrives — see [`crate::sessions`], which is also where what comes
/// back is put to use.
pub(crate) struct Watch {
    /// The beginning of a sequence whose rest has not arrived.
    ///
    /// Held across reads for the reason the Capture holds the beginning of a
    /// character: a read off a pseudo-terminal lands wherever the kernel put
    /// it, and a sequence falling across the boundary is the ordinary case
    /// rather than the strange one. Bounded — see [`HELD`].
    held: String,
}

/// What one sequence said, as far as this reads one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Said {
    /// The state the session reported, which is what it is judged by.
    pub(crate) state: State,

    /// And the id its harness is keeping this session under, where the report
    /// carried one.
    ///
    /// `None` on the reports of a session that has not been created in the
    /// store yet, which is the first few of every session's life: 2.3.0
    /// reported `working` twice before it had an id to report.
    pub(crate) session: Option<String>,
}

/// Whether the state a session reported is it at work.
///
/// **One word against all the others**, because the question being asked of
/// this is whether there is anything going on. 2.3.0 reports `idle`, `working`
/// and `clear`, and the states it names in its own capability handshake are
/// `idle`, `working`, `done`, `blocked` and `error` — of which `working` alone
/// is a session with something going on. The other four are a session that has
/// finished, one waiting on a human and one that has fallen over, each of them
/// a session sitting there. So the reading is `working` against everything
/// else, and the sixth word opencode adds lands on the right side of it without
/// an edit here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// It is doing something.
    Working,

    /// It is not.
    AtRest,
}

impl State {
    /// Whether the session is sitting there, which is what the judgement wants
    /// — see [`crate::sessions::Idle`].
    pub(crate) fn at_rest(self) -> bool {
        matches!(self, State::AtRest)
    }

    /// The state a report named, and `None` where it named none this reads as
    /// a state at all — the empty string, which is a field with nothing after
    /// its `=`.
    fn named(state: &str) -> Option<State> {
        match state {
            "" => None,
            "working" => Some(State::Working),
            _ => Some(State::AtRest),
        }
    }
}

/// The sequence this reads, as far as the semicolon: an operating system
/// command numbered 7501.
const OPENS: &str = "\u{1b}]7501;";

/// How much of a sequence that has not ended is held before it is given up on.
///
/// 2.3.0's longest report is a little over a hundred bytes — a state, an id,
/// the app and a base64 title — so this is generous by any reading of the
/// format. What it is really for is the opener that never ends: a session
/// printing a megabyte after one should not be a megabyte held in memory
/// against the chance that the sequence was going to finish.
const HELD: usize = 4 * 1024;

/// Whether a session on `agent_type` says anything about itself at all.
///
/// One arm per backend rather than a scan every session pays for: what is being
/// looked for is one backend's sequence, and a backend that leaves none would be
/// a search of every byte it ever printed for something that is not there.
///
/// Read twice — here, to decide whether to look, and in
/// [`crate::sessions::Agents::judged`], to decide what to make of what is found
/// — which is why it is a question rather than the [`Watch`] itself.
pub(crate) fn reports(agent_type: store::AgentType) -> bool {
    match agent_type {
        store::AgentType::OPENCODE => true,

        // Everything else, a plugin harness included: a plugged session says what
        // it has to say through its component rather than on its terminal, so
        // there is no sequence here to look for.
        _ => false,
    }
}

impl Watch {
    /// Watch a session on `agent_type`, where that backend says anything at
    /// all — and `None` where it does not, which is a session nothing here
    /// reads. See [`reports`].
    pub(crate) fn of(agent_type: store::AgentType) -> Option<Watch> {
        reports(agent_type).then(|| Watch {
            held: String::new(),
        })
    }

    /// Everything the session reported in `text`, in the order it said it.
    ///
    /// Empty is the ordinary answer: a report is one sequence among the
    /// thousands of bytes a frame is drawn with, and most reads carry none.
    pub(crate) fn printed(&mut self, text: &str) -> Vec<Said> {
        self.held.push_str(text);

        let mut said = Vec::new();

        loop {
            let Some(opens) = self.held.find(OPENS) else {
                // Nothing here is the beginning of one, but for the last few
                // bytes, which may be: `ESC ]` at the end of a read is the
                // opener itself split in two.
                let keep = self.held.len().saturating_sub(OPENS.len() - 1);
                self.forget(keep);
                break;
            };

            let from = opens + OPENS.len();

            match ends(&self.held[from..]) {
                // Whole: read it, and go on from where it ended, there being
                // no reason one read should carry only one.
                Ends::At { payload, past } => {
                    if let Some(one) = read(payload) {
                        said.push(one);
                    }

                    self.forget(from + past);
                }

                // The rest of it has not arrived. Hold it from the opener, so
                // that the next read carries on from where this one stopped.
                Ends::Unarrived => {
                    self.forget(opens);
                    break;
                }

                // And an opener whose payload runs into an escape that is not
                // the end of it, which is not this sequence after all: the
                // opener goes, and whatever is behind it is read instead.
                Ends::Abandoned => self.forget(from),
            }
        }

        // Whatever is still held is the beginning of a sequence. One that has
        // grown past anything the format could hold is one that was never
        // going to end.
        if self.held.len() > HELD {
            self.held.clear();
        }

        said
    }

    /// Everything before `from` has been read. On a character boundary,
    /// because what is held is text.
    fn forget(&mut self, from: usize) {
        let Some(from) = self
            .held
            .char_indices()
            .map(|(at, _)| at)
            .chain(std::iter::once(self.held.len()))
            .find(|at| *at >= from)
        else {
            return;
        };

        self.held.drain(..from);
    }
}

/// How a sequence's payload ends, `rest` being everything after its opener.
enum Ends<'a> {
    /// There: the payload, and how far past the terminator the next sequence
    /// could start.
    At { payload: &'a str, past: usize },

    /// Not yet — neither the terminator nor enough of it to tell has arrived.
    Unarrived,

    /// And not at all: what the payload runs into is another sequence
    /// altogether.
    Abandoned,
}

/// Where the payload at the front of `rest` ends.
///
/// Both terminators an operating system command takes: a bell, and the string
/// terminator `ESC \`. 2.3.0 writes the second — every report measured ended
/// that way — and the first is read because it is the form the sequence is
/// specified with and the one opencode's own reader of it accepts.
fn ends(rest: &str) -> Ends<'_> {
    let Some(at) = rest.find(['\u{7}', '\u{1b}']) else {
        return Ends::Unarrived;
    };

    if rest[at..].starts_with('\u{7}') {
        return Ends::At {
            payload: &rest[..at],
            past: at + 1,
        };
    }

    match rest[at..].chars().nth(1) {
        Some('\\') => Ends::At {
            payload: &rest[..at],
            past: at + 2,
        },

        // An escape with nothing yet behind it: whether it is this sequence's
        // terminator is the next read's to say.
        None => Ends::Unarrived,

        Some(_) => Ends::Abandoned,
    }
}

/// What one payload says, and `None` where it says nothing this reads — the
/// query opencode opens with, whose payload is a bare `?`, and any report
/// naming no state.
fn read(payload: &str) -> Option<Said> {
    let mut state = None;
    let mut session = None;

    for field in payload.split(':') {
        match field.split_once('=') {
            Some(("state", said)) => state = State::named(said),
            Some(("id", said)) if !said.is_empty() => session = Some(said.to_owned()),
            _ => {}
        }
    }

    Some(Said {
        state: state?,
        session,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four reports opencode 2.3.0 wrote across one session, as it wrote
    /// them: the query it opens with, the states before it had an id, the
    /// states after, and the clear on its way back to rest.
    const AS_WRITTEN: &str = "\u{1b}]7501;?\u{1b}\\\
        \u{1b}]7501;state=idle:app=opencode\u{1b}\\\
        \u{1b}]7501;state=working:app=opencode:title=R3JlZXRpbmc=\u{1b}\\\
        \u{1b}]7501;state=working:id=ses_dddf2a62cffeBPZywTtkczzkHj:app=opencode:\
        title=R3JlZXRpbmc=\u{1b}\\\
        \u{1b}]7501;state=clear:id=ses_dddf2a62cffeBPZywTtkczzkHj\u{1b}\\";

    fn watching() -> Watch {
        Watch::of(store::AgentType::OPENCODE).expect("OpenCode is the backend that reports")
    }

    /// What a real opencode wrote, read as what it said.
    #[test]
    fn a_session_reports_its_state_and_the_id_it_was_given() {
        let said = watching().printed(AS_WRITTEN);

        assert_eq!(
            said,
            vec![
                Said {
                    state: State::AtRest,
                    session: None,
                },
                Said {
                    state: State::Working,
                    session: None,
                },
                Said {
                    state: State::Working,
                    session: Some("ses_dddf2a62cffeBPZywTtkczzkHj".to_owned()),
                },
                Said {
                    state: State::AtRest,
                    session: Some("ses_dddf2a62cffeBPZywTtkczzkHj".to_owned()),
                },
            ],
            "the query says nothing, `working` is at work, `idle` and `clear` \
             are not, and the id is read wherever it is carried",
        );
    }

    /// And read the same whatever the reads it arrived in, which is the whole
    /// reason anything is held between them: the split falls where the kernel
    /// put it, and every byte of a sequence is a place it can fall.
    #[test]
    fn a_report_split_across_two_reads_is_read_whole() {
        for at in 1..AS_WRITTEN.len() {
            if !AS_WRITTEN.is_char_boundary(at) {
                continue;
            }

            let mut watch = watching();

            let mut said = watch.printed(&AS_WRITTEN[..at]);
            said.extend(watch.printed(&AS_WRITTEN[at..]));

            assert_eq!(
                said,
                watching().printed(AS_WRITTEN),
                "a sequence broken after {at} bytes is still the four reports it was",
            );
        }
    }

    /// A report with a frame drawn around it, which is how every one of them
    /// really arrives.
    #[test]
    fn a_report_is_read_out_of_the_frame_it_arrived_in() {
        let said = watching().printed(
            "\u{1b}[2J\u{1b}[H  /work/verkstead                tab agents\r\n\
             \u{1b}]7501;state=working:id=ses_abc:app=opencode\u{1b}\\\
             \u{1b}[38;5;15m\u{1b}[49m  thinking\r\n",
        );

        assert_eq!(
            said,
            vec![Said {
                state: State::Working,
                session: Some("ses_abc".to_owned()),
            }],
        );
    }

    /// An opener that turns out to be the start of something else is given up
    /// on, and what follows it is read.
    ///
    /// Which is what keeps a build that stops ending its reports from being a
    /// build whose later reports are never read: the opener holds until the
    /// next escape says it was never a report, and the reading goes on from
    /// there.
    #[test]
    fn an_opener_that_runs_into_another_sequence_is_given_up_on() {
        let said = watching().printed(
            "\u{1b}]7501;state=working\u{1b}[2J\
             \u{1b}]7501;state=idle:app=opencode\u{1b}\\",
        );

        assert_eq!(
            said,
            vec![Said {
                state: State::AtRest,
                session: None,
            }],
            "the unterminated one says nothing and the one behind it is read",
        );
    }

    /// And an opener nothing ever ends is not a session's whole output held in
    /// memory.
    #[test]
    fn an_opener_nothing_ends_is_given_up_on_once_it_has_grown_past_the_format() {
        let mut watch = watching();

        assert!(watch.printed("\u{1b}]7501;state=").is_empty());
        assert!(watch.printed(&"x".repeat(HELD * 2)).is_empty());

        assert!(
            watch.held.is_empty(),
            "nothing is held against a sequence that was never going to end",
        );
    }

    /// The backends that leave no sequence are read for none.
    #[test]
    fn only_the_backend_that_reports_is_watched_for_a_report() {
        assert!(Watch::of(store::AgentType::OPENCODE).is_some());

        for agent_type in [
            store::AgentType::CLAUDE,
            store::AgentType::CODEX,
            store::AgentType::GROK,
            store::AgentType::AGY,
        ] {
            assert!(
                Watch::of(agent_type).is_none(),
                "{agent_type:?} leaves no sequence to read",
            );
        }
    }
}

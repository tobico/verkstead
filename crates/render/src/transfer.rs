//! What a device lacks before a Conversation can be moved onto it, and the one
//! question a device answers about itself for it (ADR-0020, *Transfer*).
//!
//! **A reading of the far end, drawn under the device select in the Transfer
//! dialog.** Nothing here is a press: the preflight is what the dialog shows
//! the moment a device is picked, and what refuses **Go** while anything is in
//! the way — by name, because every one of these findings is something to go
//! and put right somewhere rather than a count to report.
//!
//! **Asked of the far end, with one exception.** Whether one of that device's
//! Repos *is* this repository is settled by [`RepoAcross`](crate::RepoAcross)
//! and the rule over it, which runs on the end that is going to act on the
//! answer — the far end sends its registry and the device holding the work
//! applies it. Everything else only the far end can say, so it answers about
//! itself: which harnesses are on its `PATH`, and whether it is answering at
//! all.
//!
//! **And *unreachable* is never *no match*.** They are two different things to
//! tell a human — no match offers to put the repository on a machine that may
//! already have it, and a machine that is asleep will answer
//! perfectly well tomorrow — so a device that did not answer is the whole of
//! its own preflight, named, rather than a list of everything it failed to
//! confirm.

use serde::{Deserialize, Serialize};

use crate::{AgentType, ClonableRepo};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// One thing the far end has not got.
///
/// Each names the *somewhere* it is to be put right, because each is a different
/// errand: a repository to open over there, a harness to install over there, or
/// a machine to go and wake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Lacking {
    /// The device did not answer, so it said nothing about itself at all.
    ///
    /// The whole of a preflight where it is in one: a machine that is asleep has
    /// not *failed* any of the questions below, and listing them under it would
    /// be this device inventing findings out of a silence.
    Unreachable,

    /// No Repo on that device is this repository — see
    /// [`RepoAcross`](crate::RepoAcross) for what *is* means.
    Repo {
        /// What this device calls the repository, which is its directory's own
        /// name and the only name there is to point at.
        name: String,

        /// Whether it is one of the Conversation's Companions rather than the
        /// repository the work itself is in. Both are refusals; they are not
        /// the same sentence.
        companion: bool,

        /// The repository as a **Clonable Repo**, off its origin as git reads it
        /// on the device holding the work — what the Transfer dialog's *clone it
        /// there* is pressed with, the far device cloning it as its own Repo
        /// dropdown would. Nothing for a repository with no origin, which is
        /// not clonable and is pointed at **Open repo** there instead.
        clonable: Option<ClonableRepo>,
    },

    /// That device's match for a repository works as another Author than this
    /// device's does, compared by uuid (ADR-0025). A move would commit there as
    /// somebody else, so it is refused; what puts it right is a repoint over
    /// there rather than anything the move does.
    RepoAuthor {
        name: String,
        companion: bool,

        /// What this device's Author for it is called.
        here: String,

        /// And what that device's is called.
        there: String,
    },

    /// That device's match for a repository has no Author picked among the
    /// several it has, so nothing could be committed in it there.
    RepoAuthorUnpicked { name: String, companion: bool },

    /// No plugin on that device provides the Process the Conversation is on.
    ///
    /// Every Process is data in a plugin (ADR-0030, *Process*), so a
    /// Conversation moved onto a device that holds no plugin providing its
    /// Process is one nothing over there could drive: it would land and stop
    /// with the plugin's trouble as its Notice. What puts it right is
    /// installing the plugin over there, which is an errand on that machine
    /// like the repository and the harness beside it.
    Process {
        /// What this device calls it — the name its manifest gives the
        /// Process, which is what the human picked it by. Its id where this
        /// device holds no manifest for it either, which is legible where a
        /// blank would not be.
        name: String,
    },

    /// The harness a Pairing names is not on that device's `PATH`.
    Harness {
        /// The role whose Pairing wants it, as its Process labels it.
        ///
        /// Named rather than read off a Profile, because what a missing harness
        /// has to be named against is the Pairing that wants it: two roles can
        /// want two harnesses, and a sentence that said only *Claude Code is
        /// not over there* would leave the human to work out which picker to go
        /// and change. The label rather than a word of Verkstead's, a
        /// Conversation's roles being its Process's (ADR-0030, *Process*).
        role: String,

        /// The Agent Profile's name as it reads here, or nothing for the one
        /// account on its harness that nobody named.
        profile: Option<String>,

        agent_type: AgentType,
    },
}

/// What one device lacks, as the device holding the work found it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct Preflight {
    /// The device it was asked of, by the name the human gave that machine —
    /// which is what every one of these findings has to be said against, rather
    /// than sixteen bytes of hex.
    pub device: String,

    /// Everything in the way, in the order a move would meet it: the machine,
    /// then the repositories, then the harnesses. Empty is a device the work can
    /// go to.
    pub lacks: Vec<Lacking>,
}

/// Whether one harness is on a device's `PATH`, as that device answers for
/// itself.
///
/// **Every harness rather than the ones asked after**, which is what makes this
/// a reading of a machine rather than a question with an answer shaped to it:
/// four rows is the whole list, the device that asked picks out the ones its
/// Pairings name, and nothing has to be sent over before anything can be read
/// back.
///
/// Not a viewer type: no browser draws this, and what a browser is drawn is the
/// [`Preflight`] composed out of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarnessThere {
    pub agent_type: AgentType,

    /// Whether a session of that type could be launched there at all.
    pub there: bool,
}

/// What became of pressing **Go**.
///
/// Named the way the stops' and the close's answers are, and for their reason: a
/// press that quietly did nothing would leave the human waiting for work to move
/// that was never going anywhere.
///
/// **Nothing here says the work has arrived**, because nothing could: the press
/// writes down that the Conversation is going, and the move runs once the turn
/// the session is part way through has ended. What says it landed is the record
/// itself — the copy over there, and the mark on the copy here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Transferring {
    /// It is going: the request is written, whatever is running runs to its own
    /// end, nothing is started after it, and the move follows.
    Transferring,

    /// The far end is missing something after all — the reading the dialog drew
    /// a moment ago, taken again as the press arrived.
    ///
    /// **The whole reading rather than a word**, so the dialog says what is in
    /// the way in the same sentences it was already saying it in. A device that
    /// went to sleep between the drawing and the press is the ordinary way here.
    Lacking(Preflight),

    /// It is drafting or closed, so there is nothing of the kind this moves. A
    /// Draft is moved by the device select on its own composer; a Closed
    /// Conversation has no work left to move.
    NotTransferable,

    /// This copy is not the live record: the work has already been handed to
    /// another device, and what this device holds is the tombstone. What moves
    /// it now is a press over there.
    Elsewhere,

    NoSuchConversation,
}

/// What became of ticking or unticking a device under *May be transferred to*
/// (ADR-0020, *The agent's call*).
///
/// One answer for both presses, because they refuse for the same reasons: an
/// untick of a device that was not ticked is the state it asked for, so there
/// is no refusal only one of them could meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Permitting {
    /// The list says what the press asked it to.
    Recorded,

    /// No device of that id is in the cluster — one unlinked between the
    /// drawing and the press, which is the ordinary way here.
    NotAMember,

    /// It is the device the Conversation was drafted on, which is always
    /// permitted and is no tick at all: a session that has moved can always go
    /// home.
    DraftedThere,

    /// It is the device the work is on now, which is not a place to move it
    /// to.
    WorkIsHere,

    /// This copy is not the live record: the ticks are the live copy's, on the
    /// device the work was handed to.
    Elsewhere,

    NoSuchConversation,
}

/// A Conversation as it crosses the link: everything the far end writes its own
/// row from, and nothing about the machine it came off.
///
/// **Not a viewer type.** No browser is ever handed one of these — what a
/// browser sees of a move is the Timeline it leaves on both sides — and the two
/// ends of it are two Verksteads.
///
/// Ids are each device's own and collide by construction, so nothing here is one
/// of the sender's: the Repo is the one *this* device's registry answered for the
/// match. What does travel unchanged is what is cluster-wide by construction —
/// each Pairing's Profile, named by its uuid, the same on every device — and the
/// pair beside it: the **Rank**, which carries the device that
/// issued it, and the **birth key**, which says where the work was born.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationAcross {
    /// The key the work was born under, which every copy of it says the same.
    pub born: BirthKey,

    /// The Repo **on the receiving device** the work is in, as the sending
    /// device's matching settled it — see [`RepoAcross`](crate::RepoAcross).
    pub repo: i64,

    /// The branch the work is on, and whether the name is one somebody settled
    /// on or one Verkstead invented and a session may still replace.
    pub branch: String,
    pub branch_named: bool,
    pub naming: bool,

    /// The state it is in, which is what the far end.s Resume asks its question
    /// of: the word its `state` column holds, read over there against the
    /// Process below (ADR-0030, *Process*).
    pub state: String,

    /// And which Process that is: the uuid of the plugin providing it and the
    /// id its manifest gives it there.
    ///
    /// **Cluster-wide by construction**, which is why it crosses unchanged: a
    /// plugin is one uuid on every device, and what the Process is called, what
    /// its states are called and what each of them runs are that manifest's to
    /// say — so the far end reads where the work stands against the same
    /// manifest this one did. A device holding no plugin for it is refused the
    /// move before anything crosses, naming the Process; see
    /// [`Lacking::Process`].
    ///
    /// `None` is a copy from a release that sent none, which reads as the
    /// store's own default — the reading every Conversation from before there
    /// were Processes has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<ProcessAcross>,

    /// Its **Rank**, verbatim.
    pub rank: String,

    /// And what each role something was settled for has settled, by the name
    /// its Process declares it under.
    ///
    /// Whichever roles those are rather than three: a Process names the roles
    /// it is run under (ADR-0030, *Process*), so a Conversation on a plugin's
    /// crosses carrying names the far end may never have seen. Each arrives
    /// under its own name and is written down under it.
    pub pairings: Vec<RoleAcross>,
}

/// Which Process a Conversation is on, as it crosses: the plugin providing it
/// and the id its manifest gives the Process there.
///
/// Its own shape rather than the viewer's `ProvidedProcess`: nothing here is a
/// viewer type, and the two ends of this are two Verksteads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessAcross {
    pub plugin: String,
    pub id: String,
}

/// One role's name and what it has settled, as they cross.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleAcross {
    pub role: String,
    pub picked: PickedAcross,
}

/// What names a Conversation across a whole cluster: the device it was drafted
/// on, and the id it was given there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BirthKey {
    pub device: String,
    pub id: i64,
}

/// What one role has settled, as it crosses.
///
/// The three states rather than an option, for the reason the record keeps
/// three: a role picked away is a choice somebody made and an empty picker is
/// one they have not, and a copy that could not tell them apart would arrive
/// either unable to start or starting a session the human said there was to be
/// none of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickedAcross {
    Nothing,
    Skipped,
    Under(PairingAcross),
}

/// The Profile and model a role's sessions run under, as they cross.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingAcross {
    pub profile: ProfileAcross,

    /// The model paired with it, where one was — `None` being a choice made
    /// before pairings had models, which runs on the Profile's own first one
    /// wherever it is launched.
    pub model: Option<String>,
}

/// An Agent Profile named the way a cluster names one: by its **uuid**, which
/// is the same on every device that holds it (ADR-0028).
///
/// The receiving device finds the record it holds under that uuid, whether the
/// Profile is bound there or runs from a copy there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileAcross {
    pub id: String,
}

/// The word that the move is over, and which machine the work came off.
///
/// **Sent last of all, after the sending device has marked its own copy**, which
/// is what makes it the one call the far end may act on. Every leg before it
/// stands in front of the commit point: a move that falls over there is swept,
/// and a session started in a checkout that was about to be taken back would be
/// an agent working in a directory nobody could account for. By the time this
/// arrives nothing is going to be swept, so what the far end does about it is
/// press Resume for itself and say on its Timeline where the work came from.
///
/// **The Device Id in the body rather than read off the certificate**, which is
/// how every other call over this link names a device — see [`ProfileAcross`].
/// The gate has already settled that the caller is a member; this says *which*
/// member, and what it is for is a sentence with a machine's name in it.
///
/// **And who asked for it, said so that a far end older than the reason still
/// reads the arrival.** The wire carries the two reasons there always were,
/// and a move Verkstead made for a task or an inline run beside them — see
/// [`MovedFor::Task`] and [`MovedFor::Inline`] — so an end that predates such a
/// move reads the field it knows and drops the one it does not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Arriving", into = "Arriving")]
pub struct CameFrom {
    /// The **Device Id** of the machine the work was moved off.
    pub device: String,

    /// And who asked for the move, which the arrival's Notice names.
    pub asked: MovedFor,
}

/// A stage away from home telling home where it stands (ADR-0029, *Home drives
/// a roadmap across devices*).
///
/// **The whole standing rather than the move that changed it** — the four facts
/// a roadmap reads of a stage — so home writes its tombstone the same way
/// however many times it is told, and a report the far end could not be sure
/// landed is simply sent again.
///
/// **Addressed by the Birth Key**, which is the one name home and the far end
/// share for the work: home's own id for it, and this device's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageReport {
    /// The stage, by the key it was born under on home.
    pub born: BirthKey,

    /// The state its live copy is in.
    pub state: String,

    /// Whether it has ever moved to Done.
    pub done: bool,

    /// Whether it has ever moved to Wrapping.
    pub wrapped: bool,

    /// And whether it is stopped.
    pub stopped: bool,

    /// And the pull request it joined its roadmap's chain with, once its finish
    /// has opened one: what puts it in home's chain.
    #[serde(default)]
    pub joined: Option<StageJoined>,

    /// What the stage is, for a home that has never heard of it: sent where the
    /// home is the **Heir** of the device the stage was born on (ADR-0029, *A
    /// roadmap's home outlives its device*), which holds no tombstone until it
    /// adopts one. Defaulted, so a home older than this reads the report it
    /// always read.
    #[serde(default)]
    pub adopting: Option<StageAdopting>,
}

/// What an heir makes its tombstone of a stage from: the facts the device the
/// stage was born on would have held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageAdopting {
    /// The Repo **on the heir** the stage is in, as the reporting device's
    /// match against the heir's registry settled it.
    pub repo: i64,

    /// Which roadmap, and which stage of it.
    pub roadmap: String,
    pub stage: String,

    /// The branch the stage is on, and the one it was cut from where that was
    /// not the default branch.
    pub branch: String,
    pub stacks_on: Option<String>,

    /// The id the live copy goes by on the reporting device, which the
    /// tombstone's mark names.
    pub live: i64,

    /// The state the live copy is in, which the tombstone starts at: what a
    /// join ask carries it in, having no state of its own. A report says its
    /// state beside this, and that is the one read. Defaulted, for the reports
    /// of the release that first sent this without it.
    #[serde(default)]
    pub state: Option<crate::Lifecycle>,
}

/// The pull request a stage away from home opened as it joined its roadmap's
/// chain, and the branch it joined with as its record names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageJoined {
    pub branch: String,
    pub number: i64,
    pub title: String,
    pub url: String,
    pub base: Option<String>,
}

/// A stage away from home at its finish, asking home whether it may join its
/// roadmap's chain (ADR-0029, *Home drives a roadmap across devices*).
///
/// Asked of home because the chain and the queue are home's: the stage is
/// queued there on its tombstone, the first time it asks, and every later ask
/// keeps that place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageJoining {
    /// The stage, by the key it was born under on home.
    pub born: BirthKey,

    /// What the stage is, for a home that is the **Heir** of the device it was
    /// born on — sent for the report's reason, so that the ask adopts the stage
    /// on its own rather than waiting on a report to have landed first. See
    /// [`StageReport::adopting`]. Defaulted, so a home older than this reads the
    /// ask it always read.
    #[serde(default)]
    pub adopting: Option<StageAdopting>,
}

/// Home's answer: what the stage is still waiting on, and the chain it would
/// join on top of.
///
/// Nothing in `ahead` is the stage let in, and `chain` and `foot` are then the
/// chain to rebase onto — every link home holds, bottom to top, with which of
/// them have merged left for the far device's git to read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageJoin {
    pub ahead: Vec<StageAhead>,
    pub chain: Vec<ChainLink>,

    /// The branch the stage was cut from, where that was another stage's or the
    /// roadmap's own rather than the default branch.
    pub foot: Option<String>,
}

/// One stage a stage at its finish is waiting on, by its label, and whether it
/// has joined the chain already or is still to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageAhead {
    pub stage: String,
    pub joined: bool,
}

/// One link of a roadmap's chain as home reads it: its Conversation there, its
/// label, and its branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainLink {
    pub conversation: i64,
    pub stage: String,
    pub branch: String,
}

/// Home asking a device where its copy of a stage went, when the stage is
/// reported on by a device home's tombstone does not name (ADR-0029, *Home
/// drives a roadmap across devices*).
///
/// A stage moved on from the device it was first moved to leaves home's
/// tombstone naming that first device, which is the one the move away from home
/// was made by. So home follows the marks: the device its tombstone names says
/// where its own copy went, and so on, until they lead to the caller or run out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageWhereabouts {
    /// The stage, by the key it was born under on home.
    pub born: BirthKey,
}

/// The answer: the device the asked device's copy was handed on to and the id
/// it goes by there, or `null` where that copy was handed on to nobody — or
/// where the asked device holds no copy at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandedOn {
    pub device: String,
    pub id: i64,
}

/// What home answers a report with: what it would have said on the stage's
/// Timeline about carrying the roadmap on, for the copy to say on its own —
/// nobody opens a tombstone.
///
/// Empty where the report settled nothing, which is most of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageReported {
    pub said: Vec<String>,
}

/// Who a move was made for: the human's press on *Transfer to…*, the session's
/// own `verkstead transfer` (ADR-0020, *The agent's call*), or Verkstead placing
/// a task or an inline run that declares the platform it wants (ADR-0029,
/// *Placing declared work*).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum MovedFor {
    #[default]
    Human,
    Session,

    /// A task of the backlog: its label as the list writes it, and the word for
    /// the platform it wants as a screen draws it.
    Task {
        label: String,
        wants: String,
    },

    /// An inline run whose proposal wants one platform: the word for it as a
    /// screen draws it.
    Inline {
        wants: String,
    },

    /// A roadmap stage whose line declares a platform: its label as the
    /// roadmap writes it, and the word for the platform as a screen draws it.
    Stage {
        label: String,
        wants: String,
    },
}

impl MovedFor {
    /// Why the Timeline says the move was made, as the end of a sentence that
    /// began with where the work went.
    pub fn why(&self) -> String {
        match self {
            MovedFor::Human => "at your request".to_owned(),
            MovedFor::Session => "at the agent's request".to_owned(),
            MovedFor::Task { label, wants } => format!("for task {label}, which wants {wants}"),
            MovedFor::Inline { wants } => format!("for the inline run, which wants {wants}"),
            MovedFor::Stage { label, wants } => format!("for stage {label}, which wants {wants}"),
        }
    }
}

/// [`CameFrom`] as it crosses.
///
/// **`asked` is only ever the two words the first ends knew**, absent being a
/// sender from before a session could ask, which was always the human. A task's
/// move goes as the agent's beside a `task` field an older end ignores: the
/// platform it was placed by is a line the agent breaking the work down wrote,
/// and no press of the human's, so *the agent's request* is the nearer of the
/// two sentences such an end has to say it with. An inline run's goes the same
/// way beside an `inline` field, its platform being the grilling agent's
/// proposal, and a stage's beside a `stage` field, its platform being the line
/// the agent writing the roadmap gave it.
#[derive(Serialize, Deserialize)]
struct Arriving {
    device: String,

    #[serde(default)]
    asked: Asker,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    task: Option<Placing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    inline: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    stage: Option<Placing>,
}

#[derive(Default, Serialize, Deserialize)]
enum Asker {
    #[default]
    Human,
    Session,
}

#[derive(Serialize, Deserialize)]
struct Placing {
    label: String,
    wants: String,
}

impl From<Arriving> for CameFrom {
    fn from(arriving: Arriving) -> CameFrom {
        let asked = match (
            arriving.task,
            arriving.inline,
            arriving.stage,
            arriving.asked,
        ) {
            (Some(Placing { label, wants }), ..) => MovedFor::Task { label, wants },
            (None, Some(wants), ..) => MovedFor::Inline { wants },
            (None, None, Some(Placing { label, wants }), _) => MovedFor::Stage { label, wants },
            (None, None, None, Asker::Human) => MovedFor::Human,
            (None, None, None, Asker::Session) => MovedFor::Session,
        };

        CameFrom {
            device: arriving.device,
            asked,
        }
    }
}

impl From<CameFrom> for Arriving {
    fn from(came: CameFrom) -> Arriving {
        let (asked, task, inline, stage) = match came.asked {
            MovedFor::Human => (Asker::Human, None, None, None),
            MovedFor::Session => (Asker::Session, None, None, None),
            MovedFor::Task { label, wants } => {
                (Asker::Session, Some(Placing { label, wants }), None, None)
            }
            MovedFor::Inline { wants } => (Asker::Session, None, Some(wants), None),
            MovedFor::Stage { label, wants } => {
                (Asker::Session, None, None, Some(Placing { label, wants }))
            }
        };

        Arriving {
            device: came.device,
            asked,
            task,
            inline,
            stage,
        }
    }
}

/// What the receiving device answers: the id it numbered its copy.
///
/// Which is what the sending device writes on its own copy as the mark saying
/// where the live record now is — and what makes that answer the **commit
/// point** of the whole move. Until it arrives nothing has changed on the
/// sending side, and the work is still being done there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arrived {
    pub id: i64,
}

/// What a device already holds of one repository: the commit ids at its refs.
///
/// **The negotiation the bundle is packed against.** A machine that cloned the
/// same repository yesterday holds nearly everything the branch stands on, so
/// what has to cross is the branch and not the history under it — and the only
/// end that can say what it holds is the far end. See
/// [`CheckoutAcross::bundle`].
///
/// **The tips rather than the refs.** What a bundle's prerequisites are is
/// commits, and a ref's *name* on the far end is that machine's own business —
/// a branch of somebody else's work there is as good a prerequisite as any, and
/// naming it would be this device reading somebody's branch list for nothing.
///
/// **And the most recently moved first**, bounded rather than whole: a
/// repository worked in for years holds thousands of refs, nearly all of them at
/// commits some other tip already reaches, and the ones a transfer is packed
/// against are the ones somebody has touched. Past the bound the bundle carries
/// a little more history than it strictly had to, which costs bytes rather than
/// correctness.
///
/// Not a viewer type: no browser draws this, and the device that asks for it
/// hands it to git rather than to a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipsThere {
    pub tips: Vec<String>,
}

/// A Conversation's checkout as it crosses the link: the branch, and whatever
/// was uncommitted in the Worktree it was being worked in.
///
/// **Not a viewer type**, for [`ConversationAcross`]'s reason: the two ends of
/// it are two Verksteads, and what a browser sees of a move is the Timeline it
/// leaves on both sides.
///
/// **And no path of the sending machine is in it.** The far end names its own
/// Worktree under its own Data Directory — the way the memory sync names its
/// own parts — so what travels is a branch, some commits and some bytes, and
/// nothing that could be joined onto a directory over there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutAcross {
    /// The branch the checkout is **actually** on, which is not always the one
    /// the record was written with: a session renames the branch it was given
    /// where the name was Verkstead's own, and what goes over is the name it
    /// now answers to.
    pub branch: String,

    /// Where that branch stands, so the far end can say whether the bundle put
    /// it where it was — and so a bundle that was not needed at all still
    /// leaves a branch behind.
    pub commit: String,

    /// What the branch was cut from, carried because it is a fact about the
    /// work rather than about the machine: the commit, and the branch it was
    /// resolved off where the record kept one.
    ///
    /// What reads it is the far end's commit sweep, which leaves out everything
    /// the base already holds. A copy that arrived without it would report the
    /// history under the branch as the Conversation's own work.
    pub base_commit: Option<String>,
    pub base_ref: Option<String>,

    /// The branch as a git bundle, base64 — packed against exactly the tips the
    /// far end said it held, so a machine that has the history under the work
    /// is sent the work.
    ///
    /// `None` where the far end already holds every commit of the branch, which
    /// is a bundle git refuses to make rather than an empty one: what is left to
    /// do over there is the ref, and [`Self::commit`] is what it is written at.
    pub bundle: Option<String>,

    /// The tracked changes, as `git diff --binary` against `HEAD`, base64.
    ///
    /// **Binary because a Worktree holds binaries**: a changed image or a
    /// compiled fixture is a change somebody made, and the prose diff a Question
    /// Set carries leaves it out by design. `None` is a tree with nothing
    /// uncommitted in it.
    ///
    /// The line endings need nothing done to them: a binary patch is written in
    /// index form and `git apply` re-applies whatever working-tree convention
    /// the far end keeps, so a tree with `core.autocrlf` on and one with it off
    /// exchange patches in both directions.
    pub patch: Option<String>,

    /// And every untracked file git does not ignore, by its path relative to
    /// the Worktree.
    ///
    /// Ignored files stay behind and the far end builds its own — a `target/`
    /// is the far end's to make, and carrying one would be carrying a build for
    /// a machine that may not even be the same operating system.
    pub untracked: Vec<UntrackedFile>,

    /// And the same leg again for each **Companion Repo**, where a
    /// Conversation's work is in more than one repository.
    ///
    /// **In the one message rather than a call apiece**, because a Conversation
    /// whose own checkout landed and whose Companion's did not is one no session
    /// could be launched in: the far end makes every checkout or none, which is
    /// what a grill start on one machine does.
    ///
    /// Empty for the ordinary Conversation, which has no Companions.
    pub companions: Vec<CompanionCheckoutAcross>,
}

/// One Companion's checkout on the way across.
///
/// **Which Companion it is, is said as a Repo of the receiving device's** — the
/// match the whole cluster runs on, settled by the end that is going to act on
/// it, exactly as the Conversation's own Repo crosses. The far end reads the
/// *mode* off its own `companions` row, which arrived with the record a leg
/// earlier, and a mode is what decides how a sandbox binds the directory.
///
/// **And the two kinds carry different things.** A read-write Companion is a
/// repository a session commits in and leaves uncommitted work in, so it carries
/// the whole of what the Conversation's own does: a branch, a bundle, a patch and
/// its untracked files. A read-only one is checked out detached and bound
/// read-only — nothing to commit and so nothing uncommitted — so it carries its
/// commit and nothing else. Carrying a patch to one would be carrying changes a
/// session was never able to make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionCheckoutAcross {
    /// The Repo **on the receiving device** this Companion is, as the sending
    /// device's matching settled it — see [`RepoAcross`](crate::RepoAcross).
    pub repo: i64,

    /// The branch its checkout is on, or `None` for a read-only Companion,
    /// which holds no branch at all.
    ///
    /// Read off the checkout rather than off the row, which is
    /// [`CheckoutAcross::branch`]'s rule and the same fact by it: a Companion on
    /// the empty *mirroring* setting takes its name from the Conversation's, so a
    /// session's rename in the last turn is a record one name behind at
    /// precisely the moment the work goes.
    pub branch: Option<String>,

    /// Where it stands: the branch's tip for a read-write Companion, and the
    /// commit a read-only one is detached at.
    pub commit: String,

    /// What its checkout was cut from, where the record knows — a Companion's
    /// base is a *name* on its row and a name moves, so the commit that name came
    /// to when the checkout was made is the only thing that ever recorded it.
    pub base_commit: Option<String>,

    /// Its branch as a git bundle, base64, packed against the tips the far end
    /// holds of *that* repository — [`CheckoutAcross::bundle`]'s rule, asked of
    /// a Companion. `None` for a read-only one, and for a far end that holds
    /// every commit of the branch already.
    pub bundle: Option<String>,

    /// Its tracked changes as a binary patch, base64. `None` for a read-only
    /// Companion, which has none to have.
    pub patch: Option<String>,

    /// And its untracked unignored files. Empty for a read-only Companion, for
    /// that reason again.
    pub untracked: Vec<UntrackedFile>,
}

/// One untracked file on the way across.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UntrackedFile {
    /// Its path relative to the Worktree, spelled git's way — `/` between the
    /// segments on every platform, which is what makes one written on Windows
    /// land on a Unix and back.
    pub path: String,

    /// Its bytes, base64 — the way an attachment crosses, and for the same
    /// reason: the envelope is JSON and an untracked file is as likely to be a
    /// screenshot as a note.
    ///
    /// Converted by neither end, which is right for a file git is not tracking:
    /// there is no attribute to read and no index form to write, so what arrives
    /// is what was there.
    pub bytes: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arrival as an end from before a task could be placed declared it,
    /// word for word.
    #[derive(Deserialize)]
    struct Older {
        device: String,
        #[serde(default)]
        asked: OlderAsker,
    }

    #[derive(Debug, Default, PartialEq, Deserialize)]
    enum OlderAsker {
        #[default]
        Human,
        Session,
    }

    fn task() -> CameFrom {
        CameFrom {
            device: "aa00".to_owned(),
            asked: MovedFor::Task {
                label: "02".to_owned(),
                wants: "Windows".to_owned(),
            },
        }
    }

    /// A task's move crosses whole to an end that knows the reason.
    #[test]
    fn a_tasks_move_reads_back_as_the_task() {
        let wire = serde_json::to_string(&task()).unwrap();

        assert_eq!(serde_json::from_str::<CameFrom>(&wire).unwrap(), task());
        assert_eq!(
            task().asked.why(),
            "for task 02, which wants Windows",
            "the Timeline names the task and the platform",
        );
    }

    /// And to an end that predates it, as the agent's request: the `asked` it
    /// knows holds a word it knows.
    #[test]
    fn an_older_end_reads_a_tasks_move_as_the_agents() {
        let wire = serde_json::to_value(task()).unwrap();

        assert_eq!(wire["asked"], "Session");

        let older: Older = serde_json::from_value(wire).unwrap();

        assert_eq!(older.device, "aa00");
        assert_eq!(older.asked, OlderAsker::Session);
    }

    /// An inline run's move crosses whole too, and to an older end as the
    /// agent's request.
    #[test]
    fn an_inline_runs_move_reads_back_as_the_inline_runs() {
        let inline = CameFrom {
            device: "aa00".to_owned(),
            asked: MovedFor::Inline {
                wants: "Windows".to_owned(),
            },
        };
        let wire = serde_json::to_value(&inline).unwrap();

        assert_eq!(
            serde_json::from_value::<CameFrom>(wire.clone()).unwrap(),
            inline
        );
        assert_eq!(
            inline.asked.why(),
            "for the inline run, which wants Windows",
            "the Timeline names the inline run and the platform",
        );

        let older: Older = serde_json::from_value(wire).unwrap();
        assert_eq!(older.asked, OlderAsker::Session);
    }

    /// A stage's move crosses whole too, and to an older end as the agent's
    /// request.
    #[test]
    fn a_stages_move_reads_back_as_the_stages() {
        let stage = CameFrom {
            device: "aa00".to_owned(),
            asked: MovedFor::Stage {
                label: "06".to_owned(),
                wants: "Windows".to_owned(),
            },
        };
        let wire = serde_json::to_value(&stage).unwrap();

        assert_eq!(
            serde_json::from_value::<CameFrom>(wire.clone()).unwrap(),
            stage
        );
        assert_eq!(
            stage.asked.why(),
            "for stage 06, which wants Windows",
            "the Timeline names the stage and the platform",
        );

        let older: Older = serde_json::from_value(wire).unwrap();
        assert_eq!(older.asked, OlderAsker::Session);
    }

    /// An older sender's arrival reads as it always did, absent `asked` and all.
    #[test]
    fn an_older_senders_arrival_reads_as_it_did() {
        let came: CameFrom = serde_json::from_str(r#"{"device":"aa00"}"#).unwrap();
        assert_eq!(came.asked, MovedFor::Human);

        let came: CameFrom =
            serde_json::from_str(r#"{"device":"aa00","asked":"Session"}"#).unwrap();
        assert_eq!(came.asked, MovedFor::Session);
    }
}

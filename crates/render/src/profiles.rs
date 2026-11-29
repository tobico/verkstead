//! Agent Profiles as the viewer receives them, and what it sends to manage one.
//!
//! A row carries whether the Profile is **broken**, which is a fact about the
//! filesystem now rather than about what was saved: the pair was there when it
//! was checked at save time, and a directory can be moved afterwards. Answered
//! by the server on every read, because the server is the side that can look —
//! and because a session launched under a Profile whose pair has gone is a
//! failure with nobody watching, which is what this whole stage is arranged to
//! move forward in time.
//!
//! Every way of being refused a save is a named outcome rather than a status
//! code, as registering a Repo is: each is a different sentence to put in front
//! of the human, and each names which of the two paths it is about — pointing
//! the config field at a directory is an easy mistake, and "that path is wrong"
//! would not say which one.

use serde::{Deserialize, Serialize};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// Which agent a session runs, on its own rather than as an account's shape.
///
/// The same four words [`ProfileAccount`]'s discriminator is written in, so a
/// viewer narrowing on one narrows on the other: what a Profile runs and what a
/// finished session ran are the same fact about the same set of backends, and
/// two spellings of it would be two things for the viewer to keep in step.
///
/// Its own type because the account is not always there to carry it — a Timeline
/// Event says which agent ran a session and holds no account at all, the
/// Profile it was launched from being a thing that can since have gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum AgentType {
    Claude,
    Codex,
    Grok,
    OpenCode,
    Agy,
}

/// The account a Profile names, in the shape the agent type running it keeps
/// one.
///
/// Flat on the wire — `{"agent_type": "Claude", "claude_dir": "…",
/// "config_file": "…"}` — so the type is a field the viewer can read and narrow
/// on rather than a name it has to unwrap the account out of. Which is what the
/// form draws its fields off: a shape per type, and adding a backend adds a
/// variant here and the fields beside it.
///
/// One shape for both directions. A Profile as the viewer receives it carries
/// the resolved paths the server recorded and a Profile as the human has just
/// written it carries what they typed, but they are the same fields either way,
/// and two types for one shape would be two opinions about what an account is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "agent_type")]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ProfileAccount {
    /// Claude Code's pair: the directory a session's `~/.claude` is built from,
    /// and the file its `~/.claude.json` is copied from.
    Claude {
        claude_dir: String,
        config_file: String,
    },

    /// Codex's one home: what is bind-mounted over `~/.codex`, and the whole of
    /// what a Codex Profile names.
    Codex { home: String },

    /// And Grok Build's, bind-mounted over `~/.grok`: the same one-home shape
    /// Codex's is, under the directory grok keeps an account in.
    Grok { home: String },

    /// And OpenCode's, which is one home again but not one mount: opencode
    /// keeps no dot-directory of its own, so what this names is a home holding
    /// `.config/opencode` and `.local/share/opencode`, each bound where
    /// opencode's XDG defaults look for it inside the sandbox.
    OpenCode { home: String },

    /// And the Antigravity CLI's, bind-mounted over `~/.gemini`: the one-home
    /// shape again, a `~/.gemini` holding `antigravity-cli/`.
    Agy { home: String },
}

impl ProfileAccount {
    /// Which agent runs this account, which is what its shape says.
    ///
    /// The discriminator read as the type it is spelled in: a reader with an
    /// account in hand and no Profile around it — a refusal naming the harness
    /// a row could not be run on, say — should not have to match four arms to
    /// learn what the tag already holds.
    pub fn agent_type(&self) -> AgentType {
        match self {
            ProfileAccount::Claude { .. } => AgentType::Claude,
            ProfileAccount::Codex { .. } => AgentType::Codex,
            ProfileAccount::Grok { .. } => AgentType::Grok,
            ProfileAccount::OpenCode { .. } => AgentType::OpenCode,
            ProfileAccount::Agy { .. } => AgentType::Agy,
        }
    }
}

/// Why a saved Profile cannot be run under as things stand.
///
/// Not a way of being saved: every Profile here passed the same checks when it
/// was written down. This is what has become of its account since — the pair
/// for a Claude Profile, and the one home for every type that keeps one.
///
/// **And two of them are a Profile's not bound here**, whose account is on
/// other machines. None of their paths is judged here — they belong to no
/// filesystem this device can read — so what is asked instead is the two things
/// that would stop a launch from a copy, in the order a launch would meet them:
/// a bound device holding a login answering at all, and the harness to run it
/// on this machine. **Per device**: every device answers them for itself.
///
/// **Refused rather than hidden.** A row that says why it cannot be run is
/// something to go and put right, and a row quietly missing is a human looking
/// for a Profile they know they saved. So none of them takes a row out of
/// a picker, and a Pairing made against one goes on reading as a Pairing — with
/// a broken Profile in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum Broken {
    /// The claude directory is not there any more.
    DirMissing,

    /// The config file is not there any more.
    ConfigMissing,

    /// The home the account was kept under is not there any more.
    HomeMissing,

    /// Not bound on this device, and no device it is bound on whose binding
    /// holds a login is answering — so there is nowhere to fetch the account
    /// from, and no root here can be built out of it.
    ///
    /// Names no device: what is missing is *a* source, and with more than one
    /// binding any of them would do. A device bound on it whose account holds
    /// no login file is no source either, where the harness needs one — there
    /// is nothing in it a session could run on. OpenCode needs none, so any
    /// device bound on an OpenCode Profile is a source.
    NoBoundDevice,

    /// The harness this Profile runs is not on *this* machine, whatever is true
    /// of it on the devices it is bound on.
    ///
    /// The onboarding probe's own finding, asked of the program a session of
    /// this type is launched as — so a row reads it in that step's own word
    /// rather than in a second vocabulary for one fact.
    HarnessMissing,

    /// The harness is on this machine and is a release Verkstead no longer
    /// runs: an opencode 1.x, where every OpenCode session is launched on the
    /// 2.x line.
    ///
    /// **A refusal rather than a fallback**, because there is nothing to fall
    /// back to: the model came off the launch line, the store's tables moved
    /// and the login stopped being a file, and the 1.x arm went with them. A
    /// session started on one would come up and fail somewhere strange several
    /// minutes later, which is worse than a row saying what to go and update.
    ///
    /// Read off the harness's own `--version` when a press was about to start
    /// a session, and remembered from that press the way the sign-out below is
    /// — see [`Broken::SignedOut`]. The next press asks again, so an install
    /// updated in between is a press that goes through. A harness that
    /// answered with no version in it is no finding at all.
    HarnessTooOld,

    /// The account bound here has no login: `claude auth status` or `agy
    /// models` said so when a press was about to start a session under it.
    ///
    /// Remembered from that press rather than asked at every read, the asking
    /// being a run of the harness. It goes when a login from the card lands,
    /// or when the next press finds the account logged in after all.
    SignedOut,
}

/// Why a press that would have started a session was refused over a Profile:
/// what is wrong with it, and what it runs.
///
/// **Enough to say the sentence the row says.** Every one of the readings above
/// is drawn on the Profile's own row, and a refusal saying only *a chosen
/// profile is broken* would be a second, vaguer account of something the human
/// is already being told precisely. So what travels is the two facts that
/// sentence is composed out of, and the viewer composes it once for both. No
/// device is among them: a Profile is the cluster's, and no finding names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProfileTrouble {
    /// What is wrong with it.
    pub broken: Broken,

    /// Which harness it runs, for the trouble that is about the harness.
    pub agent_type: AgentType,
}

/// One row of the Profile list.
///
/// The account's paths are the resolved ones the server recorded rather than
/// whatever was typed to save them: those are what will be bind-mounted, so
/// those are what is worth showing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProfileEntry {
    /// The uuid it is known by, the same on every device that holds it.
    pub id: String,

    /// What the human calls this account, and `null` where they have called it
    /// nothing.
    ///
    /// A name tells two accounts of one harness apart, which is the rare case;
    /// the ordinary one is an account the harness's mark and the model already
    /// say the whole of. So the viewer says nothing where nothing has to be
    /// said, and *Default* where a name has to be shown.
    pub name: Option<String>,

    /// Which agent this Profile runs, and the account it runs as — one field,
    /// because the type is what says which fields the account has.
    pub account: ProfileAccount,

    /// Every model this account can run a session on. At least one, and none of
    /// them preferred over the others: the list says what is available and
    /// nothing more.
    pub models: Vec<String>,

    /// `null` while the account is where it was left and there is nothing in
    /// the way of running a session under it here, which is the ordinary case.
    pub broken: Option<Broken>,

    /// Whether the Profile can be used from a device it is not bound on: the
    /// account this row names holds a **login file**, or it runs a harness
    /// that needs none — OpenCode, whose free models answer without one.
    ///
    /// Answered by the devices the account is on: one bound here is looked at
    /// here, and one bound elsewhere carries what its bindings last said. A
    /// login kept somewhere that is not a file — the macOS Keychain — leaves
    /// nothing for another device to copy, and so does a sign-out; either way
    /// the account is still perfectly runnable on the machine it is on, which
    /// is why this is a fact beside [`Self::broken`] rather than a way of being
    /// it. One not bound here with no login on any bound device it can reach is
    /// broken, and that is [`Broken::NoBoundDevice`].
    pub login: bool,

    /// Whether a session under this Profile shares the account's memory store,
    /// or starts with an empty one of its own. On unless the human switched it
    /// off.
    pub memory: bool,

    /// Whether this device holds a **binding** of it: its own account's paths,
    /// which [`Self::account`] then is and a session here is run as. `false`
    /// is a Profile bound on other devices alone, whose paths on the row are
    /// one of theirs and belong to no filesystem here.
    ///
    /// No device is drawn on the row's own line either way: a Profile is the
    /// cluster's, and has no home to mark. Where it is bound is
    /// [`Self::devices`].
    pub bound: bool,

    /// How each device of the cluster runs it, a line apiece: this device
    /// first, then every member in the order the Devices section lists them —
    /// see [`ProfileDevice`].
    ///
    /// **Empty on a Verkstead in no cluster**, whose one device is the only
    /// place anything could be bound and says nothing a line would. A member
    /// not answering keeps its line, drawn from the last binding of it this
    /// device holds; one unlinked loses it, whatever binding it left behind.
    pub devices: Vec<ProfileDevice>,
}

/// One device's line on a Profile card: the device, and whether it holds a
/// **binding** of the Profile.
///
/// Every device draws every device's line off what it holds, the bindings
/// replicating like the records they bind (ADR-0028). A binding is only ever
/// written by the device it names, so the paths on another device's line are
/// that device's to change and nobody else's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProfileDevice {
    /// Which device, drawn in full: its name, the mark for its OS and whether
    /// it is answering. The `id` is `null` on this device's own line.
    pub device: crate::RowDevice,

    /// The account its binding names, in the harness's own shape, or `null`
    /// for a device holding no binding — one that **runs from a copy** of the
    /// account under its own Data Directory.
    pub bound: Option<ProfileAccount>,
}

/// One file of a Profile's account as a member across the link is handed it: a
/// file a **Built Root** is made out of, and what is in it.
///
/// **The allowlist and nothing beside it.** A session that runs from a copy is
/// given a root built out of a **mirror** of its account, so what travels is
/// what a root is made from — the login, and what the written configuration is
/// composed from — and nothing else of the account: no plugins, hooks, rules,
/// skills, global instructions file, history, or any other repository's
/// transcripts. The memory store travels on its own terms and is not on this
/// list.
///
/// **Every path a mirror can hold is answered**, whether or not the account has
/// that file: an account with no login says so with no text at all, which is what
/// tells a mirror to take away the login it was holding rather than to leave a
/// stale one standing.
///
/// **Text rather than bytes**, every file here being one a harness writes as JSON
/// or as TOML. What a file no harness wrote holds is not a login, and it travels
/// as nothing rather than as something a mirror would write in a login's place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountFile {
    /// Where the file sits inside the home an account of this harness is kept
    /// in, with forward slashes: `.claude/.credentials.json`,
    /// `.codex/config.toml`, `.local/share/opencode/auth.json`.
    ///
    /// The harness's own shape rather than wherever the Profile's binding on the
    /// answering device points at: a mirror is a home the device that fetched it
    /// made, and what a root is built out of there is the account as that harness
    /// keeps one.
    pub inside: String,

    /// What is in it, or nothing where the account has no such file — a Claude
    /// login kept in the macOS Keychain, an account nothing has logged in to
    /// yet.
    pub text: Option<String>,
}

/// And the **login** going the other way: what a session that ran from a copy
/// left in it, on its way into the account it belongs to.
///
/// **The one file a session genuinely changes.** A harness refreshes its OAuth
/// pair as it works, so an account lent to another device and never written back
/// would be an account signing itself out a session at a time — and everything
/// else a root holds is either Verkstead's own or the human's own and travels in
/// one direction only. So this is the whole of what comes back: the login,
/// whole, as the harness left it.
///
/// **Sent only where it changed.** A login the session wrote through or replaced
/// comes back; one that is still exactly what came down is not sent at all; and
/// one made where the account had none is handed over. Which is the same three
/// cases a local session's ending already tells apart, and the reason this is a
/// press rather than a file kept in step.
///
/// **Written only over the login it replaces.** It names the login the account
/// held as far as the sending device knows — see [`AccountLogin::over`] — and the
/// device the account is bound on writes it only where its own login is still
/// that one. A login made or refreshed there since is newer than anything the
/// session could have, and a session that signed out on a token rotated away
/// under it would otherwise put that dead token over the live one (ADR-0020,
/// *Shared Profiles*). Nothing is merged and nothing is locked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountLogin {
    /// What the harness left in the login file, whole and as it wrote it.
    pub text: String,

    /// The login this replaces: the one the account held when the sending
    /// device last fetched it or last wrote into it.
    ///
    /// `None` from a Verkstead from before this was sent, whose login is written
    /// as it always was — over whatever is there.
    #[serde(default)]
    pub over: Option<LoginOver>,
}

/// Which login a login sent back goes over — see [`AccountLogin::over`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginOver {
    /// The login by its SHA-256, as lower-case hex — the spelling
    /// [`AccountSignedOut::login`] names one in.
    Login(String),

    /// No login at all: the account had none, which is the case a Profile
    /// nobody has logged in to starts in.
    Nothing,
}

/// What the device an account is bound on did with an [`AccountLogin`].
///
/// An empty answer — a Verkstead from before this was answered — reads as
/// written, that being the only thing such a device ever did with one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountLoginTaken {
    /// Whether it went into the account. `false` is an account whose login has
    /// been made or refreshed there since, which keeps it.
    pub written: bool,
}

/// What a device running a Profile from a copy tells the device it fetched the
/// account from, when a session there finds the account **signed out**.
///
/// The device the Profile is bound on is the only one that can offer the login,
/// and nothing it can look at itself says the account has gone: the login file
/// is still there, and a harness asked about it may say it is fine. So the
/// device that saw the sign-out says so.
///
/// **Which login signed out, by its SHA-256**, as lower-case hex — or `None`
/// where the copy had no login at all. The device bound on the account marks it
/// signed out only where its own login is still that one: a login made there
/// since the copy was fetched is the fix arriving, not the thing that failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSignedOut {
    pub login: Option<String>,
}

/// A Profile as the human has just written it, for saving or for rewriting.
///
/// The account says which type it is, because the fields beside it are that
/// type's. The form picks one from the types whose stage has landed — a type
/// that cannot launch the real binary yet would be a lie in a picker — so a
/// type this knows about may still be one nothing arrives as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProfileEdit {
    /// What to call it, or `null` to leave it unnamed — which is what the form
    /// sends for an empty box. A harness takes one unnamed Profile.
    pub name: Option<String>,

    /// The absolute paths this Profile's account is, in its type's shape.
    pub account: ProfileAccount,

    /// The models this account can run a session on, in the order they were
    /// typed. The form takes them a line apiece; blank lines and repeated
    /// whitespace are the server's to drop, and a list that comes to nothing is
    /// refused.
    pub models: Vec<String>,

    /// Whether a session under this Profile shares the account's memory store:
    /// `true` for the store the human's own sessions keep, `false` for an empty
    /// one of the session's own. Left out, it is on — the default the form
    /// draws, and what every Profile had before there was a switch.
    #[serde(default = "memory_on")]
    pub memory: bool,
}

/// What [`ProfileEdit::memory`] is when a request leaves it out.
fn memory_on() -> bool {
    true
}

/// What became of saving a Profile.
///
/// The refusals are the server's and not the form's: a check the browser made
/// is a courtesy, and every request reaching the endpoint is decided there
/// whether or not a form was involved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ProfileSaved {
    /// Recorded. It is on the list, and it is there after a restart.
    Saved,

    /// There is no Profile with that id to rewrite.
    NoSuchProfile,

    /// It was given no models. A session has to know what it runs on, and a
    /// Profile naming none is one nothing could be launched under.
    Modelless,

    /// Another Profile is called that already.
    NameTaken,

    /// That harness already has a Profile nobody named. A name is what tells two
    /// accounts of one harness apart, so the second of them has to have one.
    DefaultTaken,

    /// The claude directory was named relatively. There is nothing to resolve it
    /// against that would mean the same thing twice.
    DirNotAbsolute,

    /// Nothing is at the claude directory's path.
    DirMissing,

    /// Something is there and it is not a directory — `~/.claude` is a directory
    /// bind-mounted over, so a file cannot stand in for it.
    NotADirectory,

    /// The config file was named relatively.
    ConfigNotAbsolute,

    /// Nothing is at the config file's path.
    ConfigMissing,

    /// Something is there and it is not a file — the pair is a directory and a
    /// file, and this is the file half.
    NotAFile,

    /// The home was named relatively. There is nothing to resolve it against
    /// that would mean the same thing twice.
    HomeNotAbsolute,

    /// Nothing is at the home's path.
    HomeMissing,

    /// Something is there and it is not a directory — a home is a directory
    /// bind-mounted over, so a file cannot stand in for it.
    HomeNotADirectory,
}

/// The models an account can run, as its harness lists them — what the profile
/// form offers as ticks, and what the wizard saves a found account with.
///
/// **Asked of the harness rather than kept in a list**, where the harness has a
/// way to say: OpenCode's `opencode models` answers with every model that
/// account reaches — the free ones, the providers it holds a key for, and the
/// local servers it found running — none of which a list in the viewer could
/// know. A harness with no such command is [`Self::Unasked`], and its ticks
/// are the viewer's own list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ModelsListed {
    /// The ids the harness listed, in its order, each as a Profile carries it.
    Listed(Vec<String>),

    /// Nothing was asked: the harness has no listing, or the account is not
    /// one this device can ask about — a path that would not save, or the
    /// harness not on this machine.
    Unasked,

    /// Asked, and no list came back. A sentence ready to be shown.
    Refused(String),
}

/// What became of removing a Profile.
///
/// Two answers, and neither of them is a refusal about what is using it: a
/// Profile is always the human's to take away, and the Conversations that had
/// chosen it are nulled out rather than standing in the way. The only thing
/// that can go wrong is asking about one that has already gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ProfileDeleted {
    Removed,
    NoSuchProfile,
}

/// One of a Conversation's Pairings, as the page shows it: the Profile
/// whole, and the model paired with it.
///
/// The Profile whole rather than by id because the pane says what it is and
/// whether it is still runnable — and the model beside it because a Pairing is
/// both halves, and either half alone is not something to launch a session
/// with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct PairingView {
    pub profile: ProfileEntry,

    /// The model of that Profile's list this Conversation's sessions run on.
    ///
    /// `null` is a Profile chosen before pairings existed, which is not a
    /// Pairing: the page draws it as nothing chosen, because while the
    /// Conversation is drafting that is a choice to make again. One past
    /// drafting keeps running on the model its Profile carried, which nothing
    /// here has to say — its Pairings are fixed and there is no picking left.
    pub model: Option<String>,
}

/// What a Conversation has settled about one of its roles, as the page shows
/// it: the Pairing its sessions run under, that the role runs none, or nothing
/// picked yet.
///
/// Three rather than a nullable Pairing, because the review picker offers *no
/// review* as a row of its own: a Conversation that picked it is as ready to
/// start as one that picked a Pairing, and a page that could not tell it from an
/// empty picker would draw the placeholder over a settled choice.
///
/// One variant carries a Profile and the other two carry nothing, which is what
/// the size lint is about — a Profile's own fields, its account's paths and its
/// list of models among them, are what make it big. Left as it is: these are
/// made one at a time on the way to being serialized, none of them is held in a
/// collection, and a `Box` in a view type would be a pointer written into the
/// shape the viewer is generated from for a few bytes nobody is counting.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum PickedView {
    /// Nothing picked — which includes a Profile chosen before pairings
    /// existed, that being half a choice and so a choice to make again.
    Nothing,

    /// The row that runs no session at all.
    Skipped,

    /// The Profile and model this role's sessions run under.
    Under(PairingView),
}

impl PickedView {
    /// The Pairing where one was picked, for the readers that want the account
    /// rather than which of the three this is.
    pub fn pairing(&self) -> Option<&PairingView> {
        match self {
            Self::Under(pairing) => Some(pairing),
            _ => None,
        }
    }

    /// Whether the human picked the row that runs no session, which is what the
    /// presses that behave differently for it turn on.
    pub fn skipped(&self) -> bool {
        matches!(self, Self::Skipped)
    }
}

/// What a Repo was last grilled with, as a Conversation started on it would
/// arrive showing it — the prefill, read before there is a Conversation for it
/// to have been applied to.
///
/// The same three fields a [`crate::ConversationView`] carries and in the same
/// shapes, because that is what this is: what the pickers of a freshly created
/// draft on this Repo would say. A page filling its own pickers from this and a
/// page reading them off a draft are drawing the same answer, and one shape is
/// what keeps the two from wording it differently.
///
/// Each of them is judged before it is handed over, exactly as creation judges
/// it: a remembered Pairing whose Profile has broken, or whose Profile no
/// longer lists the model it was remembered with, comes back as nothing picked.
///
/// A Repo with no memory at all is not handed back empty: it is prefilled, role
/// by role, off the last Conversation to start work anywhere and the platform
/// default under that, each candidate judged the same way — so nothing picked
/// is what a role gets only where neither of those survives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RepoPairingsView {
    /// A Pairing, or nothing: the grilling role has no row that runs no session,
    /// so a skip some Repo remembers from before *No grilling* retired is read
    /// as nothing remembered and never handed over as a choice.
    pub grilling: Option<PairingView>,

    /// And the other role with no such row.
    pub implementation: Option<PairingView>,

    /// The one whose memory can hold it, so this says which of three rather than
    /// whether anything is remembered.
    pub review: PickedView,
}

/// Which Pairing one of a Conversation's roles runs under, or that it runs none.
///
/// `null` is the row that runs no session: a picker that offers one offers it
/// beside the Pairings, so the one press that picks either sends the same body
/// — see [`PickedView`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct RoleChoice {
    pub pairing: Option<ProfileChoice>,
}

/// Which Profile and model a Conversation is pairing for one of its roles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub struct ProfileChoice {
    /// The Profile, by its uuid.
    pub profile_id: String,

    /// One of that Profile's models. Never absent: there is no default model
    /// anywhere, so a Pairing is picked whole or not at all.
    pub model: String,
}

/// What became of choosing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS), ts(export_to = "types.ts"))]
pub enum ProfileChosen {
    Chosen,
    NoSuchConversation,

    /// There is no Profile with that id — it was removed between the list this
    /// page read and the choice it made from it.
    NoSuchProfile,

    /// That Profile does not list that model, for the same reason: its list was
    /// edited between the read and the pick.
    NoSuchModel,

    /// The Conversation is past drafting, so both its Pairings are fixed.
    NotDrafting,
}

/// What a device a Profile is not bound on asks a device it is bound on for, of
/// that Profile's **memory store** (ADR-0020, *Shared Profiles*).
///
/// **Facts about this device's side, rather than paths for that one to use.** A
/// memory store is keyed by the path a session ran in wherever it is keyed by
/// anything, and every one of those paths is a different string on every
/// machine — so what travels is what each end needs to name *its own*: which of
/// its Repos this repository is, what this Worktree is called, and what
/// Verkstead named the sessions of this Conversation. The device that answers
/// joins each onto its own directories, and the device that asked joins them
/// onto its own; neither ever writes a path the other chose. See
/// [`MemoryFile`], which is what comes back.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MemoryWanted {
    /// Which of the answering device's Repos is this repository, by the id it
    /// has **there** — the answer of the match across devices.
    ///
    /// `None` is *no match*, which is an answer rather than a failure: that
    /// device holds nothing that is this repository, so there is nothing of the
    /// Repo's memory to carry either way. The Worktree's half still travels,
    /// being named off the Data Directory rather than off the Repo.
    pub repo: Option<i64>,

    /// And what this Conversation's Worktree directory is called, which is the
    /// stem both machines name theirs with — the Repo and the branch, as
    /// Verkstead spells a directory name.
    ///
    /// The answering device joins it onto its own worktrees directory, which is
    /// the path it *would* have used for this work: a Worktree lives under the
    /// Data Directory rather than under the Repo, so there is nothing to match
    /// it by, and naming it that machine's way is what leaves the transcript
    /// findable when the work comes home.
    pub worktree: Option<String>,

    /// And every session id Verkstead has given this Conversation, in the order
    /// it had them, for the three stores that are keyed by one.
    ///
    /// **Which files to carry**, for the two harnesses that file a session's own
    /// directory or database under its id: Grok Build's sessions, and the
    /// Antigravity CLI's conversations and brain.
    ///
    /// **And which directory to carry them out of**, for Claude's — the one
    /// thing the two ends of the sync name differently on purpose. The answering
    /// device names the Worktree's part off whichever entry of its own
    /// `projects/` keeps the newest of these sessions' log, rather than off
    /// `worktree` above, because a checkout keeps the name it was cut under and a
    /// renamed branch leaves the stem naming an entry that holds nothing. Which
    /// is why the order matters.
    pub sessions: Vec<String>,
}

/// One file of a memory store on its way across the link.
///
/// **Under a label rather than under a path.** The part of the store it belongs
/// to is named by a word both machines hold to — the Repo's entry, the
/// Worktree's, the sessions, the memory files, the data store — and each of
/// them joins that word onto a path of its own. `inside` is where the file sits
/// under that part, which is the one piece of a path that is the same on both
/// machines.
///
/// **Bytes rather than text**, base64 as this travels: three of the four stores
/// hold a SQLite database, and a store carried as text is a store that arrives
/// broken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryFile {
    /// Which part of the store it is in.
    pub part: String,

    /// And where it is under that part, with forward slashes whichever machine
    /// composed it — `index.sqlite`, `2026/09/29/rollout-….jsonl`.
    pub inside: String,

    /// What is in it, base64 with padding, as the standard alphabet spells it.
    pub bytes: String,
}

/// And what a session that ran from a copy left in its memory store, on its way
/// into the account it belongs to.
///
/// **The question comes back with the answer.** The device it is bound on names
/// its own path for each part of the store, and it names them off exactly what
/// it was asked the first time — which of its Repos this repository is, what
/// this Worktree is called — so a write-back carrying a different question would
/// be writing into a different part of the store than the one it read.
///
/// **Only what changed is in it.** A file still exactly as it came down is not
/// here, and neither is one the session took away: nothing is deleted where it
/// is bound, the rest of that account's store being somebody else's work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryLeft {
    /// The same question the store was read with.
    pub wanted: MemoryWanted,

    /// And the files, each under the part it belongs to.
    pub files: Vec<MemoryFile>,
}

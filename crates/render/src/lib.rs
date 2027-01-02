//! What the viewer receives, and the rendering that produces it.
//!
//! Everything an agent writes — the Preface, every Question's and every
//! Option's text, and the Diff — is turned into sanitized HTML here, on the
//! server, before it goes anywhere near a browser. That is the whole point of
//! this crate being its own: the markdown parser, the sanitizer and the syntax
//! highlighter live on one side of the wire, and the viewer receives HTML it
//! only has to put in the page.
//!
//! The rest of what the viewer is handed lives here for the same reason, even
//! where no markdown is involved: a Timeline's Events and the outcomes of
//! answering and locking are named states the viewer says in words. Taken
//! together these types *are* the viewer's side of the wire, which is what makes
//! this the one crate the TypeScript is generated from — see the `typescript`
//! feature in the manifest.
//!
//! Nothing here knows about the store, the router or the viewer. Given a
//! [`verkstead_schema::QuestionSet`] and where the Set stands, [`set_view`]
//! hands back the [`SetView`] the viewer draws — so whatever is serving that
//! viewer, this is the one place the rendering happens.

mod answering;
mod browsing;
mod components;
mod conversations;
mod device;
mod files;
mod forwarding;
mod joining;
mod logins;
mod onboarding;
mod plugins;
mod profiles;
mod push;
mod remote;
mod repos;
mod settings;
mod sharing;
mod transcript;
mod transfer;
mod update;
mod view;

pub use answering::{Locked, Submitted};
pub use browsing::{DirectoryEntry, DirectoryListing, EntryKind};
pub use components::{AnnexComponent, AnnexState, ComponentsView};
pub use conversations::{
    AbandonedRepo, AbandonedRoadmap, AddableView, Added, AdditionMade, AdditionRemoved,
    AdditionState, AdditionView, Adopted, AdoptedStage, AdoptionView, AgentOutputEvent,
    AgentSession, AnswerAttached, AnswerAttachmentRemoved, Attached, AttachedPackView,
    AttachedServerView, AttachmentOrigin, AttachmentRemoved, AttachmentView, BacklogPane,
    BaseBranchChoice, BaseRecorded, BranchRename, BranchRenamed, BriefEdit, BriefEvent, BriefSaved,
    Capture, CheckRollup, Checked, CheckedOut, ClusterDevice, Comment, CommitEvent, CommitPane,
    CommitRecord, CompanionAdded, CompanionAddition, CompanionBaseRecorded, CompanionBranchRenamed,
    CompanionMode, CompanionModeChoice, CompanionModeChosen, CompanionRefusal, CompanionRemoved,
    CompanionUpgrade, CompanionView, Confirming, ConversationArchived, ConversationClosed,
    ConversationEntry, ConversationMove, ConversationPorts, ConversationSteered,
    ConversationStopped, ConversationUnarchived, ConversationView, DeclaredStateEntry,
    DeviceStanding, DroppedRow, GrillingStarted, HandoffEvent, InFront, ManualTaskEvent, MemoEvent,
    MemoPressed, MemoRetirement, MergedRow, Merging, MovedEvent, Moving, NewAdoption, NewCompanion,
    NewConversation, NewRank, NoticeEvent, NoticeLogIn, OfferedPack, OfferedView, OpenTerminal,
    OtherAuthor, PackAttached, PackRemoved, Parked, PendingSteerView, Pick, Picking, PinnedEvent,
    PortsView, PreviewView, ProcessChoice, ProcessEntry, ProcessPicked, ProposalView,
    ProvidedProcess, PullRequestCheck, PullRequestComment, PullRequestCommit, PullRequestDetails,
    PullRequestEvent, PullRequestSummary, QuestionSetEvent, RepoChoice, RepoSwitched,
    ResolveConflictsEvent, Resolved, Resumed, RoadmapPane, RoleEntry, RolePairingView, RoleWanted,
    RowDevice, Screen, ServerAttached, ServerRemoved, SetRow, ShareView, ShowArchived,
    ShowingArchived, Shown, Size, StageDocument, StageEntry, StageListEvent, StageListReached,
    StageSource, StageState, Started, SteerAdditionView, SteerBrief, SteerCancelled,
    SteerCompanionRefusal, SteerEvent, SteerForm, SteerOpened, SteerPairingView, SteerRecordView,
    SteerRow, SteerSaved, SteerSubmission, SteerTarget, SteerUpgradeView, TakenUp, TargetNamed,
    TargetRecorded, TaskDocument, TaskEntry, TaskListEvent, TaskListReached, TaskSource,
    TerminalClosed, TerminalOpened, TerminalPorts, TerminalView, TerminalsView, TimelineEvent,
    TransferredTo, Uncommitted, UnreadableSetEvent, WantView, Watching, Worktree,
    agent_output_event, agent_output_pinned, backlog_pane, brief_event, commit_event, commit_pane,
    handoff_event, manual_task_event, memo_card, memo_event, moved_event, notice_event,
    proposal_view, pull_request_details, pull_request_event, pull_request_reached,
    question_set_event, resolve_conflicts_event, roadmap_pane, stage_list, stage_list_event,
    stage_list_reached, steer_event, task_list, task_list_event, task_list_reached,
    unreadable_set_event,
};
pub use device::{
    DeviceIdentity, DevicesView, DiscoveredDevice, FoundOn, InstallKind, LinkedDevice,
    MemberUpdate, RenewedCertificate, ThisUpdating, UpdateTold,
};
pub use files::{
    FileDeleted, FileDeleting, FileList, FileListsView, FileMade, FileMaking, FileMark,
    FileReading, FileRenamed, FileRenaming, FileRoot, FileRootsView, FileStatus, FileStatusView,
    FileWrite, FileWritten, FolderEntry, FolderListing, Marked,
};
pub use forwarding::{ForwardSkip, ForwardStanding, ForwardView, ForwardsView};
pub use joining::{AskingDevice, JoinHeld, JoinKept, JoinSettled, NewAnnex, NewJoin, PendingJoin};
pub use logins::{LoginClosed, LoginCode, LoginOpened, LoginState};
pub use onboarding::{
    AccountView, AppControl, Barred, Dependency, DependencyState, DependencyView, Distro,
    InstallPress, InstallState, OnboardingView, Owed, Platform, PrefillView, Prefilled, RunPhase,
    RunView, Seen, Source, StepsView,
};
pub use plugins::{
    PluginAt, PluginCapability, PluginConsent, PluginEnabled, PluginField, PluginFieldEdit,
    PluginFieldRefused, PluginFieldValue, PluginFieldWrite, PluginFix, PluginHarness,
    PluginInstall, PluginLanguageCache, PluginNeed, PluginRow, PluginSecretValues,
    PluginSettingsSave, PluginSettingsSaved, PluginSettingsView, PluginSource, PluginUpdate,
    PluginUpdated, PluginsView,
};
pub use profiles::{
    AccountFile, AccountLogin, AccountLoginTaken, AccountSignedOut, AgentType, Broken,
    HarnessEntry, HarnessInstall, HarnessModel, HarnessPath, LoginOver, MemoryFile, MemoryLeft,
    MemoryWanted, ModelsListed, PairingView, PickedView, ProfileAccount, ProfileChoice,
    ProfileChosen, ProfileDeleted, ProfileDevice, ProfileEdit, ProfileEntry, ProfileSaved,
    ProfileTrouble, RememberedRole, RepoPairingsView, RoleChoice,
};
pub use push::{PushKey, RelayedNews, Subscribed, Subscription, Unsubscribe};
pub use remote::{RemoteBanner, RemoteView, ServeEdit, ServePress, ServeView};
pub use repos::{
    AuthorThere, ClonableRepo, Cloned, Cloning, Created, Creation, ForgeCapability, ForgeMatch,
    Registered, Registration, RepoAcross, RepoEntry, RepoForge, RepoRemoved, RepoView, Repointed,
    Repointing,
};
pub use settings::{
    AtOnceEdit, AtOnceView, Author, AuthorEdit, AuthorEdited, AuthorEntry, AuthorRemoved,
    AuthorSaved, AuthorToken, BindEntry, CleanupEdit, CleanupRows, CleanupStepEdit,
    CleanupStepView, CleanupView, CompileCaching, ConflictResolution, ConflictResolutionEdit,
    DiskUse, Eviction, ForgeToken, ForgeTokenEdit, ForgeVerified, HeaderEdit, IgnoreRule,
    IgnoredCommentsEdit, InstructionsEdit, LanguageCleared, LanguageView, McpHeader, McpHeaderEdit,
    McpHeaderValues, McpServer, McpServerEdit, McpServersEdit, MemoryCeilingView, PathResolution,
    PathSource, PathsView, PointingRepo, RuleField, RuleRefused, Running, ServerField,
    ServerRefused, ServerTried, SettingsEdit, SettingsSaved, SettingsView, ShareOnDoneEdit,
    SideBySideEdit, StoreView, TokenEdit, TokenForge, TokenSaved, Tried, UnrepointedRepo,
    Unrepointing, Verified,
};
pub use sharing::{
    CommentedOn, MissedOut, SHARE_MARKER, ShareCommented, SharePublished, SharedCommit,
    SharedConversation, itemized, shared, shared_commit,
};
pub use transcript::{
    Bookkeeping, Cursor, Entry, Prose, Put, Reasoning, ToolResult, ToolUse, TranscriptView, Turn,
    Unread, Voice, rollout_cwd, rollout_session, statements, transcript_after, transcript_view,
    turns,
};
pub use transfer::{
    Arrived, BirthKey, CameFrom, ChainLink, CheckoutAcross, CompanionCheckoutAcross,
    ConversationAcross, HandedOn, HarnessThere, Lacking, MovedFor, PairingAcross, Permitting,
    PickedAcross, Preflight, ProcessAcross, ProfileAcross, RoleAcross, StageAdopting, StageAhead,
    StageJoin, StageJoined, StageJoining, StageReport, StageReported, StageWhereabouts, TipsThere,
    Transferring, UntrackedFile,
};
pub use update::UpdateNotice;
pub use view::{
    Answered, AskView, DiffView, Ending, OptionView, QuestionView, RepoDiffView, SetReading,
    SetView, Standing, UnreadableSet,
};

pub mod diff;
pub use diff::PictureReader;
pub mod markdown;
pub use view::set_view;

// The highlighter is shared by the two renderers above and wanted by nobody
// else: what it produces reaches the page through them, already marked up. The
// one thing outside it that has any business with the highlighter is starting
// it up — see [`warm_highlighter`].
mod highlight;

/// Build the syntax definitions now rather than on the first request that needs
/// them — see [`highlight::warm`]. Blocking, and worth a thread of its own.
pub fn warm_highlighter() {
    highlight::warm();
}

// Where the TypeScript is written from, which is a test and nothing else: the
// bindings are generated by running one, never by building anything.
#[cfg(all(test, feature = "typescript"))]
mod typescript;

//! The viewer's own JSON namespace: everything the human's browser asks of the
//! server, and nothing an agent ever calls.
//!
//! Kept under `/api/ui/` rather than mixed into `/api/v1/` because the two are
//! different promises. The agent contract is versioned and public to whatever is
//! installed out there, so it changes only by adding; this namespace is private
//! to the viewer that ships in the same binary, and the two of them may be
//! rearranged together whenever it suits.
//!
//! What crosses it is JSON, where the agents' half speaks YAML: the agents' side
//! is read and written by humans in a terminal, and this side is read by a
//! browser. Everything the agent wrote arrives already rendered to sanitized HTML
//! — see [`verkstead_render`] — so the viewer needs no markdown parser, no diff
//! highlighter and no sanitizer of its own.
//!
//! The two mutations answer 200 with a named outcome rather than a status code,
//! including for the Set that has gone: every one of those outcomes is something
//! the viewer has to say to the human in words, and a Set answered from another
//! device is not an error to be retried. What does get a status code is a Set
//! that cannot be read at all — a 404, because that is a page the viewer draws
//! differently.

use std::collections::HashMap;

use axum::Extension;
use axum::Json;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, SET_COOKIE, X_CONTENT_TYPE_OPTIONS};
use axum::response::{IntoResponse, Response as HttpResponse};
use axum::routing::{delete, get, post, put};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tokio_util::io::ReaderStream;
use verkstead_render::{
    AdditionMade, AdditionRemoved, Adopted, AnswerAttached, AnswerAttachmentRemoved, AppControl,
    AskingDevice, AtOnceView, Attached, AttachmentRemoved, Author, AuthorEdit, AuthorEdited,
    AuthorSaved, BaseBranchChoice, BranchRename, BriefEdit, CheckRollup, CleanupStepView,
    CleanupView, ClonableRepo, Cloning, CommentedOn, CompanionAdded, CompanionBaseRecorded,
    CompanionBranchRenamed, CompanionModeChoice, CompanionModeChosen, CompanionRemoved,
    CompanionView, CompileCaching, ComponentsView, Confirming, ConflictResolution,
    ConversationArchived, ConversationClosed, ConversationEntry, ConversationMove,
    ConversationSteered, ConversationStopped, ConversationUnarchived, ConversationView, Creation,
    Cursor, DevicesView, DiskUse, DroppedRow, Eviction, FileDeleted, FileDeleting, FileListsView,
    FileMade, FileMaking, FileReading, FileRenamed, FileRenaming, FileRootsView, FileStatusView,
    FileWrite, FileWritten, FolderListing, GrillingStarted, HeaderEdit, IgnoreRule,
    IgnoredCommentsEdit, InstallPress, InstructionsEdit, LanguageCleared, LanguageEdit,
    LanguageView, Lifecycle, Locked, McpHeader, McpServer, McpServerEdit, McpServersEdit,
    MemoryCeilingView, Merging, MissedOut, NewAdoption, NewAnnex, NewCompanion, NewConversation,
    NewJoin, NewRank, OfferedPack, OpenTerminal, PackAttached, PackRemoved, PairingView, Parked,
    PendingSteerView, Permitting, Picking, Process, ProcessChoice, ProcessPicked, ProfileChoice,
    ProfileEdit, ProfileEntry, PushKey, Registration, RemoteBanner, RemoteView, RepoChoice,
    RepoEntry, RepoSwitched, Resolved, Resumed, RoleChoice, RuleField, RuleRefused, Running,
    RunningOn, ServeEdit, ServePress, ServerAttached, ServerField, ServerRefused, ServerRemoved,
    SetReading, SetView, SettingsEdit, SettingsSaved, SettingsView, ShareCommented, SharePublished,
    SharedCommit, SharedConversation, ShowArchived, ShowingArchived, SizeRefused, Standing,
    SteerCancelled, SteerForm, SteerOpened, SteerPairingView, SteerSaved, SteerSubmission,
    StoreView, Submitted, Subscribed, Subscription, TakenUp, TargetNamed, TargetRecorded,
    TerminalOpened, TimelineEvent, TokenEdit, TokenSaved, TransferredTo, Transferring, UnreadEntry,
    UnreadableSet, Unsubscribe, UpdateNotice, Verified,
};
use verkstead_schema::{ApiError, Nudge, Response};

use crate::device::Unlinkable;
use crate::onboarding::Refusal;
use crate::peer::workbench::OverTheLink;
use crate::settings::{AtOnce, Cleanup, CleanupStep, Config, RuleTrouble};
use crate::store::replicated::Written;
use crate::updating::members::Untold;
use crate::{AppState, store};

/// The viewer's routes, over the state the agent API is already holding: a
/// submit from the browser has to reach an agent waiting on the REST endpoint,
/// so both halves settle Sets through the same channel and read Liveness out of
/// the same registry of held waits.
pub(crate) fn routes() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/api/ui/sets/{id}", get(set))
        .route("/api/ui/sets/{id}/response", post(submit_response))
        .route("/api/ui/sets/{id}/lock", post(lock_set))
        // And the files the human puts on its Answers, which are the Brief's
        // own two presses made from the sheet — see [`crate::answer_files`].
        //
        // Under the Set rather than under its Conversation, because the sheet
        // is a page about one Set: which Conversation's directory the file
        // lands in is read off the Set, the way everything else on that page
        // is. The Answer is in the path too, there being one Attach menu per
        // Question — and the comment box's file, below, has none.
        //
        // One request per file, the raw bytes as the body and the name in the
        // path — and a body limit of its own over the router's default, exactly
        // as the Brief's upload has both.
        .route(
            "/api/ui/sets/{id}/answers/{label}/attachments/{name}",
            post(attach_to_answer).layer(DefaultBodyLimit::max(crate::attachments::MAX_BYTES + 1)),
        )
        // And taking one off, by the row's own id rather than by its name and
        // its label: two files on one Answer may share a name, and neither of
        // them is a key. Under the Set rather than under the Answer for that
        // reason as well — the id is the whole of what says which file this is.
        // And one put at the comment box, on the Set as a whole: no label in
        // the path, because it answers no Question (ADR-0028).
        .route(
            "/api/ui/sets/{id}/attachments/{name}",
            post(attach_to_set).layer(DefaultBodyLimit::max(crate::attachments::MAX_BYTES + 1)),
        )
        .route(
            "/api/ui/sets/{id}/attachments/{attachment}/remove",
            post(detach_from_answer),
        )
        // And what the same menus pick to add to the work, recorded on the Set
        // under the Question it was picked at — or none, at the comment box —
        // and taken off again by the row's own id (ADR-0028).
        .route("/api/ui/sets/{id}/additions", post(add_to_set))
        .route(
            "/api/ui/sets/{id}/additions/{addition}/remove",
            post(remove_from_set),
        )
        .route("/api/ui/repos", get(repos).post(register_repo))
        // And making one, which is the other way a Repo arrives. Its own path
        // beside the registration rather than a shape the one above also takes:
        // what it is given is a parent and a name rather than a path, and what
        // it can answer is a different set of sentences.
        .route("/api/ui/repos/new", post(create_repo))
        // And what the rest of the cluster holds that this device does not: the
        // Repo dropdown's second group, read beside the first and reached on a
        // member over the Relay the way the list itself is. A word of its own
        // under the list rather than a field on it, because it dials every
        // member and the list is read off this device's own registry alone.
        .route("/api/ui/repos/clonable", get(clonable_repos))
        // And cloning one of those here, which is the third way a Repo
        // arrives: an origin and a parent rather than a path or a name, and
        // git's own words where it refuses.
        .route("/api/ui/repos/clone", post(clone_repo))
        // What one Repo's branches are, which is what a drafting Conversation
        // picks the one it comes off out of. Under the Repo rather than under
        // the Conversation: the branches are the repository's, and two
        // Conversations against one Repo are looking at the same list.
        .route("/api/ui/repos/{id}/branches", get(branches))
        // And what that Repo was last grilled with — or, for one nothing has
        // grilled, what stands in for a memory — which is what a page asking
        // the three role questions fills its own pickers from before there is a
        // Conversation for the server to have prefilled. Under the Repo for the
        // branches' reason: the memory is the Repo's, and every page composing
        // against it is looking at the same answer.
        .route("/api/ui/repos/{id}/pairings", get(pairings))
        // And taking one off the registry, which is the one thing there is to do
        // to a Repo that is not reading it. Its own path under the Repo rather
        // than a DELETE on the one above, the way a Profile's removal is a POST
        // under the Profile: what comes back is a named outcome, and a refusal
        // is an answer rather than a status.
        .route("/api/ui/repos/{id}/remove", post(remove_repo))
        // And which Author it is, the one thing about a Repo the pane changes
        // rather than takes away — refused the same way, under live work.
        .route("/api/ui/repos/{id}/author", post(repoint_repo))
        .route(
            "/api/ui/conversations",
            get(conversations).post(start_conversation),
        )
        // And where one row of that list has just been dropped, which is the
        // whole of what letting go of a card says. Under the list rather than
        // under a Conversation, because the list is the cluster's: both the row
        // that moved and the row it landed under are named by device *and* id,
        // an id alone naming a row on no particular machine — see
        // [`crate::ranking`], which mints the key between them.
        .route("/api/ui/conversations/rank", put(rank_dropped_row))
        // And the other half of that sentence, said to the device that owns the
        // row: its new **Rank**, minted by whichever device merged the lists.
        // Under the Conversation because it is one row's own field, and reached
        // over the Relay for a member's row exactly as every other call is
        // (ADR-0020, *Ranks*).
        .route("/api/ui/conversations/{id}/rank", put(rank_conversation))
        // And whether that list is drawing what has been archived, which is
        // about the sidebar in exactly the same way — the human's standing
        // choice rather than this device's, so it is read back here on every
        // load rather than kept where the toggle was flipped.
        .route(
            "/api/ui/conversations/archived",
            get(showing_archived).post(show_archived),
        )
        // The roadmaps in the registered Repos that nothing is driving, drawn
        // as a notice under the new-conversation box. Beside the Conversations
        // rather than under a Repo, because that is where it is read: what it
        // offers is another way to start work.
        .route("/api/ui/abandoned-roadmaps", get(abandoned_roadmaps))
        // And starting one to adopt a roadmap with, which is what clicking a
        // roadmap in that notice does. Its own endpoint rather than a field on
        // the one above: adopting is the other way into the pipeline, and what
        // it starts is a Conversation with no Brief to write.
        .route("/api/ui/adoptions", post(start_adoption))
        .route("/api/ui/conversations/{id}", get(conversation))
        // And the same Conversation as one file to send somebody: the share
        // build of the viewer with this record inside it, answered as a
        // download — see [`crate::sharing`]. What the Share row on the pane
        // links to, which is the whole of the press.
        .route("/api/ui/conversations/{id}/share", get(share_file))
        // With the record that goes in it beside it, for the reason the two are
        // written apart: the file is a composition and this is what it is a
        // composition *of*, so the curation can be read — by a test, or by
        // anybody asking what a share would carry — without a viewer having
        // been built.
        .route("/api/ui/conversations/{id}/share.json", get(share_bundle))
        // And the same file put where a link reaches it: one press builds it
        // and publishes it as a secret gist, and the link is written down for
        // whatever comments with it later — see [`crate::publishing`].
        .route(
            "/api/ui/conversations/{id}/share/publish",
            post(publish_share),
        )
        // And the press that does the lot: the same publish, and a comment on
        // every pull request the Conversation holds, carrying the link and what
        // is in the file behind it — see [`crate::commenting`].
        .route(
            "/api/ui/conversations/{id}/share/comment",
            post(comment_share),
        )
        // One Event's full self, fetched by the pane that shows it rather than
        // carried by the Conversation — see [`capture`].
        .route("/api/ui/conversations/{id}/capture/{event}", get(capture))
        // And the same session's own record of what it said, which is what that
        // pane draws wherever there is one — see [`transcript`].
        .route(
            "/api/ui/conversations/{id}/transcript/{event}",
            get(transcript),
        )
        // And how it looked while it was saying it: the grid those bytes leave
        // on a terminal — see [`screen`].
        .route("/api/ui/conversations/{id}/screen/{event}", get(screen))
        // And the same Screen watched as it is drawn, where the session is still
        // running: the one socket in the codebase — see
        // [`crate::screen::attach`]. Beside the fetch rather than instead of it,
        // because a session that has ended has no socket and its last screen is
        // still worth showing.
        .route(
            "/api/ui/conversations/{id}/screen/{event}/attach",
            get(crate::screen::attach),
        )
        // And the terminals the Conversation holds of its own: a human's shell
        // inside its Sandbox, which is the Screen's own machinery pointed at a
        // shell rather than an agent (ADR 0013) — see [`crate::terminals`].
        //
        // Four under the one path because there are four things to do with one:
        // ask which are live, open another, watch one, and close one. Under the
        // Conversation and named by a number this server issued, there being
        // any number of them per Conversation and no Event to name one by — a
        // terminal is memory only and leaves nothing on the record.
        //
        // And the close is a `DELETE` on the terminal itself, which is the one
        // in the workbench: a terminal is a thing this server is holding rather
        // than a record it keeps, so ending one is the thing going rather than
        // something written about it.
        .route(
            "/api/ui/conversations/{id}/terminals",
            get(terminals).post(open_terminal),
        )
        .route(
            "/api/ui/conversations/{id}/terminals/{number}",
            delete(crate::terminals::close),
        )
        .route(
            "/api/ui/conversations/{id}/terminals/{number}/attach",
            get(crate::terminals::attach),
        )
        // And what the terminals offered to a member are listening on, which
        // is that member's reading and nobody else's: answered over the link
        // alone, a browser here being on the machine the ports are on already —
        // see [`crate::terminals::ports_of`].
        .route(
            "/api/ui/conversations/{id}/ports",
            get(crate::terminals::ports_of),
        )
        // And the same of every Conversation at once, which is what a device
        // reads of a member whenever what it knows may be stale — see
        // [`crate::terminals::offered_to`].
        .route("/api/ui/ports", get(crate::terminals::offered_to))
        // And one connection to one of those ports, as an upgrade — over the
        // link alone too, and only to a port in the caller's own reading: see
        // [`crate::terminals::connect`].
        .route(
            "/api/ui/conversations/{id}/terminals/{number}/ports/{port}",
            get(crate::terminals::connect),
        )
        // And the other half of Code: the files of the Worktrees it is drawn
        // over. Beside the terminals' routes, which is what puts them behind the
        // Workbench Key — a session's network is the host's own, so the key is
        // the whole of what keeps a session out of a read of any file in any of
        // the Conversation's Worktrees (ADR 0019, *The server reads and writes
        // the Worktree, outside the Sandbox*).
        //
        // Two under the one path, because a tree asks two things: which roots
        // there are, and what one folder of one of them holds. Conversation-
        // scoped, the roots being that Conversation's checkouts and nothing
        // else's — see [`crate::files`].
        .route("/api/ui/conversations/{id}/files/roots", get(file_roots))
        // And the one that reads nothing at all: the socket a Code pane holds
        // open for as long as it is drawn, which is how it says it is attached
        // — and what runs the watcher behind the `files` Nudge while one is
        // (ADR 0019, *Following the disk*) — see [`crate::watchers`].
        //
        // Beside the files it is about rather than beside the terminals' own
        // attach, though it is the same gesture: what it turns on is the tree
        // and the editors following the disk, and the terminals are the other
        // half of this pane.
        .route(
            "/api/ui/conversations/{id}/files/attach",
            get(crate::watchers::attach),
        )
        .route("/api/ui/conversations/{id}/files/folder", get(folder))
        // And the one that answers about no folder in particular: every root's
        // files at once, which is what the quick-open palette matches over — see
        // [`file_list`]. Git's own list per root rather than a walk, read afresh
        // every time that palette opens, a list kept between openings going
        // stale the first time the agent writes anything.
        .route("/api/ui/conversations/{id}/files/list", get(file_list))
        // And the one that answers about no folder in particular either: what
        // git says about every root at once, folded into the marks the tree
        // draws on its rows — see [`file_status`]. One status read per root, and
        // read again on a `commit` as well as on a `files` Nudge, a commit being
        // the one thing that clears every mark in a Worktree without touching a
        // file (ADR 0019, *The tree*).
        .route("/api/ui/conversations/{id}/files/status", get(file_status))
        // And one file of one of those folders, opened: what it holds, what
        // kind of thing that turned out to be, and the version a write names
        // itself as being over — see [`file`]. Asked for by path like the
        // folder beside it, and bounded by the same roots.
        //
        // The save is the same path posted to, because it is the same file: a
        // read and a write of one thing, which is what a `GET` and a `POST` on
        // one route are for. What goes up is the path, that version and the
        // text — see [`write_file`].
        //
        // With a body limit of its own over the router's default, the way the
        // attachment routes and the Question Set raise theirs — and here
        // because the default is *smaller* than the file a read is allowed to
        // hand over: without it the largest files Code opens would be ones it
        // lets somebody type into and then refuses to save, by a status rather
        // than by one of this API's sentences. See
        // [`crate::files::MAX_WRITE_BYTES`], which is what JSON can make of the
        // read's own cap.
        .route(
            "/api/ui/conversations/{id}/files/file",
            get(file)
                .post(write_file)
                .layer(DefaultBodyLimit::max(crate::files::MAX_WRITE_BYTES)),
        )
        // And the two a row's own menu makes: an empty file, and a folder — see
        // [`new_file`] and [`new_folder`]. One route each rather than one
        // carrying a flag, because a file and a folder are two different things
        // to make and a body saying which would be a kind of thing in a field;
        // `repos/new` is the shape, under the thing being made.
        //
        // No body limit of their own: what goes up is a path, which is what the
        // router's own default is already the right size for.
        .route("/api/ui/conversations/{id}/files/file/new", post(new_file))
        .route(
            "/api/ui/conversations/{id}/files/folder/new",
            post(new_folder),
        )
        // And the one that moves a row rather than making one: whatever is at a
        // path, given a new name in the folder it is already in — see
        // [`rename_path`]. One route for both kinds, unlike the two above,
        // because a rename is one thing to do and what is at the path is the
        // filesystem's business rather than the request's.
        //
        // A name rather than a path in the body, which is what keeps the move
        // inside the root it started in: two roots are two repositories.
        .route("/api/ui/conversations/{id}/files/rename", post(rename_path))
        // And the one that takes a row away rather than moving it: whatever is
        // at a path, a folder with everything under it — see [`delete_path`].
        // One route for both kinds for the rename's reason, and the confirm in
        // front of it is the viewer's, the way the app asks about anything that
        // cannot be taken back.
        .route("/api/ui/conversations/{id}/files/delete", post(delete_path))
        // And one commit — its summary and its diff — fetched the same way and
        // for the same reason; see [`commit_pane`].
        .route(
            "/api/ui/conversations/{id}/commit/{event}",
            get(commit_pane),
        )
        // And one picture either diff names, by the blob id on its `index`
        // line: the bytes a question set's Diff or a commit's pane draws as a
        // picture rather than as code, read out of the repository the diff came
        // from rather than stored anywhere (ADR-0026) — see [`picture`].
        .route("/api/ui/conversations/{id}/pictures", get(picture))
        // And the backlog opened, which is every task document `.tasks/` holds.
        // Named by the Conversation alone: a backlog is read off the Worktree
        // rather than remembered, so there is no Event id to reach it by — see
        // [`backlog`].
        .route("/api/ui/conversations/{id}/backlog", get(backlog))
        // And the roadmap opened, which is every stage brief one of them holds.
        // Named by the roadmap rather than by the Conversation, which is the one
        // place this parts company with the backlog above: a Worktree holds one
        // `.tasks/` and may hold any number of roadmaps — see [`roadmap`].
        .route("/api/ui/conversations/{id}/roadmap/{name}", get(roadmap))
        // And what is on the pull request the finish step opened, fetched by the
        // pane that shows it — see [`pull_request`]. Fetched rather than
        // remembered, and the reason is stronger here than for either of the two
        // above: reading it is asking GitHub over the network.
        .route(
            "/api/ui/conversations/{id}/pull-request/{event}",
            get(pull_request),
        )
        .route("/api/ui/conversations/{id}/brief", post(save_brief))
        // A Memo's card taken back out of every later prompt, and put back —
        // see [`retire_memo`].
        .route(
            "/api/ui/conversations/{id}/memos/{memo}/retire",
            post(retire_memo),
        )
        .route(
            "/api/ui/conversations/{id}/memos/{memo}/restore",
            post(restore_memo),
        )
        // And the files the human handed the work, which are the Brief's
        // companions in every sense: attached and taken off while the round
        // drafts, and frozen with it.
        //
        // Under the Conversation rather than under the Brief on purpose — what
        // a file is attached to is its origin, and an Answer's upload later is
        // this same route with another one. One request per file, the raw bytes
        // as the body and the name in the path: there is one file and one name,
        // and a multipart envelope around them would be a parser to carry for
        // nothing.
        //
        // With a body limit of its own over the router's default, the way the
        // Question Set route raises its own — a byte over the cap, so that the
        // smallest refused file is refused by name where the composer can say
        // why, and everything larger is refused before it is read into memory.
        .route(
            "/api/ui/conversations/{id}/attachments/{name}",
            post(attach).layer(DefaultBodyLimit::max(crate::attachments::MAX_BYTES + 1)),
        )
        // And reading one back, by the row's own id: the one read of an
        // attachment there is, and the compose page's when a saved draft moves to
        // another device — the file is read off the device it is on and put on
        // the new Conversation through the route above.
        //
        // Under the row and named for what it hands over, the way the removal
        // beside it is named for what it does: the upload above stands at the
        // *name* the file is being given, so the id could not simply take its
        // place. The bytes, named by what the record says they were stored
        // under — which is the other half of what an attachment is, in the
        // words `crate::attachments` uses for the two.
        .route(
            "/api/ui/conversations/{id}/attachments/{attachment}/bytes",
            get(read_attachment),
        )
        // And taking one off, by the row's own id rather than by its name: two
        // files on one Conversation may share a name, and neither of them is a
        // key. Named in the path rather than in the verb, as a companion's
        // removal beside it is.
        .route(
            "/api/ui/conversations/{id}/attachments/{attachment}/remove",
            post(detach),
        )
        // And the MCP servers the human asked the work's sessions to be given,
        // which are the Brief's companions in the same way and freeze with it in
        // the same breath — the other half of the one Attach control.
        //
        // The name in the path rather than an id, because the name is what a
        // Conversation holds: a chip is a reference to a declaration in
        // `config.yaml`, and there is no row of the record for one to be by.
        .route(
            "/api/ui/conversations/{id}/mcp-servers/{name}",
            post(attach_server),
        )
        // And taking one off, by that same name and for that same reason. Named
        // in the path rather than in the verb, as an attachment's removal and a
        // companion's are.
        .route(
            "/api/ui/conversations/{id}/mcp-servers/{name}/remove",
            post(detach_server),
        )
        // And the Skill Packs, the third thing the one Attach control puts
        // on the work — by name in the path, for the servers' reason, and
        // frozen with the Brief the same way.
        .route(
            "/api/ui/conversations/{id}/skill-packs/{name}",
            post(attach_pack),
        )
        .route(
            "/api/ui/conversations/{id}/skill-packs/{name}/remove",
            post(detach_pack),
        )
        // And which packs the menu offers: those the installed plugins
        // loaded on this device, read as the menu is drawn.
        .route("/api/ui/skill-packs", get(skill_packs))
        // And which Repo the work is in at all, which is the first thing the
        // Repo panel asks and the one the branch and the base below it are
        // facts about. Refused from the moment there is a checkout, like both
        // of them.
        .route("/api/ui/conversations/{id}/repo", post(switch_repo))
        // And what kind of work it is, which the picker beside that panel asks
        // and which is refused off the same two questions: a Process is the
        // Draft's to change and nobody else's.
        .route("/api/ui/conversations/{id}/process", post(pick_process))
        .route("/api/ui/conversations/{id}/branch", post(rename_branch))
        // And what the work is pointed at, for the Processes that are pointed
        // at work already somewhere else. A route of its own rather than the
        // branch rename re-used: that one asks `git check-ref-format`, which
        // refuses a pull request URL over its colon — see ADR-0020.
        .route("/api/ui/conversations/{id}/target", post(name_target))
        .route("/api/ui/conversations/{id}/base", post(set_base_branch))
        // And the other registered Repos the work runs alongside, added and
        // taken away on the same card and for as long as the same card is
        // drawn. Named in the path rather than in the verb, as everything
        // around it is: the viewer speaks one method, so taking one away is a
        // route rather than a `DELETE`.
        .route("/api/ui/conversations/{id}/companions", post(add_companion))
        .route(
            "/api/ui/conversations/{id}/companions/{repo}/remove",
            post(remove_companion),
        )
        // And what each of those rows is configured with — the same three
        // things the Conversation's own branch row settles, about a companion
        // instead: how far in the work may reach, what its checkout comes off,
        // and what its branch is called.
        .route(
            "/api/ui/conversations/{id}/companions/{repo}/mode",
            post(set_companion_mode),
        )
        .route(
            "/api/ui/conversations/{id}/companions/{repo}/base",
            post(set_companion_base),
        )
        .route(
            "/api/ui/conversations/{id}/companions/{repo}/branch",
            post(rename_companion_branch),
        )
        // The two that make and unmake what a Conversation works in. Named in
        // the path rather than in the verb, as closing a Set unanswered is: the
        // viewer speaks one method. Nothing here opens a second round on one
        // Verkstead has finished with: a steer into Grilling is that, and it
        // goes through the steer below like every other one.
        .route("/api/ui/conversations/{id}/grill", post(start_grilling))
        // And the press that adopts a roadmap's next stage, which is the
        // grilling start's sibling: what the human presses on an adopting
        // Conversation, there being no Brief to write and no grilling to run.
        .route("/api/ui/conversations/{id}/adopt", post(adopt))
        .route("/api/ui/conversations/{id}/take-up", post(take_up))
        .route("/api/ui/conversations/{id}/close", post(close))
        // And what one of this device's members lacks before the work could be
        // moved onto it, which is the reading the Transfer dialog draws under
        // its device select — see [`crate::preflight`]. A GET, because nothing
        // is being decided: the press that moves the work is the next one, and
        // this is what says whether it can be made at all.
        //
        // Answered by the device the Conversation is *on*, whichever device the
        // browser opened: the Repo match runs on the end that is going to act on
        // the answer, and that end is the one holding the work.
        .route(
            "/api/ui/conversations/{id}/preflight/{device}",
            get(preflight),
        )
        // And the press behind that reading: **Go**, which writes down that the
        // work is going to that device and nothing else — the move runs once the
        // turn the session is part way through has ended. A POST to the same two
        // devices the reading names, and answered by the one holding the work.
        // See [`crate::transfers`].
        .route(
            "/api/ui/conversations/{id}/transfer/{device}",
            post(transfer),
        )
        // And the ticks under *May be transferred to*: which other devices the
        // agent doing this work may move it to itself. A Device Id in the path,
        // and the untick named in it the way an MCP server's removal is.
        .route(
            "/api/ui/conversations/{id}/permitted/{device}",
            post(permit_device),
        )
        .route(
            "/api/ui/conversations/{id}/permitted/{device}/remove",
            post(forbid_device),
        )
        // And the close a draft's work moving to another device ends with, which
        // carries the words that say where it went: the close above with a
        // notice over it rather than a second way of closing — see
        // [`crate::conversations::moved`], where the two are one act.
        .route("/api/ui/conversations/{id}/moved", post(draft_moved))
        // And the two of those joined, which is one row of the menu rather than
        // two pressed in turn: the close and the archive are one intention often
        // enough to be worth a press of their own.
        .route(
            "/api/ui/conversations/{id}/close-and-archive",
            post(close_and_archive),
        )
        // And the one that puts a closed Conversation away, which is the row
        // beside Close in the same menu. Named in the path like everything
        // around it, and with no body for the same reason: which Conversation
        // it is is the whole of what it says.
        .route("/api/ui/conversations/{id}/archive", post(archive))
        // And the way back out of it, which is the same row saying the other
        // word: archiving is reversible, and this is what reverses it.
        .route("/api/ui/conversations/{id}/unarchive", post(unarchive))
        // And the browser saying the human has now looked at one, which takes
        // the mark off the sidebar row. A press of its own rather than
        // something the read of the Conversation does on the way past: a GET
        // that wrote would be a GET a retry or a prefetch could spend, and what
        // is being recorded is a person having looked rather than a page having
        // fetched.
        .route("/api/ui/conversations/{id}/seen", post(seen))
        // No route for how the work gets built: the direction rides the closing
        // Question Set, and answering one is answering a Set — see
        // [`store::submit_response`].
        //
        // And no route for a run waiting an account's window out. That was a
        // press per Event, on the one card that carried its own; a run stopped
        // for a window is stopped like everything else now, and what starts it
        // again is the one Resume below.
        //
        // And no route for the one thing the human used to set going by hand
        // beside the work: a steer into Implementing carries the instruction
        // now, and the session it starts drives the Conversation rather than
        // standing next to it — see [`steer`].
        //
        // What there is is the press that gets a stopped Conversation going
        // again: what Verkstead itself should be doing, worked out again from
        // where the work now stands. Per Conversation rather than per Event, and
        // with no body at all — there is nothing to say about it beyond which
        // Conversation it is.
        .route("/api/ui/conversations/{id}/resume", post(resume))
        // And the press on a finished Conversation's pull request that will not
        // merge, which is the one press here that is not on the Conversation as
        // a whole: it is offered on the pull request's own details pane, and it
        // sends the Conversation back to its wrap-up to have the conflict
        // resolved. No body either — which Conversation it is is the whole of
        // what it says, and which pull requests conflict is the record's to
        // know. See [`crate::resolving`].
        .route(
            "/api/ui/conversations/{id}/resolve-conflicts",
            post(resolve_conflicts),
        )
        // And the two presses that stop it, which are Resume's opposite number
        // and take a body for the same reason it does: none. Which Conversation
        // it is is the whole of what either says, and which press it was is the
        // route — a Stop that waits for the step it is on, and one that does
        // not.
        .route("/api/ui/conversations/{id}/stop", post(stop))
        .route("/api/ui/conversations/{id}/force-stop", post(force_stop))
        // And the four presses that steer it, which are the row beside those in
        // the same menu and the three the item that row opens make. The press
        // is an act of its own rather than the first half of the submit: it
        // stops the drive so that nothing launches while the human composes,
        // writes the pending steer the form is drawn on, and answers with what
        // it found running — see [`crate::steering`]. Cancel takes that pending
        // steer away and leaves the Conversation stopped; the submit carries
        // what the form settled; and the save between them carries the form as
        // it stands, written onto the pending steer as it is typed so that the
        // human can leave the item, the Conversation or the device and find it
        // as they left it.
        .route("/api/ui/conversations/{id}/steer", post(steer))
        .route("/api/ui/conversations/{id}/steer/save", post(steer_save))
        .route(
            "/api/ui/conversations/{id}/steer/cancel",
            post(steer_cancel),
        )
        .route(
            "/api/ui/conversations/{id}/steer/submit",
            post(steer_submit),
        )
        .route(
            "/api/ui/conversations/{id}/grilling-pairing",
            post(choose_grilling_pairing),
        )
        .route(
            "/api/ui/conversations/{id}/implementation-pairing",
            post(choose_implementation_pairing),
        )
        .route(
            "/api/ui/conversations/{id}/review-pairing",
            post(choose_review_pairing),
        )
        .route("/api/ui/profiles", get(profiles).post(create_profile))
        // What an account the form names can run, asked of its harness — see
        // [`crate::models`].
        .route("/api/ui/models", post(models_listed))
        .route("/api/ui/profiles/{id}", post(edit_profile))
        // Setting a Profile up on this device, a press of its own rather than
        // a side effect of a save — see [`crate::profiles::bind`].
        .route("/api/ui/profiles/{id}/bind", post(bind_profile))
        // Removing is a POST to a route of its own, as closing a Set unanswered
        // is: the viewer speaks one method, and the thing being done is named in
        // the path rather than in the verb.
        .route("/api/ui/profiles/{id}/delete", post(delete_profile))
        // A Profile's login: opened (started, or joined where one is running),
        // read, handed its code, and closed — see [`crate::logins`].
        .route(
            "/api/ui/profiles/{id}/login",
            get(login_reading).post(login_opened),
        )
        .route("/api/ui/profiles/{id}/login/code", post(login_coded))
        .route("/api/ui/profiles/{id}/login/close", post(login_closed))
        // Not a thing to fetch but a thing to listen on — see [`crate::nudge`].
        .route("/api/ui/nudges", get(crate::nudge::nudges))
        .route("/api/ui/push/key", get(push_key))
        .route("/api/ui/push/subscribe", post(subscribe))
        .route("/api/ui/push/unsubscribe", post(unsubscribe))
        // The notices themselves, for the desktop app on this machine to show —
        // see [`crate::push::notices`].
        .route("/api/ui/push/notices", get(crate::push::notices))
        // What Verkstead has been told, and telling it. One route for both, the
        // read and the save being the same page's two halves — and one save for
        // the author and the token together, because the page has one button.
        .route("/api/ui/settings", get(settings).post(save_settings))
        // And taking one Author away, which is a press on the Git section's
        // switcher rather than a key of a save: refused by name while a Repo
        // points at it, the way a Repo's removal is refused under live work.
        // And the cluster's one list of Authors, every device's alike — what
        // the Git switcher draws (see [`crate::replicating::authors`]).
        // Nothing of a token but whether this device holds one.
        .route("/api/ui/authors", get(authors))
        // And one Author edited alone, which is what the Git section sends.
        .route("/api/ui/authors/{id}", post(edit_author))
        .route("/api/ui/authors/{id}/remove", post(remove_author))
        .route("/api/ui/authors/{id}/repoint", post(repoint_authors))
        // Emptying one language's stores, which is an act rather than a value
        // the settings hold, so a route of its own rather than a key of a save.
        .route("/api/ui/languages/{name}/clear", post(clear_language))
        // One directory of the filesystem, for a path field's browse dropdown.
        // Not a route under anything it belongs to: it serves every field that
        // takes a path — the settings' own, the Repos' form, an Agent Profile's
        // account — and it answers each of them the same way, whatever page is
        // asking.
        .route("/api/ui/directories", get(directories))
        .route("/api/ui/update", get(update))
        // And whether this Verkstead can do anything yet, which is the same
        // kind of read one step further out: what the machine has on it, and
        // what Verkstead has been told, judged against the objective a session
        // needs. Not folded into the settings above for the reason the read
        // below is not — the verdict is a different question from what is
        // configured, and a wizard drawn off the settings page's payload would
        // be a wizard saying what somebody typed rather than what is there.
        .route("/api/ui/onboarding", get(onboarding))
        // And what that machine can offer the wizard's last step, which is a
        // read of its own for what it costs and what it carries: two `git
        // config` runs and a `gh`, and a GitHub token found on the machine. The
        // reading above is made every ten seconds while a step is unmet and by
        // the workbench's gate at every start, and neither wants any of that —
        // see [`crate::onboarding::Onboarding::prefill`].
        .route("/api/ui/onboarding/git", get(onboarding_git))
        // And the one thing the first step is pressed for: installing the rows
        // that were ticked. A press rather than a save, like the serve switch
        // and for the same reason — what it changes is the machine — and it
        // answers with the reading, the run now on it.
        .route("/api/ui/onboarding/install", post(onboarding_install))
        // And stopping one, which is its own route rather than a body on the
        // press above: what it does is not start anything, and a run is
        // cancelled by a button that has nothing to say about what was ticked.
        .route(
            "/api/ui/onboarding/install/cancel",
            post(onboarding_install_cancel),
        )
        // And the wizard finishing, which is the one thing inside a run that
        // takes the mode off. A press rather than a save: what it writes is
        // nothing at all — the author and the token went through the settings
        // save a moment before — and what it changes is which app the browser
        // is holding, so it answers with the reading made again.
        .route("/api/ui/onboarding/finished", post(onboarding_finished))
        // And whether a phone can reach this workbench: what the machine's own
        // Tailscale is doing, read at the moment the pane is opened. Not under
        // the settings above, and deliberately: nothing here is configured, and
        // a read that answered off the settings files would be a page saying
        // what somebody once typed rather than what the machine is doing now.
        .route("/api/ui/remote", get(remote))
        // And the one thing on that section that is pressed: `tailscale serve`,
        // put on and taken off. A route of its own rather than a body on the
        // read, because it is the one half of the section that changes the
        // machine — and what it answers with is that read, made again.
        .route("/api/ui/remote/serve", post(press_serve))
        // And the other thing on it that is pressed, which is the key the link
        // hands over: re-issued, so that everything holding the old one is out.
        // Under the section it is drawn in rather than under a namespace of its
        // own, because that is the one place it is pressed from.
        .route("/api/ui/remote/key", post(reset_key))
        // And the banner that points at this section, which is the one thing
        // about it that is stored: whether the human is done with it. Under the
        // section it points at rather than under the Conversation it is drawn
        // on, because what it is about is Remote access — every Conversation
        // page reads the one flag, and one press on any device ends it on all
        // of them.
        .route(
            "/api/ui/remote/banner",
            get(remote_banner).post(dismiss_remote_banner),
        )
        // And what this machine *is*, which is the third section of that same
        // pane: this device and how many others are linked to it. A read of its
        // own beside the one above for the one above's reason — nothing about a
        // device is configured either, and what it answers changes without
        // anybody having been to this page.
        //
        // Named for devices rather than filed under `remote`, because a device
        // is what it is about wherever it is drawn: the pane is where the list
        // happens to live, and everything a cluster relays later stands under
        // this same segment.
        .route("/api/ui/devices", get(devices))
        // And Update on this device's own row, which asks the desktop app to
        // take it onto the latest release, and the app's reports of how far it
        // has got — see [`crate::updating`]. Under the Workbench Key like the
        // rest: the app reads the key out of the Data Directory to report.
        .route("/api/ui/devices/this/update", post(update_this))
        .route(
            "/api/ui/devices/this/update/progress",
            post(update_progressed),
        )
        .route("/api/ui/devices/this/update/failed", post(update_failed))
        // And what this machine has installed beyond what the wizard checks,
        // which is the Components section: the Annex's row on a Windows Keeper,
        // and nothing at all anywhere else. Read off the machine like the one
        // above, and its own read because none of it is about the cluster — a
        // box stopped or rebuilt is the Keeper's business alone.
        .route("/api/ui/components", get(components))
        // And Install on its row, which is the wizard's run for the WSL row
        // alone, taken after the wizard is over: a machine that skipped the row
        // at setup. It answers with the wizard's reading, the run now on it,
        // because what the pane draws while it goes is the wizard's own install
        // and hint screens — and it is stopped by the wizard's own cancel.
        .route("/api/ui/components/install", post(install_annex))
        .route("/api/ui/components/update", post(update_annex))
        // And the ports of members' terminals this device is holding on its own
        // `localhost`, which the sidebar's foot counts: this device's own
        // reading, held back from the link — see [`crate::forwarding`].
        .route("/api/ui/forwards", get(crate::forwarding::forwards))
        // And the × on one of their rows, which ends it here and remembers that.
        .route(
            "/api/ui/forwards/{device}/{conversation}/{terminal}/{port}",
            delete(crate::forwarding::dismiss),
        )
        // And the devices nobody has typed an address for, which is the
        // Discovered list under those rows. A read of its own beside the one
        // above rather than a field of it, and that is the point of it: a browse
        // hears something every few seconds, and a list that arrived on the same
        // answer as the membership would put the rows the pane had already drawn
        // at the mercy of the LAN. Reading it is also what holds the browse open
        // — see [`crate::discovery::Browse`].
        .route("/api/ui/devices/discovered", get(discovered))
        // And the one press on a row of that list, which is an Add with nothing
        // typed: the row names a device, and what is dialled is every address the
        // discovery found for it. Under the row rather than beside the typed
        // press, because what it takes is a Device Id where that one takes an
        // address — and a discovery found a list of addresses rather than one, so
        // there is nothing for the browser to choose between.
        .route("/api/ui/devices/discovered/{device}/add", post(add_found))
        // And the one thing in that section that is pressed rather than read:
        // Add, against an address somebody typed. A route of its own beside the
        // read for the serve switch's reason — it is the half of the section
        // that changes something, and what it changes is on another machine
        // entirely — and it answers with that read, made again.
        //
        // Under the devices rather than under `remote`, because what it is about
        // is a device: the pane is where the section happens to live.
        .route("/api/ui/devices/joins", post(add_device))
        // And taking one of those back, which is Cancel on a pending row and
        // Dismiss on one that has run out. One route, because they are one act
        // seen at two moments — see [`crate::device::Devices::take_back`].
        .route("/api/ui/devices/joins/{request}/cancel", post(cancel_join))
        // And linking this device's Annex, which is a join of its own kind with
        // no button: a Keeper calls it at its start, naming the Annex's Data
        // Directory and the address its peer listener answers at — see
        // [`crate::device::Devices::keep`].
        .route("/api/ui/devices/annexes", post(keep_annex))
        // And the other side of a join: the devices asking to be let into *this*
        // one's cluster, which is what the modal in every open workbench is
        // drawn from. A read of its own beside the section above rather than a
        // field of it, because the modal belongs to no page — a join has to be
        // raised whatever the human happens to be looking at, so it is drawn in
        // the shell every page sits inside and reads this for itself.
        .route("/api/ui/devices/asking", get(asking))
        // And the press that settles one, which is the whole of what this task
        // delivers on this side. Two routes rather than one with a verdict in
        // the body: they are two different acts — one writes a member and the
        // other writes nothing — and a body that said which would be the same
        // fact in a worse place.
        .route("/api/ui/devices/asking/{request}/allow", post(allow_join))
        .route("/api/ui/devices/asking/{request}/deny", post(deny_join))
        // And the other press on a row, which is the one that undoes: Unlink,
        // asked once over the page as Remove on a Repo is. Spelled the way
        // that one is — the thing, and what is being done to it — rather than
        // as a `DELETE` on the row, because that is how every press in this
        // API is spelled and a second spelling would be a second convention.
        .route(
            "/api/ui/devices/members/{device}/update",
            post(update_member),
        )
        .route("/api/ui/devices/all/update", post(update_all))
        .route(
            "/api/ui/devices/members/{device}/unlink",
            post(unlink_device),
        )
        // And the Plugins section: the installed list, the consent card read
        // off a path, Install, Update and the checkbox — see
        // [`crate::plugins::installed`].
        .merge(crate::plugins::installed::routes())
}

/// `GET /api/ui/sets/{id}` — one Set, rendered, with where it stands.
///
/// Where it stands travels with it rather than being asked for afterwards:
/// it decides whether the viewer draws a form or a record, and a Set answered
/// days ago must not flash a form first.
async fn set(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // An id that is not a number cannot name a Set, so it gets the same answer
    // as one that names no Set: there isn't one. The viewer's own routes are
    // this permissive too — the id comes out of a URL the human may have typed.
    let Ok(id) = id.parse::<i64>() else {
        return no_such_set(&id);
    };

    match set_reading(&state, id, None).await {
        Ok(reading) => Json(reading).into_response(),
        Err(refusal) => refusal,
    }
}

/// The reading behind that endpoint, as a value rather than as an answer.
///
/// Its own function because a share carries the same one: what a shared file
/// draws a Set's sheet from is this, rendered on the way out and inlined beside
/// the Timeline — see [`share_bundle`]. A share composed from a second rendering
/// of its own would be a second reading of one decision, which is the whole
/// reason the sheet is one component in the viewer too.
///
/// `inlining` is what a share reads the pictures in the Diff with, so that they
/// travel in the file; the endpoint passes none, and its pictures are fetched.
pub(crate) async fn set_reading(
    state: &AppState,
    id: i64,
    inlining: Option<crate::pictures::Inlining>,
) -> Result<SetReading, HttpResponse> {
    let stored = match store::load_set(&state.pool, id).await {
        Ok(Some(stored)) => stored,
        Ok(None) => return Err(no_such_set(&id.to_string())),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "loading a Question Set failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    let settlement = match store::settlement(&state.pool, id).await {
        Ok(settlement) => settlement,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading how a Set stands failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    // Which Conversation it was asked from, which is where this page leads back
    // to. A stored Set always has one — it and its Timeline Event are written in
    // the one transaction — so a Set without one is a record this server cannot
    // make a whole page out of rather than a Set that is simply somewhere else.
    let conversation = match store::asked_from(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => {
            tracing::error!(set_id = id, "a stored Question Set is on no Timeline");
            return Err(unavailable("The question set couldn't be read."));
        }
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading which Conversation a Set was asked from failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    // A stored body this build's schema will not take is a page all the same,
    // and the same page whether it is reached by its own URL or opened from the
    // Timeline: the record, said to be unreadable, with the body itself under
    // it. Not a failure — the Set is there, and this is what there is of it.
    let set = match stored.set {
        store::Asked::Set(set) => set,
        store::Asked::Unreadable(unreadable) => {
            tracing::warn!(
                set_id = id,
                why = unreadable.why,
                "a stored Question Set cannot be read"
            );

            return Ok(SetReading::Unreadable(UnreadableSet {
                id: stored.id,
                conversation,
                body: unreadable.body,
                why: unreadable.why,
            }));
        }
    };

    let standing = standing(
        state,
        id,
        settlement,
        stored.ask.deferred_shaped(),
        &stored.created_at,
        OffsetDateTime::now_utc(),
    );

    // Whether the closing section carries the Nothing-else option, and which
    // ending it would bring about — a fact about the Conversation rather than
    // about the Set: a follow-up's rounds and an investigation's are both
    // ordinary Sets, and what makes one either is where the work stands while it
    // is being answered. A Conversation that cannot be read draws no option,
    // which is what every state but those two gets anyway.
    let lifecycle = match store::state(&state.pool, conversation).await {
        Ok(state) => state,
        Err(error) => {
            tracing::error!(
                error = ?error,
                conversation,
                "reading where a Set's Conversation stands failed"
            );
            None
        }
    };
    let ending = match lifecycle {
        Some(store::Lifecycle::FollowUp) => Some(verkstead_render::Ending::FollowUp),
        Some(store::Lifecycle::Investigating) => Some(verkstead_render::Ending::Investigation),
        _ => None,
    };

    // And the files the human put on its Answers, which the sheet draws under
    // the Questions they name — with a × while the Set waits, and read-only
    // once it has settled. Read here rather than fetched by the page for the
    // reason the standing is: a pill that turned up a moment after the Answer
    // it belongs to would be the record arriving in two pieces.
    let attachments = match crate::answer_files::attached(&state.pool, id).await {
        Ok(attachments) => attachments,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading the files put on a Set failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    // And what was picked on it to add to the work, which the sheet draws as
    // chips beside those files and the record draws under its Answers — read
    // here for the files' reason. With the servers the Conversation has
    // already, which the sheet's menus leave out.
    let additions = match crate::answer_additions::picked(state, id).await {
        Ok(additions) => additions,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading what was picked on a Set failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };
    // What a lock, or the Conversation closing, left unapplied is struck on the
    // record: nothing is ever going to put it on.
    let additions = match (&standing, lifecycle) {
        (verkstead_render::Standing::LockedUnanswered(_), _)
        | (verkstead_render::Standing::Waiting(_), Some(store::Lifecycle::Closed)) => {
            crate::answer_additions::unapplied(additions)
        }
        _ => additions,
    };
    let servers = match store::mcp_servers(&state.pool, conversation).await {
        Ok(servers) => servers,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading a Set's Conversation's servers failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };
    let packs = match store::skill_packs(&state.pool, conversation).await {
        Ok(packs) => packs,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading a Set's Conversation's skill packs failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };
    let addable = match crate::answer_additions::addable(state, conversation).await {
        Ok(addable) => addable,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading what a Set's sheet could add failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };
    // And whether Verkstead asked it, which the sheet names as its asker.
    let by_verkstead = match store::own_asking(&state.pool, id).await {
        Ok(own) => own.is_some(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading whether a Set is Verkstead's own failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };
    // And what its lock says, where it was locked with a line.
    let lock_line = match store::lock_line(&state.pool, id).await {
        Ok(line) => line,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading what a Set's lock says failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    // Everything the agent wrote, rendered — which is the whole of what is left
    // to do, and none of it this crate's.
    //
    // On the blocking pool, for the Diff inside it: a Set is asked with the whole
    // of a dirty working tree attached, and parsing and colouring that is not
    // work to do on an async worker thread while other requests wait behind it.
    let set_id = stored.id;
    let view = tokio::task::spawn_blocking(move || {
        verkstead_render::set_view(
            set_id,
            conversation,
            set,
            standing,
            ending,
            attachments,
            additions,
            servers,
            addable,
            inlining
                .as_ref()
                .map(|inlining| inlining as &dyn verkstead_render::PictureReader),
        )
    })
    .await;

    let view: SetView = match view {
        Ok(view) => SetView {
            packs,
            by_verkstead,
            lock_line,
            ..view
        },
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "rendering a Question Set failed");
            return Err(unavailable("The question set couldn't be read."));
        }
    };

    Ok(SetReading::Set(Box::new(view)))
}

/// Where a Set stands, as both its own page and its row on a Timeline read it.
///
/// The Liveness comes out of the registry of held waits, which is the same
/// registry either way: whichever of the two the human is looking at, it is the
/// page they act on.
///
/// Except for a stored ask, which the registry has nothing to say about: no
/// wait was ever held on one, so ageing it against the clock would report an
/// agent that had gone where none was ever there. `deferred` is what the record
/// says about how it was asked, and it is the whole verdict where it is true.
fn standing(
    state: &AppState,
    set_id: i64,
    settlement: Option<store::Settlement>,
    deferred: bool,
    created_at: &str,
    now: OffsetDateTime,
) -> Standing {
    match settlement {
        Some(store::Settlement::Answered(answered)) => {
            Standing::Answered(verkstead_render::Answered {
                submitted_at: answered.submitted_at,
                response: answered.response,
            })
        }
        Some(store::Settlement::LockedUnanswered(locked)) => {
            Standing::LockedUnanswered(locked.locked_at)
        }
        None if deferred => Standing::Waiting(verkstead_schema::Liveness::Deferred),
        None => Standing::Waiting(state.waits.liveness(set_id, created_at, now)),
    }
}

/// `POST /api/ui/sets/{id}/response` — answer a Set.
///
/// Goes through the same store call the agent-facing endpoint does, so a submit
/// from the browser wakes a waiting agent exactly as `curl` would.
async fn submit_response(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(response): Json<Response>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Submitted::NoSuchSet).into_response();
    };

    // Every question before anything is stored: a server gone from the settings
    // since it was picked, or a pack no longer installed, refuses the Submit by
    // name. See [`crate::answer_additions::undeclared`].
    match crate::answer_additions::undeclared(&state, id).await {
        Ok(None) => {}
        Ok(Some(crate::answer_additions::Gone::Server(name))) => {
            return Json(Submitted::ServerGone(name)).into_response();
        }
        Ok(Some(crate::answer_additions::Gone::Pack(name))) => {
            return Json(Submitted::PackGone(name)).into_response();
        }
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "reading what was picked on a Set failed");
            return unavailable("The response couldn't be taken.");
        }
    }

    // And every git question a picked companion turns on, still before
    // anything is stored or made. See [`crate::answer_additions::readied`].
    let alongside = match crate::answer_additions::readied(&state, id).await {
        Ok(crate::answer_additions::Readied::Ready(alongside)) => alongside,
        Ok(crate::answer_additions::Readied::RepoGone(name)) => {
            return Json(Submitted::RepoGone(name)).into_response();
        }
        Ok(crate::answer_additions::Readied::Refused { repo, why }) => {
            return Json(Submitted::Companion { repo, why }).into_response();
        }
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "asking about a Set's companions failed");
            return unavailable("The response couldn't be taken.");
        }
    };

    let submission = match crate::answer_additions::submit(&state, id, alongside, &response).await {
        Ok(crate::answer_additions::Answering::Stored(submission)) => submission,
        Ok(crate::answer_additions::Answering::Refused { repo, why }) => {
            return Json(Submitted::Companion { repo, why }).into_response();
        }
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "taking a Response failed");
            return unavailable("The response couldn't be taken.");
        }
    };

    Json(match submission {
        store::Submission::Accepted(taken) => {
            crate::conversations::settle_a_proposal(&state, id, taken.proposed).await;
            crate::own_sets::settle(&state, id, &response);

            Submitted::Accepted
        }
        store::Submission::AlreadyAnswered => Submitted::AlreadyAnswered,
        store::Submission::NoSuchSet => Submitted::NoSuchSet,
        store::Submission::Locked => Submitted::Locked,
        store::Submission::Invalid(invalid) => {
            Submitted::Rejected(invalid.violations.iter().map(ToString::to_string).collect())
        }
    })
    .into_response()
}

/// `POST /api/ui/sets/{id}/lock` — close a Set unanswered.
///
/// The human declaring that nobody is ever going to answer it, so it stops being
/// something that is waiting on them. Only ever reached from a browser
/// (ADR-0001) — the agent API has no route for it, because a disconnected agent
/// is not evidence: the CLI reconnects through transient drops.
async fn lock_set(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Locked::NoSuchSet).into_response();
    };

    let locking = match store::lock_set(&state.pool, &state.settlements, id).await {
        Ok(locking) => locking,
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "locking a Set failed");
            return unavailable("The question set couldn't be locked.");
        }
    };

    Json(match locking {
        store::Locking::Locked(_) => Locked::Closed,
        store::Locking::AlreadyAnswered => Locked::AlreadyAnswered,
        store::Locking::AlreadyLocked => Locked::AlreadyLocked,
        store::Locking::NoSuchSet => Locked::NoSuchSet,
    })
    .into_response()
}

/// `GET /api/ui/repos` — the Repos Verkstead has been told about, by name.
async fn repos(State(state): State<AppState>) -> HttpResponse {
    let repos = match store::registered_repos(&state.pool).await {
        Ok(repos) => repos,
        Err(error) => {
            tracing::error!(error = ?error, "reading the registered Repos failed");
            return unavailable("The registered repos couldn't be read.");
        }
    };

    // Each row asks git for its origin, so the list is read off the runtime's
    // own threads.
    let authors = state.settings.config().authors().to_vec();
    let rows = tokio::task::spawn_blocking(move || {
        repos
            .into_iter()
            .map(|repo| crate::repos::listed(repo, &authors))
            .collect::<Vec<RepoEntry>>()
    })
    .await;

    match rows {
        Ok(rows) => Json(rows).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading the registered Repos' origins failed");
            unavailable("The registered repos couldn't be read.")
        }
    }
}

/// `GET /api/ui/repos/clonable` — every **Clonable Repo**: what the other
/// members have registered, by origin, that this device lacks (ADR-0024,
/// *Clonable repos*). See [`crate::matching::clonable`].
///
/// A Verkstead with no device identity is linked to nobody, so nothing in the
/// cluster could be cloned to it: an empty list rather than a refusal.
async fn clonable_repos(State(state): State<AppState>) -> HttpResponse {
    let repos = match store::registered_repos(&state.pool).await {
        Ok(repos) => repos,
        Err(error) => {
            tracing::error!(error = ?error, "reading the registered Repos failed");
            return unavailable("The registered repos couldn't be read.");
        }
    };

    let Some(devices) = state.devices.as_ref() else {
        return Json(Vec::<ClonableRepo>::new()).into_response();
    };

    match crate::matching::clonable(devices, &repos).await {
        Ok(rows) => Json(rows).into_response(),
        Err(refusal) => {
            tracing::warn!("what could be cloned here was not read: {}", refusal.saying);
            refused(refusal.status, ApiError::new(refusal.saying))
        }
    }
}

/// `GET /api/ui/repos/{id}/branches` — every branch of one registered Repo,
/// local and remote-tracking, for the dropdown that picks what the work comes
/// off.
///
/// Read out of git every time rather than kept anywhere: branches are the
/// repository's own and move without Verkstead hearing about it, so a stored
/// list would be one more thing to be wrong.
async fn branches(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return no_such_repo(&id);
    };

    match crate::repos::branches(&state.pool, id).await {
        Ok(Some(branches)) => Json(branches).into_response(),
        Ok(None) => no_such_repo(&id.to_string()),
        Err(error) => {
            tracing::error!(error = ?error, repo_id = id, "listing a Repo's branches failed");
            unavailable("The repo's branches couldn't be read.")
        }
    }
}

/// `GET /api/ui/repos/{id}/pairings` — what one registered Repo was last
/// grilled with, judged as something to fill a picker with, or what a Repo
/// nothing has grilled is prefilled with in place of a memory.
///
/// What a Conversation started on this Repo would arrive showing, answered
/// before one is started: the compose page has three role questions to ask and
/// no record to read the answers off, so it asks the Repo the same thing
/// creation asks it — see [`crate::conversations::pairing_prefill`], which is
/// the one reading.
///
/// A 404 for an id nothing is registered under, and for one that is not a
/// number either — the same answer the branches give for the same reason:
/// neither names a Repo, and a page composing against one that has gone has a
/// repo to pick again rather than a failure to report.
async fn pairings(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return no_such_repo(&id);
    };

    match store::registered_repo(&state.pool, id).await {
        Ok(None) => no_such_repo(&id.to_string()),
        Ok(Some(_)) => match crate::conversations::pairing_prefill(&state, id).await {
            Ok(prefill) => Json(prefill).into_response(),
            Err(error) => {
                tracing::error!(
                    error = ?error,
                    repo_id = id,
                    "reading what a Repo's pickers would be prefilled with failed",
                );
                unavailable("The repo's pairings couldn't be read.")
            }
        },
        Err(error) => {
            tracing::error!(error = ?error, repo_id = id, "reading a Repo failed");
            unavailable("The repo's remembered pairings couldn't be read.")
        }
    }
}

/// `POST /api/ui/repos` — take on the repository at a path.
///
/// Every refusal is the server's: a check the browser made is a courtesy, and
/// this endpoint is reachable without one. See [`crate::repos`] for what is
/// checked.
async fn register_repo(
    State(state): State<AppState>,
    Json(registration): Json<Registration>,
) -> HttpResponse {
    match crate::repos::register(
        &state.pool,
        &state.settings.config(),
        &registration.path,
        registration.author.as_deref(),
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "registering a Repo failed");
            unavailable("The repo couldn't be registered.")
        }
    }
}

/// `POST /api/ui/repos/new` — make a repository, and take it on.
///
/// The other way a Repo arrives, and the one that ends in the same registration:
/// a directory under the parent, `git init` onto `main`, a `README.md` committed
/// as the Author picked, the same repository on GitHub where that was asked
/// for, and the Repo the pane is drawn from back. See [`crate::repos::create`].
///
/// Every refusal is a named outcome in the body rather than a status, the way
/// the registration's are and for the same reason: each is a different sentence
/// to put in front of the human, and none of them is something to retry.
///
/// The author is read at the moment of the call rather than held from startup,
/// the way a publish reads it: somebody filling the settings in and coming
/// straight back has an author. The token the `gh` authenticates as is read the
/// same way and for the same reason — see [`crate::github`].
async fn create_repo(
    State(state): State<AppState>,
    Json(creation): Json<Creation>,
) -> HttpResponse {
    let config = state.settings.config();

    match crate::repos::create(
        &state.pool,
        &config,
        &state.github,
        &creation,
        // What the Repo pane this comes back with says is waiting in it, which is
        // bounded by the same section of Settings the notice is — see
        // [`crate::stages::waiting`] and [`crate::stages::RoadmapPlaces`].
        crate::stages::RoadmapPlaces::now(config.at_once()),
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "making a Repo failed");
            unavailable("The repo couldn't be made.")
        }
    }
}

/// `POST /api/ui/repos/clone` — clone a **Clonable Repo** onto this device, and
/// take it on (ADR-0024, *Clonable repos*).
///
/// This device's own operation, which a browser on another one reaches over the
/// Relay the way it reaches **Create repo**: git runs here, as the Author the
/// member's Repo works as, with that Author's token read at the moment of the
/// call. See [`crate::repos::clone`].
///
/// Every refusal is a named outcome in the body, the way a create's are.
async fn clone_repo(State(state): State<AppState>, Json(cloning): Json<Cloning>) -> HttpResponse {
    let config = state.settings.config();

    match crate::repos::clone(&state.pool, &config, &state.github, &cloning).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "cloning a Repo failed");
            unavailable("The repo couldn't be cloned.")
        }
    }
}

/// `POST /api/ui/repos/{id}/remove` — take one off the registry.
///
/// Every refusal is a named outcome in the body rather than a status, the way a
/// Profile's removal answers: a Repo with live work on it is the server saying
/// no for a reason the pane can put in words, and not a failure.
///
/// An id that is not a number is the same answer as an id nothing is registered
/// under, for the reason the reads above give it a 404: neither names a Repo.
async fn remove_repo(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::RepoRemoved::NoSuchRepo).into_response();
    };

    match crate::repos::remove(&state.pool, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, repo_id = id, "removing a Repo failed");
            unavailable("The repo couldn't be removed.")
        }
    }
}

/// `GET /api/ui/authors` — the one list of Authors, made on this device or any
/// other.
async fn authors(State(state): State<AppState>) -> HttpResponse {
    let settings = state.settings.clone();

    match tokio::task::spawn_blocking(move || crate::replicating::authors::listed(&settings)).await
    {
        Ok(listed) => Json(listed).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading the Authors failed");
            unavailable("The authors couldn't be read.")
        }
    }
}

/// `POST /api/ui/authors/{id}` — rewrite one Author's fields, and set or clear
/// its token, and nothing else of either file.
///
/// A write on this device whichever device made the Author: the record written
/// over and the token by the settings save's rules, then tried against GitHub
/// from here, with this device's `gh`, after the writing for its reason.
async fn edit_author(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(edit): Json<AuthorEdit>,
) -> HttpResponse {
    let settings = state.settings.clone();
    let gh = state.github.clone();

    let saved = async {
        let author = crate::settings::Author::of(
            id.clone(),
            Some(edit.display_name.clone()),
            Some(edit.name.clone()),
            Some(edit.email.clone()),
        );

        // Nothing written for an Author there is no record of — the token
        // included, which would otherwise sit under a uuid nobody holds.
        crate::replicating::authors::taken_up(&state.pool, &settings, &state.device).await?;

        if settings.config().author(&id).is_none() {
            return Ok::<_, anyhow::Error>(AuthorEdited::NoSuchAuthor);
        }

        // The token into `secrets.yaml` first, so that the record written
        // after it says whether the file holds one — the two together, so the
        // copying never reads one without the other.
        let _writing = crate::replicating::authors::writing_held().await;

        let token = match &edit.github_token {
            TokenEdit::Keep => None,
            TokenEdit::Set { token } => Some(Some(token.clone())),
            TokenEdit::Clear => Some(None),
        };

        let token_moved = token.is_some();

        if let Some(token) = token {
            let settings = settings.clone();
            let id = id.clone();

            tokio::task::spawn_blocking(move || settings.setting_author_token(&id, token))
                .await??;
        }

        let written = crate::replicating::authors::edited(
            &state.pool,
            &settings,
            &state.device,
            &author,
            token_moved,
        )
        .await?;

        drop(_writing);

        if matches!(written, Written::Absent | Written::Removed) {
            return Ok(AuthorEdited::NoSuchAuthor);
        }

        // Read back off the file rather than taken from the request, for the
        // settings save's reason: a token of whitespace is nothing configured.
        let verified = match &edit.github_token {
            TokenEdit::Set { .. } => {
                let settings = settings.clone();
                let id = id.clone();

                tokio::task::spawn_blocking(move || {
                    settings
                        .secrets()
                        .author_token(&id)
                        .map(|token| verifying(&gh, token))
                })
                .await?
            }
            TokenEdit::Keep | TokenEdit::Clear => None,
        };

        Ok(AuthorEdited::Saved { verified })
    }
    .await;

    match saved {
        Ok(outcome) => {
            // Every member pulls the record on the Nudge, and fetches its copy
            // of the token where the record says one moved.
            if matches!(outcome, AuthorEdited::Saved { .. }) {
                state.nudges.announce(Nudge::Authors);
            }

            Json(outcome).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, "saving an Author failed");
            unavailable("The author couldn't be saved.")
        }
    }
}

/// `POST /api/ui/authors/{id}/remove` — take one Author out of the settings.
///
/// Every refusal is a named outcome in the body, the Repo removal's way: the
/// Repos pointing at it, this device's and every answering member's, are what
/// the switcher puts in words.
///
/// A removal is a deletion stamp on the Author's record, which every member
/// merges on the pull this sets going.
async fn remove_author(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let removed = crate::repos::remove_author(
        &state.pool,
        &state.settings,
        &state.device,
        state.devices.as_ref(),
        &id,
    )
    .await;

    author_removed(&state, &id, removed)
}

/// `POST /api/ui/authors/{id}/repoint` — **Repoint them all to…**: every Repo
/// pointing at the Author, here and on every answering member, pointed at the
/// one the body names, and then the Author removed. See
/// [`crate::repos::repoint_authors`].
async fn repoint_authors(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(repointing): Json<verkstead_render::Repointing>,
) -> HttpResponse {
    let removed = crate::repos::repoint_authors(
        &state.pool,
        &state.settings,
        &state.device,
        state.devices.as_ref(),
        &id,
        &repointing.author,
    )
    .await;

    author_removed(&state, &id, removed)
}

/// What a removal answers, either way it was asked for.
fn author_removed(
    state: &AppState,
    id: &str,
    removed: anyhow::Result<verkstead_render::AuthorRemoved>,
) -> HttpResponse {
    match removed {
        Ok(outcome) => {
            // Every member pulls the deletion stamp on the Nudge.
            if matches!(outcome, verkstead_render::AuthorRemoved::Removed { .. }) {
                state.nudges.announce(Nudge::Authors);
            }

            Json(outcome).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, author = id, "removing an Author failed");
            unavailable("The author couldn't be removed.")
        }
    }
}

/// `POST /api/ui/repos/{id}/author` — point one at another Author.
///
/// Every refusal is a named outcome in the body, the removal's way: live work
/// in the Repo is a reason the pane puts in words, naming that work. An id that
/// is not a number is the answer an id nothing is registered under gets.
async fn repoint_repo(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(repointing): Json<verkstead_render::Repointing>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::Repointed::NoSuchRepo).into_response();
    };

    match crate::repos::repoint(
        &state.pool,
        &state.settings.config(),
        id,
        &repointing.author,
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, repo_id = id, "repointing a Repo failed");
            unavailable("The repo's author couldn't be changed.")
        }
    }
}

/// `GET /api/ui/abandoned-roadmaps` — the registered Repos holding roadmaps
/// nothing is driving, one notice each.
///
/// Read from the repositories every time it is asked for, like the pinned task
/// and stage lists: the boxes and the branches are the repository's own answer
/// about its roadmaps, and a list Verkstead kept would be a second opinion that
/// went wrong the moment somebody ticked a box.
///
/// A Repo that cannot be read contributes nothing rather than failing the list.
/// What this decides is whether to draw a notice, and a git that was briefly
/// busy is no reason to say a roadmap has been abandoned.
async fn abandoned_roadmaps(State(state): State<AppState>) -> HttpResponse {
    let repos = match store::registered_repos(&state.pool).await {
        Ok(repos) => repos,
        Err(error) => {
            tracing::error!(error = ?error, "reading the registered Repos failed");
            return unavailable("The registered repos couldn't be read.");
        }
    };

    // And what places a roadmap of this machine has, which is what bounds the
    // stages each row names: the press starts every ready stage there is a place
    // for, so the row offers every ready stage there is a place for — one of them
    // where stages run in sequence. See [`crate::stages::RoadmapPlaces`].
    let places = crate::stages::RoadmapPlaces::now(state.settings.config().at_once());

    Json(crate::stages::abandoned(&state.pool, repos, places).await).into_response()
}

/// `GET /api/ui/conversations` — the sidebar, in the order the human put it in.
///
/// Three facts ride out on every row beyond what the store holds: whether a
/// session is running on it, whether that session has gone quiet, and whether
/// it is waiting on the human. All three are read here at the moment the list
/// is drawn, and none of them is stored — a running session is a process this
/// server holds, how long it has been silent is a clock on that process, and
/// what is waiting is an `OR` the store computes over rows that move on their
/// own. Which mark they come out as is the viewer's, and the rule there is one
/// line: waiting wins over both of the others.
///
/// **And this is where the cluster's one sidebar is answered**: every member's
/// list, held in this device's memory, merged with the rows below by **Rank**,
/// each row saying which device owns it (ADR-0020, *The opened device relays*)
/// — see [`crate::merging`], which holds the lists and does the merging.
///
/// **Except over the Peer Listener, where it is this device's own rows alone.**
/// The viewer's namespace is one router mounted twice, so a member reading this
/// endpoint would otherwise be handed a merge of merges — and two hubs would
/// each claim the other's rows as their own, every row of the answer carrying a
/// device that means something else on the machine reading it. Which listener
/// this is, is [`OverTheLink`], the same extension the Nudge stream tells the
/// two apart by and for the same kind of reason: a filter over what an answer
/// holds rather than a second route to keep.
///
/// **And `?archived=` is what a hub asks a member's rows with.** *Show archived
/// conversations* is one switch for the whole merged list and it is the opened
/// device's — the human's standing choice about a list, and the list they are
/// looking at is the cluster's — so a member is asked with that position rather
/// than left to filter by its own. Read off this device's own switch where
/// nothing says otherwise, which is every call a browser makes; read off the
/// query where the call came over the link, which is the hub saying where its
/// own switch stands. Nothing here writes the member's row — see
/// [`store::showing_archived`], and [`crate::merging`] on the asking end.
async fn conversations(
    State(state): State<AppState>,
    over_the_link: Option<Extension<OverTheLink>>,
    Query(asked): Query<AskedArchived>,
) -> HttpResponse {
    let showing = match asked.archived.filter(|_| over_the_link.is_some()) {
        Some(asked) => asked,

        None => match store::showing_archived(&state.pool).await {
            Ok(showing) => showing,
            Err(error) => {
                tracing::error!(error = ?error, "reading whether the archived Conversations are shown failed");
                return unavailable("The conversations couldn't be read.");
            }
        },
    };

    let conversations = match store::conversations(&state.pool, showing).await {
        Ok(conversations) => conversations,
        Err(error) => {
            tracing::error!(error = ?error, "reading the Conversations failed");
            return unavailable("The conversations couldn't be read.");
        }
    };

    // Read once for the whole list rather than per row: which Conversations are
    // running is one lock away, and asking it per row would take that lock as
    // many times as there are Conversations for an answer that cannot change
    // between them any more meaningfully than it changes between reads.
    let working = state.sessions.working();

    // And which of those have stopped, which is the other half of what the
    // card's mark says. A second read of the same register rather than one
    // answer: `working` is what the whole sidebar is drawn from and this is a
    // fact about the few rows in it.
    let idling = state.sessions.idle();

    // And which of *those* the rescue is watching sit there: idle long past the
    // grace rather than for the moment between two lines of output, and spoken
    // to about it at least once, which is what says the rescue's own hold-off
    // is over rather than that an idle clock has passed a number. A third read of the one
    // register, for the same reason the second is one — see
    // [`crate::sessions::Sessions::all_parked`].
    let sitting = state.sessions.all_parked();

    // And which of them are stages held before their finish, read once for the
    // whole list for the reason the three above are — one lock rather than one
    // per row, over an answer that cannot meaningfully change between them.
    let held = state.joins.all_waiting();

    // And which have something running in a terminal, which is the register's
    // settled reading rather than one taken now: the turn that writes it is
    // what holds it back until it has read the same thing twice — see
    // [`crate::terminals::Terminals::busy`].
    let terminal_busy = state.terminals.busy();

    let rows: Vec<ConversationEntry> = conversations
        .into_iter()
        .map(|conversation| {
            let working = working.contains(&conversation.id);

            ConversationEntry {
                id: conversation.id,
                branch: conversation.branch,
                branch_named: conversation.branch_named,
                naming: conversation.naming,
                repo: conversation.repo,
                state: row_state(conversation.id, conversation.state),
                working,
                // Idle is a thing a running session is, and the two sets are
                // read a moment apart — so the pair is made consistent here
                // rather than left to the page that draws it.
                idle: working && idling.contains(&conversation.id),
                waiting: conversation.waiting,
                // And the same pairing again for the wrap-up that has got down
                // to its checks: the settle facts came out of the query above,
                // and whether anything is running on it is this register's to
                // say. A fix session working a red check draws as plain
                // Wrapping — waiting is what a wrap-up with nobody in it does.
                waiting_on_checks: conversation.narrowed_to_checks && !working,
                // And the condition one state earlier, which is the run's own
                // register rather than the record: a stage whose tasks are all
                // done and whose finish is held until the chain below it settles
                // — see [`crate::joins`].
                waiting_to_join: held.contains(&conversation.id),
                // And whether one of its terminals has something running in
                // it, which the card's code icon draws (ADR-0025).
                terminal_busy: terminal_busy.contains(&conversation.id),
                // And the rescue's own reading of the session, paired with
                // `working` for the reason `idle` above is: the two reads are a
                // moment apart, and a row saying a session that has gone is
                // sitting there would be the pair contradicting itself.
                //
                // And not where something is waiting on the human, which is the
                // middle third of the rescue's own condition read from the
                // store instead of the register — a session sitting on a Set is
                // waiting for an answer rather than parked, and the disc
                // already says so.
                parked: (working && !conversation.waiting)
                    .then(|| sitting.get(&conversation.id))
                    .flatten()
                    .map(parked),
                // And whether Verkstead has told the human something about it
                // they have not looked at yet, which is the store's alone: it is
                // written down rather than read off anything here, being a fact
                // about the person rather than about the work.
                unseen: conversation.unseen,
                // And where the row sits, which rides out because the device
                // that merges the lists cannot order them without it — see
                // [`ConversationEntry::rank`].
                rank: conversation.rank,
                // And the key it was born under, which is what the merge tells
                // two copies of one piece of work apart by — see
                // [`ConversationEntry::born`].
                born: conversation.born,
                // And whether this copy has been handed on, which is what the
                // merge drops it for. Nothing here does the dropping: a member
                // asked this endpoint over the link gets its own rows as they
                // stand, and the hub is where the cluster's one sidebar is made.
                transferred: conversation.transferred,
                // And whose the row is, which the merge below says: nothing
                // here, because this half of the answer is this device's own
                // work and a row over the link says no device at all.
                device: None,
            }
        })
        .collect();

    // A member asked, so what it gets is this device's own rows exactly as they
    // stand — see this function's own documentation.
    if over_the_link.is_some() {
        return Json(rows).into_response();
    }

    Json(crate::merging::merged(&state, rows).await).into_response()
}

/// Where the caller's own **Show archived conversations** switch stands, where a
/// caller said.
///
/// A hub reading a member's rows for the merged list is the one caller that
/// says: the position is its own switch's, and what it is asking for is that
/// member's list drawn at it. A browser says nothing and is answered at the
/// switch of the device it opened, which is the same fact read off the store.
#[derive(Debug, serde::Deserialize)]
struct AskedArchived {
    /// Absent on every call but a hub's read over the link — see
    /// [`conversations`].
    archived: Option<bool>,
}

/// `POST /api/ui/conversations` — start one against a registered Repo.
async fn start_conversation(
    State(state): State<AppState>,
    Json(new): Json<NewConversation>,
) -> HttpResponse {
    match crate::conversations::start(&state, new.repo_id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "starting a Conversation failed");
            unavailable("The conversation couldn't be started.")
        }
    }
}

/// `PUT /api/ui/conversations/rank` — where the human just dropped one row of
/// the merged sidebar.
///
/// `row` is the Conversation that moved and `below` is the row it now sits
/// directly under, each named by **device and id** because an id alone is not a
/// row on a list merged from the whole cluster; nothing at all is the top of the
/// list. The key between that neighbour's rank and the rank under the gap is
/// minted here rather than in the browser, so the arithmetic exists once and in
/// one language — see [`crate::ranking`], which does the reading, the minting
/// and the writing, and holds two drops apart while it does.
///
/// **This device mints and the owner writes.** The rank carries the Device Id of
/// the row that moved, whoever its neighbours belong to, and it is written
/// through the route below — on a member over the Relay, and on this device by
/// the very function that route's handler calls.
///
/// Refused for a member that could not be told, and for nothing else. A
/// neighbour that has gone since the list was drawn leaves the order where the
/// rest of the list puts it, and an id naming no Conversation writes nothing: a
/// viewer sends what it drew, and by the time it lands a row may have been closed
/// and swept.
///
/// The Nudge is what carries it to the other devices: a row that moved is the
/// one thing every open sidebar has to read again.
async fn rank_dropped_row(
    State(state): State<AppState>,
    Json(moved): Json<DroppedRow>,
) -> HttpResponse {
    match crate::ranking::dropped(&state, moved).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(refusal) => {
            tracing::warn!("a drag was not saved: {}", refusal.saying);
            refused(refusal.status, ApiError::new(refusal.saying))
        }
    }
}

/// `PUT /api/ui/conversations/{id}/rank` — this row's **Rank** is now this.
///
/// The sentence the device that merged the lists says to the device that owns a
/// row it has just minted a key for: the key itself, which means the same thing
/// on every machine in the cluster where *this row, under that one* would not —
/// ids are numbered per device, so a neighbour named to the wrong machine names
/// somebody else's work.
///
/// **Reached two ways and written one way.** A member's row comes here over the
/// Relay, at `/api/ui/members/{device}/conversations/{id}/rank`, and one of this
/// device's own comes through [`crate::ranking::stated`] — which is the function
/// this handler calls, so the local case is not a second way of writing a rank.
///
/// An id naming no Conversation writes nothing and is not a refusal: a viewer
/// sends the list it drew, and by the time a rank lands a row may have been
/// closed and swept.
async fn rank_conversation(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(ranked): Json<NewRank>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return StatusCode::NOT_FOUND.into_response();
    };

    match crate::ranking::stated(&state, id, &ranked.rank).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "ranking a Conversation failed");
            unavailable("The order couldn't be saved.")
        }
    }
}

/// `POST /api/ui/adoptions` — start a Conversation to adopt a roadmap with.
///
/// What clicking a roadmap in the abandoned-roadmaps notice does. It records
/// and opens; nothing about the repository is touched, and nothing is adopted
/// until the human presses Adopt on the page this puts them on.
async fn start_adoption(
    State(state): State<AppState>,
    Json(new): Json<NewAdoption>,
) -> HttpResponse {
    match crate::conversations::start_adopting(
        &state,
        new.repo_id,
        &new.roadmap,
        new.base.as_deref(),
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "starting a Conversation to adopt a roadmap failed");
            unavailable("The conversation couldn't be started.")
        }
    }
}

/// `GET /api/ui/conversations/{id}` — one Conversation with its Timeline.
///
/// The Timeline travels with it rather than being fetched beside it: it is what
/// the middle pane *is*, and a Conversation whose Timeline arrived a moment
/// later would draw an empty pane first every time one is opened.
async fn conversation(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    match conversation_view(&state, &id).await {
        Ok(view) => Json(view).into_response(),
        Err(refusal) => refusal,
    }
}

/// The reading behind that endpoint, as a value rather than as an answer.
///
/// Its own function because a share is the same reading: what a shared file
/// carries is this Conversation put through [`verkstead_render::shared`], and a
/// share composed from a second reading of its own would be a second opinion
/// about what a Conversation is. A refusal comes back already worded, because
/// every one of them is a sentence this endpoint has always said.
pub(crate) async fn conversation_view(
    state: &AppState,
    id: &str,
) -> Result<ConversationView, HttpResponse> {
    // An id that is not a number cannot name a Conversation, so it gets the same
    // answer as one that names none — the id comes out of a URL the human may
    // have typed.
    let Ok(id) = id.parse::<i64>() else {
        return Err(no_such_conversation(id));
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Err(no_such_conversation(&id.to_string())),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "loading a Conversation failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    // Which of this Conversation's output Events is still being written into,
    // which is a question about a process rather than about the record: a
    // restarted server has no sessions, and every Capture it holds is of one
    // that is over.
    //
    // Asked *before* the Timeline it is read against, and the order is the whole
    // of what makes the answer safe. A relay takes itself off this register only
    // once it has flushed the last of what it printed, so a session this says has
    // ended is one whose output is already in the store — and a Timeline read
    // after that is a Timeline with all of it. Read the other way round, a
    // session that finished in between would leave its Event drawn as stopped
    // with the Capture from before it flushed: `0 lines`, nothing printed,
    // nothing running, and a page saying the session never said anything when it
    // had.
    //
    // The other order costs nothing: an Event drawn as running that has just
    // stopped is right again on the next read, a second later.
    let writing = state.sessions.writing(id);

    // And whether that session has stopped printing, which is the other half of
    // what the mark on its row says. Read here beside the register above rather
    // than per Event: there is at most one session running on a Conversation,
    // so the answer cannot differ between the Events it is drawn against.
    let idling = state.sessions.idling(id);

    // And the same register once more for the long silence behind that one: the
    // rescue's reading of a session sitting there without asking, which is what
    // the card draws its condition from — see
    // [`crate::sessions::Sessions::parked`].
    let sitting = state.sessions.parked(id);

    let timeline = match store::timeline(&state.pool, id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Timeline failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    // And the register again, now the Timeline it is read against is in hand.
    // The read above closes the window at a session's end; this one closes the
    // window at its start, which is the same mistake from the other side.
    //
    // A session's Event is opened by [`store::start_capture`] before the
    // register learns of the session writing into it — see
    // [`crate::sessions::Sessions::start`], where the two are a whole launch
    // apart, and on the platform whose boundary is written, minutes of one. A
    // Timeline read in between carries an Event the read above cannot name, and
    // drawing it as stopped is the `0 lines` and nothing this whole ordering
    // exists to prevent: a page saying a session never said anything, about one
    // that has only just started saying it.
    //
    // Which is why the launch itself names the Event as soon as it has one —
    // see [`crate::sessions::Launching::printing_into`], which is what makes
    // [`crate::sessions::Sessions::writing`] answer through that whole stretch
    // rather than only through the moment either side of it. What is left for
    // the two reads below to close is the gap at a session's end and the gap
    // between the launch note going and the register having it.
    //
    // Either read naming it is enough, because both windows are wrong the same
    // way round — a live session drawn as a finished one — and the cost of
    // being wrong the other way is the one already accepted above: an Event
    // drawn as running that has just stopped is right again on the next read.
    let writing_now = state.sessions.writing(id);

    // Whether the Event named is the one a session is printing into, by either
    // reading of the register. What this still does not cover is a session that
    // both started and ended between the two reads, which is a session no
    // reading of the register taken here ever saw.
    let printing_into = |event_id| writing == Some(event_id) || writing_now == Some(event_id);

    // The Pairings are read as rows rather than as ids: what the pane says
    // about a Profile, and whether it can still be run under, is the same
    // reading the Profile list gets.
    let grilling_pairing = match crate::profiles::pairing(state, conversation.grilling_pairing)
        .await
    {
        Ok(pairing) => pairing,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a grilling Pairing failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    let implementation_pairing = match crate::profiles::pairing(
        state,
        conversation.implementation_pairing,
    )
    .await
    {
        Ok(pairing) => pairing,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading an implementation Pairing failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    let review_pairing = match crate::profiles::picked(state, conversation.review_pairing).await {
        Ok(pairing) => pairing,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a review Pairing failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    // What the worktree holds rather than what the record remembers: the
    // backlog, as `.tasks/` stands right now. Read off the filesystem for the
    // reason the worktree's own missing-ness is — the repository owns those
    // files, and a row remembering what they said would be one more thing to be
    // wrong.
    let backlog = crate::tasks::showing(conversation.worktree.clone()).await;

    // And the roadmap this branch is about, read the same way and for the same
    // reason — `docs/roadmaps/` is the repository's too. Which of a repository's
    // roadmaps is this one's is asked of git against the base commit: a
    // repository keeps its finished roadmaps, and a Conversation is about the
    // one its branch has written to. See [`crate::stages`].
    //
    // Where each of its stages *is* is the one thing that does not come off the
    // files: the boxes are one branch's and Verkstead's record of the stage
    // Conversations is the Repo's, so the record is read here — where the pool is
    // — and handed to the reading. A record that would not read leaves the card
    // to its boxes, which is a roadmap drawn the way one nothing knows about is:
    // a page with a card an hour behind is better than a Conversation that will
    // not open.
    let record = match store::stage_standings(&state.pool, conversation.repo.id).await {
        Ok(record) => record,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what a Repo's roadmap stages have got to failed");
            store::StageStandings::default()
        }
    };

    // And the register beside it, which is the other half of where a stage is:
    // which Conversations are stages this server is holding before their finish —
    // see [`crate::joins`]. Read here for the reason the sidebar's own *Waiting to
    // join* label is read where the rows are drawn: the hold is a task of this
    // process rather than anything stored, so the card's word and the label are the
    // one register read at the one moment and cannot disagree about a stage.
    let held = state.joins.all_waiting();

    // And the places, which is the third thing a stage's state comes off and the
    // one that is neither the record nor a register: both limits off Settings as
    // they stand and how many places the server has given away this moment — see
    // [`crate::stages::Places`]. Read here rather than in the reading for the
    // reason the two above are, and read afresh for the reason the look that
    // spends freed places reads them afresh: a limit raised on the settings page
    // is in force at the next draw.
    let places = crate::stages::Places::now(state);

    let roadmaps = crate::stages::showing(
        conversation.worktree.clone(),
        conversation.base_commit.clone(),
        record,
        held,
        places,
    )
    .await;

    // And how each pull request's checks were the last time anything asked, which
    // is the one thing about a pull request that is written down and moves. Read
    // once for the two cards drawn from each of them below, both being the one
    // card in the two places a pull request is drawn.
    //
    // Every pull request rather than the Conversation's own: a suite is a fact
    // about one branch, so a companion's card and each branch of a stack draw
    // their own icon. Which is why it is read as a map by the Event each pull
    // request is — that is what both copies of a card have to hand.
    //
    // Stale on a Conversation nothing is watching any more, the watcher stopping
    // when the wrap-up is over — which is a card an hour behind rather than a
    // card that is wrong: the last thing anybody asked GitHub is the honest
    // thing to draw.
    let checks = match store::rollups(&state.pool, id).await {
        Ok(checks) => checks,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading how a Conversation's pull requests' checks are failed");
            std::collections::HashMap::new()
        }
    };

    // And whether each of them merges, which is the other written-down fact that
    // moves — the checks watcher writes it every poll of a wrap-up, and the sweep
    // after Done goes on writing it until the pull request is merged or closed.
    //
    // Read the same way and keyed the same way, for the same reason.
    //
    // A pull request nothing has asked GitHub about is absent, and so is one
    // GitHub has not worked the answer out for. Both are a card with no mark,
    // which is the same honesty the rollup is drawn with.
    let merges = match store::merges(&state.pool, id).await {
        Ok(merges) => merges,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation's pull requests merge failed");
            std::collections::HashMap::new()
        }
    };

    // What is pinned, in the order the carousel turns through it: the session
    // running now, then every pull request the work ended up on, then the
    // backlog, then the roadmap.
    //
    // The session leads because it is what is happening: while one runs, it is
    // the answer to what this Conversation is doing, and the card carries the
    // reading of what it was launched under that the status button used to say
    // under its status word. The pull request follows it as the one of the rest
    // with anything on it to answer — a review waiting, checks gone red, a merge
    // that stopped — where a backlog and a roadmap are lists read off the
    // worktree with nothing on them to do. The two lists come last in the order
    // the work goes through them: a backlog is this piece of work's own tasks,
    // and a roadmap is the stages around it.
    //
    // Which card fronts when a Conversation is opened is not settled here. That
    // is the viewer's, and this order is what it falls back to where nothing is
    // blocking — see `fronting` in `web/src/workbench/Timeline.tsx`.
    //
    // Every one of them is on the record as well and every one is read off it,
    // for the reason the Brief is: they are already here. The pull requests are
    // read all of them rather than the last one found — a Conversation ends on
    // one pull request per repository it was worked in, and the human wraps up
    // all of them at once. What is not read here is what a PR holds, which is a
    // request of its own; see [`pull_request`].
    //
    // The session is read the other way about: the Event something is printing
    // into, by `printing_into` and so by both reads of the register — the same
    // reading the card on the record is drawn against a few hundred lines down,
    // so a session in its first moment is pinned as running rather than pinned
    // as stopped. It names at most one Event and names nothing at all the rest
    // of the time. A Conversation that has finished would otherwise carry the
    // last run it ever made at the head of its pane for good — a card still
    // saying *running* about a worktree that has been taken away.
    let mut pinned: Vec<verkstead_render::PinnedEvent> = timeline
        .iter()
        .filter(|event| printing_into(event.id))
        .filter_map(|event| match &event.event {
            store::Event::AgentOutput(summary, ran_under) => {
                Some(verkstead_render::agent_output_pinned(session(
                    event.id,
                    event.at.clone(),
                    summary.clone(),
                    ran_under.clone(),
                    true,
                    idling,
                )))
            }
            _ => None,
        })
        .collect();

    pinned.extend(timeline.iter().filter_map(|event| match &event.event {
        store::Event::PullRequest(opened) => Some(verkstead_render::pull_request_event(
            event.id,
            event.at.clone(),
            verkstead_render::PullRequestSummary {
                number: opened.number,
                title: opened.title.clone(),
                url: opened.url.clone(),
                repo: opened.repo.clone(),
                checks: checks.get(&event.id).copied().map(rollup),
                merging: merges.get(&event.id).copied().map(merging),
            },
        )),
        _ => None,
    }));

    // And the two lists behind it. Each goes in two places — pinned here, and on
    // the record at the row that says it landed — and this is the one reading
    // behind both. The rows are stamped where the runner sees the landing; a
    // Conversation from before there were rows to stamp keeps the pinned card
    // alone, which is what it has always had.
    pinned.extend(backlog.clone().map(verkstead_render::task_list_event));

    pinned.extend(
        roadmaps
            .iter()
            .cloned()
            .map(verkstead_render::stage_list_event),
    );

    // Whether the worktree is still on disk, which is a look at the filesystem
    // rather than anything the store knows.
    let worktree = match crate::conversations::worktree(conversation.worktree.clone()).await {
        Ok(worktree) => worktree,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a worktree failed");
            return Err(unavailable("The conversation couldn't be read."));
        }
    };

    // And each companion's, which is the same look at the filesystem: a
    // Conversation with three companions has four checkouts, and every one of
    // them is a directory somebody could have deleted.
    // And who each of them can be done as, which is what says whether one
    // with no Author recorded has one still to pick.
    let config = state.settings.config();
    let mut companions = Vec::new();

    for reading in conversation.companions {
        match companion(reading, config.authors()).await {
            Ok(companion) => companions.push(companion),
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, "reading a companion worktree failed");
                return Err(unavailable("The conversation couldn't be read."));
            }
        }
    }

    // The Brief decides whether the Conversation is ready to grill, so it is
    // read off the Timeline before the Timeline is spent building the view. The
    // newest of them: a Conversation gets one Brief per round, and what a
    // grilling would start from is the round nobody has grilled yet.
    let brief = timeline
        .iter()
        .rev()
        .find_map(|event| match &event.event {
            store::Event::Brief(markdown) => Some(markdown.as_str()),
            _ => None,
        })
        .unwrap_or_default();

    let ready_to_grill = crate::conversations::ready_to_grill(
        conversation.state,
        conversation.process,
        grilling_pairing.as_ref(),
        implementation_pairing.as_ref(),
        &review_pairing,
        brief,
        conversation.target.as_deref(),
    );

    // And whether this Repo is one the missing sccache costs anything — see
    // [`ConversationView::compiles_uncached`]. Whether a switched-on language
    // compiling through sccache detects the Repo is a look at the filesystem,
    // and it is only worth taking where the other two halves already hold: the
    // answer is the same for a repository that builds nothing compiled, and
    // this way the settings file is read only on a server that has something to
    // warn about.
    //
    // A missing sccache rather than uncached compiles, which is the platform
    // arm here: where no session compiles through one at all, nothing is
    // missing and there is nothing for the human to go and do — see
    // [`crate::build_cache::compiles_through_an_sccache`]. That is a standing
    // fact about the machine, and the settings page is where it is said.
    // The switches are the descriptors' — see [`crate::languages`] — because
    // what a session is given is what the descriptors say, and a card warning
    // about a language nobody has switched on would be warning about compiles
    // that never happen.
    let compiles_uncached = !state.sessions.caches_compiles()
        && crate::build_cache::compiles_through_an_sccache(crate::platform::Platform::HERE)
        && crate::build_cache::repo_builds_through_sccache(
            &crate::languages::configured(&state.settings.config()),
            &conversation.repo.path,
        );

    // Which Brief is still being written, where one is. A Brief freezes when its
    // round's grilling starts, so the one open is the newest — and only while the
    // Conversation is drafting. An adopting Conversation's first Brief is nobody
    // here's to write at all: it is the stage brief, and it arrives when the stage
    // is adopted.
    let briefs: Vec<i64> = timeline
        .iter()
        .filter_map(|event| match &event.event {
            store::Event::Brief(_) => Some(event.id),
            _ => None,
        })
        .collect();

    let open_brief = (conversation.state == store::Lifecycle::Draft)
        .then(|| briefs.last().copied())
        .flatten()
        .filter(|open| !(conversation.adopting.is_some() && briefs.first() == Some(open)));

    // And what this Conversation is adopting, where it is adopting anything and
    // has not adopted it yet: the roadmap named and the stage the Adopt press
    // would start, read off the Repo at the base commit rather than out of any
    // row. Only the roadmap's name is stored — see [`crate::stages::adopting`].
    //
    // A worktree is what says the adoption has happened, adoption being what
    // makes one. What follows it is the stage's work and, if the human steers it
    // into a second round when that work is done, a Brief of their own — never
    // the stage brief again.
    let adopting = match conversation.adopting.clone() {
        Some(roadmap) if worktree.is_none() => Some(
            crate::stages::adopting(
                &state.pool,
                conversation.repo.clone(),
                state
                    .github
                    .as_author(conversation.repo.author.as_deref())
                    .credential(),
                conversation.base_commit.clone(),
                roadmap,
                crate::stages::RoadmapPlaces::now(state.settings.config().at_once()),
            )
            .await,
        ),
        _ => None,
    };

    // Whether driving has stopped, however it stopped: the stop says the
    // Conversation is stopped now, and the Notice it points at says what stopped
    // and why. One question about one thing — an account out of window stops a
    // run the same way a session falling over does.
    let stopped = match store::stopped(&state.pool, id).await {
        Ok(stopped) => stopped,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation had stopped failed");
            None
        }
    };

    // And whether there is driving to start again, which is the same kind of
    // fact about the other end of the ladder: the Conversation says it is being
    // worked on and nothing is working on it. Asked of the running server as
    // much as of the record — see [`crate::resume::ready`].
    let ready_to_resume = crate::resume::ready(state, id, conversation.state, stopped.is_some());

    // And whether there is driving to stop, which is the same fact read the
    // other way: a Conversation that says it is being worked on and has not
    // stopped is one the human may pull the brake on. Nothing about the register
    // here — a run between two steps is as much a run to stop as a busy one. See
    // [`crate::stops::ready`].
    let ready_to_stop = crate::stops::ready(conversation.state, stopped.is_some());

    // And whether the press has already been made and is waiting for the step
    // the run is on to finish, which is what takes Stop off the menu: the
    // decision is recorded, and asking for it again is Verkstead asking for one
    // it has. Force stop is drawn on `ready_to_stop` alone, being the escalation
    // from here rather than the same press repeated.
    //
    // A read that fails reads as *not asked*, which is the way round that leaves
    // the press offered: a menu short of a row the human wanted is worse than
    // one carrying a row that answers `Stopping` again.
    let stop_asked = match store::asked_to_stop(&state.pool, id).await {
        Ok(asked) => asked,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a stop was asked for failed");
            false
        }
    };

    // And whether a steer into Implementing would have anything to carry on: a
    // backlog with work left in it, or a roadmap the branch has written. What
    // the form draws the *carrying on* by, the target itself being offered
    // wherever an instruction can be written, which is everywhere. Off the
    // Worktree as it stands, which is where the pinned Events above are read
    // from and for the same reason — the repository owns those files. See
    // [`crate::steering::standing`], which is the rule the submit refuses by,
    // and which reads a Worktree that has gone as *cannot tell* rather than as
    // nothing standing: the steer makes one out of the branch before anything
    // runs in it.
    let ready_to_continue = crate::steering::standing(
        conversation.direction,
        conversation.worktree.clone(),
        conversation.base_commit.clone(),
    )
    .await
    .offerable();

    // The stop the header draws a mark for, which is every stop but the one on a
    // Conversation the human has closed. Closing is them saying the work is over
    // wherever it had got to, so whatever it stopped on stopped being something
    // to come back to — a Conversation they closed themselves is the last place
    // a mark saying *look here* belongs. The stop record itself is untouched: it
    // is history, and the Notice it points at is still on the Timeline.
    let marked = stopped
        .as_ref()
        .filter(|_| conversation.state != store::Lifecycle::Closed);

    // And the mark points at the stop's own Notice, whatever wrote it: a run
    // that has stopped is stopped, and a mark with nowhere to go would be one
    // the human could not act on.
    //
    // Or, where nothing has stopped, at the Notice of a session escalated over:
    // not a stop, but the one thing on the record the human is waiting on the
    // session over. A read that fails reads as none, which leaves the page
    // quiet. See [`crate::rescues`].
    let escalated = match (&marked, conversation.state) {
        (None, lifecycle) if lifecycle != store::Lifecycle::Closed => {
            store::escalated(&state.pool, id).await.unwrap_or_else(|error| {
                tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation was escalated over failed");
                None
            })
        }
        _ => None,
    };
    let blocked_on = marked.map(|stopped| stopped.notice).or(escalated);

    // Which mark it is, decided here so the browser never weighs a stored word:
    // Verkstead's brake and a driver a crash took away are things that happened
    // without the human, so those get the accent badge; their own press gets the
    // quiet label. See [`store::Decision::waits_on_the_human`], which is the
    // same rule the sidebar's own `waiting` is folded by.
    let stopped_by_hand = marked.is_some_and(|stopped| !stopped.decision.waits_on_the_human());

    // With the words about the account coming back beside it, where the stop
    // carries any: the one thing that tells a run stopped by an exhausted window
    // from a run stopped by anything else. Drawn beside Resume rather than acted
    // on — no stop resumes itself, so every one of them waits for the same press.
    let resets = stopped.as_ref().and_then(|stopped| stopped.resets.clone());

    // And the login a signed-out stop's Notice offers: on that Notice alone,
    // only while the stop stands, and only for an account bound here. One
    // bound elsewhere is logged in to on a device it is bound on, and its
    // Notice says which (ADR-0022). A Profile that has gone since offers
    // nothing.
    let log_in = match marked
        .and_then(|stopped| Some((stopped.notice, stopped.signed_out.clone()?)))
    {
        Some((notice, profile)) => match store::load_profile(&state.pool, &profile).await {
            Ok(Some(profile)) if profile.unbound.is_none() => Some((
                notice,
                verkstead_render::NoticeLogIn {
                    agent_type: crate::profiles::agent_type(profile.agent_type()),
                    profile: profile.id,
                    name: profile.name,
                },
            )),
            Ok(_) => None,
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, "reading the Profile a signed-out stop waits on failed");
                None
            }
        },
        None => None,
    };

    // And whether anything about this Conversation is waiting on the human at
    // all, which is the fold the sidebar's own row is drawn by, asked here of
    // this one Conversation — see [`store::waiting`]. The rule is the store's
    // and it is one piece of code, so the row and the page it opens cannot come
    // to disagree about the same Conversation: the head of the Timeline says
    // *waiting on you* exactly where the sidebar draws its disc.
    //
    // A read that fails reads as *not waiting*, the way round that leaves the
    // page quiet: a status word drawn in the accent colour because a query went
    // wrong is Verkstead inventing something for the human to chase.
    let waiting = match store::waiting(&state.pool, id).await {
        Ok(waiting) => waiting,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation waits on the human failed");
            false
        }
    };

    // And whether the wrap-up has narrowed to its checks, which is a label
    // beside the state rather than a state of its own: the review and the
    // comments settled, the checks not. Half of the condition — the other half
    // is that nothing is running in the Worktree, which is `writing` below.
    let narrowed_to_checks = match store::narrowed_to_checks(&state.pool, id).await {
        Ok(narrowed) => narrowed,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a wrap-up was down to its checks failed");
            false
        }
    };

    // And whether the human has put this Conversation away, which is what the
    // actions menu offers Unarchive by. Read here rather than carried by the
    // Conversation the store loaded: it is a fact about the sidebar, and the
    // page is the one other place that has anything to say about it.
    let archived = match store::archived(&state.pool, id).await {
        Ok(archived) => archived,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation was archived failed");
            false
        }
    };

    // And whether the Cleanup has been through it since, which is the other
    // sidecar beside the archivings — read the same way and for the same kind
    // of reason: the page has to be able to say why a session's drill-down is
    // missing.
    //
    // A read that fails reads as *not trimmed*, which is the way round that
    // says nothing rather than the way round that says something untrue: the
    // record is drawn as it always was, and the worst of it is a card that
    // opens on nothing with no word for why.
    let trimmed = match store::trimmed(&state.pool, id).await {
        Ok(trimmed) => trimmed,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading whether a Conversation was trimmed failed");
            false
        }
    };

    // And where the latest share of it was published, where anybody has
    // published one — the link the workbench draws beside the Share row. Read
    // the way the archive mark is: a row beside the Conversation rather than a
    // column on it.
    //
    // Composed through the share viewer here rather than written down that way,
    // which is what makes the row a *drawing* of the record: the store keeps the
    // gist's URL as GitHub gave it, so a share published before there was a
    // viewer links through one now — see [`crate::sharing::link`].
    //
    // A read that fails reads as *never published*, which is a link missing from
    // a page rather than a page that will not draw: the record itself is
    // untouched, and the next publish writes over whatever is there.
    let shared = match store::share(&state.pool, id).await {
        Ok(shared) => shared.map(|shared| verkstead_render::ShareView {
            url: crate::sharing::link(&shared.url),
            gist: shared.url,
            at: shared.at,
        }),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading where a Conversation's share was published failed");
            None
        }
    };

    // And the files the human put on it, which the composer draws as a row of
    // pills under the Brief. Read the way the archive mark is: rows beside the
    // Conversation rather than columns on it.
    //
    // A read that fails reads as *none attached*, which is the way round that
    // draws a page with something missing rather than no page at all: the rows
    // are untouched, and the next read of the Conversation shows them again.
    let attached = match crate::conversations::attached(&state.pool, id).await {
        Ok(attached) => attached,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading the files attached to a Conversation failed");
            Vec::new()
        }
    };

    // And the MCP servers it asked its sessions to be given, which the composer
    // draws as chips in that same row. Read beside the files because it is the
    // same act at the same control — and read with the settings, because what
    // the chip has to say is whether anything is still declared by that name.
    //
    // A read that fails reads as *none attached*, for the reason the files' does:
    // the rows are untouched, and the next read of the Conversation draws them
    // again.
    let servers = match crate::conversations::attached_servers(state, id).await {
        Ok(servers) => servers,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading the MCP servers attached to a Conversation failed");
            Vec::new()
        }
    };

    // And the Skill Packs, chips in that same row for the same reason, read
    // against the plugins loaded here — and none where the read fails.
    let packs = match crate::conversations::attached_packs(state, id).await {
        Ok(packs) => packs,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading the skill packs attached to a Conversation failed");
            Vec::new()
        }
    };

    // And the steer somebody has started on it and not yet decided, which the
    // Timeline draws as its last item and the details pane draws the form of.
    // Read the way the archive mark is: a row beside the Conversation rather
    // than a column on it — and no part of the record, so nothing of it is in
    // the Timeline above.
    //
    // A read that fails reads as *none pending*, which is the way round that
    // draws the record as it always was: the row is untouched and the next read
    // of the Conversation finds the item again. The other way round would be an
    // item drawn over a form that is not there.
    let pending_steer = match store::pending_steer(&state.pool, id).await {
        Ok(pending) => pending.map(|pending| PendingSteerView {
            at: pending.at,
            // Said in the form's own vocabulary rather than the record's, the
            // row being what the form has come to — see
            // [`crate::steering::filled`]. The whole of it, because the pane
            // this Conversation's view opens is prefilled from it: a human who
            // left the form half written finds it as they left it, on whichever
            // device they pick up.
            form: crate::steering::filled(pending.form),
        }),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading the pending steer of a Conversation failed");
            None
        }
    };

    // And the Previews standing on it, which the header's Code icon and the
    // Code pane are drawn from. Rows beside the Conversation rather than on its
    // Timeline — see [`store::standing_previews`].
    //
    // A read that fails reads as *none standing*, for the pending steer's
    // reason: the rows are untouched, and the next read draws them again.
    let previews = match store::standing_previews(&state.pool, id).await {
        Ok(previews) => previews
            .into_iter()
            .map(|preview| {
                verkstead_render::PreviewView::new(
                    preview.title,
                    preview.command,
                    preview.description.as_deref(),
                )
            })
            .collect(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading the previews of a Conversation failed");
            Vec::new()
        }
    };

    // And the accounts the steers on this Timeline were made under, read as
    // rows before any of them is drawn: the pane a steer opens names its
    // Pairing the way the picker does, which wants the Profile as it stands
    // rather than the id the record holds. One hop off the runtime for the lot
    // of them — see [`crate::profiles::keyed`] — because the draw below is not
    // a place anything can be awaited from.
    //
    // A read that fails leaves the steers to draw without their Pairing rather
    // than taking the Conversation down with it: everything else about the
    // record is in hand, and a pane short one line is better than no pane.
    // And what each Set's answer put on the Conversation, read once for the
    // lot of them and drawn as a line under each Set's Event. A read that
    // fails leaves the lines off rather than the Timeline, for the steers'
    // reason below.
    let mut set_added = match crate::answer_additions::on_timeline(state, id).await {
        Ok(added) => added,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what a Set added failed");
            HashMap::new()
        }
    };

    // And which of them carried the session waiting on them on, said at the end
    // of the same line.
    let carried = match store::carried_sets(&state.pool, id).await {
        Ok(carried) => carried,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading which Sets carried a session on failed");
            std::collections::HashSet::new()
        }
    };

    // And which of them Verkstead asked itself, whose cards name it.
    let own = match store::own_set_ids(&state.pool, id).await {
        Ok(own) => own,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading which Sets are Verkstead's own failed");
            std::collections::HashSet::new()
        }
    };

    // And what the locks that said something said, drawn in place of the
    // human's lock's own words.
    let mut lock_lines = match store::lock_lines(&state.pool, id).await {
        Ok(lines) => lines,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what the Sets' locks say failed");
            HashMap::new()
        }
    };

    let steer_pairings = match crate::profiles::keyed(state, steered(&timeline)).await {
        Ok(pairings) => pairings,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what a steer picked failed");
            HashMap::new()
        }
    };

    // One clock for the whole Timeline: every Set on it is aged against the same
    // moment, so two rows written a millisecond apart cannot come back reading as
    // if they were read at different times.
    let now = OffsetDateTime::now_utc();

    let view = ConversationView {
        id: conversation.id,
        repo: crate::repos::entry(conversation.repo, config.authors()),
        process: process(conversation.process),
        branch: conversation.branch,
        branch_named: conversation.branch_named,
        naming: conversation.naming,
        base_commit: conversation.base_commit,
        companions,
        state: lifecycle(conversation.state),
        ready_to_grill,
        compiles_uncached,
        ready_to_resume,
        ready_to_stop,
        stop_asked,
        ready_to_continue,
        adopting,
        target: conversation.target,
        grilling_pairing,
        implementation_pairing,
        review_pairing,
        worktree,
        direction: conversation.direction,
        pinned,
        blocked_on,
        stopped_by_hand,
        waiting,
        // A fix session actively working a red check is a wrap-up getting on
        // with it, so the label is drawn only where nothing is running — the
        // same reading `working` below is.
        waiting_on_checks: narrowed_to_checks && writing.is_none() && writing_now.is_none(),
        // And the condition one state earlier, off the register the run holding
        // the stage put it on — see [`crate::joins`]. No pairing with what is
        // running is wanted here, unlike the label above: the hold stands in
        // front of the launch, so a held stage is one with no session at all.
        waiting_to_join: state.joins.waiting(id),
        // And the other condition, which is the one a running session can be in:
        // idle past the grace with the rescue watching it, said in the same
        // numbers the sidebar row carries — and not while anything is waiting on
        // the human, for the reason the row above gives.
        parked: sitting.filter(|_| !waiting).as_ref().map(parked),
        resets,
        archived,
        trimmed,
        shared,
        attachments: attached,
        mcp_servers: servers,
        skill_packs: packs,
        pending_steer,
        previews,
        // And where the live record is, where this copy is not it: what takes
        // the page off a tombstone and onto the device doing the work — see
        // [`ConversationView::transferred`].
        transferred: conversation.transferred.map(|to| TransferredTo {
            device: to.device,
            id: to.id,
        }),
        // And the machine it is on its way to, by the name the human gave it:
        // what the head of the Timeline says between the press and the move —
        // see [`crate::transfers::transferring`].
        transferring: crate::transfers::transferring(state, id).await,
        // And where its agent may take the work: the device it was drafted on,
        // always, and whichever others the human ticked — see
        // [`crate::transfers::permit`].
        drafted_on: drafted_on(state, id).await,
        permitted: conversation.permitted,
        // The same reading the Events above are drawn against, said as a fact
        // about the Conversation: the Timeline offers Force stop exactly where
        // something is running, and one Event of a session's is not the question
        // — a Conversation whose session has ended is not working, whichever
        // Event it was writing into.
        working: writing.is_some() || writing_now.is_some(),
        // And the register beside it, read raw: what is holding this
        // Conversation as of now, whatever state it is in. The rule about which
        // states ought to have one is `ready_to_resume`'s a few lines up — this
        // is the register itself, which is the half a reader outside the process
        // cannot see any other way.
        driven: state.drivers.registered(id),
        timeline: timeline
            .into_iter()
            // Every kind in, none held back: the record is the whole of what
            // happened, and the one Event that is pinned as well — the pull
            // request, see `pinned` above — is handed over twice rather than
            // moved out of here.
            .map(|event| {
                match event.event {
                    // Rendered on the way out where there is markdown to render —
                    // see [`verkstead_render`]. A move has none: it is one state.
                    store::Event::Brief(markdown) => verkstead_render::brief_event(
                        event.id,
                        event.at,
                        markdown,
                        Some(event.id) != open_brief,
                    ),
                    store::Event::Moved(state) => {
                        verkstead_render::moved_event(event.id, event.at, lifecycle(state))
                    }
                    // The summary and not the Capture: a Timeline is read every
                    // time an open page hears the world moved, and a session's
                    // output is megabytes the middle pane never shows.
                    // With what it ran under beside it, off the record rather
                    // than off the Conversation's Pairing now: a Profile can be
                    // renamed and a Pairing repicked, and what this Event is is
                    // the account of one session that has already happened.
                    store::Event::AgentOutput(summary, ran_under) => {
                        verkstead_render::agent_output_event(session(
                            event.id,
                            event.at,
                            summary,
                            ran_under,
                            printing_into(event.id),
                            idling,
                        ))
                    }
                    // The table of what was asked against what was decided, and no
                    // more: the whole document is what the details pane fetches,
                    // from the endpoint one Set has always been read through.
                    //
                    // The Event's own stamp is what the Liveness verdict is aged
                    // against. It is the Set's creation time — both are written in
                    // the one transaction that puts a Set on a Timeline.
                    store::Event::QuestionSet(asked) => match &asked.set {
                        store::Asked::Set(set) => {
                            let standing = standing(
                                state,
                                asked.set_id,
                                asked.settlement,
                                asked.ask.deferred_shaped(),
                                &event.at,
                                now,
                            );

                            verkstead_render::question_set_event(
                                event.id,
                                event.at,
                                asked.set_id,
                                set,
                                standing,
                                set_added.remove(&asked.set_id).unwrap_or_default(),
                                carried.contains(&asked.set_id),
                                own.contains(&asked.set_id),
                                lock_lines.remove(&asked.set_id),
                            )
                        }
                        // A row of its own rather than an omission: the ask
                        // happened, and a Timeline that quietly left it out
                        // would be this build deciding a decision never
                        // occurred. What it opens is the stored body — see the
                        // Set endpoint above.
                        store::Asked::Unreadable(unreadable) => {
                            verkstead_render::unreadable_set_event(
                                event.id,
                                event.at,
                                asked.set_id,
                                unreadable.why.clone(),
                            )
                        }
                    },
                    // Rendered like the Brief, and inline like it: a document to
                    // read, with nothing of it a details pane would add.
                    store::Event::Handoff(markdown) => {
                        verkstead_render::handoff_event(event.id, event.at, &markdown)
                    }
                    // Rendered the way the handoff is, with who left it and
                    // whether it has been taken back since.
                    store::Event::Memo(markdown, memo) => {
                        TimelineEvent::Memo(memo_card(event.id, event.at, &markdown, memo))
                    }
                    // The subject and the counts, and neither the summary nor
                    // the diff: what the commit said about itself is drawn whole
                    // in the pane the card opens, and the diff is in the
                    // repository for that same pane to fetch.
                    store::Event::Commit(commit) => verkstead_render::commit_event(
                        event.id,
                        event.at,
                        verkstead_render::CommitRecord {
                            sha: commit.sha,
                            subject: commit.subject,
                            files: commit.files,
                            insertions: commit.insertions,
                            deletions: commit.deletions,
                            // Which repository it came out of, where that is not
                            // this Conversation's own. The store decides that,
                            // because it is the store that knows both.
                            repo: commit.repo,
                            // And whether it is the merge a resolution session
                            // left behind, which the sweep read off git when it
                            // described the commit.
                            merge: commit.merge,
                        },
                    ),
                    // A wait a Verkstead of before put on a Timeline, said in
                    // the sentence a stop for a window is said in now — see
                    // [`crate::stopping::out_of_window`]. Nothing writes another
                    // and nothing rewrote these: what changes is that the record
                    // reads as the one kind of stopped thing, drawn as the line
                    // it always carried with nothing to press on it.
                    //
                    // A Notice by the time it is on the wire, which is what a
                    // migrated database needs it to be: an open Pause was read
                    // onto its Conversation as the stop it is, and the Event the
                    // record marks as the one the run stopped at is this one.
                    store::Event::Pause(pause) => verkstead_render::notice_event(
                        event.id,
                        event.at,
                        &crate::stopping::out_of_window(&pause.profile, &pause.said),
                        None,
                    ),
                    // Rendered like the handoff and inline like it, being the
                    // other kind of sentence somebody has to be able to read
                    // back — and the one nobody wrote for a human to press
                    // anything about. What a stop's Notice says is what stopped,
                    // why, and the evidence — see [`crate::stopping`], which writes
                    // the markdown.
                    //
                    // The one Notice that carries a press is a signed-out stop's,
                    // and only while that stop stands — see `log_in` above.
                    store::Event::Notice(markdown) => verkstead_render::notice_event(
                        event.id,
                        event.at,
                        &markdown,
                        log_in
                            .as_ref()
                            .filter(|(notice, _)| *notice == event.id)
                            .map(|(_, press)| press.clone()),
                    ),
                    // And a Manual Task a Verkstead of before set going by hand.
                    // Nothing writes another — a steer into Implementing carries
                    // the instruction now — and nothing rewrote these: the
                    // instruction is what was asked for, and it is drawn as the
                    // line it is with nothing to press on it.
                    store::Event::ManualTask(instruction) => {
                        verkstead_render::manual_task_event(event.id, event.at, &instruction)
                    }
                    // And where the human said the work goes, which is the one
                    // Event that stands beside another: the move it wrote is
                    // right under it, and the pair is the whole record of a
                    // steer — who decided, and what became of it.
                    store::Event::Steer(target, instruction, recorded) => {
                        verkstead_render::steer_event(
                            event.id,
                            event.at,
                            lifecycle(target),
                            instruction.as_deref(),
                            // And the rest of the form that press filled, where
                            // the record has it: the pane this Event opens
                            // draws it back as the form, read-only. A steer
                            // recorded before any of it was kept has none, and
                            // opens on the target and the body alone.
                            recorded.map(|recorded| {
                                steered_form(*recorded, steer_pairings.get(&event.id).cloned())
                            }),
                        )
                    }
                    // And the other press that stands beside a move, which is
                    // its own kind for exactly that reason: a steer into
                    // Wrapping reads the branch again and this one deliberately
                    // does not, so the record says which of them happened.
                    store::Event::ResolveConflicts => {
                        verkstead_render::resolve_conflicts_event(event.id, event.at)
                    }
                    // The one kind that is pinned as well as listed, handed
                    // over twice for the page to draw twice: the sticky block
                    // above the record keeps it in view, and here is the moment
                    // it happened. Both copies are the same card made the same
                    // way — see [`verkstead_render::pull_request_reached`].
                    store::Event::PullRequest(opened) => verkstead_render::pull_request_reached(
                        event.id,
                        event.at,
                        verkstead_render::PullRequestSummary {
                            number: opened.number,
                            title: opened.title,
                            url: opened.url,
                            repo: opened.repo.clone(),
                            checks: checks.get(&event.id).copied().map(rollup),
                            merging: merges.get(&event.id).copied().map(merging),
                        },
                    ),
                    // And the two rows that carry nothing of their own: what is
                    // drawn at them is the live reading above, handed over a
                    // second time. The row says when the branch first carried a
                    // backlog — or a roadmap — and the card at it says what that
                    // list holds now, which is the same card the pinned block is
                    // showing.
                    store::Event::TaskList => {
                        verkstead_render::task_list_reached(event.id, event.at, backlog.clone())
                    }
                    store::Event::StageList => {
                        verkstead_render::stage_list_reached(event.id, event.at, roadmaps.clone())
                    }
                }
            })
            .collect(),
    };

    Ok(view)
}

/// `GET /api/ui/conversations/{id}/share.json` — the record a share carries.
///
/// The same reading the pane is drawn from, curated — see
/// [`verkstead_render::shared`]. Its own endpoint beside the file below because
/// the two are one composition served two ways: this is the payload, and the
/// file is that payload inside the viewer built to travel. Which also makes the
/// curation something the tests can read without a viewer having been built.
async fn share_bundle(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    match shared(&state, &id).await {
        Ok(bundle) => Json(bundle).into_response(),
        Err(refusal) => refusal,
    }
}

/// `GET /api/ui/conversations/{id}/share` — the same record as the one file a
/// colleague opens.
///
/// An attachment rather than a page, because that is what it is for: the human
/// presses Share and gets a file to send. What it is called is the branch and
/// the day — see [`crate::sharing::filename`].
async fn share_file(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let bundle = match shared(&state, &id).await {
        Ok(bundle) => bundle,
        Err(refusal) => return refusal,
    };

    let (name, file) = match document(&bundle) {
        Ok(share) => share,
        Err(why) => return unavailable(&why),
    };

    (
        [
            (CONTENT_TYPE, "text/html; charset=utf-8".to_owned()),
            (
                CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        file,
    )
        .into_response()
}

/// `POST /api/ui/conversations/{id}/share/publish` — the same file, put where a
/// link reaches it.
///
/// The other half of the Share row: one press builds the document the download
/// hands over and publishes it as a secret gist, and what comes back is where it
/// went — see [`crate::publishing`], where the two halves of that are one act.
/// The link is written down on the way past, because it outlives the press: it
/// is what a comment on a pull request is composed from, and what the pane goes
/// on drawing.
///
/// Every refusal is named — see [`SharePublished`]. Two of the three are the
/// token on the settings page, which is where they are fixed, and none of them
/// is an error dump: this is Verkstead's own write to GitHub, and a write that
/// did not happen should say which thing to go and do.
///
/// The publishing itself is [`publishing`], which is where the press below
/// goes too: this row stops at the link, and that one carries it to every pull
/// request the Conversation is on.
async fn publish_share(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let bundle = match shared(&state, &id).await {
        Ok(bundle) => bundle,
        Err(refusal) => return refusal,
    };

    match publishing(&state, &bundle).await {
        Ok(published) => Json(SharePublished::Published {
            share: published.share,
        })
        .into_response(),
        Err(Unpublished::Refused(why)) => Json(why).into_response(),
        Err(Unpublished::Broken(why)) => unavailable(&why),
    }
}

/// `POST /api/ui/conversations/{id}/share/comment` — the whole one-click share:
/// the file, the publish, and a comment on every pull request the Conversation
/// holds.
///
/// One press because it is one intention. The human sharing work with a
/// colleague is not choosing between a gist and a comment — they are handing
/// over the record, and where it goes is wherever the work is being reviewed.
///
/// The act is [`commented`], which the wrap-up's automatic share runs too; this
/// is the id out of the URL turned into a record, and the answer turned into a
/// response.
async fn comment_share(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let bundle = match shared(&state, &id).await {
        Ok(bundle) => bundle,
        Err(refusal) => return refusal,
    };

    match commented(&state, &bundle).await {
        Ok(said) => Json(said).into_response(),
        Err(why) => unavailable(&why),
    }
}

/// The act itself: the share published and the link said on every pull request
/// the Conversation holds.
///
/// Its own function because the press is not the only thing that does it. A
/// wrap-up settling to Done with the switch on hands the record over exactly
/// this way — see [`crate::settling`] — and two spellings of *share to pull
/// request* would be two answers to what the human turned on.
///
/// `bundle` is composed by the caller, because the two of them compose it
/// differently: the press has an id out of a URL that may name no Conversation,
/// and the settle has one it has just moved.
///
/// **The pull requests are read before anything is made.** A Conversation on
/// none has nowhere for this to say anything, and publishing a share nobody
/// would be sent to would leave a gist in somebody's account for nothing. The
/// press is offered only where the record holds one, so the refusal is a page
/// drawn against a Conversation that has since moved.
///
/// **A comment on each rather than an edit of any.** A description is whoever
/// opened the pull request writing about the work; a share is a copy of the
/// record handed to somebody. Sharing again is a fresh snapshot, published
/// afresh and said afresh, and nothing said before is touched — see
/// [`crate::commenting`].
///
/// What could not be reached is named against what worked. The share is up
/// either way, and a human told which pull request missed out can paste the
/// link there themselves.
///
/// The break comes back as a sentence for [`Unpublished::Broken`]'s reason: the
/// press answers with it and the settle writes it into a Notice.
pub(crate) async fn commented(
    state: &AppState,
    bundle: &SharedConversation,
) -> Result<ShareCommented, String> {
    // Off the record rather than out of the URL, exactly as the publish's is:
    // the reading above refused an id that named no Conversation.
    let conversation_id = bundle.conversation.id;

    let pulls = match store::pull_requests(&state.pool, conversation_id).await {
        Ok(pulls) => pulls,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "reading the pull requests to comment a share on failed");
            return Err("This conversation's pull requests couldn't be read.".to_owned());
        }
    };

    if pulls.is_empty() {
        return Ok(ShareCommented::NoPullRequest);
    }

    let published = match publishing(state, bundle).await {
        Ok(published) => published,
        Err(Unpublished::Refused(why)) => return Ok(ShareCommented::NotPublished { why }),
        Err(Unpublished::Broken(why)) => return Err(why),
    };

    // What the comment says: where to read the share, and what is in the file
    // behind that link. Itemized off the bundle rather than off the Conversation
    // — see [`verkstead_render::itemized`] — so that what is listed is what a
    // reader will actually find in it.
    let body = verkstead_render::itemized(
        bundle,
        crate::sharing::titled(&bundle.conversation),
        // The link as the publish composed it, which is the same one the toast
        // and the Share row carry: one press, one address.
        &published.share.url,
    );

    let gh = state.github.clone();
    let token = published.token;

    // One blocking hop for the lot: a `gh` per pull request, and a Conversation
    // ends on one per repository it was worked in.
    let landings =
        tokio::task::spawn_blocking(move || crate::commenting::on_each(&gh, &token, &pulls, &body))
            .await;

    let landings = match landings {
        Ok(landings) => landings,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "commenting a published share on its pull requests failed");
            return Err("The share was published, but couldn't be commented anywhere.".to_owned());
        }
    };

    let mut on = Vec::new();
    let mut missed = Vec::new();

    for landing in landings {
        match landing.landed {
            Ok(url) => on.push(CommentedOn {
                number: landing.number,
                repo: landing.repo,
                url,
            }),
            Err(why) => {
                // Logged as well as answered: the row says which pull request
                // missed out, and whoever is reading the server's own account of
                // the afternoon should find `gh`'s words about it here.
                tracing::warn!(
                    conversation_id,
                    pull_request = landing.number,
                    why,
                    "a published share could not be commented on a pull request",
                );

                missed.push(MissedOut {
                    number: landing.number,
                    repo: landing.repo,
                    why,
                });
            }
        }
    }

    // And the one fact the automatic share is gated on: a share of this
    // Conversation has been commented on its pull requests. Written wherever a
    // comment lands and never unwritten — see [`store::record_share_comment`] —
    // so that a Conversation the human has handed over themselves stays quiet
    // when it settles.
    //
    // On any landing rather than on all of them. What the fact says is that
    // somebody reviewing this work has been sent the record, and a pull request
    // the comment missed is named right here for the human to paste the link on
    // — where saying nothing was left anywhere would have the next settle
    // publish a second gist and comment the ones that already have one.
    //
    // Nothing is refused for: the comments are on GitHub whatever happens here,
    // and a fact that could not be written is a line in the log.
    if !on.is_empty()
        && let Err(error) = store::record_share_comment(&state.pool, conversation_id).await
    {
        tracing::error!(error = ?error, conversation_id, "recording that a share was commented on its pull requests failed");
    }

    Ok(ShareCommented::Commented {
        share: published.share,
        on,
        missed,
    })
}

/// One composed share published: the gist made, the file pushed into it and the
/// gist written down beside the Conversation.
///
/// Its own function because both presses that publish do exactly this — the
/// **Publish** row, which stops here, and the one-click share, which goes on to
/// comment the link. A second copy of it would be a second opinion about what
/// publishing a share is.
///
/// What comes back beside the link is the token it was published as, which is
/// what the comment after it needs. Read on the blocking thread the publish
/// already needed, and read once — a token read a second time could be a
/// different token, and a comment left as somebody other than whoever the gist
/// belongs to would be the two halves of one press disagreeing about who made
/// it. Where the viewer is hosted is read on that same hop and for the same
/// reason, and is spent here: what comes out is the link itself.
async fn publishing(
    state: &AppState,
    bundle: &SharedConversation,
) -> Result<Published, Unpublished> {
    let conversation_id = bundle.conversation.id;

    let (name, file) = document(bundle).map_err(Unpublished::Broken)?;

    // What the gist is called on GitHub's own pages. Readable by whoever holds
    // the link, which is the same people the file is — so it says what the file
    // is rather than pretending there is nothing there.
    let description = format!(
        "A Verkstead conversation: {}",
        crate::sharing::titled(&bundle.conversation)
    );

    let gh = state.github.clone();
    let settings = state.settings.clone();
    let recorded = bundle.conversation.repo.author.clone();

    // One blocking hop for the whole publish: a `gh`, a clone, a commit and a
    // push. Every one of them is a process, and none of them belongs on the
    // runtime's threads.
    let published = tokio::task::spawn_blocking(move || {
        crate::publishing::publish_as(
            &gh,
            &settings,
            recorded.as_deref(),
            &description,
            &name,
            &file,
        )
    })
    .await;

    let (published, token) = match published {
        Ok(published) => published,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "publishing a share failed");
            return Err(Unpublished::Broken(
                "The share couldn't be published.".to_owned(),
            ));
        }
    };

    let url = match published {
        crate::publishing::Publishing::At(url) => url,
        crate::publishing::Publishing::NoToken => {
            return Err(Unpublished::Refused(SharePublished::NoToken));
        }
        crate::publishing::Publishing::NoGistScope => {
            return Err(Unpublished::Refused(SharePublished::NoGistScope));
        }
        crate::publishing::Publishing::Refused(why) => {
            return Err(Unpublished::Refused(SharePublished::Refused { why }));
        }
    };

    // Written down after it is up, and the row is what says when: a share is a
    // snapshot, and the moment on it should be the moment the record was taken
    // rather than a second reading of the clock.
    //
    // The gist's own URL is what is recorded, and the link is composed off it on
    // the way out — here for the toast and the comment, and again in the page
    // that draws the Share row. What is written down is where the file went;
    // where a reader is sent is a fact about the viewer.
    let share = match store::record_share(&state.pool, conversation_id, &url).await {
        Ok(share) => verkstead_render::ShareView {
            url: crate::sharing::link(&share.url),
            gist: share.url,
            at: share.at,
        },
        Err(error) => {
            tracing::error!(error = ?error, conversation_id, "recording where a share was published failed");
            return Err(Unpublished::Broken(
                "The share was published, but couldn't be written down.".to_owned(),
            ));
        }
    };

    Ok(Published {
        share,
        // There is one: a publish with nothing configured refuses above rather
        // than falling back to the host's login.
        token: token.unwrap_or_default(),
    })
}

/// A share that is up: where it is, and what whatever happens next needs.
struct Published {
    /// The link and the moment, as the record now holds them.
    share: verkstead_render::ShareView,

    /// The token it was published as, which is the one a comment about it is
    /// left as.
    token: String,
}

/// And a share that is not: GitHub's own answer, or something the server could
/// not do.
///
/// Two, because they reach the human differently. A refusal is about a token or
/// about GitHub, which is a sentence and a settings page to go to; a break is
/// the server failing at its own end, which the workbench meets as a status
/// code and the wrap-up says on the Timeline.
///
/// Which is why the break is a sentence rather than the response saying it: the
/// press answers with it and the automatic share writes it into a Notice, and
/// there is no reading a response back into words.
#[allow(clippy::large_enum_variant)]
enum Unpublished {
    /// Why the publish did not happen, in the words the workbench reads.
    Refused(SharePublished),

    /// Or what the server could not do about it, in one sentence.
    Broken(String),
}

/// The share of one bundle as the two of them hand it over: what the file is
/// called, and the file.
///
/// Its own function because a download and a publish are one document put in two
/// places. A publish composing its own would be a second build of the same
/// share, and the byte a link points at should be the byte that downloads.
///
/// What it could not do comes back as a sentence rather than as a response: the
/// download and the publish answer with it, and the wrap-up's automatic share
/// puts it on the Timeline. Every one of them is the server failing at its own
/// end, which is why each is worded as a `500` wherever a request is waiting on
/// it.
fn document(bundle: &SharedConversation) -> Result<(String, String), String> {
    // Only reachable in a checkout where the share build was never made — the
    // same `allow_missing` the viewer itself is embedded under, and the same
    // answer: the server runs, and what it cannot do it says.
    let Some(template) = crate::viewer::Shareable::get(crate::viewer::SHARE) else {
        return Err(
            "The share build of the viewer isn't built into this binary. Run pnpm build in web/."
                .to_owned(),
        );
    };

    let Ok(template) = std::str::from_utf8(&template.data) else {
        return Err("The share build of the viewer couldn't be read.".to_owned());
    };

    // And the diagram renderer, on the one kind of share that needs one. It is
    // read here rather than embedded in the document because it is three
    // megabytes: a share of a Conversation nobody drew a picture in carries
    // none of it.
    let mermaid = if crate::sharing::diagrammed(bundle) {
        match crate::viewer::Shareable::get(crate::viewer::MERMAID) {
            Some(built) => match String::from_utf8(built.data.into_owned()) {
                Ok(code) => Some(code),
                Err(_) => return Err("The diagram renderer couldn't be read.".to_owned()),
            },
            // Built by something that is not this build. A share drawn without
            // it is the record with its Diagrams left as the source the agent
            // wrote, which is readable — but a colleague would be reading a
            // page the human never saw, so it is refused instead.
            None => {
                return Err(
                    "The diagram renderer isn't built into this binary. Run pnpm build in web/."
                        .to_owned(),
                );
            }
        }
    } else {
        None
    };

    let Some(file) = crate::sharing::file(template, bundle, mermaid.as_deref()) else {
        return Err("The share build of the viewer has nowhere to put a conversation.".to_owned());
    };

    let name = crate::sharing::filename(
        &bundle.conversation.branch,
        crate::sharing::settled(&bundle.conversation),
        OffsetDateTime::now_utc(),
    );

    Ok((name, file))
}

/// The composition behind both: the Conversation as the pane reads it, put
/// through the curation a share is.
///
/// The clock is read here rather than in either handler, so the file and the
/// payload behind it carry the one moment however they were asked for.
async fn shared(state: &AppState, id: &str) -> Result<SharedConversation, HttpResponse> {
    let view = conversation_view(state, id).await?;

    // And every Set the Timeline holds, rendered as the sheet the workbench
    // fetches when somebody opens one. A share fetches nothing, so what the
    // live viewer asks for a Set at a time has to travel with the record —
    // rendered here, through the endpoint's own reading, so that a shared sheet
    // and a workbench sheet are the same rendering of the same decision.
    //
    // In Timeline order, and only the readable ones: an unreadable Set is a row
    // this build cannot draw a sheet for, and its row does not board a share
    // anyway.
    //
    // With every picture in their Diffs read in as it goes, out of the
    // Worktrees the endpoint would have fetched them from: a share has nothing
    // to fetch with.
    let inlining = shared_worktrees(state, view.id).await?;
    let mut sets = Vec::new();

    for asked in view.timeline.iter().filter_map(question_set) {
        match set_reading(state, asked, Some(inlining.clone())).await? {
            SetReading::Set(view) => sets.push(*view),
            SetReading::Unreadable(_) => {}
        }
    }

    let commits = shared_commits(state, &view).await?;

    let taken = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default();

    Ok(verkstead_render::shared(view, sets, commits, taken))
}

/// What a share's Set sheets read their pictures out of: the repositories the
/// pictures endpoint reads them out of, by the same names — see [`picture`].
async fn shared_worktrees(
    state: &AppState,
    id: i64,
) -> Result<crate::pictures::Inlining, HttpResponse> {
    match store::load_conversation(&state.pool, id).await {
        Ok(conversation) => Ok(crate::pictures::Inlining::of(
            conversation.iter().flat_map(crate::pictures::sources),
        )),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's worktrees for a share failed");
            Err(unavailable("The conversation couldn't be read."))
        }
    }
}

/// The same composition, for a caller with nobody waiting on a response.
///
/// The wrap-up's automatic share has an id it has just settled rather than one
/// out of a URL, so the refusals above are not answers it could give anybody:
/// what it needs to know is whether there is a record to hand over, and `None`
/// is the whole of *no*. The reason is logged here, where every other reading
/// that fails with nobody watching logs its own.
pub(crate) async fn share_of(state: &AppState, conversation_id: i64) -> Option<SharedConversation> {
    match shared(state, &conversation_id.to_string()).await {
        Ok(bundle) => Some(bundle),
        Err(_) => {
            tracing::error!(
                conversation_id,
                "composing the share of a Conversation that has just settled failed",
            );

            None
        }
    }
}

/// And every commit the Timeline holds, rendered as the pane the workbench
/// fetches when somebody opens one.
///
/// The whole of each: the Commit Summary the sweep kept, and the diff read out
/// of git and rendered with its folds and its colours in it. No cap and nothing
/// left out — a share is read the way the workbench is read, and a patch cut
/// off at a size is not the patch the human reviewed.
///
/// Read out of the repository the commit was recorded against rather than the
/// Conversation's own, exactly as [`commit_pane`] does it: a companion's commit
/// is in the companion's repository, and the Conversation's knows nothing about
/// it.
///
/// The reading and the rendering happen off the request thread for the reason
/// one commit's pane does, only more so: this is every commit on a branch, and
/// parsing and colouring that many patches on an async worker would hold up
/// every other request sharing the thread.
async fn shared_commits(
    state: &AppState,
    view: &ConversationView,
) -> Result<Vec<SharedCommit>, HttpResponse> {
    let id = view.id;

    // What has to be asked of the database, gathered first: the blocking half
    // below touches git alone, and a pool is not a thing to reach into from
    // there.
    let mut landed = Vec::new();

    for event in view.timeline.iter().filter_map(committed) {
        let commit = match store::commit(&state.pool, id, event).await {
            Ok(commit) => commit,
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a commit for a share failed");
                return Err(unavailable("The conversation's commits couldn't be read."));
            }
        };

        // The repository it landed in, where the registry still holds one. A
        // commit whose Repo has been taken off it is one nothing can say
        // anything about, which is the same nothing a collected commit is —
        // see [`SharedCommit::held`].
        let repo = match store::commit_repo(&state.pool, id, event).await {
            Ok(repo) => repo,
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading the repository of a commit for a share failed");
                return Err(unavailable("The conversation's commits couldn't be read."));
            }
        };

        if let Some(commit) = commit {
            landed.push((event, repo, commit));
        }
    }

    let rendered = tokio::task::spawn_blocking(move || {
        landed
            .into_iter()
            .map(|(event, repo, commit)| {
                let patch = repo
                    .as_ref()
                    .and_then(|repo| crate::commits::patch(&repo.path, &commit.sha));

                // A picture in the diff is read out of the repository it landed
                // in, and travels in the file — the commit pane's own fetch,
                // done now. A commit's blobs are all stored, so there is no
                // Worktree to stand in for any of them.
                let inlining = repo.as_ref().map(|repo| {
                    crate::pictures::Inlining::of([(
                        repo.name.clone(),
                        crate::pictures::Source {
                            repo: repo.path.clone(),
                            worktree: None,
                        },
                    )])
                });

                verkstead_render::shared_commit(
                    event,
                    commit.summary.as_deref(),
                    patch.as_deref(),
                    repo.as_ref().map(|repo| repo.name.as_str()),
                    inlining
                        .as_ref()
                        .map(|inlining| inlining as &dyn verkstead_render::PictureReader),
                )
            })
            .collect()
    })
    .await;

    rendered.map_err(|error| {
        tracing::error!(error = ?error, conversation_id = id, "rendering the commits of a share failed");
        unavailable("The conversation's commits couldn't be read.")
    })
}

/// Which Set a Timeline Event is about, on the Events that are about one.
fn question_set(event: &TimelineEvent) -> Option<i64> {
    match event {
        TimelineEvent::QuestionSet(asked) => Some(asked.set_id),
        _ => None,
    }
}

/// And which Event a commit landed as, which is what its pane is fetched by.
fn committed(event: &TimelineEvent) -> Option<i64> {
    match event {
        TimelineEvent::Commit(commit) => Some(commit.id),
        _ => None,
    }
}

/// `GET /api/ui/conversations/{id}/capture/{event}` — what one session
/// printed, whole.
///
/// Its own request rather than a field on the Conversation, because of the two
/// sizes involved. A session prints megabytes over an hour and the Timeline is
/// re-read every time an open page hears the world moved; the Capture is read
/// when somebody opens the one Event it belongs to.
///
/// Byte for byte, control sequences and all — what a terminal was sent is what
/// the session said.
async fn capture(
    State(state): State<AppState>,
    Path((id, event)): Path<(String, String)>,
) -> HttpResponse {
    // Two ids out of a URL a human may have typed, and neither of them naming a
    // number cannot name a Capture — the same permissiveness every other id
    // here is read with.
    let (Ok(id), Ok(event)) = (id.parse::<i64>(), event.parse::<i64>()) else {
        return no_such_capture();
    };

    match store::capture(&state.pool, id, event).await {
        Ok(Some(text)) => Json(verkstead_render::Capture { text }).into_response(),
        Ok(None) => no_such_capture(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a Capture failed");
            unavailable("The capture couldn't be read.")
        }
    }
}

/// Where a reading of a Transcript is carrying on from, where it is carrying on
/// from anywhere.
#[derive(Debug, serde::Deserialize)]
struct Resuming {
    /// The cursor the reader's last reading ended at. Absent on the first one,
    /// which is what makes a whole read the default rather than something to
    /// ask for.
    after: Option<String>,
}

/// `GET /api/ui/conversations/{id}/transcript/{event}` — what one session
/// said, as a conversation. With `?after=<cursor>`, only what it has said since
/// that reading stopped.
///
/// Its own request rather than a field on the Conversation, for the Capture's
/// reason and to the same size: this is an hour of talking, and the Timeline is
/// re-read every time an open page hears the world moved.
///
/// And incremental for the same reason one step further on. An open pane
/// re-reads a running session's record on every batch of lines, which is twice
/// a second while it talks — so a reading says where it stopped and the next one
/// begins there, and what crosses the wire is the new turns rather than the hour
/// before them (ADR 0009).
///
/// Every way of failing to carry on ends in the whole record: a cursor that was
/// never written here, one naming a place this Transcript has not reached, and
/// a reader that names none at all. The whole record is always a correct answer
/// to any of them, and a gap in what somebody is reading never is.
///
/// The lines were stored verbatim and are read here, on the way out, which is
/// what keeps the coupling to somebody else's file format to the one crate that
/// has the parsers in it (ADR 0006). An empty Transcript is an ordinary answer
/// and not a failure: it is every session that left no log, and the pane's
/// answer to one is to show the Capture instead.
async fn transcript(
    State(state): State<AppState>,
    Path((id, event)): Path<(String, String)>,
    Query(resuming): Query<Resuming>,
) -> HttpResponse {
    // Read as permissively as every other pair of ids here: neither of them
    // naming a number cannot name a Transcript.
    let (Ok(id), Ok(event)) = (id.parse::<i64>(), event.parse::<i64>()) else {
        return no_such_transcript();
    };

    if let Some(from) = resuming.after.and_then(|at| at.parse::<Cursor>().ok()) {
        match store::transcript_after(&state.pool, id, event, i64::from(from.lines)).await {
            Ok(Some(lines)) => {
                return Json(verkstead_render::transcript_after(from, &lines)).into_response();
            }
            // The cursor names a place this record has not been, or there is no
            // such Transcript at all. Which of the two is settled by reading it
            // whole, below.
            Ok(None) => {}
            Err(error) => {
                tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading the rest of a Transcript failed");
                return unavailable("The transcript couldn't be read.");
            }
        }
    }

    match store::transcript(&state.pool, id, event).await {
        Ok(Some(lines)) => Json(verkstead_render::transcript_view(&lines)).into_response(),
        Ok(None) => no_such_transcript(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a Transcript failed");
            unavailable("The transcript couldn't be read.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/screen/{event}` — how one session looked:
/// the grid its Capture leaves on a terminal.
///
/// The same Event read a third way. The Transcript is what the session said and
/// the Capture is the bytes it sent a terminal; this is the terminal at the
/// other end of them — the grid, with the cursor where the session left it,
/// handed over as the escape sequences that would paint it.
///
/// Replayed here rather than kept, because the Capture is the record and a
/// second copy of the same thing in a different shape is a second thing to keep
/// in step. A session that has ended replays to the screen it last stood on; a
/// live one replays to wherever its Capture has got to.
///
/// The parsing is the server's, which is what makes this the exception to the
/// rule that the browser never parses rather than a hole in it (ADR 0007): what
/// crosses the wire is a repaint to feed a terminal, and the terminal that
/// decided it stays here.
async fn screen(
    State(state): State<AppState>,
    Path((id, event)): Path<(String, String)>,
) -> HttpResponse {
    // Read as permissively as every other pair of ids here: neither of them
    // naming a number cannot name a Screen.
    let (Ok(id), Ok(event)) = (id.parse::<i64>(), event.parse::<i64>()) else {
        return no_such_screen();
    };

    match store::capture(&state.pool, id, event).await {
        Ok(Some(text)) => {
            let replayed = crate::screen::replay(&text);
            let (columns, rows) = replayed.size();

            Json(verkstead_render::Screen {
                repaint: replayed.repaint(),
                columns,
                rows,
            })
            .into_response()
        }
        Ok(None) => no_such_screen(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a Screen failed");
            unavailable("The screen couldn't be read.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/commit/{event}` — one commit's summary and
/// its diff, rendered.
///
/// Its own request rather than a field on the Conversation, exactly as a
/// Capture is: a Timeline is read every time an open page hears the world
/// moved, and a commit is worth reading whole when somebody opens the one Event
/// it belongs to.
///
/// The diff is read out of the repository rather than out of the store. The
/// commit is in git — that is what a commit *is* — and keeping a second copy of
/// every patch would be a database growing with the work rather than with the
/// record of it. The summary is the other way about: the sweep kept it when it
/// recorded the commit, so it comes off the Event beside the line the Timeline
/// draws.
async fn commit_pane(
    State(state): State<AppState>,
    Path((id, event)): Path<(String, String)>,
) -> HttpResponse {
    // Two ids out of a URL a human may have typed, read as permissively as every
    // other id here: neither of them naming a number cannot name a commit.
    let (Ok(id), Ok(event)) = (id.parse::<i64>(), event.parse::<i64>()) else {
        return no_such_commit();
    };

    let commit = match store::commit(&state.pool, id, event).await {
        Ok(Some(commit)) => commit,
        Ok(None) => return no_such_commit(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a commit failed");
            return unavailable("The commit couldn't be read.");
        }
    };

    // Which repository to read it out of, which is the one the commit was
    // recorded against rather than the Conversation's own: a companion's commit
    // is in the companion's repository, and the Conversation's would know
    // nothing about it.
    //
    // A commit whose repository can no longer say anything about it — taken off
    // the registry, moved out from under Verkstead — is the *gone* a collected
    // commit already is, and answers the same way.
    let repo = match store::commit_repo(&state.pool, id, event).await {
        Ok(Some(repo)) => repo,
        Ok(None) => return no_such_commit(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading the repository of a commit failed");
            return unavailable("The commit couldn't be read.");
        }
    };

    // Read and rendered in the one blocking task. Parsing a patch and colouring
    // every line of it is as much work as running the `git` that produced it, and
    // an async worker thread is the wrong place for either: a large diff run
    // inline here would hold up every other request sharing that thread.
    let rendered = tokio::task::spawn_blocking(move || {
        // The repository's name goes in beside the patch, as what a picture in
        // the diff is fetched back out of.
        crate::commits::patch(&repo.path, &commit.sha)
            .as_deref()
            .map(|patch| {
                verkstead_render::commit_pane(
                    commit.summary.as_deref(),
                    patch,
                    Some(&repo.name),
                    None,
                )
            })
    })
    .await;

    let rendered = match rendered {
        Ok(rendered) => rendered,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading a commit's diff failed");
            return unavailable("The commit couldn't be read.");
        }
    };

    // A commit the repository will not say anything about is one that has gone —
    // collected, or on a branch somebody rewrote. There is nothing to draw a pane
    // about, which is what a 404 means everywhere else here.
    let Some(rendered) = rendered else {
        return no_such_commit();
    };

    Json(rendered).into_response()
}

/// `GET /api/ui/conversations/{id}/pictures?repo=<name>&id=<blob>&path=<path>`
/// — the bytes of one picture a diff names.
///
/// `repo` is the name a Diff's block carries — the Conversation's own
/// repository or a read-write companion's — and resolves to that repository as
/// it was registered, with the Worktree the Diff was composed from beside it
/// while there still is one — see [`crate::pictures::sources`]; a name that is
/// neither is refused. Registered rather than checked out, so that a closed
/// Conversation, whose Worktrees are gone, still draws what it committed. `id`
/// is the blob id off the diff's `index` line, whole or abbreviated, and `path`
/// is the file's path in the diff, which is where the Worktree stands in for a
/// blob not yet staged — see [`crate::pictures`].
///
/// **Served as a download, never as a page.** `octet-stream`, `nosniff` and an
/// attachment disposition, the way an attachment's bytes go out, so an SVG
/// navigated to directly is a file saved rather than a document that runs its
/// script. The viewer is what turns the bytes into an `img`.
async fn picture(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(asking): Query<Picturing>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return no_picture_source();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return no_picture_source(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's repositories failed");
            return unavailable("This conversation's repositories couldn't be read.");
        }
    };

    let Some((_, source)) = crate::pictures::sources(&conversation)
        .into_iter()
        .find(|(name, _)| *name == asking.repo)
    else {
        return no_picture_source();
    };

    // Off the runtime: git is a process, and a Worktree file is read and hashed.
    let read = tokio::task::spawn_blocking(move || {
        crate::pictures::read(&source, &asking.id, &asking.path)
    })
    .await;

    let picture = match read {
        Ok(picture) => picture,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a picture failed");
            return unavailable("The picture couldn't be read.");
        }
    };

    match picture {
        crate::pictures::Picture::Found(bytes) => (
            [
                (CONTENT_TYPE, "application/octet-stream"),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (CONTENT_DISPOSITION, "attachment"),
            ],
            bytes,
        )
            .into_response(),
        crate::pictures::Picture::Gone => refused(
            StatusCode::NOT_FOUND,
            ApiError::new("This picture is no longer there."),
        ),
        crate::pictures::Picture::TooLarge => refused(
            StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::new("This picture is larger than 2 MB, so it isn't drawn."),
        ),
        crate::pictures::Picture::Outside => refused(
            StatusCode::FORBIDDEN,
            ApiError::new("That isn't in this repository's worktree."),
        ),
        crate::pictures::Picture::UnderGit => refused(
            StatusCode::FORBIDDEN,
            ApiError::new("Pictures aren't read from inside a repository's .git."),
        ),
    }
}

/// What a picture is asked for by: the repository a Diff's block names, the
/// blob id off its `index` line, and the file's path in the diff.
#[derive(Debug, serde::Deserialize)]
struct Picturing {
    repo: String,
    id: String,
    path: String,
}

/// No repository a Diff of this Conversation could have come out of by the
/// name a picture was asked of — a Conversation that is not there, a read-only
/// companion, or a name it does not carry. One sentence for all of them: there
/// is nowhere to read the picture from either way.
fn no_picture_source() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("No diff in this conversation comes from that repository."),
    )
}

/// `GET /api/ui/conversations/{id}/terminals` — which of the Conversation's
/// terminals are live, and whether anybody is working in each.
///
/// A number and a flag: a terminal is a shell in a Sandbox rather than a
/// record, so there is nothing about one to hand over but which of the
/// Conversation's it is and the one judgement only this side can make about it
/// — see [`crate::terminals`], and [`crate::terminals::busy`] for the flag.
/// What is *on* each of them arrives down its own socket.
///
/// A Conversation this server has never opened one for has none, which is the
/// same empty answer as one whose shells have all exited: the register is memory
/// only, so there is nothing here to be a 404 about.
async fn terminals(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // Read as permissively as every other id here: one that names no number
    // names no Conversation, and no Conversation is holding no terminals.
    let live = match id.parse::<i64>() {
        Ok(id) => state.terminals.live(id),
        Err(_) => Vec::new(),
    };

    Json(verkstead_render::TerminalsView { live }).into_response()
}

/// `POST /api/ui/conversations/{id}/terminals` — open another one.
///
/// A shell started in the Conversation's Sandbox, with its Worktree as the
/// working directory, answered with the number it will answer to for as long as
/// this server holds it.
///
/// Answered once the shell is running rather than once it has printed anything:
/// what the browser is waiting for is a number to attach to, and what the shell
/// says comes down the socket.
///
/// The body is an [`OpenTerminal`]: empty for **New terminal**, and naming a
/// Preview by its title for a press on its row, which opens the terminal for it
/// (ADR-0024). No body at all is read as the empty one.
async fn open_terminal(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(TerminalOpened::NoSuchConversation).into_response();
    };

    let asked = match body.is_empty() {
        true => OpenTerminal::default(),
        false => match serde_json::from_slice::<OpenTerminal>(&body) {
            Ok(asked) => asked,
            Err(error) => {
                return refused(
                    StatusCode::BAD_REQUEST,
                    ApiError::new(format!("The terminal asked for isn't one: {error}")),
                );
            }
        },
    };

    match crate::terminals::open(&state, id, asked.preview.as_deref()).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "opening a terminal failed");
            unavailable("The terminal couldn't be opened.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/files/roots` — the Worktrees Code draws a
/// root apiece for.
///
/// The Conversation's own first, then each companion's in the order the
/// Conversation carries them, a read-only one marked read-only rather than left
/// out — see [`crate::files::roots`], which is where that parts company with
/// the Diff a Set carries.
///
/// A Conversation this server has never checked anything out for has none, and
/// so has one that has been closed. Neither is a 404: the roots are a reading
/// of the record rather than a record of their own, and a tree with no roots in
/// it is a tree.
async fn file_roots(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // Read as permissively as every other id here: one that names no number
    // names no Conversation, and no Conversation has no Worktrees.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileRootsView { roots: Vec::new() }).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileRootsView { roots: Vec::new() }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    Json(FileRootsView {
        roots: crate::files::roots(&conversation),
    })
    .into_response()
}

/// `GET /api/ui/conversations/{id}/files/list` — every root's files, which is
/// what the quick-open palette matches over.
///
/// One ask for the whole Conversation, a list under each root it belongs to:
/// the palette offers every file the human could open, and two roots can hold
/// the same path, so which root a row is in is part of the row (ADR 0019, *The
/// tree*).
///
/// Git's own list rather than a walk — what it tracks, plus what it does not
/// track and does not ignore — and capped per root, a root that was cut short
/// saying so: see [`crate::files::list`]. Read afresh every time the palette
/// opens, a list kept between openings going stale the first time the agent
/// writes anything — and a palette is up for seconds, so nothing follows it the
/// way the tree follows the disk.
///
/// **No refusals.** Nothing here is about a path somebody named, so there is no
/// bound to measure and nothing to say no to: a Conversation with no Worktrees
/// answers with no roots, and a root git will not answer about answers with no
/// files.
async fn file_list(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // Read as permissively as the roots beside it: one that names no number
    // names no Conversation, and no Conversation has no Worktrees to list.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileListsView { roots: Vec::new() }).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileListsView { roots: Vec::new() }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: git is a process, and one per root.
    let read = tokio::task::spawn_blocking(move || {
        crate::files::list(&crate::files::roots(&conversation))
    })
    .await;

    match read {
        Ok(lists) => Json(lists).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "listing a Conversation's files failed");
            unavailable("This conversation's files couldn't be listed.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/files/status` — what git says about every
/// root of the Conversation, folded into the marks the tree draws.
///
/// One ask for the whole Conversation, a reading per root, which is the shape
/// [`file_list`] beside it answers in and for its reason: the tree draws every
/// root at once, and a mark is drawn on a row rather than fetched for one.
///
/// Read again on a `files` Nudge and on a `commit` — the one thing on this wire
/// that two kinds both stand for. A commit made in a terminal beside the tree
/// clears every mark in the Worktree without touching a file, which is exactly
/// what a reading of the *folders* cannot notice (ADR 0019, *The tree*).
///
/// **No refusals**, for [`file_list`]'s reason: nothing here is about a path
/// somebody named, so there is no bound to measure. A Conversation with no
/// Worktrees answers with no roots, and a root git will not answer about answers
/// with no marks — which is a tree of rows drawn unmarked rather than a tree
/// that will not draw.
async fn file_status(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // Read as permissively as the lists beside it: one that names no number
    // names no Conversation, and no Conversation has no Worktrees to mark.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileStatusView { roots: Vec::new() }).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileStatusView { roots: Vec::new() }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: git is a process, and one per root.
    let read = tokio::task::spawn_blocking(move || {
        crate::files::status(&crate::files::roots(&conversation))
    })
    .await;

    match read {
        Ok(status) => Json(status).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's file marks failed");
            unavailable("This conversation's files couldn't be read.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/files/folder?path=<path>` — what one folder
/// of one of those roots holds.
///
/// One folder per request and never a walk, which is the shape the path field's
/// browse answers in and is why the tree asks again for every level somebody
/// expands.
///
/// Every refusal is a named outcome in the body rather than a status, the way
/// registering a Repo refuses: a path outside every root, a path under `.git`,
/// a Worktree that has gone and a folder that has are four different sentences
/// for the human and none of them is a failure to retry — see
/// [`verkstead_render::FolderListing`].
///
/// A path is asked for in full rather than as a root and a path under it. The
/// tree holds the paths the roots endpoint gave it and joins names onto them,
/// so a path is the one thing it has to say — and what bounds the read is the
/// roots either way, which is a reading this server makes rather than anything
/// a request can claim.
async fn folder(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(asking): Query<Browsing>,
) -> HttpResponse {
    // No path at all is a path under no root, which is what an empty one comes
    // to below: a tree asks about folders it was handed, and the roots are the
    // first of those.
    let asked = asking.path.unwrap_or_default();

    // And an id that names no Conversation names no roots, so nothing is under
    // one of them — read as permissively as every other id here.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FolderListing::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        // A Conversation that is not there has no roots, so nothing is under
        // one of them. The same sentence a path off the machine gets, and the
        // same thing is true of it.
        Ok(None) => return Json(FolderListing::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: opening a folder is a read, asking each of its entries
    // what it is is a read, and git is a process.
    let read = tokio::task::spawn_blocking(move || {
        crate::files::folder(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asked),
        )
    })
    .await;

    match read {
        Ok(listing) => Json(listing).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "listing a folder of a Worktree failed");
            unavailable("The folder couldn't be listed.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/files/file?path=<path>` — one file of one of
/// those roots, opened.
///
/// What comes back says which of four kinds of thing it read — text, an image,
/// a binary it will not send, or a file over the size cap — and text carries a
/// version, which is a hash of the bytes and is what a write will name itself
/// as being over (ADR 0019, *Versioned reads, and a stale write is refused*).
///
/// Asked for by path like the folder beside it, and refused in the body the
/// same way: a path outside every root, a path under `.git`, a Worktree that
/// has gone and a file that has are each their own sentence — see
/// [`verkstead_render::FileReading`].
async fn file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(asking): Query<Browsing>,
) -> HttpResponse {
    // No path at all is a path under no root, which is what an empty one comes
    // to below: a tab is opened from a row of the tree, which was handed the
    // path it presses with.
    let asked = asking.path.unwrap_or_default();

    let Ok(id) = id.parse::<i64>() else {
        return Json(FileReading::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        // A Conversation that is not there has no roots, so nothing is under
        // one of them — the folder's answer, and the same thing is true of it.
        Ok(None) => return Json(FileReading::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: a file is opened and read whole.
    let read = tokio::task::spawn_blocking(move || {
        crate::files::read(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asked),
        )
    })
    .await;

    match read {
        Ok(reading) => Json(reading).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a file of a Worktree failed");
            unavailable("The file couldn't be read.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/files/file` — one of them written back.
///
/// The path, the version the read handed over and the text, in the body: a save
/// is a write of *this text, if the file is still the one I read*, and the
/// version is what makes the second half of that sentence true (ADR 0019,
/// *Versioned reads, and a stale write is refused*).
///
/// Refused in the body like the read beside it, and with one refusal of its own:
/// a write over a version that has moved is refused with nothing written and
/// nothing to go on, which is what draws the *Reload* / *Keep mine* bar in
/// front of the human. **And nothing to go on is the point of it** — both
/// presses under that bar read the file afresh through the endpoint beside
/// this one, and a version handed back without the text it belongs to would be
/// half an answer; see [`FileWritten::Stale`], where the asymmetry with
/// [`FileWritten::Written`] is argued. A read-only root refuses before the disk
/// is touched.
///
/// **Not a record**, for the reason nothing else in `files` is: a save is the
/// human's own hand in their own checkout, and what records it is the commit
/// they make afterwards.
async fn write_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(asking): Json<FileWrite>,
) -> HttpResponse {
    // An id that names no Conversation names no roots, so nothing is under one
    // of them — the read's answer, read as permissively.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileWritten::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileWritten::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: a file is hashed and then written.
    let written = tokio::task::spawn_blocking(move || {
        crate::files::write(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asking.path),
            &asking.version,
            &asking.text,
        )
    })
    .await;

    match written {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "writing a file of a Worktree failed");
            unavailable("The file couldn't be written.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/files/file/new` — an empty file made under a
/// folder of one of those roots.
///
/// The path in the body and nothing else: what is being made is a row of the
/// tree, so what the request says is where the row goes (ADR 0019, *The tree*).
/// The file is empty, and the text that goes into it afterwards is a save
/// through the endpoint above.
///
/// Refused in the body like everything else here, and with one refusal of its
/// own: a name already taken. A read-only root refuses on its own account, the
/// tree having drawn neither row under one — see
/// [`verkstead_render::FileMade`].
async fn new_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(asking): Json<FileMaking>,
) -> HttpResponse {
    made(&state, id, asking, crate::files::Making::File).await
}

/// `POST /api/ui/conversations/{id}/files/folder/new` — and a folder made there.
///
/// [`new_file`]'s request and [`new_file`]'s refusals, about the other kind of
/// row: one `create_dir` rather than a file, and nothing opens afterwards, there
/// being nothing in a new folder to open.
async fn new_folder(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(asking): Json<FileMaking>,
) -> HttpResponse {
    made(&state, id, asking, crate::files::Making::Folder).await
}

/// The making itself, whichever of the two was asked for.
///
/// Written once for both, because everything a request does with the record is
/// the same: the roots are this Conversation's checkouts, and the kind of thing
/// being made is the last argument of one call.
async fn made(
    state: &AppState,
    id: String,
    asking: FileMaking,
    making: crate::files::Making,
) -> HttpResponse {
    // An id that names no Conversation names no roots, so nothing is under one
    // of them — the read's answer, read as permissively.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileMade::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileMade::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: a directory is resolved and an entry is made in it.
    let outcome = tokio::task::spawn_blocking(move || {
        crate::files::make(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asking.path),
            making,
        )
    })
    .await;

    match outcome {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "making a file in a Worktree failed");
            unavailable("It couldn't be made.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/files/rename` — whatever is at a path, given
/// a new name in the folder it is already in.
///
/// The path and a *name* in the body, and the name is the whole of the bound:
/// two roots are two repositories, and a rename that crossed them would be a
/// file taken out of one checkout and put in another (ADR 0019, *The tree*). So
/// the viewer has no way to ask for one — the field is drawn over the row, and
/// what is typed into it is joined onto the folder that row is already in.
///
/// Refused in the body like everything else here, with one refusal of its own
/// beyond the making's: a root, which is a Worktree rather than anything in one
/// and has no name here to change. What comes back is where it now is, which is
/// what every open tab of that path follows.
///
/// **Not a record**, for the reason nothing else in `files` is: it is the
/// human's own hand in their own checkout, and what records it is the commit
/// they make afterwards.
async fn rename_path(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(asking): Json<FileRenaming>,
) -> HttpResponse {
    // An id that names no Conversation names no roots, so nothing is under one
    // of them — the read's answer, read as permissively.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileRenamed::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileRenamed::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: a path is resolved and one entry is moved.
    let outcome = tokio::task::spawn_blocking(move || {
        crate::files::rename(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asking.path),
            &asking.name,
        )
    })
    .await;

    match outcome {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "renaming a file of a Worktree failed");
            unavailable("It couldn't be renamed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/files/delete` — whatever is at a path, taken
/// off the disk, a folder with everything under it.
///
/// The path in the body and nothing else, which is [`new_file`]'s request said
/// about something that is there: what is at the end of it is the filesystem's
/// business rather than the request's, so one route takes both kinds the way the
/// rename above does.
///
/// **The confirm is the viewer's, in front of the press** — the card the app
/// puts up for whatever cannot be taken back, the one a busy shell and a dirty
/// tab already raise. So a request arriving here has been asked about, and one
/// confirm covers a folder's whole contents rather than one per file (ADR 0019,
/// *The tree*).
///
/// Refused in the body like everything else here, with the rename's own refusal
/// among them: a root, which is a Worktree rather than anything in one — and a
/// Worktree deleted is the ground taken out from under a session standing in it.
///
/// **Not a record**, for the reason nothing else in `files` is: it is the
/// human's own hand in their own checkout.
async fn delete_path(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(asking): Json<FileDeleting>,
) -> HttpResponse {
    // An id that names no Conversation names no roots, so nothing is under one
    // of them — the read's answer, read as permissively.
    let Ok(id) = id.parse::<i64>() else {
        return Json(FileDeleted::Outside).into_response();
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return Json(FileDeleted::Outside).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Conversation's roots failed");
            return unavailable("This conversation's worktrees couldn't be read.");
        }
    };

    // Off the runtime: a path is resolved, and a tree is walked where what is
    // there is a folder.
    let outcome = tokio::task::spawn_blocking(move || {
        crate::files::delete(
            &crate::files::roots(&conversation),
            std::path::Path::new(&asking.path),
        )
    })
    .await;

    match outcome {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "deleting a file of a Worktree failed");
            unavailable("It couldn't be deleted.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/backlog` — every task document the
/// Conversation's Worktree holds, rendered.
///
/// Its own request rather than a field on the Conversation, exactly as a
/// commit's diff is: a Timeline is read every time an open page hears the world
/// moved, and what the entries *say* is worth reading when somebody opens the
/// card.
///
/// No Event id in the path, unlike the three panes around it. The backlog is a
/// reading of the Worktree rather than a record, so the row that says where it
/// landed fixes a position and names nothing: there is one backlog per
/// Conversation, and this is it.
///
/// A Conversation with no Worktree, no `.tasks/` or nothing readable in it is
/// one there is no pane to draw about, which is a 404 for the reason a commit
/// the repository has lost is one.
async fn backlog(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    // Read as permissively as every other id here: one that names no number
    // names no Conversation.
    let Ok(id) = id.parse::<i64>() else {
        return no_such_backlog();
    };

    let worktree = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation.worktree,
        Ok(None) => return no_such_backlog(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "loading a Conversation failed");
            return unavailable("The backlog couldn't be read.");
        }
    };

    match crate::tasks::documents(worktree).await {
        Some(pane) => Json(pane).into_response(),
        None => no_such_backlog(),
    }
}

/// `GET /api/ui/conversations/{id}/roadmap/{name}` — every stage brief the named
/// roadmap holds, rendered.
///
/// Its own request for the backlog's reason, and read off the Worktree the same
/// way. What is different is the name in the path: a Worktree holds one
/// `.tasks/` and may hold any number of roadmaps, so the card that opens this
/// says which of them it is.
///
/// The name is a directory name off a card the server itself drew, and it is
/// checked against the roadmaps this branch has written to before anything is
/// joined onto a path — see [`crate::stages::documents`].
///
/// A Conversation with no Worktree, no roadmap of that name, or nothing readable
/// in it is one there is no pane to draw about, which is a 404 for the reason
/// the backlog's is.
async fn roadmap(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return no_such_roadmap();
    };

    let (worktree, base, repo_id) = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => (
            conversation.worktree,
            conversation.base_commit,
            conversation.repo.id,
        ),
        Ok(None) => return no_such_roadmap(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "loading a Conversation failed");
            return unavailable("The roadmap couldn't be read.");
        }
    };

    // The same record the card was drawn against, read here for the reason it is
    // read there: where a stage is comes off Verkstead's own rows rather than off
    // the boxes in this branch's `ROADMAP.md`. One that would not read leaves the
    // pane to its boxes, as the card's does. The joins register goes with it, and
    // is read at this moment for the same reason it is read at that one — a pane
    // saying a stage was in progress while the card that opened it said the stage
    // was waiting to join would be two readings of one hold. And the places go
    // with the two of them, read at the same moment for the same reason again.
    let record = match store::stage_standings(&state.pool, repo_id).await {
        Ok(record) => record,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading what a Repo's roadmap stages have got to failed");
            store::StageStandings::default()
        }
    };

    let places = crate::stages::Places::now(&state);

    match crate::stages::documents(
        worktree,
        base,
        name,
        record,
        state.joins.all_waiting(),
        places,
    )
    .await
    {
        Some(pane) => Json(pane).into_response(),
        None => no_such_roadmap(),
    }
}

/// `GET /api/ui/conversations/{id}/pull-request/{event}` — what is on the pull
/// request the finish step opened: its commit list and its comments.
///
/// Its own request rather than a field on the Conversation, as a Capture and
/// a diff are — and more so than either, because reading it is asking GitHub
/// through the host's `gh`. A Timeline that carried this would make an API call
/// every time an open page heard the world moved.
///
/// A `gh` that will not answer is refused with the reason it gave, which is the
/// one thing the human can act on: what the pane then shows is "there is no `gh`
/// on this machine's PATH" rather than a spinner.
///
/// The same question carries back how the checks are, so opening this is also
/// what freshens the rollup the card draws — see [`crate::checks::remember`].
/// The checks watcher keeps that fresh while a wrap-up is running and stops when
/// the wrap-up is over, so on a Conversation carried to Done the pane is the one
/// thing left that asks.
///
/// And whether the pull request merges and where it has got to ride the same
/// answer, so opening the pane freshens those too — whatever state the
/// Conversation is in. See [`crate::merges`], whose sweep is what keeps them
/// fresh between one opening and the next.
async fn pull_request(
    State(state): State<AppState>,
    Path((id, event)): Path<(String, String)>,
) -> HttpResponse {
    // Two ids out of a URL a human may have typed, read as permissively as every
    // other pair here.
    let (Ok(id), Ok(event)) = (id.parse::<i64>(), event.parse::<i64>()) else {
        return no_such_pull_request();
    };

    // Which PR, off the Conversation's own record: the Event says which pull
    // request, and an Event id belonging to another Conversation names nothing
    // here.
    let timeline = match store::timeline(&state.pool, id).await {
        Ok(timeline) => timeline,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading a Timeline failed");
            return unavailable("The pull request couldn't be read.");
        }
    };

    let opened = timeline.into_iter().find_map(|on| match on.event {
        store::Event::PullRequest(opened) if on.id == event => Some(opened),
        _ => None,
    });

    let Some(opened) = opened else {
        return no_such_pull_request();
    };

    // And which repository to ask about it in, which is the repository that pull
    // request was opened in rather than the Conversation's own. A number means
    // something else in another repository, or nothing at all — so a companion's
    // pull request asked about in the work's own repo would come back as
    // somebody else's work or as a 404. See [`store::pull_request_repo`].
    let repo = match store::pull_request_repo(&state.pool, id, event).await {
        Ok(Some(repo)) => repo,
        Ok(None) => return no_such_pull_request(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "reading the repository of a pull request failed");
            return unavailable("The pull request couldn't be read.");
        }
    };

    let gh = state.github.as_author(repo.author.as_deref());
    let number = opened.number;

    let asked = {
        let path = repo.path.clone();

        tokio::task::spawn_blocking(move || crate::github::details(&gh, &path, number)).await
    };

    match asked {
        Ok(Ok(read)) => {
            // Written down before the answer goes out, so a page that redraws
            // the card on the Nudge this sends draws what the pane is about to
            // show it. Against this pull request rather than the Conversation:
            // one repository holds as many as a stack is deep, and each has a
            // suite of its own.
            crate::checks::remember(&state, id, repo.id, number, &read.checks).await;

            // And the two facts about the pull request itself that came back on
            // the same question: whether it merges, and where it has got to. The
            // pane is what freshens both on a Conversation nothing is watching
            // and nothing is sweeping — see [`crate::merges::remember`].
            crate::merges::remember(&state, id, &repo, number, read.landing).await;

            Json(read.pane).into_response()
        }
        // GitHub could not be asked, or would not say. Refused with `gh`'s own
        // reason rather than a bare failure: every one of those reasons is
        // something different for the human to go and do.
        Ok(Err(trouble)) => {
            tracing::warn!(
                conversation_id = id,
                event_id = event,
                why = trouble.why(),
                "a pull request could not be read through the host gh",
            );

            refused(StatusCode::BAD_GATEWAY, ApiError::new(trouble.why()))
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, event_id = event, "asking gh about a pull request failed");
            unavailable("The pull request couldn't be read.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/brief` — save what the human has written.
async fn save_brief(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(edit): Json<BriefEdit>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::BriefSaved::NoSuchConversation).into_response();
    };

    let config = state.settings.config();
    match crate::conversations::save_brief(&state.pool, &config, id, &edit.markdown).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "saving a Brief failed");
            unavailable("The brief couldn't be saved.")
        }
    }
}

/// A Memo as its card on the page, with its title, who left it and out of
/// which session, and whether it has been taken back since.
fn memo_card(
    id: i64,
    at: String,
    markdown: &str,
    memo: store::Memo,
) -> verkstead_render::MemoEvent {
    verkstead_render::memo_card(
        id,
        at,
        memo.title,
        markdown,
        memo.left_by,
        memo.left_in,
        memo.retired
            .map(|retired| verkstead_render::MemoRetirement {
                by: retired.by,
                reason: retired.reason,
                at: retired.at,
            }),
    )
}

/// `POST /api/ui/conversations/{id}/memos/{memo}/retire` — the human takes a
/// Memo back out of every later prompt, from its card (ADR-0023).
///
/// Stamped *you*, with no reason: the press is one press, and asks nothing
/// first because Restore undoes it. One retired already — by a session, or from
/// another device — is left as it stands, retirement and all, which is what was
/// asked for. Answered with the card either way, for the page to redraw from.
async fn retire_memo(
    State(state): State<AppState>,
    Path((id, memo)): Path<(String, String)>,
) -> HttpResponse {
    pressed_memo(&state, &id, &memo, true).await
}

/// `POST /api/ui/conversations/{id}/memos/{memo}/restore` — and puts it back,
/// clearing who retired it and why.
async fn restore_memo(
    State(state): State<AppState>,
    Path((id, memo)): Path<(String, String)>,
) -> HttpResponse {
    pressed_memo(&state, &id, &memo, false).await
}

/// Either press, which differ only in which way the row is written.
async fn pressed_memo(state: &AppState, id: &str, memo: &str, retiring: bool) -> HttpResponse {
    let (Ok(id), Ok(memo)) = (id.parse::<i64>(), memo.parse::<i64>()) else {
        return Json(verkstead_render::MemoPressed::NoSuchMemo).into_response();
    };

    let written = if retiring {
        store::retire_memo(&state.pool, id, memo, "you", None)
            .await
            .map(|retiring| retiring == store::Retiring::Retired)
    } else {
        store::restore_memo(&state.pool, id, memo).await
    };

    let read = match written {
        Ok(changed) => {
            if changed {
                state
                    .nudges
                    .announce(Nudge::Conversation { conversation: id });
            }
            store::memo_of(&state.pool, id, memo).await
        }
        Err(error) => Err(error),
    };

    match read {
        Ok(Some((at, markdown, row))) => Json(verkstead_render::MemoPressed::Memo(memo_card(
            memo, at, &markdown, row,
        )))
        .into_response(),
        Ok(None) => Json(verkstead_render::MemoPressed::NoSuchMemo).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, memo, retiring, "pressing a memo's card failed");
            unavailable(if retiring {
                "the memo could not be retired"
            } else {
                "the memo could not be restored"
            })
        }
    }
}

/// `POST /api/ui/conversations/{id}/attachments/{name}` — put a file on a
/// Conversation for its sessions to read.
///
/// The raw bytes as the body and the file's name as the last path segment,
/// which is what makes it one request per file with nothing to parse. A name
/// carrying a separator arrives here percent-encoded and is decoded back into
/// one, which is exactly the shape [`Attached::NotAName`] is for: the check is
/// made against the name as it would be written, rather than against the path
/// as it was typed.
async fn attach(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Attached::NoSuchConversation).into_response();
    };

    match crate::conversations::attach(&state, id, &name, &body).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, name = %name, "attaching a file failed");
            unavailable("The file couldn't be attached.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/attachments/{attachment}/bytes` — read one
/// back.
///
/// **The one read of an attachment there is**, and what it is for is the compose
/// page moving a saved draft onto another device: the files on a draft are bytes
/// under this device's Data Directory, and a move reads each back off here and
/// puts it on the new Conversation over there through the paperclip's own route
/// (ADR-0020, *Drafting on a device*).
///
/// **Streamed rather than read into memory**, a file here being as much as
/// thirty-two megabytes: the browser is written to as the disk is read, and a
/// member's file relayed through the device the browser opened is carried through
/// the same way — see [`crate::relaying`], which hands a member's answer back as
/// its stream rather than its bytes.
///
/// **Named by what it was stored under**, which is the name on the row rather
/// than the name it was sent as: a name already taken is counted up when the file
/// lands, so `notes-2.md` is what this is called and what a move puts on the far
/// end. In a `Content-Disposition`, so that the same address a browser is pointed
/// at downloads under that name — see [`disposition`], which writes a name that
/// is the human's rather than the server's.
///
/// A pair naming no row is a 404 — and so is a row whose file has gone from the
/// directory, which is nothing a human did: the two are one thing to say, there
/// being no file to read either way.
async fn read_attachment(
    State(state): State<AppState>,
    Path((id, attachment)): Path<(String, String)>,
) -> HttpResponse {
    let (Ok(id), Ok(attachment)) = (id.parse::<i64>(), attachment.parse::<i64>()) else {
        return no_such_attachment();
    };

    let found = match crate::conversations::attached_file(&state, id, attachment).await {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, attachment, "reading an attached file failed");
            return unavailable("The file couldn't be read.");
        }
    };

    let Some((name, path)) = found else {
        return no_such_attachment();
    };

    let file = match tokio::fs::File::open(&path).await {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return no_such_attachment(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, attachment, path = %path.display(), "opening an attached file failed");
            return unavailable("The file couldn't be read.");
        }
    };

    (
        [
            // The bytes as they were written and nothing said about what is in
            // them: what the record keeps is a name and a size, and a type
            // guessed from the name here would be a guess the upload never made.
            (CONTENT_TYPE, "application/octet-stream".to_owned()),
            (CONTENT_DISPOSITION, disposition(&name)),
        ],
        Body::from_stream(ReaderStream::new(file)),
    )
        .into_response()
}

/// How an attached file's name is written into its `Content-Disposition`.
///
/// **Two spellings of the one name, which is what RFC 6266 asks for**: a quoted
/// `filename` for anything that reads only the old form, and a `filename*`
/// carrying the name as it really is. An attachment keeps the human's own base
/// name — see [`crate::attachments::plain`], which refuses a separator, a
/// leading dot and a control character and nothing else — so a name may hold a
/// quote or be written in any script at all. Pasted straight in, the first would
/// end the quoted string early and the second would not be a header value this
/// server could build, which is a 500 over a file that is perfectly fine.
///
/// So the quoted half is ASCII with the two characters that cannot be in one
/// stood in for, and the starred half is the name's own bytes percent-encoded
/// down to the set RFC 8187 allows unescaped. A reader that understands the
/// second prefers it, which every browser of the last decade does.
fn disposition(name: &str) -> String {
    let plain: String = name
        .chars()
        .map(|char| match char {
            '"' | '\\' => '_',
            other if other.is_ascii_graphic() || other == ' ' => other,
            _ => '_',
        })
        .collect();

    let mut encoded = String::new();
    for byte in name.bytes() {
        // The attr-char set: the unreserved characters, and the punctuation RFC
        // 8187 lists beside them. Everything else goes over as its bytes.
        if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }

    format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

/// `POST /api/ui/conversations/{id}/moved` — a draft's work has moved to another
/// device, so say where it went and close it.
///
/// The last request of a move, made once the new Conversation is real and holding
/// everything the far end would take — see [`crate::conversations::moved`], where
/// the notice and the close are one act and in that order.
async fn draft_moved(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(to): Json<ConversationMove>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationClosed::NoSuchConversation).into_response();
    };

    match crate::conversations::moved(&state, id, &to).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "recording where a draft moved to failed");
            unavailable("The move couldn't be recorded.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/attachments/{attachment}/remove` — and take
/// one off again, file and row together.
async fn detach(
    State(state): State<AppState>,
    Path((id, attachment)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AttachmentRemoved::NoSuchConversation).into_response();
    };

    // An id that is not a number names no attachment, which is a file that is
    // not there — and that is what the press asked for. See
    // [`AttachmentRemoved`], which has no *no such attachment* for this reason.
    let Ok(attachment) = attachment.parse::<i64>() else {
        return Json(AttachmentRemoved::Removed).into_response();
    };

    match crate::conversations::detach(&state, id, attachment).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, attachment, "removing an attached file failed");
            unavailable("The file couldn't be removed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/mcp-servers/{name}` — give a Conversation a
/// declared MCP server for its sessions to be launched with.
///
/// The name in the path and no body at all: what a Conversation holds is a
/// reference to a declaration by name, so the name is the whole of the request.
async fn attach_server(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ServerAttached::NoSuchConversation).into_response();
    };

    match crate::conversations::attach_server(&state, id, &name).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, name = %name, "attaching an MCP server failed");
            unavailable("The MCP server couldn't be attached.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/mcp-servers/{name}/remove` — and take one
/// off again.
async fn detach_server(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ServerRemoved::NoSuchConversation).into_response();
    };

    match crate::conversations::detach_server(&state, id, &name).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, name = %name, "removing an MCP server failed");
            unavailable("The MCP server couldn't be removed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/skill-packs/{name}` — give a Conversation
/// an installed Skill Pack for its sessions to be given.
async fn attach_pack(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(PackAttached::NoSuchConversation).into_response();
    };

    match crate::conversations::attach_pack(&state, id, &name).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, name = %name, "attaching a skill pack failed");
            unavailable("The skill pack couldn't be attached.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/skill-packs/{name}/remove` — and take one
/// off again.
async fn detach_pack(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(PackRemoved::NoSuchConversation).into_response();
    };

    match crate::conversations::detach_pack(&state, id, &name).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, name = %name, "removing a skill pack failed");
            unavailable("The skill pack couldn't be removed.")
        }
    }
}

/// `GET /api/ui/skill-packs` — the Skill Packs the Attach menu offers.
async fn skill_packs(State(state): State<AppState>) -> Json<Vec<OfferedPack>> {
    Json(crate::conversations::offered_packs(&state))
}

/// `POST /api/ui/sets/{id}/answers/{label}/attachments/{name}` — put a file on
/// one of a Set's Answers.
///
/// The Brief's upload made from the answer sheet, refused by where the Set
/// stands rather than by where the Brief does — see [`crate::answer_files`].
async fn attach_to_answer(
    State(state): State<AppState>,
    Path((id, label, name)): Path<(String, String, String)>,
    body: axum::body::Bytes,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AnswerAttached::NoSuchSet).into_response();
    };

    match crate::answer_files::attach(&state, id, Some(&label), &name, &body).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, label = %label, name = %name, "putting a file on an Answer failed");
            unavailable("The file couldn't be attached.")
        }
    }
}

/// `POST /api/ui/sets/{id}/attachments/{name}` — put a file on a Set as a
/// whole, at its comment box: the same upload under no Question (ADR-0028).
async fn attach_to_set(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AnswerAttached::NoSuchSet).into_response();
    };

    match crate::answer_files::attach(&state, id, None, &name, &body).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, name = %name, "putting a file on a Question Set failed");
            unavailable("The file couldn't be attached.")
        }
    }
}

/// `POST /api/ui/sets/{id}/attachments/{attachment}/remove` — and take one off
/// again, file and row together.
async fn detach_from_answer(
    State(state): State<AppState>,
    Path((id, attachment)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AnswerAttachmentRemoved::NoSuchSet).into_response();
    };

    // An id that is not a number names no attachment, which is a file that is
    // not there — and that is what the press asked for. See
    // [`AnswerAttachmentRemoved`], which has no *no such attachment* for this
    // reason.
    let Ok(attachment) = attachment.parse::<i64>() else {
        return Json(AnswerAttachmentRemoved::Removed).into_response();
    };

    match crate::answer_files::detach(&state, id, attachment).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, attachment, "removing a file from an Answer failed");
            unavailable("The file couldn't be removed.")
        }
    }
}

/// `POST /api/ui/sets/{id}/additions` — record a pick from one of the sheet's
/// Attach menus on the Set, pending — see [`crate::answer_additions`].
async fn add_to_set(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(picking): Json<Picking>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AdditionMade::NoSuchSet).into_response();
    };

    match crate::answer_additions::add(&state, id, picking.label.as_deref(), &picking.pick).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, "adding to a Question Set failed");
            unavailable("That couldn't be added.")
        }
    }
}

/// `POST /api/ui/sets/{id}/additions/{addition}/remove` — and take one off
/// again.
async fn remove_from_set(
    State(state): State<AppState>,
    Path((id, addition)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(AdditionRemoved::NoSuchSet).into_response();
    };

    // An id that is not a number names nothing, which is the state the × asked
    // for — the way a file's removal reads one.
    let Ok(addition) = addition.parse::<i64>() else {
        return Json(AdditionRemoved::Removed).into_response();
    };

    match crate::answer_additions::remove(&state, id, addition).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, set_id = id, addition, "taking an addition off a Question Set failed");
            unavailable("That couldn't be removed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/repo` — move the work onto another
/// registered Repo.
async fn switch_repo(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<RepoChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(RepoSwitched::NoSuchConversation).into_response();
    };

    match crate::conversations::switch_repo(
        &state.pool,
        &state.settings.config(),
        id,
        choice.repo_id,
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "switching a conversation's repo failed");
            unavailable("The repo couldn't be switched.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/process` — say what kind of work a drafting
/// Conversation is for.
///
/// Every refusal is the server's, as the Repo switch's are: a picker that offers
/// only the Processes whose stage has landed is a courtesy, and this endpoint is
/// reachable without one.
async fn pick_process(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<ProcessChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ProcessPicked::NoSuchConversation).into_response();
    };

    match crate::conversations::pick_process(&state.pool, id, choice.process).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "picking a conversation's Process failed");
            unavailable("The process couldn't be picked.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/branch` — name the branch the work will be
/// done on.
async fn rename_branch(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(rename): Json<BranchRename>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::BranchRenamed::NoSuchConversation).into_response();
    };

    match crate::conversations::rename_branch(&state.pool, id, &rename.branch).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "renaming a branch failed");
            unavailable("The branch couldn't be named.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/target` — name the pull request or branch
/// the work is pointed at, or take the name away.
async fn name_target(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(named): Json<TargetNamed>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(TargetRecorded::NoSuchConversation).into_response();
    };

    match crate::conversations::set_target(&state.pool, id, &named.target).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "naming a conversation's target failed");
            unavailable("The target couldn't be named.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/base` — choose the branch the work comes
/// off, or put the Conversation back on the default-branch rule.
async fn set_base_branch(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<BaseBranchChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::BaseRecorded::NoSuchConversation).into_response();
    };

    match crate::conversations::set_base_branch(&state.pool, id, choice.branch.as_deref()).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "recording a base branch failed");
            unavailable("The base branch couldn't be recorded.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/companions` — work alongside another
/// registered Repo.
async fn add_companion(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(added): Json<NewCompanion>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(CompanionAdded::NoSuchConversation).into_response();
    };

    match crate::conversations::add_companion(
        &state.pool,
        &state.settings.config(),
        id,
        added.repo_id,
    )
    .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "adding a companion repo failed");
            unavailable("The companion repo couldn't be added.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/companions/{repo}/remove` — and stop working
/// alongside one.
///
/// Which Repo is in the path and there is no body at all: the id is the whole of
/// what a removal says.
async fn remove_companion(
    State(state): State<AppState>,
    Path((id, repo)): Path<(String, String)>,
) -> HttpResponse {
    let (Ok(id), Ok(repo)) = (id.parse::<i64>(), repo.parse::<i64>()) else {
        return Json(CompanionRemoved::NoSuchConversation).into_response();
    };

    match crate::conversations::remove_companion(&state.pool, id, repo).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "removing a companion repo failed");
            unavailable("The companion repo couldn't be removed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/companions/{repo}/mode` — how far into one
/// of them the work may reach.
async fn set_companion_mode(
    State(state): State<AppState>,
    Path((id, repo)): Path<(String, String)>,
    Json(choice): Json<CompanionModeChoice>,
) -> HttpResponse {
    let (Ok(id), Ok(repo)) = (id.parse::<i64>(), repo.parse::<i64>()) else {
        return Json(CompanionModeChosen::NoSuchConversation).into_response();
    };

    match crate::conversations::set_companion_mode(&state.pool, id, repo, choice.mode).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "setting a companion's mode failed");
            unavailable("The companion repo's mode couldn't be set.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/companions/{repo}/base` — the branch of the
/// companion's own repository its checkout comes off, or the default-branch
/// rule.
async fn set_companion_base(
    State(state): State<AppState>,
    Path((id, repo)): Path<(String, String)>,
    Json(choice): Json<BaseBranchChoice>,
) -> HttpResponse {
    let (Ok(id), Ok(repo)) = (id.parse::<i64>(), repo.parse::<i64>()) else {
        return Json(CompanionBaseRecorded::NoSuchConversation).into_response();
    };

    match crate::conversations::set_companion_base(&state.pool, id, repo, choice.branch.as_deref())
        .await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "recording a companion's base branch failed");
            unavailable("The companion repo's base branch couldn't be recorded.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/companions/{repo}/branch` — what a
/// read-write companion's branch is called, or nothing at all for mirroring.
async fn rename_companion_branch(
    State(state): State<AppState>,
    Path((id, repo)): Path<(String, String)>,
    Json(rename): Json<BranchRename>,
) -> HttpResponse {
    let (Ok(id), Ok(repo)) = (id.parse::<i64>(), repo.parse::<i64>()) else {
        return Json(CompanionBranchRenamed::NoSuchConversation).into_response();
    };

    match crate::conversations::rename_companion_branch(&state.pool, id, repo, &rename.branch).await
    {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "naming a companion's branch failed");
            unavailable("The companion repo's branch couldn't be named.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/grill` — give a Conversation somewhere to
/// work and set it grilling.
///
/// Every precondition is checked here whatever the page believed a moment ago:
/// `ready_to_grill` is what decides whether the button is offered, and a Profile
/// can be deleted or a base commit lost between the page reading that and the
/// human pressing it.
async fn start_grilling(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(GrillingStarted::NoSuchConversation).into_response();
    };

    match crate::conversations::start_grilling(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "starting a grilling failed");
            unavailable("The grilling couldn't be started.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/adopt` — take a roadmap's next stage and set
/// it working.
///
/// The grilling start's sibling, and checked the same way: the page names the
/// stage it read a moment ago, and a roadmap somebody has ticked, taken or
/// finished since is answered here rather than there.
async fn adopt(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Adopted::NoSuchConversation).into_response();
    };

    match crate::conversations::adopt(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "adopting a roadmap stage failed");
            unavailable("The stage couldn't be started.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/take-up` — put the Conversation on the
/// branch of the pull request it is holding and start wrapping it up.
///
/// The adoption's sibling over the other kind of thing a Draft holds, and
/// checked the same way: what the page named was read off GitHub a moment ago,
/// and a branch somebody has pushed to, taken or checked out since is answered
/// here rather than there.
///
/// **And the one press of the three that takes a body**: a take-up may close the
/// Conversation that had the pull request, and a close takes its Worktree with
/// whatever was left uncommitted in it. So a press that was stopped over that
/// comes back naming what the human is agreeing to lose — and one stopped over a
/// checkout of theirs standing on the branch comes back naming the checkouts they
/// are agreeing to have switched. See [`verkstead_render::Confirming`], which is
/// empty on every press that was not stopped.
async fn take_up(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(confirming): Json<Confirming>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(TakenUp::NoSuchConversation).into_response();
    };

    match crate::conversations::take_up(&state, id, &confirming).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "taking a pull request up failed");
            unavailable("The pull request couldn't be taken up.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/resume` — start driving it again.
///
/// What should be running is recomputed from the state the Conversation is in
/// and what its branch has written, rather than being read off whatever stopped:
/// a stop is answered whenever the human gets to it, and the work moves on in
/// the meantime.
///
/// Answered as soon as the decision is made rather than once the session is up.
/// What Resume starts takes as long as it takes — a grilling relaunch waits for
/// the Worktree, and a wrap-up is five watchers — and the browser is waiting for
/// *whether* it started, which is what the named outcomes say.
async fn resume(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Resumed::NoSuchConversation).into_response();
    };

    match crate::resume::resume(&state, id, crate::resume::Resuming::Pressed).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "starting to drive a Conversation again failed");
            unavailable("The conversation couldn't be resumed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/resolve-conflicts` — send a finished
/// Conversation back to its wrap-up to have its conflict resolved.
///
/// The press on a Done pull request's details pane, offered only while the
/// recorded fact says the branch conflicts. What it starts is the wrap-up's own
/// watchers, which dispatch the resolution session by the rules they always
/// dispatch one under — with the review left settled, so nothing reads the
/// branch again.
///
/// Answered as soon as the move is made rather than once anything is dispatched,
/// as Resume is: the browser is waiting for *whether* the Conversation moved,
/// and what follows the move takes as long as GitHub takes to answer.
async fn resolve_conflicts(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Resolved::NoSuchConversation).into_response();
    };

    match crate::resolving::resolve(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "sending a Conversation back to its wrap-up to resolve a conflict failed");
            unavailable("The conflict couldn't be sent back to the wrap-up.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/stop` — pause after the current task.
///
/// Answered as soon as the decision is made, like Resume: what the browser is
/// waiting for is *whether* the run is stopping, and a session left to reach its
/// own end takes as long as the step takes.
async fn stop(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationStopped::NoSuchConversation).into_response();
    };

    match crate::stops::stop(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "stopping a Conversation failed");
            unavailable("The conversation couldn't be stopped.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/force-stop` — stop now, and end what is
/// running.
async fn force_stop(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationStopped::NoSuchConversation).into_response();
    };

    match crate::stops::force(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "stopping a Conversation where it stood failed");
            unavailable("The conversation couldn't be stopped.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/steer` — stop the drive and open the
/// pending steer.
///
/// The press rather than the move. What comes back says there is a pending
/// steer to go to, and nothing else: a first press and a second are the same
/// navigation, and what was running is the live Conversation's to say — the
/// item may sit open for hours. Cancelling from here leaves the Conversation
/// stopped with Resume on offer, which is what the press is for.
async fn steer(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(SteerOpened::NoSuchConversation).into_response();
    };

    match crate::steering::click(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "stopping a Conversation to steer it failed");
            unavailable("The conversation couldn't be stopped to steer it.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/steer/save` — keep the form as it stands.
///
/// The whole form as the body rather than the field that moved, which is what
/// keeps the row a thing somebody could have been looking at — see
/// [`crate::steering::save`]. Posted on a pause in the typing and on the way
/// out of a field, the way a drafting Brief's saves are, so that the item can
/// be left and come back to from anywhere.
async fn steer_save(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(form): Json<SteerForm>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(SteerSaved::NoSuchConversation).into_response();
    };

    match crate::steering::save(&state, id, &form).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "saving a pending steer failed");
            unavailable("The steer couldn't be saved.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/steer/cancel` — take the pending steer
/// away.
///
/// No body, for the reason the two stops have none: which Conversation it is is
/// the whole of what it says, there being one pending steer per Conversation.
/// Nothing is posted to the Timeline and the stop is left exactly where the
/// press put it — see [`crate::steering::cancel`].
async fn steer_cancel(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(SteerCancelled::NoSuchConversation).into_response();
    };

    match crate::steering::cancel(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "cancelling a steer failed");
            unavailable("The steer couldn't be cancelled.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/steer/submit` — move it where the human
/// said.
///
/// Answered as soon as the move is recorded rather than once anything the target
/// needs is up, the way Resume is: what the browser is waiting for is *whether*
/// it went, and the targets that launch something take as long as a launch
/// takes.
async fn steer_submit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(submission): Json<SteerSubmission>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationSteered::NoSuchConversation).into_response();
    };

    match crate::steering::submit(&state, id, &submission).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "steering a Conversation failed");
            unavailable("The conversation couldn't be steered.")
        }
    }
}

/// `GET /api/ui/conversations/{id}/preflight/{device}` — what that device lacks
/// before this Conversation could be moved onto it.
///
/// **Answered by the device the Conversation is on**, which a browser reaches
/// through the Relay like every other reading of a member's: the Repo match runs
/// on the end that is going to act on the answer, and the registry it is applied
/// to is the *target's*. So the path names two devices — one in the Relay's own
/// prefix, and one here — and they are never the same machine.
///
/// A device that did not answer is not a refusal: it is a finding on the reading,
/// named. See [`crate::preflight`], where that distinction is the whole point.
async fn preflight(
    State(state): State<AppState>,
    Path((id, device)): Path<(String, String)>,
) -> HttpResponse {
    // An id that is not a number cannot name a Conversation, so it gets the same
    // answer as one that names none — the id comes out of a URL.
    let Ok(id) = id.parse::<i64>() else {
        return no_such_conversation(&id);
    };

    let conversation = match store::load_conversation(&state.pool, id).await {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return no_such_conversation(&id.to_string()),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "loading a Conversation to preflight a transfer failed");
            return unavailable("The conversation couldn't be read.");
        }
    };

    match crate::preflight::of(
        state.devices.as_ref(),
        &state.pool,
        &state.settings.config(),
        &conversation,
        &device,
    )
    .await
    {
        Ok(reading) => Json(reading).into_response(),
        Err(refusal) => {
            tracing::warn!("a transfer could not be preflighted: {}", refusal.saying);
            refused(refusal.status, ApiError::new(refusal.saying))
        }
    }
}

/// `POST /api/ui/conversations/{id}/transfer/{device}` — move this Conversation
/// onto that device.
///
/// **Two devices in the path again**, for the reading's reason: the press is
/// answered by the machine holding the work, whichever one the browser opened,
/// and the machine being named is the one it is going to.
///
/// **And the press does not wait for the move.** What it writes down is that the
/// work is going: whatever is running runs to its own end, nothing is started
/// after it, and the move follows. See [`crate::transfers`].
async fn transfer(
    State(state): State<AppState>,
    Path((id, device)): Path<(String, String)>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Transferring::NoSuchConversation).into_response();
    };

    match crate::transfers::transfer(&state, id, &device).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(refusal) => {
            tracing::warn!("a transfer could not be pressed: {}", refusal.saying);
            refused(refusal.status, ApiError::new(refusal.saying))
        }
    }
}

/// `POST /api/ui/conversations/{id}/permitted/{device}` — tick a device under
/// *May be transferred to*: the agent doing this work may move it there.
///
/// Moves nothing. What it writes down is the human's consent, which the agent's
/// own `verkstead transfer` is refused without — see [`crate::transfers::permit`].
async fn permit_device(
    State(state): State<AppState>,
    Path((id, device)): Path<(String, String)>,
) -> HttpResponse {
    permitting(state, id, device, true).await
}

/// `POST /api/ui/conversations/{id}/permitted/{device}/remove` — and untick it.
async fn forbid_device(
    State(state): State<AppState>,
    Path((id, device)): Path<(String, String)>,
) -> HttpResponse {
    permitting(state, id, device, false).await
}

/// Either press, which are one decision with the answer written the other way.
async fn permitting(state: AppState, id: String, device: String, permit: bool) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(Permitting::NoSuchConversation).into_response();
    };

    match crate::transfers::permit(&state, id, &device, permit).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, device = %device, permit, "changing where a Conversation may be moved to failed");
            unavailable("The devices this work may move to couldn't be changed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/close` — stop it wherever it has got to.
///
/// The Nudge is [`crate::conversations::close`]'s own rather than this
/// handler's, unlike the three rows below: what it announces is a Conversation
/// that moved, which is true of the close wherever it is made from, and the
/// row that archives as well announces the list on top of it.
async fn close(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationClosed::NoSuchConversation).into_response();
    };

    match crate::conversations::close(&state, id).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "closing a Conversation failed");
            unavailable("The conversation couldn't be closed.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/close-and-archive` — end it and put it away
/// in one press.
///
/// The menu's two rows joined, because they are one intention often enough: a
/// Conversation the human is finished with is usually one they are finished
/// looking at. Joined on this side rather than in the browser so that a
/// connection dropped between the two cannot leave the pair half made.
///
/// Answered with what became of the close, that being the half that has
/// anything to refuse: archiving a Conversation just closed is either the
/// archiving asked for or one already made, and the browser reads the
/// Conversation back either way. What comes back as a failure names which half
/// it was, because *closed but still on the list* is a different thing to be
/// told than *not closed*.
async fn close_and_archive(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationClosed::NoSuchConversation).into_response();
    };

    let closed = match crate::conversations::close(&state, id).await {
        Ok(outcome) => outcome,
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "closing a Conversation failed");
            return unavailable("The conversation couldn't be closed.");
        }
    };

    // Nothing to put away where there was nothing to close. The other outcomes
    // are both a Conversation that is closed now, which is what archiving wants.
    if closed == ConversationClosed::NoSuchConversation {
        return Json(closed).into_response();
    }

    match store::archive_conversation(&state.pool, id).await {
        // Whichever it says, the Conversation is off the list — and the close is
        // what the browser is told about, as it is for the row that only closes.
        Ok(_) => {
            state.nudges.announce(Nudge::Conversations);
            Json(closed).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "putting a just-closed Conversation away failed");
            unavailable("The conversation was closed, but couldn't be put away.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/archive` — take a closed one off the list.
///
/// Straight to the store rather than through [`crate::conversations`], as the
/// sidebar's order is: there is no worktree to remove and no session to end.
/// Archiving is a fact about the list, and writing it down is the whole of it.
async fn archive(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationArchived::NoSuchConversation).into_response();
    };

    match store::archive_conversation(&state.pool, id).await {
        Ok(outcome) => {
            state.nudges.announce(Nudge::Conversations);
            Json(archived(outcome)).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "archiving a Conversation failed");
            unavailable("The conversation couldn't be archived.")
        }
    }
}

/// The store's word for what became of it, as the wire says it.
fn archived(outcome: store::Archiving) -> ConversationArchived {
    match outcome {
        store::Archiving::Archived => ConversationArchived::Archived,
        store::Archiving::AlreadyArchived => ConversationArchived::AlreadyArchived,
        store::Archiving::NotClosed => ConversationArchived::NotClosed,
        store::Archiving::NoSuchConversation => ConversationArchived::NoSuchConversation,
    }
}

/// `POST /api/ui/conversations/{id}/unarchive` — put it back on the list.
///
/// Archiving's mirror in every way, the store included: one row taken away,
/// and no state to be in the wrong one of. The Nudge is what carries it to the
/// other devices, a Conversation arriving on the list being the one thing every
/// open sidebar has to read again.
async fn unarchive(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(ConversationUnarchived::NoSuchConversation).into_response();
    };

    match store::unarchive_conversation(&state.pool, id).await {
        Ok(outcome) => {
            state.nudges.announce(Nudge::Conversations);
            Json(unarchived(outcome)).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "unarchiving a Conversation failed");
            unavailable("The conversation couldn't be unarchived.")
        }
    }
}

/// And its word for what became of that.
fn unarchived(outcome: store::Unarchiving) -> ConversationUnarchived {
    match outcome {
        store::Unarchiving::Unarchived => ConversationUnarchived::Unarchived,
        store::Unarchiving::NotArchived => ConversationUnarchived::NotArchived,
        store::Unarchiving::NoSuchConversation => ConversationUnarchived::NoSuchConversation,
    }
}

/// `POST /api/ui/conversations/{id}/seen` — the human has looked at this one.
///
/// Takes the unseen mark off, which is the whole of it: the mark is one row or
/// none, and there is nothing to be refused for. An id naming no Conversation
/// clears nothing and says so the same way one that was never marked does —
/// looking at something is not a claim that it is still there.
///
/// The Nudge goes out only where there was a mark to take away. The ordinary
/// case is a Conversation opened for the second time in a session of reading,
/// and every other device re-reading its sidebar because a page was scrolled
/// past would be a cost paid for nothing.
async fn seen(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return StatusCode::NO_CONTENT.into_response();
    };

    match store::see_conversation(&state.pool, id).await {
        Ok(cleared) => {
            if cleared {
                state.nudges.announce(Nudge::Conversations);
            }
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "clearing the unseen mark on a Conversation failed");
            unavailable("The conversation couldn't be marked as seen.")
        }
    }
}

/// `GET /api/ui/conversations/archived` — whether the sidebar is drawing what
/// has been put away, and whether anything has been.
///
/// Two facts about one switch, in one payload: the list above is filtered by
/// the position it is drawn at, so an empty list cannot say whether there is
/// anything behind the switch — and that is what decides whether a page with no
/// sidebar draws the switch at all. Read together so that the page reads once.
///
/// **And whether there is anything archived folds across the cluster**, because
/// the list this switch governs is the merged one: a device with nothing of its
/// own still draws the switch while a member has something behind it, and a
/// switch that hid a member's rows with no way of bringing them back would be
/// the one press the merged list could not undo. Each member's answer is held
/// beside the list held of it, so this costs no dial — see
/// [`crate::merging::anything_archived`].
///
/// **The position itself is this device's own either way.** It is where the
/// human put the switch on the device they opened, and a member is asked with it
/// rather than told to move its own.
///
/// **Over the Peer Listener it is this device's own answer alone**, for the
/// merged list's reason and one of its own: a member folding its own members in
/// would be folding the hub that asked, and the two would read each other round
/// for ever.
async fn showing_archived(
    State(state): State<AppState>,
    over_the_link: Option<Extension<OverTheLink>>,
) -> HttpResponse {
    let showing = match store::showing_archived(&state.pool).await {
        Ok(showing) => showing,
        Err(error) => {
            tracing::error!(error = ?error, "reading whether the archived Conversations are shown failed");
            return unavailable("The setting couldn't be read.");
        }
    };

    let own = match store::any_archived(&state.pool).await {
        Ok(any) => any,
        Err(error) => {
            tracing::error!(error = ?error, "reading whether anything is archived failed");
            return unavailable("The setting couldn't be read.");
        }
    };

    let any = match over_the_link.is_some() {
        true => own,
        false => crate::merging::anything_archived(&state, own).await,
    };

    Json(ShowingArchived { showing, any }).into_response()
}

/// `POST /api/ui/conversations/archived` — and saying that it is, or is not.
///
/// The position the switch has been put in rather than a flip, so two devices
/// pressing at once land on a state one of them asked for rather than on
/// whichever order they arrived in. Refused for nothing, and there is nothing
/// to answer with beyond that it was taken.
///
/// **And every member's held list is read again**, because each of them was
/// asked with the position the switch was in before this press: the lists this
/// device holds are what the merged list is drawn out of, and one fetched under
/// the old position is a member's rows filtered by a choice the human has just
/// changed. Nothing waits on that — the read is a dial per member, and the
/// sidebar re-reads on the Nudge below whether it has landed or not.
async fn show_archived(
    State(state): State<AppState>,
    Json(showing): Json<ShowArchived>,
) -> HttpResponse {
    match store::show_archived(&state.pool, showing.showing).await {
        Ok(()) => {
            crate::merging::afresh(&state);
            state.nudges.announce(Nudge::Conversations);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, "saying whether the archived Conversations are shown failed");
            unavailable("The setting couldn't be saved.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/grilling-pairing` — which account and model
/// the grilling session runs under.
async fn choose_grilling_pairing(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<ProfileChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::ProfileChosen::NoSuchConversation).into_response();
    };

    match crate::profiles::choose_grilling(&state.pool, id, &choice).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "choosing a grilling Pairing failed");
            unavailable("The grilling pairing couldn't be chosen.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/implementation-pairing` — and the one the
/// implementation runs under, which is a separate choice.
async fn choose_implementation_pairing(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<ProfileChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::ProfileChosen::NoSuchConversation).into_response();
    };

    match crate::profiles::choose_implementation(&state.pool, id, &choice).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "choosing an implementation Pairing failed");
            unavailable("The implementation pairing couldn't be chosen.")
        }
    }
}

/// `POST /api/ui/conversations/{id}/review-pairing` — and the one the wrap-up's
/// review runs under, which is a third separate choice: a Pairing, or the row
/// that says there is to be no review at all.
async fn choose_review_pairing(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(choice): Json<RoleChoice>,
) -> HttpResponse {
    let Ok(id) = id.parse::<i64>() else {
        return Json(verkstead_render::ProfileChosen::NoSuchConversation).into_response();
    };

    match crate::profiles::choose_review(&state.pool, id, &choice).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "choosing a review Pairing failed");
            unavailable("The review pairing couldn't be chosen.")
        }
    }
}

/// `GET /api/ui/profiles` — the Agent Profiles, by name, each saying whether its
/// pair is still where it was left.
async fn profiles(State(state): State<AppState>) -> HttpResponse {
    match crate::profiles::listed(&state).await {
        Ok(rows) => Json::<Vec<ProfileEntry>>(rows).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading the Agent Profiles failed");
            unavailable("The agent profiles couldn't be read.")
        }
    }
}

/// `POST /api/ui/models` — the models the account in the body can run, as its
/// harness lists them on this device.
///
/// A POST because what is asked about is an account the form may not have saved
/// yet, typed paths and all. Never a failure: a harness that could not answer is
/// a sentence in [`verkstead_render::ModelsListed::Refused`], and the form goes
/// on with the ids it already has.
async fn models_listed(
    State(state): State<AppState>,
    Json(account): Json<verkstead_render::ProfileAccount>,
) -> HttpResponse {
    Json(crate::models::listed(&state, &account).await).into_response()
}

/// `POST /api/ui/profiles` — take on an account, named by the pair that is
/// mounted for it.
///
/// Every refusal is the server's, as a registration's is: a check the browser
/// made is a courtesy, and this endpoint is reachable without one.
async fn create_profile(
    State(state): State<AppState>,
    Json(edit): Json<ProfileEdit>,
) -> HttpResponse {
    match crate::profiles::create(&state.pool, &edit).await {
        Ok(outcome) => {
            moved_profiles(&state, outcome == verkstead_render::ProfileSaved::Saved);
            Json(outcome).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, "saving an Agent Profile failed");
            unavailable("The agent profile couldn't be saved.")
        }
    }
}

/// `POST /api/ui/profiles/{id}` — rewrite one, whole.
///
/// **A local write on whichever device it is pressed**, every device holding
/// the one record (ADR-0028): what this device saves replicates, and there is
/// no home to put it to. A Profile this device holds no binding of is
/// rewritten as a record alone — see [`crate::profiles::edit`].
async fn edit_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(edit): Json<ProfileEdit>,
) -> HttpResponse {
    match crate::profiles::edit(&state.pool, &id, &edit).await {
        Ok(outcome) => {
            moved_profiles(&state, outcome == verkstead_render::ProfileSaved::Saved);
            Json(outcome).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, profile_id = %id, "rewriting an Agent Profile failed");
            unavailable("The agent profile couldn't be saved.")
        }
    }
}

/// A Profile bound on other devices set up on this one, at the paths sent —
/// see [`crate::profiles::bind`]. Answered as a save is, the paths judged and
/// refused in the same words.
async fn bind_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(account): Json<verkstead_render::ProfileAccount>,
) -> HttpResponse {
    match crate::profiles::bind(&state.pool, &id, &account).await {
        Ok(Some(outcome)) => {
            moved_profiles(&state, outcome == verkstead_render::ProfileSaved::Saved);
            Json(outcome).into_response()
        }
        Ok(None) => refused(
            StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::new("That account is for a different agent than this profile."),
        ),
        Err(error) => {
            tracing::error!(error = ?error, profile_id = %id, "binding an Agent Profile here failed");
            unavailable("The agent profile couldn't be set up on this device.")
        }
    }
}

/// A device opening a Profile's login modal: the login already running for it,
/// or a new one — see [`crate::logins::Logins::opened`].
///
/// Refused for anything but a Claude or an Antigravity CLI Profile bound on this
/// device — see [`crate::sandbox::Sandbox::for_login`].
async fn login_opened(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(opened): Json<verkstead_render::LoginOpened>,
) -> HttpResponse {
    let profile = match store::load_profile(&state.pool, &id).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(error = ?error, profile_id = %id, "reading an Agent Profile failed");
            return unavailable("The agent profile couldn't be read.");
        }
    };

    if !crate::logins::logs_in(profile.agent_type()) {
        return refused(
            StatusCode::CONFLICT,
            ApiError::new(
                "Only a Claude Code or an Antigravity CLI profile can be logged in from here.",
            ),
        );
    }

    if profile.unbound.is_some() {
        return refused(
            StatusCode::CONFLICT,
            ApiError::new("Log in on a device this profile is bound on."),
        );
    }

    let Some(agents) = state.sessions.agents() else {
        return unavailable("This server runs no sessions, so it can't log one in.");
    };

    Json(
        state
            .logins
            .opened(state.clone(), agents, profile, opened.viewer),
    )
    .into_response()
}

/// Where a Profile's login has got to — `null` where none is running.
async fn login_reading(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    Json(state.logins.reading(&id)).into_response()
}

/// The code the login page handed back, for the login waiting on it.
async fn login_coded(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(code): Json<verkstead_render::LoginCode>,
) -> HttpResponse {
    match state.logins.coded(&id, &code.code) {
        Ok(reading) => {
            state.nudges.announce_here(Nudge::Login {
                profile: id.clone(),
            });
            Json(reading).into_response()
        }
        Err(crate::logins::Refusal::NotRunning) => refused(
            StatusCode::CONFLICT,
            ApiError::new("This login is no longer running. Open it again."),
        ),
        Err(crate::logins::Refusal::NotWaiting) => refused(
            StatusCode::CONFLICT,
            ApiError::new("This login isn't waiting for a code."),
        ),
    }
}

/// A device closing a Profile's login modal — see
/// [`crate::logins::Logins::closed`].
async fn login_closed(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(closed): Json<verkstead_render::LoginClosed>,
) -> HttpResponse {
    state.logins.closed(&id, &closed.viewer);

    StatusCode::NO_CONTENT.into_response()
}

/// `POST /api/ui/profiles/{id}/delete` — remove one, whoever had chosen it.
///
/// **A deletion stamp on the record**, on whichever device it is pressed: it
/// replicates, and every device that pulls it nulls the Pairings that named
/// it, so a Conversation on another device that had picked it is left with an
/// empty picker, exactly as a removal pressed there leaves one.
async fn delete_profile(State(state): State<AppState>, Path(id): Path<String>) -> HttpResponse {
    match crate::profiles::remove(&state.pool, &id).await {
        Ok(outcome) => {
            moved_profiles(&state, outcome == verkstead_render::ProfileDeleted::Removed);
            Json(outcome).into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, profile_id = %id, "removing an Agent Profile failed");
            unavailable("The agent profile couldn't be removed.")
        }
    }
}

/// Say that the Agent Profiles moved, where the press that just answered moved
/// them.
///
/// **This is what a member watches.** Every device in a cluster holds the one
/// table of Profile records and pulls a member's off the news that member
/// sends (ADR-0028) — so a save, a rewrite or a removal pressed here is what
/// tells the rest of the cluster to pull this device's records again. See
/// [`crate::replicating`], which is the other end of it.
///
/// Ordinary news rather than [`crate::nudge::Nudges::announce_here`]: this is
/// about the accounts this device holds, which is precisely what a member has a
/// use for. The browser that pressed reads its own change back either way, which
/// is why nothing announced this while a device was alone.
///
/// Nothing at all where the press was refused: a name that was taken is a list
/// exactly as it was, and a page told to re-read it would read the same rows.
fn moved_profiles(state: &AppState, moved: bool) {
    if moved {
        state.nudges.announce(Nudge::Profiles);
    }
}

/// A stored companion as the viewer receives it: the Repo in the shape every
/// other Repo crosses this wire in, the three facts about how the work will use
/// it, and where it was checked out once it has been.
///
/// The checkout is read off the filesystem the Conversation's own is —
/// [`crate::conversations::worktree`] — because whether a directory is still
/// there is not something a database knows, and a companion deleted by hand
/// should read as a Conversation with a problem rather than as an obscure
/// failure from whatever next works in it.
pub(crate) async fn companion(
    companion: store::Companion,
    authors: &[crate::settings::Author],
) -> Result<CompanionView, anyhow::Error> {
    let worktree = crate::conversations::worktree(companion.worktree).await?;

    Ok(CompanionView {
        repo: crate::repos::entry(companion.repo, authors),
        mode: crate::steering::reaching(companion.mode),
        base_ref: companion.base_ref,
        branch: companion.branch,
        worktree,
        base_commit: companion.base_commit,
    })
}

/// And how a pull request's checks are, the same way: the store's word for a
/// whole suite, as the card that draws an icon of it receives it.
fn rollup(checks: store::Rollup) -> CheckRollup {
    match checks {
        store::Rollup::Passed => CheckRollup::Passed,
        store::Rollup::Running => CheckRollup::Running,
        store::Rollup::Failed => CheckRollup::Failed,
    }
}

/// And whether a pull request merges, the same way: the store's two words as the
/// card that draws a mark off one of them receives them.
///
/// No third word either side, because *not known* is neither: what GitHub has
/// not worked out is no row in the store and no reading on the wire.
fn merging(merges: store::Merging) -> Merging {
    match merges {
        store::Merging::Cleanly => Merging::Cleanly,
        store::Merging::Conflicting => Merging::Conflicting,
    }
}

/// The device a Conversation was drafted on, off its birth key — which is
/// always permitted as somewhere its agent may take the work.
///
/// A read that fails reads as *not known*, which draws no row for it rather
/// than taking the pane down: the ticks beside it are still the human's.
async fn drafted_on(state: &AppState, id: i64) -> Option<String> {
    match store::birth(&state.pool, id).await {
        Ok(born) => born.map(|born| born.device),
        Err(error) => {
            tracing::error!(error = ?error, conversation_id = id, "reading where a Conversation was drafted failed");
            None
        }
    }
}

/// Which Profile each steer on a Timeline picked, by the Event it was recorded
/// on.
///
/// The one thing about a steer's record that is not the record's to answer: the
/// pane names its Pairing the way the picker does, and what the picker reads is
/// the account as it stands. Gathered before the Timeline is drawn because the
/// draw is not somewhere anything can be awaited from — see
/// [`crate::profiles::keyed`], which reads the lot of them in one hop.
///
/// A steer that picked nothing and one whose Profile has been removed are both
/// absent here, and the two are told apart by the record rather than by this:
/// what it says is *removed since*, which is [`store::RecordedPairing`]'s to
/// say.
fn steered(timeline: &[store::TimelineEvent]) -> Vec<(i64, store::Pairing)> {
    timeline
        .iter()
        .filter_map(|event| match &event.event {
            store::Event::Steer(_, _, Some(recorded)) => match &recorded.pairing {
                store::RecordedPairing::Under(pairing) => Some((event.id, pairing.clone())),
                store::RecordedPairing::Nothing | store::RecordedPairing::Removed => None,
            },
            _ => None,
        })
        .collect()
}

/// One steer's record as the pane that draws it takes it: the form the human
/// filled, frozen.
///
/// The Pairing arrives beside the record rather than inside it, for the reason
/// [`steered`] gives: reading a Profile as a row is a look at the filesystem,
/// and the Timeline is drawn without awaiting anything. A record that says a
/// Pairing was picked and has no row here is a Profile removed since, which is
/// what the pane says in place of naming it.
fn steered_form(
    recorded: store::SteerRecord,
    pairing: Option<PairingView>,
) -> verkstead_render::SteerRecordView {
    verkstead_render::SteerRecordView {
        digest: recorded.digest,
        interrupt: recorded.interrupt,
        pairing: match recorded.pairing {
            store::RecordedPairing::Nothing => SteerPairingView::Nothing,
            // Picked and gone: the record named an account, and there is no row
            // left to name it by. Which is where a failed read of the Profiles
            // lands too, and it says the truthful half of that — the human
            // picked something this page cannot name.
            store::RecordedPairing::Removed => SteerPairingView::Removed,
            store::RecordedPairing::Under(_) => match pairing {
                Some(pairing) => SteerPairingView::Under(pairing),
                None => SteerPairingView::Removed,
            },
        },
        added: recorded
            .added
            .into_iter()
            .map(|companion| verkstead_render::SteerAdditionView {
                repo: companion.repo,
                mode: crate::steering::reaching(companion.mode),
                base_ref: companion.base_ref,
                branch: companion.branch,
            })
            .collect(),
        upgraded: recorded
            .upgraded
            .into_iter()
            .map(|companion| verkstead_render::SteerUpgradeView {
                repo: companion.repo,
                branch: companion.branch,
            })
            .collect(),
    }
}

/// One session as the card that draws it takes it: what the store wrote down
/// about the run, and the two facts about it that are the running server's.
///
/// Here because the card is drawn twice — on the record where the session
/// happened, and pinned above it while something is still writing into it — and
/// both places read the same rows the same way. The Pairing it was launched
/// under is unpacked rather than passed along: a session from before Verkstead
/// wrote any of it down has none, and no Pairing is four nothings rather than
/// a shape with nothing in it.
fn session(
    id: i64,
    at: String,
    summary: store::Summary,
    ran_under: Option<store::RanUnder>,
    running: bool,
    idle: bool,
) -> verkstead_render::AgentSession {
    let (profile, model, agent_type, release) = match ran_under {
        Some(ran_under) => (
            ran_under.profile,
            ran_under.model,
            ran_under.agent_type.map(crate::profiles::agent_type),
            ran_under.release,
        ),
        None => (None, None, None, None),
    };

    verkstead_render::AgentSession {
        id,
        at,
        lines: summary.lines,
        turns: summary.turns,
        latest: summary.latest,
        running,
        idle,
        profile,
        model,
        agent_type,
        release,
    }
}

/// A sidebar row's state as the viewer receives it, including the row whose
/// stored word this Verkstead has never heard of.
///
/// Such a row is drawn as a **Draft**, and the word it really held goes in the
/// log. Draft rather than anything else because of what the row is *for* here:
/// it is the way to the Conversation's own page, and the page's own read still
/// refuses a word it cannot parse — so what the human lands on is the pane's
/// error state and the escape hatch in it. That hatch offers Archive on a state
/// of Closed and Close-and-archive on anything else, and Archive on a row like
/// this would answer `NotClosed` and go nowhere. So the fallback has to read as
/// *not closed*, and Draft is the one that does while drawing harmlessly.
fn row_state(id: i64, state: store::RowState) -> Lifecycle {
    match state {
        store::RowState::Known(state) => lifecycle(state),
        store::RowState::Unknown(word) => {
            tracing::warn!(
                conversation_id = id,
                state = word,
                "a Conversation's stored state is a word this Verkstead does not know, so its \
                 row is drawn as a draft"
            );

            Lifecycle::Draft
        }
    }
}

/// The register's reading of a session sitting there without asking, as the
/// viewer receives it — see [`crate::sessions::Parked`].
///
/// Whole seconds, because the words it comes out in count minutes: a condition
/// that said *idle 4 min* one second and *idle 4 min* the next off a number that
/// had moved is a redraw nobody can see. What those words are is the viewer's
/// and said once there — see `conditions.ts`.
fn parked(sitting: &crate::sessions::Parked) -> Parked {
    Parked {
        idle_seconds: sitting.idle_for.as_secs(),
        spoken_to: sitting.spoken_to,
    }
}

/// The store's lifecycle state as the viewer receives it. One word either side,
/// and this is where the two vocabularies are held to each other.
pub(crate) fn lifecycle(state: store::Lifecycle) -> Lifecycle {
    match state {
        store::Lifecycle::Draft => Lifecycle::Draft,
        store::Lifecycle::Grilling => Lifecycle::Grilling,
        store::Lifecycle::Implementing => Lifecycle::Implementing,
        store::Lifecycle::Wrapping => Lifecycle::Wrapping,
        store::Lifecycle::FollowUp => Lifecycle::FollowUp,
        store::Lifecycle::Investigating => Lifecycle::Investigating,
        store::Lifecycle::Done => Lifecycle::Done,
        store::Lifecycle::Closed => Lifecycle::Closed,
    }
}

/// And the store's Process as the viewer receives it. One word either side, and
/// this is where those two vocabularies are held to each other — the pair
/// [`lifecycle`] above is, for the fact beside it.
pub(crate) fn process(process: store::Process) -> Process {
    match process {
        store::Process::Develop => Process::Develop,
        store::Process::Investigate => Process::Investigate,
        store::Process::Review => Process::Review,
        store::Process::Tinker => Process::Tinker,
        store::Process::FixMergeIssues => Process::FixMergeIssues,
    }
}

/// And back the other way, for the one press that writes one.
pub(crate) fn picked_process(process: Process) -> store::Process {
    match process {
        Process::Develop => store::Process::Develop,
        Process::Investigate => store::Process::Investigate,
        Process::Review => store::Process::Review,
        Process::Tinker => store::Process::Tinker,
        Process::FixMergeIssues => store::Process::FixMergeIssues,
    }
}

/// And the same word read the other way, which is what a Conversation arriving
/// from another device is written down as.
///
/// Beside its opposite number rather than where it is used, because the two
/// vocabularies are held to each other in one place or in none: a state added to
/// the ladder is two arms here, and a build that added one to only this one
/// would land somebody's work in the wrong state.
pub(crate) fn state_of(lifecycle: Lifecycle) -> store::Lifecycle {
    match lifecycle {
        Lifecycle::Draft => store::Lifecycle::Draft,
        Lifecycle::Grilling => store::Lifecycle::Grilling,
        Lifecycle::Implementing => store::Lifecycle::Implementing,
        Lifecycle::Wrapping => store::Lifecycle::Wrapping,
        Lifecycle::FollowUp => store::Lifecycle::FollowUp,
        Lifecycle::Investigating => store::Lifecycle::Investigating,
        Lifecycle::Done => store::Lifecycle::Done,
        Lifecycle::Closed => store::Lifecycle::Closed,
    }
}

/// `GET /api/ui/push/key` — the public half of the server's VAPID keypair.
async fn push_key(State(state): State<AppState>) -> HttpResponse {
    match store::vapid_keys(&state.pool).await {
        Ok(keys) => Json(PushKey {
            key: keys.public_key,
        })
        .into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading the VAPID keypair failed");
            unavailable("The push key couldn't be read.")
        }
    }
}

/// `POST /api/ui/push/subscribe` — take a device's subscription, so a Set
/// arriving can reach it.
async fn subscribe(
    State(state): State<AppState>,
    Json(subscription): Json<Subscription>,
) -> HttpResponse {
    let subscribing = store::store_subscription(
        &state.pool,
        &store::PushSubscription {
            endpoint: subscription.endpoint,
            p256dh: subscription.p256dh,
            auth: subscription.auth,
        },
    )
    .await;

    match subscribing {
        Ok(store::Subscribing::Stored) => Json(Subscribed::Stored).into_response(),
        Ok(store::Subscribing::Incomplete) => Json(Subscribed::Incomplete).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "storing a push subscription failed");
            unavailable("The subscription couldn't be stored.")
        }
    }
}

/// `POST /api/ui/push/unsubscribe` — forget a device, because it asked not to be
/// told any more.
///
/// An endpoint the server never stored is not an error: a browser can drop its
/// own subscription without the server having heard of it, and afterwards what
/// was asked for holds either way — nothing is sent there.
async fn unsubscribe(
    State(state): State<AppState>,
    Json(unsubscribe): Json<Unsubscribe>,
) -> HttpResponse {
    match store::forget_subscription(&state.pool, &unsubscribe.endpoint).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "forgetting a push subscription failed");
            unavailable("The subscription couldn't be forgotten.")
        }
    }
}

/// `GET /api/ui/settings` — what Verkstead has been told: the git author, that
/// there is a GitHub token, and every bind either place has said.
///
/// Read off the two files at the moment it is asked for, like everything else
/// that reads them: the files are the source of truth, so a token or an author
/// somebody hand-edited into place is what this comes back with.
///
/// The binds are the one part read from more than the files: the installation's
/// own were said on the command line, and each entry comes back saying which of
/// the two said it and whether the server can see what it names — see
/// [`crate::paths`].
async fn settings(State(state): State<AppState>) -> HttpResponse {
    Json(as_told(
        &state.settings,
        state.sessions.caches_compiles(),
        &state.disk_use,
        &state.sweeps,
        &state.binds,
        taken(&state),
        running(&state),
        state.onboarding.machine().app_control(),
    ))
    .into_response()
}

/// `POST /api/ui/languages/{name}/clear` — empty every store of one language,
/// sccache's included for Rust, and answer with the settings as they stand
/// after.
///
/// **Refused while a session or a Conversation Terminal runs**, saying how many
/// of each: both are sandboxed with the stores, and a Clear under one would take
/// a package from under its build. Refused rather than waited for, the way the
/// sweep waits, because a human pressed this and is there to be told — and the
/// refusal is [`crate::build_cache::BuildCache::clearing`]'s, under the lock a
/// launch is counted under, so the page having drawn the button live is no
/// promise this goes ahead.
///
/// The language's disk use is measured again before the answer, which is a walk
/// of stores just emptied, so the page draws what is left rather than what was.
async fn clear_language(State(state): State<AppState>, Path(name): Path<String>) -> HttpResponse {
    let languages = crate::languages::configured(&state.settings.config());

    let (Some(descriptor), Some(cache)) = (
        languages
            .get(&name)
            .filter(|descriptor| descriptor.names_a_store()),
        state.sessions.build_cache(),
    ) else {
        return Json(LanguageCleared::NoSuchLanguage).into_response();
    };

    // A server with no cache directory has no stores to clear.
    let Some(machine) = cache.machine() else {
        return Json(LanguageCleared::NoSuchLanguage).into_response();
    };

    let descriptor = descriptor.clone();
    let cache = cache.clone();

    // Every other language's stores, which a Clear of this one never reaches
    // into — see [`crate::eviction::emptied`].
    let others: Vec<std::path::PathBuf> = languages
        .iter()
        .filter(|(other, _)| *other != name)
        .flat_map(|(_, other)| other.stores(&machine))
        .map(|(_, dir)| dir)
        .collect();

    let cleared = tokio::task::spawn_blocking(move || {
        let emptied = crate::eviction::emptied(&cache, &descriptor, &others)?;

        Some((
            emptied,
            crate::disk_use::measured_now(&descriptor, &machine),
        ))
    })
    .await;

    match cleared {
        Ok(None) => Json(LanguageCleared::Running(running(&state))).into_response(),
        Ok(Some((emptied, held))) => {
            tracing::info!(
                language = name,
                emptied,
                bytes = held.bytes,
                "a language's stores were cleared"
            );

            state.disk_use.measured(&name, held);

            Json(LanguageCleared::Cleared {
                settings: Box::new(as_told(
                    &state.settings,
                    state.sessions.caches_compiles(),
                    &state.disk_use,
                    &state.sweeps,
                    &state.binds,
                    taken(&state),
                    running(&state),
                    state.onboarding.machine().app_control(),
                )),
            })
            .into_response()
        }
        Err(error) => {
            tracing::error!(error = ?error, language = name, "clearing a language's stores failed");
            unavailable("The language's stores couldn't be cleared.")
        }
    }
}

/// How many of the server's places are taken this moment — see
/// [`crate::drivers::Drivers::taking`], which is the one place they are counted.
///
/// Read here rather than inside [`as_told`] because it is the one thing on that
/// page which is not out of the files: two in-process registers, and the settings
/// page draws them beside the limit they are measured against so that a server
/// holding every place looks like a server holding every place rather than a
/// stall.
fn taken(state: &AppState) -> usize {
    state.drivers.taking(&state.sessions.working()).len()
}

/// How many sessions and Conversation Terminals are running this moment, which
/// the Language support pane draws beside each Clear and a Clear is refused
/// over — those still starting included, because they hold the stores before
/// they are on either register, and a refusal over one has to name it.
pub(crate) fn running(state: &AppState) -> Running {
    Running {
        sessions: state.sessions.running_or_launching(),
        terminals: state.terminals.running(),
    }
}

/// `POST /api/ui/settings` — write the author and the paths down, and set or
/// clear the token.
///
/// Both files in one request, because the page has one button. The token's half
/// is an action rather than a value — see [`TokenEdit`]: most saves are about
/// the author, and a blank write-only field read as *clear this* would take the
/// credentials away every time somebody corrected their own email address.
///
/// The paths are values, like the author and the build cache: what is sent is
/// what `config.yaml` holds afterwards. Only the settings' own — the
/// installation's are the unit's word, they were never in this file, and they
/// come back on the read either way. Nothing about them is checked as it is
/// written: the save lands, and what the server can see of what it landed is
/// reported with the view that rides back.
///
/// A token that was set is then tried against GitHub, and what GitHub said rides
/// back with the save. Tried after the writing and never before it: a token is
/// pasted once, out of a page that will not show it again, and a verification
/// that failed on the network is no reason to make the human go back for
/// another one.
///
/// And the declarations a save wrote down are tried the same way and for the
/// same reason — one MCP `initialize` apiece, with that declaration's own
/// headers — see [`crate::mcp`]. It is the one thing this handler does that is
/// neither a file nor a process, so it happens on the runtime rather than on the
/// blocking hop, after the hop has said what there is to speak to. A save from
/// another section speaks to nothing, that one saying nothing about the
/// declarations; a save that was refused speaks to nothing either, nothing
/// having been written down to speak to.
async fn save_settings(
    State(state): State<AppState>,
    Json(edit): Json<SettingsEdit>,
) -> HttpResponse {
    // The Authors taken up out of `config.yaml` where they have not been yet —
    // which a serve has done already — since what the Git section sends is a
    // write to their table. See [`crate::replicating::authors::taken_up`].
    if let Err(error) =
        crate::replicating::authors::taken_up(&state.pool, &state.settings, &state.device).await
    {
        tracing::error!(error = ?error, "taking the Authors up into the database failed");
        return unavailable("The settings couldn't be saved.");
    }

    // And the Instructions the same way, whose text the save writes to its
    // record — see [`crate::replicating::instructions::taken_up`].
    if let Err(error) =
        crate::replicating::instructions::taken_up(&state.pool, &state.settings, &state.device)
            .await
    {
        tracing::error!(error = ?error, "taking the Instructions up into the database failed");
        return unavailable("The settings couldn't be saved.");
    }

    // A save that adds an Author beside the only one there is ends the one
    // Author's standing for every Repo that records none, so they are recorded
    // as it first — see [`recording_the_only_author`].
    if let Err(error) = recording_the_only_author(&state, edit.git_author.id.as_deref()).await {
        tracing::error!(error = ?error, "recording the Repos as the only Author failed");
        return unavailable("The settings couldn't be saved.");
    }

    let settings = state.settings.clone();
    let gh = state.github.clone();

    // This device's Authors as they stood, for telling the cluster afterwards
    // whether the save moved them — see below.
    let authors_before = crate::replicating::authors::listed(&state.settings);

    // And whether it set or cleared a token, which the rows above cannot show:
    // a rotation leaves an Author holding one, and every member's copy of it is
    // what the news is for.
    let token_moved = !matches!(edit.github_token, TokenEdit::Keep);

    // One blocking hop for the whole save: two files written and, where a token
    // was set, a `gh` run. Everything here is the filesystem or a process, and
    // none of it belongs on the runtime's threads.
    let caches_compiles = state.sessions.caches_compiles();

    // And the stores' disk use as last measured, which is a register rather
    // than a file and costs a lock to read — see [`crate::disk_use`].
    let disk_use = state.disk_use.clone();

    // And when each store was last swept, which is the same.
    let sweeps = state.sweeps.clone();

    // And what the installation configured, for the read that rides back with
    // the save: the page draws both sources, and this is not anything a save
    // can touch.
    let installed = state.binds.clone();

    // And how many of the server's places are taken, for the same read — counted
    // out here because it is two in-process registers rather than a file, and
    // nothing a save touches either.
    let taking = taken(&state);

    // And what is running, which a Clear is refused over — the same.
    let running = running(&state);

    // And whether Smart App Control is on, for the same read: the machine
    // rather than a setting, and nothing a save touches — see
    // [`crate::app_control`].
    let app_control = state.onboarding.machine().app_control();

    // And the table the Git section's Author is written into, which is the
    // store's: written from the blocking hop below through the runtime, after
    // the files and before the view that rides back reads them.
    let runtime = tokio::runtime::Handle::current();
    let pool = state.pool.clone();
    let device = state.device.clone();

    let saved = tokio::task::spawn_blocking(move || {
        // The declarations taken up first, where a server stood up without a
        // serve has not: what a save's names are checked against and its rows
        // written over is the records — see
        // [`crate::replicating::mcp_servers`].
        runtime
            .block_on(crate::replicating::mcp_servers::taken_up(
                &pool, &settings, &device,
            ))
            .map_err(std::io::Error::other)?;

        // What the rules are to be afterwards, and what is wrong with them —
        // both before a byte of either file is written, because a refusal here
        // is the whole request refused. A save that wrote the author down and
        // turned the rules away would leave the human working out which half of
        // the page they are looking at.
        let (rules, refused) = match &edit.ignored_comments {
            // Whatever is written down, carried through untouched — a pattern
            // that will not compile included. The reading half keeps one of
            // those and this half is not entitled to drop it: a save about the
            // build cache has no business quietly rewriting a rule, and no
            // business being refused over one either.
            IgnoredCommentsEdit::Keep => {
                (settings.config().ignored_comments().to_vec(), Vec::new())
            }

            IgnoredCommentsEdit::Set { rules } => {
                let rules: Vec<_> = rules.iter().map(as_stored).collect();
                let refused = refusals(&rules);

                (rules, refused)
            }
        };

        // And the declared MCP servers, the same way and for the same reason:
        // both lists are decided, and both are checked, before either file is
        // touched. A save turned down over a name is the whole request refused,
        // like one turned down over a pattern.
        //
        // Each row is a record: one drawn from a record an edit of it, one
        // added a new declaration, and each of `removed` a deletion stamp —
        // and a new name is checked against every live record this device
        // holds, whoever wrote it (ADR-0028).
        let (declaring, refused_servers) = match &edit.mcp_servers {
            // Whatever is declared, carried through untouched — a name this page
            // would have refused included. A save about the build cache has no
            // business rewriting a declaration, and no business being refused
            // over one either.
            //
            // And nothing at all about the headers, which is what leaves every
            // key where it is: a section that says nothing about the
            // declarations says nothing about their secrets either.
            McpServersEdit::Keep => (None, Vec::new()),

            McpServersEdit::Set {
                servers: sent,
                removed,
            } => {
                let rows: Vec<_> = sent.iter().map(as_row).collect();
                let refused = server_refusals(settings.config().mcp_servers(), &rows, removed);

                (Some((rows, sent.clone(), removed.clone())), refused)
            }
        };

        // And the sizes, which are values like everything else the page writes
        // and refused like the two lists above: a word Verkstead cannot read as
        // a size is a store nothing could hold to it.
        //
        // Not a built-in language's once the plugins' records are held: its
        // size is its plugin's setting, and what the page sends of it is not
        // written — see below.
        let ticks_held = settings.config().plugin_languages().is_some();
        let pluginless: Vec<LanguageEdit> = edit
            .languages
            .iter()
            .filter(|language| {
                !(ticks_held && crate::plugins::built_in::providing(&language.name).is_some())
            })
            .cloned()
            .collect();
        let refused_sizes = size_refusals(&settings.config().languages(), &pluginless);

        if !refused.is_empty() || !refused_servers.is_empty() || !refused_sizes.is_empty() {
            return Ok((
                SettingsSaved {
                    // How things stand, which is how they stood: nothing was
                    // written, and the page draws the errors over what the human
                    // still has in front of them.
                    settings: as_told(
                        &settings,
                        caches_compiles,
                        &disk_use,
                        &sweeps,
                        &installed,
                        taking,
                        running,
                        app_control,
                    ),
                    verified: None,
                    refused,
                    refused_servers,
                    refused_sizes,
                    // And nothing was spoken to. A refusal is the whole request
                    // refused, so there is no declaration written down to try.
                    tried: Vec::new(),
                },
                Vec::new(),
                false,
                false,
            ));
        }

        // Which Author the Git section's fields are about: the one whose uuid
        // the page sent, or — where it sent none, which is a page drawn before
        // there was one — the first there is. Made now under a fresh uuid where
        // there is none at all and the page said anything about it, which is
        // the first save of a fresh install; where it said nothing, as every
        // other section's save of a fresh install says nothing, there is still
        // no Author and nothing is written for one.
        let drawn = edit.git_author;
        let said = [&drawn.display_name, &drawn.name, &drawn.email]
            .iter()
            .any(|field| !field.trim().is_empty())
            || matches!(&edit.github_token, TokenEdit::Set { token } if !token.trim().is_empty());
        let id = match drawn.id.or_else(|| {
            settings
                .config()
                .authors()
                .first()
                .map(|first| first.id().to_owned())
        }) {
            Some(id) => Some(id),
            None if said => Some(crate::settings::minted_uuid()?),
            None => None,
        };

        // The Author the section drew, which is a write to its record once
        // the token beside it is in `secrets.yaml` — see below. Handed to the
        // file's save too, where it is never written: the Authors are the
        // table's — see [`crate::settings::Settings::save_config`].
        let author = id.clone().map(|id| {
            crate::settings::Author::of(
                id,
                Some(drawn.display_name),
                Some(drawn.name),
                Some(drawn.email),
            )
        });

        settings.save_config(
            &Config::of(
                author.clone(),
                // The two keys the page writes, per language it drew: the
                // switch as it stands, and the size as it was typed with an
                // empty field meaning nothing configured — clearing it is how
                // the human asks for the default back, and a size of nothing is
                // not a size. Everything else in a descriptor is an installer's
                // and is kept from the file below. And no switch for a language
                // a built-in plugin provides once the plugins' ticks are held,
                // its tick being its switch, nor a size, its `size` setting
                // being its size: an `enabled` or a `size` the file still holds
                // for it was taken up, and goes.
                crate::languages::Languages::of_page(edit.languages.into_iter().map(|language| {
                    let ticked =
                        ticks_held && crate::plugins::built_in::providing(&language.name).is_some();
                    let enabled = (!ticked).then_some(language.enabled);
                    let size = match ticked {
                        true => String::new(),
                        false => language.size,
                    };
                    (language.name, enabled, size)
                })),
                // And the Cleanup's two rows, each a switch and a duration as it
                // was typed — an empty field is the default asked for back, and so
                // is anything that is not a whole number of days. Nothing here is
                // refused, a delete sooner than the trim included: the two clocks
                // run from the archiving independently.
                Cleanup::of(
                    CleanupStep::of(edit.cleanup.trim.enabled, Some(edit.cleanup.trim.days)),
                    CleanupStep::of(edit.cleanup.delete.enabled, Some(edit.cleanup.delete.days)),
                ),
                // And how much Verkstead runs at once, as the two numbers were
                // typed: an empty field is the default asked for back, and so is
                // anything that is not a whole number of places. The page refuses
                // a limit below one in either field rather than sending it — a
                // roadmap with no places starts nothing and a server with none
                // starts nothing at all — and a save carrying one anyway
                // configures nothing, which is that default again.
                //
                // And the switch they stand under as the page has it, which is a
                // tick rather than a field: two answers and no empty state, so
                // what is sent is what the file holds afterwards. Every pane
                // sends it, each from what its own read said — one request
                // writes the whole file, and a section that spoke for the
                // numbers and not for the tick would untick it.
                AtOnce::of(
                    Some(edit.at_once.roadmap_stages),
                    Some(edit.at_once.conversations),
                    edit.at_once.stages_side_by_side,
                ),
                // And how a conflict is resolved, in every Repo there is, which
                // is one of two words and never absent: there is no third state
                // for a page to send.
                stored(edit.conflict_resolution),
                // And whether Done shares the record to the pull request, which is
                // a switch: two answers, and the save says which of them this is.
                edit.share_on_done,
                // And the binds as values too: what is sent is what the file holds
                // afterwards, so a row taken off the page is a row taken out of the
                // file. Only the settings' own — the installation's are the unit's
                // word, they are not in this file, and nothing here could rewrite
                // them if they were.
                edit.sandbox_binds,
                // And how much memory one session may take before the kernel ends it, as
                // the field was left: an empty one is this device's own default asked for
                // back, and so is a figure that is not a size. A page on a platform that
                // bounds what a session reaches and not what it takes draws no field and
                // sends an empty one, which takes a key out of a file where it reached no
                // session anyway — see [`crate::settings::Config::session_memory_ceiling`].
                Some(edit.session_memory_ceiling),
                // And the rules, decided above: either what was already written down
                // or the whole list the page sent, in the order it sent it.
                rules,
                // And the declared servers, which the file never holds: they are
                // records, written below — see
                // [`crate::settings::Settings::save_config`].
                settings.config().mcp_servers().to_vec(),
                // And the text every session is given, which the file never
                // holds: it is a record's, written below — see
                // [`crate::settings::Settings::save_config`].
                settings.config().instructions().to_owned(),
            )
            // On what the file already holds, for the reason the secrets below are
            // written that way. `session_path` is a key in this file the page has
            // no field for at all — an install writes it and a hand-edit changes
            // it — and the descriptor half of every `languages` entry is an
            // installer's, of which the page draws two keys: a save built out of
            // what the page sent would take either away.
            .keeping_what_the_page_never_drew(&settings.config()),
        )?;

        // On what the file already holds rather than on nothing: a save writes
        // the whole of `secrets.yaml`, and there are two other secrets in there
        // beside the token — the session account's password on a Windows
        // machine, and the MCP servers' header values — see
        // [`crate::settings::Settings::save_secrets`]. A page that has been
        // told about one secret has no business rewriting another, which is why
        // each of these is a `with_` on the secrets that are already there.
        //
        // Once for both of them rather than a write apiece: what the file holds
        // afterwards is one thing, and two writes would be a window in which it
        // held half of it.
        //
        // The declarations' records first, where this save was about them, so
        // that a row added has the uuid its header values are kept under — and
        // what is to become of every live declaration's values with them: the
        // one thing this section writes into `secrets.yaml` — see
        // [`header_actions`].
        let mut servers_moved = false;
        let headers = match &declaring {
            None => None,
            Some((rows, sent, removed)) => {
                let (written, moved) = runtime
                    .block_on(crate::replicating::mcp_servers::saved(
                        &pool, &settings, &device, rows, removed,
                    ))
                    .map_err(std::io::Error::other)?;
                servers_moved = moved;

                Some(header_actions(
                    settings.config().mcp_servers(),
                    &written,
                    sent,
                ))
            }
        };

        // And the Author's token and record written together, so the copying
        // of the members' tokens never reads one without the other — see
        // [`crate::replicating::authors::copied`].
        let _authors_writing = crate::replicating::authors::writing_held_blocking();

        let mut secrets = settings.secrets();
        let mut writing = false;

        // The headers first, where this save was about the declarations: a
        // declaration no longer live is one whose keys go, which is how
        // removing one takes its secrets with it.
        if let Some(headers) = &headers {
            secrets = secrets.with_mcp_headers(headers);
            writing = true;
        }

        // Under the uuid of the Author the fields were about, which leaves
        // every other Author's token where it was. No uuid is no Author, and
        // nothing to keep a token under: the save said nothing that would make
        // one, so the token's half said nothing either.
        let verifying = match (&edit.github_token, &id) {
            (TokenEdit::Keep, _) | (_, None) => None,
            (TokenEdit::Set { token }, Some(id)) => {
                secrets = secrets.with_author_token(id, Some(token.clone()));
                writing = true;

                // Read back off the secrets that are to be written rather than
                // taken from the request: a token that was only whitespace is
                // nothing configured, and verifying what was typed would
                // announce an account for a token no session will ever be
                // given.
                secrets.author_token(id).map(str::to_owned)
            }
            (TokenEdit::Clear, Some(id)) => {
                secrets = secrets.with_author_token(id, None);
                writing = true;

                None
            }
        };

        if writing {
            settings.save_secrets(&secrets)?;
        }

        // And onto each declaration's record, which values the file now holds
        // for it, where the save set or cleared one: what tells every member
        // to fetch them (ADR-0028).
        if let Some(headers) = &headers {
            servers_moved |= runtime
                .block_on(crate::replicating::mcp_servers::valued(
                    &pool, &settings, &device, headers,
                ))
                .map_err(std::io::Error::other)?;
        }

        // And the Author's record, after the token so that it says whether
        // `secrets.yaml` holds one where the save set or cleared it — a write
        // stamped past whatever this device held of it, and nothing written
        // where nothing the section drew changed (ADR-0028).
        if let Some(author) = &author {
            runtime
                .block_on(crate::replicating::authors::written(
                    &pool,
                    &settings,
                    &device,
                    author,
                    token_moved,
                ))
                .map_err(std::io::Error::other)?;
        }

        drop(_authors_writing);

        // And the Instructions' record, where this save was about them: as
        // they were typed, so a box cleared is the empty text, and nothing
        // written where the text is what the record already says. A save about
        // another section sends `Keep`, and never writes back the text its page
        // last read over a newer one from another device (ADR-0028). Nothing
        // about it can be refused, being somebody's prose.
        let instructions_moved = match edit.instructions {
            InstructionsEdit::Keep => false,
            InstructionsEdit::Set { text } => runtime
                .block_on(crate::replicating::instructions::saved(
                    &pool, &settings, &device, text,
                ))
                .map_err(std::io::Error::other)?,
        };

        // What GitHub made of it: whose it is, and what it may do. The second
        // half is here because a token that authenticates perfectly and cannot
        // write a gist is a token whose failure would otherwise be found by a
        // human pressing Share — and the answer to it is on this page, which is
        // where they already are.
        let verified = verifying.map(|token| self::verifying(&gh, &token));

        // And the declarations this save wrote down, each with the header values
        // just written beside it — which is what is spoken to below. Read back
        // off the two files rather than built out of what came in, the way the
        // view that rides back is: the files are the source of truth, and what a
        // session would be handed is what is worth trying.
        //
        // Empty where the save said nothing about the declarations, which is
        // every save from another section: this is a check at save, and a save
        // about an email address is not one.
        let config = settings.config();
        let trying = match &edit.mcp_servers {
            McpServersEdit::Keep => Vec::new(),
            McpServersEdit::Set { .. } => {
                let declared: Vec<_> = config
                    .mcp_servers()
                    .iter()
                    .filter_map(|server| Some(server.name()?.to_owned()))
                    .collect();

                config.attached_among(&declared, &settings.secrets())
            }
        };

        Ok::<_, std::io::Error>((
            SettingsSaved {
                settings: as_told(
                    &settings,
                    caches_compiles,
                    &disk_use,
                    &sweeps,
                    &installed,
                    taking,
                    running,
                    app_control,
                ),
                verified,
                // Nothing turned down: a save that got this far was one there was
                // nothing wrong with — of either list.
                refused: Vec::new(),
                refused_servers: Vec::new(),
                refused_sizes: Vec::new(),
                // Filled in below, off the runtime rather than off this thread:
                // trying a server is a request over the network, which is the one
                // thing in this handler that is neither a file nor a process.
                tried: Vec::new(),
            },
            trying,
            instructions_moved,
            servers_moved,
        ))
    })
    .await;

    match saved {
        Ok(Ok((mut saved, trying, instructions_moved, servers_moved))) => {
            // After the writing and never before it — see [`crate::mcp`]: a URL
            // is typed once beside a token that will not be shown again, and a
            // server that could not be reached this minute is still a
            // declaration worth keeping. So this says what happened when each
            // was spoken to, and changes nothing about what was saved.
            saved.tried = crate::mcp::tried(&trying).await;

            // And every member told where the save moved the Authors, which is
            // what has each pull the records again.
            // Only then: a save about the build cache is no news to anybody.
            if token_moved || crate::replicating::authors::listed(&state.settings) != authors_before
            {
                state.nudges.announce(Nudge::Authors);
            }

            // And where it moved the Instructions, for the same reason.
            if instructions_moved {
                state.nudges.announce(Nudge::Instructions);
            }

            // And where it moved the declarations.
            if servers_moved {
                state.nudges.announce(Nudge::McpServers);
            }

            Json(saved).into_response()
        }
        // The one way this fails: a file that would not be written. Something to
        // try again rather than something to read, so it is a status code and
        // not a named outcome — and worth saying loudly, because a settings page
        // that quietly saved nothing is how credentials go missing.
        Ok(Err(error)) => {
            tracing::error!(error = ?error, "writing the settings files failed");
            unavailable("The settings couldn't be saved.")
        }
        Err(error) => {
            tracing::error!(error = ?error, "saving the settings failed");
            unavailable("The settings couldn't be saved.")
        }
    }
}

/// What GitHub made of a token just saved: whose it is, and what it may do.
fn verifying(gh: &crate::github::Gh, token: &str) -> Verified {
    match crate::github::authenticates_as(gh, token) {
        Ok(account) => Verified::Account {
            login: account.login,
            missing: needed(&account.scopes),
        },
        Err(trouble) => Verified::Refused { why: trouble.why() },
    }
}

/// The scopes Verkstead needs that this token has not been given.
///
/// One question rather than a sweep: publishing a share writes a secret gist,
/// which needs `gist`, and that is the whole of what this server asks a token
/// for on its own account. The scopes a *session* spends inside a sandbox are
/// the repository's review process rather than anything checked here.
///
/// Empty where GitHub said nothing about scopes at all — see
/// [`crate::github::Scopes`], where a fine-grained token's silence is kept
/// apart from a classic one's answer.
fn needed(scopes: &crate::github::Scopes) -> Vec<String> {
    match scopes.known_to_lack(crate::github::GIST) {
        true => vec![crate::github::GIST.to_owned()],
        false => Vec::new(),
    }
}

/// Whether a session's compiling is cached, and where it is not, why not — see
/// [`CompileCaching`], which is why that is not one boolean even now that there
/// are two answers rather than three.
///
/// `cached` is whether this server found an sccache to hand out, which is
/// already false everywhere a session could not reach one — see
/// [`crate::build_cache::compiles_through_an_sccache`], which is what stops one
/// being looked for at all. Every platform reaches one, so what is left is the
/// machine: an sccache installed where the server can see it, or none.
pub(crate) fn compile_caching(cached: bool) -> CompileCaching {
    match cached {
        true => CompileCaching::Cached,
        false => CompileCaching::NoSccache,
    }
}

/// Every loaded descriptor as the settings page draws it, in the order the
/// descriptors were written.
///
/// What is drawn of one is the three things a page can say about a language it
/// has never heard of — what to call it, whether it is on, and how big its
/// store may grow — because that is exactly what a descriptor is: there is no
/// editor here, and an installer who wants more writes `config.yaml`.
///
/// The label falls back to the name the file keys it by, so the page always has
/// a word to draw. **The size is every language's**, because it is a key of
/// every entry and a save puts both of the page's keys back for all of them:
/// a size only the file knows about would be a size the next save emptied.
/// Whether there is a field for it is whether the language has a store of its
/// own. What `compiling` says is whether the language names the sccache
/// capability and, where it does, whether that compiling is really being
/// cached, which is the server's own environment and the same answer for every
/// language that asks.
///
/// And a language whose entry in `config.yaml` would not load is on the list
/// like any other, carrying the reason and what it is running on instead — see
/// [`UnreadEntry`]. On the list rather than left off it, because the language is
/// still there: it is running on the descriptor Verkstead ships, or off until
/// the entry is fixed, and either is something for whoever wrote that file to
/// see.
fn languages(
    loaded: &crate::languages::Languages,
    caches_compiles: bool,
    disk_use: &crate::disk_use::DiskUse,
    sweeps: &crate::eviction::Sweeps,
) -> Vec<LanguageView> {
    loaded
        .iter()
        .map(|(name, descriptor)| LanguageView {
            name: name.to_owned(),
            label: descriptor.label().unwrap_or(name).to_owned(),
            enabled: descriptor.enabled(),
            // And the plugin whose tick that is, where a built-in provides it.
            plugin: crate::plugins::built_in::providing(name).map(|manifest| manifest.name.clone()),
            // What is written down, as written, where somebody wrote one — it is
            // what a save puts back — and the default where nobody did, with the
            // flag beside it saying which of the two this is. The default rides
            // along on its own: a field showing a value nobody chose should say
            // so, and it says so as a placeholder.
            size: descriptor
                .size_configured()
                .unwrap_or(crate::languages::default_size(name))
                .to_owned(),
            size_configured: descriptor.size_configured().is_some(),
            default_size: crate::languages::default_size(name).to_owned(),
            // And why what is written down is not what the store is held to,
            // where it is not — only a hand-edit can make that so.
            size_unread: descriptor.size_unread(),
            store: descriptor.has_store(),
            // And what that store holds, as last measured: never measured
            // here, because a walk of a store is not something a read waits
            // on — see [`crate::disk_use`].
            disk_use: disk_use_of(name, descriptor, disk_use),
            // And how each of its directories is held to that size, which is
            // the descriptor's to say: by its tool, by the sweep, or not at
            // all — said on the page so a store nothing bounds is never a
            // surprise.
            stores: stores_of(descriptor),
            // And when the sweep last brought those of them it keeps under the
            // size there — see [`crate::eviction`].
            swept: sweeps.of(name).and_then(|at| at.format(&Rfc3339).ok()),
            // And whether anything reads that size. Not out of the files at
            // all where something does: this is the server's own environment
            // and its own platform, and the one thing on this page the human
            // cannot set.
            compiling: descriptor
                .names(crate::languages::SCCACHE)
                .then(|| compile_caching(caches_compiles)),
            // And why this language's entry in `config.yaml` was not used,
            // where it was not — with what it is running on meanwhile, which is
            // whether anything is actually broken. Asked of the built-ins
            // rather than carried along from the merge: what says a language
            // has something to fall back to is that Verkstead ships a
            // descriptor of that name, and that is the list.
            unread: descriptor.unread().map(|why| UnreadEntry {
                why: why.to_owned(),
                running_on: match crate::languages::built_in().get(name).is_some() {
                    true => RunningOn::BuiltIn,
                    false => RunningOn::Nothing,
                },
            }),
        })
        .collect()
}

/// What a language's store holds, as last measured — never measured here,
/// because a walk of a store is not something a read waits on: see
/// [`crate::disk_use`]. The settings page and a Language plugin's pane read it
/// alike.
pub(crate) fn disk_use_of(
    name: &str,
    descriptor: &crate::languages::Descriptor,
    disk_use: &crate::disk_use::DiskUse,
) -> DiskUse {
    match (descriptor.names_a_store(), disk_use.of(name)) {
        (false, _) => DiskUse::NoStore,
        (true, None) => DiskUse::NotMeasured,
        (true, Some(held)) => DiskUse::Measured {
            bytes: held.bytes,
            in_units: held.in_units,
        },
    }
}

/// Each directory of a language's store, and how the descriptor says it is
/// held to the size: by its tool, by the sweep, or not at all.
pub(crate) fn stores_of(descriptor: &crate::languages::Descriptor) -> Vec<StoreView> {
    descriptor
        .store_names()
        .map(|store| StoreView {
            name: store.to_owned(),
            eviction: match descriptor.bounded(store) {
                crate::languages::Bounded::ByItsTool => Eviction::ByItsTool,
                crate::languages::Bounded::ByUnit(_) => Eviction::ByUnit,
                crate::languages::Bounded::NotAtAll => Eviction::NotSwept,
            },
        })
        .collect()
}

/// The stored word for a resolution as the settings page receives it, and back
/// again for what a save of that page sends.
///
/// Two words either way, and the mapping is here rather than beside the file or
/// beside the store because this is where either of them crosses the wire: the
/// settings page is the one place a conflict resolution is read or written.
fn resolution(resolution: store::ConflictResolution) -> ConflictResolution {
    match resolution {
        store::ConflictResolution::Merge => ConflictResolution::Merge,
        store::ConflictResolution::Rebase => ConflictResolution::Rebase,
    }
}

/// And back, which is what a press on the settings page sends.
fn stored(resolution: ConflictResolution) -> store::ConflictResolution {
    match resolution {
        ConflictResolution::Merge => store::ConflictResolution::Merge,
        ConflictResolution::Rebase => store::ConflictResolution::Rebase,
    }
}

/// How much memory one session of this device may take before the kernel ends
/// it, as the Sandbox pane draws and sets it — or `None` on a platform that
/// bounds what a session reaches and not what it takes (ADR-0032).
///
/// The figure as `config.yaml` holds it where somebody wrote one, and the
/// device's own default otherwise, with the flag beside it saying which of the
/// two this is: a value nobody chose is drawn as a placeholder rather than as a
/// choice, the way a language's size and the Cleanup's durations are.
///
/// The default is spelled by [`crate::sandbox::ceiling::said`], which is what
/// the human's **Notice** and the sentence a carried session is primed with
/// spell a ceiling with — so a ceiling named on this page and one named on the
/// Timeline read alike, and the figure in the placeholder is one somebody can
/// type straight back into the box.
fn memory_ceiling(
    platform: crate::platform::Platform,
    config: &crate::settings::Config,
) -> Option<MemoryCeilingView> {
    let bytes = crate::sandbox::ceiling::in_force(platform, config)?;
    let written = config.session_memory_ceiling_written();

    Some(MemoryCeilingView {
        size: written
            .map(str::to_owned)
            .unwrap_or_else(|| crate::sandbox::ceiling::said(bytes)),
        size_configured: written.is_some(),
        default_size: crate::sandbox::ceiling::said(crate::sandbox::ceiling::installed()),
        // Written down and not a size, which only a hand-edit can manage: the
        // default is in force, and the page says so under the field rather than
        // redrawing the typo as the default.
        size_unread: written.is_some() && config.session_memory_ceiling().is_none(),
    })
}

/// How the settings stand, read off the files — and, beside them, `taking`: how
/// many of the server's places are held this moment, which is the one thing here
/// no file says.
///
/// The token comes back as its last four characters and the moment the file was
/// written, and never as itself — see [`verkstead_render::SettingsView`]. A
/// token nobody can read back out is a token that cannot leak through a page,
/// and the four characters are the whole of what the human needs to tell one
/// from another.
#[allow(clippy::too_many_arguments)]
fn as_told(
    settings: &crate::settings::Settings,
    caches_compiles: bool,
    disk_use: &crate::disk_use::DiskUse,
    sweeps: &crate::eviction::Sweeps,
    binds: &crate::sandbox::SandboxConfig,
    taking: usize,
    running: Running,
    app_control: Option<AppControl>,
) -> SettingsView {
    let secrets = settings.secrets();
    let config = settings.config();
    // The first Author, which is the one the Git section is about — and blank
    // fields under no uuid where there is none yet.
    let author = config.authors().first();
    let cleanup = config.cleanup();
    let at_once = config.at_once();

    SettingsView {
        git_author: Author {
            id: author.map(|author| author.id().to_owned()),
            display_name: author
                .and_then(|author| author.display_name())
                .unwrap_or_default()
                .to_owned(),
            name: author
                .and_then(|author| author.name())
                .unwrap_or_default()
                .to_owned(),
            email: author
                .and_then(|author| author.email())
                .unwrap_or_default()
                .to_owned(),
        },
        // Every descriptor this installation loaded, in the order they were
        // written: the ones embedded in the binary with what `config.yaml` says
        // merged over them, which is what the next session will be built from —
        // see [`crate::languages::configured`]. So a language an installer
        // wrote a descriptor for has a box on this page without anything here
        // knowing its name.
        languages: languages(
            &crate::languages::configured(&config),
            caches_compiles,
            disk_use,
            sweeps,
        ),
        // And the Cleanup's two rows, each read the way the size above is: the
        // days configured where somebody typed them, and the fallback with the
        // flag beside it saying so, because a value nobody chose should be
        // drawn as a placeholder rather than as a choice.
        cleanup: CleanupView {
            trim: CleanupStepView {
                enabled: cleanup.trims(),
                days: cleanup.trim_after(),
                days_configured: cleanup.trim_after_configured().is_some(),
            },
            delete: CleanupStepView {
                enabled: cleanup.deletes(),
                days: cleanup.delete_after(),
                days_configured: cleanup.delete_after_configured().is_some(),
            },
        },
        // And how much Verkstead runs at once, both numbers read the way the
        // Cleanup's durations are: the number either way, and the flag beside it
        // saying whether it is one somebody chose.
        at_once: AtOnceView {
            roadmap_stages: at_once.roadmap_stages(),
            roadmap_stages_configured: at_once.roadmap_stages_configured().is_some(),
            conversations: at_once.conversations(),
            conversations_configured: at_once.conversations_configured().is_some(),
            // And the switch the first of them stands under, with no flag beside
            // it: a tick has two answers, and the three ways of saying nothing
            // here all mean off — see [`crate::settings::AtOnce`].
            stages_side_by_side: at_once.stages_side_by_side(),
            // And the one thing on this page that is out of neither file: how many
            // of those places are taken this moment, counted off the two registers
            // a place is counted off — see [`taken`].
            places_taken: taking,
        },

        // Where the setting sits rather than whether anybody has been here:
        // nothing configured is a merge, and there is no third state to draw.
        conflict_resolution: resolution(config.conflict_resolution()),

        // And where the switch beside it sits, which is off until somebody has
        // been here — the one setting on the page whose unconfigured state is
        // the off one.
        share_on_done: config.share_on_done(),

        // Both sources at once, each entry saying which of the two said it and
        // whether the server can see it now — see [`crate::paths`]. Read from
        // the file again rather than off the `config` above, because that is
        // where the whole of this one question is answered.
        paths: crate::paths::told(binds, settings),

        // And how much memory one session may take before the kernel ends it,
        // which is the Sandbox section's own field — and `null` on a platform that
        // bounds what a session reaches and not what it takes. This machine's own
        // platform rather than a value passed in: the page is this device's page,
        // and the ceiling is this device's figure. See [`memory_ceiling`].
        memory_ceiling: memory_ceiling(crate::platform::Platform::HERE, &config),

        // And whether Smart App Control is on, which is the Sandbox section's
        // standing line: the machine rather than a setting, read off the
        // machine the wizard probes and never written — see
        // [`crate::app_control`].
        app_control,

        // And the ignore rules exactly as the file holds them, a pattern that
        // will not compile included: this is what the editor draws back into
        // its rows, and a rule left out of the read would be one the human
        // could not correct.
        ignored_comments: config.ignored_comments().iter().map(as_written).collect(),

        // And the declared MCP servers exactly as the file holds them, a name
        // this page would have refused included: this is what the section draws
        // back into its rows, and a declaration left out of the read would be
        // one the human could neither use nor correct.
        mcp_servers: config
            .mcp_servers()
            .iter()
            .map(|server| as_declared_row(server, &secrets))
            .collect(),

        // And the text every session is given, empty where nobody has typed
        // one: the box on the page holds a string either way, and there is no
        // third state between an unwritten key and a text of nothing.
        instructions: config.instructions().to_owned(),
        // And what is running, which is no file's either.
        running,
        github_token: author.and_then(|author| token_saved(settings, &secrets, author)),
        // And every Author with its token's standing, the first included: the
        // Git section draws the one it is about out of this list, and offers
        // the whole of it once there are two.
        authors: config
            .authors()
            .iter()
            .map(|author| AuthorSaved {
                id: author.id().to_owned(),
                display_name: author.display_name().unwrap_or_default().to_owned(),
                name: author.name().unwrap_or_default().to_owned(),
                email: author.email().unwrap_or_default().to_owned(),
                github_token: token_saved(settings, &secrets, author),
            })
            .collect(),
    }
}

/// Record every Repo that records no Author as the one Author configured, where
/// the save about to be made adds a second — `drawn` being the uuid the Git
/// section sent, which is a new Author where the file does not hold it.
///
/// With one Author, a Repo recording none is that one's — see
/// [`crate::settings::Config::author_of`] — and a Repo registered while there
/// was no Author at all is the ordinary way to have one. A second Author ends
/// that, and the Repo would go from committing as the first to having nobody to
/// commit as, which is the change ADR-0025 says adding an Author never makes.
/// So what the fallback said is written down while it still holds: the
/// statement the first start's move records with, safe to run twice.
///
/// Before the save rather than after it, so that no Repo is ever read with two
/// Authors configured and none recorded. A save refused afterwards leaves the
/// rows standing, which says nothing the one Author's fallback did not already.
async fn recording_the_only_author(state: &AppState, drawn: Option<&str>) -> anyhow::Result<()> {
    let config = state.settings.config();

    let (Some(drawn), [only]) = (drawn, config.authors()) else {
        return Ok(());
    };

    if drawn == only.id() {
        return Ok(());
    }

    store::record_the_repo_authors(&state.pool, only.id()).await
}

/// What can be said about an Author's token, which is everything but the
/// token: its last four characters and when the secrets file was written — the
/// file's, there being one file for every Author's token.
fn token_saved(
    settings: &crate::settings::Settings,
    secrets: &crate::settings::Secrets,
    author: &crate::settings::Author,
) -> Option<TokenSaved> {
    secrets.author_token(author.id()).map(|token| TokenSaved {
        last_four: last_four(token),
        at: settings
            .secrets_written_at()
            .and_then(|at| at.format(&Rfc3339).ok())
            .unwrap_or_default(),
    })
}

/// One ignore rule as the settings file holds it, out of what the page sent:
/// two patterns, each blank one no constraint on that part at all.
fn as_stored(rule: &IgnoreRule) -> crate::settings::IgnoreRule {
    crate::settings::IgnoreRule::of(Some(rule.author.clone()), Some(rule.body.clone()))
}

/// And the other way round, for the read: a pattern that is not there is an
/// empty box on the page, which is the same thing said in the shape a form
/// holds.
fn as_written(rule: &crate::settings::IgnoreRule) -> IgnoreRule {
    IgnoreRule {
        author: rule.author().unwrap_or_default().to_owned(),
        body: rule.body().unwrap_or_default().to_owned(),
    }
}

/// One row of the MCP servers section, out of what the page sent: the record
/// it was drawn from, and a name, a URL and the names of its headers, each
/// blank one nothing at all.
///
/// The header *values* are not here. They are secrets and they are in
/// `secrets.yaml` — see [`header_actions`], which is the other half of one of
/// these.
fn as_row(server: &McpServerEdit) -> crate::replicating::mcp_servers::Row {
    crate::replicating::mcp_servers::Row {
        id: server.id.clone(),
        server: crate::settings::McpServer::of(
            Some(server.name.clone()),
            Some(server.url.clone()),
            server
                .headers
                .iter()
                .map(|header| header.name.clone())
                .collect(),
        ),
    }
}

/// And what is to become of the header values of every live declaration, by
/// its uuid, once a save has been written: what
/// [`crate::settings::Secrets::with_mcp_headers`] writes. `written` is the uuid
/// each of `sent` was written under.
///
/// Read off the declarations as they now stand rather than off `sent`, so that
/// the two halves of one cannot come apart: a header whose name was blank, or
/// one written twice, is one header or none by the time the record holds it —
/// see [`crate::settings::McpServer::of`] — and a secret written under a name
/// no declaration carries would be one nothing could ever send or take away.
///
/// A declared header the page said nothing about is kept, and so is every
/// header of a declaration the page did not send — one merged from another
/// device after it was read: keeping is what every other untouched value does.
fn header_actions(
    declared: &[crate::settings::McpServer],
    written: &[Option<String>],
    sent: &[McpServerEdit],
) -> Vec<(String, Vec<(String, crate::settings::HeaderValue)>)> {
    declared
        .iter()
        .filter_map(|declared| {
            let uuid = declared.key()?;
            let sent = written
                .iter()
                .zip(sent)
                .find(|(written, _)| written.as_deref() == Some(uuid))
                .map(|(_, sent)| sent);

            let headers = declared
                .headers()
                .iter()
                .map(|header| {
                    let wanted = sent
                        .and_then(|sent| {
                            sent.headers.iter().find(|edit| edit.name.trim() == header)
                        })
                        .map(|edit| match &edit.value {
                            HeaderEdit::Keep => crate::settings::HeaderValue::Keep,
                            HeaderEdit::Set { value } => {
                                crate::settings::HeaderValue::Set(value.clone())
                            }
                            HeaderEdit::Clear => crate::settings::HeaderValue::Clear,
                        })
                        .unwrap_or(crate::settings::HeaderValue::Keep);

                    (header.clone(), wanted)
                })
                .collect();

            Some((uuid.to_owned(), headers))
        })
        .collect()
}

/// And the other way round, for the read: a declaration as the section draws
/// its row, its record's uuid with it.
fn as_declared_row(
    server: &crate::settings::McpServer,
    secrets: &crate::settings::Secrets,
) -> McpServer {
    McpServer {
        id: server.key().unwrap_or_default().to_owned(),
        name: server.name().unwrap_or_default().to_owned(),
        url: server.url().unwrap_or_default().to_owned(),
        // The names of its headers, each saying whether anything is kept to
        // send in it, and no part of a value: that is what the token's own view
        // gives of the token, and the whole of why the two directions of this
        // section are different shapes.
        headers: server
            .headers()
            .iter()
            .map(|header| McpHeader {
                name: header.clone(),
                set: server
                    .key()
                    .and_then(|key| secrets.mcp_header(key, header))
                    .is_some(),
            })
            .collect(),
    }
}

/// What is wrong with the rows a save is asking for, one entry per row at
/// fault, and empty where there is nothing wrong with any of them — a new
/// name checked against every live record — see
/// [`crate::replicating::mcp_servers::refusals`], which is where that is
/// decided.
fn server_refusals(
    live: &[crate::settings::McpServer],
    rows: &[crate::replicating::mcp_servers::Row],
    removed: &[String],
) -> Vec<ServerRefused> {
    crate::replicating::mcp_servers::refusals(live, rows, removed)
        .into_iter()
        .map(|(at, trouble)| {
            let (field, why) = match trouble {
                crate::settings::ServerTrouble::Name(why) => (ServerField::Name, why),
                crate::settings::ServerTrouble::Url(why) => (ServerField::Url, why),
            };

            ServerRefused {
                server: at as u32,
                field,
                why,
            }
        })
        .collect()
}

/// The sizes a save is asking for that are not sizes, one entry per language at
/// fault, and empty where there is nothing wrong with any of them.
///
/// **Only a size that changed.** A word already in `config.yaml` that is not a
/// size is a hand-edit's, and the page sends it back as it stands on every save
/// about something else — so refusing it would turn down a tick over a field
/// nobody touched. The pane says what is wrong with that one instead, and the
/// store is held to its default meanwhile — see
/// [`crate::languages::Descriptor::size`].
///
/// A blank is nothing configured rather than a size of nothing, so it is never
/// refused: clearing the field is how the default is asked for back.
fn size_refusals(written: &crate::languages::Languages, sent: &[LanguageEdit]) -> Vec<SizeRefused> {
    sent.iter()
        .filter_map(|language| {
            let size = language.size.trim();

            if size.is_empty() {
                return None;
            }

            let unchanged = written
                .get(&language.name)
                .and_then(crate::languages::Descriptor::size_configured)
                == Some(size);

            if unchanged {
                return None;
            }

            let why = crate::languages::bytes(size).err()?;

            Some(SizeRefused {
                language: language.name.clone(),
                why,
            })
        })
        .collect()
}

/// What is wrong with the rules a save is asking for, one entry per row at
/// fault, and empty where there is nothing wrong with any of them.
///
/// Every row rather than the first: the page draws the error at the row, so a
/// human who mistyped two patterns should be told about two of them rather than
/// finding the second after fixing the first.
fn refusals(rules: &[crate::settings::IgnoreRule]) -> Vec<RuleRefused> {
    rules
        .iter()
        .enumerate()
        .filter_map(|(at, rule)| {
            let (field, why) = match rule.trouble()? {
                RuleTrouble::Empty => (
                    None,
                    "A rule with neither field would ignore every comment. Give it an \
                     author, a body, or both."
                        .to_owned(),
                ),
                RuleTrouble::Author(why) => (Some(RuleField::Author), why),
                RuleTrouble::Body(why) => (Some(RuleField::Body), why),
            };

            Some(RuleRefused {
                // Saturating rather than wrapping, because a row that pointed
                // at the wrong one would be worse than a row that points at the
                // last: a list this long is a request nobody typed.
                rule: u32::try_from(at).unwrap_or(u32::MAX),
                field,
                why,
            })
        })
        .collect()
}

/// The last four characters of a token, or the fewer there are.
///
/// By character rather than by byte: a hand-edited file may hold anything at
/// all, and slicing a string in the middle of a character is a panic in a
/// settings page.
fn last_four(token: &str) -> String {
    let characters: Vec<char> = token.chars().collect();
    let from = characters.len().saturating_sub(4);

    characters[from..].iter().collect()
}

/// Which directory a path field is asking about, which is the whole of what
/// one asks.
///
/// The path is optional because a field standing empty is where a browse
/// begins, and an empty one is read as no path at all: `?path=` is what a
/// cleared input sends, and it names the same nothing.
///
/// Shared with Code's folder read, which asks the same one thing of a different
/// reading — see [`folder`], where no path is a path under no root rather than
/// a browse's starting point.
#[derive(Debug, serde::Deserialize)]
struct Browsing {
    path: Option<String>,
}

/// `GET /api/ui/directories?path=<path>` — what one directory holds, for the
/// dropdown a path field browses with.
///
/// One directory per request and no walking: the field asks again for every
/// level somebody drills into, so a browse costs one `read_dir` at a time
/// whatever is under it.
///
/// Every refusal is a named outcome in the body rather than a status, the way
/// registering a Repo refuses: a path that is relative, missing, not a
/// directory or unreadable is a line the dropdown draws where its rows would be.
/// Most of them are the ordinary state of a field halfway through being typed
/// into.
///
/// Nothing bounds where the ask may look but what the server can read, and an
/// ask with no path at all opens on a home: the service's own, or the login
/// user's on an **Annex** — see [`crate::browsing`], where that one rule is.
async fn directories(
    State(state): State<AppState>,
    Query(browsing): Query<Browsing>,
) -> HttpResponse {
    let path = browsing
        .path
        .filter(|path| !path.is_empty())
        .map(std::path::PathBuf::from);

    // Whether this device is an Annex, which is the whole of what the browse
    // wants state for: an Annex is told so in its own `config.yaml` by the
    // Keeper that wrote it, and nothing about a directory could say it.
    let kept = state.settings.config().kept_by().is_some();

    // Off the runtime: opening a directory is a read, and so is asking each of
    // its entries what it is.
    match tokio::task::spawn_blocking(move || crate::browsing::list(path, kept)).await {
        Ok(listing) => Json(listing).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "listing a directory failed");
            unavailable("The directory couldn't be listed.")
        }
    }
}

/// `GET /api/ui/onboarding` — whether this Verkstead can do anything yet: the
/// mode, the machine it is standing on, and what is missing from it.
///
/// **Probed on every read**, like the reading below it and for the same reason:
/// what it answers changes whenever somebody installs something in a terminal,
/// and a cached one would be a wizard that had to be reloaded to notice. The
/// probes are a `PATH` walk and one trivial `bwrap`, and the page asks only
/// while a step is unmet — so nothing here runs while nobody is looking.
///
/// **Except the mode**, which is the verdict this server reached at startup and
/// is not a reading at all. See [`crate::onboarding`], where the whole of that
/// difference is written down.
async fn onboarding(State(state): State<AppState>) -> HttpResponse {
    match state.onboarding.read(&state.pool, &state.settings).await {
        Ok(reading) => Json(reading).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading the onboarding objective failed");
            unavailable("What this machine is missing couldn't be read.")
        }
    }
}

/// `GET /api/ui/onboarding/git` — what this machine can offer the wizard's last
/// step, for whatever Verkstead has not been told.
///
/// Its own read rather than a part of the one above, and asked for by the step
/// that has the fields: the probes are two `git config` runs and a `gh`, and
/// one of the three values is a GitHub token — none of which belongs in a
/// payload the page re-reads every ten seconds and the workbench asks for at
/// every start. A field Verkstead already holds a value for is not prefilled at
/// all, which is what keeps a configured token out of this entirely.
async fn onboarding_git(State(state): State<AppState>) -> HttpResponse {
    match state
        .onboarding
        .prefill(&state.settings, &state.github)
        .await
    {
        Ok(prefill) => Json(prefill).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading what the git step could be prefilled with failed");
            unavailable("This machine couldn't be asked what to fill the fields with.")
        }
    }
}

/// `POST /api/ui/onboarding/install` — install the ticked rows.
///
/// **It returns as soon as the run is going.** What is on the other side of the
/// press is a password dialog somebody has to read and a package manager that
/// takes as long as it takes, so what this answers with is the reading made
/// again — the run on it, at nothing done of however many were ticked — and the
/// install screen polls from there. See [`crate::onboarding::install`], where
/// the run is.
///
/// **Refused in two ways, and both of them are 409.** A press when the wizard
/// is not the page there is — a Verkstead that came up with the objective met,
/// or one whose wizard has finished — is a press nobody made from a wizard, and
/// what it would do is install software on somebody's machine behind a password
/// dialog. And a press while a run is going is the same press twice: the run
/// that is already there is the answer.
async fn onboarding_install(
    State(state): State<AppState>,
    Json(press): Json<InstallPress>,
) -> HttpResponse {
    // With this device, which the Annex a ticked WSL row makes is told of and
    // is booted and linked by.
    match state
        .onboarding
        .install(&state.settings, press.dependencies, state.devices.as_ref())
        .await
    {
        Ok(()) => onboarding(State(state)).await,
        Err(Refusal::Over) => refused(
            StatusCode::CONFLICT,
            ApiError::new("The setup wizard is over, so there's nothing here to install."),
        ),
        Err(Refusal::Going) => refused(
            StatusCode::CONFLICT,
            ApiError::new("An install is already running."),
        ),
    }
}

/// `POST /api/ui/onboarding/install/cancel` — stop the run where it can be
/// stopped.
///
/// The unit under way finishes and the units after it are skipped, their rows
/// reading *cancelled*: a package manager that is already unpacking is left to
/// finish, because a machine half way through an install is worse than one that
/// finished the install nobody wanted any more.
///
/// Refused for nothing, and it answers with the reading either way: a press
/// about a run that ended while it was in flight changes nothing, and the
/// reading is what says so.
async fn onboarding_install_cancel(State(state): State<AppState>) -> HttpResponse {
    state.onboarding.cancel();

    onboarding(State(state)).await
}

/// `POST /api/ui/onboarding/finished` — the wizard's last Next: onboarding
/// mode is off for the rest of this run.
///
/// **It writes nothing.** The author and the token were saved through the
/// settings save a moment before, and the Profile through the profile create
/// before that; what this changes is a flag beside the startup verdict — see
/// [`crate::onboarding`], where why it is not written down is set out. The next
/// start reaches its own verdict off a machine that now has what it was
/// missing.
///
/// Answered with the reading made again — the mode now off — because that
/// reading is what says which app the browser is holding: the page that pressed
/// this has the answer without a second ask, and its next URL is a page again.
async fn onboarding_finished(State(state): State<AppState>) -> HttpResponse {
    state.onboarding.finished();

    onboarding(State(state)).await
}

/// `GET /api/ui/remote` — what this machine's Tailscale is doing, and whether
/// the tailnet name is in front of the workbench.
///
/// Read off the machine on every request rather than held: what it answers
/// changes whenever somebody runs `tailscale up` or `tailscale serve` in a
/// terminal, and a cached reading would be a pane that had to be loaded twice
/// to tell the truth. Two short commands, and the pane is opened rarely.
///
/// Never a refusal. Every way the reading can fail is one of the states it
/// answers with — no `tailscale` at all, a daemon that would not answer, an
/// answer this build cannot read — because each of them is a different sentence
/// the pane has to put in front of the human. See [`crate::remote`].
async fn remote(State(state): State<AppState>) -> HttpResponse {
    let view: RemoteView = state.remote.reading().await;

    Json(view).into_response()
}

/// `POST /api/ui/remote/serve` — put this machine's tailnet name in front of the
/// workbench, or take it off again.
///
/// What comes back is the machine read again, so the switch settles where the
/// machine actually is rather than where the press meant to put it: a serve that
/// did not take reads as off, which is the truth and the only thing worth
/// drawing.
///
/// Never a refusal either, for the reason the read above is never one. Tailscale
/// denies a serve from a process that is neither root nor the tailnet's
/// operator, and that is not a failure to report but a sentence to put in front
/// of the human — the line that grants it, for this machine's own user, with the
/// next press as the re-try. See [`crate::remote`].
async fn press_serve(State(state): State<AppState>, Json(edit): Json<ServeEdit>) -> HttpResponse {
    let pressed: ServePress = state.remote.press(edit.on).await;

    Json(pressed).into_response()
}

/// `POST /api/ui/remote/key` — a new Workbench Key over the old one, which is
/// **Reset key** on the Remote access pane.
///
/// The whole of taking a link back. There is no list of devices and no expiry,
/// so what logs a lost phone out is the secret it holds ceasing to be the
/// secret: everything that was let in by the old link meets a 401 on its next
/// request, and the QR code and the copyable link on the pane redraw on the
/// new one.
///
/// **The browser that pressed it is let back in by the answer**, which is what
/// the `Set-Cookie` is for. A reset made from a phone on the tailnet is a reset
/// made from the only device that could reach this server at all, and one that
/// logged that device out along with the rest would be a press that locks
/// somebody out of their own workbench with nothing but the Data Directory to
/// get back in through. Every *other* device is out, which is what the press is
/// for.
///
/// What comes back is the machine read again, exactly as the serve switch's
/// press answers — the link is a field of that reading, so the pane draws the
/// new one from the answer rather than asking a second time.
///
/// A router standing behind no gate has no key to re-issue, which is every
/// router but the served one: it is refused rather than quietly answering a
/// reading, because a Reset that reset nothing is the one answer this press
/// must never give. See [`crate::key`].
async fn reset_key(State(state): State<AppState>) -> HttpResponse {
    let Some(key) = state.key.clone() else {
        return unavailable("This server holds no workbench key to reset.");
    };

    // Off the runtime's own threads, the way every other write to the Data
    // Directory is: it is a read of the operating system's randomness and a
    // write to a file, and neither of them is anything to hold an executor on.
    let written = tokio::task::spawn_blocking({
        let key = key.clone();

        move || key.reissue()
    })
    .await;

    if !matches!(written, Ok(Ok(()))) {
        tracing::error!(outcome = ?written, "re-issuing the workbench key failed");
        return unavailable("The workbench key couldn't be re-issued.");
    }

    let view: RemoteView = state.remote.reading().await;

    ([(SET_COOKIE, key.set_cookie())], Json(view)).into_response()
}

/// `GET /api/ui/remote/banner` — whether the human is done with the banner that
/// points at the Remote access section.
///
/// Asked by every Conversation page on load, which is what makes it worth
/// keeping on the server at all: the banner is drawn at a desk and points at a
/// phone, so a dismissal held in the browser it was pressed in would meet the
/// human again on the device it had just sent them to.
///
/// One row read, and nothing about any Conversation in it. Which Conversation
/// draws the banner is the page's own question — a grilling with a session
/// running and no Question Set on its Timeline yet — and this is the one answer
/// that silences it on all of them.
async fn remote_banner(State(state): State<AppState>) -> HttpResponse {
    match store::remote_banner_dismissed(&state.pool).await {
        Ok(dismissed) => Json(RemoteBanner { dismissed }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading whether the Remote access banner was dismissed failed");
            unavailable("The banner's dismissal couldn't be read.")
        }
    }
}

/// `POST /api/ui/remote/banner` — and saying they are.
///
/// A press rather than a position, unlike the archived switch this is written
/// beside: nothing anywhere puts the banner back, so there is nothing for a
/// body to say. Answered with the flag as it now stands, so the page that
/// pressed it holds the truth without a second ask.
///
/// Idempotent. A second press says what the first one said, which is not
/// something to refuse.
async fn dismiss_remote_banner(State(state): State<AppState>) -> HttpResponse {
    match store::dismiss_remote_banner(&state.pool).await {
        Ok(()) => Json(RemoteBanner { dismissed: true }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "dismissing the Remote access banner failed");
            unavailable("The banner couldn't be dismissed.")
        }
    }
}

/// `GET /api/ui/devices` — this device and every other in its cluster, which is
/// the **Devices** section of the Remote access pane (ADR-0020).
///
/// **The same answer a peer reads, told to the browser instead.** A stranger
/// asks the identity endpoint on the peer listener; the browser cannot, that
/// listener presenting a certificate nothing but another Verkstead has a reason
/// to trust — so the reading is assembled again over here rather than the
/// workbench dialling its own peer port to ask itself who it is. See
/// [`crate::device::Devices`].
///
/// Read off the machine on every request rather than held, exactly as the
/// Tailscale reading above it is and for the same reason: a laptop moves
/// between the LAN and the tailnet, and an address remembered from a start
/// weeks ago is one a peer would dial into nothing.
///
/// Refused on a router that was never given an identity, which is every router
/// but the served one — a device is invented in a Data Directory, and one with
/// nowhere to have invented it has nothing to answer for. The same judgement
/// **Reset key** makes about a router standing behind no gate: an answer about
/// a device that does not exist is the one answer this must not give.
async fn devices(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    listed(&state, &devices).await
}

/// `POST /api/ui/devices/this/update` — **Update** on this device's own row:
/// the desktop app is asked to take it onto the latest stable release, and the
/// row reads *updating…* from the answer on (ADR-0027, *A device updates
/// itself*). Answered with the Devices section read again.
///
/// **Refused by name on an install that can't update itself** — nix, a
/// checkout, or a server the desktop app didn't start — which is never asked
/// to try. A press while one is going is taken, and reads the one there is.
async fn update_this(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    if let Some(why) = crate::updating::refusal(devices.install(), "This device") {
        return refused(StatusCode::CONFLICT, ApiError::new(why));
    }

    if devices.updating().begin() {
        state.nudges.announce(Nudge::Devices);
    }

    listed(&state, &devices).await
}

/// How far the desktop app's Update has got, as it reports it.
#[derive(Debug, serde::Deserialize)]
struct Progressed {
    /// How much of the release is down, as a whole percentage.
    percent: u8,
}

/// `POST /api/ui/devices/this/update/progress` — the desktop app's report of
/// how much of the release electron-updater has downloaded, which the row
/// draws beside *updating…*. Answered with nothing; a report with no Update
/// going is dropped, and said.
///
/// No Nudge: the row polls while it reads *updating…*, and a download says
/// this many times a second.
async fn update_progressed(
    State(state): State<AppState>,
    Json(progressed): Json<Progressed>,
) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    if !devices.updating().progressed(progressed.percent) {
        tracing::info!(
            percent = progressed.percent,
            "the desktop app reported an Update's progress with no Update going, so it is dropped"
        );
    }

    StatusCode::NO_CONTENT.into_response()
}

/// Why the desktop app's Update didn't take this device onto the release, as
/// it reports it.
#[derive(Debug, serde::Deserialize)]
struct Failed {
    /// The updater's own reason, or the app's for a relaunch on the wrong
    /// version.
    why: String,
}

/// `POST /api/ui/devices/this/update/failed` — the desktop app's report that
/// this device's Update failed: the row leaves *updating…* for its trouble
/// line, carrying the reason, and the device stays on its version (ADR-0027:
/// no rollback). Taken with no Update going too, which is a relaunch that came
/// up on another version than the one it handed over to. Raises one
/// notification naming this device. Answered with nothing.
async fn update_failed(State(state): State<AppState>, Json(failed): Json<Failed>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    // And the human's devices told, once, in the row's own line with this
    // device named as its members name it (Set 1416).
    if devices.updating().failed(&failed.why)
        && let Some(line) = devices.updating().trouble_naming(&devices.name())
    {
        crate::push::mentioned(
            &state.pool,
            crate::push::Word::NotUpdated {
                name: devices.name(),
                line,
            },
        );
    }
    state.nudges.announce(Nudge::Devices);

    StatusCode::NO_CONTENT.into_response()
}

/// `GET /api/ui/components` — what this machine has installed beyond what the
/// wizard checks: the **Annex**'s row, on a Keeper with a way of having one,
/// and `{"annex": null}` everywhere else, which is what says the settings page
/// draws no Components card (ADR-0024).
///
/// **Read on every request and booting nothing** — see
/// [`crate::annex::booting::Annexed::reading`]: the probe reads WSL's own list,
/// the version is the one held since the Keeper booted the box, and the disk is
/// a file's size on this machine.
async fn components(State(state): State<AppState>) -> HttpResponse {
    let annexed = state
        .devices
        .as_ref()
        .and_then(|devices| Some((devices.annexed()?.clone(), devices.annex_trouble())));

    let Some((annexed, trouble)) = annexed else {
        return Json(ComponentsView { annex: None }).into_response();
    };

    match tokio::task::spawn_blocking(move || annexed.reading(trouble)).await {
        Ok(annex) => Json(ComponentsView { annex: Some(annex) }).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "reading this machine's components failed");
            unavailable("What this machine has installed couldn't be read.")
        }
    }
}

/// `POST /api/ui/components/install` — **Install** on the Components pane's
/// Annex row: the wizard's install run for the WSL row alone (ADR-0024).
///
/// **The wizard's press in everything but the gate.** The same plan, the same
/// units and the same run, answered with the same reading — so the pane draws
/// the install screen and the hint screen off what the wizard draws them off.
/// What it does not ask is whether the wizard is the page there is: a machine
/// that skipped the row at setup is pressing for it from the settings page,
/// long after.
///
/// **Refused while any run is going**, as the wizard's is: one run at a time,
/// and the pane reads the one already there.
async fn install_annex(State(state): State<AppState>) -> HttpResponse {
    match state
        .onboarding
        .annex(&state.settings, state.devices.as_ref())
        .await
    {
        Ok(()) => onboarding(State(state)).await,
        // The one refusal this press has: the wizard being over is what it is
        // for.
        Err(Refusal::Going | Refusal::Over) => refused(
            StatusCode::CONFLICT,
            ApiError::new("An install is already running."),
        ),
    }
}

/// `POST /api/ui/components/update` — **Update** on the Components pane's
/// Annex row: the box's inputs moved, every one but `nixos-wsl`, and the box
/// rebuilt and linked again in the background (ADR-0024). Answered with the
/// Components reading, which reads *updating* from here until it is linked.
///
/// **Refused while a session runs in the Annex**, naming the Conversation —
/// see [`crate::annex::booting::Annexed::update`]. A press while an Update or
/// the start's re-pin is going is taken, and reads the one there is.
async fn update_annex(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return refused(
            StatusCode::NOT_FOUND,
            ApiError::new("There's no annex on this machine to update."),
        );
    };

    let Some(annexed) = devices.annexed().cloned() else {
        return refused(
            StatusCode::NOT_FOUND,
            ApiError::new("There's no annex on this machine to update."),
        );
    };

    match annexed.update(devices).await {
        Ok(()) => components(State(state)).await,
        Err(why) => refused(StatusCode::CONFLICT, ApiError::new(why)),
    }
}

/// `GET /api/ui/devices/discovered` — the devices nobody has typed an address
/// for, which is the **Discovered** list under those rows (ADR-0020,
/// *Discovery*).
///
/// **A reading of its own rather than a field of the one above**, and that is
/// what it is for: a browse hears something every few seconds, and a list
/// arriving on the same answer as the membership would be the cluster's own rows
/// replaced each time the LAN said anything. What a found device re-reads is
/// this, and nothing else.
///
/// **And asking for it is what holds the browse open.** It starts on the first
/// read and is dropped once nothing has read it for a spell — a phone that
/// closes a tab says nothing, so the reading being read is the only thing there
/// is to govern it by, and an open pane asks again on an interval inside that
/// spell to say it is still there. Which also means the first read of a cold
/// browse is empty or short: the rows arrive over the seconds after it, each
/// announced as [`Nudge::Discovered`] — see [`crate::discovery::Browse`].
///
/// Refused where there is no identity, for [`devices`]'s reason: the three kinds
/// of device this list leaves out include this device itself, and a server that
/// cannot say which device it is cannot leave it out.
async fn discovered(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    match devices.discovered().await {
        Ok(found) => Json(found).into_response(),
        Err(why) => unavailable(&format!(
            "The devices this one has heard of couldn't be read: {why:#}."
        )),
    }
}

/// `POST /api/ui/devices/joins` — **Add**: ask the device at an address to let
/// this one into its cluster (ADR-0020, *The join*).
///
/// **The one thing on the Remote access pane that is configured rather than
/// read**, which is the departure Unlink makes beside it and Remove on a Repo
/// made before either. Everything else on that pane is the machine read again.
///
/// A press rather than a save, like the serve switch above and for its reason:
/// what it changes is not a setting on this machine but the state of another
/// one — and what it answers with is the section read again, so the pending row
/// it leaves behind arrives out of this answer rather than out of a second
/// request.
///
/// **An address that answered nothing is not this server's failure**, so it is
/// not said as one: a machine that is off, an address nobody is at, a Verkstead
/// too old to have the route, a Verkstead that refused — all of them are the far
/// end, and what the human can do about each of them is different. So the
/// refusal carries what went wrong in the words the dial put it in, for the pane
/// to draw under the box.
async fn add_device(State(state): State<AppState>, Json(new): Json<NewJoin>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to link with.");
    };

    if new.address.trim().is_empty() {
        return refused(
            StatusCode::BAD_REQUEST,
            ApiError::new("Type an address to ask at."),
        );
    }

    if let Err(why) = devices.add(&new.address).await {
        tracing::info!(address = %new.address, %why, "a request to link was not made");

        return refused(StatusCode::BAD_GATEWAY, ApiError::new(format!("{why:#}")));
    }

    moved(&state, &devices).await
}

/// `POST /api/ui/devices/discovered/{device}/add` — **Add** on a discovered row,
/// which is the same **Join** with nothing typed (ADR-0020, *Discovery*).
///
/// **The device rather than an address**, because a discovery found a list of
/// them: the server dials every address the row holds in the order it found them
/// and posts the join at the first that answers — see
/// [`crate::device::Devices::add_found`]. A browser that picked one of them would
/// be choosing between addresses it knows nothing about.
///
/// **It answers with the Devices section read again**, the way the typed press
/// above does, so the pending row it leaves arrives out of this answer. And the
/// Discovered list is announced as moved either way: a device a join is pending
/// for is one that list leaves out, and a device that answered nowhere is one it
/// has forgotten — so the row goes from every open pane rather than only from the
/// one that pressed.
///
/// **A press on a row whose device has gone is the far end's story rather than
/// this server's**, so it is refused as the typed press is and in the words the
/// dial put it in, naming the device the row drew.
async fn add_found(State(state): State<AppState>, Path(device): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to link with.");
    };

    let pressed = devices.add_found(&device).await;

    // Announced here rather than by either half of the press, this being the one
    // place that knows a press was made at all.
    state.nudges.announce(Nudge::Discovered);

    if let Err(why) = pressed {
        tracing::info!(%device, %why, "a request to link with a device this one found was not made");

        return refused(StatusCode::BAD_GATEWAY, ApiError::new(format!("{why:#}")));
    }

    moved(&state, &devices).await
}

/// `POST /api/ui/devices/annexes` — link this device's **Annex** by the
/// **Keeper's Join** (ADR-0024).
///
/// **No page presses this.** A Keeper calls it at its own start, which is why it
/// is idempotent — see [`crate::device::Devices::keep`]. It answers with the
/// Devices section read again all the same, the way every press beside it does,
/// so the Annex's row arrives out of the answer.
///
/// An Annex that could not be linked is refused in the words the link put it in:
/// a certificate that is not the one in its `device.pem`, a Data Directory with
/// no certificate in it, or an Annex not answering yet.
async fn keep_annex(State(state): State<AppState>, Json(new): Json<NewAnnex>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to keep an Annex with.");
    };

    if let Err(why) = devices
        .keep(
            std::sync::Arc::new(std::path::PathBuf::from(&new.data_dir)),
            &new.address,
            new.keeper_at.as_deref(),
        )
        .await
    {
        tracing::info!(
            data_dir = %new.data_dir,
            address = %new.address,
            %why,
            "an Annex was not linked",
        );

        return refused(StatusCode::BAD_GATEWAY, ApiError::new(format!("{why:#}")));
    }

    moved(&state, &devices).await
}

/// `POST /api/ui/devices/joins/{request}/cancel` — **Cancel** on a pending row,
/// and **Dismiss** on one whose ten minutes have run out.
///
/// One route for the two because they are one act at two moments — see
/// [`crate::device::Devices::take_back`], which is also where a second press
/// being nothing new is settled. It answers with the section read again, the way
/// the press above does.
async fn cancel_join(State(state): State<AppState>, Path(request): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    if let Err(why) = devices.take_back(&request).await {
        return unavailable(&format!("The request couldn't be taken back: {why:#}."));
    }

    moved(&state, &devices).await
}

/// `POST /api/ui/devices/members/{device}/update` — **Update** on a member's
/// row: the member is told to update itself, and its row reads *updating…*
/// from the answer on, or the line saying why not — refused by name, or
/// unreachable and so not updated (ADR-0027, *A device updates itself*). See
/// [`crate::updating::members`]. Answered with the Devices section read again,
/// whatever the member made of it.
///
/// **Refused on an Annex**, which follows its Keeper's release, and on a
/// device that is no member — neither is told anything.
async fn update_member(State(state): State<AppState>, Path(device): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    match crate::updating::members::tell(&state, &devices, &device).await {
        Ok(()) => {}

        Err(Untold::NoSuchMember) => {
            return refused(
                StatusCode::NOT_FOUND,
                ApiError::new("That device isn't linked to this one."),
            );
        }

        Err(Untold::Annex { name }) => {
            return refused(
                StatusCode::CONFLICT,
                ApiError::new(format!(
                    "{name} is an annex, so it's updated with its keeper."
                )),
            );
        }

        Err(Untold::Unreadable(why)) => {
            return unavailable(&format!(
                "The devices this one is linked to couldn't be read: {why:#}."
            ));
        }
    }

    listed(&state, &devices).await
}

/// `POST /api/ui/devices/all/update` — **Update all**, on the Update Notice's
/// banner: every member that can be updated is told at once, and this device
/// updates last, once each is back or has a line (ADR-0027). Run by this
/// server to its end — see [`crate::updating::members::all`] — and answered at
/// once with the Devices section read again, `updating_all` set. A press while
/// one is going reads the one there is.
async fn update_all(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    if crate::updating::members::all(&state, &devices) {
        state.nudges.announce_here(Nudge::Devices);
    }

    listed(&state, &devices).await
}

/// `POST /api/ui/devices/members/{device}/unlink` — **Unlink**: take a device
/// out of this cluster, for everybody (ADR-0020, *A cluster is a membership*).
///
/// **The second of the two departures the Remote access pane makes** from
/// *nothing is confirmed twice, everything is read rather than configured* —
/// Add above is the first — and it departs for the reason Remove on a Repo
/// does: it cannot be taken back. The asking is the browser's, over the page,
/// and by the time this is called the human has already said yes.
///
/// **Not a failure when the far ends cannot be reached.** The press is about
/// this cluster rather than about a call: the device is dropped here, every
/// member that answers is told, and the ones that do not are owed the telling
/// — so this answers with the section read again rather than with what some
/// third machine made of it. See [`crate::device::Devices::unlink`].
///
/// **Refused by name on an Annex, and on an Annex's own Keeper** (ADR-0024):
/// the membership is the Keeper's, and nothing is forgotten anywhere.
async fn unlink_device(State(state): State<AppState>, Path(device): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    // Whether the press takes a member out, rather than one already gone: only
    // a device that leaves now has what it kept handed on by this press.
    let leaving = devices
        .membership()
        .rows()
        .await
        .is_ok_and(|members| members.iter().any(|member| member.device == device));

    match devices.unlink(&device).await {
        Ok(()) => {
            if leaving {
                inherited(&state, &device).await;
            }
        }

        Err(Unlinkable::Annex { name, keeper }) => {
            return refused(
                StatusCode::CONFLICT,
                ApiError::new(format!(
                    "{name} is the annex of {keeper}, so it can't be unlinked."
                )),
            );
        }

        Err(Unlinkable::Keeper { name }) => {
            return refused(
                StatusCode::CONFLICT,
                ApiError::new(format!(
                    "{name} is this device's keeper, so it can't be unlinked."
                )),
            );
        }

        Err(Unlinkable::Failed(why)) => {
            return unavailable(&format!("The device couldn't be unlinked: {why:#}."));
        }
    }

    moved(&state, &devices).await
}

/// Name this device the **Heir** of `left`, which the press has just unlinked
/// (ADR-0029, *A roadmap's home outlives its device*): every roadmap stage born
/// on it, wherever its live copy is, reports here from now on, and a finish
/// over there asks here whether it may join.
///
/// The device that unlinks rather than any other, because the press is the one
/// moment somebody is acting on the leaving, and one device naming one heir is
/// one answer the whole cluster reads. Said in the log alone: a device that
/// kept no roadmap leaves nothing anybody would notice inherited.
async fn inherited(state: &AppState, left: &str) {
    match store::name_heir(&state.pool, &state.device, left, &state.device).await {
        Ok(_) => {
            tracing::info!(
                left,
                "a device was unlinked, and this device keeps whatever roadmaps it kept",
            );

            state.nudges.announce(Nudge::Heirs);
        }
        Err(error) => {
            tracing::error!(error = ?error, left, "naming this device the heir of a device it unlinked failed");
        }
    }
}

/// `GET /api/ui/devices/asking` — every device asking to be let into this one's
/// cluster, which is what the confirmation modal is drawn from (ADR-0020, *The
/// join*).
///
/// **Read by the shell rather than by a page.** A join arrives while somebody is
/// reading a Transcript, and the question is theirs to answer wherever they are
/// — so this is asked by the one thing that is drawn over every page, beside the
/// toast layer, and the Nudge that says the joins moved is what makes it ask
/// again.
///
/// A request whose ten minutes have run out is not in the answer. Which is what
/// takes the modal down when nobody pressed anything: the page reads this again
/// and the question it was holding open is not in it — see
/// [`crate::peer::joining::Joins::asking`].
async fn asking(State(state): State<AppState>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    are_asking(&devices).await
}

/// `POST /api/ui/devices/asking/{request}/allow` — **Allow**: let the device
/// that asked into this one's cluster.
///
/// **One press, and the cluster is one device bigger everywhere.** It records
/// the asker as a member, settles the request, dials the asker back with this
/// device and every member it holds, and announces the asker to each of those
/// members over the link it already has to them — so nobody anywhere else is
/// asked to press anything. See [`crate::device::Devices::allow`], which is
/// also where a second press being nothing new is settled, and where a far end
/// that could not be reached is a line in this machine's log rather than a
/// press that failed.
async fn allow_join(State(state): State<AppState>, Path(request): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to link with.");
    };

    if let Err(why) = devices.allow(&request).await {
        return unavailable(&format!("The device couldn't be let in: {why:#}."));
    }

    settled(&state, &devices).await
}

/// `POST /api/ui/devices/asking/{request}/deny` — **Deny**: settle the request
/// and record nothing.
async fn deny_join(State(state): State<AppState>, Path(request): Path<String>) -> HttpResponse {
    let Some(devices) = state.devices.clone() else {
        return unavailable("This server holds no device identity to answer for.");
    };

    if let Err(why) = devices.deny(&request).await {
        return unavailable(&format!("The device couldn't be refused: {why:#}."));
    }

    settled(&state, &devices).await
}

/// What both presses answer with: the list read again, and every other open
/// workbench told the joins moved.
///
/// **The answer is for the workbench that pressed and the Nudge is for the rest
/// of them**, which is the arrangement every press on this pane makes — what
/// differs here is that there is a rest of them to tell: two workbenches may
/// both be showing the modal, and the one that did not press has to see it go.
/// Which is the same word a join arriving sends, because it is the same fact:
/// the joins moved, and a page reads them back.
async fn settled(state: &AppState, devices: &crate::device::Devices) -> HttpResponse {
    state.nudges.announce(Nudge::Joins);

    are_asking(devices).await
}

/// The devices asking, as the modal reads them: one reading, made at the moment
/// it is asked for.
async fn are_asking(devices: &crate::device::Devices) -> HttpResponse {
    let asking: Vec<AskingDevice> = match devices.asking().await {
        Ok(asking) => asking,
        Err(why) => {
            return unavailable(&format!(
                "The devices asking to link with this one couldn't be read: {why:#}."
            ));
        }
    };

    Json(asking).into_response()
}

/// What the three presses on the section answer with: the list read again, and
/// every other open workbench told the cluster moved.
///
/// **The answer is for the workbench that pressed and the Nudge is for the rest
/// of them**, which is the arrangement [`settled`] makes beside this and the one
/// every other way this section moves already made: a member naming a newcomer,
/// a member saying a device is out, and a member's renewed certificate each
/// announce [`Nudge::Devices`] as they land. A press made over here is the same
/// list moving, so it says the same word — and without it the one press that
/// takes a row away would be the only change a second workbench of the pressing
/// device went on drawing the old answer for, while every other device in the
/// cluster had it right. Re-reads in the viewer are the Nudge and nothing else;
/// nothing polls.
///
/// [`Nudge::Devices`] rather than [`Nudge::Joins`] for all three, Add and Cancel
/// included: a pending row is part of the reading the Devices section is drawn
/// from, and the joins this device is being *asked* — which is what the other
/// word names — have not moved.
async fn moved(state: &AppState, devices: &crate::device::Devices) -> HttpResponse {
    state.nudges.announce(Nudge::Devices);

    listed(state, devices).await
}

/// The Devices section as the pane reads it, which is what all of the above
/// answer with: one reading, made at the moment it is asked for.
///
/// **Each row tagged against the Update Notice's latest release** here, where
/// the check's verdict is to hand: a row behind it reads *update available*,
/// and with the check off or unanswered none does.
async fn listed(state: &AppState, devices: &crate::device::Devices) -> HttpResponse {
    let mut view: DevicesView = match devices.listing().await {
        Ok(view) => view,
        Err(why) => {
            return unavailable(&format!(
                "The devices this one is linked to couldn't be read: {why:#}."
            ));
        }
    };

    view.this_update_available = state.updates.newer(view.this.version.as_deref());
    (view.this_running, view.this_running_drafts) = running_here(state).await;
    for member in &mut view.members {
        member.update_available = state.updates.newer_than(member.identity.version.as_deref());
        member.update_release = state.updates.newer(member.identity.version.as_deref());
        (member.running, member.running_drafts) = state.merged.running_on(&member.identity.device);
    }

    Json(view).into_response()
}

/// What every session running on this device is running on: the branch of
/// each whose Conversation is called by it, in the sidebar's order, and how
/// many more are on a Draft — see [`crate::merging::settled`]. A store that
/// can't be read names none, which the card then reads as nothing running: the
/// restart still resumes whatever was.
async fn running_here(state: &AppState) -> (Vec<String>, u32) {
    let working = state.sessions.working();

    if working.is_empty() {
        return (Vec::new(), 0);
    }

    let conversations = match store::conversations(&state.pool, true).await {
        Ok(conversations) => conversations,
        Err(error) => {
            tracing::error!(error = ?error, "reading which Conversations run sessions failed");
            return (Vec::new(), 0);
        }
    };

    let mut named = Vec::new();
    let mut drafts = 0;

    for conversation in conversations
        .into_iter()
        .filter(|conversation| working.contains(&conversation.id))
    {
        let state = row_state(conversation.id, conversation.state);

        match crate::merging::settled(conversation.branch_named, state, conversation.naming) {
            true => named.push(conversation.branch),
            false => drafts += 1,
        }
    }

    (named, drafts)
}

/// `GET /api/ui/update` — whether a newer Verkstead has been released than
/// the one serving this page.
///
/// Answered out of memory and never a request made while the browser waits: the
/// server asks GitHub on its own schedule (see [`crate::updates`]) and this
/// hands over whatever it last concluded. A server that could not find out says
/// there is nothing to update to, which is also what a current one says — there
/// is nothing for the human to do about either.
async fn update(State(state): State<AppState>) -> HttpResponse {
    let notice: UpdateNotice = state.updates.notice();

    Json(notice).into_response()
}

/// There is no such Set to read. Worded with whatever was asked for, which for a
/// typed URL is not a number at all.
fn no_such_set(id: &str) -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new(format!("There is no question set {id}.")),
    )
}

/// There is no such Conversation to read. Worded like the Set's, and for the
/// same reason: what was asked for is what a typed URL held.
pub(crate) fn no_such_conversation(id: &str) -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new(format!("There is no conversation {id}.")),
    )
}

/// There is no such Repo to read the branches of. Worded like the two above,
/// and for their reason: what was asked for is what a URL held.
fn no_such_repo(id: &str) -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new(format!("There is no repo {id}.")),
    )
}

/// There is no such Capture on that Conversation's Timeline. Worded without
/// either id, unlike the two above: what was asked for is a pair, and a pair
/// that names nothing names nothing for more than one reason.
fn no_such_capture() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such capture."),
    )
}

/// And no such Transcript, which for the Capture's reason is worded without
/// either id — and for the Capture's reason again is about the Event rather
/// than about the lines: a session that said nothing has a Transcript with
/// nothing on it, and that is an answer rather than a refusal.
fn no_such_transcript() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such transcript."),
    )
}

/// And no such attached file — the pair names no row, or the row names a file
/// the directory no longer holds. Worded without either id for the Capture's
/// reason, and without telling the two apart because there is nothing different
/// for a reader to do about them.
fn no_such_attachment() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such file."),
    )
}

/// And no such Screen, which is the same question as no such Capture and
/// worded apart from it all the same: what was asked for is the terminal the
/// bytes were addressed to, and a reader who asked for that should be told
/// there is no such thing rather than about a record they did not ask about.
///
/// Shared with the socket a live one is watched over — see
/// [`crate::screen::attach`] — which refuses the same way for the same reason:
/// a session that is not running has no Screen to attach to.
pub(crate) fn no_such_screen() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such screen."),
    )
}

/// And no such terminal, which is a number that is not live: its shell has
/// exited, or this server never issued it.
///
/// Refused as a Screen's socket is, and without the fetch a Screen falls back on:
/// a terminal is memory only, so a number nothing is holding has no last grid to
/// show either.
pub(crate) fn no_such_terminal() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such terminal."),
    )
}

/// And no such commit — either the Conversation has no such Event, or the
/// repository no longer has the commit it names. Worded without either id for
/// the Capture's reason, and without telling the two apart because there is
/// nothing different for the human to do about them: the Event is not one this
/// server can show a diff for.
fn no_such_commit() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such commit."),
    )
}

/// And no backlog to open — no Conversation of that id, no Worktree left, or
/// nothing in it this can read as a list. Worded without telling them apart for
/// the commit's reason: there is nothing different for the human to do about
/// any of them.
fn no_such_backlog() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no backlog."),
    )
}

/// And no roadmap of that name to open — no Conversation, no Worktree left, or
/// nothing this branch wrote under that name that reads as a roadmap. Worded
/// without telling them apart for the backlog's reason.
fn no_such_roadmap() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no roadmap of that name."),
    )
}

/// And no such pull request — either the Conversation has no such Event, or the
/// Event is not one. Worded without either id for the Capture's reason.
fn no_such_pull_request() -> HttpResponse {
    refused(
        StatusCode::NOT_FOUND,
        ApiError::new("This conversation has no such pull request."),
    )
}

pub(crate) fn unavailable(message: &str) -> HttpResponse {
    refused(StatusCode::INTERNAL_SERVER_ERROR, ApiError::new(message))
}

/// A refusal, in the same shape the agent API refuses in: the viewer's fetches
/// then have one thing to read whichever half of the server answered.
pub(crate) fn refused(status: StatusCode, error: ApiError) -> HttpResponse {
    (status, Json(error)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The memory ceiling as the Sandbox pane is handed it: the figure
    /// somebody wrote in the box, the device's own default in the placeholder,
    /// and the flag between them saying which of the two a save puts back
    /// (ADR-0032).
    #[test]
    fn the_ceiling_the_pane_draws_is_the_figure_over_the_default() {
        let said_nothing = crate::settings::Config::read("").unwrap();
        let said_20g = crate::settings::Config::read("session_memory_ceiling: 20G\n").unwrap();

        let default = crate::sandbox::ceiling::said(crate::sandbox::ceiling::installed());

        let nobodys = memory_ceiling(crate::platform::Platform::Linux, &said_nothing)
            .expect("a Linux session is bounded");

        assert_eq!(nobodys.size, default, "the default, as a word to draw");
        assert!(!nobodys.size_configured, "and nobody chose it");
        assert_eq!(nobodys.default_size, default);
        assert!(!nobodys.size_unread);

        let somebodys =
            memory_ceiling(crate::platform::Platform::Linux, &said_20g).expect("a figure");

        assert_eq!(somebodys.size, "20G", "exactly as it was written");
        assert!(somebodys.size_configured);
        assert_eq!(
            somebodys.default_size, default,
            "with the default beside it"
        );
        assert!(!somebodys.size_unread);
    }

    /// And a figure a hand-edit wrote that is not a size comes back as written,
    /// flagged: the pane says what is in force under the field rather than
    /// redrawing somebody's typo as the default.
    #[test]
    fn a_ceiling_that_is_not_a_size_comes_back_as_written_and_flagged() {
        let config = crate::settings::Config::read("session_memory_ceiling: lots\n").unwrap();

        let drawn = memory_ceiling(crate::platform::Platform::Linux, &config)
            .expect("a Linux session is bounded whatever the file says");

        assert_eq!(drawn.size, "lots");
        assert!(drawn.size_configured);
        assert!(drawn.size_unread, "and nothing of it is in force");
    }

    /// And neither of the other two platforms has a ceiling to draw: a
    /// seatbelt and a Windows local account bound what a session reaches and
    /// not what it takes, so the pane draws no field at all.
    #[test]
    fn a_platform_that_bounds_no_memory_draws_no_ceiling() {
        let config = crate::settings::Config::read("session_memory_ceiling: 20G\n").unwrap();

        assert!(memory_ceiling(crate::platform::Platform::MacOs, &config).is_none());
        assert!(memory_ceiling(crate::platform::Platform::Windows, &config).is_none());
    }

    /// A name a quoted ASCII string cannot hold goes over both ways: the two
    /// characters stood in for in the old form, and the name itself in the other.
    ///
    /// Here rather than over a real attachment, because such a name is a file
    /// that never lands on every platform this runs on: Windows reserves `"`
    /// among nine others, so the upload refuses it there and the integration
    /// test in `tests/suite/attaching.rs` keeps to a name every filesystem can hold.
    /// What the header does with one is this function's own business either way.
    #[test]
    fn a_name_a_quoted_string_cannot_hold_goes_over_both_ways() {
        let said = disposition("résumé \"final\".pdf");

        assert!(
            said.contains(r#"filename="r_sum_ _final_.pdf""#),
            "the ASCII fallback, with the quotes stood in for: {said}",
        );
        assert!(
            said.contains("filename*=UTF-8''r%C3%A9sum%C3%A9%20%22final%22.pdf"),
            "and the name as it really is: {said}",
        );
    }

    /// And a backslash the same way, which is the other character a quoted
    /// string gives a meaning of its own to.
    #[test]
    fn a_backslash_is_stood_in_for_too() {
        let said = disposition(r"one\two.md");

        assert!(said.contains(r#"filename="one_two.md""#), "{said}");
        assert!(said.contains("filename*=UTF-8''one%5Ctwo.md"), "{said}");
    }

    /// A plain ASCII name is written once and percent-encoded the same, bar the
    /// punctuation RFC 8187 does not let through unescaped.
    #[test]
    fn a_plain_name_reads_the_same_both_ways() {
        let said = disposition("notes-2.md");

        assert_eq!(
            said,
            "attachment; filename=\"notes-2.md\"; filename*=UTF-8''notes-2.md",
        );
    }

    /// And each language says when its stores were last swept, as RFC 3339,
    /// and nothing where they have not been since the server started.
    #[test]
    fn the_languages_say_when_they_were_last_swept() {
        let sweeps = crate::eviction::Sweeps::default();
        let at = time::OffsetDateTime::from_unix_timestamp(1_790_847_000).unwrap();

        sweeps.swept(&[String::from("go")], at);

        let drawn = languages(
            crate::languages::built_in(),
            false,
            &crate::disk_use::DiskUse::default(),
            &sweeps,
        );
        let of = |name: &str| {
            drawn
                .iter()
                .find(|language| language.name == name)
                .unwrap()
                .swept
                .clone()
        };

        assert_eq!(of("go").as_deref(), Some("2026-10-01T09:30:00Z"));
        assert_eq!(of("node"), None);
    }

    /// The settings page's languages are drawn from the disk use as last
    /// measured, and drawing them while a measurement is held up part way
    /// answers at once: Rust's figure, measured, and every language after it
    /// not measured yet — never a read that waits for the walk.
    #[test]
    fn the_languages_are_drawn_without_waiting_on_a_measurement() {
        use std::sync::mpsc;

        let loaded = crate::languages::built_in();
        let disk_use = crate::disk_use::DiskUse::default();

        let stores: Vec<_> = loaded
            .iter()
            .filter(|(_, descriptor)| descriptor.names_a_store())
            .map(|(name, _)| (name.to_owned(), ()))
            .collect();

        let (started, starting) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let released = std::sync::Mutex::new(released);

        std::thread::scope(|scope| {
            scope.spawn(|| {
                disk_use.measuring_with(&stores, |_| {
                    started.send(()).unwrap();
                    released.lock().unwrap().recv().unwrap();
                    crate::disk_use::Held::whole(2048)
                });
            });

            // Rust measured, and Go's walk held up where it is.
            starting.recv().unwrap();
            release.send(()).unwrap();
            starting.recv().unwrap();

            let drawn = languages(
                loaded,
                false,
                &disk_use,
                &crate::eviction::Sweeps::default(),
            );
            let of = |name: &str| {
                drawn
                    .iter()
                    .find(|language| language.name == name)
                    .unwrap()
                    .disk_use
            };

            assert_eq!(
                of("rust"),
                DiskUse::Measured {
                    bytes: 2048,
                    in_units: None
                }
            );
            assert_eq!(of("go"), DiskUse::NotMeasured);
            assert_eq!(of("jvm"), DiskUse::NotMeasured);
            assert_eq!(
                of("cpp"),
                DiskUse::NoStore,
                "C/C++ names no store, so there is nothing of it to measure",
            );

            // And let the rest of the pass go: Go's walk and every one after
            // it, none of which waits on anything but this.
            for _ in 1..stores.len() {
                release.send(()).unwrap();
            }
        });
    }
}

//! A Conversation's Timeline: everything that has happened to it, in order.
//!
//! The kinds of Event so far — the Brief, a move, what a session printed, a
//! Question Set, the handoff, the Notices Verkstead writes on its own account,
//! and the commits a session lands on the branch — drawn as a list of Events
//! rather than as a Brief with a list under it.
//!
//! Above the list are the pinned Events, which are a fixed set — the session
//! running now, the backlog, the stage list and the PR as those arrive — and
//! which are drawn in one order however they arrived: the running session, then
//! the pull request, then the task list, then the roadmap. They do not scroll
//! with the record: each is the current state of something the work is against
//! or is doing, and is worth having on screen whichever part of the record is
//! being read.
//!
//! The session is the one of them that comes and goes. It is pinned while
//! something is writing into it and nowhere at all the rest of the time — a
//! Conversation Verkstead has finished with would otherwise carry the last run
//! it ever made at the head of its pane for good.
//! More than one of them is a carousel rather than a stack, because everything
//! pinned is held above the record and a stack of them is what the record is
//! pushed down by.
//!
//! Each of them is a moment as well — the session at the moment it started, the
//! pull request the finish step opened, and the backlog and the roadmap at the
//! moment they landed on the branch — so each is drawn in both places: the same
//! card in the pinned block and on the record where it happened. A second
//! appearance rather than a move: what the record says happened should stay on
//! it, and a record holding a session per resume keeps every one of them.
//!
//! The two lists differ from the pull request in where the card's content comes
//! from. A PR is three facts the record holds; a backlog and a roadmap are read
//! off the worktree every time the conversation is, so what the record row fixes
//! is the position and the card at it says what the list holds now. Nothing is
//! backfilled: a conversation from before the rows existed has its cards in the
//! pinned block alone.
//!
//! The pane is read from the bottom, because that is where the work got to: it
//! opens at the end of the record and stays there as Events arrive, until the
//! human scrolls up to read something further back — and again once they come
//! down to the end. The same following a running session's output is read with,
//! and the same code (`../scrolling`).
//!
//! **And one item that is not an Event at all, at the very end: the steer being
//! written.** Pressing Steer stops the drive and writes a pending steer beside
//! the Conversation; this draws it as the last item on the pane and the form
//! that settles it is that item's details pane — see `Steer.tsx`. It is drawn
//! after everything on the record because it has not happened yet, so it has no
//! place in the record and no id on it: it is selected by a word, as the
//! backlog and the Share are, and it boards no Share at all. What it becomes is
//! the Steer Event the submit writes, at which point the item goes.
//!
//! An Event that has a full self shows its summary here and is opened in the
//! details pane, which is why this takes a way of selecting one — and so do the
//! backlog and the roadmap, whose cards open the documents their entries name
//! and which are selected by a word rather than by an id, having no Event of
//! their own. Three of them are documents — the Brief, the handoff and the
//! instruction a
//! steer carried — and a document's summary is its own opening: the card shows
//! [`CLAMPED_LINES`] of it and ends in an ellipsis, and the pane holds the
//! whole. A Notice is read the same way and cut shorter: what it has to say is a
//! sentence rather than a document, so its card shows one line.
//!
//! The Brief is a document here whatever its round has come to, and the pane
//! behind it is the one that differs: a round still being drafted opens the
//! composer — the Brief as a field, the Conversation's setup, and the press
//! that starts the work — and a round already worked opens the record of what
//! it was built from. Nothing of either is written on the card.
//!
//! Nothing is held against the foot of the pane, and nothing at the foot of the
//! record. A strip for the session running
//! now used to be — the title and the liveness mark, a way back to a card that a
//! long record had scrolled away from — and the pinned block at the head of the
//! pane holds that run's own card while it runs, which says more than the strip
//! ever did and says it where the eye lands rather than at the far end of the
//! pane. `Start work` was there
//! too, at the end of everything that had happened and under the Brief it would
//! freeze, and it is on the composer now, under the setup it is waiting on:
//! setting a piece of work up and kicking it off are one act, and both happen
//! in the one pane. What to
//! do about a conversation Verkstead has finished with is not there: a Steer is
//! the way back into one, and it is in the menu the status button drops with
//! everything else done to the conversation as a whole.
//! Getting a stopped conversation going again is in that menu too rather than at
//! the foot of the record: Resume is a row of it like the rest, so it is reached
//! from the thing that says nothing is driving this — and from the sidebar's
//! right-click, which drops the same rows.
//! Stopping the work is in neither place and not in the list: none of the three
//! ways of doing it — stop after this task, stop now, close the conversation —
//! is a step in the work, so all three are in that same menu, where what cannot
//! be undone is not one stray click away.
//!
//! Nothing here ends the grilling, and nothing here chooses a direction. That is
//! the agent's own closing move — a Question Set carrying a proposal, with the
//! chooser drawn on the Set itself — so both happen on the page the Set is
//! answered on and land here as the answered Set.

import { faCode, faShare } from "@fortawesome/free-solid-svg-icons";
import {
  For,
  Match,
  Show,
  Switch,
  createEffect,
  createMemo,
  createSignal,
  onCleanup,
  type JSX,
} from "solid-js";
import { Dynamic } from "solid-js/web";

import { ran, reading } from "../agents";
import { listProfiles } from "../api/client";
import type {
  Added,
  AgentOutputEvent,
  BriefEvent,
  BriefSaved,
  CommitEvent,
  CompanionRefusal,
  ConversationView,
  GrillingStarted,
  HandoffEvent,
  ManualTaskEvent,
  MemoEvent,
  MovedEvent,
  NoticeEvent,
  OtherAuthor,
  PendingSteerView,
  SteerForm,
  SteerRow,
  ProvidedProcess,
  PinnedEvent,
  ProfileEntry,
  ProfileTrouble,
  PullRequestEvent,
  QuestionSetEvent,
  RoleWanted,
  StageEntry,
  StageListEvent,
  StageListReached,
  SteerEvent,
  TaskListEvent,
  TaskListReached,
  TimelineEvent,
  UnreadableSetEvent,
} from "../api/types";
import { CardButton } from "../CardButton";
import { Icon } from "../Icon";
import { IconButton } from "../IconButton";
import { PaneSticky } from "../Panes";
import shell from "../Panes.module.css";
import { Truncated } from "../Truncated";
import { troubleReading } from "../broken";
import { deviceShown, osIcon, sameMark, useDevices } from "../devices";
import { useReading } from "../freshness";
import { HarnessMark } from "../HarnessMark";
import { Empty } from "../notices";
import { keyOf, useDevice } from "../reaching";
import { followBottom } from "../scrolling";
// The badge and the sentence a Set this build cannot read is drawn with, taken
// from the page that draws the whole record rather than kept a second time
// here: the row and the page are one record read at two distances.
import unreadable from "../set/Unreadable.module.css";
import { Checks } from "./Checks";
import { Mark } from "./Mark";
import { memoTitle } from "./Memo";
// The marks themselves, for the one this file draws without a session behind
// it: a Set waiting on the human wears the disc the sidebar's card wears, and
// that vocabulary is the module's rather than any one component's.
import marks from "./Mark.module.css";
import { Conflict } from "./Merging";
import { PaneHead } from "./PaneHead";
import { RemoteBanner } from "./RemoteBanner";
import { StatusButton } from "./StatusButton";
import styles from "./Timeline.module.css";
import { titled } from "./naming";
import { inFlight, settled, stageState } from "./stages";
import { away } from "./roles";
import { stateWord } from "./provided";
import { opensRoadmap, type Opening } from "./openings";
import { windowed } from "./windowing";
import { headed, nounOf, opening, unforged } from "../forges";

/// How much of a commit's hash the timeline shows.
///
/// Seven characters, which is what git prints and what everybody reads a commit
/// by. The whole hash travels on the wire — what it takes to be unambiguous
/// grows with a repository, and shortening for reading is a different thing
/// from recording one short.
export const ABBREVIATED = 7;

/// What each way of being refused a Brief says.
///
/// `Saved` is here for completeness of the mapping and never drawn: a save that
/// worked says nothing at all, because a field quietly keeping up is what the
/// human already expects of it.
export const BRIEF_REFUSAL: Record<BriefSaved, string> = {
  Saved: "",
  NoSuchConversation: "This conversation is gone.",
  NotDrafting:
    "The brief was frozen when grilling started, so it can't be edited.",
};

/// And each way of being refused a start, for the conversation's own repo.
///
/// Every one of them is something different to go and do, which is the whole
/// reason the server names them separately rather than saying "cannot start".
const GRILL_REFUSAL: Record<Extract<GrillingStarted, string>, string> = {
  Started: "",
  NoSuchConversation: "This conversation is gone.",
  NotDrafting: "This conversation has already been started.",
  EmptyBrief: "Write the brief first. The work starts from it.",
  ProcessNotOffered:
    "This process's plugin is switched off or in trouble. Pick another process, or fix the plugin in Settings.",
  NoGitAuthor:
    "No git author is set, so Verkstead can't commit on the branch. Set one in Settings first.",
  FetchFailed:
    "Git couldn't fetch from the repo's remote, so nothing was started. The server log says why.",
  NoBaseCommit: "The repo has nothing to branch from any more.",
  BranchExists: "That branch already exists, and Verkstead didn't make it.",
  WorktreeRefused: "Git wouldn't make the worktree. The server log says why.",
};

/// And the same failings over a companion repo, which say the same things about
/// a different repository.
///
/// Exported because both presses that take a draft past drafting meet them:
/// starting a grilling and adopting a stage each check the companions out, so
/// each is refused by these same names — see `adoptRefusal` in
/// [`Adoption`](./Adoption.tsx).
export const COMPANION_REFUSAL: Record<
  Extract<CompanionRefusal, string>,
  string
> = {
  FetchFailed:
    "Git couldn't fetch from its remote, so nothing was started. The server log says why.",
  NoBaseCommit: "It has nothing to check out any more.",
  BranchExists:
    "The branch already exists there, and Verkstead didn't make it.",
  WorktreeRefused: "Git wouldn't make its worktree. The server log says why.",
};

/// What to say about one companion repo's failing, whatever press met it.
///
/// One of them carries a name, because git will not make a branch under a path
/// another branch is a file at and which name that is is the whole of what there
/// is to go and do about it — the same reason the conversation's own refusal
/// carries one, said of a repository that has to be named as well.
export function companionRefusal(why: CompanionRefusal): string {
  if (typeof why === "object") {
    return `A branch named ${why.BranchInTheWay.by} stands in the way of the branch it would be given there, and Verkstead didn't make it.`;
  }

  return COMPANION_REFUSAL[why];
}

/// What a press says about a role it is waiting on a pairing for, whichever
/// press it was: the role named as its own picker is labelled, so the sentence
/// sends the human to the control they would go and change.
///
/// Exported because every press that waits on one says it: starting a grilling,
/// adopting a stage and taking a pull request up — see
/// [`Adoption`](./Adoption.tsx) and [`TakeUp`](./TakeUp.tsx).
export function pairingWanted(role: RoleWanted): string {
  return role.away
    ? `Pick a profile and model for ${role.label}, or ${away(role)}, on the brief first.`
    : `Choose a profile and model for ${role.label} on the brief first.`;
}

/// What to say about a start that was refused.
///
/// A companion's refusal names the repository, because that is the whole of
/// what makes it different from the same failing on the conversation's own: the
/// thing to go and look at is one of several repos rather than the obvious one.
export function grillRefusal(outcome: GrillingStarted): string {
  if (typeof outcome === "object") {
    if ("NoPairing" in outcome) {
      return pairingWanted(outcome.NoPairing);
    }

    if ("ProfileBroken" in outcome) {
      return profileRefusal(outcome.ProfileBroken);
    }

    if ("RepoAuthorGone" in outcome) {
      return authorGone(outcome.RepoAuthorGone.repo);
    }

    if ("RepoAuthorUnpicked" in outcome) {
      return authorUnpicked(outcome.RepoAuthorUnpicked.repo);
    }

    if ("RepoAuthorTokenAwaited" in outcome) {
      return authorTokenAwaited(outcome.RepoAuthorTokenAwaited);
    }

    if ("OtherAuthor" in outcome) {
      return otherAuthorHeld(outcome.OtherAuthor);
    }

    return `${outcome.Companion.repo}: ${companionRefusal(outcome.Companion.why)}`;
  }

  return GRILL_REFUSAL[outcome];
}

/// What a press says over a repo whose author `config.yaml` no longer holds,
/// whichever press it was — a start or an adoption — and where to pick
/// another (ADR-0025).
export function authorGone(repo: string): string {
  return `The ${repo} repo's author isn't configured any more, so Verkstead can't commit on the branch. Pick another under Repos in Settings first.`;
}

/// And over one with no author picked among several.
export function authorUnpicked(repo: string): string {
  return `The ${repo} repo has no author picked, so Verkstead can't commit on the branch. Pick one under Repos in Settings first.`;
}

/// And over one whose author holds a token on another device, whose copy has
/// not reached this one yet: it comes from whichever device holds one
/// (ADR-0028).
export function authorTokenAwaited(awaited: { repo: string }): string {
  return `The ${awaited.repo} repo's author has a token on another device, and it hasn't reached this one yet. Try again once a device holding it is reachable.`;
}

/// What a press says over a companion under another author than the repo the
/// conversation is on: one sandbox is one GitHub token and one git author, so
/// the two can't share it (ADR-0025).
///
/// `repo` is how that repo is spoken of — *this conversation's repo*, or *that
/// repo* where the press was the switch onto it.
export function otherAuthor(
  other: OtherAuthor,
  repo = "this conversation's repo",
): string {
  return `The ${other.companion} repo is ${other.companion_author}'s and ${repo} is ${other.author}'s. A conversation works as one author.`;
}

/// And the same over a companion already on the conversation, which is the
/// one to take off.
export function otherAuthorHeld(
  other: OtherAuthor,
  repo = "this conversation's repo",
): string {
  return `${otherAuthor(other, repo)} Take the ${other.companion} repo off first.`;
}

/// What to say about a press refused over a chosen profile, whichever press it
/// was.
///
/// **The sentence the row is already showing.** Every one of the findings is
/// drawn on the profile's own card and in the picker it was chosen in, so the
/// refusal says what the human is being shown rather than a vaguer second
/// account of it — which is what makes a start refused over a member's machine
/// name that machine. The words are [`troubleReading`](../broken.ts).
export function profileRefusal(why: ProfileTrouble): string {
  return `A chosen profile can't be run: ${troubleReading(why)}`;
}

/// The state a move came *from*: the state the move before it went to, and
/// `Draft` where there is no move before it, since a Conversation starts
/// drafting and its first move is the one out of that.
///
/// A move records only the state it went to, so the other half of the
/// transition is the Timeline's own to work out by reading back up itself.
///
/// The move itself rather than its state, so that a declared state it went to
/// is said in its own word; `null` is the Draft.
function movedFrom(
  timeline: TimelineEvent[],
  index: number,
): MovedEvent | null {
  for (const event of timeline.slice(0, index).reverse()) {
    if ("Moved" in event) {
      return event.Moved;
    }
  }

  return null;
}

/// How many lines of a document a card shows before it is cut off.
///
/// Three: enough for the opening of a handoff or an instruction to say what it
/// is about, and few enough that the block of pinned cards over the record ends
/// where the eye expects it to. Five was the count while the cut was a fade, and
/// a fade is a soft edge in a place that wanted a hard one.
///
/// A count rather than a height, which is the other half of that: the cut is a
/// `line-clamp` now — three line boxes, wherever the rendering's own blocks put
/// them — and the ellipsis it draws is what says the document goes on.
export const CLAMPED_LINES = 3;

/// A document's markdown on a card, cut off at [`CLAMPED_LINES`].
///
/// A classed div and nothing else. It measured itself once, to know whether to
/// draw the fade over its last line — the fade being a thing that had to be true
/// of the box rather than of the markdown — and with the fade gone there is
/// nothing left to measure: `line-clamp` draws its own ellipsis, and draws none
/// where the document already fits.
function Clamped(props: {
  /// The module's name for whichever document this is, put on the rendering
  /// rather than on the cut around it: the three of them are read at the
  /// measure, and the clamp is the same clamp for all three.
  class: string;
  html: string;
}): JSX.Element {
  return (
    <div class={`${styles.clamp} ${props.class} markdown`} innerHTML={props.html} />
  );
}

/// A card whose whole surface opens the details pane, drawn as an `article`.
///
/// Every other openable Event is a `CardButton` drawing the button it is, and
/// the cards drawn through here cannot have one: the documents hold rendered
/// markdown, and a link inside a button is not something a browser will have;
/// the lists and the pull request hold a heading and rows, which a button would
/// flatten to one run of text. So the card is asked for as an article, and
/// `CardButton` puts the press, the keyboard and the role that says what it is
/// on that instead — it reads as the same card either way, because it is the
/// same card.
///
/// Every card drawn through here is openable: each of them is a document or a
/// list whose whole self is in the details pane, the Brief while it is being
/// drafted included — what a press on that one opens is the composer.
function Openable(props: {
  /// The module's name for which of the documents this card is. The card
  /// is told rather than asking, because what a Brief is and what a Handoff is
  /// is the caller's to know.
  kind: string;
  selected: boolean;
  open: () => void;
  children: JSX.Element;
}): JSX.Element {
  return (
    <CardButton
      as="article"
      class={props.kind}
      open={props.selected}
      press={props.open}
    >
      {props.children}
    </CardButton>
  );
}

/// What this pane is called: the branch it is titled by, and understated
/// beside it the machine the work is on and the Repo that branch is in.
///
/// The facts the sidebar's card says, in the same order and the same voice, so
/// the card and the header of the pane it opens read as the one name said
/// twice — and the status button at the foot of the block goes on in that voice
/// with its own status and state.
///
/// The device is drawn wherever there is a cluster to name one and nowhere
/// else, which is the rule the card's own second line is drawn under: a
/// Verkstead linked to nothing draws the header it has always drawn. Where the
/// card reads its device off the row it was handed, this pane looks one up —
/// the URL says which machine and the Devices reading says its name and its
/// mark.
///
/// Drawn in every state, a Draft's included. A Conversation nobody has named is
/// called *Draft* on both, which is what it is; the Repo beside it is then the
/// only thing on the header that tells one draft from the next.
///
/// The space between the two is written out, and is the whole of what a screen
/// reader has to tell them apart: the heading is named by everything under it
/// run together, and two spans with nothing between them are read as one word.
/// It is not drawn — a run of white space makes no flex item — so the gap
/// between them on screen is still the stylesheet's.
///
/// The branch is held to one line and cut at the front where it does not fit,
/// with the whole of it under the pointer — see
/// [`Truncated`](../Truncated.tsx), which the sidebar's card draws the same
/// name through. A title that wrapped was a title that grew down the header and
/// took the controls at the far end of the row with it. The Repo beside it is
/// not cut: it is a word about the name rather than the name, and on a Draft it
/// is the whole of what tells one from another.
function PaneName(props: {
  conversation: ConversationView;

  /// Whether this is a record to read rather than a Conversation to work in,
  /// which is what a share is — and so whether there is a machine here to ask
  /// about its cluster at all. A share fetches nothing.
  readOnly?: boolean;
}): JSX.Element {
  // Which machine this record's work is being done on: the page reads that
  // off the URL it is drawn at, and what it needs beside it is the name and
  // the mark — which is the Devices reading, this device's own identity and
  // every member's in the one shape, moving on the `devices` Nudge. The pane
  // the Remote access settings draw of it read the same thing.
  const device = useDevice();
  const devices = useDevices(() => !props.readOnly);

  // Another device's alone, and its mark only where that is not this device's
  // own — see `sameMark`, which is the server's rule for the sidebar's rows.
  const machine = (): { name: string; os: string | null } | null => {
    const id = device();
    if (id === null || !devices.data) return null;

    const on = deviceShown(devices.data, id);
    if (!on) return null;

    return {
      name: on.name,
      os: sameMark(on.os, devices.data.this.os) ? null : on.os,
    };
  };

  return (
    <>
      <Truncated class={styles.paneTitle} text={titled(props.conversation)} />{" "}
      {/* The device, where it is another one — the rule the sidebar's rows
          are drawn under, and for the same reason: what is the same as the
          machine the browser opened is not worth saying. So a Conversation of
          this device's own names no device, and another device's names
          itself, with its mark only where that mark is not this device's.
          The mark is the one that device wears wherever it is drawn, and it is
          labelled here rather than hidden because this heading is read out of
          its own contents — unlike the sidebar's card, which has the whole
          sentence written for it. */}
      <Show when={machine()} keyed>
        {(on) => (
          <span class={styles.paneDevice}>
            <Show when={on.os} keyed>
              {(os) => (
                <>
                  <Icon of={osIcon(os)} label={os} class={styles.paneOs} />{" "}
                </>
              )}
            </Show>
            {on.name}
          </span>
        )}
      </Show>{" "}
      <span class={styles.paneRepo}>{props.conversation.repo.name}</span>
    </>
  );
}

export function Timeline(props: {
  conversation: ConversationView;

  /// The way to another Conversation entirely, which the roadmap's card uses: a
  /// stage in flight on it leads to the Conversation working that stage — see
  /// [`StageRow`].
  ///
  /// Absent on a share: it is one Conversation and nothing around it, so there
  /// is nowhere to go — and a share carries no roadmap to be led out of anyway,
  /// every pinned card being left off one.
  go?: (conversation: number) => void;

  details: () => void;

  /// Which Event the details pane is showing, and how to change it.
  selected: Opening | null;
  select: (opening: Opening) => void;

  /// Whether this is a record to read rather than a Conversation to work in,
  /// which is what a share is.
  ///
  /// What it takes off is everything that is not a moment on the record: the
  /// status button, which is where the work stands and the whole of the
  /// actions menu behind one press; the share icon, which
  /// offers a reader a publish of somebody else's Conversation; and the block
  /// that says what happens next. The cards themselves are untouched — a share
  /// is read by opening them, exactly as the workbench is.
  ///
  /// Nothing about a *card* is decided here, and that is deliberate: a shared
  /// Conversation arrives with every field a control is drawn from already
  /// saying nothing — see `shared` in `crates/render/src/sharing.rs` — so the
  /// record cannot express an action whatever draws it. This is the header and
  /// what stands after the record, which belong to the Conversation rather than
  /// to anything on it.
  readOnly?: boolean;
}): JSX.Element {
  /// The record itself, which is what says which box this pane scrolls in: a
  /// column of the page below the first breakpoint, and the pane above it.
  let record!: HTMLOListElement;

  /// Each Question Set's item, while it is drawn — for the one the selection
  /// is held at, which the following below keeps in view. Filled as the items
  /// are drawn rather than by an effect, so it is there whatever order the
  /// effects after a read run in.
  const sets = new Map<number, HTMLLIElement>();

  /// Whether what is selected is a Question Set still waiting on the human —
  /// where the workbench's landing holds the selection until the Set is
  /// answered, so the view holds there too. Never in a share, where nobody
  /// answers one.
  const holding = () =>
    !props.readOnly &&
    props.conversation.timeline.some(
      (event) =>
        "QuestionSet" in event &&
        event.QuestionSet.id === props.selected &&
        "Waiting" in event.QuestionSet.standing,
    );

  // The saved Profiles, for the one thing the record needs them for: whether
  // the account a session ran as is the only one on its backend, and so whether
  // its name is said after the model. Once for the pane rather than once per
  // card, a record holding a session per resume being a column of them.
  //
  // Not in a share, which is what the gate is: a share fetches nothing, and an
  // Agent run never boards one anyway — so this is a read for a card that
  // cannot be there. A list that has not been read says the account's name,
  // which is the answer that can never misattribute a run.
  const device = useDevice();

  const profiles = useReading(() => ({
    queryKey: keyOf(device(), "profiles"),
    queryFn: () => listProfiles(device()),
    enabled: !props.readOnly,
    freshness: { reconcile: "id" },
  }));

  // And the pane follows the bottom of it, the way a running session's output
  // already does — the same code, because it is the same reading: a record still
  // being written, opened at its end because what is being said now is there.
  // Every arriving Event puts the view back at the bottom until the human
  // scrolls up to read something further back, and again once they come down to
  // the end — see [`../scrolling`].
  //
  // Followed whatever the conversation is doing, rather than only while a
  // session talks. A Timeline is never finished with: a resume, a steer, a
  // commit landing off a check all put something new on the end of one, and
  // there is no moment at which it is right to open a record anywhere but at
  // its end. A record nothing is being added to never grows, so the following
  // has nothing to do beyond landing the view where it opened.
  //
  // Except while the selection is held at a Set still waiting on the human:
  // what lands then is followed only as far as the Set, which is kept in view
  // rather than carried out of sight above the Events landing under it — on a
  // phone, where the Timeline is what is on screen, that is the card the
  // selection stopped at. See [`holding`], and the item scrolled into view
  // below.
  followBottom(
    () => record,
    () => true,
    // What growing means for a record that is only ever appended to.
    () => props.conversation.timeline.length,
    () =>
      holding() && typeof props.selected === "number"
        ? sets.get(props.selected)
        : undefined,
  );

  return (
    <>
      {/* The header and the pinned block as one block, because that is how they
          stay: the stylesheet sticks this to the top edge of the pane and both
          of them travel with it, so there is no strip of scrolling record
          between the title and the pinned items and nothing to keep a pinned
          block's own offset in step with. */}
      <PaneSticky>
        {/* No way back out of this level: the conversations are beside it at
            every width, so there is no level above it to go back to.

            Titled for its branch, or a Draft where nobody has named one — the
            same rule the sidebar row it was opened from draws, so the card and
            the header are the one name.

            And the Repo understated beside it, as the card says the same two
            facts: the header and the card are then the one name said twice.
            Drawn in every state, a Draft's included — two drafts against two
            repositories are both called Draft, and the Repo is the only thing
            on either header that tells them apart. */}
        <PaneHead
          heading={styles.paneName}
          title={
            <PaneName
              conversation={props.conversation}
              readOnly={props.readOnly}
            />
          }
        >
          {/* The pane's own controls, in the slot the settings gear stands in
              at the head of the conversations. Both of them page into the
              details, so they are one group at the end of the row rather than
              two things the header holds apart. */}
          <div class={styles.paneControls}>
            {/* And the way on to the next level, drawn only where there is a
                next level to reach: the details pane holds the selected Event
                and nothing else, so with nothing selected it is bare paper and
                a control that paged into it would page into nothing. Hidden by
                the stylesheet anyway where all three panes are on screen at
                once. */}
            <Show when={props.selected !== null}>
              <button
                type="button"
                class={`${styles.paneForward} ${shell.paneForward}`}
                onClick={props.details}
              >
                Details →
              </button>
            </Show>

            {/* Sharing the Conversation, which was four rows of the actions
                menu and is now a pane of its own — see `Share.tsx`. Drawn
                exactly as the settings gear beside the Verkstead wordmark is:
                the same [`IconButton`](../IconButton.tsx), open while its pane
                is what the details are showing, because it is another thing
                standing in a pane that is selected and opened into the pane
                beside it.

                The press walks into the details as pressing a card does, which
                is what makes it work on a narrow window: the selection and the
                level are two acts, exactly as they are for every card below. */}
            <Show when={!props.readOnly}>
              <IconButton
                of={faShare}
                label="Share"
                open={props.selected === "share"}
                press={() => {
                  props.select("share");
                  props.details();
                }}
              />
            </Show>

            {/* And Code, the Conversation's editor: its Worktrees and the
                shells of the human's own inside its Sandbox, which is a pane
                of its own beside that one — see `Code.tsx`. Drawn exactly as
                Share is and for the same reason: another thing standing in a
                pane that is selected and opened into the pane beside it.

                Disabled where there is no Worktree to edit or open a shell in —
                a Draft, and a Conversation that has been closed — with the
                label saying so, because an icon that does nothing when it is
                pressed says nothing about why.

                And in the accent while any preview stands, so the Timeline says
                there is something to try (ADR-0024): the open fill still goes
                over it, and the label says it for whoever cannot see the
                colour. Where there is a Worktree to try it in alone: previews
                stand through a close, and an icon that is off has nothing to
                offer, whatever stands. */}
            <Show when={!props.readOnly}>
              <IconButton
                of={faCode}
                class={
                  props.conversation.worktree !== null &&
                  props.conversation.previews.length > 0
                    ? styles.previewing
                    : undefined
                }
                label={
                  props.conversation.worktree === null
                    ? "Code. There's no worktree yet."
                    : props.conversation.previews.length > 0
                      ? "Code. There's something to try."
                      : "Code"
                }
                disabled={props.conversation.worktree === null}
                open={props.selected === "code"}
                press={() => {
                  props.select("code");
                  props.details();
                }}
              />
            </Show>
          </div>
        </PaneHead>

        <Pinned
          conversation={props.conversation}
          profiles={profiles.data}
          selected={props.selected}
          select={props.select}
          details={props.details}
          go={props.go}
        />

        {/* And under the pinned cards, at the foot of the block: where the work
            stands, and behind its press everything there is to do about it.
            Last rather than first, so the line of chrome the sticky block ends
            on is a control rather than the bottom edge of whichever card
            happens to be pinned — the block ends where this button ends, and it
            says so.

            Not in a share, where both of those are answers about a workbench
            the reader is not sitting at: everything the menu offers is done to
            a Conversation they do not hold, and where the work stands is what
            the record under it says. */}
        <Show when={!props.readOnly}>
          <StatusButton conversation={props.conversation} />
        </Show>
      </PaneSticky>

      {/* And between the block that stays and the record that scrolls: the one
          line that is about the workbench rather than about this Conversation —
          answer the first questions from a phone, and here is where a phone is
          let in from. Drawn in one window and dismissed for good, so most loads
          have nothing here at all — see `RemoteBanner.tsx`.

          Not in a share, which fetches nothing and is nobody's workbench to
          reach. */}
      <Show when={!props.readOnly}>
        <RemoteBanner conversation={props.conversation} />
      </Show>

      <ol class={styles.timeline} ref={record}>
        <For each={props.conversation.timeline}>
          {(event, index) => {
            /// The item's own box, for a waiting Set the selection is held at.
            let item: HTMLLIElement | undefined;
            const drawnAs = (li: HTMLLIElement) => {
              item = li;
              if ("QuestionSet" in event) sets.set(event.QuestionSet.id, li);
            };
            onCleanup(() => {
              if ("QuestionSet" in event && sets.get(event.QuestionSet.id) === item) {
                sets.delete(event.QuestionSet.id);
              }
            });

            // The Set the selection is held at is scrolled into view, the way
            // the pending steer is and for its reason: the landing selected
            // it rather than a press, so it may be anywhere on the record —
            // and on a phone the Timeline is what is on screen. `nearest`, so
            // a card already in view is not moved under somebody who pressed
            // it. Optionally, because jsdom has no scrolling of any kind.
            //
            // On the selection arriving at it and nothing else: the record
            // growing under it is the following's above, which leaves a human
            // who has scrolled away to read where they are.
            createEffect(() => {
              if (
                props.readOnly ||
                !("QuestionSet" in event) ||
                event.QuestionSet.id !== props.selected ||
                !("Waiting" in event.QuestionSet.standing)
              ) {
                return;
              }

              item?.scrollIntoView?.({ block: "nearest" });
            });

            return (
            <Show when={drawable(event)}>
            <li ref={drawnAs} class={styles.timelineEvent}>
              <Switch>
                <Match when={"Brief" in event && event.Brief}>
                  {(brief) => (
                    <Brief
                      conversation={props.conversation}
                      brief={brief()}
                      selected={props.selected === brief().id}
                      open={() => {
                        props.select(brief().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"Moved" in event && event.Moved}>
                  {(moved) => (
                    <Moved
                      from={movedFrom(props.conversation.timeline, index())}
                      moved={moved()}
                      process={props.conversation.process}
                    />
                  )}
                </Match>
                <Match when={"Steer" in event && event.Steer}>
                  {(steer) => (
                    <Steered
                      steer={steer()}
                      process={props.conversation.process}
                      selected={props.selected === steer().id}
                      open={() => {
                        props.select(steer().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match
                  when={"ResolveConflicts" in event && event.ResolveConflicts}
                >
                  <ConflictsResolved />
                </Match>
                <Match when={"Handoff" in event && event.Handoff}>
                  {(handoff) => (
                    <Handoff
                      handoff={handoff()}
                      selected={props.selected === handoff().id}
                      open={() => {
                        props.select(handoff().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"Memo" in event && event.Memo}>
                  {(memo) => (
                    <Memo
                      memo={memo()}
                      selected={props.selected === memo().id}
                      open={() => {
                        props.select(memo().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"Notice" in event && event.Notice}>
                  {(notice) => (
                    <Notice
                      notice={notice()}
                      blocked={
                        props.conversation.blocked_on === notice().id
                      }
                      selected={props.selected === notice().id}
                      open={() => {
                        props.select(notice().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"ManualTask" in event && event.ManualTask}>
                  {(manual) => <ManualTask manual={manual()} />}
                </Match>
                <Match when={"AgentOutput" in event && event.AgentOutput}>
                  {(output) => (
                    <AgentOutput
                      output={output()}
                      saved={profiles.data}
                      selected={props.selected === output().id}
                      open={() => {
                        props.select(output().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"QuestionSet" in event && event.QuestionSet}>
                  {(asked) => (
                    <QuestionSet
                      asked={asked()}
                      selected={props.selected === asked().id}
                      open={() => {
                        props.select(asked().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"UnreadableSet" in event && event.UnreadableSet}>
                  {(asked) => (
                    <UnreadableSet
                      asked={asked()}
                      selected={props.selected === asked().id}
                      open={() => {
                        props.select(asked().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"Commit" in event && event.Commit}>
                  {(commit) => (
                    <Commit
                      commit={commit()}
                      selected={props.selected === commit().id}
                      open={() => {
                        props.select(commit().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                {/* The pull request where it happened, which is the same card
                    the pinned block above holds still: one event drawn twice.
                    Selecting from either marks both, because both are the one
                    pull request and there is one details pane behind it. */}
                <Match when={"PullRequest" in event && event.PullRequest}>
                  {(opened) => (
                    <PullRequest
                      opened={opened()}
                      noun={nounOf(props.conversation.repo)}
                      selected={props.selected === opened().id}
                      open={() => {
                        props.select(opened().id);
                        props.details();
                      }}
                    />
                  )}
                </Match>
                {/* And the two lists where they landed, drawn the same way and
                    from the same reading the pinned block is drawn from — so
                    the copy on the record ticks along with the work exactly as
                    the pinned one does. Nothing where the worktree has gone:
                    the row is a moment that happened, and what it showed is
                    read off a branch that is no longer there. */}
                <Match when={"TaskList" in event && event.TaskList}>
                  {(reached) => (
                    <TaskListRow
                      reached={reached()}
                      selected={props.selected === "backlog"}
                      open={() => {
                        props.select("backlog");
                        props.details();
                      }}
                    />
                  )}
                </Match>
                <Match when={"StageList" in event && event.StageList}>
                  {(reached) => (
                    <StageListRow
                      reached={reached()}
                      selected={props.selected}
                      select={props.select}
                      details={props.details}
                      go={props.go}
                    />
                  )}
                </Match>
              </Switch>
            </li>
            </Show>
            );
          }}
        </For>

        {/* And the steer being written, at the end of everything that has
            happened — because it has not happened yet. It is no Timeline Event
            and has no place in the record, so it is drawn after all of it,
            whatever a seen-out session went on landing under the press that
            opened it. See `pending_steer` on the Conversation.

            Inside the same list, because it is an item of the pane and reads as
            one: the eye follows a column of cards, and a form held somewhere
            else would be a second place to look for the thing the press just
            made. */}
        <Show when={props.conversation.pending_steer}>
          {(pending) => {
            /// The item's own box, for the one thing this card asks of the
            /// pane it sits in: to be looked at.
            let item!: HTMLLIElement;

            // Selecting it scrolls it into view, whether or not the human had
            // scrolled up to read history — the record follows its own bottom
            // only while nobody has taken the scroll off it, and this is the
            // one card that is selected by a press somewhere else entirely.
            // Pressing Steer from the actions menu, or arriving at a
            // conversation with a form half written on it, has to land on the
            // form rather than wherever the pane was left.
            //
            // `nearest`, so a card already on screen is not moved under
            // somebody who pressed it: what this is for is the selection that
            // happened out of view.
            //
            // Optionally, because jsdom has no scrolling of any kind — the
            // suite that drives this markup stubs it where it is what the test
            // is about.
            createEffect(() => {
              if (props.selected !== "steer") return;

              item.scrollIntoView?.({ block: "nearest" });
            });

            return (
              <li ref={item} class={styles.timelineEvent}>
                <PendingSteer
                  pending={pending()}
                  rows={props.conversation.steer_rows}
                  selected={props.selected === "steer"}
                  open={() => {
                    props.select("steer");
                    props.details();
                  }}
                />
              </li>
            );
          }}
        </Show>
      </ol>
    </>
  );
}

/// The pinned events: what stays in view rather than scrolling past with the
/// record.
///
/// Above the list rather than in it, and held at the top of the pane by the
/// stylesheet. The rest of the timeline is a record of moments and reads in
/// order; each of these is the current state of something the work is against,
/// and is worth having on screen whichever part of the record is being read.
///
/// Pinning is the fixed set — the running session, a task list, a stage list and
/// the pull request — so there is nothing to pin, nothing to unpin, and no
/// control for either.
///
/// They come in one order and are drawn in it: the running session, then the
/// pull request, then the task list, then the roadmap. The server is what puts
/// them in it — see the pinned block in `crates/server/src/ui.rs`, which is also
/// what decides that a session is pinned only while something is writing into
/// it.
///
/// One card at a time once there is more than one of them: they are held above
/// the record, so a stack of them is a stack the record is pushed down by, and
/// what is pinned is worth having in view rather than worth having all of at
/// once. One of them alone is drawn exactly as it always was — a carousel of one
/// is furniture around a card nothing can be turned to.
function Pinned(props: {
  conversation: ConversationView;
  /// The Profiles as they stand, for the one pinned card that reads them: a
  /// session's own, whose second line says the account's name only where that
  /// is what tells two runs apart. `undefined` until the list has been read.
  profiles: ProfileEntry[] | undefined;
  selected: Opening | null;
  select: (opening: Opening) => void;
  details: () => void;

  /// Handed down to the roadmap's card, wherever in the deck it is — see
  /// [`StageRow`].
  go?: (conversation: number) => void;
}): JSX.Element {
  return (
    <>
      {/* Where a pull request's card would have been, on a Repo whose remote
          no forge answers for: said once, quietly, so a Done with nothing
          pinned reads as the Repo's fact rather than as something missing. */}
      <Show when={unforged(props.conversation.repo)}>
        {(said) => <p class={styles.unforged}>{said()}</p>}
      </Show>
      <Show when={props.conversation.pinned.length > 0}>
        <div class={styles.pinned}>
        <Show
          when={props.conversation.pinned.length > 1}
          fallback={
            <Card
              event={props.conversation.pinned[0]!}
              noun={nounOf(props.conversation.repo)}
              profiles={props.profiles}
              selected={props.selected}
              select={props.select}
              details={props.details}
              go={props.go}
            />
          }
        >
          <Carousel
            conversation={props.conversation}
            profiles={props.profiles}
            selected={props.selected}
            select={props.select}
            details={props.details}
            go={props.go}
          />
        </Show>
        </div>
      </Show>
    </>
  );
}

/// How far a finger has to travel across a card before it has swiped it, in the
/// pixels a touch reports.
///
/// Far enough that a press which slid a little is still a press — a dot and a
/// pull request's title are both pressed through this — and short enough that a
/// flick across a card in a phone-width pane counts.
export const SWIPE = 40;

/// How long a turn between cards takes, in milliseconds.
///
/// The stylesheet is what runs the slide and this is what clears up after it, so
/// the two are the same number written twice — see `.arriving` in
/// `Timeline.module.css`.
export const SLIDE = 200;

/// One card in the deck: which of the pinned cards it is, and what it is doing
/// there. `showing` is the ordinary state and the only one with nothing in
/// flight; the other two are the pair a turn holds side by side while it runs.
type Pane = {
  index: number;
  part: "showing" | "leaving" | "arriving";
  onward: boolean;
};

/// The carousel: one pinned card showing, and the ways to the others.
///
/// Dots above saying how many there are and which is showing, arrows straddling
/// the card's edges where there is a pointer to reach them with, and a swipe
/// across the card where there is not. All three are the same move, which is why
/// they are one function between them.
///
/// Above rather than beneath, because the cards are not the same height as each
/// other: dots under them would move every time the card changed, and they are
/// the one part of the carousel that has to hold still to be aimed at.
///
/// It wraps: with two or three cards, an arrow that stopped at the end would be
/// a dead control most of the time.
///
/// A turn slides. For as long as one runs the deck holds both cards — the one
/// leaving and the one arriving — and the stylesheet moves the pair the way the
/// deck is travelling. Whether they move at all is the stylesheet's to say too:
/// under `prefers-reduced-motion` the leaving card is not drawn and the swap is
/// the instant one this replaced.
///
/// Which card fronts is [`fronting`]'s to say, and it says it once — when the
/// conversation is opened and this is built. Nothing is remembered between
/// visits, and nothing moves the card under a reader afterwards: a re-read that
/// jumped the carousel back to where it started would be the page arguing with
/// whoever is holding it.
function Carousel(props: {
  conversation: ConversationView;
  /// Handed straight down to the card — see [`Pinned`].
  profiles: ProfileEntry[] | undefined;
  selected: Opening | null;
  select: (opening: Opening) => void;
  details: () => void;
  /// And straight down to it as well — see [`Pinned`].
  go?: (conversation: number) => void;
}): JSX.Element {
  const cards = () => props.conversation.pinned;

  /// Which card the human turned to, held as which card it is rather than as
  /// where it sat.
  ///
  /// The list is read again every time the page hears the world moved, and it
  /// changes under the reader while they are looking at it: the running session
  /// leads it and is pinned only while one runs, so every session that starts
  /// pushes the rest of the deck down one and every session that ends pulls them
  /// back up. An index remembered across that is an index meaning a different
  /// card — a reader on the pull request would find the backlog under them,
  /// having pressed nothing. What they turned to is a card, so a card is what is
  /// kept.
  ///
  /// By [`named`], which is what tells one pinned card from another anyway: it
  /// is the name on the dot that turns to it, and it says which repository a
  /// pull request is in for exactly this reason — no two cards in a deck answer
  /// to it.
  const [at, setAt] = createSignal(named(cards()[fronting(props.conversation)]!));

  /// And where that card is now. Nothing found is the card having left the deck
  /// — the session that finished, the backlog whose last task file went — and
  /// the front is what a deck with nothing to go back to shows, exactly as one
  /// being opened does.
  const showing = () => {
    const found = cards().findIndex((card) => named(card) === at());
    return found === -1 ? 0 : found;
  };

  /// The turn that is running, where there is one: the card it left, and the
  /// way it is going. Nothing at all while the deck is at rest.
  const [turning, setTurning] = createSignal<{
    from: number;
    onward: boolean;
  } | null>(null);

  let running: ReturnType<typeof setTimeout> | undefined;
  onCleanup(() => clearTimeout(running));

  /// Turn to a card, counting round both ends.
  const turn = (to: number) => {
    const many = cards().length;
    const was = showing();
    const next = ((to % many) + many) % many;
    if (next === was) {
      return;
    }

    // Which way it travels is read before the count is folded back into the
    // list: turning on past the last card is still travelling onwards, and the
    // card it lands on is the first.
    setTurning({ from: was, onward: to > was });
    setAt(named(cards()[next]!));
    clearTimeout(running);
    running = setTimeout(() => setTurning(null), SLIDE);
  };

  /// What the deck is holding: the card showing, and — while a turn runs — the
  /// card it is leaving behind as well, in the order they travel in.
  ///
  /// Held still unless a turn changed one of them. The conversation is re-read
  /// the whole time it is open, and a re-read that rebuilt the deck would
  /// restart a slide that nothing asked for.
  const deck = createMemo<Pane[]>(
    () => {
      const going = turning();
      const now: Pane = { index: showing(), part: "showing", onward: true };
      if (!going || going.from > cards().length - 1) {
        return [now];
      }
      return [
        { index: going.from, part: "leaving", onward: going.onward },
        { ...now, part: "arriving", onward: going.onward },
      ];
    },
    [],
    {
      equals: (was, now) =>
        was.length === now.length &&
        was.every(
          (pane, index) =>
            pane.index === now[index]!.index &&
            pane.part === now[index]!.part &&
            pane.onward === now[index]!.onward,
        ),
    },
  );

  /// Where the finger went down, in the coordinates it will come back up in.
  let from: number | null = null;

  return (
    <div class={styles.carousel}>
      {/* The dots, above the card: how many cards there are, which one is
          showing, and a way straight to any of them. Each is named for the card
          it turns to rather than numbered, because that is what a reader who
          cannot see the dots needs to know about it. */}
      <ol class={styles.dots}>
        <For each={cards()}>
          {(card, index) => (
            <li>
              <button
                type="button"
                aria-label={named(card, nounOf(props.conversation.repo))}
                aria-current={showing() === index() ? "true" : undefined}
                onClick={() => turn(index())}
              />
            </li>
          )}
        </For>
      </ol>

      <div
        class={styles.deck}
        onTouchStart={(event) => {
          from = event.changedTouches[0]?.clientX ?? null;
        }}
        onTouchEnd={(event) => {
          const to = event.changedTouches[0]?.clientX;
          const went = from;
          from = null;
          if (went === null || to === undefined) {
            return;
          }
          // Leftwards is onwards, the way a page turns.
          if (Math.abs(to - went) >= SWIPE) {
            turn(showing() + (to < went ? 1 : -1));
          }
        }}
      >
        <For each={deck()}>
          {(pane) => (
            <Show when={cards()[pane.index]}>
              {(card) => (
                <div class={parting(pane)}>
                  <Card
                    event={card()}
                    noun={nounOf(props.conversation.repo)}
                    profiles={props.profiles}
                    selected={props.selected}
                    select={props.select}
                    details={props.details}
                    go={props.go}
                  />
                </div>
              )}
            </Show>
          )}
        </For>

        {/* The arrows, which the stylesheet draws only where there is a
            pointer: on a touch device the swipe is what these are, and two
            buttons lying over the card would be two buttons in the way of it.

            Inside the deck rather than beside it, so that what they are
            centred against is the card rather than the card and its dots — and
            each is placed half outside it, straddling the edge it turns the
            deck across, in the room the pane's own padding leaves. */}
        <button
          type="button"
          class={`${styles.step} ${styles.back}`}
          aria-label="Previous pinned card"
          onClick={() => turn(showing() - 1)}
        >
          ‹
        </button>
        <button
          type="button"
          class={`${styles.step} ${styles.on}`}
          aria-label="Next pinned card"
          onClick={() => turn(showing() + 1)}
        >
          ›
        </button>
      </div>
    </div>
  );
}

/// What a card in the deck wears: nothing where the deck is at rest, and while a
/// turn runs the part it is playing and the way the deck is travelling — which
/// is between them everything the stylesheet needs to slide it.
function parting(pane: Pane): string | undefined {
  if (pane.part === "showing") {
    return undefined;
  }

  const part = pane.part === "leaving" ? styles.leaving : styles.arriving;
  return `${part} ${pane.onward ? styles.onward : styles.backward}`;
}

/// Which card is showing when a conversation is opened: the one needing
/// attention, and otherwise the first.
///
/// The first is the fixed order — the running session, then the pull request,
/// then the task list, then the roadmap — because that is the order the server
/// hands them over in. So a conversation with a session running opens on that
/// session, and one without opens on its pull request where it has reached one,
/// whether or not it is stopped there.
///
/// Needing attention is the conversation being blocked on the card, which only a
/// pull request can be: what a wrap-up stops for is the review, and a backlog or
/// a roadmap is a list read off the worktree with nothing on it to answer. It
/// still says something where there is more than one pull request: a
/// companion's with feedback waiting on it fronts over the work's own, which is
/// what a reader opening the conversation is being stopped for.
function fronting(conversation: ConversationView): number {
  const at = conversation.pinned.findIndex(
    (event) =>
      "PullRequest" in event && event.PullRequest.id === conversation.blocked_on,
  );

  return at === -1 ? 0 : at;
}

/// What a pinned card is called, in the words its own heading uses.
///
/// A pull request in a companion repo is named with that repository, because a
/// conversation ends on one per repository it was worked in: two dots both
/// reading "Pull request" would be two cards a reader who cannot see them could
/// not tell apart. The work's own stays unlabelled, by the rule the card itself
/// follows.
function named(event: PinnedEvent, noun = "pull request"): string {
  if ("AgentOutput" in event) {
    return "Agent run";
  }
  if ("TaskList" in event) {
    return "Task list";
  }
  if ("StageList" in event) {
    return "Roadmap";
  }
  if ("PullRequest" in event && event.PullRequest.repo) {
    return `${opening(noun)} in ${event.PullRequest.repo}`;
  }
  return opening(noun);
}

/// One pinned card, whichever of the four kinds it is.
///
/// All four open. A session and a pull request each have a full self, which is
/// what is on them right now; a task list opens the documents its entries name
/// and a roadmap the briefs its stages name, which is each list read at a second
/// depth.
///
/// Each of the four is on the record as well, at the moment it arrived there,
/// and the card drawn there is this same card — see the module docs.
function Card(props: {
  event: PinnedEvent;
  /// What the Repo's Forge calls a pull request, which its card is headed with.
  noun: string;
  /// For the session's card, which is the one of the four that reads them —
  /// see [`Pinned`].
  profiles: ProfileEntry[] | undefined;
  selected: Opening | null;
  select: (opening: Opening) => void;
  details: () => void;

  /// For the roadmap's card, which is the one of the four with a row that leads
  /// somewhere other than the details pane — see [`StageRow`].
  go?: (conversation: number) => void;
}): JSX.Element {
  return (
    <Switch>
      {/* The session running now, which is the one pinned card that comes and
          goes: it is here while something is writing into it and nowhere at all
          the rest of the time. The same card the record holds at the moment the
          session started, so opening either opens the one details pane. */}
      <Match when={"AgentOutput" in props.event && props.event.AgentOutput}>
        {(output) => (
          <AgentOutput
            output={output()}
            saved={props.profiles}
            selected={props.selected === output().id}
            open={() => {
              props.select(output().id);
              props.details();
            }}
          />
        )}
      </Match>
      <Match when={"TaskList" in props.event && props.event.TaskList}>
        {(tasks) => (
          <TaskList
            tasks={tasks()}
            selected={props.selected === "backlog"}
            open={() => {
              props.select("backlog");
              props.details();
            }}
          />
        )}
      </Match>
      <Match when={"StageList" in props.event && props.event.StageList}>
        {(stages) => (
          <StageList
            stages={stages()}
            selected={props.selected === opensRoadmap(stages().name)}
            open={() => {
              props.select(opensRoadmap(stages().name));
              props.details();
            }}
            go={props.go}
          />
        )}
      </Match>
      <Match when={"PullRequest" in props.event && props.event.PullRequest}>
        {(opened) => (
          <PullRequest
            opened={opened()}
            noun={props.noun}
            selected={props.selected === opened().id}
            open={() => {
              props.select(opened().id);
              props.details();
            }}
          />
        )}
      </Match>
    </Switch>
  );
}

/// The pull request the finish step opened: what it is called, its number, how
/// its checks are getting on, and whether it merges into its base at all.
///
/// The last two are the marks on the end of the head line, and neither is ever
/// guessed at: each is drawn only where something has asked GitHub, and the
/// conflict mark goes the moment a fresh reading says the conflict is gone. See
/// `Checks.tsx` and `Merging.tsx`.
///
/// The whole card is the press, as the two lists beside it are: what is *on* it
/// — the commits and the comments — is in the details pane, fetched from GitHub
/// when this is opened, and there is nothing else on the card to press. The way
/// out to GitHub went with the button it used to sit beside: a card with a link
/// on it has two targets and only one of them is the card, so the link lives in
/// the pane instead, which is where it was already written out in full.
///
/// Which repository it was opened in is drawn beside the number, and only where
/// that is not the conversation's own: an unlabelled card means the work's own
/// repo, and the label earns its place when the pinned block holds a companion
/// repo's pull request as well. The rule a commit's label follows — a
/// conversation ends on one pull request per repository it was worked in.
///
/// Drawn twice, from the pinned block and from the record, because it belongs in
/// both. The two are the same Event and so the same selection: opening either
/// opens the one details pane, and both read as selected while it is open.
function PullRequest(props: {
  opened: PullRequestEvent;
  /// What the Repo's Forge calls one — see [`nounOf`].
  noun: string;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Openable
      kind={styles.pullRequest!}
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>{headed(props.noun)}</h2>
        <span class={styles.number}>#{props.opened.number}</span>
        <Show when={props.opened.repo}>
          {(repo) => <span class={styles.repo}>{repo()}</span>}
        </Show>
        {/* On the other end of the line, where every card's second thing sits:
            what is true of the pull request now, beside what it was called when
            it opened. Two marks rather than one — how the checks are, and
            whether it merges at all — and each is drawn only where something
            has asked GitHub about it. */}
        <span class={styles.marks}>
          <Conflict merging={props.opened.merging} />
          <Checks checks={props.opened.checks} />
        </span>
      </div>

      <p class={styles.pullRequestTitle}>{props.opened.title}</p>
    </Openable>
  );
}

/// Whether there is a card to draw at a row of the record.
///
/// True of every kind but the two lists, which are the only Events with no
/// content of their own: what is drawn at one is the worktree read live, and a
/// worktree that has been taken away — which is every closed conversation —
/// leaves the moment on the record with nothing to show for it.
///
/// The row goes with the card rather than standing empty. The record is a
/// column with a rem between its rows, so a row with nothing in it is not
/// nothing: it is two rems of blank paper where the backlog landed, which reads
/// as something missing rather than as something that never had a card.
function drawable(event: TimelineEvent): boolean {
  if ("TaskList" in event) {
    return event.TaskList.list !== null;
  }

  if ("StageList" in event) {
    return event.StageList.roadmaps.length > 0;
  }

  return true;
}

/// The backlog on the record, at the row that says it landed on the branch.
///
/// The same card the pinned block holds, and the same reading behind both — the
/// server hands the one it took over twice. Nothing at all where there is
/// nothing left to read: a worktree that has been taken away leaves the moment
/// on the record with no list to show for it, and [`drawable`] above takes the
/// row with it.
function TaskListRow(props: {
  reached: TaskListReached;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Show when={props.reached.list}>
      {(tasks) => (
        <TaskList tasks={tasks()} selected={props.selected} open={props.open} />
      )}
    </Show>
  );
}

/// And the roadmap on the record, at the row that says it landed.
///
/// Every roadmap the branch wrote to rather than one, because the pinned block
/// holds every one of them too — ordinarily that is exactly one. Which is why
/// the selection travels down here whole rather than as a yes or no: each card
/// opens its own roadmap, and the one that is open is the one that is selected.
function StageListRow(props: {
  reached: StageListReached;
  selected: Opening | null;
  select: (opening: Opening) => void;
  details: () => void;

  /// Handed on to the rows that lead to a Conversation, so the copy here and the
  /// pinned copy above lead to the same ones: they are the one roadmap read
  /// once — see [`StageList`].
  go?: (conversation: number) => void;
}): JSX.Element {
  return (
    <For each={props.reached.roadmaps}>
      {(stages) => (
        <StageList
          stages={stages}
          selected={props.selected === opensRoadmap(stages.name)}
          open={() => {
            props.select(opensRoadmap(stages.name));
            props.details();
          }}
          go={props.go}
        />
      )}
    </For>
  );
}

/// Whether one entry of a list is finished, drawn the way the file it is read
/// out of writes it: an empty box, or a checked one.
///
/// The glyph and nothing else — it is the same fact the row's own `state` word
/// carries, so it is hidden from anything that reads rather than looks, and the
/// word is what those get.
function Box(props: { done: boolean }): JSX.Element {
  return (
    <span class={styles.box} aria-hidden="true">
      {props.done ? "☑" : "☐"}
    </span>
  );
}

/// The entries a windowed list is not showing, in the place they are hidden at:
/// either end of the window, and the gaps inside one that is drawing the list in
/// stretches.
///
/// An ellipsis rather than a count, because what it says is that the list goes
/// on and the card is not the place to read it in — the details pane the card
/// opens is, and it holds every entry. Nothing at all where the list runs to
/// that end already: a row saying none are hidden is a row about nothing.
///
/// The count itself is in words beside the glyph, out of the layout and still
/// in the document, the way a task row's state word is: an ellipsis read aloud
/// says nothing whatever. Its own class rather than that word's, because a
/// stage's state word is drawn where a task's is not, and a mark saying how
/// far the list goes on is not what either card draws.
function Hidden(props: { count: number }): JSX.Element {
  return (
    <Show when={props.count > 0}>
      <li class={styles.more}>
        <span aria-hidden="true">…</span>
        <span class={styles.count}>{props.count} more</span>
      </li>
    </Show>
  );
}

/// The backlog: where the work has got to in it, and how far through it that
/// is.
///
/// Five entries rather than the whole list — the ones around the task being
/// worked, with an ellipsis wherever the rest of them are. It is the one thing
/// a conversation being built from a backlog is *about*, so it is pinned above
/// the record for the whole of one, and a card that grew with the backlog would
/// push the record out from under itself. The progress line still counts the
/// whole list; see `windowing.ts` for where the five sit.
///
/// It opens, and what it opens is not the list again: each entry names a
/// document in `.tasks/` that says what that task is, and those are what the
/// details pane holds — see `Backlog.tsx`. The whole card is the press, as a
/// document's card is, because there is nothing else on it to press.
///
/// Read out of `.tasks/` in the worktree every time the page reads the
/// conversation, so a task finishing moves this without anybody pressing
/// anything — in the pinned block and at the row on the record where the
/// backlog landed alike, both being drawn from the one reading. Drawn twice and
/// selected once for the reason the pull request beside it is: the two are one
/// backlog, so opening either opens the one details pane and both read as
/// selected while it is open.
function TaskList(props: {
  tasks: TaskListEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  const done = () => props.tasks.tasks.filter((task) => task.done).length;

  // What the card draws: five entries around the one being worked, and the
  // count of what is out of sight at either end. The progress line above them
  // keeps counting the whole list, which is what it is there for.
  const shown = createMemo(() =>
    windowed(props.tasks.tasks, (task) => task.done),
  );

  return (
    <Openable
      kind={styles.taskList!}
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>Task List</h2>
        <Show when={props.tasks.feature !== ""}>
          <span class={styles.feature}>{props.tasks.feature}</span>
        </Show>
        <span class={styles.progress}>
          {done()} of {props.tasks.tasks.length} done
        </span>
      </div>

      <ol class={styles.tasks}>
        <For each={shown().stretches}>
          {(stretch) => (
            <>
              <Hidden count={stretch.hidden} />
              <For each={stretch.entries}>
                {(task) => (
                  <li classList={{ [styles.done!]: task.done }}>
                    <Box done={task.done} />
                    <span class={styles.what}>{task.title}</span>
                    {/* At the far end of the row, where it is out of the way of
                        the reading: what a backlog is scanned for is which
                        titles are left, and a number is what one is quoted by
                        afterwards. */}
                    <span class={styles.n}>{task.number}</span>
                    {/* The word travels with the row rather than being drawn by
                        the stylesheet, so a list read aloud or copied out still
                        says which tasks are finished. */}
                    <span class={styles.state}>
                      {task.done ? "done" : "to do"}
                    </span>
                  </li>
                )}
              </For>
            </>
          )}
        </For>
        <Hidden count={shown().after} />
      </ol>
    </Openable>
  );
}

/// The roadmap: where the effort has got to in it, and how far through it that
/// is.
///
/// Beside the task list and drawn the same way, windowed to five and all,
/// because it is the same kind of thing one level up — and it is read out of `docs/roadmaps/` in the worktree
/// every time the page reads the conversation, so a stage finishing moves this
/// without anybody pressing anything, in both of the places it is drawn.
///
/// The window is over every stage in flight rather than over one place the work
/// is at, which is where the roadmap's card parts company with the backlog's:
/// stages run side by side, and three of them running is three rows whatever
/// else gives way for them — see `windowing.ts`.
///
/// It opens the same way too, and what it opens is not the list again: each
/// entry names a brief beside `ROADMAP.md` that says what that stage is for, and
/// those are what the details pane holds — see `Roadmap.tsx`.
///
/// **Except the rows the record names a Conversation for**, which are the one
/// thing on this card that is a press of its own: a stage the record knows is
/// somebody's leads to the Conversation working it, where a reader following a
/// roadmap wants to go rather than to a brief they have read. Every other row,
/// and the head above them, open the roadmap the way the whole surface always
/// did — see [`StageRow`].
///
/// Which roadmap this is, is the one this branch has written to: a repository
/// keeps its finished roadmaps, and a conversation is about the one it touched.
/// It is also what the card opens *by* — a branch that touched two roadmaps has
/// two cards, and each of them opens its own.
function StageList(props: {
  stages: StageListEvent;
  selected: boolean;
  open: () => void;

  /// The way to a Conversation, for the rows that lead to one. Absent where
  /// there is nowhere to go: a share has no list of Conversations to reach, and
  /// carries no roadmap either — see [`Timeline`], where the same absence is the
  /// way back out.
  go?: (conversation: number) => void;
}): JSX.Element {
  const done = () =>
    props.stages.stages.filter((stage) => settled(stage.state)).length;

  // The same window the task list draws, because it is the same card one level
  // up — over every stage in flight rather than over the one place a backlog is
  // worked at, which is the one thing a roadmap tells it that a backlog cannot.
  // See `windowing.ts`.
  const shown = createMemo(() =>
    windowed(
      props.stages.stages,
      (stage) => settled(stage.state),
      (stage) => inFlight(stage.state),
    ),
  );

  return (
    <Openable
      kind={styles.stageList!}
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>Roadmap</h2>
        <span class={styles.feature}>
          {props.stages.title || props.stages.name}
        </span>
        <span class={styles.progress}>
          {done()} of {props.stages.stages.length} done
        </span>
      </div>

      <ol class={styles.stages}>
        <For each={shown().stretches}>
          {(stretch) => (
            <>
              <Hidden count={stretch.hidden} />
              <For each={stretch.entries}>
                {(stage) => (
                  <li classList={{ [styles.done!]: settled(stage.state) }}>
                    <StageRow stage={stage} go={props.go} />
                  </li>
                )}
              </For>
            </>
          )}
        </For>
        <Hidden count={shown().after} />
      </ol>
    </Openable>
  );
}

/// One stage's row: its box, its title, where it is and the number it answers
/// to — and, where the record names the Conversation working it, the press that
/// goes there.
///
/// A `button` where it leads somewhere and a plain `span` where it does not, so
/// the column is one shape whichever of its rows lead anywhere and what changes
/// is only whether a row is a target of its own. `CardButton`'s own bargain one
/// level down: a surface with nothing behind it is drawn as the surface rather
/// than as something that can be pressed and then refuses. The row that leads
/// nowhere keeps no tab stop and hears no key; the pointer over it is the card's
/// own, the card being a press wherever the hand is on it.
///
/// Two kinds of row lead nowhere, and they are the rows that always read rather
/// than pressed: a stage nothing has started, and one worked by hand or by the
/// old tools, which Verkstead's record holds nothing about. Both fall through to
/// the card, which opens the roadmap's briefs from anywhere on it.
///
/// And the press it does have, it keeps: the whole surface of the card is the
/// press that opens the roadmap, so a click would open the pane on its way up,
/// and the card's own Enter would take the key off this button before the
/// browser could make a click of it — the card is an `article` standing in for a
/// button and answers both itself, see `CardButton.tsx`. Stopping the two here is
/// what makes this the row's press rather than the card's.
///
/// Nothing is said about where it goes beyond the row's own words, as nothing is
/// said on the card about the pane it opens: what a reader has in front of them
/// is a roadmap, and the row is the stage.
function StageRow(props: {
  stage: StageEntry;
  go: ((conversation: number) => void) | undefined;
}): JSX.Element {
  /// Which Conversation this row leads to, or `null` where it leads nowhere —
  /// the record naming none, or there being nowhere to go from this Timeline at
  /// all.
  const leads = (): number | null =>
    props.go === undefined ? null : props.stage.conversation;

  return (
    <Dynamic
      component={leads() === null ? "span" : "button"}
      class={styles.stage}
      type={leads() === null ? undefined : "button"}
      onClick={(event: MouseEvent) => {
        const conversation = leads();
        if (conversation === null) return;

        event.stopPropagation();
        props.go?.(conversation);
      }}
      onKeyDown={(event: KeyboardEvent) => {
        if (leads() !== null && (event.key === "Enter" || event.key === " ")) {
          event.stopPropagation();
        }
      }}
    >
      <Box done={settled(props.stage.state)} />
      <span class={styles.what}>{props.stage.title}</span>
      {/* Where the stage is, in the words the server's reading settled — drawn
          rather than kept for the readers that need words, which is the one
          place this row parts company with a task's. A box can say two of the
          states there are, and one of them names stages, so the word is what
          the row says and the box rides along. */}
      <span class={styles.state}>{stageState(props.stage.state)}</span>
      {/* At the far end of the row, as a task's is, and for the reason a
          task's is. */}
      <span class={styles.n}>{props.stage.number}</span>
    </Dynamic>
  );
}

/// The handoff the grilling wrote on its way out.
///
/// A card and not a line, because it is a document: what the grilling settled,
/// written down for the session that builds it — and the human reads the same
/// copy the implementation is primed with, which is the whole point of it
/// landing here rather than being passed along out of sight.
///
/// Read-only, unlike the Brief beside it. It is the agent's account of a
/// conversation that is over, and a document the human could edit afterwards
/// would be a record of something that never happened.
///
/// Clamped, and opened by pressing it: a settled handoff runs to a page or two,
/// and a timeline that had to be scrolled past one to reach what happened next
/// is a record nobody reads.
function Handoff(props: {
  handoff: HandoffEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Openable
      kind={styles.handoff!}
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>Handoff</h2>
      </div>
      <Clamped class={styles.handoffBody!} html={props.handoff.html} />
    </Openable>
  );
}

/// A Memo a building session left for the sessions after it.
///
/// Headed by its kind, the way the handoff's and a notice's cards are, with the
/// title the session gave it under the head on one line — and nothing else. A
/// memo is read in its pane, which is where who left it, the whole of what it
/// says and the one act on it all are; the card is what tells one memo from
/// the next down a column of them, and the title is what does that.
///
/// A retired one strikes its title through and says nothing more: it has left
/// every later prompt, and the record says it was there.
function Memo(props: {
  memo: MemoEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Openable
      kind={`${styles.memo!}${props.memo.retired ? ` ${styles.retired!}` : ""}`}
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>Memo</h2>
      </div>
      <p class={styles.memoTitle}>{memoTitle(props.memo)}</p>
    </Openable>
  );
}

/// Something Verkstead did on its own account: the stage it started, where the
/// branch went, a roadmap with nothing left to run — or a stop, which is what
/// stopped the run, why, and what the evidence was.
///
/// A card that opens, like every other event with a full self. It was the one
/// that did not: what a notice had to say was drawn whole where it stood, which
/// works for the line about a stage starting and not at all for a stop — that
/// one is a paragraph and two blocks of terminal output, and a record with a
/// couple of them on it was a record to be scrolled past rather than read. So
/// the card is a line and the whole of it is a press away, which is what the
/// handoff and the instruction beside it already do.
///
/// One line rather than the three a document's card shows, because a notice is
/// not a document: what it has to say is a sentence, and the sentence is what
/// tells one notice from another down a column of them. The same ellipsis
/// either way — it was the fade over a document that used to tell the two
/// apart, and the documents have come round to the ellipsis as well.
///
/// It is rendered markdown, because what it names — a branch, a stage, a file
/// the repository records its process in — reads better set apart from the
/// prose around it. Which is also why it is an `Openable`: a link inside a
/// button is not something a browser will have.
///
/// Marked while it is what the conversation is blocked on, which is now the
/// whole of how a stop is found on the record: the status button says the work
/// has stopped and the mark says where. Read off `blocked_on` rather than off
/// being the open one, because the two say different things — a notice being
/// read is not a notice the work stopped at.
function Notice(props: {
  notice: NoticeEvent;
  blocked: boolean;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Openable
      kind={
        props.blocked ? `${styles.notice} ${styles.blocking}` : styles.notice!
      }
      selected={props.selected}
      open={props.open}
    >
      <div class={styles.eventHead}>
        <h2>Notice</h2>
      </div>
      <div
        class={`${styles.noticeBody} markdown`}
        innerHTML={props.notice.html}
      />
    </Openable>
  );
}

/// What somebody asked for by hand, once: the instruction a manual task was set
/// going with.
///
/// Nothing sets another going. A steer into implementing carries the instruction
/// now, and the session it starts drives the conversation rather than standing
/// beside it — so this is a record of something that happened, kept and read
/// rather than rewritten.
///
/// A card like the notice above it, and read the same way: it is what was asked
/// for, in somebody's own words, and there is nothing to open and nothing to
/// answer. It is rendered markdown, because that is what was typed.
///
/// What the session it started went on to do is not drawn here. That arrives as
/// the events any work arrives as — what it printed, what it asked, what it
/// committed — under this one and in the order it happened.
function ManualTask(props: { manual: ManualTaskEvent }): JSX.Element {
  return (
    <div class={`${styles.manualTask} markdown`} innerHTML={props.manual.html} />
  );
}

/// A move: the Conversation changing hands, said as the transition itself.
///
/// A line and not a card, because there is nothing to it but the fact and the
/// time — everything a move has to say is already in the two. Centred, so the
/// run of cards is what the eye follows and the moves read as the joins between
/// them.
///
/// Both states, `Grilling → Implementing`, rather than a verb phrase for the one
/// that was moved to: where the work has got to is a step from somewhere, and a
/// line saying only where it arrived leaves the reader to remember where it
/// was. The state it came from is [`movedFrom`]'s to say.
///
/// Every state is said in the word its Process's manifest gives it, read off
/// the Conversation's Process — see `provided.ts`. The three that are
/// Verkstead's own, Draft among them, are worded there.
function Moved(props: {
  from: MovedEvent | null;
  moved: MovedEvent;
  process: ProvidedProcess;
}): JSX.Element {
  const word = (moved: MovedEvent | null) =>
    stateWord(props.process, moved?.state ?? "draft");
  const tone = () => styles[props.moved.state.toLowerCase()];

  return (
    <p
      class={styles.moved}
      classList={tone() === undefined ? {} : { [tone()!]: true }}
    >
      {word(props.from)} → {word(props.moved)}
    </p>
  );
}

/// A steer: the human saying where the work goes.
///
/// A line and not a card, like the move directly under it, and drawn as the pair
/// they are — this says who decided, and the move says what came of it. Which is
/// the whole reason there are two: a timeline of moves alone could never be read
/// back for the difference between the pipeline arriving somewhere and somebody
/// putting it there.
///
/// Named rather than arrowed, unlike the move: where it came *from* is the move
/// above this one and is already on the page, and what a steer adds is the
/// deciding.
///
/// **A card rather than a line, and every one of them.** What a steer opens is
/// the form the human filled — where it went, what they wrote under it, what
/// they picked to run the work and which repos they asked for — so a steer into
/// wrapping up or done has a pane behind it exactly as one into implementing
/// does. See [`Frozen`](./Steer.tsx).
///
/// **The body is clamped where it carried one**, which is a steer into
/// implementing that wrote an instruction, or one into follow-up, which always
/// writes a brief: either is what a session was sent off to do, so it is a
/// document like the brief and the handoff and is read the same way — three
/// lines here, whole in the details pane.
function Steered(props: {
  steer: SteerEvent;
  process: ProvidedProcess;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  // Asked for by name, as the move below it is, and a target the module has no
  // class for — a state a plugin's process declares — is drawn without one.
  const tone = () => styles[props.steer.target.toLowerCase()];

  return (
    <Openable
      kind={styles.steeredWith!}
      selected={props.selected}
      open={props.open}
    >
      <p
        class={styles.steered}
        classList={tone() === undefined ? {} : { [tone()!]: true }}
      >
        You steered this into{" "}
        {stateWord(props.process, props.steer.target)}
        .
      </p>
      <Show when={props.steer.html}>
        {(html) => <Clamped class={styles.steerBody!} html={html()} />}
      </Show>
    </Openable>
  );
}

/// The word for where a half-written steer is going: the row its picker is on,
/// as the Steer form draws it.
function steeringInto(form: SteerForm, rows: SteerRow[]): string {
  const row = rows.find(
    (one) =>
      one.target === form.target &&
      (one.target !== "Declared" || one.state === form.state),
  );

  return row?.word ?? form.state ?? form.target ?? "";
}

/// The steer being written: the one item on this pane that has not happened
/// yet.
///
/// A card at the end of everything that has, because that is what it is — the
/// press that opened it stopped the drive and left a form beside the
/// conversation, and the form is this card's details pane. It is no event and
/// has no place in the record, which is why it is drawn after all of it and why
/// a share carries no trace of it.
///
/// **In the accent**, which nothing else on the record takes: every other card
/// is something that happened and this is something waiting on the human, said
/// in the colour the sidebar's disc and the *blocked on you* badge are said in.
///
/// **It says where the steer is going as soon as the form has saved once.**
/// *Steer* until then, and *Steering into X* after — so a human coming back to
/// a conversation a day later reads what they had decided off the card rather
/// than by opening it. What the form saves is the target its picker is on, so
/// the first thing typed or ticked is what settles this, whether or not the
/// human ever moved the radio.
function PendingSteer(props: {
  pending: PendingSteerView;
  rows: SteerRow[];
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <CardButton
      class={styles.pendingSteer}
      open={props.selected}
      press={props.open}
    >
      <p class={styles.pendingSteerLine}>
        {props.pending.form.target === null
          ? "Steer"
          : `Steering into ${steeringInto(props.pending.form, props.rows)}`}
      </p>
      <p class={styles.pendingSteerNote}>
        The run has stopped while you decide.
      </p>
    </CardButton>
  );
}

/// The press that asks for a finished conversation's conflict to be resolved.
///
/// A line and not a card, drawn like the steer beside it and the move directly
/// under it, and read as the same pair: this says who decided, and the move says
/// what came of it.
///
/// **Its own line rather than a steer's**, because the two are not the same act.
/// A steer into wrapping opens the branch to be read again — the review goes
/// with it and the whole of the work is read afresh — and this deliberately
/// leaves the review that carried the work to done standing, asking only that
/// the conflict be resolved. Both are the human sending a finished conversation
/// back into its wrap-up, and a record that drew them the same line could never
/// be read back for which of them happened.
///
/// It says nothing about which pull request, for the reason the steer says
/// nothing about which branch: the cards above it are what a conflict is drawn
/// on, and this is the moment somebody acted on one.
function ConflictsResolved(): JSX.Element {
  return <p class={styles.pressed}>You asked for the conflict to be resolved.</p>;
}

/// What a session has printed: what it is, how much of it there is, and what it
/// was run under.
///
/// A button, because the whole of it is in the details pane and this is how it
/// is opened — the summary is two lines, and a grilling session's Capture is an
/// hour of terminal output nobody wants in the middle pane.
///
/// **The head is the words *Agent run***, which is what the card is: the head
/// line of every other card on this pane says which kind of thing it is, and a
/// column of session cards each titled by its own backend was the one card
/// reading differently from all of them. What tells one run from another is on
/// the line under it.
///
/// **That second line is the shared reading in [`../agents`]**, off the three
/// facts the session wrote down as it started — "Claude Code Fable 5 — Work" —
/// with the harness's mark in front of it, which is what makes a column of these
/// scannable: a reader picks the Claude run out of five by its shape before
/// reading a word of any of them. Its elisions are kept, so the card and every
/// other site say the same words about the same run. A run recorded with none of
/// the three has nothing to say there, and the line is not drawn at all — no
/// bare mark and no empty row.
///
/// **Nothing of what the session printed.** A line of it was here, and reading
/// output is what the details pane is for: one line of a terminal is a line
/// somebody has to open the pane to make sense of anyway, and it read as the
/// card's content when it was the card's least useful part.
///
/// It moves while the session runs, which is the point: the page hears the world
/// moved and reads this back, so a session that has just asked something says so
/// here rather than at the end of an hour. And while one runs, this same card is
/// pinned above the record as well — see [`Pinned`].
function AgentOutput(props: {
  output: AgentOutputEvent;
  /// The Profiles as they stand, which says whether the account's own name is
  /// worth saying — `undefined` until the list has been read.
  saved: ProfileEntry[] | undefined;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  const under = () => reading(ran(props.output), props.saved);

  return (
    <CardButton
      class={styles.agentOutput!}
      open={props.selected}
      press={props.open}
    >
      <span class={styles.eventHead}>
        <span class={styles.what}>Agent run</span>
        {/* How far the conversation has got. A session with no Transcript to
            count has no metric at all rather than a zero: there is nothing here
            that took turns, and a `0 turns` would be a claim about it. */}
        <Show when={props.output.turns !== null}>
          <span class={styles.turns}>
            {props.output.turns} {props.output.turns === 1 ? "turn" : "turns"}
          </span>
        </Show>
        {/* And whether anything is still writing it, at the right edge — the
            same mark a sidebar card says the same thing with. */}
        <Mark
          running={props.output.running}
          idle={props.output.idle}
          class={styles.rowMark}
        />
      </span>
      {/* What it was run under, in the ordinary voice: this is a fact about the
          run rather than a caption on the title, and the reading is the one
          every other site says about the same session. */}
      <Show when={under()}>
        {(said) => (
          <span class={styles.ranAs}>
            <HarnessMark of={props.output.agent_type} class={styles.harness!} />
            {said()}
          </span>
        )}
      </Show>
    </CardButton>
  );
}

/// A Question Set the session put to the human, read as the interview it was:
/// a question line and the answer line under it, pair after pair.
///
/// Not a table any more. Three columns never fitted the middle pane, and what
/// they were holding apart is two lines of one exchange: the label leads the
/// question the way the detail page has it lead one, and the answer is set in
/// far enough to clear the label, so the two texts share a left edge and the
/// card reads down rather than across.
///
/// Every pair is drawn — a long Set earns a long card. No document card's clamp
/// here, which would keep four of the questions and hide the rest: what is cut
/// is each line rather than the list, so every question is on the card and the
/// long ones end in an ellipsis. The whole of any of them is a press away.
///
/// A button, as a session's output is, and for the same reason: the whole
/// document is in the details pane, and this is how it is opened.
///
/// One still waiting on the human is the one thing on a Timeline asking for
/// something rather than recording it, and it says so in the disc — the same
/// disc, in the same place, that a Conversation waiting on the human wears in
/// the sidebar. It said it three ways at once before: an accent border round
/// the card, the words *waiting on you* in the head, and nothing at the edge
/// where every other mark on this page lives. The border and the words have
/// gone the way the sidebar's did, and for the same reason — one thing said
/// once, in the alphabet the rest of the app already reads.
///
/// A Set still waiting says so instead of drawing a column of blanks: nothing
/// has been decided yet, and an empty answer would read as a Set that was
/// answered with nothing.
function QuestionSet(props: {
  asked: QuestionSetEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  const standing = () => props.asked.standing;
  const waiting = () => "Waiting" in standing();
  const locked = () => "LockedUnanswered" in standing();

  /// Whether the Set nobody has answered yet was a Deferred Ask. Read off the
  /// standing, which is where the fact lives while it matters: an answered Set
  /// held the work up or did not, and that is over.
  const deferred = () => {
    const how = standing();
    return "Waiting" in how && how.Waiting === "deferred";
  };

  return (
    <CardButton
      class={styles.questionSet!}
      open={props.selected}
      press={props.open}
    >
      <span class={styles.eventHead}>
        <span class={styles.what}>Question set</span>
        <span class={styles.setTitle}>{props.asked.title}</span>
        {/* Who asked, where it was Verkstead rather than the agent. In place of
            the deferred mark, which is how Verkstead's are stored: nobody is
            standing still behind one, and naming the asker says so. */}
        <Show
          when={props.asked.by_verkstead}
          fallback={
            <Show when={deferred()}>
              <span class={styles.deferred}>deferred</span>
            </Show>
          }
        >
          <span class={styles.asker}>asked by Verkstead</span>
        </Show>
        {/* What its lock said, where it said something: Verkstead's, settling
            its own Set. In place of the human's lock's words, which would be
            wrong about it. And the same line beside an answer Verkstead acted
            on, where acting on it did not go as it said. */}
        <Show
          when={!waiting() && props.asked.lock_line}
          fallback={
            <Show when={locked()}>
              <span class={styles.closed}>closed unanswered</span>
            </Show>
          }
        >
          {(line) => <span class={styles.closed}>{line()}</span>}
        </Show>
        {/* And a Set still waiting says so in the disc the sidebar says it in,
            at the right edge of the title's line — the same mark, in the same
            place, as the session running beside it puts its ring. It carries
            its own words, the card having no label of its own and the badge
            that used to say them having gone with the border. */}
        <Show when={waiting()}>
          <span
            class={`${marks.mark} ${marks.waiting} ${styles.rowMark}`}
            role="img"
            aria-label="waiting on you"
          />
        </Show>
      </span>

      {/* Spans rather than the blocks this reads as, laid out as blocks by the
          stylesheet: everything here is inside a button, and a button holds
          phrasing. */}
      <span class={styles.asked}>
        <For each={props.asked.rows}>
          {(row) => (
            <span
              class={styles.ask}
              classList={{ [styles.nested!]: row.nested }}
            >
              <span class={styles.n}>{row.name}</span>
              <span class={styles.question}>{row.question}</span>
              <span class={styles.answer}>
                <Show
                  when={row.answer !== ""}
                  fallback={
                    <span class={styles.open}>
                      {waiting() ? "—" : "unanswered"}
                    </span>
                  }
                >
                  {row.answer}
                </Show>
              </span>
            </span>
          )}
        </For>
      </span>

      {/* And what answering it put on the work, said the way a steer is said:
          a line, in the steer's shape, naming each thing. */}
      <Show when={addedWith(props.asked.added, props.asked.carried_on)}>
        {(said) => <span class={styles.added}>{said()}</span>}
      </Show>
    </CardButton>
  );
}

/// What a question set's answer added to the work, in a sentence per kind: the
/// MCP servers, the skill packs, the repos and the devices the agent may move
/// it to (ADR-0028).
/// `null` where it added nothing, which is nearly every set. And where the
/// session waiting on it was ended to be carried on with them, a last sentence
/// saying so.
export function addedWith(
  added: Added[],
  carriedOn: boolean = false,
): string | null {
  const servers = added.flatMap((one) =>
    "Server" in one ? [one.Server.name] : [],
  );
  const packs = added.flatMap((one) => ("Pack" in one ? [one.Pack.name] : []));
  const repos = added.flatMap((one) => {
    if ("Companion" in one) {
      const { name, repo_id, mode, branch } = one.Companion;
      const called = name ?? `repo ${repo_id}`;
      if (mode === "ReadOnly") {
        return [`${called} read-only`];
      }
      return [`${called} read-write${branch === null ? "" : ` on ${branch}`}`];
    }
    if ("OpenedUp" in one) {
      const { name, repo_id, branch } = one.OpenedUp;
      const on = branch === null ? "" : ` on ${branch}`;
      return [`${name ?? `repo ${repo_id}`} opened up to read-write${on}`];
    }
    return [];
  });
  const devices = added.flatMap((one) =>
    "Device" in one
      ? [one.Device.name ?? one.Device.device.slice(0, 8)]
      : [],
  );

  const said = [
    servers.length === 0
      ? null
      : `You added the ${listed(servers)} MCP server${servers.length === 1 ? "" : "s"}.`,
    packs.length === 0
      ? null
      : `You added the ${listed(packs)} skill pack${packs.length === 1 ? "" : "s"}.`,
    repos.length === 0 ? null : `You added ${listed(repos)}.`,
    devices.length === 0
      ? null
      : `You let the agent move this to ${listed(devices)}.`,
    carriedOn
      ? `The agent waiting on it carried on in a new session with ${added.length === 1 ? "it" : "them"}.`
      : null,
  ].filter((line) => line !== null);

  return said.length === 0 ? null : said.join(" ");
}

/// Names run together the way a sentence runs them: `a`, `a and b`,
/// `a, b, and c` — the serial comma `docs/copy.md` asks for.
function listed(names: string[]): string {
  if (names.length < 3) return names.join(" and ");

  return `${names.slice(0, -1).join(", ")}, and ${names.at(-1)}`;
}

/// A Question Set whose stored body this build cannot read: a row saying so,
/// and the reason.
///
/// A row rather than a gap. The ask happened and it is on the record; a Timeline
/// that quietly left it out would be this build deciding a decision never
/// occurred. There is no interview because there is nothing to draw one from,
/// and no standing because nobody is going to answer a Set nobody here can read.
///
/// A button all the same, as every Event with a full self is: what it opens is
/// the stored body, which is what there is of the Set.
function UnreadableSet(props: {
  asked: UnreadableSetEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <CardButton
      class={`${styles.questionSet} ${styles.unreadable}`}
      open={props.selected}
      press={props.open}
    >
      <span class={styles.eventHead}>
        <span class={styles.what}>Question set</span>
        <span class={unreadable.unreadableBadge}>can't be read</span>
      </span>

      <span class={unreadable.unreadableWhy}>{props.asked.why}</span>
    </CardButton>
  );
}

/// A commit a session landed on the branch: what it was called, and how much of
/// the repository it moved.
///
/// A button, as a session's output and a question set are, and for the same
/// reason: the whole of it — the summary drawn out and the diff — is in the
/// details pane, and this is how it is opened.
///
/// Nothing of what the commit said about itself. A few lines of the Commit
/// Summary were clamped here under the counts, and they are the details pane's
/// whole: the card is the line and the size of the change, which is what a
/// column of commits is read down for, and the account of the change is read at
/// the depth it was written for.
///
/// Which repository it landed in is drawn beside the word, and only where that
/// is not the conversation's own: an unlabeled card means the work's own repo,
/// and the label earns its place when a timeline carries the commits of a
/// companion repo as well.
///
/// And whether it is a merge is drawn beside the hash, in that same register. A
/// merge is where a resolution session brought the base branch in and settled
/// its conflicts, and what it carries is the hunks the agent resolved — so its
/// counts and its diff are an ordinary small commit's, and without the word it
/// would read as one. Every other commit is unlabelled, which is the ordinary
/// card, and so is every commit recorded before the record could say.
///
/// Nothing here asks the human for anything. Commits are viewable and have no
/// state of their own: the design gives them no per-commit review, because
/// feedback about the work consolidates in the wrap-up phase.
function Commit(props: {
  commit: CommitEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  const files = () =>
    `${props.commit.files} ${props.commit.files === 1 ? "file" : "files"}`;

  return (
    <CardButton
      class={styles.commit!}
      open={props.selected}
      press={props.open}
    >
      <span class={styles.eventHead}>
        <span class={styles.what}>Commit</span>
        <Show when={props.commit.repo}>
          {(repo) => <span class={styles.repo}>{repo()}</span>}
        </Show>
        <span class={styles.sha}>{props.commit.sha.slice(0, ABBREVIATED)}</span>
        <Show when={props.commit.merge}>
          <span class={styles.merge}>Merge</span>
        </Show>
      </span>

      <span class={styles.subject}>{props.commit.subject}</span>

      <span class={styles.changed}>
        <span class={styles.files}>{files()}</span>
        {/* The signs travel with the numbers rather than being drawn by the
            stylesheet, so a row read aloud or copied out still says which way
            each of them went. */}
        <span class={styles.added}>+{props.commit.insertions}</span>
        <span class={styles.removed}>−{props.commit.deletions}</span>
      </span>
    </CardButton>
  );
}

/// The Brief: the markdown a Conversation starts from, read on the record as
/// the document it is.
///
/// Inline in the Timeline rather than in the details pane, because there is
/// nothing of it the Timeline does not already show — it *is* its own summary.
/// The card is the server's rendering clamped to [`CLAMPED_LINES`], drafting or
/// frozen, and the whole of it is behind the press: no field here and no setup
/// under it, because arranging a piece of work is one act and it happens in a
/// pane of its own — see [`Composer`](./Composer.tsx).
///
/// Which pane the press opens is the round's business rather than the card's. A
/// round still being drafted opens the composer, and a Brief the work has
/// already been started from opens the read-only [`Brief`](./Brief.tsx) pane
/// with the configuration it was frozen with under it.
function Brief(props: {
  conversation: ConversationView;
  brief: BriefEvent;
  selected: boolean;
  open: () => void;
}): JSX.Element {
  return (
    <Openable kind={styles.brief!} selected={props.selected} open={props.open}>
      {/* The heading alone. What a save cannot do is said where a save is
          made, which is the pane rather than this. */}
      <div class={styles.eventHead}>
        <h2>Brief</h2>
      </div>

      <Show
        when={props.brief.markdown !== ""}
        fallback={
          <Empty>
            <Show
              when={props.conversation.adopting}
              fallback={<>Nothing was written.</>}
            >
              Nothing written yet. Starting the stage writes its brief here.
            </Show>
          </Empty>
        }
      >
        <Clamped class={styles.briefBody!} html={props.brief.html} />
      </Show>
    </Openable>
  );
}

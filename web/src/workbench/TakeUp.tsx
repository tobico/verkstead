//! What a take-up can be refused for, in the words of what to go and do about it.
//!
//! A **Review**'s Start is the take-up — the Target field read, a pull request or
//! a branch resolved out of it, and the branch settled against origin — and every
//! way that press can come back is something different for the human to go and
//! do. So each one is a sentence of its own rather than a shared *cannot take
//! up*, and they live here rather than in the composer because the composer is
//! not the only place one is read: the compose page's own create replay carries
//! them to the draft it made.
//!
//! Two of them have a way out of themselves inside them — a pull request another
//! Conversation is still at work on, and the Conversations a start would close
//! that are holding uncommitted changes — so there are two readings here: the
//! sentence, and the sentence with the links. See [`takeUpRefusal`] and
//! [`TakeUpRefusal`].
//!
//! And three of them are not refusals at all. `WouldDiscard`, `WouldSwitch` and
//! `WouldMove` are the press stopping to ask — what a close would throw away,
//! which of the human's own checkouts would be moved off a branch the start
//! needs, and a local branch that has gone its own way from origin's — and the
//! start goes ahead on the press after it, which is why the press reads as going
//! ahead while any of them is drawn. See [`goingAhead`] and [`confirming`].
//!
//! Which are the ones the create replay does *not* carry as a sentence. What answers
//! it is a press rather than anything to go and fix, so it travels whole and the
//! draft's own take-up picks it up as its starting outcome — see `stoppedOnCreate`
//! in [`composing`](./composing.ts). Carried as a sentence it would have told the
//! human to press start again over a press that could only ask the same question
//! over again.

import { A } from "@solidjs/router";
import { For, Show, type JSX } from "solid-js";

import type {
  CheckedOut,
  Confirming,
  TakenUp,
  Uncommitted,
} from "../api/types";
import { pathOf } from "./openings";
import {
  authorGone,
  authorTokenAwaited,
  authorUnpicked,
  companionRefusal,
  otherAuthorHeld,
  profileRefusal,
} from "./Timeline";

/// A local branch that has gone its own way, as the server named it: the branch,
/// the tip it stands at and how many commits of its own would go.
///
/// Read off the generated union rather than written out here, which is the rule
/// everywhere in the viewer: the two languages declare one shape, so they cannot
/// come to disagree about a field. Either of the last two being `null` is
/// something the server could not tell, and each reads differently — see
/// [`goneItsOwnWay`].
type Diverged = Extract<TakenUp, { WouldMove: unknown }>["WouldMove"];

/// Each way of being refused a take-up, in the words of what to go and do about
/// it — for the conversation's own repo.
///
/// One line each rather than a single "cannot take up", for the reason the
/// adoption's own list is one line each: a profile to choose, a branch somebody
/// has pushed to and a branch somebody is standing on are three different jobs,
/// and only the human can tell which they are looking at.
export const TAKE_UP_REFUSAL: Record<Extract<TakenUp, string>, string> = {
  TakenUp: "",
  NoSuchConversation: "This conversation is gone.",
  NotDrafting: "This conversation has already been started.",
  NotHoldingOne:
    "This conversation isn't a review, so there's nothing for it to wrap up.",
  ProcessNotOffered:
    "This process's plugin is switched off or in trouble. Pick another process, or fix the plugin in Settings.",
  NoTarget:
    "The Target field is empty. Name a pull request in it, by link or as #number, or the branch to wrap up.",
  Fork:
    "That pull request's branch is in a fork, so nothing fixed here could be pushed to it.",
  NoImplementationProfile:
    "Choose an implementation profile and model on the brief first.",
  NoReviewProfile: "Choose a review profile and model on the brief first.",
  NoGitAuthor:
    "No git author is set, so Verkstead can't commit on the branch. Set one in Settings first.",
  FetchFailed:
    "Git couldn't fetch from the repo's remote, so nothing was started. The server log says why.",
  NoHeadBranch:
    "Origin has no branch by that name, so there's nowhere for a review to happen. Push it, or name another.",
  BranchAhead:
    "The local branch of that name holds commits origin doesn't. Push them or take them off, and try again.",
  BranchDiverged:
    "The local branch of that name has gone its own way from origin's. Press Start again to be asked about discarding it.",
  FastForwardFailed:
    "Git wouldn't move the local branch on to origin's. The server log says why.",
  WorktreeRefused: "Git wouldn't make the worktree. The server log says why.",
};

/// What to say about a take-up that was refused.
///
/// The ones that carry something with them say it, because in each the thing
/// carried is the whole of what makes it actionable: which repository a
/// companion's failing was in, *where* the head branch is already checked out,
/// which repository a link named, which number GitHub had nothing open under,
/// and what `gh` itself said.
///
/// One of them carries a conversation instead, and this says the sentence
/// without the way there: the line under the press is where the link goes, and
/// it is drawn by [`TakeUpRefusal`].
export function takeUpRefusal(outcome: TakenUp): string {
  if (typeof outcome === "object") {
    if ("Companion" in outcome) {
      return `${outcome.Companion.repo}: ${companionRefusal(outcome.Companion.why)}`;
    }

    if ("AnotherRepository" in outcome) {
      return `That link is a pull request of ${outcome.AnotherRepository.named}, which isn't the repo this conversation is on.`;
    }

    if ("NoSuchPullRequest" in outcome) {
      return `This repo has nothing open under #${outcome.NoSuchPullRequest.number}. It may have been merged, closed, or never opened.`;
    }

    if ("GitHubRefused" in outcome) {
      return `GitHub couldn't be asked about that pull request. ${outcome.GitHubRefused.why}`;
    }

    if ("AlreadyHeld" in outcome) {
      return "Another conversation is still at work on that pull request. Carry on there rather than starting a second one on the same branch.";
    }

    if ("WouldDiscard" in outcome) {
      return `${held(outcome.WouldDiscard.uncommitted)} ${closingThem(outcome.WouldDiscard.uncommitted.length)} Press Start anyway to go ahead.`;
    }

    if ("WouldSwitch" in outcome) {
      const { checkouts, to } = outcome.WouldSwitch;

      return `${standing(checkouts)} Press Start anyway to ${moving(checkouts, to)}.`;
    }

    if ("WouldMove" in outcome) {
      return goneItsOwnWay(outcome.WouldMove);
    }

    if ("SwitchRefused" in outcome) {
      return `Git wouldn't switch your checkout at ${outcome.SwitchRefused.at}, so nothing was started. ${outcome.SwitchRefused.said}`;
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

    return `That branch is already checked out at ${outcome.CheckedOutElsewhere.at}, and git holds one checkout per branch.`;
  }

  return TAKE_UP_REFUSAL[outcome];
}

/// What every drawing of `WouldDiscard` ends on: what would be lost, and what to
/// do about it.
///
/// One sentence rather than two readings of it, because the way out of this one
/// is the press itself rather than anywhere to go: the links say who, and this
/// says what pressing again does.
///
/// Agreeing with how many were named, because a stack is asked about in one list:
/// every conversation standing on a link of it is named by the one press, so
/// several of them and one worktree between them is the sentence a chain of five
/// would have read.
function closingThem(count: number): string {
  return count === 1
    ? "would be closed to make way, and the uncommitted changes in its worktree would go with it."
    : "would each be closed to make way, and the uncommitted changes in their worktrees would go with them.";
}

/// Who is holding something, as the plain sentence names them: by branch, in the
/// order the server gave, and as one clause whether there is one of them or four.
function held(uncommitted: Uncommitted[]): string {
  const branches = uncommitted.map((one) => one.branch).join(", ");

  return uncommitted.length === 1
    ? `The conversation on ${branches}`
    : `The conversations on ${branches}`;
}

/// Which of the human's own checkouts are in the way, as the sentence names them:
/// the one by where it is and the branch it is on, several by where they are.
function standing(checkouts: CheckedOut[]): string {
  const [one, ...more] = checkouts;

  return one !== undefined && more.length === 0 ?
      `Your checkout at ${one.at} is on ${one.branch}, and git holds one checkout per branch.`
    : `Your checkouts at ${checkouts.map((each) => each.at).join(", ")} are on branches this start needs, and git holds one checkout per branch.`;
}

/// What pressing again does to them: each switched to the default branch, or
/// detached at its tip where the default branch is checked out already.
function moving(checkouts: CheckedOut[], to: string): string {
  const one = (each: CheckedOut, it: string): string =>
    each.detaching ? `detach ${it} at ${to}` : `switch ${it} to ${to}`;

  const [only, ...more] = checkouts;

  if (only !== undefined && more.length === 0) {
    return only.detaching ?
        `${one(only, "it")}, since ${to} is checked out already`
      : one(only, "it");
  }

  const each = checkouts.map((checkout) => one(checkout, checkout.at));
  const last = each.pop();

  return `${each.join(", ")} and ${last}`;
}

/// What a stop over a diverged local branch says: what it holds that origin's
/// hasn't, and what pressing again does with it.
///
/// Three readings, because what can be *said* differs and the human is deciding
/// off it. A branch whose commits were counted says how many would go; one git
/// would not say about says that it can't be told; and a name git lists and will
/// not resolve has no tip at all, so pressing again deletes it rather than
/// moving it.
///
/// Origin is not named as a commit in any of them. What the branch would stand
/// at is origin's tip and the human knows which that is; what they're deciding
/// about is the side that goes.
function goneItsOwnWay({ branch, tip, commits }: Diverged): string {
  if (tip === null) {
    return `Git lists a local branch ${branch} and won't resolve it, so what it holds can't be told. Press Start anyway to delete it and cut the branch off origin's.`;
  }

  const held =
    commits === null ?
      "and Verkstead can't tell how it stands against origin's"
    : `and holds ${commits === 1 ? "1 commit" : `${commits} commits`} origin's hasn't`;

  return `The local branch ${branch} is at ${short(tip)}, ${held}. Press Start anyway to move it on to origin's and let what it holds go.`;
}

/// A commit as the stop names one: the first eight characters of it.
///
/// The whole of it is what travels, because the press that confirms is checked
/// against it; eight is what reads on a phone, which is where this is read.
function short(commit: string): string {
  return commit.slice(0, 8);
}

/// The branch a press was stopped over, or `null` where it was not stopped over
/// one.
function wouldMove(outcome: TakenUp | null): Diverged | null {
  return (
      outcome !== null && typeof outcome === "object" && "WouldMove" in outcome
    ) ?
      outcome.WouldMove
    : null;
}

/// The checkouts a press was stopped over, or `null` where it was not stopped
/// over any.
function wouldSwitch(
  outcome: TakenUp | null,
): { checkouts: CheckedOut[]; to: string } | null {
  return (
      outcome !== null &&
        typeof outcome === "object" &&
        "WouldSwitch" in outcome
    ) ?
      outcome.WouldSwitch
    : null;
}

/// The conversations a press was stopped over, or `null` where it was not
/// stopped at all.
///
/// The one reading of that outcome here, because everything the composer wants
/// of it is this list: what the button reads, what the line under it draws, and
/// what the press after it sends back.
function wouldDiscard(outcome: TakenUp | null): Uncommitted[] | null {
  return (
      outcome !== null &&
        typeof outcome === "object" &&
        "WouldDiscard" in outcome
    ) ?
      outcome.WouldDiscard.uncommitted
    : null;
}

/// Whether an outcome is the press stopping to ask rather than refusing.
///
/// What the composer reads it for is the button: a start that has been stopped
/// over what a close would discard, or over the human's own checkouts standing
/// on a branch it needs, is one press away from going ahead, so the press says
/// so. Every refusal answers `false` — there is nothing to press through, only
/// something to go and fix.
export function goingAhead(outcome: TakenUp | null): boolean {
  return (
    wouldDiscard(outcome) !== null ||
    wouldSwitch(outcome) !== null ||
    wouldMove(outcome) !== null
  );
}

/// Nothing confirmed, which is the body of every first press.
export const NOTHING_CONFIRMED: Confirming = {
  discarding: [],
  switching: [],
  moving: null,
};

/// The body of the press after `outcome`: what it stopped over, confirmed, on top
/// of whatever the press before it confirmed.
///
/// On top of rather than instead of, because the two stops are asked one after
/// the other: a start that needs a close and a switch both stops over the discard
/// first and the switch on the press after, and the third press has to carry both
/// answers or the server asks the first question again. Everything that is not a
/// stop confirms nothing.
export function confirming(
  outcome: TakenUp | null,
  before: Confirming,
): Confirming {
  const discard = wouldDiscard(outcome);
  const switching = wouldSwitch(outcome);
  const moving = wouldMove(outcome);

  if (discard === null && switching === null && moving === null) {
    return NOTHING_CONFIRMED;
  }

  return {
    discarding:
      discard === null ?
        before.discarding
      : discard.map((one) => one.conversation),
    switching:
      switching === null ?
        before.switching
      : switching.checkouts.map((one) => one.at),
    // The branch and the tip it was named at, and nothing of the count: what the
    // server checks the press against is where the branch stood when the human
    // saw it.
    moving:
      moving === null ?
        before.moving
      : { branch: moving.branch, tip: moving.tip },
  };
}

/// The same, as the line a composer draws under its press — which is the one
/// place these have room for a way out of themselves.
///
/// Two of them have one. The pull request another conversation is still at work
/// on offers that conversation: there is one open conversation per pull request,
/// so the way on is the one that has it rather than a second wrap-up over the
/// same branch. And the conversations a start would close with something
/// uncommitted in them are each a link too — the human is being asked whether to
/// throw that away, and the way to answer it is to go and look.
///
/// Every other refusal is the sentence and nothing else.
///
/// A conversation that has finished with the pull request and left nothing behind
/// is neither of them: the start closes it and takes the pull request up, so
/// there is nothing to refuse and nothing to draw.
export function TakeUpRefusal(props: { outcome: TakenUp }): JSX.Element {
  const stillAtWork = (): number | null =>
    typeof props.outcome === "object" && "AlreadyHeld" in props.outcome
      ? props.outcome.AlreadyHeld.conversation
      : null;

  const holding = (): Uncommitted[] | null => wouldDiscard(props.outcome);

  const refusedSwitch = (): { at: string; said: string } | null =>
    typeof props.outcome === "object" && "SwitchRefused" in props.outcome
      ? props.outcome.SwitchRefused
      : null;

  const diverged = (): Diverged | null => wouldMove(props.outcome);

  const plain = (): JSX.Element => (
    <Show when={stillAtWork()} fallback={takeUpRefusal(props.outcome)}>
      {(conversation) => (
        <>
          <A href={pathOf(conversation())}>Another conversation</A> is still at
          work on that pull request. Carry on there rather than starting a
          second one on the same branch.
        </>
      )}
    </Show>
  );

  return (
    <Show
      when={holding()}
      fallback={
        <Show
          when={wouldSwitch(props.outcome)}
          fallback={
            <Show
              when={diverged()}
              fallback={
                <Show when={refusedSwitch()} fallback={plain()}>
                  {(refused) => (
                    <>
                      Git wouldn't switch your checkout at{" "}
                      <code>{refused().at}</code>, so nothing was started.
                      <pre>{refused().said}</pre>
                    </>
                  )}
                </Show>
              }
            >
              {(gone) => <GoneItsOwnWay {...gone()} />}
            </Show>
          }
        >
          {(switching) => <Switching {...switching()} />}
        </Show>
      }
    >
      {(uncommitted) => (
        <>
          {uncommitted().length === 1 ?
            "The conversation on "
          : "The conversations on "}
          <For each={uncommitted()}>
            {(one, at) => (
              <>
                <Show when={at() > 0}>, </Show>
                <A href={pathOf(one.conversation)}>{one.branch}</A>
              </>
            )}
          </For>{" "}
          {closingThem(uncommitted().length)} Press <strong>Start anyway</strong>{" "}
          to go ahead.
        </>
      )}
    </Show>
  );
}

/// A stop over a local branch that has gone its own way, with the branch and the
/// tip in code: the sentence [`goneItsOwnWay`] says, drawn.
///
/// Nothing to link to, unlike the conversations a close would discard. The way
/// out of this one is the press, and the branch is in the repo rather than
/// anywhere the workbench can open.
function GoneItsOwnWay(props: Diverged): JSX.Element {
  const held = (): JSX.Element =>
    props.commits === null ?
      <>and Verkstead can't tell how it stands against origin's</>
    : <>
        and holds {props.commits === 1 ? "1 commit" : `${props.commits} commits`}{" "}
        origin's hasn't
      </>;

  return (
    <Show
      when={props.tip}
      fallback={
        <>
          Git lists a local branch <code>{props.branch}</code> and won't resolve
          it, so what it holds can't be told. Press{" "}
          <strong>Start anyway</strong> to delete it and cut the branch off
          origin's.
        </>
      }
    >
      {(tip) => (
        <>
          The local branch <code>{props.branch}</code> is at{" "}
          <code>{short(tip())}</code>, {held()}. Press{" "}
          <strong>Start anyway</strong> to move it on to origin's and let what it
          holds go.
        </>
      )}
    </Show>
  );
}

/// A stop over the human's own checkouts, with each path and branch in code: the
/// sentence [`takeUpRefusal`] says, drawn.
function Switching(props: { checkouts: CheckedOut[]; to: string }): JSX.Element {
  const each = (checkout: CheckedOut, it: JSX.Element): JSX.Element =>
    checkout.detaching ?
      <>
        detach {it} at <code>{props.to}</code>
      </>
    : <>
        switch {it} to <code>{props.to}</code>
      </>;

  return (
    <Show
      when={props.checkouts.length === 1 ? props.checkouts[0] : null}
      fallback={
        <>
          Your checkouts at{" "}
          <For each={props.checkouts}>
            {(checkout, at) => (
              <>
                <Show when={at() > 0}>, </Show>
                <code>{checkout.at}</code>
              </>
            )}
          </For>{" "}
          are on branches this start needs, and git holds one checkout per
          branch. Press <strong>Start anyway</strong> to{" "}
          <For each={props.checkouts}>
            {(checkout, at) => (
              <>
                <Show when={at() > 0}>
                  {at() === props.checkouts.length - 1 ? " and " : ", "}
                </Show>
                {each(checkout, <code>{checkout.at}</code>)}
              </>
            )}
          </For>
          .
        </>
      }
    >
      {(only) => (
        <>
          Your checkout at <code>{only().at}</code> is on{" "}
          <code>{only().branch}</code>, and git holds one checkout per branch.
          Press <strong>Start anyway</strong> to {each(only(), <>it</>)}
          <Show when={only().detaching}>
            , since <code>{props.to}</code> is checked out already
          </Show>
          .
        </>
      )}
    </Show>
  );
}

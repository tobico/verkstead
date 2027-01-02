//! The Nudge: the open page being told what moved, and looking again because of
//! it — over the server's stream, and relayed by the service worker off a push
//! (ADR-0009).
//!
//! What a page does about a Nudge is what its kind stands for, which is one
//! table in `src/nudge.ts` — so most of what is below is about which reads a
//! kind causes and, at least as much, which it does not.
//!
//! Driven through `App` for the same reason `resuming` is — what the Nudge acts
//! on is the app's own query client, and a test that built a client of its own
//! would be asserting its own arrangement rather than the app's.
//!
//! The clock is held still throughout, and there is no longer anything for it to
//! run: the ten-second poll is gone (ADR-0009), so every read a page makes here
//! is one something told it to make.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "../src/App";
import type {
  AgentOutputEvent,
  ConversationEntry,
  ConversationView,
  Nudge,
  OnboardingView,
  ProfileEntry,
  PullRequestDetails,
  QuestionSetEvent,
  RepoEntry,
  SetView,
  TimelineEvent,
  TranscriptView,
} from "../src/api/types";
// The badge on a waiting Set, and the date a settled one carries.
import sheet from "../src/set/Sheet.module.css";
import standing from "../src/set/Standing.module.css";
// The mark on a session's row, and the pinned card the timeline holds
// above the record.
import marks from "../src/workbench/Mark.module.css";
import outputPane from "../src/workbench/Output.module.css";
import prPane from "../src/workbench/PullRequest.module.css";
import timeline from "../src/workbench/Timeline.module.css";
// And the tree of the Code pane, whose roots and marks are what a `files` Nudge
// reads back.
import tree from "../src/workbench/Tree.module.css";
// The panes themselves, for the one an Event is opened into.
import shell from "../src/Panes.module.css";
import { drawn, openAgent } from "./bench";
import {
  askedFor,
  json,
  readable,
  reads as readingOf,
  serving,
  whenever,
  type Answer,
} from "./serving";
import { Streaming, stream, streaming } from "./streaming";
import { worker } from "./worker";
import kinds from "./fixtures/nudges.json" with { type: "json" };
import codeRoots from "./fixtures/code-roots.json" with { type: "json" };
import codeStatus from "./fixtures/code-status.json" with { type: "json" };
import onboarding from "./fixtures/onboarding-ready.json" with { type: "json" };
import grilling from "./fixtures/conversation-grilling.json" with { type: "json" };
import drafting from "./fixtures/conversation.json" with { type: "json" };
import wrapping from "./fixtures/conversation-wrapping.json" with { type: "json" };
import conversations from "./fixtures/conversations.json" with { type: "json" };
import profiles from "./fixtures/profiles.json" with { type: "json" };
import repos from "./fixtures/repos.json" with { type: "json" };
import said from "./fixtures/transcript.json" with { type: "json" };
import saidSince from "./fixtures/transcript-more.json" with { type: "json" };
import answered from "./fixtures/set-answered.json" with { type: "json" };
import answering from "./fixtures/set-answering.json" with { type: "json" };

/// The renderer is a page's own doing and neither Set fixture has a Diagram;
/// mocked so nothing here loads megabytes of mermaid.
vi.mock("../src/set/diagrams", () => ({ drawDiagrams: () => () => {} }));

/// And the editor, for the one test below that opens Code: what is asked there
/// is which reads a `files` Nudge causes, never what Monaco drew — so nothing
/// here mounts twenty-three megabytes of it in a jsdom with no layout. See
/// `tests/editing.ts`, which `workbench.test.tsx` stands the same seam in.
vi.mock("../src/workbench/editing", () => import("./editing"));

/// The Conversation the human is looking at, with a session's Question Sets on
/// its Timeline — which is where a Set arrives now that there is no list of
/// them.
const CONVERSATION = grilling as ConversationView;

/// And a Conversation still being drafted, which is where the setup draws its
/// pairing pickers — the one page of the workbench that reads the Agent
/// Profiles by being drawn.
const DRAFTING = drafting as ConversationView;

/// The Conversation the workbench reads, which is what most of this file
/// counts.
const OPENED = `/api/ui/conversations/${CONVERSATION.id}`;

/// The four lists the workbench draws its panes over: the sidebar, the Repos its
/// pickers need, the roadmaps nothing is driving, and the Agent Profiles.
///
/// Three of the four a conversation page does not read by being drawn. What
/// reads the Profiles is a pairing picker, and the pickers are on a draft's
/// setup and in the steer modal; what reads the Repos and the roadmaps is the
/// compose page, whose Repo option is over the one and whose Adopt dropdown is
/// over the other. So the sweeps below count all three at zero on the
/// conversation they open, and each is asked about where it is drawn — see the
/// two tests after the sweep.
///
/// Named because they are counted. Which of them a Nudge moves is the whole
/// question of what a kind stands for, and the reason the tests below can tell
/// a narrow reaction from the widest one.
const SIDEBAR = "/api/ui/conversations";

/// And the sidebar's one setting, which moves when the list does — the archived
/// Conversations being drawn or not is a fact about that list.
const SHOWING_ARCHIVED = "/api/ui/conversations/archived";
const REPOS = "/api/ui/repos";
const ROADMAPS = "/api/ui/abandoned-roadmaps";
const PROFILES = "/api/ui/profiles";

/// What the app fetches alongside the Conversation it is about, held to their
/// own paths so no test has to say what order a page asks in. The release check
/// is among them and out of every count: a Nudge is never about a release, and
/// nothing on the workbench asks for one.
const BESIDE = [
  whenever(SIDEBAR, json(conversations as ConversationEntry[])),
  whenever(SHOWING_ARCHIVED, json({ showing: false })),
  whenever(REPOS, json(repos as RepoEntry[])),
  whenever(PROFILES, json(profiles as ProfileEntry[])),
  whenever(ROADMAPS, json([])),
  whenever("/api/ui/update", json("Current")),
  // And the gate around the router, which the app asks about before it draws
  // anything: a machine with the objective met leaves the workbench standing.
  whenever("/api/ui/onboarding", json(onboarding as OnboardingView)),
];

/// One Set twice over: waiting when the page was drawn, answered from another
/// device by the time a Nudge says to look again.
const WAITING = readable(answering);
const ANSWERED = readable(answered);

/// The Set on the fixture's Timeline that is still waiting, to build an arrival
/// out of: an Event of the shape the server really writes.
///
/// The waiting one rather than the answered one because its title is the
/// Timeline's alone — the answered Set is titled after the Brief above it, and a
/// title drawn twice on one page is not one a test can look for.
const ASKED: QuestionSetEvent = (() => {
  const found = CONVERSATION.timeline.find(
    (event): event is { QuestionSet: QuestionSetEvent } =>
      "QuestionSet" in event && "Waiting" in event.QuestionSet.standing,
  );
  if (!found) {
    throw new Error("the fixture's Timeline should carry a waiting Question Set");
  }
  return found.QuestionSet;
})();

/// What the Timeline already carried when the page was drawn.
const ALREADY_THERE = ASKED.title;

/// Where the Set on that Event is read from, which two tests here hold to its
/// own path: a page fetches more than the one thing a test is about, and an
/// answer left in the sequence goes to whichever of them asked first.
const SET = `/api/ui/sets/${ASKED.set_id}`;

/// And answered alongside the rest for every page that opens the Conversation
/// at its own path: the landing opens that waiting Set, so its pane reads it.
/// A read with no answer would go on retrying on the query client the whole
/// file shares, and the next test to open the Set would be left waiting on it.
/// The two tests about the Set hold the path to answers of their own, after
/// this one.
BESIDE.push(whenever(SET, json(readingOf(WAITING))));

/// The Set the stream is there to be immediate about — put to the human while
/// they are looking straight at the Timeline it lands on.
const ARRIVAL: QuestionSetEvent = {
  ...ASKED,
  id: ASKED.id + 100,
  set_id: ASKED.set_id + 100,
  title: "Whether to keep the outbound queue at all",
  standing: { Waiting: "waiting" },
};

/// The same Conversation a moment later, with the arrival at the foot of its
/// Timeline.
const MOVED_ON: ConversationView = {
  ...CONVERSATION,
  timeline: [...CONVERSATION.timeline, { QuestionSet: ARRIVAL } as TimelineEvent],
};

/// Every kind of Nudge the server writes, off the fixture the server's own
/// tests leave behind — so what these drive the stream with is what really goes
/// down it rather than a guess at it.
const KINDS = kinds as Nudge[];

/// What a Nudge says by default here: a Question Set moved in a Conversation,
/// which is what nearly every test in this file makes happen.
const SET_ARRIVED: Nudge = {
  kind: "set",
  conversation: CONVERSATION.id,
};

/// A stand-in for `navigator.serviceWorker`, the page's end of the relay, which
/// jsdom has none of either.
class Container {
  private readonly listeners = new Set<(event: MessageEvent) => void>();

  addEventListener(
    _name: "message",
    listener: (event: MessageEvent) => void,
  ): void {
    this.listeners.add(listener);
  }

  removeEventListener(
    _name: "message",
    listener: (event: MessageEvent) => void,
  ): void {
    this.listeners.delete(listener);
  }

  /// Whether anything on the page is still listening for a relayed Nudge.
  get listening(): boolean {
    return this.listeners.size > 0;
  }

  /// One message from the worker, as the browser hands it over.
  delivers(data: unknown): void {
    for (const listener of [...this.listeners]) {
      listener(new MessageEvent("message", { data }));
    }
  }
}

/// A browser whose worker can reach this page. Defined on the real navigator
/// rather than stubbed over it, because everything else the app reads there is
/// still wanted — and taken away again after the test.
function attaches(): Container {
  const container = new Container();
  Object.defineProperty(navigator, "serviceWorker", {
    configurable: true,
    value: container,
  });
  return container;
}

/// A push arriving at the service worker and relayed on, as the worker relays
/// it: the message delivered is the worker's own — `assets/sw.js` driven with a
/// real push — so what the page is asked about is what it will really be sent
/// rather than a guess at it.
async function pushed(container: Container): Promise<void> {
  const sw = worker();
  sw.opens();
  await sw.pushes({
    id: ARRIVAL.set_id,
    title: ARRIVAL.title,
    project: "verkstead",
  });

  for (const message of sw.relayed) {
    container.delivers(message);
  }
}

/// The document going away and coming back, which is what an iOS PWA being
/// suspended and reopened looks like from inside the page.
///
/// `visibilityState` is read-only here as it is in a browser, so it is redefined
/// for as long as the test needs it — and taken away again after, like the
/// worker container above.
function away(state: "visible" | "hidden"): void {
  Object.defineProperty(document, "visibilityState", {
    configurable: true,
    value: state,
  });
  document.dispatchEvent(new Event("visibilitychange"));
}

beforeEach(() => {
  vi.useFakeTimers();
  streaming();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  // Back to the state jsdom's own document reports.
  delete (document as { visibilityState?: unknown }).visibilityState;
  // The property is this test's own, over a navigator every other test shares.
  delete (navigator as { serviceWorker?: unknown }).serviceWorker;
});

describe("the Nudge stream", () => {
  it("listens on the server's stream for as long as the app is running", () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, json(CONVERSATION));
    const { unmount } = render(() => <App />);

    expect(stream().url).toBe("/api/ui/nudges");

    unmount();

    // Nothing is left holding a connection open behind a page that is gone.
    expect(stream().closed).toBe(true);
  });

  it("shows the Set a Nudge is about, the moment it is told", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, json(CONVERSATION), json(MOVED_ON));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();

    stream().nudges(SET_ARRIVED);

    await waitFor(() => screen.getByText(ARRIVAL.title));
    // The clock never moved and nothing here runs on one: the second read is
    // the Nudge's doing and nothing else's.
    expect(askedFor(fetching, OPENED)).toBe(2);
  });

  it("reads everything back when a dropped stream reconnects", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    // Answered from another device while the stream was dead — so what the page
    // has to catch up on is a Set leaving the list, which no Nudge arrived to
    // say. The reconnect is the whole of the news.
    serving(...BESIDE, json(MOVED_ON), json(CONVERSATION));
    render(() => <App />);
    stream().opens();
    await waitFor(() => screen.getByText(ARRIVAL.title));

    stream().opens();

    await waitFor(() => expect(screen.queryByText(ARRIVAL.title)).toBeNull());
  });

  it("asks for nothing when the stream first opens", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, json(CONVERSATION));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));

    stream().opens();
    await vi.advanceTimersByTimeAsync(0);

    // The page has just read the world; opening the stream it reads the world
    // over is not news that the world moved.
    expect(askedFor(fetching, OPENED)).toBe(1);
  });

  it.each([
    ["a kind this page has never heard of", { kind: "weather", conversation: 1 }],
    ["a Nudge that is not JSON at all", "nudge"],
    ["a Nudge with nothing in it", ""],
  ])("reads everything back for %s", async (_what, wire) => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, json(CONVERSATION), json(MOVED_ON));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    // The sidebar's list is the only one among them: nothing on a conversation
    // page reads the Repos, the roadmaps or the Profiles, so there is no query
    // of any of the three for a re-read to land in.
    const lists = [SIDEBAR].map((path) => askedFor(fetching, path));
    stream().opens();

    stream().nudges(wire);

    // A page against a server newer than itself, which is every page between a
    // deploy and a reload: what it cannot read it treats as everything having
    // moved, which is what it used to do about everything.
    await waitFor(() => screen.getByText(ARRIVAL.title));
    expect(askedFor(fetching, OPENED)).toBe(2);
    [SIDEBAR].forEach((path, at) => {
      expect(askedFor(fetching, path), `${path} was not read again`).toBe(
        lists[at]! + 1,
      );
    });
  });

  it("asks for nothing on a timer", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, json(CONVERSATION));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();

    await vi.advanceTimersByTimeAsync(10 * 60 * 1000);

    // The poll this page used to keep up on is gone (ADR-0009). Ten minutes of
    // it: what stands behind a Nudge that never arrived is the catch-up on
    // coming back, not a clock.
    expect(askedFor(fetching, OPENED)).toBe(1);
  });
});

/// The session's output on the Conversation the fixtures open.
const OUTPUT: AgentOutputEvent = (() => {
  const found = CONVERSATION.timeline.find((event) => "AgentOutput" in event);
  if (!found || !("AgentOutput" in found)) {
    throw new Error("the fixture's Timeline should carry a session's output");
  }
  return found.AgentOutput;
})();

/// The same Conversation with that session still talking — which is the moment
/// this whole file is about, and one no fixture holds: a fixture is a payload
/// rather than a moment.
const TALKING: ConversationView = {
  ...CONVERSATION,
  timeline: CONVERSATION.timeline.map((event) =>
    "AgentOutput" in event
      ? { AgentOutput: { ...event.AgentOutput, running: true } }
      : event,
  ),
};

/// Where the open pane reads what that session has been saying.
const TRANSCRIPT_OF_IT = `/api/ui/conversations/${CONVERSATION.id}/transcript/${OUTPUT.id}`;

/// The record itself, and what the session said after it.
const SAID = said as TranscriptView;
const SAID_SINCE = saidSince as TranscriptView;

/// And where the pane asks for the second of those: the cursor the first
/// reading ended at, handed back as the server wrote it.
const REST_OF_IT = `${TRANSCRIPT_OF_IT}?after=${encodeURIComponent(
  SAID.cursor,
)}`;

/// The workbench with that session's output open, its Transcript to hand — and
/// the rest of it for the reading the next Nudge sets off.
function theTalking() {
  return serving(
    ...BESIDE,
    whenever(OPENED, json(TALKING)),
    whenever(TRANSCRIPT_OF_IT, json(SAID)),
    whenever(REST_OF_IT, json(SAID_SINCE)),
  );
}

/// The Conversation that has a pull request, and what is on it.
const WRAPPED = wrapping as ConversationView;
const WRAPPED_UP = `/api/ui/conversations/${WRAPPED.id}`;

const PULL_REQUEST = (() => {
  const found = WRAPPED.pinned.find((event) => "PullRequest" in event);
  if (!found || !("PullRequest" in found)) {
    throw new Error("the fixture should carry a pull request");
  }
  return found.PullRequest;
})();

/// Where the open pane asks GitHub, through the server, what is on it.
const WHAT_IS_ON_IT = `/api/ui/conversations/${WRAPPED.id}/pull-request/${PULL_REQUEST.id}`;

const CARRIED: PullRequestDetails = {
  commits: [{ sha: "d41f8a3b6c2e91750f4a8c3d5b7e2f10a9c6d4b8", subject: "chore: finish" }],
  comments: [],
  checks: [],
};

/// The workbench with that pull request to hand.
function theWrapping() {
  return serving(
    ...BESIDE,
    whenever(WRAPPED_UP, json(WRAPPED)),
    whenever(WHAT_IS_ON_IT, json(CARRIED)),
  );
}

/// A member of this device's cluster, by the Device Id a Nudge of its news
/// carries: sixteen random hex bytes, as every Verkstead's is.
const MEMBER = "8f2a1c0b4d6e7f902b13c4d5e6f70819";

/// Where a call for that member stands. The prefix takes the place of `/api/ui`,
/// so the far end sees the path the browser would have written locally — see
/// `reaching.ts`, and `relaying.rs` on the other side of it.
const at = (path: string) => `/api/ui/members/${MEMBER}${path}`;

/// And where the page it is drawn on stands.
const onTheMember = (path: string) => `/devices/${MEMBER}${path}`;

/// The member's own Conversation, at the same number as this device's: every
/// Verkstead issues a 3, so the two collide by construction and nothing but the
/// device tells them apart.
const ON_THE_MEMBER = at(`/conversations/${CONVERSATION.id}`);

/// The workbench with a member on the other end of it: this device answers for
/// its own sidebar, and everything the open Conversation is drawn from comes back
/// under the member's prefix.
function theMember(...answers: Answer[]) {
  return serving(
    ...BESIDE,
    whenever(ON_THE_MEMBER, json(CONVERSATION)),
    whenever(at("/repos"), json(repos as RepoEntry[])),
    whenever(at("/profiles"), json(profiles as ProfileEntry[])),
    ...answers,
    // Anything neither side was asked for is a refusal rather than a throw, so a
    // pane these tests are not about draws its error and says nothing here.
    json({ error: "nothing serves that" }, 404),
  );
}

/// The five reads every kind is judged against below.
const COUNTED = [OPENED, SIDEBAR, REPOS, ROADMAPS, PROFILES];

/// How many times each of them has been made.
function reads(fetching: ReturnType<typeof serving>): Record<string, number> {
  return Object.fromEntries(
    COUNTED.map((path) => [path, askedFor(fetching, path)]),
  );
}

/// Which of them each kind of Nudge is about: the viewer's side of the
/// vocabulary, written out where a reader can see the whole of it at once.
///
/// A kind the server writes and this leaves out fails the sweep below rather
/// than quietly reading everything, which is what an unrecognised kind does at
/// runtime and is not something to discover from a fixture.
const ABOUT: Record<string, readonly string[]> = {
  // The kind that arrives twice a second while a session talks: it moves the
  // Transcript alone, and the Transcript is not among the five.
  transcript: [],
  screen: [OPENED],
  commit: [OPENED],
  // The one kind that is only ever about a pane that happens to be open: a file
  // written in a worktree moves no record at all — no Event, no Timeline row,
  // nothing in the sidebar — so none of the five moves for it, and neither does
  // the conversation itself. What it does move is the Code pane's tree, asked
  // about where that is drawn in the test after this sweep.
  files: [],
  // What a member's terminals are listening on, which is read by the device that
  // attached to them over the link rather than by any page.
  ports: [],
  // What is in front of a terminal opened for a preview, which only the Code
  // pane reads — and it is not open in this sweep. Its row's icon following
  // the run is asked about where the box is drawn.
  terminals: [],
  // And what this device forwards, which the sidebar's foot reads — a read
  // that is none of the five, asked about where it is drawn after this sweep.
  forwards: [],
  set: [OPENED, SIDEBAR],
  liveness: [OPENED],
  conversation: [OPENED, SIDEBAR],
  conversations: [SIDEBAR],
  // Both lists this kind moves are the compose page's, and the sweep opens a
  // conversation: the registered Repos are read by the Repo option, and the
  // roadmaps nothing is driving by the Adopt dropdown beside it. Asked about
  // where they are drawn, in the test after this sweep.
  repos: [],
  // Every workbench pane draws the list now, a picker or no picker: the status
  // button says who is running and the record says who ran, and both are read
  // against the saved accounts. Once however many of them are mounted — one
  // key, one query, one re-read.
  profiles: [PROFILES],
  // The one list of Authors, which the Brief's Author fact reads — a pane this
  // sweep never opens — and the Git switcher and the Repos pane beside it.
  authors: [],
  // The Instructions text, which the settings page alone draws — a pane this
  // sweep never opens.
  instructions: [],
  // And a work setting, which the settings page alone draws too — how a
  // conflict is resolved, to begin with.
  work_settings: [],
  // The declared MCP servers, which the settings page and the Attach menu
  // draw off the settings — neither among the panes this sweep opens — and
  // the open Conversation, whose chips say whether each name is still
  // declared and whether two declarations clash over it.
  mcp_servers: [OPENED],
  // An heir named for a device that left the cluster, which no page draws:
  // the stage that was waiting on that home moves with a Nudge of its own.
  heirs: [],
  // The installed Plugins, which the settings page draws and the Attach
  // menu's Skill packs off them — neither among the panes this sweep opens —
  // and the open Conversation, whose pack chips say whether anything loaded
  // still provides each.
  plugins: [OPENED],
  // The joins in flight, which move the list the modal is drawn from and the
  // Devices section of the Remote access pane. Neither is among the five: the
  // modal is read by the shell rather than by a page, and the Devices section
  // is a settings pane this sweep never opens. The sidebar is, for the reason
  // the kind below names it — an Allow settled is a membership that moved.
  joins: [SIDEBAR],
  // And the cluster moving with no join here to have moved it, which names that
  // same Devices section — a settings pane this sweep never opens — and the
  // sidebar. The membership decides which rows are on the merged list and
  // whether any row carries a machine at all, so a device unlinked is its
  // Conversations to take off the list and the last one unlinked is every
  // remaining row to redraw without a device. And the Profiles, every card
  // drawing a line per device of the cluster, and a device first linking
  // naming its own unnamed Profiles after itself in the write that links it.
  devices: [SIDEBAR, PROFILES],
  // And what is out there rather than in the cluster: a device nobody has typed
  // an address for was heard advertising itself, or one that had been heard
  // stopped. It names the Discovered list under that same section — not the
  // membership beside it, the two being two readings — and that pane is one this
  // sweep never opens either.
  discovered: [],
  // Everything of one device's, which is what a member's stream says the moment
  // it is taken up: it knows nothing about what it missed. The Nudges in this
  // sweep carry no device, so what it names here is everything of *this*
  // device — which is whatever the page has on screen rather than every path
  // below it: the three the conversation page is drawn over, and not the two it
  // never asks for. A member's, aimed at that member alone, is the describe
  // after this one.
  everything: [OPENED, SIDEBAR, PROFILES],
};

describe("what a Nudge is about", () => {
  it.each(KINDS.map((moved) => [moved.kind, moved] as const))(
    "reads back what a Nudge of kind %s names, and nothing else",
    async (kind, moved) => {
      const about = ABOUT[kind];
      expect(
        about,
        `the server writes a Nudge of kind ${kind} and this page has no reaction for it`,
      ).toBeDefined();

      // Pointed at the Conversation this page has open. The fixture scopes its
      // Nudges to a Conversation of its own, which is what the sweep after this
      // one is about.
      const here =
        "conversation" in moved
          ? { ...moved, conversation: CONVERSATION.id }
          : moved;

      window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
      const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
      render(() => <App />);
      await waitFor(() => screen.getByText(ALREADY_THERE));
      stream().opens();
      const before = reads(fetching);

      stream().nudges(here);
      await vi.advanceTimersByTimeAsync(0);

      await waitFor(() => {
        for (const path of COUNTED) {
          expect(askedFor(fetching, path), path).toBe(
            before[path]! + (about!.includes(path) ? 1 : 0),
          );
        }
      });
    },
  );

  /// What this device forwards, asked about where it is drawn: the sidebar's
  /// foot, whose item and popup are both drawn off the one reading. Its own
  /// test rather than a row of the sweep, which counts five reads and this is
  /// none of them — and the popup is open, because a Nudge that moved the item
  /// and left an open list behind would be two answers on one screen.
  it("reads the forwards back where the sidebar's foot draws them", async () => {
    const FORWARDS = "/api/ui/forwards";
    const held = (ports: number[]) => ({
      forwards: ports.map((port) => ({
        port,
        device: MEMBER,
        name: "build-box",
        os: "Linux",
        conversation: 7,
        title: "Port the parser",
        terminal: 1,
        standing: { kind: "forwarding" as const },
      })),
    });
    let ports = [3000];

    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(
      ...BESIDE,
      whenever(OPENED, json(CONVERSATION)),
      whenever(FORWARDS, () => json(held(ports))()),
    );
    render(() => <App />);
    const item = await waitFor(() => screen.getByText("Forwarding 1 port"));
    fireEvent.click(item);
    await waitFor(() =>
      expect(document.querySelector(`a[href="http://localhost:3000/"]`)).not.toBeNull(),
    );
    stream().opens();
    const before = askedFor(fetching, FORWARDS);

    ports = [3000, 4000];
    stream().nudges({ kind: "forwards" });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() => expect(askedFor(fetching, FORWARDS)).toBe(before + 1));
    await waitFor(() => screen.getByText("Forwarding 2 ports"));
    await waitFor(() =>
      expect(document.querySelector(`a[href="http://localhost:4000/"]`)).not.toBeNull(),
    );
  });

  /// The Repos and the roadmaps nothing is driving, asked about where they are
  /// drawn: the compose page, which is over both — the registered Repos in its
  /// Repo option, and the roadmaps in the Adopt dropdown under its box.
  ///
  /// Its own test rather than a row of the sweep, for the Profiles' reason
  /// below: the sweep opens a conversation being grilled, and nothing there is
  /// drawn over either list.
  it("reads the repos and the roadmaps back where the compose page draws them", async () => {
    window.history.pushState({}, "", "/compose");
    const fetching = serving(...BESIDE);
    render(() => <App />);
    // Let the reads the page makes on its way up land: the box is drawn over
    // what this device is holding, and the two lists are read beside it.
    await vi.advanceTimersByTimeAsync(0);
    await waitFor(() =>
      expect(document.querySelector("textarea")).not.toBeNull(),
    );
    stream().opens();
    const before = [REPOS, ROADMAPS].map((path) => askedFor(fetching, path));

    stream().nudges({ kind: "repos" });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() =>
      [REPOS, ROADMAPS].forEach((path, at) => {
        expect(askedFor(fetching, path), path).toBe(before[at]! + 1);
      }),
    );
  });

  /// The worktrees moving, asked about where the pane that follows them is
  /// drawn: Code, whose tree stands on the roots this kind reads back
  /// (ADR 0019, *Following the disk*).
  ///
  /// Its own test rather than a row of the sweep, for the two above's reason:
  /// the sweep opens a conversation and stops at its timeline, and nothing
  /// there is drawn over a worktree's files.
  ///
  /// The tree's roots here — a root that appeared or went — and the marks its
  /// rows carry, which are the two reads of this kind a query key names. What is
  /// *inside* a root is the pane's own subscription beside that table rather
  /// than a row of it, so where those re-reads are asked about is the tree's own
  /// tests — see `workbench.test.tsx`, *and the disk moving under it*.
  it("reads the Code pane's roots and marks back where its tree is drawing them", async () => {
    const roots = `/api/ui/conversations/${CONVERSATION.id}/files/roots`;
    const status = `/api/ui/conversations/${CONVERSATION.id}/files/status`;

    // The pane holds a socket open for as long as it is drawn, which is what
    // runs the watcher this Nudge comes from — and jsdom would dial a real one.
    const opened: string[] = [];
    vi.stubGlobal(
      "WebSocket",
      class {
        constructor(url: string) {
          opened.push(url);
        }
        addEventListener(): void {}
        removeEventListener(): void {}
        close(): void {}
      },
    );

    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}/code`);
    const fetching = serving(
      ...BESIDE,
      whenever(OPENED, json(CONVERSATION)),
      whenever(`${OPENED}/terminals`, json({ live: [] })),
      whenever(roots, json(codeRoots)),
      whenever(status, json(codeStatus)),
    );
    const { container } = render(() => <App />);

    // Drawn once the tree has its roots, which is the reading this is about.
    await waitFor(() => {
      const drawn = container.querySelectorAll(`.${tree.repo}`);
      if (drawn.length !== codeRoots.roots.length) {
        throw new Error("the tree has not drawn its roots");
      }
    });
    stream().opens();
    const before = [roots, status].map((path) => askedFor(fetching, path));

    stream().nudges({ kind: "files", conversation: CONVERSATION.id });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() =>
      [roots, status].forEach((path, at) => {
        expect(askedFor(fetching, path), path).toBe(before[at]! + 1);
      }),
    );

    // And the pane really did say it was drawn, which is the other half of the
    // same arrangement: a Nudge of this kind only ever arrives because of it.
    expect(
      opened.some((url) => url.endsWith(`${OPENED}/files/attach`)),
    ).toBe(true);
  });

  /// The Agent Profiles, asked about where one is drawn: a draft's setup, whose
  /// role pickers are the list on the page — behind the Agent trigger, which is
  /// pressed here so that one of them really is drawing it.
  ///
  /// Its own test rather than a row of the sweep, because it is its own page.
  /// The sweep opens a conversation being grilled and nothing there picks a
  /// pairing, so the reaction to this kind can only be read where a picker is.
  it("reads the Agent Profiles back where a picker is drawing them", async () => {
    const opened = `/api/ui/conversations/${DRAFTING.id}`;

    window.history.pushState({}, "", `/conversations/${DRAFTING.id}`);
    const fetching = serving(
      ...BESIDE,
      whenever(opened, json(DRAFTING)),
      whenever(`/api/ui/repos/${DRAFTING.repo.id}/branches`, json(["main"])),
    );
    render(() => <App />);
    await openAgent(document);
    await waitFor(() =>
      expect(
        document.querySelector("#implementation-pairing"),
      ).not.toBeNull(),
    );
    stream().opens();
    const before = askedFor(fetching, PROFILES);

    stream().nudges({ kind: "profiles" });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() => expect(askedFor(fetching, PROFILES)).toBe(before + 1));
  });

  it.each(
    KINDS.filter((moved) => "conversation" in moved).map(
      (moved) => [moved.kind, moved] as const,
    ),
  )("leaves another Conversation alone on a Nudge of kind %s", async (_kind, moved) => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = askedFor(fetching, OPENED);

    // The fixture's own scope, which is a Conversation nobody here is looking
    // at: a page open on one Conversation hears about every other one, and a
    // scoped kind is what keeps that from costing it a read.
    stream().nudges(moved);
    await vi.advanceTimersByTimeAsync(0);

    expect(askedFor(fetching, OPENED)).toBe(before);
  });

  it("reads a talking session's Transcript back, and nothing beside it", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = theTalking();
    const { container } = render(() => <App />);
    // Opened once the row says the session is still going, which is what the
    // pane reads to decide whether the record can still move: a Transcript
    // opened over a session that had already stopped is read once and never
    // again, whatever any Nudge says.
    await drawn(container, `.${timeline.agentOutput} .${marks.mark}`);

    fireEvent.click(await drawn(container, `.${timeline.agentOutput}`));
    await drawn(container, `.${shell.detailsPane} .${outputPane.turn}`);
    stream().opens();
    const before = { ...reads(fetching), [REST_OF_IT]: askedFor(fetching, REST_OF_IT) };

    stream().nudges({ kind: "transcript", conversation: CONVERSATION.id });

    // The one read a batch of lines is worth, and it asks for the batch rather
    // than for the hour before it. This is the Nudge that arrives twice a
    // second while a session talks, and what it used to cost was the whole
    // record plus every one of the five below — the Repos and the Profiles
    // among them, which nothing a session says can move.
    await waitFor(() =>
      expect(askedFor(fetching, REST_OF_IT)).toBe(before[REST_OF_IT]! + 1),
    );
    for (const path of COUNTED) {
      expect(askedFor(fetching, path), path).toBe(before[path]);
    }
  });

  it("asks GitHub nothing while a session talks", async () => {
    window.history.pushState({}, "", `/conversations/${WRAPPED.id}`);
    const fetching = theWrapping();
    const { container } = render(() => <App />);
    const pinned = await drawn(container, `.${timeline.pinned} .${timeline.pullRequest}`);
    fireEvent.click(pinned);
    await drawn(container, `.${shell.detailsPane} .${prPane.commits}`);
    stream().opens();
    const before = askedFor(fetching, WHAT_IS_ON_IT);

    for (const kind of ["transcript", "screen", "set", "conversation"]) {
      stream().nudges({ kind, conversation: WRAPPED.id });
    }
    await vi.advanceTimersByTimeAsync(0);

    // This is the read the server answers by asking GitHub through the host's
    // `gh`, and it used to be made on every Nudge of any kind — which, while a
    // session talked, was an API call about twice a second.
    expect(askedFor(fetching, WHAT_IS_ON_IT)).toBe(before);
  });

  it("asks GitHub again when a commit lands on its Conversation", async () => {
    window.history.pushState({}, "", `/conversations/${WRAPPED.id}`);
    const fetching = theWrapping();
    const { container } = render(() => <App />);
    const pinned = await drawn(container, `.${timeline.pinned} .${timeline.pullRequest}`);
    fireEvent.click(pinned);
    await drawn(container, `.${shell.detailsPane} .${prPane.commits}`);
    stream().opens();
    const before = askedFor(fetching, WHAT_IS_ON_IT);

    stream().nudges({ kind: "commit", conversation: WRAPPED.id });

    // A commit landing is what puts a commit on a pull request, so this is the
    // one thing that moves what the pane is showing.
    await waitFor(() =>
      expect(askedFor(fetching, WHAT_IS_ON_IT)).toBe(before + 1),
    );
  });

  it("moves the badge on a waiting Set when its agent goes", async () => {
    const DISCONNECTED: SetView = {
      ...WAITING,
      standing: { Waiting: "disconnected" },
    };

    // The Set as it is read: the details pane of the Event it was asked on.
    window.history.pushState(
      {},
      "",
      `/conversations/${CONVERSATION.id}/events/${ASKED.id}`,
    );
    let asked = WAITING;
    const fetching = serving(
      ...BESIDE,
      whenever(OPENED, json(CONVERSATION)),
      whenever(SET, () => json(readingOf(asked))()),
      json({}),
    );
    const { container } = render(() => <App />);
    await drawn(container, `.${standing.liveness}.${standing.waiting}`);
    stream().opens();
    asked = DISCONNECTED;

    // Scoped to a Conversation, and the Set is keyed by its own id: what a page
    // showing one Set does about a Set moving somewhere is read the Set it is
    // showing, which is one read at most.
    stream().nudges({ kind: "liveness", conversation: WAITING.conversation });

    // The verdict used to cycle with the ten-second poll. The poll is gone, so
    // the agent letting go of its wait is a Nudge of its own (ADR-0009).
    await drawn(container, `.${standing.liveness}.${standing.disconnected}`);
    expect(askedFor(fetching, SET)).toBe(2);
  });
});

describe("a member's news", () => {
  /// A Set answered on a member refreshes the page drawn on that member's
  /// Conversation, and the read it makes is the member's own.
  it("reads the member's Conversation back, through the device that relays", async () => {
    window.history.pushState({}, "", onTheMember(`/conversations/${CONVERSATION.id}`));
    const fetching = theMember();
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = askedFor(fetching, ON_THE_MEMBER);

    stream().nudges({ ...SET_ARRIVED, device: MEMBER });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() =>
      expect(askedFor(fetching, ON_THE_MEMBER)).toBe(before + 1),
    );
    // And this device was asked for nothing of the member's, which is the half
    // that makes it the member's: the same path unprefixed is this device's own
    // Conversation of that number, and the two collide by construction.
    expect(askedFor(fetching, OPENED)).toBe(0);
  });

  /// And nothing of this device's is read for it. The ids collide, so a table
  /// keyed by bare ids would read this device's Conversation 3 every time a
  /// member's 3 moved.
  it("leaves this device's own Conversation alone", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = askedFor(fetching, OPENED);

    stream().nudges({ ...SET_ARRIVED, device: MEMBER });
    await vi.advanceTimersByTimeAsync(0);

    expect(askedFor(fetching, OPENED)).toBe(before);
  });

  /// A member's stream coming back says everything of that device moved, and a
  /// page drawing it reads back what it is showing.
  it("reads the member back when its stream is taken up again", async () => {
    window.history.pushState({}, "", onTheMember(`/conversations/${CONVERSATION.id}`));
    const fetching = theMember();
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = askedFor(fetching, ON_THE_MEMBER);

    stream().nudges({ kind: "everything", device: MEMBER });
    await vi.advanceTimersByTimeAsync(0);

    await waitFor(() =>
      expect(askedFor(fetching, ON_THE_MEMBER)).toBe(before + 1),
    );
  });

  /// And it is one device's queries rather than the cache: a member that was away
  /// says nothing about this device's work, which never stopped being read.
  it("holds this device's own when a member's stream is taken up again", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = reads(fetching);

    stream().nudges({ kind: "everything", device: MEMBER });
    await vi.advanceTimersByTimeAsync(0);

    for (const path of COUNTED) {
      expect(askedFor(fetching, path), path).toBe(before[path]);
    }
  });
});

describe("the connection the stream holds", () => {
  /// A browser gives one origin six connections over HTTP/1.1, and a stream held
  /// for as long as a page lives pins one of them for as long as the page is
  /// open. Six Verksteads left open in tabs is every connection pinned, and from
  /// there the page in front of the human waits for one that nothing is going to
  /// give back — which is a workbench that loads nothing at all.
  it("lets the connection go while the page is not being looked at", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();

    away("hidden");

    expect(stream().closed).toBe(true);
  });

  /// And takes one again when it is. A page that was not listening is a page
  /// that has to be told everything, which is exactly what coming back already
  /// does — so what it hears from here on is the news, and what it missed is the
  /// read it is making anyway.
  it("listens again when the page is looked at", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, json(CONVERSATION), json(MOVED_ON));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    away("hidden");

    away("visible");

    expect(stream().closed).toBe(false);

    // And it is a stream that hears Nudges, rather than one nothing is listening
    // on: what arrives down this one is drawn like anything else.
    stream().opens();
    stream().nudges(SET_ARRIVED);
    await waitFor(() => screen.getByText(ARRIVAL.title));
  });

  /// The stream opening for a page that has come back is not a reconnect, and
  /// must not be read as one: coming back is already a read of everything, and a
  /// second one over the top of it would be the whole world fetched twice every
  /// time somebody changed tabs.
  it("reads the world back once when the page comes back", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = askedFor(fetching, OPENED);

    away("hidden");
    away("visible");
    // The connection is made again before the page reads, so the browser's own
    // open lands after the catch-up rather than instead of it.
    stream().opens();
    await vi.advanceTimersByTimeAsync(0);

    expect(askedFor(fetching, OPENED)).toBe(before + 1);
  });

  /// A page nobody has looked at yet holds nothing either — every browser starts
  /// a background tab hidden, and a tab opened behind the one being read is
  /// exactly the case this is all about.
  it("opens no stream at all for a page that starts hidden", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "hidden",
    });

    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));

    expect(Streaming.opened).toEqual([]);
  });
});

describe("coming back to a page that was away", () => {
  it("reads everything back when the document becomes visible again", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    // Moved on while the page was away, with no Nudge to say so: a suspended
    // PWA hears nothing at all, which is the whole reason this is here.
    serving(...BESIDE, json(CONVERSATION), json(MOVED_ON));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();

    away("visible");

    await waitFor(() => screen.getByText(ARRIVAL.title));
  });

  it("asks for nothing when the document goes away", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    stream().opens();
    const before = reads(fetching);

    away("hidden");
    await vi.advanceTimersByTimeAsync(0);

    // The same event fires both ways round. A page on its way out has nothing
    // to catch up on.
    for (const path of COUNTED) {
      expect(askedFor(fetching, path), path).toBe(before[path]);
    }
  });

  it("stops watching for it when the app goes", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, whenever(OPENED, json(CONVERSATION)));
    const { unmount } = render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    const before = reads(fetching);

    unmount();
    away("visible");
    await vi.advanceTimersByTimeAsync(0);

    // Nothing is left holding a query client that has no page to refresh.
    for (const path of COUNTED) {
      expect(askedFor(fetching, path), path).toBe(before[path]);
    }
  });
});

describe("a Nudge relayed by the worker", () => {
  it("shows the Set the push was about, with no stream to hear it on", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    // The Conversation as the server would answer for it now, which the arrival
    // changes under the open page exactly as it does in the world.
    let standing = CONVERSATION;
    const fetching = serving(...BESIDE, () => json(standing)());
    const container = attaches();
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    const read = askedFor(fetching, OPENED);

    standing = MOVED_ON;
    await pushed(container);

    await waitFor(() => screen.getByText(ARRIVAL.title));
    // One read more than the page had already done, and not one beyond it: the
    // stream never opened — which is what a suspended PWA leaves behind — and
    // the page never came back into view either. The push is the whole of how
    // this page found out.
    expect(askedFor(fetching, OPENED)).toBe(read + 1);
  });

  it("reads everything back, exactly as a Nudge on the stream does", async () => {
    window.history.pushState(
      {},
      "",
      `/conversations/${CONVERSATION.id}/events/${ASKED.id}`,
    );
    let asked = WAITING;
    serving(
      ...BESIDE,
      whenever(OPENED, json(CONVERSATION)),
      whenever(SET, () => json(readingOf(asked))()),
      json({}),
    );
    const container = attaches();
    const { container: page } = render(() => <App />);
    // The badge and the menu under it belong to a Set still waiting: the pane
    // as it was drawn.
    await waitFor(() => expect(page.querySelector(`.${standing.standing}`)).toBeTruthy());

    asked = ANSWERED;
    await pushed(container);

    // A relayed Nudge says nothing at all where a streamed one says a kind, and
    // gets the reaction a kind nobody recognises gets: everything this page is
    // showing, which here is a Set answered elsewhere in the meantime.
    await waitFor(() => expect(page.querySelector(`.${sheet.answeredAt}`)).toBeTruthy());
  });

  it("ignores a message that is not a Nudge", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    const fetching = serving(...BESIDE, json(CONVERSATION));
    const container = attaches();
    render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    const read = askedFor(fetching, OPENED);

    container.delivers({ verkstead: "something else" });
    container.delivers("a message from somewhere else entirely");
    container.delivers(null);
    await vi.advanceTimersByTimeAsync(0);

    // Whatever else may one day be posted to a page, by this worker or another,
    // is not a Nudge until it says so.
    expect(askedFor(fetching, OPENED)).toBe(read);
  });

  it("stops listening when the app goes", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, json(CONVERSATION));
    const container = attaches();
    const { unmount } = render(() => <App />);
    await waitFor(() => screen.getByText(ALREADY_THERE));
    expect(container.listening).toBe(true);

    unmount();

    // Nothing is left holding a query client that has no page to refresh.
    expect(container.listening).toBe(false);
  });

  it("shrugs where the browser has no worker at all", async () => {
    window.history.pushState({}, "", `/conversations/${CONVERSATION.id}`);
    serving(...BESIDE, json(CONVERSATION));

    // No `attaches()`: jsdom has no `navigator.serviceWorker`, which is the same
    // absence a browser without service workers presents. The page loses the
    // relay and nothing else.
    expect(() => render(() => <App />)).not.toThrow();
    await waitFor(() => screen.getByText(ALREADY_THERE));
  });
});

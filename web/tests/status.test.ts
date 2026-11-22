//! What the status button says about a Conversation, before anything is drawn:
//! the one word for where the work stands.
//!
//! Worth a test of its own because it is a fold rather than a field. Every fact
//! behind the line is already on the Conversation and they overlap by design —
//! a run that stopped without the human is waiting *and* blocked *and*
//! resumable — so what is being asked here is which of them wins, one row of
//! the order at a time. The page's own tests say where the words land; these
//! say what the words are.
//!
//! The button said a second line as well — the backend, the model and the
//! account of whatever was running. That reading is the running session's own
//! card's now, in the pinned block above this button, and it is tested where
//! the card is drawn.

import { describe, expect, it } from "vitest";

import type { AgentOutputEvent, ConversationView } from "../src/api/types";
import { status } from "../src/workbench/StatusButton";
import { knowProvidedProcesses } from "../src/workbench/provided";
import { declaredOn } from "./processes";

import building from "./fixtures/conversation-building.json" with {
  type: "json",
};

/// A Conversation in the middle of the ladder, with nothing about it waiting,
/// stopped, running or driven: the state every case below is one override away
/// from.
const QUIET: ConversationView = {
  ...(building as ConversationView),
  state: "Implementing",
  declared_state: "implementing",
  waiting: false,
  blocked_on: null,
  stopped_by_hand: false,
  ready_to_resume: false,
  waiting_on_checks: false,
  working: false,
  driven: false,
  resets: null,
  timeline: [],
};

/// That Conversation with something else true about it.
///
/// The state's own id travels with the state, as the server sends the two
/// together — the word is read off the id, so a case that moved one and not
/// the other would be asking about a state nothing named.
function like(over: Partial<ConversationView>): ConversationView {
  return { ...QUIET, ...declaredOn(over.state ?? QUIET.state), ...over };
}

/// A session on its record, running or finished.
function ran(over: Partial<AgentOutputEvent>): AgentOutputEvent {
  return {
    id: 1,
    at: "2026-08-30T02:00:00Z",
    lines: 12,
    turns: 3,
    latest: "Working on it",
    running: true,
    idle: false,
    profile: "Work",
    model: "claude-fable-5",
    agent_type: "Claude",
    release: null,
    ...over,
  };
}

describe("the status word", () => {
  /// The top of the order, and the one the accent is spent on: something is
  /// waiting on the human, and they are the only one who can move it.
  it("says a Conversation waiting on the human, in the accent", () => {
    expect(status(like({ waiting: true }))).toEqual({
      word: "Waiting on you",
      state: "Implementing",
      attention: true,
    });
  });

  /// And it says it over everything under it, which is the point of it being
  /// first: a stop that happened without the human is all four of these at
  /// once, and *Waiting on you* is the one that says what to do about it.
  it("says it over a stop, a resume and a run", () => {
    const said = status(
      like({
        waiting: true,
        blocked_on: 12,
        ready_to_resume: true,
        working: true,
        driven: true,
      }),
    );

    expect(said.word).toBe("Waiting on you");
  });

  /// The other accented one: a stop that is not the human's own on a
  /// Conversation that is somehow not waiting on them.
  it("says Blocked on a stop that was not the human's, in the accent", () => {
    expect(status(like({ blocked_on: 12 }))).toEqual({
      word: "Blocked",
      state: "Implementing",
      attention: true,
    });
  });

  /// A stop they made themselves is the quiet half of the same fact. They were
  /// there; the word is worth reading and there is nothing to shout about.
  it("says Stopped on a stop the human pressed, and quietly", () => {
    expect(status(like({ blocked_on: 12, stopped_by_hand: true }))).toEqual({
      word: "Stopped",
      state: "Implementing",
      attention: false,
    });
  });

  /// Except while a steer is being written on it, which is a stop they pressed
  /// *and* a form standing open for them to finish. The server folds the form
  /// into `waiting`, and `waiting` is read first — so the word says what is
  /// left to do rather than what was done to get here.
  it("says Waiting on you over their own stop while a steer is pending", () => {
    expect(
      status(like({ blocked_on: 12, stopped_by_hand: true, waiting: true })),
    ).toEqual({
      word: "Waiting on you",
      state: "Implementing",
      attention: true,
    });
  });

  /// And on a Conversation something ought to be driving with no stop on the
  /// record at all: a run that was never started, or a server that came back up
  /// without it.
  it("says Stopped where there is a resume to make and no stop recorded", () => {
    expect(status(like({ ready_to_resume: true })).word).toBe("Stopped");
  });

  /// A wrap-up down to its checks is neither stopped nor running: it waits on
  /// GitHub, which is nobody here.
  it("says a wrap-up is waiting on its checks", () => {
    expect(
      status(like({ state: "Wrapping", waiting_on_checks: true })),
    ).toEqual({
      word: "Waiting on checks",
      state: "Wrapping",
      attention: false,
    });
  });

  /// And a stage whose tasks are all done says the same kind of thing one
  /// state earlier: nothing is running, nothing has stopped, and what it waits
  /// on is the stage below it settling.
  it("says a stage is waiting to join its roadmap's chain", () => {
    expect(status(like({ waiting_to_join: true }))).toEqual({
      word: "Waiting to join",
      state: "Implementing",
      attention: false,
    });
  });

  /// Under the stop as well, for the reason the checks are: a stage with a
  /// resume to make has stopped, and the chain is not what is holding it.
  it("says Stopped over the chain where there is a resume to make", () => {
    expect(
      status(like({ waiting_to_join: true, ready_to_resume: true })).word,
    ).toBe("Stopped");
  });

  /// Under the stop, though — a wrap-up with a resume to make has stopped, and
  /// the checks are not what is holding it.
  it("says Stopped over the checks where there is a resume to make", () => {
    expect(
      status(
        like({
          state: "Wrapping",
          waiting_on_checks: true,
          ready_to_resume: true,
        }),
      ).word,
    ).toBe("Stopped");
  });

  it("says Running while a session is in the worktree", () => {
    expect(status(like({ working: true }))).toEqual({
      word: "Running",
      state: "Implementing",
      attention: false,
    });
  });

  /// A session that has gone quiet says nothing extra. It is still what the run
  /// is doing, and a second word for it would be the button reporting on the
  /// agent's typing.
  it("says Running whether or not the session is talking", () => {
    const quiet = like({
      working: true,
      timeline: [{ AgentOutput: ran({ idle: true }) }],
    });

    expect(status(quiet).word).toBe("Running");
  });

  /// A session the Rescue is watching sit there is the other thing, and it takes
  /// the word: idle long past the grace with nothing open and nothing to show
  /// for itself is a run nobody can move, and it read as *Running* because
  /// nothing was ever drawn for it.
  it("says how long a parked session has sat there and what it was told", () => {
    expect(
      status(
        like({
          working: true,
          parked: { idle_seconds: 260, spoken_to: 1 },
        }),
      ),
    ).toEqual({
      word: "idle 4 min, spoken to once",
      state: "Implementing",
      attention: false,
    });
  });

  /// And a running session with no condition on it is the plain word, which is
  /// every session until the Rescue has spoken to it: the server draws the
  /// condition on having spoken rather than on the idle clock alone, so a
  /// session wearing none reads as it always did.
  it("says Running where there is no condition on the session", () => {
    expect(status(like({ working: true, parked: null })).word).toBe("Running");
  });

  /// And under everything above it, because those are about the human: a
  /// Conversation with something waiting on them is not one to report the
  /// agent's silence over.
  it("says what is waiting over a session sitting there", () => {
    expect(
      status(
        like({
          waiting: true,
          working: true,
          parked: { idle_seconds: 260, spoken_to: 2 },
        }),
      ).word,
    ).toBe("Waiting on you");
  });

  /// And the moment between one step of a backlog and the next: nothing is
  /// running, and something of Verkstead's own is still holding it.
  it("says Driven where nothing runs and something still drives", () => {
    expect(status(like({ driven: true }))).toEqual({
      word: "Driven",
      state: "Implementing",
      attention: false,
    });
  });

  it("says Running over Driven, a driven run being the ordinary one", () => {
    expect(status(like({ working: true, driven: true })).word).toBe("Running");
  });

  /// The three states no status applies to: nothing is supposed to be driving
  /// one, and for two of them the word for where it got to *is* the state.
  it("says the bare state on a Draft, a Done and a Closed conversation", () => {
    for (const state of ["Draft", "Done", "Closed"] as const) {
      expect(
        status(like({ state, waiting: true, blocked_on: 12, working: true })),
      ).toEqual({ word: null, state, attention: false });
    }
  });

  /// And the same where a Conversation on the ladder is doing none of the six
  /// things above: a state with nothing to add to it is a state on its own
  /// rather than a word invented to sit beside it.
  it("says the bare state where nothing else holds", () => {
    expect(status(QUIET)).toEqual({
      word: null,
      state: "Implementing",
      attention: false,
    });
  });

  /// A Conversation on its way to another machine, which is what the head of
  /// its timeline says from the press until the work lands — named, because
  /// *transferring* on its own is half a sentence. Quietly: the human pressed
  /// it themselves.
  it("says where a conversation being moved is going", () => {
    expect(status(like({ transferring: "the-laptop" }))).toEqual({
      word: "Transferring to the-laptop",
      state: "Implementing",
      attention: false,
    });
  });

  /// Over everything else there is to say, including the two the accent is
  /// spent on: whatever else is true of it, what this conversation is doing is
  /// leaving. And over the states nothing drives, because a Done conversation
  /// moves like any other — a Draft and a Closed one are refused the press
  /// rather than drawn without the word.
  it("says it over every other word, and on a conversation that is done", () => {
    expect(
      status(
        like({
          transferring: "the-laptop",
          waiting: true,
          blocked_on: 12,
          working: true,
        }),
      ).word,
    ).toBe("Transferring to the-laptop");

    expect(status(like({ state: "Done", transferring: "the-laptop" }))).toEqual(
      {
        word: "Transferring to the-laptop",
        state: "Done",
        attention: false,
      },
    );
  });
});

describe("a declared state", () => {
  /// A state a plugin's Process declares is said in the word its manifest
  /// gives it, read off the list the server sends — and as its id where the
  /// server holds no such Process any more, which is a plugin removed under it.
  it("says the word its Process's manifest gives it, or its id", () => {
    const provided = {
      plugin: "5e0c9a7e-2f4b-4c1d-8a3e-6b9f0d2c7a41",
      id: "two-steps",
    };
    const declared = like({
      state: "Declared",
      process: provided,
      declared_state: "checking",
      waiting: true,
    });

    expect(status(declared).state).toBe("checking");

    knowProvidedProcesses([
      {
        ...provided,
        name: "Two steps",
        description: "Draft the change, then check it.",
        offered: true,
        states: [
          { id: "drafting", word: "Drafting" },
          { id: "checking", word: "Checking" },
        ],
        roles: [
          { role: "sketching", label: "Sketching", building: true, away: false },
        ],
        target: false,
        narrowed: false,
        filled_from_a_pull_request: false,
      },
    ]);

    expect(status(declared)).toEqual({
      word: "Waiting on you",
      state: "Checking",
      attention: true,
    });
  });
});

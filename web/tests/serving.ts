//! A stand-in for the server, shared by the component tests.
//!
//! Every payload a test serves through this comes out of `tests/fixtures/`,
//! which `cargo test` writes from the real endpoints — so what a component is
//! fed here is what the server actually said.

import { vi } from "vitest";

import type {
  ComponentsView,
  DevicesView,
  ForwardsView,
  HarnessEntry,
  ModelsListed,
  ProcessEntry,
  SetReading,
  SetView,
  UnreadableSet,
} from "../src/api/types";
import devices from "./fixtures/devices.json" with { type: "json" };
import harnesses from "./fixtures/harnesses.json" with { type: "json" };
import processes from "./fixtures/processes.json" with { type: "json" };

/// Where the shell asks whether another device is asking to link — see the
/// default [`serving`] holds for it.
const ASKING = "/api/ui/devices/asking";

/// And where this machine says what it is and who it is linked to, which is
/// the other read that belongs to no one page — see the default below.
const DEVICES = "/api/ui/devices";

/// And what this machine is forwarding, the third — see the default below.
const FORWARDS = "/api/ui/forwards";

/// And the cluster's one list of Authors, which the Git switcher, the Repos
/// pane and the Brief all read — see the default below.
const AUTHORS = "/api/ui/authors";

/// And what this machine has installed beyond the wizard's checks, the fourth —
/// see the default below.
const COMPONENTS = "/api/ui/components";

/// And what an account can run, asked of its harness by the profile form and
/// the wizard wherever an OpenCode account is in them — see the default below.
const MODELS = "/api/ui/models";

/// And the harnesses the server can run, which the shell reads once for every
/// name and mark the page draws — see the default below.
const HARNESSES = "/api/ui/harnesses";

/// And the Processes the plugins loaded on the server provide, which the
/// shell reads once for the picker and the words — see the default below.
const PROCESSES = "/api/ui/processes";

/// One answer per fetch in the order given. The last answer is repeated,
/// because a page polls for as long as it is open and a test should not have to
/// say how many times.
///
/// An answer handed to [`whenever`] is held out of that order and belongs to the
/// one path it names: a page with two things to fetch has no fixed order between
/// them, and a test about one of them should not have to say when the other went
/// out.
export function serving(...answers: Array<Answer>) {
  const asked: Array<(init?: RequestInit) => Promise<Response>> = [];
  const held = new Map<string, (init?: RequestInit) => Promise<Response>>();

  // The one read the app makes whatever page it is drawing: the devices asking
  // to be let into this one's cluster, which the shell every page sits inside
  // holds the modal for — see `src/Joining.tsx`. Nobody asking, which is what
  // is true of every machine in every test here that has not said otherwise.
  //
  // Seeded rather than written out in each file's own list, and *before* the
  // answers below so that a test about the modal overrides it with a `whenever`
  // of its own: it belongs to no page, so there is no page whose test would
  // naturally carry it, and a file that forgot it would be one whose mounts
  // fell through to the positional answers meant for something else.
  held.set(`GET ${ASKING}`, json([]));

  // And what this machine is and who it is linked to, which the header of an
  // open Conversation reads to say which device the work is on — see
  // `PaneName` in `src/workbench/Timeline.tsx`. Seeded here for the reason
  // above and answered as the golden fixture has it: a device in no cluster,
  // which draws no device anywhere and is what every test that has not said
  // otherwise is about.
  held.set(`GET ${DEVICES}`, json(devices as DevicesView));

  // And what this machine is forwarding, which the sidebar's foot reads
  // wherever the sidebar is drawn — see `src/workbench/Forwarding.tsx`.
  // Nothing, which is what a device that never opened a member's terminal
  // holds, and draws no item at all.
  held.set(`GET ${FORWARDS}`, json({ forwards: [] } satisfies ForwardsView));

  // And the one list of Authors, empty: no Author and no member's mirror, which
  // a test about Authors answers with a `whenever` of its own.
  held.set(`GET ${AUTHORS}`, json([]));

  // And what this machine has installed, which the settings page reads to say
  // whether it draws a Components section at all — see
  // `src/settings/Components.tsx`. A machine that cannot have an Annex, which
  // draws none, and is what every test that has not said otherwise is about.
  held.set(`GET ${COMPONENTS}`, json({ annex: null } satisfies ComponentsView));

  // And the models an account can run: nothing asked, which is what the
  // server says of every harness but OpenCode and of an OpenCode it cannot
  // run — so the form offers the ticks it knows, and a test about a listing
  // answers with a `whenever` of its own. Seeded so that the listing never
  // takes the positional answer a save was given.
  held.set(`POST ${MODELS}`, json("Unasked" satisfies ModelsListed));

  // And the harnesses, as the real endpoint lists them — see `src/harnesses.ts`
  // and `setup.ts`, which says the same list before anything is mounted.
  held.set(`GET ${HARNESSES}`, json(harnesses as HarnessEntry[]));

  // And the five Processes Verkstead ships, which is what a server with
  // nothing installed lists — every one of them is a bundled plugin of its own
  // (ADR-0030, *Process*), and every word the page says about a Process or one
  // of its states is read off this list, see `src/workbench/provided.ts`. The
  // same list `setup.ts` says before anything is mounted, so the shell's own
  // read of it leaves the page where it started. A test about a plugin's
  // Process answers with a `whenever` of its own.
  held.set(`GET ${PROCESSES}`, json(processes as ProcessEntry[]));

  for (const answer of answers) {
    if (typeof answer === "function") {
      asked.push(answer);
    } else {
      held.set(answer.key, answer.answer);
    }
  }

  let taken = 0;
  // Typed as `fetch` is called rather than as a bare thunk, so a test can read
  // back what a page put on the wire and not just that it asked.
  const fetching = vi.fn((path: RequestInfo | URL, init?: RequestInit) => {
    const answer =
      held.get(`${init?.method ?? "GET"} ${String(path)}`) ??
      nothingClonable(path, init) ??
      nothingInstalled(path, init);
    // Handed what the page put on the wire, for the answer that has to behave
    // like the network rather than like a value — see [`hangs`], which needs
    // the signal to know when the caller gave up.
    return answer ? answer(init) : asked[Math.min(taken++, asked.length - 1)]!(init);
  });
  vi.stubGlobal("fetch", fetching);
  return fetching;
}

/// What the cluster could clone onto a device, wherever a test has not said:
/// nothing — a device in no cluster, which is what every test that has not said
/// otherwise is about.
///
/// Read wherever a Repo dropdown is drawn, on whichever device it is for, so it
/// is matched by the path's end rather than seeded per device the way the reads
/// above are: a file drawing a member's dropdown and forgetting it would have its
/// mounts fall through to the positional answers meant for something else.
function nothingClonable(
  path: RequestInfo | URL,
  init?: RequestInit,
): ((init?: RequestInit) => Promise<Response>) | undefined {
  return (init?.method ?? "GET") === "GET" &&
    String(path).endsWith("/repos/clonable")
    ? json([])
    : undefined;
}

/// What Skill Packs a device offers, wherever a test has not said: none — no
/// plugin installed, which is what every test that has not said otherwise is
/// about.
///
/// Read wherever an Attach menu opens, on whichever device the page is about,
/// so it is matched by the path's end for [`nothingClonable`]'s reason.
function nothingInstalled(
  path: RequestInfo | URL,
  init?: RequestInit,
): ((init?: RequestInit) => Promise<Response>) | undefined {
  return (init?.method ?? "GET") === "GET" &&
    String(path).endsWith("/api/ui/skill-packs")
    ? json([])
    : undefined;
}

/// How many times a page asked for one path.
///
/// What a test counting reads means is the reads it is about, and a page fetches
/// more than one thing: the banner asks on its own hour-long query, off a query
/// client the whole file shares, so which test in a file pays for that request
/// is not something any of them should be counting.
export function askedFor(
  fetching: ReturnType<typeof serving>,
  path: string,
): number {
  return fetching.mock.calls.filter(([asked]) => String(asked) === path).length;
}

/// What a test hands [`serving`]: an answer in the sequence, or one belonging to
/// a request.
export type Answer =
  | ((init?: RequestInit) => Promise<Response>)
  | { key: string; answer: (init?: RequestInit) => Promise<Response> };

/// One answer for one request, however often and whenever it is made. For the
/// endpoint a page fetches alongside the one a test is about.
///
/// The method is part of what it belongs to, because a path is not: one path
/// answers to a GET and a POST both — the workbench's Conversations do — and an
/// answer held for the reading of a list must not also be what the server said
/// about writing to it.
export function whenever(
  path: string,
  answer: (init?: RequestInit) => Promise<Response>,
  method = "GET",
): Answer {
  return { key: `${method} ${path}`, answer };
}

/// A request that never answers, until whoever made it gives up on it.
///
/// The hang, which is a thing a network does and a mocked value cannot: the
/// promise settles only when the caller's own signal aborts, and it settles the
/// way `fetch` does — rejecting with whatever the signal gave as its reason. A
/// read with no deadline handed one of these waits for the length of the test,
/// which is the point.
export function hangs(): (init?: RequestInit) => Promise<Response> {
  return (init) =>
    new Promise((_, reject) => {
      const signal = init?.signal;

      if (!signal) {
        return;
      }

      if (signal.aborted) {
        reject(signal.reason as Error);
        return;
      }

      signal.addEventListener("abort", () => reject(signal.reason as Error));
    });
}

/// One answer, as the server would have written it.
export function json(body: unknown, status = 200): () => Promise<Response> {
  return () =>
    Promise.resolve(
      new Response(JSON.stringify(body), {
        status,
        headers: { "content-type": "application/json" },
      }),
    );
}

/// One file, as the one route that answers with a file hands it over: the bytes,
/// and the name the record says they were stored under.
///
/// Not JSON, which is what makes it worth a helper of its own — see
/// `readAttachment` in `src/api/client.ts`, which reads the body as a blob and
/// is the only caller in the app that does.
export function bytes(
  body: string,
  name: string,
): () => Promise<Response> {
  return () =>
    Promise.resolve(
      new Response(body, {
        headers: {
          "content-type": "application/octet-stream",
          "content-disposition": `attachment; filename="${name}"`,
        },
      }),
    );
}

/// The Set inside a fixture of `/api/ui/sets/{id}`.
///
/// That endpoint says first which of the two kinds of reading it is holding —
/// the Set where this build can read the stored body, and the record itself
/// where it cannot — so the fixtures do too. A test about a Set to read or fill
/// in takes the Set out of the reading here, once, and goes on asking about the
/// Set.
export function readable(fixture: unknown): SetView {
  const reading = fixture as SetReading;

  if (!("Set" in reading)) {
    throw new Error("expected a fixture of a Set this build can read");
  }

  return reading.Set;
}

/// And the record inside a fixture of one it could not read.
export function unreadable(fixture: unknown): UnreadableSet {
  const reading = fixture as SetReading;

  if (!("Unreadable" in reading)) {
    throw new Error("expected a fixture of a Set this build cannot read");
  }

  return reading.Unreadable;
}

/// A Set on its way back out of that endpoint, which is how a test serves one:
/// the reading is what the page reads, and the Set is what the test is about.
export function reads(set: SetView): SetReading {
  return { Set: set };
}

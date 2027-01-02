//! When Verkstead works a roadmap's stages side by side, on the settings page:
//! what the Scheduling card says, what the tick in its pane puts on the wire,
//! and the line pointing at where the numbers went.
//!
//! Two halves mounted apart, because that is what they are: a card in the middle
//! pane saying which of the two ways a roadmap is worked, and the switch that
//! changes it in the details pane it opens.
//!
//! **One switch and nothing else** (ADR-0033). Both at-once numbers are each
//! device's own now, drawn as the **Concurrency** part of its tab in the
//! Devices section — see `concurrency.test.tsx`, which is where the fields, the
//! refusals and the saves are asked about. What is left here is the decision
//! about how the work is done rather than about one machine's capacity, so the
//! card says the mode alone and the pane carries a line through to the rest.
//!
//! **The tick is its own press**, the way the Git pane's share-on-Done tick is:
//! there is nothing half-written for a Save to wait for, and the box shows where
//! things stand rather than where somebody pressed. The save it makes sends the
//! whole of the settings edit — the author as it stands, the token untouched,
//! the numbers as the *server* holds them and every other section where the read
//! left it — because the server writes the file in one request, and that is what
//! these check is not lost.
//!
//! Both reads are fixtures the server's own tests wrote, so the shape drawn from
//! is the shape the endpoint really answers with: `settings.json` is the machine
//! somebody has been to, which works stages side by side, and
//! `settings-unset.json` is the one nobody has, which works them in sequence.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { SettingsSaved, SettingsView } from "../src/api/types";
import card from "../src/CardButton.module.css";
import { AtOnceCard, AtOncePane } from "../src/settings/AtOnce";
import styles from "../src/settings/AtOnce.module.css";
import line from "../src/settings/SettingsCard.module.css";
import { json, serving, whenever } from "./serving";
import told from "./fixtures/settings.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;
const UNSET = unset as SettingsView;

/// The rest of `config.yaml` as every save from this pane sends it: what the read
/// said, left exactly where it was.
const REST = {
  git_author: TOLD.git_author,
  tokens: [],
  // The rules ride along as an action rather than a value: nothing this form
  // does says anything about them — see [`IgnoredCommentsEdit`].
  ignored_comments: "Keep",
  // And the declared servers likewise, and for the same reason — see
  // [`McpServersEdit`].
  mcp_servers: "Keep",
  // And the Cleanup left where it is: both steps are one record for the whole
  // cluster, so only the Cleanup pane's own presses speak for them.
  cleanup: "Keep",
  // And how a conflict is resolved, left where it is: it is one record for
  // the whole cluster, so only the Git pane's select speaks for it.
  conflict_resolution: "Keep",
  // And whether Done shares the record to the pull request, left where it is
  // for that reason again: only the Git pane's own checkbox speaks for it.
  share_on_done: "Keep",
  sandbox_binds: ["/var/cache/verkstead-node", "/var/cache/verkstead-cargo"],
  // And the ceiling one session is bounded at, which every save carries: one
  // request writes the whole file, so a figure left out would be one cleared.
  session_memory_ceiling: "20G",
  // And the text every session is given, likewise: what is sent is what the
  // file holds afterwards, so a save that left it out would clear it.
  instructions: "Keep",
};

/// The same settings with the limits somewhere else — what a save answers with,
/// and what a fixture of a mode nobody chose is drawn from.
function limited(
  standing: SettingsView,
  limits: {
    roadmap_stages?: number;
    conversations?: number;
    stages_side_by_side?: boolean;
  },
): SettingsView {
  return { ...standing, at_once: { ...standing.at_once, ...limits } };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

/// Whichever half of the section a test is about, over one query client: both
/// halves read the same file, so a test mounting the pair is reading it once,
/// exactly as the page does.
function mounting(what: () => JSX.Element) {
  const queries = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });

  return render(() => (
    <QueryClientProvider client={queries}>{what()}</QueryClientProvider>
  ));
}

/// The card in the middle pane, and what pressing it asked for.
function mountCard(open = false) {
  const press = vi.fn();
  return {
    ...mounting(() => <AtOnceCard open={open} press={press} />),
    press,
  };
}

/// The switch in the details pane, with its way back and its way through to the
/// Devices section.
function mountPane() {
  const back = vi.fn();
  const devices = vi.fn();
  return {
    ...mounting(() => <AtOncePane back={back} devices={devices} />),
    back,
    devices,
  };
}

/// Both halves at once, over the one query client — which is the page as the
/// human has it with this section open, and the only way to watch the card
/// follow a press made in the pane.
function mountBoth() {
  return mounting(() => (
    <>
      <AtOnceCard open press={vi.fn()} />
      <AtOncePane back={vi.fn()} devices={vi.fn()} />
    </>
  ));
}

function theSettings(
  standing: SettingsView,
  ...answers: Array<() => Promise<Response>>
) {
  return serving(whenever("/api/ui/settings", json(standing)), ...answers);
}

/// What a save answers with, which is the settings as they now stand.
function answering(standing: SettingsView): SettingsSaved {
  return {
    settings: standing,
    verified: [],
    refused: [],
    refused_servers: [],
    tried: [],
  };
}

function sent(fetching: ReturnType<typeof serving>): unknown {
  const written = fetching.mock.calls.find(
    ([asked, init]) =>
      String(asked) === "/api/ui/settings" && init?.method === "POST",
  );
  expect(written, "expected the page to have saved").toBeTruthy();
  return JSON.parse(String(written![1]?.body));
}

/// The card itself, once it is drawn — waited for, because it stands on a read.
async function theCard(container: ParentNode): Promise<HTMLElement> {
  return await waitFor(() => {
    const face = container.querySelector<HTMLElement>(`.${styles.atOnceCard}`);
    expect(face, "expected the card to be drawn").not.toBeNull();
    return face!;
  });
}

/// The status on the card once it is drawn: the one line at its far end saying
/// how the section stands.
async function theStatus(container: ParentNode): Promise<HTMLElement> {
  const status = (await theCard(container)).querySelector<HTMLElement>(
    `.${line.status}`,
  );
  expect(status, "expected the card to carry a status").not.toBeNull();
  return status!;
}

/// The tick, which is the whole of what this pane sets.
function theTick(): HTMLInputElement {
  return screen.getByRole("checkbox", {
    name: "Run stages side by side",
  }) as HTMLInputElement;
}

/// The same settings with the tick somewhere else, which is the one thing
/// `limited` is asked for.
const fanningOut = (standing: SettingsView): SettingsView =>
  limited(standing, { stages_side_by_side: true });

const inSequence = (standing: SettingsView): SettingsView =>
  limited(standing, { stages_side_by_side: false });

describe("the card", () => {
  /// What somebody scanning the page is after: which of the two ways a roadmap
  /// is worked. The mode alone — how many stages a roadmap fans out to is that
  /// device's own number now, and a count here would be this machine's drawn on
  /// a page about the whole cluster's work.
  it("says a roadmap's stages run side by side", async () => {
    theSettings(fanningOut(UNSET));
    const { container } = mountCard();

    expect((await theStatus(container)).textContent).toBe(
      "stages side by side",
    );
  });

  /// And the other mode, which is what a Verkstead nobody has been to does: in
  /// sequence a roadmap's branches are one chain and every join rebase moves
  /// nothing.
  it("says stages run in sequence while the tick is off", async () => {
    theSettings(UNSET);
    const { container } = mountCard();

    expect((await theStatus(container)).textContent).toBe(
      "stages in sequence",
    );
  });

  /// Even over numbers somebody set. They are not this card's to say any more,
  /// so a line carrying one would be saying something this pane cannot change.
  it("says the mode alone over numbers somebody chose", async () => {
    theSettings(limited(TOLD, { roadmap_stages: 1, conversations: 2 }));
    const { container } = mountCard();

    expect((await theStatus(container)).textContent).toBe(
      "stages side by side",
    );
  });

  /// And never as a warning: a mode is a choice, not something waiting on
  /// anybody.
  it("draws its line in the quiet colour", async () => {
    theSettings(UNSET);
    const { container } = mountCard();

    expect((await theStatus(container)).classList).not.toContain(line.warn);
  });

  it("opens the pane when it is pressed", async () => {
    theSettings(TOLD);
    const { container, press } = mountCard();

    const face = await theCard(container);
    fireEvent.click(face);

    expect(press).toHaveBeenCalled();
  });

  it("reads as open while its pane is", async () => {
    theSettings(TOLD);
    const { container } = mountCard(true);

    const face = await theCard(container);
    expect(face.classList).toContain(card.open);
    expect(face.getAttribute("aria-pressed")).toBe("true");
  });

  it("says so when the server could not be read at all", async () => {
    serving(() =>
      Promise.resolve(
        new Response("nope", { status: 500, statusText: "Server Error" }),
      ),
    );
    mountCard();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

describe("the names it goes by", () => {
  /// The section is Scheduling — what this machine runs and when — on both
  /// halves of it.
  it("is Scheduling on the card and the pane", async () => {
    theSettings(TOLD);
    const { container, unmount } = mountCard();

    await waitFor(() =>
      expect(container.querySelector("h2")?.textContent).toBe("Scheduling"),
    );
    unmount();

    theSettings(TOLD);
    mountPane();

    await waitFor(() =>
      expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
        "Scheduling",
      ),
    );
  });

  /// And the pane holds the switch and nothing else: the numbers it used to set
  /// are each device's own, so a field left behind here would be this machine's
  /// drawn where the cluster's work is settled.
  it("holds the switch alone, with no numbers to set", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(true));

    expect(screen.queryByLabelText(/Stages of one roadmap/)).toBeNull();
    expect(
      screen.queryByLabelText(/Conversations across the whole server/),
    ).toBeNull();
    expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
    expect(screen.queryByText(/taken when this was read/)).toBeNull();
    expect(screen.queryByRole("heading", { name: "Concurrency" })).toBeNull();
  });

  /// And it says what the two modes do, which is the one thing about this tick
  /// a human cannot read off its own words.
  it("says what each mode does", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() =>
      screen.getByText(/up to the limit on the device running it/),
    );
    screen.getByText(/each cut from the top of the last/);
  });
});

describe("the way through to the numbers", () => {
  /// How many run at once is each device's own number now, so the pane that no
  /// longer sets it says where it is set instead: a line with the section's own
  /// word as the press, the way an Annex's tab reaches Components.
  it("points at the Devices section by a link in a line", async () => {
    theSettings(TOLD);
    const { container, devices } = mountPane();

    const through = await waitFor(() => {
      const press = container.querySelector<HTMLElement>(`.${styles.through}`);
      expect(press, "expected the line to carry a link").not.toBeNull();
      return press!;
    });

    expect(through.textContent).toBe("Devices");
    expect(
      through.closest("p")?.textContent,
      "the link stands in a sentence saying what is over there",
    ).toBe("How many run at once is set per device, on its tab in Devices.");

    fireEvent.click(through);

    expect(devices).toHaveBeenCalled();
  });
});

/// Whether a roadmap fans out at all, which is the whole of what this pane sets.
///
/// It is its own press, the way the Git pane's share-on-Done tick is, and it
/// shows where things stand rather than where somebody pressed — so a save still
/// in flight, or one that came back refused, leaves the box saying what is true.
describe("running stages side by side", () => {
  /// Off for a Verkstead nobody has been to, which is the one default in the
  /// settings that is not what a human would have chosen anyway: in sequence a
  /// roadmap's branches are one chain and every join rebase moves nothing.
  it("draws the tick off where nobody has said", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(false));
  });

  it("draws it ticked where stages run side by side", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(true));
  });

  /// One press is the save: a tick is the whole answer, so there is nothing
  /// half-written for a Save to wait for. The tick goes as this pane's own
  /// answer, it being the one form that speaks for a record the whole cluster
  /// reads; what rides along is everything else in the file as the read left
  /// it, this one request writing it whole — the numbers among them, as the
  /// *server* holds them: they are set on each device's tab, and a save that
  /// left them out would clear them.
  it("saves itself the moment it is pressed", async () => {
    const fetching = theSettings(TOLD, json(answering(inSequence(TOLD))));
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(true));
    fireEvent.click(theTick());

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        at_once: {
          roadmap_stages: "1",
          conversations: "2",
          stages_side_by_side: { Set: { on: false } },
        },
      }),
    );

    // And the box follows the answer rather than the press.
    await waitFor(() => expect(theTick().checked).toBe(false));
  });

  /// And a number nobody typed rides along as the empty string rather than as
  /// the default it is being shown as: a pane that echoed one would be writing a
  /// choice into a file on behalf of somebody who never made it.
  it("sends a number nobody typed as the default asked for back", async () => {
    const fetching = theSettings(UNSET, json(answering(fanningOut(UNSET))));
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(false));
    fireEvent.click(theTick());

    await waitFor(() =>
      expect(sent(fetching)).toMatchObject({
        at_once: {
          roadmap_stages: "",
          conversations: "",
          stages_side_by_side: { Set: { on: true } },
        },
      }),
    );
  });

  /// Said under the tick that made it: there is nothing else on this pane for a
  /// failure to be said under.
  it("says so when the tick's own save fails", async () => {
    theSettings(TOLD, () =>
      Promise.resolve(
        new Response("nope", { status: 503, statusText: "Unavailable" }),
      ),
    );
    mountPane();

    await waitFor(() => expect(theTick().checked).toBe(true));
    fireEvent.click(theTick());

    await waitFor(() => screen.getByText(/couldn't be saved/));

    // And the box still says what is true, which is where the server has it.
    expect(theTick().checked).toBe(true);
  });

  /// And one press is the whole page following: the save's answer is a fresh
  /// read of the file, so the card's line moves without anything being read
  /// again.
  it("carries the card with one press", async () => {
    theSettings(TOLD, json(answering(inSequence(TOLD))));
    const { container } = mountBoth();

    await waitFor(async () =>
      expect((await theStatus(container)).textContent).toBe(
        "stages side by side",
      ),
    );

    fireEvent.click(theTick());

    await waitFor(async () =>
      expect((await theStatus(container)).textContent).toBe(
        "stages in sequence",
      ),
    );
    expect(theTick().checked).toBe(false);
  });

  it("says so when the server could not be read at all", async () => {
    serving(() =>
      Promise.resolve(
        new Response("nope", { status: 500, statusText: "Server Error" }),
      ),
    );
    mountPane();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

//! The Concurrency part of a device's tab in the Devices section: the numbers
//! drawn, the numbers saved, which device they are saved to, what the part
//! refuses, and the tab that has nothing to press.
//!
//! **Both numbers are the device's own** rather than the cluster's (ADR-0033) —
//! how much of *this* machine Verkstead helps itself to, which is the Memory
//! Ceiling's kind of fact — so what is asked here is what the part has to get
//! right about one machine's file:
//!
//! - **The numbers drawn.** What somebody typed, in the boxes; what nobody
//!   typed, as the placeholders, so a number nobody chose never looks like a
//!   choice. And how many of that machine's places are taken, as the reading it
//!   is.
//! - **The numbers saved.** Both boxes as they stand, whichever press was made,
//!   with the whole of the rest of `config.yaml` riding along as the read left
//!   it: one request writes the file, so a part that sent its own fields alone
//!   would empty every other.
//! - **The tick's companion state.** The roadmap's limit hangs off *Run stages
//!   side by side*, which is set on the Scheduling pane: while that device's
//!   stages run in sequence the box is greyed, with the number still in it, and
//!   a line says when it applies.
//! - **What it refuses**, which is the page's own rather than the server's: a
//!   number below one asks for a roadmap, or a machine, that never starts
//!   anything, so the press is refused and nothing is sent.
//! - **Which device all of that is about.** On a member's tab the part reads and
//!   writes *that* member over the hop: the numbers go to the member's own
//!   endpoint, the rest of the file rides along as the member's reading holds
//!   it, the answer replaces the member's reading and no other device's, and a
//!   hop that refuses is said under the fields.
//! - **And an Annex's tab, which has nothing to press.** A Keeper writes the
//!   at-once block into its Annex's `config.yaml` at every boot, so the numbers
//!   are drawn as a reading with a line saying whose they are: an edit made
//!   there would be written over at the next boot, which is why there is nothing
//!   to make one with.
//!
//! The read is a fixture the server's own tests wrote, so the shape drawn from
//! is the shape the endpoint really answers with: `settings.json` is the machine
//! somebody has been to — one stage of a roadmap and two conversations, side by
//! side — and `settings-unset.json` is the one nobody has, which is in sequence
//! at three and four with neither number typed. Which is what the two devices
//! below are told apart by.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { SettingsSaved, SettingsView } from "../src/api/types";
import check from "../src/Check.module.css";
import { Reaching } from "../src/reaching";
import { Concurrency } from "../src/settings/Concurrency";
import styles from "../src/settings/Concurrency.module.css";
import { type Answer, json, serving, whenever } from "./serving";
import told from "./fixtures/settings.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;
const UNSET = unset as SettingsView;

/// Where this device's own file is read and written, which is the path the part
/// has always asked at.
const HERE = "/api/ui/settings";

/// A member of this cluster, by the Device Id the tab reaching it carries.
const MEMBER = "b9848802c777ffdd4da2761f540a8e99";

/// And where that member's own file is read and written, which is the whole of
/// what the hop is.
///
/// Written out rather than composed the way the client composes it, because the
/// path is exactly what is being asked about: a test that built the string the
/// same way would pass on a client that built it wrong.
const THERE = `/api/ui/members/${MEMBER}/settings`;

/// The same settings with the numbers, or the tick, somewhere else.
///
/// `places_taken` is how many of that machine's places are held, which rides
/// back with every read and is nothing a save sets.
function limited(
  standing: SettingsView,
  limits: {
    roadmap_stages?: number;
    roadmap_stages_configured?: boolean;
    conversations?: number;
    conversations_configured?: boolean;
    places_taken?: number;
    stages_side_by_side?: boolean;
  },
): SettingsView {
  return { ...standing, at_once: { ...standing.at_once, ...limits } };
}

const fanningOut = (standing: SettingsView): SettingsView =>
  limited(standing, { stages_side_by_side: true });

const inSequence = (standing: SettingsView): SettingsView =>
  limited(standing, { stages_side_by_side: false });

afterEach(() => {
  vi.unstubAllGlobals();
});

function mounting(what: () => JSX.Element) {
  const queries = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });

  return render(() => (
    <QueryClientProvider client={queries}>{what()}</QueryClientProvider>
  ));
}

/// The part on this device's own tab, which is the part under no device at all
/// — `null` being what a page that never said is.
///
/// `keeper` is whose Annex the device is, which every tab but an Annex's has
/// none of.
function mountPart(keeper: string | null = null) {
  return mounting(() => <Concurrency keeper={keeper} />);
}

/// And the part as a member's tab draws it: the same component, inside the
/// `Reaching` the tab provides.
///
/// Both at once, each in a wrapper of its own, because half of what is asked
/// below is that the two are two: two readings, two paths and two cache entries,
/// so a save on one must leave the other where it stood.
function mountTabs() {
  return mounting(() => (
    <>
      <div data-whose="member">
        <Reaching.Provider value={() => MEMBER}>
          <Concurrency />
        </Reaching.Provider>
      </div>
      <div data-whose="here">
        <Concurrency />
      </div>
    </>
  ));
}

/// The settings, which is the one read this part makes.
function theSettings(standing: SettingsView, ...answers: Array<Answer>) {
  return serving(whenever(HERE, json(standing)), ...answers);
}

/// And both devices' readings, each held for the path it belongs to: two tabs
/// make two reads with no order between them, so neither is positional.
function theDevices(
  here: SettingsView,
  there: SettingsView,
  ...answers: Array<Answer>
) {
  return serving(
    whenever(HERE, json(here)),
    whenever(THERE, json(there)),
    ...answers,
  );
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

function sent(
  fetching: ReturnType<typeof serving>,
  path = HERE,
): Record<string, unknown> {
  const written = fetching.mock.calls.find(
    ([asked, init]) => String(asked) === path && init?.method === "POST",
  );
  expect(written, "expected the part to have saved").toBeTruthy();
  return JSON.parse(String(written![1]?.body)) as Record<string, unknown>;
}

/// Whether anything was saved at all, which is what a refusal is read by.
function saved(fetching: ReturnType<typeof serving>, path = HERE): boolean {
  return fetching.mock.calls.some(
    ([asked, init]) => String(asked) === path && init?.method === "POST",
  );
}

/// The roadmap's own field, by the words beside it.
async function theField(): Promise<HTMLInputElement> {
  return (await waitFor(() =>
    screen.getByLabelText(/Stages of one roadmap/),
  )) as HTMLInputElement;
}

/// And the machine's, beside it.
async function theServerField(): Promise<HTMLInputElement> {
  return (await waitFor(() =>
    screen.getByLabelText(/Conversations across the whole server/),
  )) as HTMLInputElement;
}

/// A press per field, in the order the fields stand in — the same shape the
/// Cleanup pane's two durations are pressed by.
const theSaves = () => screen.getAllByRole("button", { name: "Save" });
const theSave = () => theSaves()[0]!;
const theServerSave = () => theSaves()[1]!;

/// The group the roadmap's limit hangs in, which is the `fieldset` the browser
/// greys and refuses input through while the tick it stands under is off.
function theGroup(container: ParentNode): HTMLFieldSetElement {
  const nested = container.querySelector<HTMLFieldSetElement>(
    `.${check.nested}`,
  );
  expect(nested, "expected the limit to hang off the tick").not.toBeNull();
  return nested!;
}

/// One device's boxes where both tabs are drawn, by whose wrapper they are in:
/// there are two fields with each label on the page, which is the point.
///
/// Positional inside the wrapper rather than by the label, the two mounts
/// carrying the same ids: the roadmap's is the first field of the part and the
/// machine's the second, which is the order the part draws them in.
async function fieldsOf(
  container: ParentNode,
  whose: "member" | "here",
): Promise<HTMLInputElement[]> {
  return await waitFor(() => {
    const boxes = [
      ...container.querySelectorAll<HTMLInputElement>(
        `[data-whose="${whose}"] .${styles.field} input`,
      ),
    ];
    expect(boxes, `expected ${whose}'s fields to be drawn`).toHaveLength(2);
    return boxes;
  });
}

/// And the presses beside them, which are the ones in the same wrapper.
function pressesOf(container: ParentNode, whose: "member" | "here"): HTMLElement[] {
  const presses = [
    ...container.querySelectorAll<HTMLElement>(
      `[data-whose="${whose}"] .${styles.field} button`,
    ),
  ];
  expect(presses, `expected ${whose}'s presses to be drawn`).toHaveLength(2);
  return presses;
}

describe("the numbers drawn", () => {
  /// The part's heading is its own and the tab's head is the pane's, so there is
  /// one heading here and no head at all.
  it("heads the part Concurrency, and draws no pane head of its own", async () => {
    theSettings(TOLD);
    const { container } = mountPart();

    await theField();

    expect(
      [...container.querySelectorAll("h3")].map((part) => part.textContent),
    ).toEqual(["Concurrency"]);
    expect(container.querySelector("h1")).toBeNull();
  });

  /// A number nobody configured is the default drawn as a placeholder rather
  /// than as text somebody typed — the field says what will happen without
  /// claiming anybody chose it.
  it("draws a number nobody configured as the placeholder", async () => {
    theSettings(fanningOut(UNSET));
    mountPart();

    const field = await theField();

    expect(field.value).toBe("");
    expect(field.placeholder).toBe("3");

    const server = await theServerField();

    expect(server.value).toBe("");
    expect(server.placeholder).toBe("4");
  });

  it("draws a number somebody configured as the value", async () => {
    theSettings(TOLD);
    mountPart();

    expect((await theField()).value).toBe("1");
    expect((await theServerField()).value).toBe("2");
  });

  /// The one thing about these numbers a human cannot work out from them: that
  /// a stage they have been asked a question about is holding a place.
  it("says what holds a place", async () => {
    theSettings(TOLD);
    mountPart();

    await waitFor(() => screen.getByText(/even one waiting on you/));
    screen.getByText(/A change applies from the next start/);
  });

  /// And what the machine's limit is measured against, beside it: a device
  /// holding every place starts nothing more until one comes free, and a number
  /// nobody could see would leave that looking like a stall.
  it("says how many of the machine's places are taken", async () => {
    theSettings(limited(TOLD, { conversations: 4, places_taken: 4 }));
    mountPart();

    await waitFor(() => screen.getByText(/taken when this was read/));
    expect(screen.getByText("4 of 4")).toBeTruthy();
  });

  /// And it is drawn as it came back rather than clamped to the limit: a press
  /// goes ahead over the limit and is counted from then on, so more places can
  /// be held than there are.
  it("says a count standing above the limit as it came back", async () => {
    theSettings(limited(TOLD, { conversations: 2, places_taken: 3 }));
    mountPart();

    await waitFor(() => screen.getByText("3 of 2"));
  });

  it("says so when the server could not be read at all", async () => {
    serving(() =>
      Promise.resolve(
        new Response("nope", { status: 500, statusText: "Server Error" }),
      ),
    );
    mountPart();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

/// The roadmap's limit hangs off *Run stages side by side*, which is the tick on
/// the Scheduling pane — so what this part draws of it is where that device's
/// reading has it.
describe("the side-by-side tick's companion state", () => {
  /// While stages run in sequence the limit is greyed and refuses input, with
  /// the number still in it: ticking the box again is the roadmap back at the
  /// limit it had, and a field cleared on somebody's behalf would throw away
  /// what they typed.
  it("greys the roadmap's limit while that device's stages run in sequence", async () => {
    theSettings(inSequence(TOLD));
    const { container } = mountPart();

    await waitFor(async () => expect((await theField()).value).toBe("1"));

    expect(theGroup(container).disabled).toBe(true);
    expect((await theField()).matches(":disabled")).toBe(true);
    expect(theSave().matches(":disabled")).toBe(true);

    screen.getByText(/applies while stages run side by side/);
  });

  /// A greyed group refuses input rather than only looking as though it would:
  /// the browser will not take the press at all, so nothing is saved.
  it("refuses a save from the greyed limit", async () => {
    const fetching = theSettings(inSequence(TOLD));
    mountPart();

    await waitFor(async () => expect((await theField()).value).toBe("1"));

    fireEvent.click(theSave());

    expect(saved(fetching), "a disabled press is no press").toBe(false);
  });

  /// And it takes input again where that device works its stages side by side,
  /// with nothing said beside it: there is nothing to explain about a field that
  /// applies.
  it("takes the roadmap's limit while stages run side by side", async () => {
    theSettings(TOLD);
    const { container } = mountPart();

    await waitFor(async () => expect((await theField()).value).toBe("1"));

    expect(theGroup(container).disabled).toBe(false);
    expect((await theField()).matches(":disabled")).toBe(false);
    expect(
      screen.queryByText(/applies while stages run side by side/),
    ).toBeNull();
  });

  /// The machine's limit never hangs off the tick. It is there for the box,
  /// whatever any one roadmap is doing.
  it("leaves the machine's limit alone", async () => {
    theSettings(inSequence(TOLD));
    mountPart();

    await waitFor(async () => expect((await theField()).value).toBe("1"));

    expect((await theServerField()).matches(":disabled")).toBe(false);
    expect(theServerSave().matches(":disabled")).toBe(false);
  });
});

describe("changing the numbers", () => {
  /// The press saves the number, and everything else in the file rides along as
  /// the read left it: one request writes the whole file, so a save here must
  /// not be able to take the credentials or another part with it.
  ///
  /// The field this press is not about rides along as it stands too, which is
  /// what keeps one press from clearing the number beside it.
  it("sends what was typed, with the rest of the file as it stands", async () => {
    const fetching = theSettings(
      TOLD,
      json(answering(limited(TOLD, { roadmap_stages: 2 }))),
    );
    mountPart();

    fireEvent.input(await theField(), { target: { value: "2" } });
    fireEvent.click(theSave());

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        git_author: TOLD.git_author,
        tokens: [],
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        instructions: "Keep",
        cleanup: {
          trim: { enabled: true, days: "5" },
          delete: { enabled: true, days: "90" },
        },
        // And how a conflict is resolved, left where it is: it is one record for
        // the whole cluster, so only the Git pane's select speaks for it.
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where it is
        // for that reason again: only the Git pane's own checkbox speaks for it.
        share_on_done: "Keep",
        sandbox_binds: [
          "/var/cache/verkstead-node",
          "/var/cache/verkstead-cargo",
        ],
        session_memory_ceiling: "20G",
        at_once: {
          roadmap_stages: "2",
          conversations: "2",
          // And the tick where that device's reading has it: the save writes
          // the whole file, so one that said nothing about it would untick it.
          stages_side_by_side: true,
        },
      }),
    );

    // And the field follows the answer rather than the press.
    await waitFor(async () => expect((await theField()).value).toBe("2"));
  });

  /// And the machine's own field, by its own press — which sends both for that
  /// same reason.
  it("sends the machine's limit from its own press", async () => {
    const fetching = theSettings(
      TOLD,
      json(answering(limited(TOLD, { conversations: 6 }))),
    );
    mountPart();

    fireEvent.input(await theServerField(), { target: { value: "6" } });
    fireEvent.click(theServerSave());

    await waitFor(() =>
      expect(sent(fetching).at_once).toEqual({
        roadmap_stages: "1",
        conversations: "6",
        stages_side_by_side: true,
      }),
    );

    await waitFor(async () => expect((await theServerField()).value).toBe("6"));
  });

  /// Clearing a box is asking for the default back rather than for a roadmap —
  /// or a machine — with no places, which is what an empty string means to the
  /// server.
  it("sends an empty field where the box was cleared", async () => {
    const fetching = theSettings(
      TOLD,
      json(
        answering(
          limited(TOLD, {
            roadmap_stages: 3,
            roadmap_stages_configured: false,
            conversations: 4,
            conversations_configured: false,
          }),
        ),
      ),
    );
    mountPart();

    fireEvent.input(await theField(), { target: { value: "" } });
    fireEvent.input(await theServerField(), { target: { value: "" } });
    fireEvent.click(theSave());

    await waitFor(() =>
      expect(sent(fetching).at_once).toEqual({
        roadmap_stages: "",
        conversations: "",
        stages_side_by_side: true,
      }),
    );

    // And the fields are drawing the defaults again, as placeholders.
    await waitFor(async () => expect((await theField()).placeholder).toBe("3"));
    await waitFor(async () =>
      expect((await theServerField()).placeholder).toBe("4"),
    );
  });

  /// And the one refusal on this part that is the page's own. A limit of nought
  /// is a roadmap that never starts anything: nothing is sent, and the line says
  /// what a number here can be.
  it("refuses a limit that would start nothing", async () => {
    const fetching = theSettings(TOLD);
    mountPart();

    fireEvent.input(await theField(), { target: { value: "0" } });

    await waitFor(() => screen.getByText(/isn't a whole number of stages/));

    fireEvent.click(theSave());

    expect(saved(fetching), "a refused press saves nothing").toBe(false);
  });

  /// And a machine with no places, for the reason a roadmap with none is
  /// refused: what it asks for is a Verkstead that starts nothing at all, ever.
  /// In the server's own words, because the line says back what the number
  /// counts.
  it("refuses a machine with no places at all", async () => {
    const fetching = theSettings(TOLD);
    mountPart();

    fireEvent.input(await theServerField(), { target: { value: "0" } });

    await waitFor(() =>
      screen.getByText(/isn't a whole number of conversations/),
    );

    fireEvent.click(theServerSave());

    expect(saved(fetching), "a refused press saves nothing").toBe(false);
  });

  /// And **either** press is refused while either field is bad, because one
  /// press sends both: a save let through here would write the number the page
  /// had just turned down.
  it("refuses the other field's press while one is bad", async () => {
    const fetching = theSettings(TOLD);
    mountPart();

    fireEvent.input(await theServerField(), { target: { value: "0" } });

    await waitFor(() =>
      screen.getByText(/isn't a whole number of conversations/),
    );

    fireEvent.click(theSave());

    expect(saved(fetching), "the press that sends both saves neither").toBe(
      false,
    );
  });

  /// And anything else that is not a whole number of places, for the reason a
  /// nought is: the page has a floor and a grammar, and neither of them is the
  /// server's to guess at afterwards.
  it("refuses a limit that is not a whole number of stages", async () => {
    const fetching = theSettings(TOLD);
    mountPart();

    for (const typed of ["lots", "2.5", "-1"]) {
      fireEvent.input(await theField(), { target: { value: typed } });

      await waitFor(() => screen.getByText(/isn't a whole number of stages/));

      fireEvent.click(theSave());

      expect(saved(fetching), `nothing a roadmap could run in ${typed}`).toBe(
        false,
      );
    }
  });

  it("says so when the save fails", async () => {
    const fetching = theSettings(TOLD, () =>
      Promise.resolve(
        new Response("nope", { status: 503, statusText: "Unavailable" }),
      ),
    );
    mountPart();

    fireEvent.input(await theField(), { target: { value: "2" } });
    fireEvent.click(theSave());

    await waitFor(() => screen.getByText(/couldn't be saved/));
    expect(saved(fetching)).toBe(true);
  });
});

describe("on a member's tab", () => {
  /// The whole of what this stage is for: a number typed under a member's name
  /// is written into *that* machine's `config.yaml`, over the hop and under its
  /// Device Id.
  ///
  /// **And the rest of the file is the member's.** One request writes the whole
  /// of it, so what rides along has to be what that member answered with: the
  /// member here holds none of this device's binds, resolves conflicts the other
  /// way, has no ceiling typed and works its stages in sequence, so a save built
  /// from this device's reading would be unmistakable on the wire.
  it("saves to that member, built from that member's reading", async () => {
    const fetching = theDevices(
      TOLD,
      UNSET,
      whenever(THERE, json(answering(UNSET)), "POST"),
    );
    const { container } = mountTabs();

    const [, conversations] = await fieldsOf(container, "member");
    fireEvent.input(conversations!, { target: { value: "6" } });
    fireEvent.click(pressesOf(container, "member")[1]!);

    await waitFor(() =>
      expect(sent(fetching, THERE)).toMatchObject({
        at_once: {
          // The member's own: a number nobody typed over there goes back empty,
          // and the tick where that member's reading has it rather than where
          // this device's does.
          roadmap_stages: "",
          conversations: "6",
          stages_side_by_side: false,
        },
        // The member's own binds, which are none — this device's two would be
        // this machine's sandbox written onto that machine's.
        sandbox_binds: [],
        // And how a conflict is resolved left where it is, the hop or no hop: it
        // is one record for the whole cluster, so no tab speaks for it.
        conflict_resolution: "Keep",
        // And its ceiling and its Cleanup as that member holds them, which is
        // nothing typed into either.
        session_memory_ceiling: "",
        cleanup: {
          trim: { enabled: true, days: "" },
          delete: { enabled: false, days: "" },
        },
        // And the records as actions still, the hop or no hop: the text every
        // session is given is one record for the whole cluster rather than a
        // key of anybody's file.
        instructions: "Keep",
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        tokens: [],
      }),
    );

    expect(saved(fetching, HERE), "this device is not written to").toBe(false);
  });

  /// The answer to a save is that machine's file read back, so it lands on that
  /// machine's reading: the member's fields follow it, and this device's tab is
  /// left exactly where it stood.
  it("puts the answer on that device's reading and no other", async () => {
    theDevices(
      TOLD,
      UNSET,
      whenever(
        THERE,
        json(
          answering(
            limited(UNSET, { conversations: 6, conversations_configured: true }),
          ),
        ),
        "POST",
      ),
    );
    const { container } = mountTabs();

    // This device's own numbers, read before the save and unchanged after it.
    const [, here] = await fieldsOf(container, "here");
    expect(here!.value).toBe("2");

    const [, conversations] = await fieldsOf(container, "member");
    fireEvent.input(conversations!, { target: { value: "6" } });
    fireEvent.click(pressesOf(container, "member")[1]!);

    await waitFor(async () =>
      expect((await fieldsOf(container, "member"))[1]!.value).toBe("6"),
    );
    expect(
      (await fieldsOf(container, "here"))[1]!.value,
      "this device's reading is not the member's",
    ).toBe("2");
  });

  /// And each tab draws its own device's companion state: the member here works
  /// its stages in sequence and this device works them side by side, so one
  /// roadmap's limit is greyed and the other's is not.
  it("greys each tab's limit by that device's own tick", async () => {
    theDevices(fanningOut(TOLD), inSequence(UNSET));
    const { container } = mountTabs();

    const [members] = await fieldsOf(container, "member");
    const [here] = await fieldsOf(container, "here");

    await waitFor(() => expect(members!.matches(":disabled")).toBe(true));
    expect(
      here!.matches(":disabled"),
      "this device works its stages side by side",
    ).toBe(false);

    expect(
      container.querySelector(
        `[data-whose="member"] .${styles.inSequence}`,
      ),
    ).not.toBeNull();
    expect(
      container.querySelector(`[data-whose="here"] .${styles.inSequence}`),
      "a member's mode is not this device's",
    ).toBeNull();
  });

  /// And a hop that refuses is said under the fields that were pressed, in the
  /// hop's own words: a member that was reachable when the tab was drawn and is
  /// not when the press lands is the ordinary way this fails.
  it("says a save the hop refused", async () => {
    const why = `device ${MEMBER} answered at none of the addresses it advertised`;
    theDevices(TOLD, UNSET, whenever(THERE, json({ error: why }, 502), "POST"));
    const { container } = mountTabs();

    const [, conversations] = await fieldsOf(container, "member");
    fireEvent.input(conversations!, { target: { value: "6" } });
    fireEvent.click(pressesOf(container, "member")[1]!);

    await waitFor(() =>
      expect(
        container.querySelector<HTMLElement>(
          `[data-whose="member"] .${styles.failure}`,
        )?.textContent,
      ).toBe(`The settings couldn't be saved. ${why}`),
    );

    // And the number stays in the box: nothing was written, so a field put back
    // on the reading would have taken away what somebody typed.
    expect((await fieldsOf(container, "member"))[1]!.value).toBe("6");
    expect(
      container.querySelector(`[data-whose="here"] .${styles.failure}`),
      "a member's refusal is not this device's",
    ).toBeNull();
  });
});

describe("an annex's tab", () => {
  /// A Keeper writes the at-once block into its Annex's `config.yaml` at every
  /// boot, the pair being two devices on one machine's hardware. So the numbers
  /// are drawn as the reading they are, with nothing to press: an edit made here
  /// would be written over at the next boot.
  it("draws the numbers with nothing to edit, and says whose they are", async () => {
    theSettings(TOLD);
    const { container } = mountPart("laptop");

    await waitFor(() =>
      expect(
        container.querySelector(`.${styles.kept}`)?.textContent,
      ).toBe(
        "These follow laptop, which writes them into this annex at every " +
          "boot. A change made here wouldn't last.",
      ),
    );

    // The numbers themselves, as this annex's file holds them.
    expect(
      [...container.querySelectorAll(`.${styles.standing}`)].map(
        (said) => said.textContent,
      ),
    ).toEqual([
      "Stages of one roadmap at once 1",
      "Conversations across the whole server 2",
    ]);

    // And nothing to make an edit with: no box, no press, and no sentence about
    // a change applying from the next start.
    expect(container.querySelector("input")).toBeNull();
    expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
    expect(screen.queryByText(/A change applies from the next start/)).toBeNull();
  });

  /// Everything else on the part is as it is on any other tab: what holds a
  /// place, and how many of that box's places are taken.
  it("keeps the reading beside them", async () => {
    theSettings(limited(TOLD, { conversations: 4, places_taken: 4 }));
    mountPart("laptop");

    await waitFor(() => screen.getByText(/even one waiting on you/));
    expect(screen.getByText("4 of 4")).toBeTruthy();
  });

  /// And a Keeper that is this device is named the way the mark beside the
  /// annex's own name names it.
  it("names this device where the keeper is this one", async () => {
    theSettings(TOLD);
    const { container } = mountPart("this device");

    await waitFor(() =>
      expect(container.querySelector(`.${styles.kept}`)?.textContent).toContain(
        "These follow this device, which writes them into this annex",
      ),
    );
  });

  /// And a cluster still settling, where the reading holds no row for the
  /// Keeper, is the Keeper in the abstract rather than a device id on a screen.
  it("says the keeper in the abstract where the cluster holds no name", async () => {
    theSettings(TOLD);
    const { container } = mountPart("");

    await waitFor(() =>
      expect(container.querySelector(`.${styles.kept}`)?.textContent).toContain(
        "These follow this annex's keeper",
      ),
    );
  });

  /// And the companion state is drawn there too: the limit is its Keeper's
  /// number, and the line says when it applies rather than the box being greyed,
  /// there being no box.
  it("says when the roadmap's limit applies while stages run in sequence", async () => {
    theSettings(inSequence(TOLD));
    const { container } = mountPart("laptop");

    await waitFor(() =>
      expect(container.querySelector(`.${styles.inSequence}`)?.textContent).toBe(
        "This limit applies while stages run side by side.",
      ),
    );
  });
});

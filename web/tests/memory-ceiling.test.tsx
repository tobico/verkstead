//! The Memory Ceiling part of a device's tab in the Devices section: the figure
//! drawn, the figure saved, which device it is saved to, and what it refuses.
//!
//! The ceiling is the **device's** own number rather than the cluster's — what
//! a session may take is a fact about the machine it is taken from (ADR-0032) —
//! so what is asked here is what the part has to get right about one machine's
//! file:
//!
//! - **The figure drawn.** What somebody wrote, in the box; what nobody wrote,
//!   as the placeholder, so a value nobody chose never looks like a choice.
//! - **The figure saved.** The box as it stands, with the whole of the rest of
//!   `config.yaml` riding along as the read left it: one request writes the
//!   file, so a part that sent its own field alone would empty every other.
//!   And an empty box as the default asked for back, which is the one way the
//!   key is taken out of the file.
//! - **What it refuses**, which is the page's own rather than the server's: a
//!   figure nothing can read as a size is turned down here rather than written
//!   into the file for the server to quietly fall back over.
//! - **What a hand-edit did.** A figure in the file that is not a size is kept
//!   in the box as written, and the line under it says what sessions are
//!   bounded at meanwhile.
//! - **The platform.** A Mac and a Windows box bound what a session reaches and
//!   not what it takes, and the server says so with `memory_ceiling: null`:
//!   there is then no part at all.
//! - **And which device all of that is about** (ADR-0033). The part is drawn on
//!   a device's tab, and on a member's tab it reads and writes *that* member
//!   over the hop: the figure goes to the member's own endpoint, the rest of
//!   the file rides along as the member's reading holds it rather than as this
//!   machine's, the answer replaces the member's reading and no other device's,
//!   and a hop that refuses is said under the field.
//!
//! The read is a fixture the server's own tests wrote, so the shape drawn from
//! is the shape the endpoint really answers with: `settings.json` carries a
//! ceiling somebody typed and `settings-unset.json` carries none. Which is what
//! the two devices below are told apart by — a member answering the very same
//! shapes, the far end being this same viewer's namespace served over the Peer
//! Listener.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { SettingsSaved, SettingsView } from "../src/api/types";
import { Reaching } from "../src/reaching";
import { MemoryCeiling } from "../src/settings/MemoryCeiling";
import styles from "../src/settings/MemoryCeiling.module.css";
import { type Answer, json, serving, whenever } from "./serving";
import told from "./fixtures/settings.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;
const UNSET = unset as SettingsView;

/// What the field is called, which is how everything here finds it.
const FIELD = "How much one session may take";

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

/// The same settings with no ceiling at all, which is what a Mac and a Windows
/// box answer with: their sandboxes bound what a session reaches and not what it
/// takes, so there is nothing here to set.
function unbounded(standing: SettingsView): SettingsView {
  return { ...standing, memory_ceiling: null };
}

/// And the same settings with a figure in the file that is not a size, which
/// only a hand-edit can manage: kept as written, with the default in force.
function unreadable(standing: SettingsView): SettingsView {
  return {
    ...standing,
    memory_ceiling: {
      size: "lots",
      size_configured: true,
      default_size: "8 GB",
      size_unread: true,
    },
  };
}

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

/// The ceiling on this device's own tab, which is the part under no device at
/// all — `null` being what a page that never said is.
function mountPart() {
  return mounting(() => <MemoryCeiling />);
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
          <MemoryCeiling />
        </Reaching.Provider>
      </div>
      <div data-whose="here">
        <MemoryCeiling />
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
function theDevices(here: SettingsView, there: SettingsView, ...answers: Array<Answer>) {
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

/// The field once the read it stands on has landed.
async function field(): Promise<HTMLInputElement> {
  return (await waitFor(() =>
    screen.getByLabelText(FIELD),
  )) as HTMLInputElement;
}

/// And one device's field where both are drawn, by whose wrapper it is in:
/// there are two boxes with the one label on the page, which is the point.
async function fieldOf(
  container: ParentNode,
  whose: "member" | "here",
): Promise<HTMLInputElement> {
  return await waitFor(() => {
    const box = container.querySelector<HTMLInputElement>(
      `[data-whose="${whose}"] input`,
    );
    expect(box, `expected ${whose}'s field to be drawn`).not.toBeNull();
    return box!;
  });
}

/// And the press beside it, which is the one in the same wrapper.
function pressOf(container: ParentNode, whose: "member" | "here"): HTMLElement {
  const press = container.querySelector<HTMLElement>(
    `[data-whose="${whose}"] button`,
  );
  expect(press, `expected ${whose}'s press to be drawn`).not.toBeNull();
  return press!;
}

describe("the figure drawn", () => {
  /// The part's heading is its own and the pane's head is the Sandbox's, so
  /// there is one heading here and no head at all.
  it("heads the part Memory Ceiling, and draws no pane head of its own", async () => {
    theSettings(TOLD);
    const { container } = mountPart();

    await field();

    expect(
      [...container.querySelectorAll("h3")].map((part) => part.textContent),
    ).toEqual(["Memory Ceiling"]);
    expect(container.querySelector("h1")).toBeNull();
  });

  /// A figure somebody wrote stands in the box, and the device's own default
  /// stands in the placeholder beside it: the two are different numbers, so the
  /// box is read as the choice it is.
  it("draws the figure somebody wrote, with the default as the placeholder", async () => {
    theSettings(TOLD);
    mountPart();

    const box = await field();

    expect(box.value).toBe("20G");
    expect(box.placeholder).toBe("8 GB");
  });

  /// And a figure nobody wrote leaves the box empty: a value nobody chose is
  /// drawn as the placeholder underneath rather than as text in the field.
  it("leaves the box empty where nobody has written a figure", async () => {
    theSettings(UNSET);
    mountPart();

    const box = await field();

    expect(box.value).toBe("");
    expect(box.placeholder).toBe("8 GB");
  });

  /// A Mac and a Windows box bound what a session reaches and not what it
  /// takes, so the server answers with no ceiling and the part draws nothing —
  /// not a field that does nothing, and not a heading over an empty space.
  it("draws nothing at all where the platform bounds no session's memory", async () => {
    theSettings(unbounded(TOLD));
    const { container } = mountPart();

    await waitFor(() => expect(container.querySelector("h3")).toBeNull());

    expect(screen.queryByLabelText(FIELD)).toBeNull();
  });

  /// And a figure a hand-edit wrote that is not a size is kept exactly as
  /// written, with the line under it saying what sessions are bounded at
  /// instead: a page that redrew it as the default would take somebody's typo
  /// away without saying so.
  it("keeps a figure that is not a size, and says what is in force", async () => {
    theSettings(unreadable(TOLD));
    const { container } = mountPart();

    const box = await field();

    expect(box.value).toBe("lots");
    expect(
      container.querySelector(`.${styles.warning}`)?.textContent,
    ).toContain("bounded at 8 GB");
  });
});

describe("the figure saved", () => {
  /// The round trip, and the whole of what a save from this part has to get
  /// right: the figure in the box, and everything else in `config.yaml` exactly
  /// as the read left it.
  it("saves the figure without disturbing anything else", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    mountPart();

    fireEvent.input(await field(), { target: { value: "12G" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching)).toMatchObject({
        session_memory_ceiling: "12G",
        // The credentials untouched and the binds as the read left them, and
        // the rules and the declarations as actions: one request writes the
        // whole file. A token is a Forge's now, so none named is none written.
        tokens: [],
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        instructions: "Keep",
        sandbox_binds: [
          "/var/cache/verkstead-node",
          "/var/cache/verkstead-cargo",
        ],
      }),
    );
  });

  /// And clearing the box is how the device's own default is asked for back,
  /// which is the one way the key is taken out of the file.
  it("sends an empty figure as the default asked for back", async () => {
    const fetching = theSettings(TOLD, json(answering(UNSET)));
    mountPart();

    fireEvent.input(await field(), { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching).session_memory_ceiling).toBe(""),
    );
  });

  /// The answer to a save is a fresh read of the file, and the box goes back
  /// onto it: nothing is left in the field claiming to have been saved.
  it("puts the box back on what the answer says", async () => {
    theSettings(TOLD, json(answering(UNSET)));
    mountPart();

    fireEvent.input(await field(), { target: { value: "12G" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect((screen.getByLabelText(FIELD) as HTMLInputElement).value).toBe(""),
    );
  });
});

describe("what it refuses", () => {
  /// The one refusal here is the page's own: a figure nothing can read as a
  /// size is turned down rather than written into the file, where the server
  /// would fall back over it with nothing on the page saying so.
  it("refuses a figure that is not a size rather than sending it", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    mountPart();

    fireEvent.input(await field(), { target: { value: "lots" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/That isn't a size/));
    expect(saved(fetching)).toBe(false);
  });

  /// And a ceiling of nothing with it: what `0` asks for is a session that
  /// cannot allocate a byte.
  it("refuses a ceiling of nothing", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    mountPart();

    fireEvent.input(await field(), { target: { value: "0G" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/That isn't a size/));
    expect(saved(fetching)).toBe(false);
  });

  /// Every spelling the server reads is one the page sends, so the figure a
  /// notice names is one somebody can type straight back in.
  it("sends every spelling of a size the server reads", async () => {
    for (const figure of ["8G", "8 GB", "8192M", "8.5G", "4096"]) {
      const fetching = theSettings(TOLD, json(answering(TOLD)));
      const { unmount } = mountPart();

      fireEvent.input(await field(), { target: { value: figure } });
      fireEvent.click(screen.getByRole("button", { name: "Save" }));

      await waitFor(() =>
        expect(sent(fetching).session_memory_ceiling).toBe(figure),
      );

      unmount();
      vi.unstubAllGlobals();
    }
  });

  /// And a save the server would not take is said under the field, the way
  /// every other part of this pane says one.
  it("says a save the server turned down", async () => {
    theSettings(TOLD, json({ message: "nope" }, 503));
    mountPart();

    fireEvent.input(await field(), { target: { value: "12G" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/The settings couldn't be saved/));
  });
});

describe("on a member's tab", () => {
  /// The whole of what this stage is for: a figure typed under a member's name
  /// is written into *that* machine's `config.yaml`, over the hop and under its
  /// Device Id.
  ///
  /// **And the rest of the file is the member's.** One request writes the whole
  /// of it, so what rides along has to be what that member answered with: the
  /// member here holds none of this device's binds, resolves conflicts the other
  /// way and has had nothing typed into its Cleanup or its at-once numbers, so
  /// a save built from this device's reading would be unmistakable on the wire.
  it("saves to that member, built from that member's reading", async () => {
    const fetching = theDevices(
      TOLD,
      UNSET,
      whenever(THERE, json(answering(UNSET)), "POST"),
    );
    const { container } = mountTabs();

    fireEvent.input(await fieldOf(container, "member"), {
      target: { value: "12G" },
    });
    fireEvent.click(pressOf(container, "member"));

    await waitFor(() =>
      expect(sent(fetching, THERE)).toMatchObject({
        session_memory_ceiling: "12G",
        // The member's own binds, which are none — this device's two would be
        // this machine's sandbox written onto that machine's.
        sandbox_binds: [],
        // And how a conflict is resolved left where it is, the hop or no hop: it
        // is one record for the whole cluster, so no tab speaks for it.
        conflict_resolution: "Keep",
        // And its at-once numbers as that member holds them, which is nothing
        // typed into either: a figure echoed from this device's file would be a
        // choice nobody made over there. The Cleanup and the side-by-side tick
        // are the cluster's rather than that member's, and left where they are.
        cleanup: "Keep",
        at_once: {
          roadmap_stages: "",
          conversations: "",
          stages_side_by_side: "Keep",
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
  /// machine's reading: the member's field follows it, and this device's tab is
  /// left exactly where it stood.
  it("puts the answer on that device's reading and no other", async () => {
    const written: SettingsView = {
      ...UNSET,
      memory_ceiling: {
        size: "12G",
        size_configured: true,
        default_size: "8 GB",
        size_unread: false,
      },
    };
    theDevices(TOLD, UNSET, whenever(THERE, json(answering(written)), "POST"));
    const { container } = mountTabs();

    // This device's own figure, read before the save and unchanged after it.
    expect((await fieldOf(container, "here")).value).toBe("20G");

    fireEvent.input(await fieldOf(container, "member"), {
      target: { value: "12G" },
    });
    fireEvent.click(pressOf(container, "member"));

    await waitFor(async () =>
      expect((await fieldOf(container, "member")).value).toBe("12G"),
    );
    expect(
      (await fieldOf(container, "here")).value,
      "this device's reading is not the member's",
    ).toBe("20G");
  });

  /// And a hop that refuses is said under the field that was pressed, in the
  /// hop's own words: a member that was reachable when the tab was drawn and is
  /// not when the press lands is the ordinary way this fails.
  it("says a save the hop refused", async () => {
    const why = `device ${MEMBER} answered at none of the addresses it advertised`;
    theDevices(
      TOLD,
      UNSET,
      whenever(THERE, json({ error: why }, 502), "POST"),
    );
    const { container } = mountTabs();

    fireEvent.input(await fieldOf(container, "member"), {
      target: { value: "12G" },
    });
    fireEvent.click(pressOf(container, "member"));

    await waitFor(() =>
      expect(
        container.querySelector<HTMLElement>(
          `[data-whose="member"] .${styles.failure}`,
        )?.textContent,
      ).toBe(`The settings couldn't be saved. ${why}`),
    );

    // And the figure stays in the box: nothing was written, so a field put back
    // on the reading would have taken away what somebody typed.
    expect((await fieldOf(container, "member")).value).toBe("12G");
    expect(
      container.querySelector(`[data-whose="here"] .${styles.failure}`),
      "a member's refusal is not this device's",
    ).toBeNull();
  });

  /// And a member whose platform bounds what a session reaches and not what it
  /// takes draws no ceiling at all — a Mac's tab and a Windows device's,
  /// whatever the machine the tab is read from is bounded at.
  it("draws nothing on the tab of a device with no ceiling", async () => {
    theDevices(TOLD, unbounded(UNSET));
    const { container } = mountTabs();

    // This device's is drawn, which is what says the read has landed at all.
    expect((await fieldOf(container, "here")).value).toBe("20G");

    await waitFor(() =>
      expect(
        container.querySelector(`[data-whose="member"] input`),
        "a Mac and a Windows box bound no session's memory",
      ).toBeNull(),
    );
    expect(
      container.querySelector(`[data-whose="member"] h3`),
    ).toBeNull();
  });
});

//! The sandbox binds on a device's tab of the Devices section: what the Sandbox
//! binds part draws of each row, what adding or taking one away puts on the
//! wire, and which device it is put to.
//!
//! The part mounted on its own, as `SandboxBinds`, because that is what it is:
//! one of the parts a tab draws under that device's reading. What the Devices
//! card says of this machine's binds — how many the server cannot see — is
//! `devices.test.tsx`'s, and what a tab draws off which device is
//! `configuration.test.tsx`'s. Every part of a tab reads the one settings query
//! for its device and saves through the one endpoint, which is what the groups
//! below keep returning to: a press on one row must not cost what the rest of
//! that file holds.
//!
//! Three things are worth a test rather than a reading of the source, and they
//! are what most of this file is:
//!
//! - **Whose an entry is.** The installation's own are a unit's word and nothing
//!   here can rewrite one, so they draw labelled and without a press. A page
//!   that offered to remove one would be a page offering something the server
//!   would silently ignore.
//! - **What a save carries.** One request writes the whole of `config.yaml`, so
//!   adding a bind must not cost a token, a build cache size or the bind
//!   standing beside it.
//! - **What a row reports.** Whether the server can see what an entry names is
//!   the one thing a human cannot check from a phone, and it is said in the
//!   server's own words on the row itself.
//! - **What a browse writes.** The field browses, and what a browse leaves in it
//!   goes to the server exactly as a typed path does — the dropdown is a way of
//!   writing the box rather than a second way of saving. How the dropdown itself
//!   behaves is asked in `browsing.test.tsx`, where the field is driven on its
//!   own.
//! - **And which device all of it is about** (ADR-0033). The part is drawn on a
//!   device's tab, and on a member's tab it reads and writes *that* member over
//!   the hop: the list goes to the member's own endpoint, the rest of the file
//!   rides along as the member's reading holds it rather than as this machine's,
//!   the answer replaces the member's reading and no other device's, and the
//!   field browses that member's filesystem rather than this one's.
//!
//! The read is a fixture the server's own tests wrote, so what the page is drawn
//! from is the shape the endpoint really answers with. What resolution *means*
//! is the server's — `crates/server/tests/suite/settings.rs` is what says so — and the
//! variants below only move an entry between the two sources, which no router
//! behind a fixture has both of. A member answers the very same shapes, the far
//! end being this same viewer's namespace served over the Peer Listener.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type {
  DirectoryListing,
  SettingsSaved,
  SettingsView,
} from "../src/api/types";
import { Reaching } from "../src/reaching";
import { SandboxBinds } from "../src/settings/SandboxBinds";
import rowStyles from "../src/settings/PathEditor.module.css";
import styles from "../src/settings/SandboxBinds.module.css";
import { browse, held, listingAt, rows as offered, tap } from "./fields";
import { askedFor, json, serving, whenever, type Answer } from "./serving";
import told from "./fixtures/settings.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;
const UNSET = unset as SettingsView;

/// The settings' own entries the fixture holds, as a save puts them back on the
/// wire. Two binds, which is what makes a Remove worth asking about: what one
/// press sends is the list with that one entry gone and the other where it was.
const BIND = "/var/cache/verkstead-node";
const BESIDE = "/var/cache/verkstead-cargo";

/// Where this device's own file is read and written, which is the path this
/// part has always asked at.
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

/// The rest of the settings as every save from this pane sends them: the author
/// as it stands, the token untouched, and what the sections above own.
const REST = {
  git_author: TOLD.git_author,
  tokens: [],
  // The rules ride along as an action rather than a value: nothing this
  // form does says anything about them — see [`IgnoredCommentsEdit`].
  ignored_comments: "Keep",
  mcp_servers: "Keep",
  // And the Cleanup left where it is: both steps are one record for the whole
  // cluster, so only the Cleanup pane's own presses speak for them.
  cleanup: "Keep",
  // And how much Verkstead runs at once, as the strings a form holds, with
  // the tick they stand under left exactly where it is — see [`heldAtOnce`]:
  // the numbers are this machine's and the tick is the cluster's.
  at_once: {
    roadmap_stages: "1",
    conversations: "2",
    stages_side_by_side: "Keep",
  },
  // And how a conflict is resolved, left where it is: it is one record for
  // the whole cluster, so only the Git pane's select speaks for it.
  conflict_resolution: "Keep",
  // And whether Done shares the record to the pull request, left where it is
  // for that reason again: only the Git pane's own checkbox speaks for it.
  share_on_done: "Keep",
  // And the ceiling one session is bounded at, for that reason again — see
  // [`heldCeiling`].
  session_memory_ceiling: "20G",
  // And the text every session is given, likewise: what is sent is what the
  // file holds afterwards, so a save that left it out would clear it.
  instructions: "Keep",
};

/// The same settings with the installation having said one of its own as well,
/// which no fixture carries: the router that writes them is started with none of
/// its own, the way a standalone install is.
///
/// It goes in front of the settings' own, which is the order the server composes
/// the list in: a flag is said once when the machine is set up, and the file is
/// where somebody has been adding to it since.
function installed(standing: SettingsView): SettingsView {
  return {
    ...standing,
    paths: {
      binds: [
        {
          path: "/etc/verkstead/certs",
          source: "Installation",
          resolution: "Resolves",
        },
        ...standing.paths.binds,
      ],
    },
  };
}

/// And the same settings with every entry resolving, which is the ordinary
/// machine: the fixture's own name directories that are not on whatever wrote
/// it, so every row in it is unresolved.
function seen(standing: SettingsView): SettingsView {
  return {
    ...standing,
    paths: {
      binds: standing.paths.binds.map((entry) => ({
        ...entry,
        resolution: "Resolves" as const,
      })),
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

/// The binds on this device's own tab, which is the part under no device at
/// all — `null` being what a page that never said is.
function mountPane() {
  return mounting(() => <SandboxBinds />);
}

/// And the part as a member's tab draws it: the same component, inside the
/// `Reaching` the tab provides.
///
/// Both at once, each in a wrapper of its own, because half of what is asked
/// below is that the two are two: two readings, two paths and two cache entries,
/// so a press on one must leave the other where it stood.
function mountTabs() {
  return mounting(() => (
    <>
      <div data-whose="member">
        <Reaching.Provider value={() => MEMBER}>
          <SandboxBinds />
        </Reaching.Provider>
      </div>
      <div data-whose="here">
        <SandboxBinds />
      </div>
    </>
  ));
}

/// And a member's tab alone, for the one thing two of them cannot be asked
/// about: a field is found by its label, and two tabs put two of that label on
/// the page.
function mountMemberTab() {
  return mounting(() => (
    <Reaching.Provider value={() => MEMBER}>
      <SandboxBinds />
    </Reaching.Provider>
  ));
}

/// The settings, which is the one read this pane makes.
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

function sent(fetching: ReturnType<typeof serving>, path = HERE): unknown {
  const written = fetching.mock.calls.find(
    ([asked, init]) => String(asked) === path && init?.method === "POST",
  );
  expect(written, "expected the page to have saved").toBeTruthy();
  return JSON.parse(String(written![1]?.body));
}

/// Whether anything was saved to one device at all, which is what *and no
/// other* is read by.
function saved(fetching: ReturnType<typeof serving>, path = HERE): boolean {
  return fetching.mock.calls.some(
    ([asked, init]) => String(asked) === path && init?.method === "POST",
  );
}

/// The pane once the read it stands on has landed.
///
/// Waited for on the field that adds a path rather than on a row: the list is
/// the whole of the pane now, and a machine with nothing on it draws the empty
/// line where the rows would be.
async function list(container: ParentNode): Promise<ParentNode> {
  await waitFor(() => screen.getByLabelText("Add a path"));
  return container;
}

/// The pane's rows.
function rows(list: ParentNode): HTMLElement[] {
  return [...list.querySelectorAll<HTMLElement>(`.${rowStyles.row}`)];
}

/// What a row names.
function path(row: ParentNode): string {
  return row.querySelector(`.${rowStyles.path}`)!.textContent ?? "";
}

describe("the pane", () => {
  /// The pane's head is the Sandbox's, and the build caches stand beside these
  /// under theirs, so the part says what these are under one heading of its
  /// own — and only the one: the head of the pane is not this part's to draw.
  it("heads the part Sandbox Binds, and draws no pane head of its own", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    const binds = await list(container);

    expect(binds.querySelector("h3")!.textContent).toBe("Sandbox Binds");
    expect(binds.querySelectorAll("h3")).toHaveLength(1);
    expect(binds.querySelector("h1")).toBeNull();
    expect(binds.querySelector("h2")).toBeNull();
  });

  it("draws every bind", async () => {
    theSettings(installed(TOLD));
    const { container } = mountPane();

    const binds = await list(container);

    expect(rows(binds).map(path)).toEqual([
      "/etc/verkstead/certs",
      BIND,
      BESIDE,
    ]);
  });

  /// A bind could once be written for one Repo — `name=path` — and that grammar
  /// is gone. The server drops such an entry as it reads the file, so there is
  /// nothing for this pane to draw and nothing for it to explain.
  it("draws nothing for a bind written for a repo", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    const binds = await list(container);

    expect(rows(binds).map(path)).toEqual([BIND, BESIDE]);
    expect(screen.queryByText(/written for/)).toBeNull();
  });

  /// The installation's entries are a unit's word, and there is nothing on a
  /// phone that could rewrite a unit. So they say whose they are and carry no
  /// press.
  it("draws the installation's entries labelled and read-only", async () => {
    theSettings(installed(TOLD));
    const { container } = mountPane();

    const [installation, settings] = rows(await list(container));

    expect(installation!.querySelector(`.${rowStyles.source}`)!.textContent).toBe(
      "the installation's",
    );
    expect(installation!.querySelector(`.${rowStyles.remove}`)).toBeNull();

    // And the settings' own, which are the ones there is something to do to.
    expect(settings!.querySelector(`.${rowStyles.source}`)).toBeNull();
    expect(settings!.querySelector(`.${rowStyles.remove}`)).not.toBeNull();
  });

  /// The one thing a human cannot check from a phone, in the server's own words
  /// — on a nix install this sentence is how somebody learns the unit has to be
  /// widened before what they saved can work.
  it("says on a row why the server cannot see it", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    const binds = await list(container);

    expect(rows(binds)[0]!.querySelector(`.${rowStyles.unresolved}`)!.textContent)
      .toBe("The server can't see it. There's nothing at that path.");
  });

  it("says nothing on a row the server can see", async () => {
    theSettings(seen(TOLD));
    const { container } = mountPane();

    const binds = await list(container);

    expect(rows(binds)[0]!.querySelector(`.${rowStyles.unresolved}`)).toBeNull();
  });

  /// A machine nobody has added a bind to: the empty line rather than a warning,
  /// because there is nothing wrong with a sandbox that needs no extra directory.
  it("draws the empty line where nothing is configured at all", async () => {
    theSettings(UNSET);
    const { container } = mountPane();

    const binds = await list(container);

    await waitFor(() => screen.getByText("No paths are bound yet. Add one below."));
    expect(rows(binds)).toHaveLength(0);
    expect(container.querySelector(`.${styles.warning}`)).toBeNull();
  });

  /// What the section is for, in one line. Everything else it used to say —
  /// what a bind is for, and what each one widens — has gone with the rest of
  /// the page's explanations.
  it("says in one line what the section configures", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() =>
      screen.getByText(
        "These paths are bound into every session's sandbox.",
      ),
    );
    expect(screen.queryByText(/Each entry widens what a session/)).toBeNull();
  });

  it("says so when the settings could not be read at all", async () => {
    serving(() =>
      Promise.resolve(
        new Response("nope", { status: 500, statusText: "Server Error" }),
      ),
    );
    mountPane();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

describe("adding a row", () => {
  /// The round trip, and the whole of what a save from this pane has to get
  /// right: the new entry on the end of the list, and everything else — the bind
  /// standing beside it, the author, the token and the build cache — exactly as
  /// it stood.
  it("saves a bind without disturbing anything else", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    mountPane();

    const field = await waitFor(() => screen.getByLabelText("Add a path"));
    fireEvent.input(field, { target: { value: "/var/cache/npm" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        sandbox_binds: [BIND, BESIDE, "/var/cache/npm"],
      }),
    );
  });

  /// The installation's entries were never in this file, and sending one would
  /// be asking the server to write down a flag.
  it("sends back none of the installation's own", async () => {
    const standing = installed(TOLD);
    const fetching = theSettings(standing, json(answering(standing)));
    mountPane();

    const field = await waitFor(() => screen.getByLabelText("Add a path"));
    fireEvent.input(field, { target: { value: "/var/cache/npm" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        sandbox_binds: [BIND, BESIDE, "/var/cache/npm"],
      }),
    );
  });

  /// The answer to the save is what the page then draws, which is the point of
  /// saving on the press: only the server knows whether the new entry resolves.
  it("draws the row the answer came back with", async () => {
    const now: SettingsView = {
      ...TOLD,
      paths: {
        binds: [
          ...TOLD.paths.binds,
          {
            path: "/var/cache/npm",
            source: "Settings",
            resolution: "Resolves",
          },
        ],
      },
    };
    theSettings(TOLD, json(answering(now)));
    const { container } = mountPane();

    const field = await waitFor(() => screen.getByLabelText("Add a path"));
    fireEvent.input(field, { target: { value: "/var/cache/npm" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(async () => {
      const binds = await list(container);
      expect(rows(binds).map(path)).toEqual([BIND, BESIDE, "/var/cache/npm"]);
    });

    // And the box is empty again: what was in it has gone to the server, and the
    // row is what says so.
    expect((field as HTMLInputElement).value).toBe("");
  });

  it("sends nothing at all for an empty field", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    mountPane();

    await waitFor(() => screen.getByLabelText("Add a path"));
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    expect(
      fetching.mock.calls.some(([, init]) => init?.method === "POST"),
    ).toBe(false);
  });

  it("says so when the save fails", async () => {
    theSettings(TOLD, () =>
      Promise.resolve(
        new Response("nope", { status: 503, statusText: "Unavailable" }),
      ),
    );
    mountPane();

    const field = await waitFor(() => screen.getByLabelText("Add a path"));
    fireEvent.input(field, { target: { value: "/var/cache/npm" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => screen.getByText(/couldn't be saved/));
  });
});

describe("browsing for one", () => {
  /// One level of the filesystem, as the endpoint behind the dropdown answers
  /// for it: the human's own home, and two directories inside it to browse to.
  const HOME: DirectoryListing = {
    Listed: {
      path: "/home/ada",
      entries: [
        { name: "src", path: "/home/ada/src", kind: "Directory" },
        { name: "work", path: "/home/ada/work", kind: "Directory" },
      ],
    },
  };

  /// The one directory every browse here reaches, held for the request the
  /// field makes: every path field asks anywhere the server can read.
  const inHome = whenever(listingAt("/home/ada"), json(HOME));

  /// Browse a field down to `/home/ada` and tap `work`, which is what leaves a
  /// path in the box that nobody typed.
  async function browsed(label: string): Promise<void> {
    const field = await waitFor(() => screen.getByLabelText(label));

    fireEvent.input(field, { target: { value: "/home/ada/" } });
    browse(label);

    await waitFor(() => expect(offered(label)).toContain("work"));
    tap(label, "work");

    expect(held(label)).toBe("/home/ada/work");
  }

  /// The point of the whole component: what a browse leaves in the field is
  /// what Add sends, and it is sent the way a typed path is — the same one
  /// request that writes the whole file, with everything else riding along.
  it("saves a bind a browse wrote, as a typed one is saved", async () => {
    const fetching = theSettings(TOLD, inHome, json(answering(TOLD)));
    mountPane();

    await browsed("Add a path");
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        sandbox_binds: [BIND, BESIDE, "/home/ada/work"],
      }),
    );
  });

  /// And on a member's tab the field browses *that* machine's directories,
  /// which is the whole of what makes the field worth having there: a path
  /// typed from a phone for a laptop is a path nobody can see, and the
  /// dropdown is the look at what is actually there. The browse is addressed
  /// under the member's Device Id, as its read and its save are — nothing here
  /// is handed a device, the field reading which one the tab is about exactly
  /// as the list around it does.
  it("browses that member's filesystem on its tab", async () => {
    const fetching = theDevices(
      TOLD,
      UNSET,
      whenever(listingAt("/home/ada", MEMBER), json(HOME)),
      whenever(THERE, json(answering(UNSET)), "POST"),
    );
    mountMemberTab();

    await browsed("Add a path");
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() =>
      expect(sent(fetching, THERE)).toMatchObject({
        sandbox_binds: ["/home/ada/work"],
      }),
    );

    // This machine's own directories were never asked for: the one browse that
    // went out named the member.
    expect(askedFor(fetching, listingAt("/home/ada"))).toBe(0);
    expect(askedFor(fetching, listingAt("/home/ada", MEMBER))).toBeGreaterThan(
      0,
    );
  });
});

describe("taking a row away", () => {
  /// What a Remove sends is the list with that one entry gone and every other
  /// one where it was — one request writes the whole of `config.yaml`, so a
  /// list sent short is a list emptied.
  it("keeps the bind beside the one that is removed", async () => {
    const fetching = theSettings(TOLD, json(answering(TOLD)));
    const { container } = mountPane();

    const binds = await list(container);
    fireEvent.click(
      rows(binds)[0]!.querySelector<HTMLButtonElement>(`.${rowStyles.remove}`)!,
    );

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        sandbox_binds: [BESIDE],
      }),
    );
  });

  /// And where the row stands on the page is not where it stands in the file,
  /// once the installation has said one of its own in front of them: those are
  /// not in the file at all, so a removal counted off the page would take the
  /// wrong one away.
  it("counts past the installation's entries", async () => {
    const standing = installed(TOLD);
    const fetching = theSettings(standing, json(answering(standing)));
    const { container } = mountPane();

    const binds = await list(container);
    // The second row, which is the first the settings own.
    fireEvent.click(
      rows(binds)[1]!.querySelector<HTMLButtonElement>(`.${rowStyles.remove}`)!,
    );

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        sandbox_binds: [BESIDE],
      }),
    );
  });
});

describe("on a member's tab", () => {
  /// One device's rows where both tabs are drawn, by whose wrapper they are in:
  /// there are two lists with the one shape on the page, which is the point.
  async function rowsOf(
    container: ParentNode,
    whose: "member" | "here",
  ): Promise<HTMLElement[]> {
    return await waitFor(() => {
      const found = [
        ...container.querySelectorAll<HTMLElement>(
          `[data-whose="${whose}"] .${rowStyles.row}`,
        ),
      ];
      expect(found.length, `expected ${whose}'s rows to be drawn`).toBeGreaterThan(0);
      return found;
    });
  }

  /// And what those rows name, which is how one device's list is told from the
  /// other's.
  function pathsOf(container: ParentNode, whose: "member" | "here"): string[] {
    return [
      ...container.querySelectorAll(
        `[data-whose="${whose}"] .${rowStyles.row} .${rowStyles.path}`,
      ),
    ].map((named) => named.textContent ?? "");
  }

  /// And the field a path is added in on one of them, with the press beside it.
  async function addingOn(
    container: ParentNode,
    whose: "member" | "here",
  ): Promise<{ field: HTMLInputElement; add: HTMLElement }> {
    return await waitFor(() => {
      const field = container.querySelector<HTMLInputElement>(
        `[data-whose="${whose}"] input`,
      );
      const add = container.querySelector<HTMLElement>(
        `[data-whose="${whose}"] button[type="submit"]`,
      );
      expect(field, `expected ${whose}'s field to be drawn`).not.toBeNull();
      expect(add, `expected ${whose}'s press to be drawn`).not.toBeNull();
      return { field: field!, add: add! };
    });
  }

  /// The whole of what this stage is for: a path added under a member's name is
  /// written into *that* machine's `config.yaml`, over the hop and under its
  /// Device Id.
  ///
  /// **And the rest of the file is the member's.** One request writes the whole
  /// of it, so what rides along has to be what that member answered with: the
  /// member here holds none of this device's binds, resolves conflicts the other
  /// way and has had nothing typed into its Cleanup, its ceiling or its at-once
  /// numbers, so a save built from this device's reading would be unmistakable
  /// on the wire.
  it("saves a bind to that member, built from that member's reading", async () => {
    const fetching = theDevices(
      TOLD,
      UNSET,
      whenever(THERE, json(answering(UNSET)), "POST"),
    );
    const { container } = mountTabs();

    const { field, add } = await addingOn(container, "member");
    fireEvent.input(field, { target: { value: "/srv/cache/npm" } });
    fireEvent.click(add);

    await waitFor(() =>
      expect(sent(fetching, THERE)).toEqual({
        // The member's own list with the new entry on the end, which is none of
        // this device's two.
        sandbox_binds: ["/srv/cache/npm"],
        git_author: UNSET.git_author,
        tokens: [],
        // And how a conflict is resolved left where it is, the hop or no hop: it
        // is one record for the whole cluster, so no tab speaks for it.
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where it is
        // for that reason again: only the Git pane's own checkbox speaks for it.
        share_on_done: "Keep",
        // And its at-once numbers and its ceiling as that member holds them,
        // which is nothing typed into any of them: a figure echoed from this
        // device's file would be a choice nobody made over there. The Cleanup and
        // the side-by-side tick are the cluster's rather than that member's, and
        // left where they are.
        cleanup: "Keep",
        at_once: {
          roadmap_stages: "",
          conversations: "",
          stages_side_by_side: "Keep",
        },
        session_memory_ceiling: "",
        // And the records as actions still, the hop or no hop: the text every
        // session is given is one record for the whole cluster rather than a
        // key of anybody's file.
        instructions: "Keep",
        ignored_comments: "Keep",
        mcp_servers: "Keep",
      }),
    );

    expect(saved(fetching, HERE), "this device is not written to").toBe(false);
  });

  /// And a Remove on a member's row is the same save: that member's list with
  /// the one entry gone and every other where it was, put to that member.
  it("takes a bind away on that member's tab", async () => {
    const fetching = theDevices(
      UNSET,
      TOLD,
      whenever(THERE, json(answering(TOLD)), "POST"),
    );
    const { container } = mountTabs();

    const rows = await rowsOf(container, "member");
    fireEvent.click(
      rows[0]!.querySelector<HTMLButtonElement>(`.${rowStyles.remove}`)!,
    );

    await waitFor(() =>
      expect(sent(fetching, THERE)).toMatchObject({
        sandbox_binds: [BESIDE],
      }),
    );

    expect(saved(fetching, HERE), "this device is not written to").toBe(false);
  });

  /// The answer to a save is that machine's file read back, so it lands on that
  /// machine's reading: the member's rows follow it, and this device's tab is
  /// left exactly where it stood.
  it("puts the answer on that device's reading and no other", async () => {
    const now: SettingsView = {
      ...UNSET,
      paths: {
        binds: [
          {
            path: "/srv/cache/npm",
            source: "Settings",
            resolution: "Resolves",
          },
        ],
      },
    };
    const fetching = theDevices(
      TOLD,
      UNSET,
      whenever(THERE, json(answering(now)), "POST"),
    );
    const { container } = mountTabs();

    // This device's own two, read before the save and unchanged after it.
    expect(await rowsOf(container, "here")).toHaveLength(2);

    const { field, add } = await addingOn(container, "member");
    fireEvent.input(field, { target: { value: "/srv/cache/npm" } });
    fireEvent.click(add);

    await waitFor(() =>
      expect(pathsOf(container, "member")).toEqual(["/srv/cache/npm"]),
    );
    expect(
      pathsOf(container, "here"),
      "this device's reading is not the member's",
    ).toEqual([BIND, BESIDE]);

    expect(saved(fetching, HERE)).toBe(false);
  });

  /// And a hop that refuses is said under the list that was pressed, in the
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

    const { field, add } = await addingOn(container, "member");
    fireEvent.input(field, { target: { value: "/srv/cache/npm" } });
    fireEvent.click(add);

    await waitFor(() =>
      expect(
        container.querySelector<HTMLElement>(
          `[data-whose="member"] .${styles.failure}`,
        )?.textContent,
      ).toBe(`The settings couldn't be saved. ${why}`),
    );

    expect(
      container.querySelector(`[data-whose="here"] .${styles.failure}`),
      "a member's refusal is not this device's",
    ).toBeNull();
  });
});

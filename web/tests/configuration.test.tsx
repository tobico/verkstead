//! What one device is configured as, on that device's tab of the **Devices**
//! section — and which device the tab asked.
//!
//! **The first relayed settings read the viewer makes** (ADR-0033). A sandbox's
//! binds, a Memory Ceiling and whether Smart App Control is on are each true of
//! one machine, so a tab draws its own device's answer: this device's off this
//! machine, a member's asked of that member over the hop under its Device Id.
//! Which is what is asked here first — that two tabs opened in turn never show
//! one reading twice, and that what went on the wire names the device whose tab
//! it was.
//!
//! **And the two ways there is nothing to draw.** A member the last dial found
//! nothing at is asked nothing at all: the tab says why, and the whole point is
//! that no read goes out — a page spinning on a sleeping laptop is what the
//! line exists instead of. A member that answered and refused is the other, and
//! that one is said: the hop's own wording on the tab, asked once, because a
//! relayed refusal is a verdict rather than a bad moment (see `retrying` in
//! `src/api/client.ts`).
//!
//! The rest of the settings page is untouched beside it. The credentials,
//! Cleanup, Scheduling and the Instructions are the cluster's work settings and
//! have no device in them, so they go on reading this machine's however many
//! tabs have been opened — which is asked here too, over the **Devices** card
//! drawn beside a member's tab. That card is what the middle pane says about a
//! configuration now, the root Sandbox section having gone whole: this
//! device's own warnings after the count, and nothing of any member's.
//!
//! Both reads are fixtures the server's own tests wrote, so what a tab is fed
//! here is the shape the endpoint really answers with — a member answering the
//! very same shapes, the far end being this same viewer's namespace served over
//! the Peer Listener.

import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import { createSignal, type JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import { retrying } from "../src/api/client";
import type {
  AppControl,
  DevicesView,
  LinkedDevice,
  SettingsView,
} from "../src/api/types";
import notice from "../src/notices.module.css";
import concurrency from "../src/settings/Concurrency.module.css";
import configuration from "../src/settings/Configuration.module.css";
import { DevicesCard, DevicesPane } from "../src/settings/Devices";
import devicesCard from "../src/settings/Devices.module.css";
import languages from "../src/settings/Languages.module.css";
import rows from "../src/settings/PathEditor.module.css";
import card from "../src/settings/SettingsCard.module.css";
import { askedFor, json, serving, whenever, type Answer } from "./serving";
import devicesKeeping from "./fixtures/devices-keeping.json" with { type: "json" };
import devicesLinked from "./fixtures/devices-linked.json" with { type: "json" };
import told from "./fixtures/settings.json" with { type: "json" };

/// This device in a cluster of three: a Mac on a tailnet that answered the last
/// dial, and a WSL that did not. Which is the pair every test here needs — one
/// member to read over the hop, and one to read nothing of.
const LINKED = devicesLinked as DevicesView;

/// The member that is answering, and the one that is not.
const LAPTOP = LINKED.members[0]!.identity;
const ASLEEP = LINKED.members[1]!.identity;

/// And this device keeping an Annex, which is the one tab whose at-once numbers
/// are somebody else's: a Keeper writes that block into its Annex's
/// `config.yaml` at every boot, so the tab draws them with nothing to press.
const KEEPING = devicesKeeping as DevicesView;
const ANNEX = KEEPING.members[1]!.identity;

/// Where each of the three is asked for its settings: this device at the path
/// it has always been asked at, and a member under its Device Id.
///
/// Written out rather than composed the way the client composes them, because
/// the hop's path is exactly what is being asked about: a test that built the
/// string the same way would pass on a client that built it wrong.
const HERE = "/api/ui/settings";
const THERE = `/api/ui/members/${LAPTOP.device}/settings`;
const SLEEPING = `/api/ui/members/${ASLEEP.device}/settings`;
const KEPT = `/api/ui/members/${ANNEX.device}/settings`;

/// Where each tab stands on the strip: this device's first, then the members in
/// the order the reading gives them.
///
/// A tab is turned to by its place rather than by its hostname, because two
/// devices of this cluster answer to *workbench* — which is the case the marks
/// on the strip exist for, and so the one case a test must not resolve by the
/// name either.
const LAPTOP_TAB = 1;
const ASLEEP_TAB = 2;

/// What this machine is configured as, as the endpoint answers it.
const TOLD = told as SettingsView;

/// The same with an sccache the server did find, which no fixture carries: the
/// routers they are written from run no sessions, so every one of them has
/// compiles that nothing caches.
function compiling(standing: SettingsView): SettingsView {
  return {
    ...standing,
    languages: standing.languages.map((language) => ({
      ...language,
      compiling: language.compiling ? "Cached" : null,
    })),
  };
}

/// And with the machine's code-integrity state on it, which no fixture carries
/// either: the routers that write them are a Linux's, and the setting is
/// Windows' own.
function guarded(
  standing: SettingsView,
  app_control: AppControl | null,
): SettingsView {
  return { ...standing, app_control };
}

/// And with every bind resolving, which is the ordinary machine: the fixture's
/// own name directories that are not on whatever wrote it.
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

/// And with the binds of a machine of its own: the installation's word in front,
/// which is the order the server composes the list in, and one of the settings'
/// own that that machine's server cannot see.
///
/// Named apart from this device's two, which is the whole of what the rows are
/// asked about: a fixture carrying the same paths on both ends would draw the
/// same list whichever device answered.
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
        {
          path: "/srv/cache/laptop-npm",
          source: "Settings",
          resolution: {
            Unresolved: {
              why: "The server can't see it. There's nothing at that path.",
            },
          },
        },
      ],
    },
  };
}

/// And with a ceiling somebody wrote, which is how one device's figure is told
/// from another's: the fixture carries the same number on both ends otherwise.
function bounded(standing: SettingsView, size: string): SettingsView {
  return {
    ...standing,
    memory_ceiling: {
      size,
      size_configured: true,
      default_size: "8 GB",
      size_unread: false,
    },
  };
}

/// And with at-once numbers of its own, which is how one device's are told from
/// another's: the fixture carries the same pair on both ends otherwise.
function running(
  standing: SettingsView,
  limits: {
    roadmap_stages?: number;
    conversations?: number;
    places_taken?: number;
    stages_side_by_side?: boolean;
  },
): SettingsView {
  return { ...standing, at_once: { ...standing.at_once, ...limits } };
}

/// A machine with nothing to say about any of them: an sccache found, every
/// bind resolving, and no Smart App Control. What this device answers with in
/// every test below, so that anything drawn under a tab came off the device
/// whose tab it is.
const QUIET = seen(compiling(guarded(TOLD, null)));

/// And what the member answers with: Smart App Control enforcing, and no
/// sccache where the server can see one — both of the things a tab reads, and
/// neither of them this device's.
const MEMBERS = guarded(TOLD, "Enforcing");

/// The reading with the member that answers made a Windows box, which is what a
/// machine with Smart App Control on is. The mark on its tab is drawn off this
/// word, and a Mac reading *Smart App Control is enforcing* would be a fixture
/// saying something no machine says.
const WINDOWS: DevicesView = {
  ...LINKED,
  members: LINKED.members.map(
    (member: LinkedDevice, which): LinkedDevice =>
      which === 0
        ? { ...member, identity: { ...member.identity, os: "Windows" } }
        : member,
  ),
};

afterEach(() => {
  vi.unstubAllGlobals();
});

/// A server answering the membership and whatever settings a test says, each
/// held for the path it belongs to: there is no order between the two reads a
/// tab makes, and a test about one of them should not have to say when the
/// other went out.
function theMachine(list: DevicesView, ...answers: Array<Answer>) {
  return serving(
    whenever("/api/ui/devices", json(list)),
    whenever("/api/ui/devices/discovered", json([])),
    whenever(HERE, json(QUIET)),
    ...answers,
  );
}

/// The pane under the app's own retry rule rather than with retrying off,
/// because that rule is half of what is asked here: a relayed refusal is made
/// once rather than four times, and a client told never to retry would pass
/// whatever the rule said.
function mounting(what: () => JSX.Element) {
  const queries = new QueryClient({
    defaultOptions: {
      queries: { retry: retrying },
      mutations: { retry: false },
    },
  });

  return render(() => (
    <QueryClientProvider client={queries}>{what()}</QueryClientProvider>
  ));
}

/// The pane, with which tab is showing held the way the settings page holds it:
/// read off the path and handed in, a press on a tab being the navigation that
/// changes it.
function mountPane(showing: string | null = null) {
  const [open, setOpen] = createSignal<string | null>(showing);

  return mounting(() => (
    <DevicesPane back={vi.fn()} showing={open()} show={setOpen} />
  ));
}

/// The tabs on the strip, in the order it draws them — the ghost **+** at the
/// end left out, as it is on the page: it turns to nothing and so carries no
/// `aria-pressed`.
function theTabs(): HTMLElement[] {
  return within(
    screen.getByRole("group", { name: "The devices of this cluster" }),
  )
    .getAllByRole("button")
    .filter((press) => press.hasAttribute("aria-pressed"));
}

/// Turning to the tab standing at `which`, which is the whole of what a press
/// on one does.
async function turnTo(which: number): Promise<void> {
  const tab = await waitFor(() => {
    const tabs = theTabs();
    expect(tabs).toHaveLength(LINKED.members.length + 1);
    return tabs[which]!;
  });

  fireEvent.click(tab);
}

/// The Smart App Control line on the tab showing, or `null` where none is
/// drawn.
function appControl(container: ParentNode): string | null {
  return (
    container.querySelector<HTMLElement>(`.${configuration.appControl}`)
      ?.textContent ?? null
  );
}

/// And the build caches' own line, which is the other thing a tab reads off the
/// settings today: compiles that nothing caches, where that is what the device
/// said.
function uncached(container: ParentNode): string | null {
  return (
    container.querySelector<HTMLElement>(`.${languages.warning}`)?.textContent ??
    null
  );
}

/// And the note that part draws whatever the device said, which is what a tab
/// with nothing to warn about has on it: a quiet tab and an unread one look
/// alike until something of the read is on the screen.
function note(container: ParentNode): string | null {
  return (
    container.querySelector<HTMLElement>(`.${notice.note}`)?.textContent ?? null
  );
}

/// And what the binds part draws on the tab showing, which is every row of it
/// in the order the device gave them.
function paths(container: ParentNode): string[] {
  return [...container.querySelectorAll(`.${rows.row} .${rows.path}`)].map(
    (path) => path.textContent ?? "",
  );
}

/// And the line that stands where a configuration would, on the tab of a member
/// the last dial found nothing at.
function unreachable(container: ParentNode): string | null {
  return (
    container.querySelector<HTMLElement>(`.${configuration.unreachable}`)
      ?.textContent ?? null
  );
}

/// And what stands where a configuration would where the read did not come
/// back, which is where the hop's own refusal is drawn: every error line on the
/// page, because what is asked of a refused tab is that it says it once. The
/// four parts each read the one query and each know how to say a read they are
/// missing — mounted alone, in their own tests, that is the whole of what they
/// can say — but on a tab they stand under one gate, so one refusal is one
/// sentence and not four under two empty headings.
function refused(container: ParentNode): string[] {
  return [...container.querySelectorAll<HTMLElement>(`.${notice.error}`)].map(
    (line) => line.textContent ?? "",
  );
}

describe("a member's tab", () => {
  /// The whole of what this stage is for: the configuration under a member's
  /// name is that member's, fetched over the hop under its Device Id. Smart App
  /// Control stays said where it was said — a reading of one Windows box, read
  /// long after the wizard said it, which is exactly what a tab reached from a
  /// phone is for.
  it("draws what that member said, read over the hop", async () => {
    const fetching = theMachine(WINDOWS, whenever(THERE, json(MEMBERS)));
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(appControl(container)).toContain(
        "Smart App Control is enforcing on this machine.",
      ),
    );
    expect(uncached(container)).toContain("The server can't see an sccache");

    // Under that device's id, which is the whole of the hop: the far end sees
    // the path the browser would have written locally.
    expect(askedFor(fetching, THERE)).toBeGreaterThan(0);
  });

  /// And this device's own tab reads this machine, at the path it has always
  /// been read at — so a cluster of three has not made the local page a relayed
  /// one.
  it("leaves this device's own tab reading this machine", async () => {
    const fetching = theMachine(LINKED, whenever(THERE, json(MEMBERS)));
    const { container } = mountPane();

    await waitFor(() =>
      expect(note(container)).toContain("A language's build cache"),
    );

    expect(appControl(container)).toBeNull();
    expect(uncached(container)).toBeNull();
    expect(askedFor(fetching, HERE)).toBeGreaterThan(0);
    expect(askedFor(fetching, THERE), "no member is asked").toBe(0);
  });

  /// And two tabs opened in turn each draw their own, which is what keying the
  /// read by device buys: one entry for two devices would have drawn whichever
  /// answered first under both names.
  it("shows each device its own reading, tab after tab", async () => {
    theMachine(WINDOWS, whenever(THERE, json(MEMBERS)));
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(appControl(container)).toContain("Smart App Control is enforcing"),
    );

    await turnTo(ASLEEP_TAB);
    await waitFor(() => expect(unreachable(container)).not.toBeNull());
    expect(
      appControl(container),
      "the member's line goes with its tab",
    ).toBeNull();

    // And back, to the reading that was already in hand: a tab left and come
    // back to is the device's own answer again rather than the other's.
    await turnTo(LAPTOP_TAB);
    await waitFor(() =>
      expect(appControl(container)).toContain("Smart App Control is enforcing"),
    );
  });

  /// And the first part a tab *edits* rather than only says: the Memory
  /// Ceiling, drawn off the member's own reading. What a session may take is a
  /// fact about the machine it is taken from (ADR-0032), so the figure under a
  /// member's name is that member's and this device's is nowhere on the tab —
  /// what the part does with it is `memory-ceiling.test.tsx`'s.
  it("draws that member's Memory Ceiling", async () => {
    theMachine(LINKED, whenever(THERE, json(bounded(MEMBERS, "12G"))));
    const { container } = mountPane(LAPTOP.device);

    const box = await waitFor(() => {
      const found = container.querySelector<HTMLInputElement>(
        "#session-memory-ceiling",
      );
      expect(found, "expected the ceiling to be drawn").not.toBeNull();
      return found!;
    });

    expect(box.value, "the member's figure rather than this device's").toBe(
      "12G",
    );
  });

  /// And the numbers beside that ceiling, which are the other thing a tab
  /// *edits*: how much of the machine Verkstead helps itself to is a fact about
  /// the box it is taken from, so the pair under a member's name is that
  /// member's and this device's is nowhere on the tab. What the part does with
  /// them is `concurrency.test.tsx`'s.
  it("draws that member's at-once numbers", async () => {
    theMachine(
      LINKED,
      whenever(THERE, json(running(MEMBERS, { roadmap_stages: 5 }))),
    );
    const { container } = mountPane(LAPTOP.device);

    const box = await waitFor(() => {
      const found = container.querySelector<HTMLInputElement>(
        "#concurrency-roadmap-stages",
      );
      expect(found, "expected the numbers to be drawn").not.toBeNull();
      return found!;
    });

    expect(box.value, "the member's number rather than this device's").toBe(
      "5",
    );
    expect(
      container.querySelector<HTMLInputElement>("#concurrency-conversations")
        ?.value,
    ).toBe("2");
  });

  /// And evaluation is worded apart from enforcing, as a machine that blocks
  /// nothing today and may start on its own: the two states are different news,
  /// and the line that said everything was fine is how nobody is told.
  it("words evaluation apart on the tab", async () => {
    theMachine(WINDOWS, whenever(THERE, json(guarded(TOLD, "Evaluation"))));
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(appControl(container)).toContain("It blocks nothing today"),
    );
    expect(appControl(container)).toContain("whether to start enforcing it");
  });

  /// And a device whose reading says nothing about Smart App Control draws no
  /// line at all, which is every Mac, every Linux box and every Windows box the
  /// setting is off on. What is absent is absent rather than blank — the rest
  /// of the tab is the whole configuration all the same.
  it("draws no Smart App Control line where the reading has none", async () => {
    theMachine(LINKED, whenever(THERE, json(guarded(TOLD, null))));
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(uncached(container)).toContain("The server can't see an sccache"),
    );
    expect(appControl(container)).toBeNull();
  });

  /// And the binds with them, which are the last part to move: every row that
  /// member's server said, both sources and each one's resolution, and this
  /// device's two nowhere on the tab. What a press on a row does is
  /// `sandbox-binds.test.tsx`'s.
  it("draws that member's binds, both sources and all", async () => {
    theMachine(LINKED, whenever(THERE, json(installed(MEMBERS))));
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(paths(container)).toEqual([
        "/etc/verkstead/certs",
        "/srv/cache/laptop-npm",
      ]),
    );

    // The installation's own is the unit's word there as here: labelled, and
    // with no press on it.
    const [unit, settings] = [...container.querySelectorAll(`.${rows.row}`)];
    expect(unit!.querySelector(`.${rows.source}`)?.textContent).toBe(
      "the installation's",
    );
    expect(unit!.querySelector(`.${rows.remove}`)).toBeNull();

    // And that member's server's own sentence about the one it cannot see,
    // which is the whole point of asking the device rather than this machine.
    expect(settings!.querySelector(`.${rows.unresolved}`)?.textContent).toBe(
      "The server can't see it. There's nothing at that path.",
    );
  });

  /// And what the rest of the page reads is untouched: the Devices card beside
  /// a member's tab says this machine's own warnings and none of that member's,
  /// the two keys being two entries of the cache.
  ///
  /// **Which is the whole of what the middle pane says about a configuration
  /// now**, the Sandbox card having gone with its section: a member's warnings
  /// are on that member's tab, because a card that said them would be a page
  /// dialling every machine in the cluster each time it was drawn.
  it("leaves the rest of the page reading this device's", async () => {
    theMachine(WINDOWS, whenever(THERE, json(MEMBERS)));
    const { container } = mounting(() => (
      <>
        <DevicesCard open={false} press={vi.fn()} />
        <DevicesPane back={vi.fn()} showing={LAPTOP.device} show={vi.fn()} />
      </>
    ));

    // The member's warnings on the tab…
    await waitFor(() =>
      expect(appControl(container)).toContain("Smart App Control is enforcing"),
    );

    // …and this machine's own on the card, which has none of them: an sccache
    // found, every bind seen and nothing said about Smart App Control, so the
    // line is the count of devices in the quiet colour.
    const status = await waitFor(() => {
      const said = container.querySelector<HTMLElement>(
        `.${devicesCard.devicesCard} .${card.status}`,
      );
      expect(said?.textContent).toBe("2 devices linked");
      return said!;
    });
    expect(status.classList).not.toContain(card.warn);
  });
});

describe("a member that is not answering", () => {
  /// Nothing is asked of a machine with its lid shut. The reading above the
  /// line keeps everything it knew of the device — the name, the mark, the
  /// addresses, the Unlink — and the line says the one thing it cannot: why
  /// there is no configuration under it.
  it("says why there is nothing, and asks it nothing", async () => {
    const fetching = theMachine(LINKED);
    const { container } = mountPane(ASLEEP.device);

    await waitFor(() =>
      expect(unreachable(container)).toBe(
        "workbench can't be reached. Its configuration is read from the " +
          "device itself, so there's nothing to show here until it answers.",
      ),
    );

    expect(appControl(container)).toBeNull();
    expect(note(container), "nothing of the configuration is drawn").toBeNull();
    expect(
      askedFor(fetching, SLEEPING),
      "a sleeping laptop is not something the page sits spinning on",
    ).toBe(0);
  });

  /// And a member that answered and refused is the other case, which is said
  /// rather than hidden: the hop's own wording, on the tab it was asked about.
  ///
  /// **Asked once.** A call put to a member walks every address that device
  /// advertised at two seconds apiece, so three more goes at a machine that is
  /// switched off is half a minute of blank page to arrive at the sentence the
  /// first refusal already carried — see `retrying`, which is the rule this
  /// pane is mounted under.
  it("says the hop's refusal on the tab, and does not ask again", async () => {
    const why = `device ${LAPTOP.device} answered at none of the addresses it advertised`;
    const fetching = theMachine(
      LINKED,
      whenever(THERE, json({ error: why }, 502)),
    );
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(refused(container)).toEqual([
        `The settings couldn't be read. ${why}`,
      ]),
    );

    expect(askedFor(fetching, THERE)).toBe(1);
  });

  /// And an id the hop would not dial at all is the same kind of answer: a
  /// Device Id this machine cannot put anywhere is not one that might answer
  /// next time.
  it("reports an id the hop would not dial either", async () => {
    const fetching = theMachine(
      LINKED,
      whenever(THERE, json({ error: "this device knows no device" }, 404)),
    );
    const { container } = mountPane(LAPTOP.device);

    await waitFor(() =>
      expect(refused(container)).toEqual([
        expect.stringContaining("knows no device"),
      ]),
    );

    expect(askedFor(fetching, THERE)).toBe(1);
  });
});

describe("an annex's tab", () => {
  /// A Keeper writes the at-once block into its Annex's `config.yaml` at every
  /// boot, the pair being two devices on one machine's hardware (ADR-0033,
  /// amending ADR-0024). So the tab draws those numbers with nothing to press
  /// and a line saying whose they are — and everything else on it is the
  /// Annex's own, which is what the ceiling beside them says.
  ///
  /// Whose Annex a device is comes off the membership rather than off its own
  /// file, so this is where that reaches the body: the tab is the only thing
  /// that knows it.
  it("draws its keeper's numbers with nothing to press, and its own ceiling", async () => {
    theMachine(KEEPING, whenever(KEPT, json(bounded(QUIET, "12G"))));
    const { container } = mountPane(ANNEX.device);

    await waitFor(() =>
      expect(
        container.querySelector<HTMLElement>(`.${concurrency.kept}`)
          ?.textContent,
      ).toContain("These follow this device, which writes them into this annex"),
    );

    expect(
      container.querySelector("#concurrency-roadmap-stages"),
      "an edit made here would be written over at the next boot",
    ).toBeNull();
    expect(container.querySelector("#concurrency-conversations")).toBeNull();

    // And its Memory Ceiling is its own, drawn in a box that takes input: the
    // Keeper's generated flake may have set it to suit the box, and it is still
    // the Annex's to change.
    const ceiling = container.querySelector<HTMLInputElement>(
      "#session-memory-ceiling",
    );
    expect(ceiling?.value).toBe("12G");
    expect(ceiling!.matches(":disabled")).toBe(false);

    // And its binds likewise, each row of the settings' own with the press that
    // takes it away: what is bound into a sandbox on that box is nobody else's.
    expect(paths(container)).toEqual([
      "/var/cache/verkstead-node",
      "/var/cache/verkstead-cargo",
    ]);
    expect(
      container.querySelectorAll(`.${rows.row} .${rows.remove}`),
    ).toHaveLength(2);
  });

  /// And a Keeper's own tab is nobody's Annex, so its numbers are its own to
  /// press: keeping one is not being one.
  it("leaves the keeper's own numbers to press", async () => {
    theMachine(KEEPING, whenever(KEPT, json(QUIET)));
    const { container } = mountPane();

    await waitFor(() =>
      expect(
        container.querySelector<HTMLInputElement>(
          "#concurrency-roadmap-stages",
        ),
      ).not.toBeNull(),
    );

    expect(container.querySelector(`.${concurrency.kept}`)).toBeNull();
  });
});

//! What the Devices section says of this workbench: what device it *is*, and
//! every other device in its cluster.
//!
//! A reading of its own rather than a setting, which is why the fixtures here
//! are the server's own and not a shape made up to draw: nothing on this page
//! is configured but the one box at the foot of it. The name is the hostname,
//! the mark is the word for the OS — *Linux (WSL)* wearing one of its own,
//! which is what tells it from the Windows it shares a hostname with — and the
//! addresses are what the machine answered with a moment ago.
//!
//! Two halves mounted apart, because that is what they are: a card in the
//! middle pane saying how many devices are linked, whether any of them is
//! behind the release and what **this device's own** configuration is waiting
//! on — the warnings the Sandbox card said before that section became these
//! tabs — and in the details pane it opens a strip of tabs over the one showing
//! — this device, the members, and the joins waiting to be answered.
//!
//! **A tab apiece rather than a row apiece**, which is what the strip is for:
//! one tab is showing at a time, so a test about a member turns to its tab
//! before reading it, and a test about the cluster reads the labels the strip
//! draws. Which tab is showing is read off the path, the way the settings' own
//! openings are, so the pane is handed it and hands a press back.
//!
//! **And linking is behind the ghost + at the end of the strip**, which is why
//! every test of either half of it opens that card first: the Discovered list
//! and the box for a typed address are drawn there and nowhere else. The card
//! is what holds the browse open, so a test of the asking is a test of a card
//! that is up.
//!
//! **It asks nothing of Tailscale.** The list was the third section of the
//! Remote Access pane and stood on every state of it, because a device identity
//! is not a tailnet's; now it is a section of its own (ADR-0033) and the
//! question never arises. What is still true is that each of the three reads
//! here is its own — the membership, and what a browse heard — and that neither
//! waits on the other.
//!
//! The reads are fixtures the server's own tests wrote, so what the page is
//! drawn from is the shape the endpoint really answers with — see
//! `crates/server/tests/suite/devices.rs`, whose subject those shapes are.

import { cleanup, fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import { createSignal, type JSX } from "solid-js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
  faApple,
  faLinux,
  faWindows,
} from "@fortawesome/free-brands-svg-icons";
import type { IconDefinition } from "@fortawesome/free-solid-svg-icons";

import type {
  AppControl,
  DevicesView,
  DiscoveredDevice,
  LinkedDevice,
  Nudge,
  SettingsView,
} from "../src/api/types";
import { listenForNudges } from "../src/nudge";
import { DevicesCard, DevicesPane } from "../src/settings/Devices";
import style from "../src/settings/Devices.module.css";
import card from "../src/settings/SettingsCard.module.css";
import devicesFixture from "./fixtures/devices.json" with { type: "json" };
import devicesBesideAnAnnex from "./fixtures/devices-beside-an-annex.json" with { type: "json" };
import devicesDiscovered from "./fixtures/devices-discovered.json" with { type: "json" };
import devicesKept from "./fixtures/devices-kept.json" with { type: "json" };
import devicesKeeping from "./fixtures/devices-keeping.json" with { type: "json" };
import devicesLinked from "./fixtures/devices-linked.json" with { type: "json" };
import devicesWaiting from "./fixtures/devices-waiting.json" with { type: "json" };
import devicesWsl from "./fixtures/devices-wsl.json" with { type: "json" };
import told from "./fixtures/settings.json" with { type: "json" };
import {
  askedFor,
  hangs,
  json,
  serving,
  whenever,
  type Answer,
} from "./serving";
import { stream, streaming } from "./streaming";

/// What this Verkstead is: one device, on a Linux, with nothing linked to it —
/// and the same device on a WSL, which is the case the OS word exists for and
/// the one the row is told apart by.
const DEVICES = devicesFixture as DevicesView;
const WSL = devicesWsl as DevicesView;

/// And the same device in a cluster of three: a Mac on a tailnet, and a WSL
/// that answers to the same hostname this one does. Which is the case the whole
/// of cluster mode was written for — the two rows read *workbench*, and the OS
/// word and the mark beside it are the only things that tell them apart.
///
/// The WSL is the one the last dial found nothing at, which is the second way a
/// member's row is drawn: dimmed, reading *unreachable*, with everything about
/// it still on it.
const LINKED = devicesLinked as DevicesView;

/// And the same device with two joins asked for and neither answered: one still
/// inside its ten minutes, and one whose ten minutes ran out. Which are the two
/// ways a pending row is drawn, and neither of them is a member — nothing has
/// been agreed until somebody at the far end presses.
const WAITING = devicesWaiting as DevicesView;

/// And the three ways an **Annex** stands on a list (ADR-0024): on its Keeper,
/// where it is *workbench*, this device's; on another member, where it is the
/// Annex of *laptop*, a member there; and on the Annex itself, which is this
/// device, kept by *laptop*, beside an ordinary Mac called *studio*.
const KEEPING = devicesKeeping as DevicesView;
const BESIDE_AN_ANNEX = devicesBesideAnAnnex as DevicesView;
const KEPT = devicesKept as DevicesView;

/// And three devices this one has *found* and is not linked to at all, which is
/// what the Discovered list draws: a Mac on the LAN with two addresses, a WSL
/// found on the LAN and over the tailnet both — the mark being the only thing
/// that would tell it from the Windows it shares a hostname with — and a Mac
/// found only over the tailnet.
///
/// One each way and one found both, because those are the three things the word
/// beside a name can say.
const HEARD = devicesDiscovered as DiscoveredDevice[];

/// What this machine is configured as, as the endpoint answers it — and with
/// nothing on it waiting on the human: an sccache the server found, and every
/// bind resolving.
///
/// The fixture carries neither, the router it was written from running no
/// sessions and naming directories that are not on whatever wrote it. Quieted
/// here because the card's line is read all over this file and the warnings on
/// it are one test's subject rather than every test's: a machine with nothing
/// to say is what a test about a count or a release tag is about, and the two
/// tests that *are* about a warning answer with a `whenever` of their own.
/// What this machine is configured as with every warning it can say in it, which
/// is the fixture exactly as it stands: compiles that nothing caches, and binds
/// naming directories that are not there.
const WARNED = told as SettingsView;

/// And the same with the machine's code-integrity state on it, which no fixture
/// carries: the routers that write them are a Linux's, and the setting is
/// Windows' own.
function guarded(
  standing: SettingsView,
  app_control: AppControl,
): SettingsView {
  return { ...standing, app_control };
}

const QUIET: SettingsView = (() => {
  const standing = told as SettingsView;

  return {
    ...standing,
    languages: standing.languages.map((language) => ({
      ...language,
      compiling: language.compiling ? "Cached" : null,
    })),
    paths: {
      binds: standing.paths.binds.map((entry) => ({
        ...entry,
        resolution: "Resolves" as const,
      })),
    },
  };
})();

/// And what every device of this cluster is configured as, which the body under
/// the strip draws (ADR-0033): this machine on its own tab, and a member's
/// asked of that member under its Device Id.
///
/// Seeded under whatever a test says rather than written into each mount below,
/// because no test in this file is about that body — see
/// `configuration.test.tsx`, which is. A mount without it would have the
/// configuration fall through to the positional answers meant for something
/// else, and a test about a cluster would be failing over a read of a sandbox.
///
/// Every member of every fixture here, there being no saying which of them a
/// test mounts, and the one reading for all of them: what is drawn off it is
/// another file's subject, and a test that is about it answers with a
/// `whenever` of its own, which wins.
const CONFIGURED: Array<Answer> = [
  whenever("/api/ui/settings", json(QUIET)),
  ...[DEVICES, WSL, LINKED, WAITING, KEEPING, BESIDE_AN_ANNEX, KEPT]
    .flatMap((list) => list.members)
    .map((member) =>
      whenever(`/api/ui/members/${member.identity.device}/settings`, json(QUIET)),
    ),
];

/// A server answering whatever a test says, with the configuration above under
/// it.
function stubbing(...answers: Array<Answer>) {
  return serving(...CONFIGURED, ...answers);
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

/// What this Verkstead is, held for its own path.
function theDevice(listed: DevicesView = DEVICES) {
  return whenever("/api/ui/devices", json(listed));
}

/// And what it has heard of the devices it is not linked to, held for its own
/// path too: the Discovered list is a read of its own rather than a field of
/// the membership, so that a browse hearing something leaves the cluster's own
/// rows alone.
///
/// Nothing heard unless a test says otherwise, which is what a browse that has
/// just started answers however many machines are on the LAN.
function theHeard(heard: Heard = []) {
  return whenever(
    "/api/ui/devices/discovered",
    typeof heard === "function" ? heard : json(heard),
  );
}

/// What a test says the browse heard: a list, or an answer that changes under
/// the page — see [`thenHeard`].
type Heard = DiscoveredDevice[] | ((init?: RequestInit) => Promise<Response>);

/// A browse that heard nothing and then heard something, which is every browse:
/// the first read starts it and the rows arrive after it, so the answer a Nudge
/// asks for is not the answer the pane was drawn from.
function thenHeard(...answers: DiscoveredDevice[][]) {
  let taken = 0;

  return () => json(answers[Math.min(taken++, answers.length - 1)]!)();
}

/// A server answering the two reads this pane makes.
function theMachine(
  listed: DevicesView = DEVICES,
  heard: Heard = [],
  ...answers: Array<Answer>
) {
  return stubbing(theDevice(listed), theHeard(heard), ...answers);
}

/// The card, over whatever membership a test says — and whatever else it says
/// beside it, which is how the one test about this machine's own configuration
/// serves a machine with something waiting on the human.
function mountCard(listed: DevicesView = DEVICES, ...answers: Array<Answer>) {
  theMachine(listed, [], ...answers);
  return mounting(() => <DevicesCard open={false} press={vi.fn()} />);
}

/// The pane, with which tab is showing held the way the settings page holds it:
/// read off the path and handed in, and a press on a tab the navigation that
/// changes it. So a test that presses a tab is a test of the one account of
/// what is showing rather than of a selection the pane keeps to itself.
function mountingThePane(
  showing: string | null = null,
  components?: () => void,
) {
  const [open, setOpen] = createSignal<string | null>(showing);

  return mounting(() => (
    <DevicesPane
      back={vi.fn()}
      showing={open()}
      show={setOpen}
      components={components}
    />
  ));
}

function mountPane(
  listed: DevicesView = DEVICES,
  heard: Heard = [],
  showing: string | null = null,
) {
  theMachine(listed, heard);
  return mountingThePane(showing);
}

/// The card's one line, the whole of it: how many devices are linked, the tag
/// after it where one of them is behind the release, and what this device's own
/// configuration is waiting on after that.
///
/// Waited for, because the card is drawn off a read of its own — there is
/// nothing on it at all until the devices have answered.
async function theStatus(): Promise<HTMLElement> {
  return waitFor(() => {
    const said = document.querySelector<HTMLElement>("article h2 + span");

    expect(said?.textContent).toMatch(/^(no devices|\d+ devices?) linked/);
    return said!;
  });
}

/// And that line as the words on it.
async function theLine(): Promise<string> {
  return (await theStatus()).textContent ?? "";
}

/// The strip of tabs, which every reading of this pane draws — one tab where
/// nothing is linked, and one apiece after it.
function theStrip(): HTMLElement {
  return screen.getByRole("group", { name: "The devices of this cluster" });
}

/// The tabs on it, in the order it draws them: this device first, then the
/// members as the reading gives them, then the joins waiting to be answered.
///
/// The ghost **+** at the end of the strip is left out, as it is on the page: it
/// turns to nothing, so it carries no `aria-pressed` and is not one of these —
/// see [`thePlus`].
function theTabs(): HTMLElement[] {
  return within(theStrip())
    .getAllByRole("button")
    .filter((press) => press.hasAttribute("aria-pressed"));
}

/// And the ghost at the end of it, which is the one button on the strip that is
/// not a tab: what it opens is the card both halves of linking stand on.
function thePlus(): HTMLElement {
  const plus = within(theStrip()).getAllByRole("button").at(-1);

  expect(plus?.getAttribute("aria-label"), "the ghost stands last").toBe(
    "Link another device",
  );
  expect(
    plus?.hasAttribute("aria-pressed"),
    "and says nothing about which tab is showing",
  ).toBe(false);

  return plus!;
}

/// Opening that card, which is the only place either half of linking is drawn:
/// the Discovered list with an Add on each row, and the box for an address
/// somebody types.
async function openLinking(): Promise<HTMLElement> {
  fireEvent.click(await waitFor(() => thePlus()));

  return screen.getByRole("dialog", { name: "Link another device" });
}

/// What one of them is labelled with, as a screen reader hears it: the word for
/// the device's operating system, off the mark, and the hostname beside it.
function labelled(tab: HTMLElement): string {
  const mark = within(tab).getByRole("img");

  return `${mark.getAttribute("aria-label")} ${tab.textContent}`;
}

/// And all of them, which is the whole of what the strip says.
function theLabels(): string[] {
  return theTabs().map(labelled);
}

/// Which tab is showing, by that label — `aria-pressed` being the one word that
/// says which, and more than one pressed being a bug this reads as one.
function theShowing(): string {
  const pressed = theTabs().filter(
    (tab) => tab.getAttribute("aria-pressed") === "true",
  );

  expect(pressed.map(labelled), "one tab is showing").toHaveLength(1);

  return labelled(pressed[0]!);
}

/// Turning to the tab at `at`, which is the press somebody makes on the strip:
/// 0 is this device's and the rest are the members in the order the reading
/// gives them.
function turnTo(at: number): HTMLElement {
  const tab = theTabs()[at];

  expect(tab, `no tab at ${at}`).toBeTruthy();
  fireEvent.click(tab!);

  return tab!;
}

/// And the body under the strip: the whole reading of the device whose tab is
/// showing. A `div` where a pending join is an `li`, the two being drawn in the
/// one shape.
function theBody(): HTMLElement {
  const body = document.querySelector<HTMLElement>(`div.${style.device}`);

  expect(body, "the tab showing has a body").toBeTruthy();

  return body!;
}

/// Waiting for the reading to arrive, which is the strip being drawn with the
/// tabs that cluster has.
async function drawn(tabs: number): Promise<string[]> {
  return waitFor(() => {
    const labels = theLabels();

    expect(labels).toHaveLength(tabs);
    return labels;
  });
}

describe("the devices section", () => {
  /// The mark standing beside a device's name in the body of the tab showing,
  /// found by the word it is labelled with — which is the OS word itself, so a
  /// screen reader hears what the drawing says. Scoped to the body, the strip
  /// above carrying a mark of its own for every tab.
  function theMark(os: string): Element {
    return within(theBody()).getByRole("img", { name: os });
  }

  /// And which icon that mark turned out to be, compared against the shape
  /// rather than against a class name: the icons are drawn as the paths Font
  /// Awesome ships, so the paths *are* the identity of the drawing.
  ///
  /// **Every one of them**, because one of the marks is two: the WSL's is Tux
  /// and a Windows badge after him, and a comparison that read the first path
  /// alone would call it the plain Linux mark — see `osIcon` in
  /// `src/devices.ts`.
  function drawnAs(icon: IconDefinition): (string | null)[] {
    return [icon.icon[4]].flat().filter((path) => typeof path === "string");
  }

  /// The same, read off a mark the page actually drew.
  function pathsOf(mark: Element): (string | null)[] {
    return [...mark.querySelectorAll("path")].map((path) =>
      path.getAttribute("d"),
    );
  }

  /// The one tab the strip holds where nothing is linked, and its body whole:
  /// the mark, the name, *this device* and the addresses a peer could reach it
  /// on.
  ///
  /// **One shape always**, which is what this says: a Verkstead that has never
  /// linked anything draws the strip too, because this pane is where linking is
  /// reached from.
  it("draws one tab where nothing is linked, holding this device", async () => {
    mountPane();

    expect(await drawn(1)).toEqual(["Linux workbench"]);
    expect(theShowing()).toBe("Linux workbench");

    expect(theMark("Linux")).toBeTruthy();
    expect(theBody().textContent).toContain("workbench");
    expect(within(theBody()).getByText("this device")).toBeTruthy();
    expect(
      within(theBody()).getByText("192.168.1.24, 10.0.0.7"),
    ).toBeTruthy();
  });

  /// And nothing to press on it. There is nothing yet to unlink this device
  /// from, and a device could not be unlinked from itself in any case — *this
  /// device* is what stands where a member's tab will carry the press.
  it("offers no Unlink", async () => {
    mountPane();

    await drawn(1);

    expect(screen.queryByText("Unlink")).toBeNull();
  });

  /// A device linked to this one is a tab beside it, labelled with the hostname
  /// and the mark for its OS — this device's first, then the members in the
  /// order the reading gives them, which is by the name each is shown under.
  ///
  /// The two `workbench` tabs are the case the whole of cluster mode was
  /// written for: a Windows machine and the WSL on it answer to the one
  /// hostname, and the mark is what tells the two tabs apart.
  it("draws a tab for every device linked to this one", async () => {
    mountPane(LINKED);

    expect(await drawn(3)).toEqual([
      "Linux workbench",
      "macOS laptop",
      "Linux (WSL) workbench",
    ]);
  });

  /// And each of them holds that device's whole reading, which is what its row
  /// held: the mark, the name and every address a peer could reach it on.
  it("holds each device's addresses on its own tab", async () => {
    mountPane(LINKED);

    await drawn(3);

    turnTo(1);
    expect(theShowing()).toBe("macOS laptop");
    expect(theMark("macOS")).toBeTruthy();
    expect(theBody().textContent).toContain("laptop");
    expect(
      within(theBody()).getByText("laptop.tailnet-name.ts.net, 100.64.0.2"),
    ).toBeTruthy();

    turnTo(2);
    expect(theShowing()).toBe("Linux (WSL) workbench");
    expect(theMark("Linux (WSL)")).toBeTruthy();
    expect(within(theBody()).getByText("172.29.0.14")).toBeTruthy();
  });

  /// And one tab is showing at a time, which is what a strip of them is for:
  /// pressing another turns to it and takes the one before it down.
  it("shows one tab at a time", async () => {
    mountPane(LINKED);

    await drawn(3);

    expect(theBody().textContent).toContain("this device");

    turnTo(1);
    expect(theBody().textContent).not.toContain("this device");
    expect(
      screen.queryByText("192.168.1.24, 10.0.0.7"),
      "this device's addresses go with its tab",
    ).toBeNull();
  });

  /// Every tab says the release its device runs, under the name — this
  /// device's own, a member a release behind its own, and a member from before
  /// the release was said nothing at all.
  it("draws the release each device runs under its name", async () => {
    mountPane(LINKED);

    await drawn(3);

    expect(theBody().textContent).toContain("Verkstead 0.2.2");

    turnTo(1);
    expect(theBody().textContent).toContain("Verkstead 0.2.0");

    turnTo(2);
    expect(
      theBody().textContent,
      "a member that said no release has no version line, rather than a guess",
    ).not.toContain("Verkstead");
  });

  /// A member on another release than this device draws its number in a colour
  /// of its own and says nothing beside it; one on the same release is drawn
  /// plainly.
  it("colours a release that differs from this device's, with no word", async () => {
    const laptop = LINKED.members[0]!;
    mountPane({
      ...LINKED,
      members: [
        ...LINKED.members,
        {
          ...laptop,
          identity: {
            ...laptop.identity,
            device: "77665544332211009988aabbccddeeff",
            name: "desk",
            version: "0.2.2",
          },
        },
      ],
    });

    await drawn(4);

    turnTo(1);
    const behind = within(theBody()).getByText("Verkstead 0.2.0");
    expect(behind.classList).toContain(style.differs);
    expect(behind.textContent).toBe("Verkstead 0.2.0");
    expect(theBody().textContent).not.toContain("update available");

    turnTo(3);
    expect(
      within(theBody()).getByText("Verkstead 0.2.2").classList,
      "a member on this device's own release is drawn plainly",
    ).not.toContain(style.differs);

    turnTo(0);
    expect(
      within(theBody()).getByText("Verkstead 0.2.2").classList,
    ).not.toContain(style.differs);
  });

  /// And a device the server finds behind the latest stable release reads
  /// *update available* where *unreachable* stands — this device's own
  /// included — and one it does not, does not.
  it("tags every device behind the latest release", async () => {
    const [laptop, wsl] = LINKED.members;
    mountPane({
      ...LINKED,
      this_update_available: "0.3.0",
      members: [
        { ...laptop!, update_available: true },
        { ...wsl!, update_available: false },
      ],
    });

    await drawn(3);

    const tag = within(theBody()).getByText("update available");
    expect(tag.classList).toContain(style.newer);

    turnTo(1);
    expect(within(theBody()).getByText("update available")).toBeTruthy();

    turnTo(2);
    expect(theBody().textContent).not.toContain("update available");
  });

  /// And this device's tab says how to update it by hand where its install
  /// can't update itself, with nothing to press: a NixOS host behind the
  /// release reads the nix line beside *update available*.
  it("says how to update a nix install by hand, with no press", async () => {
    mountPane({
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "Nix",
    });

    await drawn(3);

    expect(theBody().textContent).toContain("update available");
    expect(theBody().textContent).toContain(
      "Installed with nix. Update this device with nix flake update and nixos-rebuild switch.",
    );
    expect(theBody().querySelector("button")).toBeNull();
  });

  /// A dev checkout and a bare binary each say their own line.
  it("says how to update a checkout and a bare binary", async () => {
    mountPane({ ...LINKED, this_install: "Checkout" });

    await drawn(3);

    expect(theBody().textContent).toContain(
      "Built from a checkout. Update this device with git pull and cargo build.",
    );

    cleanup();
    mountPane({ ...LINKED, this_install: "Binary" });

    await drawn(3);

    expect(theBody().textContent).toContain(
      "Run from a downloaded binary.",
    );
  });

  /// And an install that updates itself has no by-hand line, and no member's
  /// tab has one either where the member said nothing of its install.
  it("says nothing by hand for an install that updates itself", async () => {
    for (const install of ["AppImage", "MacApp", "WindowsInstall"] as const) {
      mountPane({ ...LINKED, this_install: install });

      await drawn(3);

      expect(screen.queryByText(/Update this device/)).toBeNull();

      cleanup();
    }
  });

  /// A member's tab says how to update it by hand where its install can't
  /// update itself, naming the member, with no Update beside it — whether or
  /// not a newer release exists.
  it("says how to update a nix member by hand, naming it", async () => {
    const [laptop, wsl] = LINKED.members;
    mountPane({
      ...LINKED,
      members: [
        { ...laptop!, identity: { ...laptop!.identity, install: "Nix" } },
        {
          ...wsl!,
          identity: { ...wsl!.identity, install: "Checkout" },
          update_available: true,
        },
      ],
    });

    await drawn(3);

    turnTo(1);
    expect(theBody().textContent).toContain(
      "Installed with nix. Update laptop with nix flake update and nixos-rebuild switch.",
    );
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();

    turnTo(2);
    expect(theBody().textContent).toContain(
      "Built from a checkout. Update workbench with git pull and cargo build.",
    );
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();
  });

  /// A member from before the install kind was said can't be updated from
  /// here, and says so once a newer release exists for it — and nothing
  /// while it is on the release.
  it("says an older member can't be updated from here", async () => {
    const [laptop, wsl] = LINKED.members;
    mountPane({
      ...LINKED,
      members: [{ ...laptop!, update_available: true }, wsl!],
    });

    await drawn(3);

    turnTo(1);
    expect(theBody().textContent).toContain(
      "laptop is on a release that can't be updated from here. Update it on laptop.",
    );
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();

    turnTo(2);
    expect(
      theBody().textContent,
      "a member on the release says nothing about updating",
    ).not.toContain("can't be updated");
  });

  /// An Annex's tab says it follows its Keeper rather than how to update it,
  /// even where it says it was installed with nix and is behind the release.
  it("says an Annex follows its Keeper", async () => {
    const [laptop, annex] = KEEPING.members;
    mountPane({
      ...KEEPING,
      members: [
        laptop!,
        {
          ...annex!,
          identity: { ...annex!.identity, install: "Nix" },
          update_available: true,
        },
      ],
    });

    await drawn(3);

    turnTo(2);
    expect(theBody().textContent).toContain(
      "Kept on this device's release, so it's updated when this device is.",
    );
    expect(theBody().textContent).not.toContain("Installed with nix");
    expect(theBody().textContent).not.toContain("can't be updated from here");
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();

    cleanup();
    mountPane(BESIDE_AN_ANNEX);

    await drawn(3);
    turnTo(2);

    expect(theBody().textContent).toContain(
      "Kept on laptop's release, so it's updated when laptop is.",
    );
  });

  /// An install that updates itself, behind the release, has Update on its
  /// tab; the press asks first, and Update on the card reads *updating…* in
  /// place of *update available*, taking the button away while it goes.
  it("offers Update on a desktop install behind the release", async () => {
    const behind: DevicesView = {
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
    };
    const fetching = stubbing(
      theDevice(behind),
      theHeard(),
      whenever(
        "/api/ui/devices/this/update",
        json({ ...behind, this_updating: { percent: null } }),
        "POST",
      ),
    );
    mountingThePane();

    const press = await screen.findByRole("button", { name: "Update" });
    expect(press.closest(`div.${style.device}`)).toBe(theBody());

    fireEvent.click(press);

    await waitFor(() => expect(screen.getByText("Update workbench?")).toBeTruthy());
    expect(askedFor(fetching, "/api/ui/devices/this/update")).toBe(0);

    fireEvent.click(updateOnTheCard());

    await waitFor(() => expect(screen.getByText("updating…")).toBeTruthy());
    expect(theBody().textContent).not.toContain("update available");
    expect(screen.queryByRole("button", { name: "Update" })).toBeNull();
    expect(
      fetching.mock.calls.some(
        ([path, init]) =>
          String(path) === "/api/ui/devices/this/update" && init?.method === "POST",
      ),
    ).toBe(true);
  });

  /// The card asks about this device by name, with the release it goes onto
  /// in its body — and with nothing running here, that alone.
  it("asks Update with the release and nothing else when nothing runs", async () => {
    mountPane({
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
      this_running: [],
    });

    fireEvent.click(await screen.findByRole("button", { name: "Update" }));

    const asked = await screen.findByText("Update workbench?");
    expect(asked.closest("dialog")!.textContent).toContain(
      "It restarts on Verkstead 0.3.0.",
    );
    expect(asked.closest("dialog")!.textContent).not.toContain("session");
  });

  /// With sessions running here, the card names each branch, counts the
  /// drafts, and says they will be stopped and resumed — and Update on it goes ahead regardless (ADR-0027).
  it("names the running sessions on the card, and updates anyway", async () => {
    const behind: DevicesView = {
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
      this_running: ["rate-limiting"],
      this_running_drafts: 2,
    };
    const fetching = stubbing(
      theDevice(behind),
      theHeard(),
      whenever(
        "/api/ui/devices/this/update",
        json({ ...behind, this_updating: { percent: null } }),
        "POST",
      ),
    );
    mountingThePane();

    fireEvent.click(await screen.findByRole("button", { name: "Update" }));

    const asked = await screen.findByText("Update workbench?");
    expect(asked.closest("dialog")!.textContent).toContain(
      "It restarts on Verkstead 0.3.0, and the sessions on rate-limiting and 2 drafts will be stopped and resumed.",
    );

    fireEvent.click(updateOnTheCard());

    await waitFor(() => expect(screen.getByText("updating…")).toBeTruthy());
    expect(askedFor(fetching, "/api/ui/devices/this/update")).toBe(1);
  });

  /// And Cancel leaves the device alone.
  it("updates nothing on Cancel", async () => {
    const fetching = stubbing(
      theDevice({ ...LINKED, this_update_available: "0.3.0", this_install: "AppImage" }),
      theHeard(),
    );
    mountingThePane();

    fireEvent.click(await screen.findByRole("button", { name: "Update" }));
    await screen.findByText("Update workbench?");

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() => expect(screen.queryByText("Update workbench?")).toBeNull());
    expect(askedFor(fetching, "/api/ui/devices/this/update")).toBe(0);
  });

  /// No Update on an install that is on the release, nor on a member's tab.
  it("offers no Update on a desktop install that is on the release", async () => {
    mountPane({
      ...LINKED,
      this_update_available: null,
      this_install: "AppImage",
      members: LINKED.members.map((member) => ({ ...member, update_available: true })),
    });

    await drawn(3);

    expect(screen.queryByRole("button", { name: "Update" })).toBeNull();

    turnTo(1);
    expect(screen.queryByRole("button", { name: "Update" })).toBeNull();
  });

  /// While it goes the tab reads how much is down, *restarting…* once the
  /// server stops answering, and the new release once the relaunched one
  /// answers — polled the whole way, with no Nudge to say so.
  it("reads updating, restarting, then the new release", async () => {
    let now: "updating" | "down" | "back" = "updating";
    const going: DevicesView = {
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
      this_updating: { percent: 42 },
    };
    const back: DevicesView = {
      ...LINKED,
      this: { ...LINKED.this, version: "0.3.0" },
      this_install: "AppImage",
    };

    stubbing(
      whenever("/api/ui/devices", () => {
        if (now === "down") return Promise.reject(new TypeError("Failed to fetch"));
        return json(now === "updating" ? going : back)();
      }),
      theHeard(),
    );
    mountingThePane();

    await waitFor(() => expect(screen.getByText("updating… 42%")).toBeTruthy());

    now = "down";
    await waitFor(() => expect(screen.getByText("restarting…")).toBeTruthy(), {
      timeout: 3_000,
    });
    expect(screen.queryByText(/couldn't be read/)).toBeNull();
    expect(theStrip(), "and the strip is drawn through the restart").toBeTruthy();

    now = "back";
    await waitFor(() => expect(screen.getByText("Verkstead 0.3.0")).toBeTruthy(), {
      timeout: 3_000,
    });
    expect(screen.queryByText("restarting…")).toBeNull();
    expect(screen.queryByText(/updating…/)).toBeNull();
  });

  /// A download that failed leaves *updating…* for the tab's trouble line,
  /// as the server said it, on the version it was on, with Update offered
  /// again — the next release, or the same one tried again.
  it("reads the trouble line once an Update failed", async () => {
    let now: "updating" | "failed" = "updating";
    const going: DevicesView = {
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
      this_updating: { percent: 60 },
    };
    const failed: DevicesView = {
      ...going,
      this_updating: null,
      this_update_trouble:
        "This device couldn't be updated: sha512 checksum mismatch, expected abc, got def.",
    };

    stubbing(
      whenever("/api/ui/devices", () => json(now === "updating" ? going : failed)()),
      theHeard(),
    );
    mountingThePane();

    await waitFor(() => expect(screen.getByText("updating… 60%")).toBeTruthy());

    now = "failed";
    const line = await screen.findByText(/couldn't be updated: sha512 checksum mismatch/, undefined, {
      timeout: 3_000,
    });
    expect(line.closest(`div.${style.device}`)).toBe(theBody());
    expect(theBody().textContent).not.toContain("updating…");
    expect(theBody().textContent).toContain("update available");
    expect(screen.getByRole("button", { name: "Update" })).toBeTruthy();
  });

  /// A desktop member behind the release, answering, as its tab is offered
  /// Update with two sessions running there.
  function aDesktopMember(): DevicesView {
    const [laptop, wsl] = LINKED.members;

    return {
      ...LINKED,
      members: [
        {
          ...laptop!,
          identity: { ...laptop!.identity, install: "AppImage" },
          update_available: true,
          update_release: "0.3.0",
          running: ["rate-limiting", "solid-viewer"],
        },
        wsl!,
      ],
    };
  }

  /// With `laptop`'s reading changed by `change`.
  function withTheLaptop(
    list: DevicesView,
    change: Partial<LinkedDevice>,
  ): DevicesView {
    return {
      ...list,
      members: list.members.map((member) =>
        member.identity.name === "laptop" ? { ...member, ...change } : member,
      ),
    };
  }

  /// A desktop member behind the release has Update on its own tab; the
  /// press asks *Update laptop?* naming the release and both sessions
  /// running there, and Update on the card tells it — the tab then reads
  /// *updating…*, and the percent once the member reports it, polled.
  it("offers Update on a desktop member's tab, asking by its name", async () => {
    const behind = aDesktopMember();
    let now: "asked" | "told" | "downloading" = "asked";
    const told = withTheLaptop(behind, { updating: { percent: null } });
    const downloading = withTheLaptop(behind, { updating: { percent: 40 } });
    const device = behind.members[0]!.identity.device;

    const fetching = stubbing(
      whenever("/api/ui/devices", () =>
        json(now === "asked" ? behind : now === "told" ? told : downloading)(),
      ),
      theHeard(),
      whenever(
        `/api/ui/devices/members/${device}/update`,
        () => {
          now = "told";
          return json(told)();
        },
        "POST",
      ),
    );
    mountingThePane(device);

    const press = await screen.findByRole("button", { name: "Update" });
    expect(theShowing()).toBe("macOS laptop");
    expect(press.closest(`div.${style.device}`)).toBe(theBody());

    fireEvent.click(press);

    const asked = await screen.findByText("Update laptop?");
    expect(asked.closest("dialog")!.textContent).toContain(
      "It restarts on Verkstead 0.3.0, and the sessions on rate-limiting and solid-viewer will be stopped and resumed.",
    );
    expect(askedFor(fetching, `/api/ui/devices/members/${device}/update`)).toBe(0);

    fireEvent.click(updateOnTheCard());

    await waitFor(() => expect(screen.getByText("updating…")).toBeTruthy());
    expect(theBody().textContent).not.toContain("update available");
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();
    expect(askedFor(fetching, `/api/ui/devices/members/${device}/update`)).toBe(1);

    now = "downloading";
    await waitFor(() => expect(screen.getByText("updating… 40%")).toBeTruthy(), {
      timeout: 3_000,
    });
  });

  /// Gone quiet, the member's tab reads *restarting…*, as the server that
  /// pressed says, and then its new release with no state word, polled.
  it("reads restarting on a member's tab, then its new release", async () => {
    const behind = aDesktopMember();
    const laptop = behind.members[0]!;
    let now: "restarting" | "back" = "restarting";
    const restarting = withTheLaptop(behind, {
      updating: { percent: 100 },
      restarting: true,
    });
    const back = withTheLaptop(behind, {
      identity: { ...laptop.identity, version: "0.3.0" },
      update_available: false,
      update_release: null,
    });

    stubbing(
      whenever("/api/ui/devices", () => json(now === "restarting" ? restarting : back)()),
      theHeard(),
    );
    mountingThePane(laptop.identity.device);

    const word = await screen.findByText("restarting…");
    expect(word.closest(`div.${style.device}`)).toBe(theBody());
    expect(theBody().textContent).not.toContain("updating…");
    expect(
      within(theBody()).queryByRole("button", { name: "Update" }),
    ).toBeNull();

    now = "back";
    await waitFor(() => expect(screen.queryByText("restarting…")).toBeNull(), {
      timeout: 3_000,
    });
    expect(theBody().textContent).toContain("0.3.0");
    expect(theBody().textContent).not.toContain("updating…");
  });

  /// And Cancel tells the member nothing.
  it("tells a member nothing on Cancel", async () => {
    const behind = aDesktopMember();
    const device = behind.members[0]!.identity.device;
    const fetching = stubbing(
      theDevice(behind),
      theHeard(),
    );
    mountingThePane(device);

    fireEvent.click(await screen.findByRole("button", { name: "Update" }));
    await screen.findByText("Update laptop?");

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() => expect(screen.queryByText("Update laptop?")).toBeNull());
    expect(askedFor(fetching, `/api/ui/devices/members/${device}/update`)).toBe(0);
  });

  /// No Update on a member that is unreachable, on the release, or already
  /// updating.
  it("offers no Update on a member that can't be told now", async () => {
    for (const change of [
      { reachable: false },
      { update_available: false, update_release: null },
      { updating: { percent: 10 } },
    ] satisfies Partial<LinkedDevice>[]) {
      const listed = withTheLaptop(aDesktopMember(), change);
      mountPane(listed, [], listed.members[0]!.identity.device);

      await drawn(3);

      expect(
        within(theBody()).queryByRole("button", { name: "Update" }),
        JSON.stringify(change),
      ).toBeNull();

      cleanup();
    }
  });

  /// The line a member's Update left — its failure in its own words, or that
  /// it was unreachable at the press — is drawn on its tab, with Update
  /// offered again.
  it("draws the line a member's Update left on its tab", async () => {
    for (const line of [
      "laptop couldn't be updated: sha512 checksum mismatch, expected abc, got def.",
      "laptop couldn't be reached, so it wasn't updated.",
    ]) {
      const listed = withTheLaptop(aDesktopMember(), { trouble: line });
      mountPane(listed, [], listed.members[0]!.identity.device);

      const drawnLine = await screen.findByText(line);
      expect(drawnLine.closest(`div.${style.device}`)).toBe(theBody());
      expect(theBody().textContent).not.toContain("updating…");
      expect(
        within(theBody()).getByRole("button", { name: "Update" }),
      ).toBeTruthy();

      cleanup();
    }
  });

  /// A refused press says why under the strip.
  it("says why a press of Update was refused", async () => {
    const behind: DevicesView = {
      ...LINKED,
      this_update_available: "0.3.0",
      this_install: "AppImage",
    };
    stubbing(
      theDevice(behind),
      theHeard(),
      whenever(
        "/api/ui/devices/this/update",
        json(
          { error: "This device wasn't started by the desktop app, so it can't update itself." },
          409,
        ),
        "POST",
      ),
    );
    mountingThePane();

    fireEvent.click(await screen.findByRole("button", { name: "Update" }));
    fireEvent.click(await waitFor(updateOnTheCard));

    await waitFor(() =>
      expect(screen.getByText(/so it can't update itself\./)).toBeTruthy(),
    );
  });

  /// And only one of them is this machine, whichever else is in the cluster.
  it("marks this device and no other", async () => {
    mountPane(LINKED);

    await drawn(3);

    expect(within(theBody()).getByText("this device")).toBeTruthy();

    turnTo(1);
    expect(theBody().textContent).not.toContain("this device");

    turnTo(2);
    expect(theBody().textContent).not.toContain("this device");
  });

  /// And a press on every member's tab and on no other: two members on the
  /// fixture, an Unlink apiece, with this device's own tab carrying none.
  it("offers an Unlink on every member's tab and on no other", async () => {
    mountPane(LINKED);

    await drawn(3);

    expect(
      screen.queryByText("Unlink"),
      "none on the tab that is this machine",
    ).toBeNull();

    for (const at of [1, 2]) {
      turnTo(at);
      expect(
        within(theBody()).getByRole("button", { name: "Unlink" }),
        `the member at ${at}`,
      ).toBeTruthy();
    }
  });

  /// A member the last dial found nothing at reads *unreachable*, and only that
  /// one does: the fixture's Mac is answering and its WSL is not.
  it("says which member is not answering", async () => {
    mountPane(LINKED);

    await drawn(3);

    turnTo(2);
    expect(
      theBody().textContent,
      "the word is on the tab of the member that is not answering, which is the \
one on the LAN",
    ).toContain("172.29.0.14");
    expect(within(theBody()).getByText("unreachable")).toBeTruthy();

    turnTo(1);
    expect(
      theBody().textContent,
      "and the member that is answering says nothing of the kind",
    ).not.toContain("unreachable");
  });

  /// And it is still the whole reading: the mark, the name, the addresses and
  /// the press, because none of them has stopped being true — a machine that is
  /// never coming back is most of what an Unlink is for, so the one device
  /// somebody needs the press on is the one it must not be missing from. And
  /// the body is dimmed whole, which is how the row said it.
  it("leaves everything on an unreachable member's tab", async () => {
    mountPane(LINKED);

    await drawn(3);
    turnTo(2);

    expect(theMark("Linux (WSL)")).toBeTruthy();
    expect(within(theBody()).getByText("172.29.0.14")).toBeTruthy();
    expect(theBody().classList).toContain(style.unreachable);

    const press = within(theBody()).getByRole("button", { name: "Unlink" });

    expect(
      (press as HTMLButtonElement).disabled,
      "and it works exactly as any other's",
    ).toBe(false);
  });

  /// An Annex on its Keeper reads *annex of this device* and offers no Unlink,
  /// and the ordinary member beside it is drawn as it always was.
  it("marks an Annex as this device's on its Keeper, with no Unlink", async () => {
    mountPane(KEEPING);

    await drawn(3);

    turnTo(2);
    expect(within(theBody()).getByText("annex of this device")).toBeTruthy();
    expect(theBody().textContent).toContain("workbench");
    expect(
      within(theBody()).queryByRole("button", { name: "Unlink" }),
      "no Unlink on an Annex",
    ).toBeNull();

    turnTo(1);
    expect(
      within(theBody()).getByRole("button", { name: "Unlink" }),
      "the ordinary member keeps its Unlink",
    ).toBeTruthy();
    expect(theBody().textContent).not.toContain("annex");
  });

  /// On its Keeper the Annex's tab reaches the Components pane by a link in its
  /// body — the settings page's to say, handed in. The row was pressed whole;
  /// a press on a tab is what turns to it, so the way through moved in here.
  it("reaches the Components pane from the Annex's tab on its Keeper", async () => {
    const components = vi.fn();
    theMachine(KEEPING);
    mountingThePane(null, components);

    await drawn(3);

    turnTo(2);
    const line = within(theBody()).getByText(/This annex is kept in/);
    expect(line.textContent).toBe("This annex is kept in Components.");

    fireEvent.click(within(theBody()).getByRole("button", { name: "Components" }));
    expect(components).toHaveBeenCalledOnce();

    turnTo(1);
    expect(
      within(theBody()).queryByRole("button", { name: "Components" }),
      "an ordinary member's tab reaches nothing",
    ).toBeNull();

    turnTo(0);
    expect(
      within(theBody()).queryByRole("button", { name: "Components" }),
      "nor does this device's own",
    ).toBeNull();
  });

  /// And on any other device the same tab carries no such link: Components is
  /// the Keeper's.
  it("gives the Annex's tab no Components link on another device", async () => {
    const components = vi.fn();
    theMachine(BESIDE_AN_ANNEX);
    mountingThePane(null, components);

    await drawn(3);
    turnTo(2);

    expect(within(theBody()).getByText("annex of laptop")).toBeTruthy();
    expect(
      within(theBody()).queryByRole("button", { name: "Components" }),
    ).toBeNull();
    expect(theBody().textContent).not.toContain("kept in");
    expect(components).not.toHaveBeenCalled();
  });

  /// An Annex whose box would not come up at this start carries why on its
  /// tab, which reads *unreachable* beside it.
  it("draws why an Annex would not come up on its tab", async () => {
    const why = "The annex didn't answer: its service is failed.";

    mountPane({
      ...KEEPING,
      members: KEEPING.members.map((member) =>
        member.identity.kept_by === null
          ? member
          : { ...member, reachable: false, trouble: why },
      ),
    });

    await drawn(3);

    turnTo(2);
    expect(theBody().textContent).toContain(why);
    expect(theBody().textContent).toContain("unreachable");

    turnTo(1);
    expect(theBody().textContent).not.toContain(why);
  });

  /// And one that has never been linked has no tab to carry it, so it is said
  /// on this device's own.
  it("draws why an Annex never linked would not come up on this device", async () => {
    const why = "The annex didn't answer: its service is failed.";

    mountPane({
      ...KEEPING,
      members: KEEPING.members.filter(
        (member) => member.identity.kept_by === null,
      ),
      annex_trouble: why,
    });

    await drawn(2);

    expect(theBody().textContent).toContain(why);

    turnTo(1);
    expect(theBody().textContent).not.toContain(why);
  });

  /// And on every other member, the mark names the Keeper by the name the
  /// cluster holds for it — and there is no Unlink on it there either.
  it("marks an Annex with its Keeper's name on another member", async () => {
    mountPane(BESIDE_AN_ANNEX);

    await drawn(3);

    turnTo(2);
    expect(within(theBody()).getByText("annex of laptop")).toBeTruthy();
    expect(
      within(theBody()).queryByRole("button", { name: "Unlink" }),
    ).toBeNull();

    turnTo(1);
    expect(
      within(theBody()).getByRole("button", { name: "Unlink" }),
      "the Keeper is an ordinary member here, Unlink and all",
    ).toBeTruthy();
  });

  /// On the Annex itself, its own tab says whose it is, and its Keeper's tab
  /// offers no Unlink — the Annex refuses that press — while an ordinary member
  /// keeps its own.
  it("marks the Annex's own tab and offers no Unlink on its Keeper", async () => {
    mountPane(KEPT);

    expect(await drawn(3)).toEqual([
      "Linux workbench",
      "Windows laptop",
      "macOS studio",
    ]);

    expect(
      theBody().textContent,
      "on this device's own tab",
    ).toContain("this device");
    expect(within(theBody()).getByText("annex of laptop")).toBeTruthy();

    turnTo(1);
    expect(
      within(theBody()).queryByRole("button", { name: "Unlink" }),
      "no Unlink on the Keeper",
    ).toBeNull();

    turnTo(2);
    expect(
      within(theBody()).getByRole("button", { name: "Unlink" }),
    ).toBeTruthy();
  });

  /// The case the whole of cluster mode was written for: a Windows machine and
  /// the WSL on it share a hostname, so the word and the mark are what tell the
  /// two tabs apart — and the mark is the WSL's own, *mainly the penguin* with
  /// a Windows badge in the corner, rather than the plain Linux one.
  it("draws a WSL with its own mark and Linux (WSL) beside it", async () => {
    mountPane(WSL);

    expect(await drawn(1)).toEqual(["Linux (WSL) workbench"]);

    const mark = theMark("Linux (WSL)");

    // Tux first, which is what says the box is a Linux, and a second path
    // after him, which is what says which Linux.
    expect(pathsOf(mark)[0]).toBe(drawnAs(faLinux)[0]);
    expect(pathsOf(mark).length).toBe(2);

    // And so not what a plain Linux wears. The two words were one mark until
    // an Annex needed telling from the Keeper it shares a hostname with, and
    // this is the assertion that says they are two.
    expect(pathsOf(mark)).not.toEqual(drawnAs(faLinux));
  });

  /// And the other two platforms wear their own marks, off the same word.
  it("draws a Mac and a Windows with their own marks", async () => {
    for (const [os, icon] of [
      ["macOS", faApple],
      ["Windows", faWindows],
    ] as const) {
      const { unmount } = mountPane({
        ...DEVICES,
        this: { ...DEVICES.this, os },
      });

      await drawn(1);

      expect(pathsOf(theMark(os)), os).toEqual(drawnAs(icon));

      unmount();
    }
  });

  /// **A kept link opens a tab**: the path's child segment is resolved against
  /// the members and this device, which is where that arithmetic belongs —
  /// `openings.ts` turns the path into an opening and whether this cluster
  /// holds a device under that id is a question only the reading can answer.
  it("opens the tab the path names", async () => {
    const wsl = LINKED.members[1]!.identity.device;
    mountPane(LINKED, [], wsl);

    await drawn(3);

    expect(theShowing()).toBe("Linux (WSL) workbench");
    expect(within(theBody()).getByText("172.29.0.14")).toBeTruthy();
  });

  /// And a segment naming no device of this cluster opens this device's tab,
  /// the URL left exactly as it was: a URL is a record of what was picked
  /// rather than a promise that it is still there, so nothing navigates to
  /// correct it.
  it("opens this device's tab where the path names no device", async () => {
    const show = vi.fn();
    theMachine(LINKED);
    mounting(() => (
      <DevicesPane
        back={vi.fn()}
        showing="99887766554433221100ffeeddccbbaa"
        show={show}
      />
    ));

    await drawn(3);

    expect(theShowing()).toBe("Linux workbench");
    expect(within(theBody()).getByText("this device")).toBeTruthy();
    expect(show, "and nothing navigates to put the path right").not.toHaveBeenCalled();
  });

  /// And a press on a tab is the navigation that changes which is showing,
  /// rather than a selection the pane keeps beside the path: there is one
  /// account of what is open on this page, which is the URL.
  it("turns to a tab by saying so rather than by holding it", async () => {
    const show = vi.fn();
    theMachine(LINKED);
    mounting(() => (
      <DevicesPane back={vi.fn()} showing={null} show={show} />
    ));

    await drawn(3);

    fireEvent.click(theTabs()[1]!);

    expect(show).toHaveBeenCalledWith(LINKED.members[0]!.identity.device);
    expect(
      theShowing(),
      "and nothing moves until the path says so",
    ).toBe("Linux workbench");
  });

  /// A device joining leaves the tabs already on the strip standing, and the
  /// focus ring with them.
  ///
  /// **Which is a thing about the drawing rather than about the reading**, and
  /// the one thing a test of a tab strip has to say: the strip draws the
  /// reading's own lists, so a device whose entry came back the same keeps its
  /// button. Drawn instead over a list built fresh on every read, every button
  /// would be torn down and built again whenever anything about the cluster
  /// moved — and whoever was tabbing along the strip, or reading a fingerprint
  /// off the tab beside the one they are on, would be put back at the top of
  /// the page for it.
  ///
  /// It is what the body under the strip is keyed for, one level down, and
  /// this is the same care one level up. Measured as the nodes themselves,
  /// because the nodes are the whole of what is in question: a tab found again
  /// by its label says nothing about whether it is the same tab.
  it("keeps the tabs already drawn when a device joins", async () => {
    const newcomer: LinkedDevice = {
      ...LINKED.members[0]!,
      identity: {
        ...LINKED.members[0]!.identity,
        device: "99998888777766665555444433332222",
        name: "newcomer",
        addresses: ["100.64.0.44:8423"],
      },
    };

    let taken = 0;
    const answers: DevicesView[] = [
      LINKED,
      { ...LINKED, members: [...LINKED.members, newcomer] },
    ];

    stubbing(
      whenever("/api/ui/devices", () =>
        json(answers[Math.min(taken++, answers.length - 1)]!)(),
      ),
      theHeard(),
    );
    streaming();

    const queries = new QueryClient({
      defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
    });

    render(() => (
      <QueryClientProvider client={queries}>
        <DevicesPane
          back={vi.fn()}
          showing={LINKED.members[0]!.identity.device}
          show={vi.fn()}
        />
      </QueryClientProvider>
    ));

    const listening = listenForNudges(queries);
    stream().opens();

    await drawn(3);

    const before = theTabs();
    const mine = before[1]!;

    mine.focus();
    expect(document.activeElement, "the tab is the focused thing").toBe(mine);

    stream().nudges({ kind: "devices" } satisfies Nudge);

    await waitFor(() => expect(screen.getByText("newcomer")).toBeTruthy());

    const after = theTabs();

    expect(after.length, "the newcomer's tab is on the strip").toBe(4);
    expect(
      before.filter((tab) => after.includes(tab)),
      "and every tab that was drawn before it is the same node still",
    ).toEqual(before);
    expect(
      document.activeElement,
      "so the focus ring is where whoever put it there left it",
    ).toBe(mine);

    listening();
  });

  /// It asks nothing of Tailscale at all, which is what the move out of that
  /// pane settled for good: the list stood on every state of the Remote Access
  /// pane because a device identity is not a tailnet's, and one that vanished
  /// on a machine with no Tailscale would have been a cluster feature that
  /// appeared to need one. In a pane of its own the question never arises, and
  /// this is what says so — the reading it makes, and the one it does not.
  it("asks nothing of Tailscale", async () => {
    const fetching = theMachine();
    mountingThePane();

    await waitFor(() => expect(screen.getByText("this device")).toBeTruthy());

    expect(askedFor(fetching, "/api/ui/devices")).toBeGreaterThan(0);
    expect(
      fetching.mock.calls.filter(([path]) => String(path) === "/api/ui/remote"),
    ).toEqual([]);
  });

  /// And what it says a device *is* comes out of its own answer rather than out
  /// of the settings query the rest of the page shares: a device is not
  /// configured, so there is nothing of its identity in either settings file to
  /// read.
  ///
  /// **Which is asked of a settings read that never answers.** A tab does draw
  /// that device's configuration under the identity now (ADR-0033) — see
  /// `configuration.test.tsx`, which is what that body is asked about — so the
  /// claim is no longer that no such read goes out. It is that the name, the
  /// mark and the addresses do not wait on one, which a read left hanging is
  /// what proves.
  it("reads the device rather than the settings", async () => {
    const fetching = stubbing(
      theDevice(),
      theHeard(),
      whenever("/api/ui/settings", hangs()),
    );
    mountingThePane();

    await waitFor(() => expect(screen.getByText("this device")).toBeTruthy());

    expect(askedFor(fetching, "/api/ui/devices")).toBeGreaterThan(0);
    expect(
      within(theStrip()).getByText(DEVICES.this.name),
      "the strip's label is the reading's too",
    ).toBeTruthy();
  });
});

describe("the discovered list", () => {
  /// The row of the device named, which is the `li` its name is drawn in: what a
  /// test about one row asks is what that row says, and the list beside it is
  /// somebody else's row.
  ///
  /// Every test here opens the card behind the ghost **+** first — see
  /// [`openLinking`] — the list being drawn there and nowhere else.
  function theRow(name: string): Element {
    const row = screen.getAllByText(name).at(0)?.closest("li");

    if (!row) {
      throw new Error(`no row for ${name}`);
    }

    return row;
  }

  /// A device heard of is a row: the mark for its OS, the name it advertised,
  /// where it was found and that the LAN is where — and a press that needs
  /// nothing typed.
  it("draws a row for every device it has heard of", async () => {
    mountPane(DEVICES, HEARD);
    await openLinking();

    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    const heard = theRow("laptop");

    expect(
      heard.textContent,
      "where it was found, with the port that device's listener landed on — which \
is the only thing that tells two Verksteads on one machine apart",
    ).toContain("192.168.1.31:8423, 10.0.0.31:8423");
    expect(heard.textContent, "and that the LAN is where").toContain("LAN");
    expect(
      heard.querySelector("button")?.textContent,
      "with one press to link it, and nothing to type",
    ).toBe("Add");

    // And the second, which is the case the whole of cluster mode was written
    // for: it answers to the same hostname this device does, and the mark beside
    // the name is what tells the two apart.
    expect(screen.getByRole("img", { name: "Linux (WSL)" })).toBeTruthy();
  });

  /// And the word beside the name says every way this device was found: *LAN*,
  /// *Tailscale*, and both where both halves found the one machine.
  ///
  /// **One row rather than two**, because it is one machine: two rows offering to
  /// link it would be two presses about one device, and the row carries both
  /// addresses in the order an Add should try them — the LAN first, that being the
  /// shorter road.
  it("says every way a device was found, and draws one found twice once", async () => {
    mountPane(DEVICES, HEARD);
    await openLinking();

    await waitFor(() => expect(screen.getByText("kitchen-mini")).toBeTruthy());

    expect(
      theRow("kitchen-mini").textContent,
      "a device found on the tailnet alone reads Tailscale",
    ).toContain("Tailscale");
    expect(theRow("kitchen-mini").textContent).toContain("100.64.0.9:8423");

    // Named by its addresses rather than by its name, which this device shares:
    // the WSL answers to the same hostname, which is the case the whole of
    // cluster mode was written for.
    const both = theRow("172.29.0.14:9423, 100.64.0.14:8423");

    expect(
      both.textContent,
      "and one found both ways says both rather than whichever way was found first",
    ).toContain("LAN and Tailscale");
    expect(
      both.textContent,
      "with every place either half found it, the LAN's address first, that being \
the shorter road",
    ).toContain("172.29.0.14:9423, 100.64.0.14:8423");

    expect(
      screen.getAllByText("Add").filter((press) => press.closest("li")).length,
      "and one machine is one row: three devices found, three rows to press",
    ).toBe(3);
  });

  /// And a press apiece, on every discovered row and on none of the cluster's
  /// own: a member is linked already, and this device is not linked to itself.
  ///
  /// Counted among the rows rather than on the page, because the box below the
  /// list says Add as well — one press per row and one for the address somebody
  /// types, which is two ways of asking the same question.
  it("offers Add on every discovered row and on no other", async () => {
    mountPane(LINKED, HEARD);
    await openLinking();

    await waitFor(() =>
      expect(screen.getByText("192.168.1.31:8423, 10.0.0.31:8423")).toBeTruthy(),
    );

    expect(
      screen.getAllByText("Add").filter((press) => press.closest("li")).length,
      "one apiece for the three devices found; the members carry Unlink instead",
    ).toBe(3);
    expect(
      screen.queryByText("Unlink"),
      "and the cluster's own tabs are untouched by any of it — this device's \
is showing, and it carries none",
    ).toBeNull();
  });

  /// Nothing heard yet reads as a browse that has just started rather than as a
  /// network with nothing on it.
  ///
  /// **Which is what every first read of this list is.** The browse starts when
  /// the list is first asked for, so the answer the pane is drawn from is empty
  /// however many machines are out there — a line saying none was found would be
  /// wrong for the first second of every visit to this pane.
  it("says devices appear as they are found rather than that none was found", async () => {
    mountPane();
    await openLinking();

    await waitFor(() => expect(screen.getByText("Discovered")).toBeTruthy());

    expect(
      screen.getByText(/appear here as they're found/),
      "and the typed box below is what is left for the ones neither half reaches",
    ).toBeTruthy();
  });

  /// The whole of how a device arrives: a browse that has heard one machine, a
  /// Nudge down the stream, and the second row appearing with nothing reloaded.
  ///
  /// **Which is what a browse is rather than a way of testing one.** It finds
  /// things after the fact, so the answer the pane was drawn from is never the
  /// last word — and the row already on the page stays exactly where it was while
  /// the new one arrives beside it.
  ///
  /// **And the cluster's own rows are not re-read for it**, which is why the two
  /// lists are two readings: a browse hears something every few seconds, and a
  /// membership re-read each time would be the rows the human is looking at
  /// replaced by whatever the LAN happened to say.
  it("draws a device the browse found without re-reading the cluster", async () => {
    const fetching = theMachine(DEVICES, thenHeard([HEARD[1]!], HEARD));
    streaming();

    const queries = new QueryClient({
      defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
    });

    render(() => (
      <QueryClientProvider client={queries}>
        <DevicesPane back={vi.fn()} showing={null} show={vi.fn()} />
      </QueryClientProvider>
    ));

    const listening = listenForNudges(queries);
    stream().opens();

    await openLinking();

    // The one device this browse had heard when the card was opened, and the read
    // of the membership beside it.
    await waitFor(() =>
      expect(screen.getByText("100.64.0.9:8423")).toBeTruthy(),
    );

    const read = askedFor(fetching, "/api/ui/devices");

    stream().nudges({ kind: "discovered" } satisfies Nudge);

    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    expect(
      screen.getByText("100.64.0.9:8423"),
      "and the row that was already drawn is still the same row",
    ).toBeTruthy();
    expect(
      askedFor(fetching, "/api/ui/devices"),
      "while the membership is not read again: nothing about the cluster changed, \
and the rows drawn of it are not the browse's to move",
    ).toBe(read);

    listening();
  });

  /// The open card keeps asking for the list, which is what keeps the server
  /// browsing at all.
  ///
  /// **Not a poll for the rows** — those arrive on a `discovered` Nudge, and the
  /// test above is that. What this asking is for is the server's own browse: it is
  /// held open by the list being read and dropped once nothing has read it for
  /// five minutes, and a browse that has heard nothing new announces nothing. So a
  /// pane sitting open on a quiet LAN would go a whole spell without a read and the
  /// server would stop browsing underneath it — and the second machine, started
  /// after that, would never be heard at all.
  ///
  /// **And it asks for that list alone.** The membership is not re-read for it:
  /// nothing about the cluster is in question, and the whole reason the two are
  /// two readings is that one of them moves while somebody watches the other.
  describe("while the card sits open", () => {
    beforeEach(() => {
      vi.useFakeTimers();
    });

    afterEach(() => {
      vi.useRealTimers();
    });

    it("keeps saying it is still looking, and asks for nothing else", async () => {
      const fetching = theMachine(DEVICES, HEARD);
      mountingThePane();
      await openLinking();

      await waitFor(() =>
        expect(askedFor(fetching, "/api/ui/devices/discovered")).toBe(1),
      );

      const cluster = askedFor(fetching, "/api/ui/devices");

      // Well inside the five minutes the server holds a browse for, so that a
      // pane nobody has touched is one the server is still browsing for.
      await vi.advanceTimersByTimeAsync(3 * 60 * 1000);

      expect(
        askedFor(fetching, "/api/ui/devices/discovered"),
        "the list is asked for again while nothing at all has happened, which is \
what holds the browse open",
      ).toBeGreaterThan(1);

      expect(
        askedFor(fetching, "/api/ui/devices"),
        "and the cluster's own rows are left exactly as they were: this says \
somebody is looking and asks nothing about the membership",
      ).toBe(cluster);
    });
  });

  /// Where a press on a row goes: the device the row is about, and no address.
  const ADDING = `/api/ui/devices/discovered/${HEARD[0]!.device}/add`;

  /// The press on a row names the device and redraws the section out of the
  /// answer, so the pending row it left arrives with it.
  ///
  /// **The device rather than an address**, because the row holds a list of them
  /// and the server works down it in the order it found them: a page that sent
  /// one of them would be choosing which address is the live one.
  it("presses Add on the row by naming the device, and redraws on the answer", async () => {
    const fetching = stubbing(
      theDevice(),
      theHeard(HEARD),
      whenever(ADDING, json(WAITING), "POST"),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    fireEvent.click(theRow("laptop").querySelector("button")!);

    await waitFor(() =>
      expect(
        screen.getByText("Waiting for confirmation on laptop."),
      ).toBeTruthy(),
    );

    const pressed = fetching.mock.calls.find(
      ([path, init]) => String(path) === ADDING && init?.method === "POST",
    );

    expect(pressed, `a press on the row posts to ${ADDING}`).toBeTruthy();
    expect(
      JSON.parse(String(pressed?.[1]?.body)),
      "with nothing said in the body: the device is in the path, and which of its \
addresses is dialled is the server's own",
    ).toEqual({});
  });

  /// And the list is read again for it, so the row the press was made on is gone
  /// when the card is next opened: a device a join is pending for is one the
  /// server leaves out.
  ///
  /// **Which is what makes one press one row.** The pending tab above is the
  /// answer to it, and a discovered row beside that would be a second thing to
  /// press about one device.
  it("re-reads the list after a press, so the row it was made on goes", async () => {
    stubbing(
      theDevice(),
      theHeard(thenHeard(HEARD, [HEARD[1]!, HEARD[2]!])),
      whenever(ADDING, json(WAITING), "POST"),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    fireEvent.click(theRow("laptop").querySelector("button")!);

    // The card goes with the press that went through, the tab it asked for being
    // what the pane turns to.
    await waitFor(() =>
      expect(screen.queryByRole("dialog")).toBeNull(),
    );

    const card = await openLinking();

    await waitFor(() =>
      expect(
        within(card).queryByText("laptop"),
        "the list is read afresh and the row the press was made on is not in it — \
the strip behind the card carries that device's waiting tab instead",
      ).toBeNull(),
    );

    expect(
      within(card).getByText("kitchen-mini"),
      "while the rows beside it are exactly where they were",
    ).toBeTruthy();
  });

  /// A press that did not get through says so in the words it came back in, which
  /// name the device: a row can be stale by the time somebody presses it.
  ///
  /// **And the list is read again for that too**, the row having been forgotten on
  /// the server: what the refusal is drawn beside is a list without it.
  it("says why a stale row could not be asked, and drops the row", async () => {
    stubbing(
      theDevice(),
      theHeard(thenHeard(HEARD, [HEARD[1]!, HEARD[2]!])),
      whenever(
        ADDING,
        json(
          { error: "laptop answered at none of the addresses it was found at" },
          502,
        ),
        "POST",
      ),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    fireEvent.click(theRow("laptop").querySelector("button")!);

    await waitFor(() =>
      expect(
        screen.getByText(/laptop answered at none of the addresses/),
      ).toBeTruthy(),
    );

    expect(
      screen.getByRole("dialog", { name: "Link another device" }),
      "and the card stays up, which is the only place the refusal has to be said in",
    ).toBeTruthy();

    await waitFor(() =>
      expect(
        screen.getAllByText("Add").filter((press) => press.closest("li")).length,
        "and the row it was pressed on is gone from the list, the server having \
forgotten it",
      ).toBe(2),
    );
  });
});

describe("adding a device", () => {
  /// The box and the press, which are the one thing on this card that is
  /// configured rather than read — on the card behind the ghost **+**, opened
  /// first where it is not open already.
  ///
  /// It stands open in there: the card is the thing that is hidden, and a
  /// dropdown inside it would be the same door asked twice.
  function theAddress(): HTMLInputElement {
    if (screen.queryByRole("dialog", { name: "Link another device" }) === null) {
      fireEvent.click(thePlus());
    }
    return screen.getByLabelText("Address") as HTMLInputElement;
  }

  /// Neither half of linking is on the pane until the **+** is pressed, and
  /// pressing it draws both on one card: the pane reads what the machine is, and
  /// linking another is what the ghost at the end of the strip is for.
  it("keeps both halves behind the +, and then draws them together", async () => {
    mountPane(DEVICES, HEARD);

    const plus = await waitFor(() => thePlus());

    expect(screen.queryByLabelText("Address")).toBeNull();
    expect(
      screen.queryByText("Discovered"),
      "and nothing draws what a browse heard outside the card either",
    ).toBeNull();

    fireEvent.click(plus);

    const card = screen.getByRole("dialog", { name: "Link another device" });

    expect(
      within(card).getByText("Discovered"),
      "both halves on the one card, which is the whole reason it exists",
    ).toBeTruthy();
    expect(within(card).getByLabelText("Address")).toBeTruthy();
  });

  /// The box stands whether or not the browse heard anything, which is what it
  /// is for: it covers the devices a browse cannot reach — a Windows machine
  /// and the WSL on it among them — so the Discovered list above it never
  /// stands in its place, full or empty.
  it("offers Add whether or not the browse heard anything", async () => {
    for (const [named, heard] of [
      ["a browse that heard nothing", []],
      ["a browse that heard three", HEARD],
    ] satisfies [string, DiscoveredDevice[]][]) {
      const { unmount } = mountPane(DEVICES, heard);
      await openLinking();

      expect(
        await waitFor(() => theAddress()),
        `with ${named}`,
      ).toBeTruthy();

      unmount();
    }
  });

  /// And it will not be pressed with nothing typed in it: an empty address is
  /// nowhere to knock.
  it("will not be pressed on an empty address", async () => {
    mountPane();

    await waitFor(() => thePlus());
    theAddress();
    const press = screen.getByText("Add") as HTMLButtonElement;

    expect(press.disabled).toBe(true);

    fireEvent.input(theAddress(), { target: { value: "192.168.1.31" } });

    expect(press.disabled).toBe(false);
  });

  /// A press sends the address as typed, and the section redraws out of the
  /// answer rather than out of a second read: the pending row the press left
  /// behind is in what came back.
  it("sends the address and redraws on what came back", async () => {
    const fetching = stubbing(
      theDevice(),
      theHeard(),
      whenever("/api/ui/devices/joins", json(WAITING), "POST"),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(theAddress()).toBeTruthy());

    fireEvent.input(theAddress(), {
      target: { value: "laptop.tailnet-name.ts.net" },
    });
    fireEvent.click(screen.getByText("Add"));

    await waitFor(() =>
      expect(
        screen.getByText("Waiting for confirmation on laptop."),
      ).toBeTruthy(),
    );

    const [, sent] = fetching.mock.calls.find(
      ([path, init]) =>
        String(path) === "/api/ui/devices/joins" && init?.method === "POST",
    )!;

    expect(JSON.parse(String(sent?.body))).toEqual({
      address: "laptop.tailnet-name.ts.net",
    });
  });

  /// And the card shuts on a press that went through, the tab it asked for being
  /// what the pane turns to — and opened again, the box is empty, so the next
  /// address is typed into an empty one rather than over the last.
  it("shuts on a press that went through, and opens again empty", async () => {
    stubbing(
      theDevice(),
      theHeard(),
      whenever("/api/ui/devices/joins", json(WAITING), "POST"),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(theAddress()).toBeTruthy());

    fireEvent.input(theAddress(), { target: { value: "192.168.1.31" } });
    fireEvent.click(screen.getByText("Add"));

    await waitFor(() => expect(screen.queryByLabelText("Address")).toBeNull());
    expect(
      screen.queryByRole("dialog"),
      "the card goes with it, the strip behind it carrying the tab now",
    ).toBeNull();

    expect(theAddress().value).toBe("");
  });

  /// A press that did not get through says what the far end said, in the far
  /// end's own words: a machine that is off, an address nobody is at and a
  /// Verkstead that would not have it are three different things to do
  /// something about.
  it("says what went wrong in the words it came back in", async () => {
    stubbing(
      theDevice(),
      theHeard(),
      whenever(
        "/api/ui/devices/joins",
        json({ error: "192.168.1.31 answered nothing" }, 502),
        "POST",
      ),
    );
    mountingThePane();
    await openLinking();

    await waitFor(() => expect(theAddress()).toBeTruthy());

    fireEvent.input(theAddress(), { target: { value: "192.168.1.31" } });
    fireEvent.click(screen.getByText("Add"));

    await waitFor(() =>
      expect(screen.getByText(/192\.168\.1\.31 answered nothing/)).toBeTruthy(),
    );

    expect(
      screen.getByRole("dialog", { name: "Link another device" }),
      "and the card stays up, that being the only place the refusal has to be \
said in",
    ).toBeTruthy();
  });
});

/// **A join waiting to be answered is a tab of its own**, after the members and
/// before the ghost **+**.
///
/// A tab rather than a row inside the **+** card, and that is the whole of why
/// it is drawn where it is: the fingerprint on it is compared by eye while
/// somebody walks to the other machine, and a row the card took away with it
/// would have gone at exactly that moment. Nothing has been agreed while such a
/// tab is drawn, so it is not a member and counts for nothing on the card.
describe("a join waiting to be confirmed", () => {
  /// The three joins the fixture is waiting on, in the order the reading gives
  /// them: one still inside its ten minutes, one whose ten minutes ran out, and
  /// one the far end came back and refused.
  const [LIVE, EXPIRED, REFUSED] = WAITING.pending;

  /// The pane with one join's tab showing, opened by the path the way a device's
  /// tab is: a join is named by its request, there being no Device Id for a
  /// machine nothing has been agreed with.
  async function showing(join = LIVE!) {
    mountPane(WAITING, [], join.request);

    await drawn(4);

    return theBody();
  }

  /// A join is a tab beside the devices, wearing the glass where a device's tab
  /// wears the mark for its OS — the one thing such a tab has to say being that
  /// it is waiting.
  it("stands on the strip after the members, wearing the glass", async () => {
    mountPane(WAITING);

    expect(await drawn(4)).toEqual([
      "Linux workbench",
      "waiting laptop",
      "waiting desk",
      "waiting studio",
    ]);

    expect(
      theShowing(),
      "and this device's is showing until the path says otherwise",
    ).toBe("Linux workbench");
  });

  /// And the tab says which device is being waited on and where this one
  /// knocked.
  it("says which device is being waited on", async () => {
    const body = await showing();

    expect(
      within(body).getByText("Waiting for confirmation on laptop."),
    ).toBeTruthy();
    expect(within(body).getByText("laptop.tailnet-name.ts.net")).toBeTruthy();
  });

  /// And it counts for nothing on the card: a request is not a membership until
  /// somebody at the far end presses, so a Verkstead waiting on three of them is
  /// still a Verkstead nothing is linked to.
  it("counts for nothing on the card", async () => {
    mountCard(WAITING);

    expect(await theLine()).toMatch(/^no devices linked/);
  });

  /// And it draws **this device's** fingerprint, which is the whole point of
  /// drawing one: the modal on the other machine shows the same string, and the
  /// pair exists for two people at two screens to compare by eye.
  it("draws this device's own fingerprint", async () => {
    const body = await showing();

    expect(
      within(body).getByText(WAITING.this.fingerprint),
      "on the tab that is waiting rather than on this device's own",
    ).toBeTruthy();
    expect(
      within(body).getByText("Cancel"),
      "with the press that takes the request back while it is still live",
    ).toBeTruthy();
  });

  /// A request whose ten minutes ran out says so rather than going on reading
  /// *waiting* for ever, and offers Dismiss where the live one offers Cancel.
  it("says when a request expired, and offers Dismiss", async () => {
    const body = await showing(EXPIRED!);

    expect(within(body).getByText("The request to desk expired.")).toBeTruthy();
    expect(within(body).getByText("Dismiss")).toBeTruthy();
    expect(within(body).queryByText("Cancel")).toBeNull();
  });

  /// And one the far end came back and refused says *that* rather than reading
  /// expired: a human said no, which is a different thing from nobody being
  /// there, and the tab is owed the difference.
  it("says when the far end refused, and offers Dismiss", async () => {
    const body = await showing(REFUSED!);

    expect(within(body).getByText("studio refused the request.")).toBeTruthy();
    expect(
      within(body).getByText("Dismiss"),
      "a refused tab is over, so it carries Dismiss rather than Cancel",
    ).toBeTruthy();
    expect(
      body.textContent,
      "and nobody is comparing a fingerprint on a request that is over",
    ).not.toContain(WAITING.this.fingerprint);
  });

  /// And a tab that is over is left standing rather than taken away: somebody
  /// pressed Add and is owed the answer.
  it("leaves a tab that is over on the strip", async () => {
    mountPane(WAITING);

    expect(await drawn(4)).toContain("waiting studio");
  });

  /// And Cancel takes it back, with the section redrawn out of the press's own
  /// answer — so the tab goes with it, and this device's is what is showing
  /// once the path names a tab the strip no longer holds.
  it("takes a request back on Cancel", async () => {
    const fetching = stubbing(
      theDevice(WAITING),
      theHeard(),
      whenever(
        `/api/ui/devices/joins/${LIVE!.request}/cancel`,
        json(DEVICES),
        "POST",
      ),
    );
    mountingThePane(LIVE!.request);

    await drawn(4);

    fireEvent.click(within(theBody()).getByText("Cancel"));

    await waitFor(() => expect(theLabels()).toEqual(["Linux workbench"]));

    expect(
      within(theBody()).getByText("this device"),
      "and the body falls back to this device's own, the tab the path names \
being gone",
    ).toBeTruthy();
    expect(
      askedFor(fetching, `/api/ui/devices/joins/${LIVE!.request}/cancel`),
    ).toBe(1);
  });
});

/// **The ghost +**, which is where linking is reached from: the one button on
/// the strip that is not a tab.
describe("the ghost + at the end of the strip", () => {
  /// It is there with nothing linked, which is the shape the strip always has:
  /// one tab and the **+**, so linking is reached from this pane on a device
  /// that has never linked.
  it("stands beside the one tab of a cluster of one", async () => {
    mountPane();

    expect(await drawn(1)).toEqual(["Linux workbench"]);
    expect(thePlus()).toBeTruthy();
  });

  /// And one card is what it opens, holding both halves of linking and nothing
  /// else: the list a browse fills and the box for an address somebody types.
  it("opens one card holding both halves of linking", async () => {
    mountPane(LINKED, HEARD);

    await drawn(3);
    const card = await openLinking();

    expect(within(card).getByText("Discovered")).toBeTruthy();
    expect(within(card).getByLabelText("Address")).toBeTruthy();
    expect(
      screen.getAllByRole("dialog").length,
      "one card rather than two",
    ).toBe(1);
  });

  /// And every way out of it leaves the cluster exactly as it was: nothing on
  /// the card acts until a press is made on one of its two halves.
  it("closes on Escape, leaving the strip as it was", async () => {
    mountPane(LINKED, HEARD);

    await drawn(3);
    await openLinking();

    fireEvent.keyDown(document, { key: "Escape" });

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    expect(theLabels(), "and the strip is untouched").toHaveLength(3);
    expect(theShowing()).toBe("Linux workbench");
  });

  /// **The browse runs while the card shows and is dropped when it closes.** The
  /// server starts browsing when the list is first read and drops a browse
  /// nothing has read for five minutes, so the read the card makes on opening
  /// starts a fresh one — and the asking that says somebody is still looking goes
  /// with the card, nothing being asked of the server while nobody is looking.
  describe("the browse it holds open", () => {
    beforeEach(() => {
      vi.useFakeTimers();
    });

    afterEach(() => {
      vi.useRealTimers();
    });

    it("asks nothing until the card opens, and nothing once it closes", async () => {
      const fetching = theMachine(DEVICES, HEARD);
      mountingThePane();

      await waitFor(() => expect(thePlus()).toBeTruthy());

      expect(
        askedFor(fetching, "/api/ui/devices/discovered"),
        "nothing is asked while nobody is looking at the answer",
      ).toBe(0);

      fireEvent.click(thePlus());

      await waitFor(() =>
        expect(askedFor(fetching, "/api/ui/devices/discovered")).toBe(1),
      );

      // Well inside the five minutes the server holds a browse for, so that a
      // card nobody has touched is one the server is still browsing for.
      await vi.advanceTimersByTimeAsync(3 * 60 * 1000);

      const held = askedFor(fetching, "/api/ui/devices/discovered");

      expect(
        held,
        "and the asking keeps the browse open while the card is up",
      ).toBeGreaterThan(1);

      fireEvent.keyDown(document, { key: "Escape" });

      await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
      await vi.advanceTimersByTimeAsync(3 * 60 * 1000);

      expect(
        askedFor(fetching, "/api/ui/devices/discovered"),
        "and the asking goes with the card, so the browse is dropped",
      ).toBe(held);
    });

  });

  /// And the read the card makes on opening again starts a fresh browse, rather
  /// than the card standing on what the last one heard: a browse the server
  /// dropped while nobody was looking is one nothing would restart.
  it("reads the list afresh each time it opens", async () => {
    const fetching = theMachine(DEVICES, HEARD);
    mountingThePane();

    await waitFor(() => expect(thePlus()).toBeTruthy());

    fireEvent.click(thePlus());
    await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());

    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    fireEvent.click(thePlus());

    await waitFor(() =>
      expect(askedFor(fetching, "/api/ui/devices/discovered")).toBe(2),
    );
  });

  /// And what either half's press leaves is a tab, out of the answer the press
  /// came back with rather than out of a second read — and the pane turns to it,
  /// that tab being the whole of what the press answered.
  it("leaves a pending tab out of the answer a press came back with", async () => {
    for (const [named, mounted] of [
      [
        "a press on a discovered row",
        async () => {
          stubbing(
            theDevice(),
            theHeard(HEARD),
            whenever(
              `/api/ui/devices/discovered/${HEARD[0]!.device}/add`,
              json(WAITING),
              "POST",
            ),
          );
          mountingThePane();
          await openLinking();

          await waitFor(() => expect(screen.getByText("laptop")).toBeTruthy());
          fireEvent.click(
            screen
              .getAllByText("laptop")
              .at(0)!
              .closest("li")!
              .querySelector("button")!,
          );
        },
      ],
      [
        "a press on the typed address",
        async () => {
          stubbing(
            theDevice(),
            theHeard(),
            whenever("/api/ui/devices/joins", json(WAITING), "POST"),
          );
          mountingThePane();
          await openLinking();

          const typed = await waitFor(() => screen.getByLabelText("Address"));
          fireEvent.input(typed, { target: { value: "laptop" } });
          fireEvent.click(screen.getByText("Add"));
        },
      ],
    ] satisfies [string, () => Promise<void>][]) {
      await mounted();

      expect(await drawn(4), `after ${named}`).toEqual([
        "Linux workbench",
        "waiting laptop",
        "waiting desk",
        "waiting studio",
      ]);

      expect(
        theShowing(),
        `and the pane turns to the tab ${named} left`,
      ).toBe("waiting laptop");
      expect(
        within(theBody()).getByText("Waiting for confirmation on laptop."),
      ).toBeTruthy();

      cleanup();
    }
  });
});

/// **Unlink**: a device taken out of the cluster for everybody, asked once
/// before it happens.
///
/// The second of the two departures this pane makes from *nothing is confirmed
/// twice* — Add is the first — and it departs for the reason Remove on a Repo
/// does: it cannot be taken back. So what is asked here is the asking as much
/// as the press: that nothing goes out until the card has been answered, that
/// the card names the device rather than saying *this one*, and that every way
/// out of it but the one button leaves the cluster alone.
describe("unlinking a device", () => {
  /// The member the fixture's presses are about: the Mac, which is the first
  /// of its two members and the one that is answering.
  const LAPTOP = LINKED.members[0]!.identity.device;

  /// What the section reads once that one has gone, which is what the press
  /// answers with — the reading the server made again, already a tab shorter.
  const AFTER: DevicesView = {
    ...LINKED,
    members: LINKED.members.slice(1),
  };

  /// The press on a tab asks rather than acts, and the card names the device it
  /// would take away: the tab it was pressed on is behind it, so a card
  /// reading *Unlink this device?* would be asking about whichever tab the
  /// human remembers pressing.
  it("asks before anything goes out, naming the device", async () => {
    const fetching = stubbing(
      theDevice(LINKED),
      theHeard(),
      whenever(`/api/ui/devices/members/${LAPTOP}/unlink`, json(AFTER), "POST"),
    );
    mountingThePane(LAPTOP);

    await drawn(3);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));

    await waitFor(() =>
      expect(screen.getByText("Unlink laptop?")).toBeTruthy(),
    );

    expect(
      askedFor(fetching, `/api/ui/devices/members/${LAPTOP}/unlink`),
      "and nothing has gone out while the card is up",
    ).toBe(0);
  });

  /// And the card says what the press really does, which is the one thing about
  /// it somebody could be wrong about: it is not this device's own half of a
  /// link being cut.
  it("says that the device leaves the cluster for everybody", async () => {
    mountPane(LINKED, [], LAPTOP);

    await drawn(3);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));

    const said = await waitFor(() =>
      screen.getByText(/leaves the cluster for every device/),
    );

    expect(said.textContent).toContain("told to forget the rest");
  });

  /// The press on the card is what acts, and the section is redrawn out of its
  /// own answer rather than out of a second request.
  it("unlinks the device the card named, and redraws the cluster", async () => {
    const fetching = stubbing(
      theDevice(LINKED),
      theHeard(),
      whenever(`/api/ui/devices/members/${LAPTOP}/unlink`, json(AFTER), "POST"),
    );
    mountingThePane(LAPTOP);

    await drawn(3);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));

    await waitFor(() =>
      expect(screen.getByText("Unlink laptop?")).toBeTruthy(),
    );

    fireEvent.click(
      screen.getAllByText("Unlink").find((press) => press.closest("dialog"))!,
    );

    // The tab goes with the membership, and the one that was showing having
    // gone, this device's is what the path now names no device of.
    await drawn(2);
    expect(screen.queryByText("laptop")).toBeNull();
    expect(theShowing()).toBe("Linux workbench");

    expect(askedFor(fetching, `/api/ui/devices/members/${LAPTOP}/unlink`)).toBe(
      1,
    );
  });

  /// And the way back leaves the cluster alone, which is the whole of what
  /// asking is for.
  it("leaves the cluster alone on Cancel", async () => {
    const fetching = stubbing(
      theDevice(LINKED),
      theHeard(),
      whenever(`/api/ui/devices/members/${LAPTOP}/unlink`, json(AFTER), "POST"),
    );
    mountingThePane(LAPTOP);

    await drawn(3);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));

    await waitFor(() =>
      expect(screen.getByText("Unlink laptop?")).toBeTruthy(),
    );

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() =>
      expect(screen.queryByText("Unlink laptop?")).toBeNull(),
    );

    expect(theLabels(), "the tab is where it was").toContain("macOS laptop");
    expect(askedFor(fetching, `/api/ui/devices/members/${LAPTOP}/unlink`)).toBe(
      0,
    );
  });

  /// And after the last member goes, the strip is this device's tab alone and
  /// the section reads as it did before anything was linked — which is the one
  /// shape this pane ever has.
  it("leaves this device alone on the strip once the last member goes", async () => {
    const last = LINKED.members[1]!.identity.device;

    const fetching = stubbing(
      theDevice({ ...LINKED, members: LINKED.members.slice(1) }),
      theHeard(),
      whenever(`/api/ui/devices/members/${last}/unlink`, json(DEVICES), "POST"),
    );
    mountingThePane(last);

    await drawn(2);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));
    fireEvent.click(
      await waitFor(() =>
        screen.getAllByText("Unlink").find((press) => press.closest("dialog"))!,
      ),
    );

    expect(await drawn(1)).toEqual(["Linux workbench"]);
    expect(screen.queryByText("unreachable")).toBeNull();

    expect(within(theBody()).getByText("this device")).toBeTruthy();
    expect(
      screen.queryByText("Unlink"),
      "and nothing left to press, which is the pane before anything was linked",
    ).toBeNull();
    expect(askedFor(fetching, `/api/ui/devices/members/${last}/unlink`)).toBe(
      1,
    );
  });

  /// A server that could not answer at all is said under the strip, in its own
  /// words: what the human can do about a workbench that is down is different
  /// from what they can do about anything else.
  it("says what went wrong where the press could not be made", async () => {
    stubbing(
      theDevice(LINKED),
      theHeard(),
      whenever(
        `/api/ui/devices/members/${LAPTOP}/unlink`,
        json(
          { error: "This server holds no device identity to answer for." },
          503,
        ),
        "POST",
      ),
    );
    mountingThePane(LAPTOP);

    await drawn(3);

    fireEvent.click(within(theBody()).getByRole("button", { name: "Unlink" }));
    fireEvent.click(
      await waitFor(() =>
        screen.getAllByText("Unlink").find((press) => press.closest("dialog"))!,
      ),
    );

    await waitFor(() =>
      expect(screen.getByText(/The device couldn't be unlinked/)).toBeTruthy(),
    );

    expect(theLabels(), "and the tab stays drawn").toContain("macOS laptop");
  });
});

describe("the devices card", () => {
  /// The tag after the count, which is the one thing on this page somebody
  /// would want to be told without opening the pane: a device of this cluster
  /// is behind the latest stable release. The cluster rather than this machine
  /// — a member two releases back is the tab nobody would have gone looking
  /// for — and nothing at all where every device is current.
  it("says update available where a device of the cluster is behind", async () => {
    for (const [named, listed, said] of [
      ["every device current", LINKED, false],
      [
        "this device behind",
        { ...LINKED, this_update_available: "0.3.0" },
        true,
      ],
      [
        "a member behind",
        {
          ...LINKED,
          members: [
            { ...LINKED.members[0]!, update_available: true },
            ...LINKED.members.slice(1),
          ],
        },
        true,
      ],
    ] satisfies [string, DevicesView, boolean][]) {
      const { unmount } = mountCard(listed);

      // In the one line rather than under it, so that the card reads as one
      // line about this cluster.
      expect(await theLine(), `the cluster with ${named}`).toBe(
        said ? "2 devices linked · update available" : "2 devices linked",
      );

      unmount();
    }
  });

  /// And the number is the devices linked to this one rather than the tabs the
  /// strip holds: this device is a tab and is not linked to itself, so a
  /// Verkstead that has never met another says none.
  it("counts the devices linked rather than the tabs drawn", async () => {
    mountCard();

    expect(await theLine()).toMatch(/^no devices linked/);
    expect(screen.queryByText(/1 device linked/)).toBeNull();
  });

  /// One is a device and more than one are devices.
  it("says one and says many", async () => {
    const { unmount } = mountCard({
      ...LINKED,
      members: LINKED.members.slice(0, 1),
    });

    expect(await theLine()).toMatch(/^1 device linked/);

    unmount();

    mountCard({
      ...LINKED,
      members: [...LINKED.members, ...LINKED.members, ...LINKED.members],
    });

    expect(await theLine()).toMatch(/^6 devices linked/);
  });

  /// And the number is the members the reading holds rather than a figure
  /// answered beside them: one membership, one answer about it, so the line
  /// cannot come to disagree with what the pane is showing.
  it("counts the members the reading holds", async () => {
    mountCard(LINKED);

    expect(await theLine()).toMatch(/^2 devices linked/);
  });

  /// And after the count, what **this device's own** configuration is waiting
  /// on. The Sandbox card said these and there is no Sandbox card: a warning
  /// the open tab alone shows is one nobody opens the tab to find, so the
  /// section that is now a tab says them where somebody scanning the settings
  /// meets them.
  ///
  /// The machine's own condition leads, it being about neither of the other two
  /// — what a session can do with what it builds, over what the caches and the
  /// binds hand it — and the whole line is in the warning colour.
  it("says what this device's configuration is waiting on, after the count", async () => {
    mountCard(
      LINKED,
      whenever("/api/ui/settings", json(guarded(WARNED, "Enforcing"))),
    );

    const status = await theStatus();

    expect(status.textContent).toBe(
      "2 devices linked · Smart App Control enforcing · No sccache · 2 binds unseen",
    );
    expect(status.classList).toContain(card.warn);
  });

  /// One bind in the singular, so the line reads as English — and evaluating
  /// named as itself, it being different news from enforcing.
  it("says one bind unseen in the singular, and words evaluating apart", async () => {
    mountCard(
      LINKED,
      whenever(
        "/api/ui/settings",
        json({
          ...guarded(WARNED, "Evaluation"),
          paths: { binds: WARNED.paths.binds.slice(0, 1) },
          languages: QUIET.languages,
        }),
      ),
    );

    expect(await theLine()).toBe(
      "2 devices linked · Smart App Control evaluating · 1 bind unseen",
    );
  });

  /// And a machine with nothing waiting on the human says the count and
  /// nothing else, in the quiet colour: there is nothing wrong with a sandbox
  /// that needs no extra directory, and a card that counted binds would be
  /// saying a thing nobody has to read.
  it("says nothing where this device's configuration is waiting on nothing", async () => {
    mountCard(LINKED);

    const status = await theStatus();

    expect(status.textContent).toBe("2 devices linked");
    expect(status.classList).not.toContain(card.warn);
  });

  /// And nothing of a member's, which is the price of the hop and what it buys:
  /// a sleeping laptop's unseen bind is not something this line could know
  /// without dialling every device in the cluster each time it was drawn, so a
  /// member's warnings are on that member's tab. The card asks no member
  /// anything at all.
  it("says nothing of a member's warnings, and asks no member", async () => {
    const member = LINKED.members[0]!.identity.device;
    const fetching = theMachine(
      LINKED,
      [],
      whenever(
        `/api/ui/members/${member}/settings`,
        json(guarded(WARNED, "Enforcing")),
      ),
    );
    mounting(() => <DevicesCard open={false} press={vi.fn()} />);

    expect(await theLine()).toBe("2 devices linked");
    expect(
      askedFor(fetching, `/api/ui/members/${member}/settings`),
      "the card makes no read the page was not making already",
    ).toBe(0);
    expect(askedFor(fetching, "/api/ui/settings")).toBeGreaterThan(0);
  });
});

/// Update on the card asking about this device's own, rather than on its tab.
function updateOnTheCard(): HTMLElement {
  const press = screen
    .getAllByRole("button", { name: "Update" })
    .find((button) => button.closest("dialog"));

  if (press === undefined) throw new Error("no card asking about Update is up");

  return press;
}

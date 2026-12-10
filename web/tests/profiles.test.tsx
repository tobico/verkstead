//! The Agent Profiles section of the settings page: the cards for the accounts a
//! session can be run under, and the pane that adds or rewrites one.
//!
//! The two halves are mounted apart, because that is what they are now: cards in
//! the middle pane carrying what a list is scanned for, and the form that
//! rewrites one in the details pane beside them. The page that puts the two
//! together — which path a card opens, and which card reads as open while a pane
//! stands — is `settings.test.tsx`'s, along with the arithmetic behind it.
//!
//! So this suite is in four parts: what is readable on the cards without opening
//! anything, what the pane does with a Profile that exists, what it does with
//! one that does not yet, and removing.
//!
//! `tests/fixtures/profiles.json` is a golden fixture like the workbench's:
//! `cargo test` renders the real endpoint and writes the file, so what these
//! assertions read is what the server actually said.
//!
//! Whether a pair is really there, and whether it is an account of the shape its
//! harness keeps, are the server's to decide — the tests over in `crates/server`
//! are what say so. This side's job is to send what was typed and say in words
//! what came back.
//!
//! And that the browse writes the same boxes the typing does. The fields are the
//! shared one — how the dropdown itself behaves is `browsing.test.tsx`'s, where
//! it is driven on its own — so what is asked here is what this form made of it:
//! the two per-field decisions these paths are the only ones to make, and a
//! browsed account saved exactly as a typed one.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type {
  DirectoryListing,
  HarnessEntry,
  ProfileAccount,
  ProfileEdit,
  ProfileEntry,
} from "../src/api/types";
import { DEFAULT_PROFILE } from "../src/agents";
import { harnessName, harnesses, knowHarnesses } from "../src/harnesses";
import { NOT_USABLE_AWAY } from "../src/broken";
import { offeredFor, prettify } from "../src/models";
// The four files a backend's brand mark is drawn out of, read as lobehub
// published them — so that naming a mark here and drawing it in `HarnessMark`
// are two independent statements about the same art.
import claudeMarkFile from "../../crates/server/src/harness/marks/claude-color.svg?raw";
import codexMarkFile from "../../plugins/codex/marks/codex.svg?raw";
import grokMarkFile from "../../crates/server/src/harness/marks/grok.svg?raw";
import opencodeMarkFile from "../../crates/server/src/harness/marks/opencode.svg?raw";
import antigravityMarkFile from "../../crates/server/src/harness/marks/antigravity.svg?raw";
import card from "../src/CardButton.module.css";
import button from "../src/IconButton.module.css";
import { ProfileList, ProfilePane } from "../src/profiles/ProfileList";
import styles from "../src/profiles/ProfileList.module.css";
import head from "../src/workbench/PaneHead.module.css";
import { drawn, nudged } from "./bench";
import {
  browse,
  held,
  leading,
  listingAt,
  rows as browsed,
  tap,
} from "./fields";
import { art, marked } from "./marking";
import { askedFor, json, serving, whenever } from "./serving";
import profiles from "./fixtures/profiles.json" with { type: "json" };
import shared from "./fixtures/profiles-shared.json" with { type: "json" };

const SAVED = profiles as ProfileEntry[];
const FABLE = SAVED[0]!;

/// The fixture's other account, which lists more than one model — a profile
/// says everything it can launch, and the card is where that is read.
const OPUS = SAVED[1]!;

/// And the same list answered by a device that is in a cluster: two bound
/// here, and one bound on a member alone.
const CLUSTER = shared as ProfileEntry[];

/// The one not bound here.
const MIRROR = CLUSTER[2]!;

afterEach(() => {
  vi.unstubAllGlobals();
});

/// No retries: a test that asked for a refusal should see it at once, rather
/// than after the three attempts a real page is right to make.
function client(): QueryClient {
  return new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
}

/// Whichever half of the section a test is about, over one query client: both
/// halves read the same list, so a test mounting the pair reads it once, exactly
/// as the page does.
function mounting(what: () => JSX.Element) {
  const queries = client();

  return {
    ...render(() => (
      <QueryClientProvider client={queries}>{what()}</QueryClientProvider>
    )),
    queries,
  };
}

/// The cards in the middle pane, and what pressing one of them asked for.
function mountCards(opening: string | null = null) {
  const open = vi.fn();
  const add = vi.fn();

  return {
    ...mounting(() => <ProfileList opening={opening} open={open} add={add} />),
    open,
    add,
  };
}

/// The form in the details pane, and what its two ways out asked for.
function mountPane(profile: string) {
  const back = vi.fn();
  const done = vi.fn();

  return {
    ...mounting(() => (
      <ProfilePane profile={profile} back={back} done={done} />
    )),
    back,
    done,
  };
}

/// The list as it stands, with whatever the pane's writes are answered by.
function theProfiles(...answers: Array<() => Promise<Response>>) {
  return serving(whenever("/api/ui/profiles", json(SAVED)), ...answers);
}

/// The body the pane put on the wire when it wrote to `path`.
function sent(fetching: ReturnType<typeof serving>, path: string): unknown {
  const written = fetching.mock.calls.find(
    ([asked, init]) => String(asked) === path && init?.method === "POST",
  );
  expect(written, `expected the page to have written to ${path}`).toBeTruthy();
  return JSON.parse(String(written![1]?.body));
}

/// The model ticks, which are every checkbox in a row of the models list — the
/// memory switch under the account is a checkbox too, and not one of them.
function picks(): HTMLElement[] {
  return [...screen.getAllByRole("checkbox")].filter((tick) =>
    tick.closest("li"),
  );
}

/// The memory switch, by the words beside it.
function memorySwitch(): HTMLInputElement {
  return screen.getByRole("checkbox", {
    name: "Enable agent memory",
  }) as HTMLInputElement;
}

/// Every model the form has a tick for, in the order they are drawn.
///
/// Each as its name and the id it stands for — the chip's title, which an id
/// the list does not know has none of.
function offered(): string[] {
  return picks().map((tick) => {
    const chip = tick.closest("label")!;
    return `${chip.textContent}${chip.title}`;
  });
}

/// And every one that is ticked, as the ids they would be saved as: the chip
/// reads the pretty name, so the id in its title is what it is read back by —
/// and for a model the list does not know, the name is the id already.
function ticked(): string[] {
  return picks()
    .filter((tick) => (tick as HTMLInputElement).checked)
    .map((tick) => {
      const chip = tick.closest("label")!;
      return chip.title || chip.textContent!;
    });
}

/// The agent picker: a segmented control, a radio per backend under one
/// legend.
function agents(): HTMLElement {
  return screen.getByRole("group", { name: "Agent" });
}

/// Its segments, in the order they are drawn.
function segments(): HTMLLabelElement[] {
  return [...agents().querySelectorAll("label")];
}

/// What each segment reads as.
function segmentNames(): string[] {
  return segments().map((segment) => segment.textContent ?? "");
}

/// The segment that is chosen, where one is.
function chosenSegment(): HTMLLabelElement | undefined {
  return segments().find(
    (segment) => segment.querySelector<HTMLInputElement>("input")!.checked,
  );
}

/// What the picker is showing: the chosen segment's words.
function showingAgent(): string {
  return chosenSegment()?.textContent ?? "";
}

/// Pick the segment that reads as `reading`.
function pickAgent(reading: string): void {
  fireEvent.click(screen.getByRole("radio", { name: reading }));
}

/// One profile's card, by the name on it.
function theCard(name: string): HTMLElement {
  return screen.getByText(name).closest(`.${styles.profile}`)!;
}

/// The marks a card wears after its name, each read aloud as the sentence it
/// stands for — the sentence itself being the pane's.
///
/// Off the card's own line alone: the lines under it, in a cluster, carry each
/// device's OS mark, which says nothing about the account.
function marks(card: HTMLElement): Array<{ label: string; red: boolean }> {
  const line = card.querySelector(`.${styles.line}`)!;

  return [...line.querySelectorAll('svg[role="img"]')].map((mark) => ({
    label: mark.getAttribute("aria-label")!,
    red: mark.classList.contains(styles.trouble!),
  }));
}

/// What a card is read by: the backend's own name, and the profile's name after
/// an em dash where it has one — "Claude Code · fable".
///
/// Composed here rather than imported from the page, so that naming the reading
/// and drawing it are two statements about the same words. A profile nobody
/// named is the backend alone: *Default* is the word for a blank where a name
/// has to be shown, and a card under the backend's own mark is not one of those
/// places.
function reads(profile: ProfileEntry): string {
  const harness = harnessName(profile.account.agent_type);

  return profile.name ? `${harness} · ${profile.name}` : harness;
}

/// Fill the form in, whichever profile it is about.
///
/// The pair an account is, where it is a Claude one — which every fixture here
/// is. The account is a union now, so reading a path off one is narrowing to
/// the type that keeps it, and a fixture of another type would be a different
/// test rather than the same one read past its discriminator.
function pair(account: ProfileAccount) {
  if (account.agent_type !== "Claude") {
    throw new Error(
      `this fixture should be a Claude account, not ${account.agent_type}`,
    );
  }

  return {
    claude_dir: account.paths.claude_dir ?? "",
    config_file: account.paths.config_file ?? "",
  };
}

/// And the same narrowing for the types whose whole account is one home, which
/// is every type after the first.
function home(account: ProfileAccount) {
  if (account.agent_type === "Claude") {
    throw new Error(
      `this fixture should be an account kept under one home, not ${account.agent_type}`,
    );
  }

  return { home: account.paths.home ?? "" };
}

/// A saved profile of the second type, built from the fixture rather than served
/// as one of its own: what a Codex account is, and what the server does with one,
/// is `crates/server`'s subject — what is read here is that the form draws and
/// sends that type's own shape.
const CODEX: ProfileEntry = {
  ...FABLE,
  id: "99999999-9999-4999-8999-999999999999",
  name: "work",
  account: {
    agent_type: "Codex",
    paths: { home: "/srv/accounts/work/.codex" },
  },
  models: ["gpt-5-codex"],
};

/// The account's fields are the ones its agent type has, which is a Claude
/// pair here — the form draws them off the type, and this fills in what it
/// drew. The picker is left where it opens, Claude being the type it opens on.
function fillIn(profile: ProfileEdit) {
  fireEvent.input(screen.getByLabelText(/^Name/), {
    target: { value: profile.name ?? "" },
  });
  for (const model of profile.models) {
    fireEvent.click(screen.getByLabelText(prettify(model)));
  }
  fireEvent.input(screen.getByLabelText(/Claude directory/), {
    target: { value: pair(profile.account).claude_dir },
  });
  fireEvent.input(screen.getByLabelText(/Config file/), {
    target: { value: pair(profile.account).config_file },
  });
}

const NEW: ProfileEdit = {
  name: "personal",
  models: ["claude-sonnet-5"],
  memory: true,
  account: {
    agent_type: "Claude",
    paths: {
      claude_dir: "/home/you/accounts/personal/.claude",
      config_file: "/home/you/accounts/personal/.claude.json",
    },
  },
};

/// And one of the second type, whose account is the one home that type keeps
/// everything under.
const NEW_CODEX: ProfileEdit = {
  name: "work",
  models: ["gpt-5-codex"],
  memory: true,
  account: {
    agent_type: "Codex",
    paths: { home: "/home/you/accounts/work/.codex" },
  },
};

/// And one of the third, which keeps its account the same way under a directory
/// of its own.
const NEW_GROK: ProfileEdit = {
  name: "xai",
  models: ["grok-4.6"],
  memory: true,
  account: {
    agent_type: "Grok",
    paths: { home: "/home/you/accounts/xai/.grok" },
  },
};

/// And one of the fourth, whose one home is the directory opencode reads its
/// XDG paths inside rather than a dot-directory of its own.
const NEW_OPENCODE: ProfileEdit = {
  name: "zen",
  models: ["opencode/big-pickle"],
  memory: true,
  account: {
    agent_type: "OpenCode",
    paths: { home: "/home/you/accounts/zen/opencode" },
  },
};

/// And one of the fifth, whose one home is the `~/.gemini` agy keeps its own
/// directory inside.
const NEW_AGY: ProfileEdit = {
  name: "gemini",
  models: ["gemini-pro"],
  memory: true,
  account: {
    agent_type: "Agy",
    paths: { home: "/home/you/accounts/gemini/.gemini" },
  },
};

describe("the cards", () => {
  it("lists what the server gave it, in that order", async () => {
    const fetching = theProfiles();
    const { container } = mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(fetching).toHaveBeenCalledWith(
      "/api/ui/profiles",
      expect.anything(),
    );
    expect(
      [
        ...container.querySelectorAll(`.${styles.profile} .${styles.title}`),
      ].map((name) => name.textContent),
    ).toEqual(SAVED.map(reads));
  });

  /// Under the backend's own mark, the way every picker row draws the same
  /// pair: a list of accounts is sorted by backend, and the shape is what a
  /// reader finds one by before any of the words.
  it("draws each card under its backend's brand mark", async () => {
    serving(whenever("/api/ui/profiles", json([FABLE, CODEX])));
    mountCards();

    await waitFor(() => screen.getByText(reads(CODEX)));

    expect(marked(theCard(reads(FABLE)))).toBe(art(claudeMarkFile));
    expect(marked(theCard(reads(CODEX)))).toBe(art(codexMarkFile));
  });

  /// The models came off the card and into the pane. A profile carries every
  /// model its account can launch — the list is the whole of what it says it can
  /// run, so a card could not draw one of them without picking — and a line of
  /// ids under every row is what a list is scrolled past rather than scanned.
  /// The memory switch is the pane's: a card says which account it is, and
  /// whether that account's memory is shared is read when it is opened.
  it("keeps the memory switch off the card", async () => {
    theProfiles();
    const { container } = mountCards();

    await waitFor(() => screen.getByText(reads(OPUS)));

    expect(container.querySelector("input[type=checkbox]")).toBeNull();
  });

  it("keeps the models off the card", async () => {
    theProfiles();
    mountCards();

    await waitFor(() => screen.getByText(reads(OPUS)));

    expect(OPUS.models.length).toBeGreaterThan(1);
    const face = theCard(reads(OPUS));
    for (const model of OPUS.models) {
      expect(face.textContent).not.toContain(model);
      expect(face.textContent).not.toContain(prettify(model));
    }
  });

  /// The mounted paths came off the card and into the pane, which has the room
  /// for them: a list is scanned before it is read, and two absolute paths a
  /// card deep are neither. The agent type is on the card as the mark and the
  /// backend's own name rather than as the word the record is written in.
  ///
  /// On a Verkstead in no cluster, which this fixture is: in one, the line per
  /// device says where each is bound — see below.
  it("keeps the paths off the card", async () => {
    theProfiles();
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    const face = theCard(reads(FABLE));
    expect(face.textContent).not.toContain(pair(FABLE.account).claude_dir);
    expect(face.textContent).not.toContain(pair(FABLE.account).config_file);
  });

  /// It is a card like every other card in the app: pressed to open the pane
  /// beside it, and drawn as the open one while that pane is what is being read.
  /// An `article` rather than a button, because it holds a paragraph.
  it("opens the pane when it is pressed", async () => {
    theProfiles();
    const { open } = mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    const face = theCard(reads(FABLE));
    expect(face.getAttribute("role")).toBe("button");
    expect(face.getAttribute("aria-pressed")).toBe("false");
    expect(face.classList).not.toContain(card.open);

    fireEvent.click(face);
    expect(open).toHaveBeenCalledWith(FABLE.id);
  });

  it("reads as open while its own pane is, and no other card does", async () => {
    theProfiles();
    mountCards(FABLE.id);

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(theCard(reads(FABLE)).getAttribute("aria-pressed")).toBe("true");
    expect(theCard(reads(FABLE)).classList).toContain(card.open);
    expect(theCard(reads(OPUS)).classList).not.toContain(card.open);
  });

  /// The list is what stays in the pane. There is no form on it at all: adding
  /// one is a pane of its own now, and so is rewriting one.
  it("keeps no form beside the cards", async () => {
    theProfiles();
    const { container } = mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(container.querySelector("form")).toBeNull();
    expect(container.querySelector("dialog")).toBeNull();
    expect(screen.queryByLabelText("Name")).toBeNull();
  });

  it("says so plainly when nothing is saved yet", async () => {
    serving(whenever("/api/ui/profiles", json([])));
    mountCards();

    await waitFor(() => screen.getByText(/No agent profiles are saved yet\./));
  });

  /// A profile may go unnamed — a name tells two accounts of one agent apart,
  /// and the wizard's accounts step saves one nobody has typed a word for. It
  /// reads as the backend alone here: the mark and the harness's name have
  /// already said the whole of what the account is, so there is no blank for
  /// *Default* to fill and no dash with nothing after it.
  it("reads a profile nobody named as its backend alone", async () => {
    const unnamed = { ...FABLE, name: null };
    serving(whenever("/api/ui/profiles", json([unnamed])));
    const { container } = mountCards();

    await waitFor(() =>
      screen.getByText(harnessName(FABLE.account.agent_type)),
    );

    const title = container.querySelector(
      `.${styles.profile} .${styles.title}`,
    )!;
    expect(title.textContent).toBe(reads(unnamed));
    expect(title.textContent).not.toContain(DEFAULT_PROFILE);
    expect(title.textContent).not.toContain("—");
    expect(marked(title)).toBe(art(claudeMarkFile));
  });
});

/// A profile bound on a member alone is listed with the rest (ADR-0028): one
/// list, with no machine drawn on any card, a profile being the cluster's.
///
/// `tests/fixtures/profiles-shared.json` is that list as the server really
/// answers it — two bound here and one bound on a member alone.
describe("a member's accounts", () => {
  it("says no machine on any card's own line", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    // The reading and nothing after it: no machine, and no login to offer on
    // an account this device runs from a copy of.
    const line = theCard(reads(MIRROR)).querySelector(`.${styles.line}`)!;
    expect(line.textContent).toBe(reads(MIRROR));
  });

  /// And nothing is wrong with it: the paths on the row are another machine's
  /// and are judged against nothing here — what a session on this device is
  /// given is the account fetched from a device it is bound on, before the
  /// launch.
  it("says no trouble about one, its account being fetched before a launch", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    expect(MIRROR.broken).toBe(null);
    expect(marks(theCard(reads(MIRROR)))).toEqual([]);
  });

  /// And the pane over one of them is the same form, which saves here: the
  /// save is a write of the one record. Said over the form because the paths
  /// under it are another device's, which the save leaves alone.
  it("says in the pane that a save over one leaves its paths alone", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountPane(MIRROR.id);

    await waitFor(() => screen.getByLabelText("Name"));

    expect(document.body.textContent).toContain(
      "This profile isn't bound on this device.",
    );
  });

  /// And nothing at all over one bound here, which is every row where there
  /// is no cluster.
  it("says nothing of the sort over one bound here", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountPane(CLUSTER[0]!.id);

    await waitFor(() => screen.getByLabelText("Name"));

    expect(document.body.textContent).not.toContain("isn't bound");
  });

  /// And its agent and paths drawn read-only over one bound elsewhere: a save
  /// writes the record alone, so a field that took a change would be a change
  /// quietly dropped. Over one bound here both stay editable.
  it("draws the agent and paths read-only over one not bound here", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountPane(MIRROR.id);

    await waitFor(() => screen.getByLabelText("Name"));

    const radios = screen.getAllByRole("radio") as HTMLInputElement[];
    expect(radios.every((radio) => radio.disabled)).toBe(true);

    const paths = [
      ...document.querySelectorAll<HTMLInputElement>(
        "#profile-claude_dir, #profile-config_file, #profile-home",
      ),
    ];
    expect(paths.length).toBeGreaterThan(0);
    expect(paths.every((field) => field.readOnly)).toBe(true);
  });

  it("leaves them editable over one bound here", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountPane(CLUSTER[0]!.id);

    await waitFor(() => screen.getByLabelText("Name"));

    const radios = screen.getAllByRole("radio") as HTMLInputElement[];
    expect(radios.some((radio) => radio.disabled)).toBe(false);

    const paths = [
      ...document.querySelectorAll<HTMLInputElement>(
        "#profile-claude_dir, #profile-config_file, #profile-home",
      ),
    ];
    expect(paths.some((field) => field.readOnly)).toBe(false);
  });

  /// The save goes to the Profile's own endpoint on the device the browser
  /// opened, by its uuid, exactly as a save over one bound here does.
  it("saves one at its uuid", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(CLUSTER)),
      whenever(`/api/ui/profiles/${MIRROR.id}`, json("Saved"), "POST"),
    );
    const { done } = mountPane(MIRROR.id);

    await waitFor(() => screen.getByLabelText("Name"));

    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "weekend" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() => expect(done).toHaveBeenCalled());

    expect(sent(fetching, `/api/ui/profiles/${MIRROR.id}`)).toEqual({
      name: "weekend",
      account: MIRROR.account,
      models: MIRROR.models,
      memory: MIRROR.memory,
    });
  });

  /// And it can be set up on this device instead, by a press of its own: the
  /// paths open empty, being this machine's rather than the ones drawn above,
  /// and go to the bind rather than the save.
  it("sets one up on this device at the paths typed", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(CLUSTER)),
      whenever(`/api/ui/profiles/${MIRROR.id}/bind`, json("Saved"), "POST"),
    );
    mountPane(MIRROR.id);

    fireEvent.click(
      await screen.findByRole("button", { name: "Set up on this device" }),
    );

    const dir = document.querySelector<HTMLInputElement>("#bind-claude_dir")!;
    const config = document.querySelector<HTMLInputElement>(
      "#bind-config_file",
    )!;

    expect(dir.value).toBe("");
    expect(dir.readOnly).toBe(false);

    fireEvent.input(dir, { target: { value: "/home/you/.claude-work" } });
    fireEvent.input(config, {
      target: { value: "/home/you/.claude-work.json" },
    });
    fireEvent.click(
      screen.getByRole("button", { name: "Set up on this device" }),
    );

    await waitFor(() =>
      expect(sent(fetching, `/api/ui/profiles/${MIRROR.id}/bind`)).toEqual({
        agent_type: "Claude",
        paths: {
          claude_dir: "/home/you/.claude-work",
          config_file: "/home/you/.claude-work.json",
        },
      }),
    );
  });

  /// One bound here has nothing to set up.
  it("offers no set-up over one bound here", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountPane(CLUSTER[0]!.id);

    await waitFor(() => screen.getByLabelText("Name"));

    expect(
      screen.queryByRole("button", { name: "Set up on this device" }),
    ).toBeNull();
  });
});

/// Under the card's own line, in a cluster, a line per device: this one first,
/// then the members, each bound at the paths its binding holds or running from
/// a copy. The fixture is the server's own answer — see
/// `crates/server/tests/suite/replicated_profiles.rs` for the two devices drawing it.
describe("the card's line per device", () => {
  /// What each line under a card reads, in order.
  function lines(card: HTMLElement): string[] {
    return [...card.querySelectorAll(`.${styles.device}`)].map(
      (line) => line.textContent ?? "",
    );
  }

  it("says this device is bound at its paths and the member runs from a copy", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(CLUSTER[0]!)));

    const account = pair(CLUSTER[0]!.account);

    expect(lines(theCard(reads(CLUSTER[0]!)))).toEqual([
      `workbench this devicebound at ${account.claude_dir} and ${account.config_file}`,
      "laptopruns from a copy",
    ]);
  });

  it("says the same of one bound on the member alone, the other way round", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const account = pair(MIRROR.account);

    expect(lines(theCard(reads(MIRROR)))).toEqual([
      "workbench this deviceruns from a copy",
      `laptopbound at ${account.claude_dir} and ${account.config_file}`,
    ]);
  });

  /// Each under its machine's mark, read aloud as the OS word, the way the
  /// Devices section draws a device.
  it("draws each device under the mark of its OS", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const labels = [
      ...theCard(reads(MIRROR)).querySelectorAll(
        `.${styles.device} svg[role="img"]`,
      ),
    ].map((mark) => mark.getAttribute("aria-label"));

    expect(labels).toEqual(["Linux", "macOS"]);
  });

  /// A member that is not answering keeps its line, from the last binding of
  /// it this device holds, dimmed the way its Devices row is.
  it("dims the line of a member that is not answering", async () => {
    const away: ProfileEntry = {
      ...MIRROR,
      devices: MIRROR.devices.map((line) =>
        line.device.id === null
          ? line
          : { ...line, device: { ...line.device, reachable: false } },
      ),
    };
    serving(whenever("/api/ui/profiles", json([away])));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const drawn = theCard(reads(MIRROR)).querySelectorAll(`.${styles.device}`);

    expect(drawn[0]!.classList).not.toContain(styles.unreachable);
    expect(drawn[1]!.classList).toContain(styles.unreachable);
    expect(drawn[1]!.textContent).toContain("bound at");
  });

  /// And a Verkstead in no cluster draws its cards as before.
  it("draws no line at all in no cluster", async () => {
    theProfiles();
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(FABLE.devices).toEqual([]);
    expect(lines(theCard(reads(FABLE)))).toEqual([]);
  });
});

/// The three ways a profile bound elsewhere is not usable on this device, each
/// named on the row where the human is looking.
///
/// **Refused rather than hidden**: every one of them stays on the list and in
/// the pickers, because a row saying why it cannot be run is something to go
/// and put right and a row quietly missing is a human looking for a Profile
/// they know they saved. What the server decides is which of the two it is —
/// `crates/server/tests/suite/replicated_profiles.rs` is where that is asked — and
/// what is asked here is that the card says it.
describe("a member's account that cannot be run from here", () => {
  /// One mirror reading the way the server would answer it.
  const troubled = (broken: ProfileEntry["broken"]): ProfileEntry[] => [
    CLUSTER[0]!,
    { ...MIRROR, broken },
  ];

  it("says no device it is bound on with a login is answering", async () => {
    serving(whenever("/api/ui/profiles", json(troubled("NoBoundDevice"))));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    // Naming no device: what is missing is a source, any of them.
    const said =
      "No device it's bound on with a login is reachable, so no session here can run under it.";
    const card = theCard(reads(MIRROR));

    expect(marks(card)).toEqual([{ label: said, red: true }]);
    expect(card.textContent).not.toContain(said);
  });

  /// An OpenCode account needs no login to be copied, so what is missing is a
  /// device answering at all, and the sentence says that and no more.
  it("says no device it is bound on is answering, for OpenCode", async () => {
    const free: ProfileEntry = {
      ...MIRROR,
      account: { agent_type: "OpenCode", paths: { home: "/home/them" } },
      broken: "NoBoundDevice",
    };

    serving(whenever("/api/ui/profiles", json([CLUSTER[0]!, free])));
    mountCards();

    await waitFor(() => screen.getByText(reads(free)));

    const said =
      "No device it's bound on is reachable, so no session here can run under it.";

    expect(marks(theCard(reads(free)))).toEqual([{ label: said, red: true }]);
  });

  /// And a harness that is not on this machine reads in the onboarding probe's
  /// own word, carrying the sentence that step shows — one vocabulary for one
  /// fact, rather than a second invented here. See `src/broken.ts`.
  it("says a harness that is not here in the onboarding step's own words", async () => {
    serving(whenever("/api/ui/profiles", json(troubled("HarnessMissing"))));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const said = `${harnessName(MIRROR.account.agent_type)} isn't on this machine.`;
    const card = theCard(reads(MIRROR));

    expect(marks(card)).toEqual([{ label: said, red: true }]);
    expect(card.textContent).not.toContain(said);
  });

  /// And a harness that is there and is an older release than Verkstead runs
  /// says so beside it, pointing at the one place an install is updated — the
  /// opencode 1.x whose launch line, store and login all moved under the 2.x
  /// port. See `src/broken.ts`.
  it("says a harness too old to run a session on, and where to update it", async () => {
    serving(whenever("/api/ui/profiles", json(troubled("HarnessTooOld"))));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const said = `The ${harnessName(MIRROR.account.agent_type)} on this machine is an older release than Verkstead runs. Update it in setup.`;

    expect(marks(theCard(reads(MIRROR)))).toEqual([{ label: said, red: true }]);
  });

  /// And none of them takes the row off the list: two rows in, two rows drawn.
  it.each(["NoBoundDevice", "HarnessMissing", "HarnessTooOld"] as const)(
    "leaves a row reading %s on the list",
    async (broken) => {
      serving(whenever("/api/ui/profiles", json(troubled(broken))));
      mountCards();

      await waitFor(() => screen.getByText(reads(MIRROR)));

      expect(screen.getByText(reads(CLUSTER[0]!))).toBeTruthy();
    },
  );

  /// And the row on the device the account *is* on says the one thing that is
  /// true there: the Profile runs perfectly well here and cannot be lent out.
  /// Not broken — there is nothing wrong with a login in a Keychain — which is
  /// why it reads as a note rather than as a trouble.
  it("says on the home device that an account with no login cannot be used away", async () => {
    serving(
      whenever("/api/ui/profiles", json([{ ...CLUSTER[0]!, login: false }])),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(CLUSTER[0]!)));

    const card = theCard(reads(CLUSTER[0]!));

    // A grey mark rather than a red one, being information rather than a
    // refusal — and the card is not dimmed for it, the account running here.
    expect(marks(card)).toEqual([{ label: NOT_USABLE_AWAY, red: false }]);
    expect(card.textContent).not.toContain("has no login file");
    expect(card.classList).not.toContain(styles.dimmed);
  });

  /// And a home account with no login file that a press also found signed out
  /// wears the one mark, the red one: a refusal says more than a note, and the
  /// pane is where both are said.
  it("wears one mark, the red one, where both are true", async () => {
    serving(
      whenever(
        "/api/ui/profiles",
        json([{ ...FABLE, login: false, broken: "SignedOut" }]),
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(marks(theCard(reads(FABLE)))).toEqual([
      {
        label:
          "Its Claude Code account is signed out. Log in to run a session under it.",
        red: true,
      },
    ]);
  });

  /// And nothing at all where there is a login, which is every ordinary
  /// account: a row saying what is *not* wrong with it would be a line on every
  /// card in the section.
  it("says nothing of the sort about an account that is logged in", async () => {
    theProfiles();
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    expect(document.body.textContent).not.toContain("has no login file");
  });
});

describe("logging an account in", () => {
  const ADDRESS = "https://claude.com/cai/oauth/authorize?code=true&state=1";
  const LOGIN = `/api/ui/profiles/${FABLE.id}/login`;

  /// The saved profiles with the first of them holding no login yet, which is
  /// the account a card offers a login to — one logged in already says so
  /// instead.
  const SIGNED_OUT = [{ ...FABLE, login: false }, ...SAVED.slice(1)];

  /// What the server's finding of a sign-out reads as.
  const SIGNED_OUT_SAID =
    "Its Claude Code account is signed out. Log in to run a session under it.";

  /// What a uuid minted in the page looks like: a version-4 one.
  const MINTED =
    /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

  /// What a POST to `path` was sent with, the last time it was made.
  const sentTo = (fetching: ReturnType<typeof serving>, path: string) => {
    const calls = fetching.mock.calls.filter(
      ([asked, init]) => String(asked) === path && init?.method === "POST",
    );

    return JSON.parse(String(calls.at(-1)![1]!.body)) as unknown;
  };

  it("offers a login on a Claude account bound here with none", async () => {
    serving(
      whenever(
        "/api/ui/profiles",
        json([{ ...CLUSTER[0]!, login: false }, ...CLUSTER.slice(1)]),
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    expect(
      theCard(reads(CLUSTER[0]!)).querySelector("button")?.textContent,
    ).toBe("Log in");
  });

  /// One line, the way every section card on the page is: the reading at the
  /// near end, and where it is logged in at the far one.
  it("stands the reading and the login on one line", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const card = theCard(reads(CLUSTER[0]!));
    const line = card.querySelector(`.${styles.line}`)!;

    expect(line.querySelector(`.${styles.title}`)).not.toBeNull();
    expect(line.querySelector(`.${styles.loggedIn}`)).not.toBeNull();
  });

  /// And says so instead where it is logged in already: a press that would only
  /// log the same account in again is not one to offer, and *Logged in* is the
  /// fact the button stood in the place of.
  it("says an account here with a login is logged in, and offers none", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    const card = theCard(reads(CLUSTER[0]!));
    expect(CLUSTER[0]!.login).toBe(true);
    expect(card.querySelector("button")).toBeNull();
    expect(card.querySelector(`.${styles.loggedIn}`)?.textContent).toBe(
      "Logged in",
    );
  });

  /// A press found the account with no login: the card says so, and the
  /// Log in button beside it is the fix.
  it("says an account here that signed out, with the login beside it", async () => {
    serving(
      whenever("/api/ui/profiles", json([{ ...FABLE, broken: "SignedOut" }])),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    const card = theCard(reads(FABLE));

    expect(marks(card)).toEqual([{ label: SIGNED_OUT_SAID, red: true }]);
    expect(card.querySelector("button")?.textContent).toBe("Log in");
  });

  /// And the pane says it in full, with the same Log in beside it, opening the
  /// same login the card's does.
  it("says the sign-out in the pane, with a login beside it", async () => {
    serving(
      whenever("/api/ui/profiles", json([{ ...FABLE, broken: "SignedOut" }])),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Waiting", url: ADDRESS, refused: null })),
    );
    mountPane(FABLE.id);

    const said = await waitFor(() => screen.getByText(SIGNED_OUT_SAID));
    expect(said.querySelector(`svg.${styles.trouble}`)).not.toBeNull();

    const press = said.parentElement!.querySelector("button")!;
    expect(press.textContent).toBe("Log in");

    fireEvent.click(press);
    await waitFor(() => screen.getByText(ADDRESS));
  });

  /// An account bound elsewhere runs from a copy: its login is made on a
  /// machine it is bound on, and a login written into the copy is one the
  /// next fetch from there writes over.
  it("offers none on an account not bound here", async () => {
    serving(whenever("/api/ui/profiles", json(CLUSTER)));
    mountCards();

    await waitFor(() => screen.getByText(reads(MIRROR)));

    expect(theCard(reads(MIRROR)).querySelector("button")).toBeNull();
  });

  it("offers none on an account of another harness", async () => {
    const codex: ProfileEntry = {
      ...FABLE,
      id: "99999999-9999-4999-8999-999999999999",
      name: "codex",
      account: { agent_type: "Codex", paths: { home: "/home/me/.codex" } },
    };

    serving(whenever("/api/ui/profiles", json([codex])));
    mountCards();

    await waitFor(() => screen.getByText(reads(codex)));

    expect(theCard(reads(codex)).querySelector("button")).toBeNull();
  });

  it("offers one on an Antigravity CLI account, in its name", async () => {
    const agy: ProfileEntry = {
      ...FABLE,
      login: false,
      name: "gemini",
      account: { agent_type: "Agy", paths: { home: "/home/me/.gemini" } },
    };
    const GOOGLE = "https://accounts.google.com/o/oauth2/auth?state=1";

    serving(
      whenever("/api/ui/profiles", json([agy])),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Waiting", url: GOOGLE, refused: null })),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(agy)));
    fireEvent.click(theCard(reads(agy)).querySelector("button")!);

    await waitFor(() => screen.getByText(GOOGLE));
    screen.getByText(`Log in to Antigravity for ${reads(agy)}`);
  });

  it("shows the address the login printed and hands it the code", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Waiting", url: ADDRESS, refused: null })),
      whenever(`${LOGIN}/code`, json({ state: "Checking" }), "POST"),
    );
    const { open } = mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);

    // The press is the login's, not the card's: no pane opens under it.
    expect(open).not.toHaveBeenCalled();

    await waitFor(() => screen.getByText(ADDRESS));
    expect(screen.getByText(ADDRESS).closest("a")!.getAttribute("href")).toBe(
      ADDRESS,
    );

    const viewer = (sentTo(fetching, LOGIN) as { viewer: string }).viewer;
    expect(viewer).toBeTruthy();

    fireEvent.input(screen.getByLabelText("2. Paste the code here."), {
      target: { value: "the-code" },
    });
    fireEvent.click(screen.getByText("Log in", { selector: "form button" }));

    await waitFor(() => screen.getByText("Checking the code…"));
    expect(sentTo(fetching, `${LOGIN}/code`)).toEqual({ code: "the-code" });
  });

  /// And mints that name without `crypto.randomUUID`, which a browser gives
  /// only to a secure context. The workbench is plain HTTP — see `minted.ts` —
  /// so on the LAN address a phone reaches it at, the call is simply not
  /// there: reaching for it threw out of the press, and the card never drew at
  /// all. Which is the one modal that cannot be the one a phone can't open.
  it("opens the card where there is no secure context to mint in", async () => {
    // What an insecure context has in place of it: nothing. Shadowed on the
    // instance rather than deleted, `randomUUID` living on the prototype.
    Object.defineProperty(crypto, "randomUUID", {
      configurable: true,
      value: undefined,
    });

    try {
      const fetching = serving(
        whenever("/api/ui/profiles", json(SIGNED_OUT)),
        whenever(LOGIN, json({ state: "Starting" }), "POST"),
        whenever(
          LOGIN,
          json({ state: "Waiting", url: ADDRESS, refused: null }),
        ),
      );
      mountCards();

      await waitFor(() => screen.getByText(reads(FABLE)));
      fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);

      await waitFor(() => screen.getByText(ADDRESS));
      expect((sentTo(fetching, LOGIN) as { viewer: string }).viewer).toMatch(
        MINTED,
      );
    } finally {
      delete (crypto as Partial<Crypto>).randomUUID;
    }
  });

  it("says a refused code was not taken, over the fresh address", async () => {
    const FRESH =
      "https://claude.com/cai/oauth/authorize?code=true&state=fresh";
    const REFUSED = "Claude didn't accept that code.";
    let refused = false;

    serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, () =>
        json(
          refused
            ? { state: "Waiting", url: FRESH, refused: REFUSED }
            : { state: "Waiting", url: ADDRESS, refused: null },
        )(),
      ),
      whenever(
        `${LOGIN}/code`,
        () => {
          refused = true;
          return json({ state: "Checking" })();
        },
        "POST",
      ),
    );
    const { queries } = mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);
    await waitFor(() => screen.getByText(ADDRESS));
    expect(screen.queryByText(REFUSED)).toBeNull();

    fireEvent.input(screen.getByLabelText("2. Paste the code here."), {
      target: { value: "wrong#code" },
    });
    fireEvent.click(screen.getByText("Log in", { selector: "form button" }));
    await waitFor(() => screen.getByText("Checking the code…"));

    // The fresh login's address, as the Nudge its printing sent brings it.
    await nudged(queries);
    await waitFor(() => screen.getByText(FRESH));
    screen.getByText(REFUSED);
    expect(
      (screen.getByLabelText("2. Paste the code here.") as HTMLInputElement)
        .value,
    ).toBe("");
  });

  it("tells the server this device has stopped looking when it closes", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(
        LOGIN,
        json({ state: "Waiting", url: ADDRESS, refused: null }),
        "POST",
      ),
      whenever(LOGIN, json({ state: "Waiting", url: ADDRESS, refused: null })),
      whenever(
        `${LOGIN}/close`,
        () => Promise.resolve(new Response(null, { status: 204 })),
        "POST",
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);
    await waitFor(() => screen.getByText(ADDRESS));

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() => expect(askedFor(fetching, `${LOGIN}/close`)).toBe(1));
    expect(sentTo(fetching, `${LOGIN}/close`)).toEqual(sentTo(fetching, LOGIN));
    expect(screen.queryByText(ADDRESS)).toBeNull();
  });

  /// The one card in the app whose backdrop is dead. The code is fetched in
  /// another window, so the click that comes back to Verkstead to paste it
  /// lands there — and a close on it would kill the login one press before it
  /// finished. What the flag itself does is pinned in `modals.test.tsx`; this
  /// is that this card is the one that asks for it.
  it("holds the card through a press on the backdrop", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Waiting", url: ADDRESS, refused: null })),
      whenever(
        `${LOGIN}/close`,
        () => Promise.resolve(new Response(null, { status: 204 })),
        "POST",
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);
    await waitFor(() => screen.getByText(ADDRESS));

    fireEvent.click(screen.getByText(ADDRESS).closest("dialog")!);
    // Waited past the turn a close would have landed on, so that nothing
    // having happened is a fact rather than something not yet arrived.
    await new Promise((go) => setTimeout(go, 0));

    screen.getByText(ADDRESS);
    expect(askedFor(fetching, `${LOGIN}/close`)).toBe(0);
  });

  /// And the backdrop held, every state of the card owes the human a press of
  /// its own. *Starting* is what shows until the server has answered, and a
  /// login stuck there with no button would be a page with no way off it.
  it("offers a way out while the login is still starting", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Starting" })),
      whenever(
        `${LOGIN}/close`,
        () => Promise.resolve(new Response(null, { status: 204 })),
        "POST",
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);
    await waitFor(() => screen.getByText("Starting Claude…"));

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() => expect(askedFor(fetching, `${LOGIN}/close`)).toBe(1));
    expect(screen.queryByText("Starting Claude…")).toBeNull();
  });

  /// And that same state is where a login the server refused to start lands,
  /// there being nothing for the card to draw — so *Starting* is the one thing
  /// it must not say there. The refusal is the whole of the news, and the card
  /// claiming a start over the sentence saying it never happened leaves the
  /// human to work out which of the two is true.
  it("doesn't say a login is starting when the open was refused", async () => {
    const REFUSED_OPEN = "Claude Code isn't installed on this device.";

    serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ error: REFUSED_OPEN }, 500), "POST"),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);

    await waitFor(() => screen.getByText(REFUSED_OPEN));
    expect(screen.queryByText("Starting Claude…")).toBeNull();

    // And the way off the card is still there, the backdrop being held.
    screen.getByText("Cancel");
  });

  /// And the same while the code handed over is being checked, which is the
  /// other state that drew no button of its own.
  it("offers a way out while the code is being checked", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(LOGIN, json({ state: "Checking" })),
      whenever(
        `${LOGIN}/close`,
        () => Promise.resolve(new Response(null, { status: 204 })),
        "POST",
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);
    await waitFor(() => screen.getByText("Checking the code…"));

    fireEvent.click(screen.getByText("Cancel"));

    await waitFor(() => expect(askedFor(fetching, `${LOGIN}/close`)).toBe(1));
    expect(screen.queryByText("Checking the code…")).toBeNull();
  });

  it("says why a login ended without one, and starts another on Try again", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SIGNED_OUT)),
      whenever(LOGIN, json({ state: "Starting" }), "POST"),
      whenever(
        LOGIN,
        json({
          state: "Failed",
          reason: "The login ran out of time. Open it again to start over.",
        }),
      ),
    );
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));
    fireEvent.click(theCard(reads(FABLE)).querySelector("button")!);

    await waitFor(() => screen.getByText(/ran out of time/));
    fireEvent.click(screen.getByText("Try again"));

    const posts = () =>
      fetching.mock.calls.filter(
        ([asked, init]) => String(asked) === LOGIN && init?.method === "POST",
      ).length;
    await waitFor(() => expect(posts()).toBe(2));
  });
});

describe("the plus that adds one", () => {
  /// An `IconButton`, for the reason the gear at the head of the conversations
  /// is one: it is another thing in the pane that is selected and opened into
  /// the pane beside it, rather than a quiet text button of its own kind.
  it("asks for the blank form when it is pressed", async () => {
    theProfiles();
    const { container, add } = mountCards();

    const plus = await drawn<HTMLButtonElement>(
      container,
      'button[aria-label="Add a profile"]',
    );
    expect(plus.getAttribute("aria-pressed")).toBe("false");
    expect(plus.classList).not.toContain(button.open);

    fireEvent.click(plus);
    expect(add).toHaveBeenCalled();
  });

  it("reads as open while the blank form is", async () => {
    theProfiles();
    const { container } = mountCards("new");

    const plus = await drawn<HTMLButtonElement>(
      container,
      'button[aria-label="Add a profile"]',
    );
    expect(plus.getAttribute("aria-pressed")).toBe("true");
    expect(plus.classList).toContain(button.open);
  });

  /// The plus is about the blank form and nothing else: a card being open says
  /// nothing about it.
  it("reads as shut while a saved profile's pane is open", async () => {
    theProfiles();
    const { container } = mountCards(FABLE.id);

    const plus = await drawn<HTMLButtonElement>(
      container,
      'button[aria-label="Add a profile"]',
    );
    expect(plus.getAttribute("aria-pressed")).toBe("false");
  });
});

describe("the pane a card opens", () => {
  /// What the card only marks is said in full at the top of the pane, each
  /// sentence led by the mark the card wears for it.
  describe("says what the card marks", () => {
    /// The sentence the pane holds, and the colour of the mark leading it.
    const findings = (): Array<{ said: string; red: boolean }> =>
      [...document.querySelectorAll(`.${styles.finding} > p`)].map((line) => ({
        said: line.textContent!,
        red: line.querySelector(`svg.${styles.trouble}`) !== null,
      }));

    it("says why one bound elsewhere cannot be run, at the top", async () => {
      serving(
        whenever(
          "/api/ui/profiles",
          json([{ ...MIRROR, broken: "HarnessMissing" }]),
        ),
      );
      mountPane(MIRROR.id);

      await waitFor(() => screen.getByLabelText("Name"));

      expect(findings()).toEqual([
        {
          said: `${harnessName(MIRROR.account.agent_type)} isn't on this machine.`,
          red: true,
        },
      ]);
      // Over the form, and over where the account is.
      const finding = document.querySelector(`.${styles.finding}`)!;
      expect(
        finding.compareDocumentPosition(screen.getByLabelText("Name")) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      expect(
        finding.compareDocumentPosition(
          document.querySelector(`.${styles.athome}`)!,
        ) & Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      // Its login is made where it is bound: nothing to press here.
      expect(finding.querySelector("button")).toBeNull();
    });

    it("says an account at home with no login cannot be used away", async () => {
      const login = `/api/ui/profiles/${CLUSTER[0]!.id}/login`;
      const address =
        "https://claude.com/cai/oauth/authorize?code=true&state=1";
      serving(
        whenever("/api/ui/profiles", json([{ ...CLUSTER[0]!, login: false }])),
        whenever(login, json({ state: "Starting" }), "POST"),
        whenever(
          login,
          json({ state: "Waiting", url: address, refused: null }),
        ),
      );
      mountPane(CLUSTER[0]!.id);

      await waitFor(() => screen.getByLabelText("Name"));

      expect(findings()).toEqual([{ said: NOT_USABLE_AWAY, red: false }]);
      expect(
        document.querySelector(`.${styles.finding} svg.${styles.aside}`),
      ).not.toBeNull();

      // And the Log in the note ends by asking for, beside it: a Claude
      // account at home with nothing to log in with, opening the same login
      // the card's does.
      const press = document.querySelector(`.${styles.finding} button`)!;
      expect(press.textContent).toBe("Log in");

      fireEvent.click(press);
      await waitFor(() => screen.getByText(address));
    });

    it("says both where both are true, the refusal first", async () => {
      serving(
        whenever(
          "/api/ui/profiles",
          json([{ ...FABLE, login: false, broken: "SignedOut" }]),
        ),
      );
      mountPane(FABLE.id);

      await waitFor(() => screen.getByLabelText(/^Name/));

      expect(findings()).toEqual([
        {
          said: "Its Claude Code account is signed out. Log in to run a session under it.",
          red: true,
        },
        { said: NOT_USABLE_AWAY, red: false },
      ]);
      // One Log in, beside the sentence it is the fix for.
      expect(screen.getAllByRole("button", { name: "Log in" })).toHaveLength(1);
    });

    it("says nothing over a profile with nothing wrong with it", async () => {
      theProfiles();
      mountPane(FABLE.id);

      await waitFor(() => screen.getByLabelText(/^Name/));

      expect(findings()).toEqual([]);
    });
  });

  /// Editing one is filling the same form in with what it already says: a
  /// profile is a name, a list of models and an account, with nothing built from
  /// them yet.
  it("fills the form in with what the profile already says", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() =>
      expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe(
        FABLE.name,
      ),
    );
    expect(ticked()).toEqual(FABLE.models);
    expect(
      (screen.getByLabelText(/Claude directory/) as HTMLInputElement).value,
    ).toBe(pair(FABLE.account).claude_dir);
    expect(
      (screen.getByLabelText(/Config file/) as HTMLInputElement).value,
    ).toBe(pair(FABLE.account).config_file);
  });

  /// The form asks for what this profile's agent type keeps an account in, and
  /// nothing beside it: the fields come off the discriminator, so a profile of
  /// another type would be asked for that type's paths instead — and the stage
  /// adding one adds fields rather than restructuring this.
  it("asks only for the fields its agent type's account has", async () => {
    theProfiles();
    const { container } = mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText(/Claude directory/));

    // The ticks name themselves rather than carrying a `for`, so what is listed
    // here is every field the form names: the profile's own, the way past the
    // model list, and the account's paths.
    expect(
      [...container.querySelectorAll("form label[for]")].map((label) =>
        label.getAttribute("for"),
      ),
    ).toEqual([
      "profile-name",
      "profile-claude_dir",
      "profile-config_file",
      "profile-model",
    ]);
  });

  /// And a profile of the second type is asked for that type's own account,
  /// which is one home rather than a pair — the fields come off the
  /// discriminator, so this is the same form drawing a different shape.
  it("asks for the second type's own account when the profile is one", async () => {
    serving(whenever("/api/ui/profiles", json([CODEX])));
    const { container } = mountPane(CODEX.id);

    await waitFor(() => screen.getByLabelText(/Home directory/));

    expect(
      [...container.querySelectorAll("form label[for]")].map((label) =>
        label.getAttribute("for"),
      ),
    ).toEqual(["profile-name", "profile-home", "profile-model"]);
    expect(
      (screen.getByLabelText(/Home directory/) as HTMLInputElement).value,
    ).toBe(home(CODEX.account).home);
    expect(showingAgent()).toBe("Codex");
  });

  /// The paths shown are the resolved ones the server recorded rather than
  /// whatever was typed to save them — those are what will be bind-mounted, and
  /// the point of showing them is that they can be checked. The agent type is
  /// among the fields rather than said beside them: it is on the record and it
  /// is also the human's to change, and what is left standing under the form is
  /// the one press that is neither.
  it("keeps only the removal out of the form", async () => {
    theProfiles();
    const { container } = mountPane(FABLE.id);

    const standing = await drawn(container, `.${styles.standing}`);
    expect(
      [...standing.querySelectorAll("button")].map(
        (press) => press.textContent,
      ),
    ).toEqual(["Remove"]);
    expect(showingAgent()).toBe(harnessName(FABLE.account.agent_type));
  });

  /// Every backend that can launch, by its own name, and no other.
  ///
  /// The list written down rather than every type there is, which is the point
  /// of writing it down: a picker offering a backend that cannot launch would
  /// be a lie, and a discriminator lands in the wire types before the stage
  /// that makes it run. So a type added to the record alone leaves this passing
  /// — it is drawable and not offered, which is right — and widening the picker
  /// fails it, which is what makes offering a backend a thing somebody decided
  /// rather than a thing that happened.
  it("offers every backend that can launch, by its own name", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => agents());

    expect(segmentNames()).toEqual([
      "Claude Code",
      "Codex",
      "Grok Build",
      "OpenCode",
      "Antigravity CLI",
    ]);
  });

  /// And each of them under its own brand mark, which is the whole reason this
  /// one row of the form is not a `<select>`: a reader picks the account they
  /// mean out of four by its shape before reading a word.
  it("offers each backend under its own brand mark", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => agents());

    expect(segments().map(marked)).toEqual([
      art(claudeMarkFile),
      art(codexMarkFile),
      art(grokMarkFile),
      art(opencodeMarkFile),
      art(antigravityMarkFile),
    ]);
  });

  /// And the chosen segment is the profile's own backend, mark and all.
  it("chooses the profile's own backend, mark and all", async () => {
    serving(whenever("/api/ui/profiles", json([CODEX])));
    mountPane(CODEX.id);

    await waitFor(() => agents());

    expect(marked(chosenSegment()!)).toBe(art(codexMarkFile));
    expect(showingAgent()).toBe("Codex");
  });

  /// Picking another type is asking for that type's account, so the fields under
  /// the picker are that type's and what was typed into the old one's does not
  /// come with them: a path meant for `~/.claude` means nothing under `~/.codex`.
  it("swaps the account's fields when another type is picked", async () => {
    theProfiles();
    const { container } = mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText(/Claude directory/));

    pickAgent("Codex");

    await waitFor(() => screen.getByLabelText(/Home directory/));
    expect(screen.queryByLabelText(/Claude directory/)).toBeNull();
    expect(screen.queryByLabelText(/Config file/)).toBeNull();
    expect(
      (screen.getByLabelText(/Home directory/) as HTMLInputElement).value,
    ).toBe("");
    expect(container.querySelector("form")).toBeTruthy();
  });

  /// The way back out of it, in the slot every pane keeps for it: a change of
  /// level rather than a navigation, which is the page's to make.
  it("goes back to the settings", async () => {
    theProfiles();
    const { container, back } = mountPane(FABLE.id);

    const out = await drawn<HTMLButtonElement>(container, `.${head.back}`);
    expect(out.textContent).toContain("Settings");

    fireEvent.click(out);
    expect(back).toHaveBeenCalled();
  });

  it("sends the rewrite to the profile it is about", async () => {
    const fetching = theProfiles(json("Saved"));
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Opus 5"));

    // Ticked and unticked, which is how the whole list is rewritten now: what
    // is ticked is what goes over.
    fireEvent.click(screen.getByLabelText("Opus 5"));
    fireEvent.click(screen.getByLabelText("Fable 5"));
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(sent(fetching, `/api/ui/profiles/${FABLE.id}`)).toEqual({
        name: FABLE.name,
        models: ["claude-opus-5"],
        account: FABLE.account,
        memory: true,
      }),
    );
  });

  /// The tick is laid out as every other on/off control on the page is, with its
  /// gap between the box and the words — the form's own rule for the labels
  /// over its fields is not what draws it.
  it("draws the memory tick as a tick, its words beside the box", async () => {
    serving(whenever("/api/ui/profiles", json(SAVED)));
    mountPane(FABLE.id);

    const tick = await waitFor(() => memorySwitch());
    const row = tick.closest("label")!;

    expect(row.parentElement!.classList.contains(styles.memory!)).toBe(true);
  });

  /// The switch reads as the profile was saved, and a rewrite sends it back
  /// as it stands — here off, and ticked on again.
  it("fills the memory switch in and sends it as it stands", async () => {
    const forgetting: ProfileEntry = { ...FABLE, memory: false };
    const fetching = serving(
      whenever("/api/ui/profiles", json([forgetting, OPUS])),
      json("Saved"),
    );
    mountPane(FABLE.id);

    await waitFor(() => expect(memorySwitch().checked).toBe(false));

    fireEvent.click(memorySwitch());
    expect(memorySwitch().checked).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(sent(fetching, `/api/ui/profiles/${FABLE.id}`)).toEqual({
        name: FABLE.name,
        models: FABLE.models,
        account: FABLE.account,
        memory: true,
      }),
    );
  });

  /// A pane that has been spent: what says the save landed is the card behind
  /// it, which is where the human is put back.
  it("spends the pane once the server took the rewrite", async () => {
    theProfiles(json("Saved"));
    const { done } = mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText(/^Name/));
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() => expect(done).toHaveBeenCalled());
  });

  /// There is no Cancel and there is no dialog: a details pane is left by
  /// opening something else or by the way back its head draws, and a button
  /// saying the same thing again would be a second way out of a pane with one.
  it("is a pane rather than a modal, with no second way out", async () => {
    theProfiles();
    const { container } = mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText(/^Name/));

    expect(container.querySelector("dialog")).toBeNull();
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();
  });

  /// A path naming a Profile the list has not got — a link somebody kept, or one
  /// removed on another device. Said rather than drawn as a blank form that
  /// would write to an id nothing is saved under.
  it("says so when the path names a profile that is gone", async () => {
    theProfiles();
    mountPane("40404040-4040-4040-8040-404040404040");

    await waitFor(() => screen.getByText("That profile is gone."));
    expect(screen.queryByLabelText("Name")).toBeNull();
  });

  it("says so when the server could not be read at all", async () => {
    serving(whenever("/api/ui/profiles", json({ error: "gone" }, 500)));
    mountPane(FABLE.id);

    await waitFor(() =>
      screen.getByText(/The agent profiles couldn't be read/),
    );
  });
});

describe("the pane the plus opens", () => {
  /// Blank, and standing on nothing the server has said: adding a Profile is
  /// asking about one that does not exist yet, so the pane does not wait on a
  /// read it has no use for.
  it("opens empty", async () => {
    theProfiles();
    const { container } = mountPane("new");

    expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe("");
    expect(ticked()).toEqual([]);
    expect(screen.getByRole("button", { name: "Save" })).toBeTruthy();

    // Nothing on the record to say, and nothing to remove: both belong to a
    // Profile that is saved.
    expect(container.querySelector(`.${styles.standing}`)).toBeNull();
    expect(screen.queryByRole("button", { name: "Remove" })).toBeNull();
  });

  /// The account among them, saying which type it is: what the server is sent
  /// is a profile of a type with that type's own fields, rather than a pair
  /// every profile is assumed to have.
  it("sends the name, the models and the account that were typed", async () => {
    const fetching = theProfiles(json("Saved"));
    mountPane("new");

    fillIn(NEW);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching, "/api/ui/profiles")).toEqual(NEW),
    );
  });

  /// One checkbox under the account, for every agent type alike, and ticked
  /// for a new profile: sharing the account's memory is what a session has
  /// always been given.
  it("draws the memory switch, ticked, whichever agent is picked", async () => {
    theProfiles();
    mountPane("new");

    expect(memorySwitch().checked).toBe(true);

    for (const agent of ["Codex", "Grok", "OpenCode", "Claude"] as const) {
      pickAgent(harnessName(agent));

      await waitFor(() => expect(memorySwitch().checked).toBe(true));
    }
  });

  /// Unticked, the profile goes over with its memory off.
  it("sends the memory switch off where it was unticked", async () => {
    const fetching = theProfiles(json("Saved"));
    mountPane("new");

    fillIn(NEW);
    fireEvent.click(memorySwitch());
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching, "/api/ui/profiles")).toEqual({
        ...NEW,
        memory: false,
      }),
    );
  });

  it("spends the pane once the server took it", async () => {
    theProfiles(json("Saved"));
    const { done } = mountPane("new");

    fillIn(NEW);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(done).toHaveBeenCalled());
  });

  /// A profile of a backend after the first is written here rather than over the
  /// API: the type is picked from the form, the one home is asked for under it,
  /// and what goes over is that type's own account.
  ///
  /// Every one of the types that keep one, because the shape they share is the
  /// whole of what could make the form send one of them as another.
  it.each([NEW_CODEX, NEW_GROK, NEW_OPENCODE, NEW_AGY])(
    "saves a $account.agent_type profile of the type that was picked",
    async (profile) => {
      const fetching = theProfiles(json("Saved"));
      mountPane("new");

      fireEvent.input(screen.getByLabelText(/^Name/), {
        target: { value: profile.name },
      });

      // By hand rather than by tick: the picker draws the models this build
      // knows and neither of these backends' is one of them, which is exactly
      // what the field beside the ticks is there for.
      fireEvent.input(screen.getByLabelText("Another model id"), {
        target: { value: profile.models[0] },
      });
      fireEvent.click(screen.getByRole("button", { name: "Add" }));

      pickAgent(harnessName(profile.account.agent_type));
      fireEvent.input(
        await waitFor(() => screen.getByLabelText(/Home directory/)),
        { target: { value: home(profile.account).home } },
      );
      fireEvent.click(screen.getByRole("button", { name: "Save" }));

      await waitFor(() =>
        expect(sent(fetching, "/api/ui/profiles")).toEqual(profile),
      );
    },
  );

  /// An OpenCode account's ticks are what opencode lists for it, asked of the
  /// server with the account typed, rather than the ones this build knows.
  it("offers the models OpenCode lists for the account typed", async () => {
    const fetching = serving(
      whenever("/api/ui/profiles", json(SAVED)),
      whenever(
        "/api/ui/models",
        json({ Listed: ["ollama/qwen3-coder:30b", "opencode/beam-free"] }),
        "POST",
      ),
    );
    mountPane("new");

    pickAgent("OpenCode");
    fireEvent.input(
      await waitFor(() => screen.getByLabelText(/Home directory/)),
      { target: { value: "/home/you/accounts/zen/opencode" } },
    );

    await waitFor(() => screen.getByLabelText("ollama/qwen3-coder:30b"));

    expect(sent(fetching, "/api/ui/models")).toEqual(NEW_OPENCODE.account);
    expect(picks().map((tick) => tick.closest("label")!.textContent)).toEqual([
      "ollama/qwen3-coder:30b",
      "opencode/beam-free",
    ]);
  });

  /// And one OpenCode could not list for says why, and offers the ticks this
  /// build knows in the meantime.
  it("says why OpenCode couldn't list its models", async () => {
    serving(
      whenever("/api/ui/profiles", json(SAVED)),
      whenever(
        "/api/ui/models",
        json({
          Refused: "OpenCode couldn't list its models: config is not valid JSON.",
        }),
        "POST",
      ),
    );
    mountPane("new");

    pickAgent("OpenCode");
    fireEvent.input(
      await waitFor(() => screen.getByLabelText(/Home directory/)),
      { target: { value: "/home/you/accounts/zen/opencode" } },
    );

    await waitFor(() =>
      screen.getByText(
        "OpenCode couldn't list its models: config is not valid JSON.",
      ),
    );
    // And the declared models are what is left where the listing could not be
    // had, which is the one thing still offered to tick.
    expect(screen.getByLabelText(prettify("minimax/minimax-m2.1"))).toBeTruthy();
  });

  /// Each refusal is a different sentence, and each names which of the two paths
  /// it is about: pointing the config field at a directory is an easy mistake,
  /// and "that path is wrong" would not say which one.
  it.each([
    ["DirMissing", /nothing at the claude directory/i],
    ["ConfigMissing", /nothing at the config file/i],
    ["NotADirectory", /isn't a directory/i],
    ["NotAFile", /isn't a file/i],
    ["DirNotAbsolute", /claude directory's absolute path/i],
    ["ConfigNotAbsolute", /config file's absolute path/i],
    ["Modelless", /at least one model/i],
    ["NameTaken", /another profile is called that already/i],
    ["DefaultTaken", /already has a profile with no name/i],
    // A plugin harness's path, by the label its manifest gave the field.
    [{ PathNotAbsolute: "Stub directory" }, /stub directory's absolute path/i],
    [{ PathMissing: "Stub config file" }, /nothing at the stub config file's path/i],
    [{ PathNotADirectory: "Stub directory" }, /stub directory has to be a directory/i],
    [{ PathNotAFile: "Stub config file" }, /stub config file has to be a file/i],
  ] as const)("says why %o was refused, in words", async (outcome, said) => {
    theProfiles(json(outcome));
    const { done } = mountPane("new");

    fillIn(NEW);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    // Beside the form, and the pane still standing: what was typed is still
    // there to be corrected, which is the whole use of being told what was
    // wrong with it.
    await waitFor(() => screen.getByText(said));
    expect(done).not.toHaveBeenCalled();
    expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe(
      NEW.name,
    );
  });

  /// An empty box is *no name* rather than a name of no letters: the profile
  /// goes down unnamed, which is what the null on the wire says.
  it("sends no name at all where the box was left empty", async () => {
    const fetching = theProfiles(json("Saved"));
    mountPane("new");

    fillIn({ ...NEW, name: null });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching, "/api/ui/profiles")).toEqual({
        ...NEW,
        name: null,
      }),
    );
  });

  /// And the box opens empty for one, rather than on the word the card is read
  /// by: *Default* is what a name is shown as, not a name somebody typed.
  it("opens the name box empty for a profile nobody named", async () => {
    const unnamed = { ...FABLE, name: null };
    serving(whenever("/api/ui/profiles", json([unnamed])));
    mountPane(unnamed.id);

    await waitFor(() => expect(ticked()).toEqual(unnamed.models));
    expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe("");
  });

  /// A server that could not answer at all, which is the one thing here that is
  /// an error rather than an outcome.
  it("says so when the server could not answer", async () => {
    theProfiles(json({ error: "the database is gone" }, 500));
    mountPane("new");

    fillIn(NEW);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/couldn't be saved/));
  });
});

describe("removing a profile", () => {
  /// In the pane beside the form rather than on the card: it was a second
  /// control on every row, which put a destructive press beside a list somebody
  /// was only reading.
  it("asks the server to remove the profile the pane is about", async () => {
    const fetching = theProfiles(json("Removed"));
    const { done } = mountPane(FABLE.id);

    fireEvent.click(
      await waitFor(() => screen.getByRole("button", { name: "Remove" })),
    );

    await waitFor(() =>
      expect(fetching).toHaveBeenCalledWith(
        `/api/ui/profiles/${FABLE.id}/delete`,
        expect.objectContaining({ method: "POST" }),
      ),
    );
    await waitFor(() => expect(done).toHaveBeenCalled());
  });

  /// The one thing a removal is refused for: a profile another tab took away
  /// first. A conversation running under it is not a refusal any more — it is
  /// nulled out of that conversation and the removal goes through. Said in the
  /// pane, which is where the press was made.
  it("says why a profile that has already gone could not be removed", async () => {
    theProfiles(json("NoSuchProfile"));
    const { done } = mountPane(FABLE.id);

    fireEvent.click(
      await waitFor(() => screen.getByRole("button", { name: "Remove" })),
    );

    await waitFor(() => screen.getByText(/That profile is gone already/));
    expect(done).not.toHaveBeenCalled();
  });

  it("says so when the server could not answer", async () => {
    theProfiles(json({ error: "the database is gone" }, 500));
    mountPane(FABLE.id);

    fireEvent.click(
      await waitFor(() => screen.getByRole("button", { name: "Remove" })),
    );

    await waitFor(() => screen.getByText(/couldn't be removed/));
  });
});

describe("a profile whose account has gone", () => {
  /// The account was there when it was saved, and a directory can be moved
  /// afterwards. The server reports it on every read; the card is where it is
  /// said, because a list is scanned before it is read.
  ///
  /// Built from the real payload rather than served as one of its own: whether
  /// the server reports it, and when, is `crates/server/tests/suite/profiles.rs`'s
  /// subject — what is being read here is that the page says which part of the
  /// account it was.
  it.each([
    ["DirMissing", "Its claude directory is gone."],
    ["ConfigMissing", "Its config file is gone."],
    ["HomeMissing", "The home it kept its account under is gone."],
  ])("says of %s what is wrong with it", async (broken, said) => {
    const gone: ProfileEntry[] = [
      { ...FABLE, broken: broken as ProfileEntry["broken"] },
    ];
    serving(whenever("/api/ui/profiles", json(gone)));
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    const face = theCard(reads(FABLE));
    expect(face.classList).toContain(styles.dimmed);
    expect(marks(face)).toEqual([{ label: said, red: true }]);
    expect(face.textContent).not.toContain(said);
  });

  it("says nothing about a profile whose pair is where it was left", async () => {
    theProfiles();
    mountCards();

    await waitFor(() => screen.getByText(reads(FABLE)));

    const face = theCard(reads(FABLE));
    expect(FABLE.broken).toBeNull();
    expect(face.classList).not.toContain(styles.dimmed);
    expect(marks(face)).toEqual([]);
  });
});

describe("the models a profile lists", () => {
  /// An id nobody has taught this build: what a profile saved while the field
  /// was free text can hold, and what the field beside the picks writes.
  const UNKNOWN = "claude-opus-7";

  /// A saved profile carrying one of each — a model the picks know, and one they
  /// do not.
  const MIXED: ProfileEntry = {
    ...FABLE,
    models: ["claude-fable-5", UNKNOWN],
  };

  function theMixedProfile(...answers: Array<() => Promise<Response>>) {
    return serving(whenever("/api/ui/profiles", json([MIXED])), ...answers);
  }

  /// Every model this build knows *of the profile's own agent type*, and no
  /// other: a model belongs to one backend, and a tick for another backend's
  /// would be an invitation to save a profile that cannot launch.
  ///
  /// The name is the viewer's word for the model and the id is what the session
  /// is launched with, so both are on the row: one to read, one to check.
  it("offers every model that backend's harness declares", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Fable 5"));

    const claude = offeredFor("Claude");

    for (const model of claude) {
      expect(screen.getByLabelText(model.name)).toBeTruthy();
    }
    expect(offered()).toEqual(
      claude.map((model) => `${model.name}${model.id}`),
    );

    // And nothing of anybody else's: `grok-4.6` is a model Grok Build declares
    // and a Claude Code account cannot be launched on.
    expect(screen.queryByLabelText("Grok 4.6")).toBeNull();
  });

  /// And a profile of another type is offered that type's own, which is the same
  /// list read the other way round.
  it("offers another backend's models on a profile of that backend", async () => {
    const grok: ProfileEntry = {
      ...FABLE,
      account: { agent_type: "Grok", paths: { home: "/srv/accounts/grok" } },
      models: ["grok-4.6"],
    };
    serving(whenever("/api/ui/profiles", json([grok])));
    mountPane(grok.id);

    await waitFor(() => screen.getByLabelText("Grok 4.6"));

    expect(offered()).toEqual(
      offeredFor("Grok").map((model) => `${model.name}${model.id}`),
    );
    expect(screen.queryByLabelText("Fable 5")).toBeNull();
  });

  /// A plugin harness's Profile is offered the models its manifest declares,
  /// by the names it gives them — the form keeps no list of its own — and asks
  /// for the paths it declares, a field apiece labelled as it labels them.
  it("offers a plugin harness the models and the paths its manifest declares", async () => {
    const plugged: HarnessEntry = {
      ...harnesses()[1]!,
      id: "3f0c9a12-7b4e-4c1d-8e2f-5a6b7c8d9e0f",
      name: "Stub Harness",
      paths: [
        {
          key: "dir",
          label: "Stub directory",
          purpose: "Mounted at `~/.stub`.",
          placeholder: "/home/you/.stub",
          file: false,
        },
        {
          key: "config",
          label: "Stub config file",
          purpose: "",
          placeholder: "/home/you/.stub.json",
          file: true,
        },
      ],
      models: [
        { id: "stub-large", name: "Stub Large" },
        { id: "stub-small", name: "Stub Small" },
      ],
      aliases: [],
    };
    knowHarnesses([...harnesses(), plugged]);

    const stub: ProfileEntry = {
      ...FABLE,
      account: {
        agent_type: plugged.id,
        paths: { dir: "/srv/accounts/.stub", config: "/srv/accounts/.stub.json" },
      },
      models: ["stub-large"],
    };
    serving(whenever("/api/ui/profiles", json([stub])));
    mountPane(stub.id);

    await waitFor(() => screen.getByLabelText("Stub Large"));

    expect(offered()).toEqual(["Stub Largestub-large", "Stub Smallstub-small"]);
    expect(
      (screen.getByLabelText(/^Stub directory/) as HTMLInputElement).value,
    ).toBe("/srv/accounts/.stub");
    expect(
      (screen.getByLabelText(/^Stub config file/) as HTMLInputElement).value,
    ).toBe("/srv/accounts/.stub.json");
    expect(screen.queryByLabelText(/^Home directory/)).toBeNull();
    expect(screen.queryByLabelText("Fable 5")).toBeNull();
  });

  /// Picking another type on the form changes what is offered with it, the way
  /// it changes which account paths are asked for — and what the profile already
  /// carries stays on the form under them, because a tick is how a model is
  /// taken off a profile and one the form hid would be one nobody could untick.
  it("changes the models offered when the agent type is picked", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Fable 5"));
    pickAgent("Grok Build");

    await waitFor(() => screen.getByLabelText("Grok 4.6"));
    expect(screen.queryByLabelText("Opus 5")).toBeNull();
    expect(ticked()).toEqual(FABLE.models);
  });

  /// And each of those carried-over ticks says whose model it is, which is the
  /// one thing about a tick that nothing else on the form would tell: what a
  /// profile saved with one offers is a pairing reading "Grok Build Fable 5"
  /// that grok will refuse to launch, and the form is where that is cheap to
  /// see.
  ///
  /// In the tick's own name rather than under the list, so a reader who cannot
  /// see the row hears it as part of what they are ticking.
  it("says whose model a tick carried over from another backend is", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Fable 5"));
    pickAgent("Grok Build");
    await waitFor(() => screen.getByLabelText("Grok 4.6"));

    expect(
      screen.getByLabelText(/Fable 5/).closest("li")!.textContent,
    ).toContain("Claude Code's model, which this account can't launch");

    // And nothing of the sort beside the backend's own, which is every
    // ordinary row on every ordinary form.
    expect(
      screen.getByLabelText("Grok 4.6").closest("li")!.textContent,
    ).not.toContain("can't launch");
  });

  /// An id the list has never heard of says nothing either: the free-text way in
  /// is what one of those is, and a model this build cannot name is not one it
  /// can say the backend of.
  it("says nothing about a model the build does not know", async () => {
    const mixed: ProfileEntry = {
      ...FABLE,
      account: { agent_type: "Grok", paths: { home: "/srv/accounts/grok" } },
      models: ["grok-4.6", "grok-5-preview"],
    };
    serving(whenever("/api/ui/profiles", json([mixed])));
    mountPane(mixed.id);

    await waitFor(() => screen.getByLabelText("grok-5-preview"));

    expect(
      screen.getByLabelText("grok-5-preview").closest("li")!.textContent,
    ).not.toContain("can't launch");
  });

  /// The picks are what the profile says, ticked: a list saved before there were
  /// picks reads back as picks.
  it("ticks what the profile lists and nothing else", async () => {
    theProfiles();
    mountPane(OPUS.id);

    await waitFor(() => screen.getByLabelText("Opus 5"));

    expect(ticked()).toEqual(OPUS.models);
    expect((screen.getByLabelText("Fable 5") as HTMLInputElement).checked).toBe(
      false,
    );
  });

  /// An id the list has not learned is a row like the others, ticked, reading as
  /// itself — the fallback the staleness of the list is carried on.
  it("shows an id it does not know as a pick of its own", async () => {
    theMixedProfile();
    mountPane(MIXED.id);

    await waitFor(() => screen.getByLabelText(UNKNOWN));

    expect((screen.getByLabelText(UNKNOWN) as HTMLInputElement).checked).toBe(
      true,
    );
    expect(ticked()).toEqual(MIXED.models);
  });

  /// The round trip: a profile saved under the old free-text field opens, is
  /// saved with nothing touched, and goes back over the wire as the same list in
  /// the same order.
  it("saves a profile nobody touched exactly as it arrived", async () => {
    const fetching = theMixedProfile(json("Saved"));
    mountPane(MIXED.id);

    await waitFor(() => screen.getByLabelText(UNKNOWN));
    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(sent(fetching, `/api/ui/profiles/${MIXED.id}`)).toEqual({
        name: MIXED.name,
        models: MIXED.models,
        account: MIXED.account,
        memory: true,
      }),
    );
  });

  /// The way past the list, for the week another model ships: typed in, added,
  /// and a pick like any other from that moment.
  it("takes an id by hand and adds it to the picks", async () => {
    const fetching = theProfiles(json("Saved"));
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Fable 5"));

    fireEvent.input(screen.getByLabelText("Another model id"), {
      target: { value: `  ${UNKNOWN}  ` },
    });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    // Trimmed, and ticked where it landed: at the end of what the profile
    // already lists.
    expect((screen.getByLabelText(UNKNOWN) as HTMLInputElement).checked).toBe(
      true,
    );
    expect(
      (screen.getByLabelText("Another model id") as HTMLInputElement).value,
    ).toBe("");

    fireEvent.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(sent(fetching, `/api/ui/profiles/${FABLE.id}`)).toMatchObject({
        models: [...FABLE.models, UNKNOWN],
      }),
    );
  });

  /// An empty field adds nothing, and says so before it is pressed.
  it("holds the add shut while nothing has been typed", async () => {
    theProfiles();
    mountPane(FABLE.id);

    await waitFor(() => screen.getByLabelText("Fable 5"));

    const add = screen.getByRole("button", {
      name: "Add",
    }) as HTMLButtonElement;
    expect(add.disabled).toBe(true);

    fireEvent.input(screen.getByLabelText("Another model id"), {
      target: { value: "   " },
    });
    expect(add.disabled).toBe(true);
  });

  /// Unticking an id the list does not know takes the row away with it: it was
  /// only ever there because the profile carried it, and the field above is how
  /// it comes back.
  it("takes an unknown id away when it is unticked", async () => {
    theMixedProfile();
    mountPane(MIXED.id);

    await waitFor(() => screen.getByLabelText(UNKNOWN));
    fireEvent.click(screen.getByLabelText(UNKNOWN));

    expect(screen.queryByLabelText(UNKNOWN)).toBeNull();
    expect(ticked()).toEqual(["claude-fable-5"]);
  });
});

describe("browsing for the account's paths", () => {
  /// The labels the fields are found by, which are the ones the form has — what
  /// a session is given of each path is said in the note beside it.
  const DIRECTORY = "Claude directory";
  const CONFIG = "Config file";

  /// The server's home, and an account kept under it: a `.claude` beside a
  /// `.claude.json`, which is what these fields exist to point at.
  ///
  /// Written here rather than taken from the fixtures the server's own tests
  /// wrote, unlike the Repos' form's browse: what is asked here is what this
  /// form does about a dotfile and about a file, and neither of those fixtures
  /// holds an account. The shape is the endpoint's own — directories first and
  /// then by name, dotfiles among them.
  const SERVERS_HOME: DirectoryListing = {
    Listed: {
      path: "/home/ada",
      entries: [
        { name: "accounts", path: "/home/ada/accounts", kind: "Directory" },
      ],
    },
  };

  const ACCOUNTS: DirectoryListing = {
    Listed: {
      path: "/home/ada/accounts",
      entries: [
        { name: "work", path: "/home/ada/accounts/work", kind: "Directory" },
      ],
    },
  };

  const WORK: DirectoryListing = {
    Listed: {
      path: "/home/ada/accounts/work",
      entries: [
        {
          name: ".claude",
          path: "/home/ada/accounts/work/.claude",
          kind: "Directory",
        },
        {
          name: ".claude.json",
          path: "/home/ada/accounts/work/.claude.json",
          kind: "File",
        },
        {
          name: "notes.md",
          path: "/home/ada/accounts/work/notes.md",
          kind: "File",
        },
      ],
    },
  };

  /// And the account directory itself, which the browse opens once it is taken:
  /// a directory is a level whatever it is called, so taking one asks what is
  /// inside it.
  const CLAUDE: DirectoryListing = {
    Listed: { path: "/home/ada/accounts/work/.claude", entries: [] },
  };

  /// The list behind the pane, the levels this browse goes through, and whatever
  /// the save itself is answered by.
  ///
  /// The empty field asks for no path, and what the server answers that with is
  /// its own home — which is where an account most often is, and where these
  /// fields begin.
  function theBrowse(...answers: Array<() => Promise<Response>>) {
    return serving(
      whenever("/api/ui/profiles", json(SAVED)),
      whenever(listingAt(null), json(SERVERS_HOME)),
      whenever(listingAt("/home/ada/accounts"), json(ACCOUNTS)),
      whenever(listingAt("/home/ada/accounts/work"), json(WORK)),
      whenever(listingAt("/home/ada/accounts/work/.claude"), json(CLAUDE)),
      ...answers,
    );
  }

  /// Take the row that reads as `reading`, once there is one to take.
  ///
  /// Waited for around the tap rather than before it: this form draws two of
  /// these fields over one query cache, so a level can arrive, be asked for
  /// again and land a second time — and a row read between the two is a row
  /// that was there a moment ago. Waiting on the press itself is waiting for
  /// the row a human would have their finger on.
  async function take(label: string, reading: string): Promise<void> {
    await waitFor(() => tap(label, reading));
  }

  /// Browse one of the fields down to the account, which is the two levels under
  /// the home the empty field opens on.
  async function browsedToTheAccount(label: string): Promise<void> {
    browse(label);

    await take(label, "accounts");
    await take(label, "work");
  }

  /// The dotfiles are the point of these fields: a browse that hid them would
  /// stop one level above every path this form is for.
  it("shows the account's dotfile directory and drills into it", async () => {
    theBrowse();
    mountPane("new");

    await browsedToTheAccount(DIRECTORY);

    // The directories of the account, hidden ones included — and only the
    // directories, this field naming one. The way back out is a row here as it
    // is at every level: nothing about this browse has a ceiling.
    await waitFor(() =>
      expect(browsed(DIRECTORY)).toEqual([
        "Up to /home/ada/accounts",
        ".claude",
      ]),
    );

    await take(DIRECTORY, ".claude");
    expect(held(DIRECTORY)).toBe("/home/ada/accounts/work/.claude");
  });

  /// And the config file names a file, so its browse shows them and stops at
  /// one: there is nothing under a `.claude.json` this form is after.
  it("shows the config file's own file and stops there", async () => {
    const fetching = theBrowse();
    mountPane("new");

    await browsedToTheAccount(CONFIG);

    await waitFor(() =>
      expect(browsed(CONFIG)).toEqual([
        "Up to /home/ada/accounts",
        ".claude",
        ".claude.json",
        "notes.md",
      ]),
    );
    // The directory among them is the one row that leads anywhere.
    expect(leading(CONFIG)).toEqual([".claude"]);

    await take(CONFIG, ".claude.json");

    expect(held(CONFIG)).toBe("/home/ada/accounts/work/.claude.json");
    expect(
      askedFor(fetching, listingAt("/home/ada/accounts/work/.claude.json")),
    ).toBe(0);
  });

  /// The point of the whole component: saving a browsed account is saving a
  /// typed one. Save sends the boxes, and what the server makes of them goes on
  /// deciding everything.
  it("saves a browsed account exactly as a typed one", async () => {
    const fetching = theBrowse(json("Saved"));
    const { done } = mountPane("new");

    fireEvent.input(screen.getByLabelText(/^Name/), {
      target: { value: "work" },
    });
    fireEvent.click(screen.getByLabelText(prettify("claude-sonnet-5")));

    await browsedToTheAccount(DIRECTORY);
    await take(DIRECTORY, ".claude");

    await browsedToTheAccount(CONFIG);
    await take(CONFIG, ".claude.json");

    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching, "/api/ui/profiles")).toEqual({
        name: "work",
        models: ["claude-sonnet-5"],
        memory: true,
        account: {
          agent_type: "Claude",
          paths: {
            claude_dir: "/home/ada/accounts/work/.claude",
            config_file: "/home/ada/accounts/work/.claude.json",
          },
        },
      }),
    );
    await waitFor(() => expect(done).toHaveBeenCalled());
  });

  /// And the home the types after the first keep everything under browses the
  /// same way: one field, and the dotfiles shown.
  it("browses the home of a type that keeps one", async () => {
    theBrowse();
    mountPane("new");

    pickAgent(harnessName("Codex"));
    await waitFor(() => screen.getByLabelText(/Home directory/));

    const HOME = "Home directory";
    await browsedToTheAccount(HOME);

    await waitFor(() =>
      expect(browsed(HOME)).toEqual(["Up to /home/ada/accounts", ".claude"]),
    );
  });
});

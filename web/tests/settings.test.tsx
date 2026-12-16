//! Everything git is told, at the head of the settings pane: the GitHub token
//! every session is handed, who its commits are by, how a conflicted pull
//! request is resolved, and whether Done shares the record to that pull
//! request. And the settings page it heads, which stands on the same three
//! panes the workbench does.
//!
//! The two halves are mounted apart, because that is what they are now: a card
//! in the middle pane carrying what is configured, and the form that rewrites it
//! in the details pane beside it. Each is mounted on its own — the page holds
//! two more sections whose own files say what they do, and a "Save" that could
//! be either form's is a test asserting the page's arrangement rather than the
//! credentials — and the pair is mounted together only where a round trip is
//! what is being asked about: what the form saved, said back on the card.
//!
//! So this suite is in five parts: what is readable on the card's one line
//! without opening anything — who commits are by and which token is saved, or
//! the warning that either is missing — what the form does in its pane, what each of the two
//! controls that save themselves beside it does, and what the page itself draws
//! around the lot.
//!
//! `tests/fixtures/settings*.json` are golden fixtures like the profiles page's:
//! `cargo test` calls the real endpoint and writes the files, so what these
//! assertions read is what the server actually said — the unset state a fresh
//! install opens in, the settings as they stand once both are told, and the
//! answer to a save with the account GitHub verified the token as.
//!
//! What a token really verifies as, and that it is written down either way, are
//! the server's to decide — `crates/server/tests/suite/settings.rs` is what says so.
//! This side's job is to send what was typed, to say in words what came back,
//! and never to show the token again.

import {
  MemoryRouter,
  Route,
  createMemoryHistory,
} from "@solidjs/router";
import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import { App } from "../src/App";
import type {
  AuthorSaved,
  ConflictResolution,
  ForgeToken,
  ConversationEntry,
  DevicesView,
  Nudge,
  ProfileEntry,
  RepoEntry,
  SettingsSaved,
  SettingsView,
  ShowingArchived,
} from "../src/api/types";
import button from "../src/IconButton.module.css";
import shell from "../src/Panes.module.css";
import profileList from "../src/profiles/ProfileList.module.css";
import notifications from "../src/push/Notifications.module.css";
import repoList from "../src/repos/RepoList.module.css";
import card from "../src/CardButton.module.css";
import { GitCard, GitPane } from "../src/settings/Git";
import styles from "../src/settings/Git.module.css";
import scopes from "../src/settings/scopes.module.css";
import line from "../src/settings/SettingsCard.module.css";
import devicesCard from "../src/settings/Devices.module.css";
import instructions from "../src/settings/Instructions.module.css";
import {
  SettingsPage,
  panes as settingsPanes,
} from "../src/settings/SettingsPage";
import {
  openingAt,
  opensProfile,
  pathTo,
  profileOpened,
} from "../src/settings/openings";
import head from "../src/workbench/PaneHead.module.css";
import { rowKey } from "../src/reaching";
import notices from "../src/notices.module.css";
import { SET_UP, drawn } from "./bench";
import theDevices from "./fixtures/devices.json" with { type: "json" };
import devicesLinked from "./fixtures/devices-linked.json" with { type: "json" };
import { json, serving, whenever } from "./serving";
import { stream, streaming } from "./streaming";
import { listenForNudges } from "../src/nudge";
import { CLIENT, oneList } from "./authors";
import { authorLabel } from "../src/authors";
import { GITHUB } from "../src/forges";
import conversations from "./fixtures/conversations.json" with { type: "json" };
import profiles from "./fixtures/profiles.json" with { type: "json" };
import repos from "./fixtures/repos.json" with { type: "json" };
import told from "./fixtures/settings.json" with { type: "json" };
import saved from "./fixtures/settings-saved.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;

/// The binds the fixture holds, as a save puts them back on the wire: the
/// settings' own entries, each as the path it names. Every section's save
/// carries them, because one request writes the whole of `config.yaml` — a list
/// left out would be a list emptied.
const PATHS = {
  sandbox_binds: ["/var/cache/verkstead-node", "/var/cache/verkstead-cargo"],
};

/// And the memory ceiling as a save puts it back: the figure the fixture holds,
/// because every section's save carries it — one request writes the whole of
/// `config.yaml`, so a figure left out would be a figure cleared.
const CEILING = { session_memory_ceiling: "20G" };

/// And the Cleanup as a save puts it back: the switches where the read left
/// them, and each duration as the string a form holds. Carried by every
/// section for the reason the paths are — see [`heldCleanup`].
const CLEANUP = {
  trim: { enabled: true, days: "5" },
  delete: { enabled: true, days: "90" },
};

/// And how much Verkstead runs at once as a save puts it back: both numbers as
/// the strings a form holds and the tick they stand under where the read left
/// it, carried by every section for that reason again — see [`heldAtOnce`].
const AT_ONCE = {
  roadmap_stages: "1",
  conversations: "2",
  stages_side_by_side: true,
};
const PROFILES = profiles as ProfileEntry[];
const REPOS = repos as RepoEntry[];
const FIRST_REPO = REPOS[0]!;
const SIDEBAR = conversations as ConversationEntry[];
/// This Verkstead with nothing linked to it, which is what the Devices card is
/// drawn off here: what its line says is `devices.test.tsx`'s subject.
const THE_DEVICES = theDevices as DevicesView;

/// And the same device in a cluster of three, for the one thing this file asks
/// of the Devices *pane*: that a path naming a device opens that device's tab.
/// Which tab holds what is `devices.test.tsx`'s subject; what is here is the
/// seam between the path and the pane.
const A_CLUSTER = devicesLinked as DevicesView;
const UNSET = unset as SettingsView;
const SAVED = saved as SettingsSaved;

/// The built-in GitHub's token among `tokens`, which is the one a read with a
/// single forge enabled holds.
const githubToken = (tokens: ForgeToken[]) =>
  tokens.find(({ forge }) => forge === GITHUB)?.saved;

/// The sidebar's one setting, off — which is where a workbench nobody has
/// archived anything in stands.
const HIDING_ARCHIVED: ShowingArchived = { showing: false, any: false };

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

/// Whatever half of the git section a test is about, over one query client:
/// both halves read the same two files, so a test mounting the pair is reading
/// them once, exactly as the page does.
function mounting(what: () => JSX.Element) {
  const queries = client();

  return render(() => (
    <QueryClientProvider client={queries}>{what()}</QueryClientProvider>
  ));
}

/// The card in the middle pane, and what pressing it asked for.
function mountCard(open = false) {
  const press = vi.fn();
  return { ...mounting(() => <GitCard open={open} press={press} />), press };
}

/// The form in the details pane, and what its way back asked for.
function mountPane() {
  const back = vi.fn();
  return { ...mounting(() => <GitPane back={back} />), back };
}

/// Both, as the page has them while the pane is open: what the form saves is
/// what the card goes back to showing.
function mountBoth() {
  return mounting(() => (
    <>
      <GitCard open press={() => {}} />
      <GitPane back={() => {}} />
    </>
  ));
}

/// The settings as they stand, with whatever the save is answered by.
function theSettings(
  standing: SettingsView,
  ...answers: Array<() => Promise<Response>>
) {
  return serving(whenever("/api/ui/settings", json(standing)), ...answers);
}

/// The body the page put on the wire when it saved.
function sent(fetching: ReturnType<typeof serving>): unknown {
  const written = fetching.mock.calls.find(
    ([asked, init]) =>
      String(asked) === "/api/ui/settings" && init?.method === "POST",
  );
  expect(written, "expected the page to have saved").toBeTruthy();
  return JSON.parse(String(written![1]?.body));
}

const TOKEN = "ghp_fedcba9876543210";

/// What the scopes block says a token has to be able to do, a line per flavour
/// of token — the classic one first, as the block draws them.
///
/// Read off the block rather than through `getByText`, because each line is
/// part words and part `code`: what is being asked is what the whole line says.
function wanted(container: HTMLElement): string[] {
  return [...container.querySelectorAll(`.${scopes.scopes} li`)].map(
    (line) => line.textContent ?? "",
  );
}

/// The one line the Git card draws at its far end, once the settings are read:
/// the status `SettingsCard` puts beside the heading.
async function theLine(container: HTMLElement): Promise<HTMLElement> {
  return drawn<HTMLElement>(container, `.${styles.gitCard} .${line.status}`);
}

describe("the card", () => {
  /// A saved token is named by its last four characters and nothing else: when
  /// it was written is the pane's to say, the card having room for which token
  /// it is and no more.
  it("says of a saved token its last four characters", async () => {
    theSettings(TOLD);
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toMatch(
      new RegExp(` · token …${githubToken(TOLD.tokens)!.last_four}$`),
    );
    expect(screen.queryByText(/2026-08-03/)).toBeNull();
  });

  /// The author is the name alone, ahead of the token, because reading who
  /// commits are by is what the card is for and the email beside it is the
  /// pane's to show and rewrite.
  it("says who commits are by", async () => {
    theSettings(TOLD);
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toBe(
      `${TOLD.git_author.name} · token …${githubToken(TOLD.tokens)!.last_four}`,
    );
    expect(status.classList).not.toContain(line.warn);
    expect(screen.queryByText(new RegExp(TOLD.git_author.email))).toBeNull();
  });

  /// It is a card like every other card in the app: pressed to open the pane
  /// beside it, and drawn as the open one while that pane is what is being
  /// read. An `article` rather than a button, as every settings card is drawn.
  it("opens the pane when it is pressed", async () => {
    theSettings(TOLD);
    const { container, press } = mountCard();

    const face = await drawn<HTMLElement>(container, `.${styles.gitCard}`);
    expect(face.getAttribute("role")).toBe("button");
    expect(face.getAttribute("aria-pressed")).toBe("false");
    expect(face.classList).not.toContain(card.open);

    fireEvent.click(face);
    expect(press).toHaveBeenCalled();
  });

  it("reads as open while its pane is", async () => {
    theSettings(TOLD);
    const { container } = mountCard(true);

    const face = await drawn<HTMLElement>(container, `.${styles.gitCard}`);
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);
  });

  it("says so when the server could not be read at all", async () => {
    serving(whenever("/api/ui/settings", json({ error: "gone" }, 500)));
    mountCard();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

describe("what is not configured", () => {
  /// Said here rather than found out by a session that could not push at
  /// midnight: neither of these is read out of a home directory any more. On the
  /// card rather than in the form, because whoever needs to read them is
  /// precisely whoever is not editing — in the warning colour, and in the
  /// fewest words that name what is missing, the pane being where why is said.
  it("warns that there is no GitHub token", async () => {
    theSettings({ ...UNSET, git_author: TOLD.git_author });
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toBe("No GitHub token");
    expect(status.classList).toContain(line.warn);
  });

  it("warns that there is no git author", async () => {
    theSettings({ ...TOLD, git_author: { ...TOLD.git_author, name: "", email: "" } });
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toBe("No git author");
    expect(status.classList).toContain(line.warn);
  });

  /// And with neither, the one line names both — and nothing else: a line
  /// naming the author's halves or a token would be naming blanks.
  it("says nothing of an author with neither half", async () => {
    theSettings(UNSET);
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toBe("No GitHub token or git author");
    expect(status.classList).toContain(line.warn);
  });

  /// Half an author is as broken as none: git complains by name about whichever
  /// half it has not been given — so the card warns rather than naming the half
  /// there is, which is a name commits would still fail under.
  it("warns about an author with only half of one", async () => {
    theSettings({ ...TOLD, git_author: { ...TOLD.git_author, name: "Ada Lovelace", email: "" } });
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).toBe("No git author");
    expect(status.classList).toContain(line.warn);
  });

  it("says neither where both are configured", async () => {
    theSettings(TOLD);
    const { container } = mountCard();

    const status = await theLine(container);

    expect(status.textContent).not.toMatch(/^No /);
    expect(status.classList).not.toContain(line.warn);
  });

  /// With nothing configured the field is the form rather than a detour from it:
  /// there is no token to replace, so there is nothing to press first.
  it("opens the token field straight away", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => screen.getByLabelText("Token"));
    expect(screen.queryByRole("button", { name: "Replace" })).toBeNull();
  });

  /// The round trip: what the pane saved is what the card goes back to showing,
  /// because the answer to a save is a fresh read of the two files.
  it("clears both warnings on the card once the settings land", async () => {
    theSettings(UNSET, json(SAVED));
    const { container } = mountBoth();

    const status = await theLine(container);
    expect(status.textContent).toBe("No GitHub token or git author");

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: SAVED.settings.git_author.name },
    });
    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: SAVED.settings.git_author.email },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    // The settings landing is what clears them, so it is what to wait for: an
    // assertion that the warning is gone would pass on a line not yet redrawn
    // as readily as on one that was.
    await waitFor(() =>
      expect(
        container.querySelector(`.${styles.gitCard} .${line.status}`)!
          .textContent,
      ).toBe(
        `${SAVED.settings.git_author.name} · token …${githubToken(SAVED.settings.tokens)!.last_four}`,
      ),
    );

    expect(
      container.querySelector(`.${styles.gitCard} .${line.status}`)!.classList,
    ).not.toContain(line.warn);
  });
});

describe("the form", () => {
  /// A pane rather than a modal: it is the details of the card beside it, and
  /// what stands in a details pane is a pane's worth of blocks under the pane's
  /// own head.
  it("stands in a pane, with both sections under one Save", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    await waitFor(() => screen.getByLabelText("Name"));

    expect(container.querySelector("dialog")).toBeNull();
    expect(screen.getByRole("button", { name: "Replace" })).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Save" })).toHaveLength(1);
  });

  /// Nothing on it explains a control it stands under: what a rebase costs,
  /// what a gist is published as and what a pattern matches are all written
  /// down elsewhere, and a page that said them again was a page nobody read.
  /// A computed line is not one of these — what the machine is doing stays
  /// wherever it was, which is what the warnings above prove. Neither are the
  /// scopes below: they say what the *value* has to be able to do, which is
  /// nowhere else and is what the next test is about.
  it("carries no note explaining a control", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    await waitFor(() => screen.getByLabelText("Name"));

    expect(container.querySelectorAll(`.${notices.note}`)).toHaveLength(0);
  });

  /// What a token has to be able to do, in both flavours GitHub issues one in.
  /// A push a scope is missing for is made inside a session, so the refusal
  /// that comes back names no scope — this is the only place the boxes to tick
  /// are named.
  it("names the scopes a token needs, in both flavours", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    await waitFor(() => screen.getByText(/Tick these on GitHub/));

    const [classic, fine] = wanted(container);
    expect(classic).toContain("repo");
    expect(classic).toContain("workflow");
    // And `gist` said apart, as the one only a share needs.
    expect(classic).toContain("gist to publish a share");

    // Why the block is there: a scope missed is refused in a session's own
    // words, which name none.
    expect(container.querySelector(`.${scopes.scopes}`)!.textContent).toContain(
      "where the error names no scope",
    );

    expect(fine).toContain("Contents");
    expect(fine).toContain("Pull requests");
    expect(fine).toContain("Issues");
    expect(fine).toContain("Workflows");
    expect(fine).toContain("Actions");
  });

  /// And they stand before there is anything to say them about: this is what to
  /// tick *before* pasting one, where the lines about the account and the scope
  /// GitHub withheld are about a token that has been saved.
  it("names them with no token configured", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => screen.getByText(/Tick these on GitHub/));
  });

  /// The way out of a details pane is the way back its head draws, hidden by the
  /// frame wherever the pane it goes back to is already on screen. A Cancel
  /// beside it would be a second way out of a pane that has one.
  it("is left by the way back rather than by a cancel", async () => {
    theSettings(TOLD);
    const { container, back } = mountPane();

    await waitFor(() => screen.getByLabelText("Name"));
    expect(screen.queryByRole("button", { name: "Cancel" })).toBeNull();

    const out = container.querySelector<HTMLButtonElement>(`.${head.back}`)!;
    expect(out.textContent).toContain("Settings");
    fireEvent.click(out);
    expect(back).toHaveBeenCalled();
  });

  /// The one promise this pane makes: the whole token is not in the payload it
  /// is drawn from, so it cannot be in the page — and the field to type one into
  /// starts empty rather than prefilled with anything.
  it("never puts a token in the field", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() => screen.getByRole("button", { name: "Replace" }));
    fireEvent.click(screen.getByRole("button", { name: "Replace" }));

    expect(
      (screen.getByLabelText("Token") as HTMLInputElement).value,
    ).toBe("");
  });

  it("fills the author fields in with what is configured", async () => {
    theSettings(TOLD);
    mountPane();

    await waitFor(() =>
      expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
        TOLD.git_author.name,
      ),
    );
    expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
      TOLD.git_author.email,
    );
  });

  it("says so when the settings could not be read at all", async () => {
    serving(whenever("/api/ui/settings", json({ error: "gone" }, 500)));
    mountPane();

    await waitFor(() => screen.getByText(/The settings couldn't be read/));
  });
});

describe("saving", () => {
  it("sends the author fields as they were typed", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: "ada@analytical.engine" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        git_author: {
          ...TOLD.git_author,
          email: "ada@analytical.engine",
        },
        tokens: [],
        // The rules ride along as an action rather than a value: nothing this
        // form does says anything about them — see [`IgnoredCommentsEdit`].
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        cleanup: CLEANUP,
        at_once: AT_ONCE,
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where it is
        // for that reason again: only the Git pane's own checkbox speaks for it.
        share_on_done: "Keep",
        ...PATHS,
        ...CEILING,
        // And the text every session is given, likewise: what is sent is what the
        // file holds afterwards, so a save that left it out would clear it.
        instructions: "Keep",
      }),
    );
  });

  /// The author round-trips onto the card: what the save answered with is what
  /// the page goes back to showing, because that is a fresh read of the files
  /// rather than an echo of what was sent. The name is what changes, since the
  /// name is the half of the author the card's line carries.
  it("shows on the card the author the save came back with", async () => {
    const rewritten: SettingsSaved = {
      settings: {
        ...SAVED.settings,
        git_author: {
          ...SAVED.settings.git_author,
          name: "Augusta Ada King",
          email: "ada@example.com",
        },
      },
      verified: [],
      refused: [],
      refused_servers: [],
      tried: [],
    };
    theSettings(TOLD, json(rewritten));
    const { container } = mountBoth();
    await waitFor(() => screen.getByLabelText("Email"));

    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "Augusta Ada King" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        container.querySelector(`.${styles.gitCard} .${line.status}`)!
          .textContent,
      ).toMatch(/^Augusta Ada King · token …/),
    );
  });

  /// A write-only field left blank means *leave it alone*: a page that read one
  /// as *clear this* would take the credentials away every time somebody
  /// corrected their own email address.
  it("keeps the configured token when the field was not filled in", async () => {
    const fetching = theSettings(UNSET, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Name"));

    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "Ada Lovelace" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect((sent(fetching) as { tokens: unknown }).tokens).toEqual([]),
    );
  });

  it("sends a token that was typed, whole", async () => {
    const fetching = theSettings(UNSET, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Token"));

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect((sent(fetching) as { tokens: unknown }).tokens).toEqual([
        { forge: GITHUB, token: { Set: { token: TOKEN } } },
      ]),
    );
  });

  /// Said in the pane the press was made in, which is still standing to hear the
  /// answer: the modal that used to be gone by now is a pane that stays.
  it("says which account GitHub verified the token as", async () => {
    theSettings(UNSET, json(SAVED));
    const { container } = mountPane();
    await waitFor(() => screen.getByLabelText("Token"));

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/GitHub says it's/));
    expect(container.querySelector(`.${styles.login}`)!.textContent).toBe("ada");
  });

  /// A token can be whose it should be and still not do what Verkstead needs of
  /// it: short of the scopes the GitHub plugin declares, it is refused and not
  /// saved — so the pane says so here, naming what to tick, where the human
  /// already is.
  it("says a token short of the declared scopes was not saved, naming them", async () => {
    const unscoped: SettingsSaved = {
      settings: UNSET,
      verified: [
        {
          forge: GITHUB,
          verified: { Short: { login: "ada", missing: ["repo", "gist"] } },
        },
      ],
      refused: [],
      refused_servers: [],
      tried: [],
    };
    theSettings(UNSET, json(unscoped));
    const { container } = mountPane();
    await waitFor(() => screen.getByLabelText("Token"));

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/Not saved: the token for/));
    expect(container.querySelector(`.${styles.scope}`)!.textContent).toBe(
      "repo, gist",
    );
    expect(screen.queryByText(/GitHub says it's/)).toBeNull();
  });

  /// And a token that can do everything asked of it says nothing extra, which
  /// is what most tokens are.
  it("says nothing about scopes on a token that has them all", async () => {
    theSettings(UNSET, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Token"));

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/GitHub says it's/));
    expect(screen.queryByText(/Not saved/)).toBeNull();
  });

  /// A token GitHub would not vouch for is saved all the same — it is pasted
  /// once out of a page that will not show it again — so the pane says both
  /// halves: what is stored, and that nobody could be asked whose it is.
  it("says in words why a token could not be verified, and shows it stored", async () => {
    const unverified: SettingsSaved = {
      settings: SAVED.settings,
      verified: [
        {
          forge: GITHUB,
          verified: {
            Refused: {
              why: "The gh command said: gh: Bad credentials (HTTP 401).",
            },
          },
        },
      ],
      refused: [],
      refused_servers: [],
      tried: [],
    };
    theSettings(UNSET, json(unverified));
    mountPane();
    await waitFor(() => screen.getByLabelText("Token"));

    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/Bad credentials/));
    await waitFor(() => screen.getByText(/A token ending/));
  });

  /// A server that could not write the files, which is the one thing here that
  /// is an error rather than an answer — and the form is still standing to say
  /// so, because nothing has been saved to go back to reading.
  it("says so when the settings could not be saved, and keeps the form up", async () => {
    theSettings(TOLD, json({ error: "the disk is full" }, 503));
    mountPane();
    await waitFor(() => screen.getByLabelText("Name"));

    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/couldn't be saved/));
    expect(screen.getByLabelText("Name")).toBeTruthy();
  });
});

describe("replacing and clearing the token", () => {
  /// The field to paste a credential into is one somebody asked for: with a
  /// token already configured, replacing is a press. And the way back from it is
  /// **Cancel**, which drops what was typed — so it is named as the way back and
  /// nothing else. It was *Keep the saved token*, which somebody with a new
  /// token pasted read as the field's own save, and lost the token to.
  it("opens the field on the press, and Cancel drops what was typed", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByRole("button", { name: "Replace" }));

    expect(screen.queryByLabelText("Token")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Replace" }));
    await waitFor(() => screen.getByLabelText("Token"));
    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });

    expect(screen.queryByRole("button", { name: /keep/i })).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() =>
      expect(screen.queryByLabelText("Token")).toBeNull(),
    );

    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    // And the saved token is left standing: a token is a Forge's now, so what
    // says *touch none of them* is naming none.
    await waitFor(() =>
      expect((sent(fetching) as { tokens: unknown }).tokens).toEqual([]),
    );
  });

  /// The pane stays up, because a details pane is left by the human rather than
  /// by a save — but the write-only field is spent with the press, which is what
  /// puts Replace back in its place.
  it("sends the replacement, and spends the field", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByRole("button", { name: "Replace" }));

    fireEvent.click(screen.getByRole("button", { name: "Replace" }));
    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect((sent(fetching) as { tokens: unknown }).tokens).toEqual([
        { forge: GITHUB, token: { Set: { token: TOKEN } } },
      ]),
    );

    await waitFor(() => screen.getByRole("button", { name: "Replace" }));
    expect(screen.queryByLabelText("Token")).toBeNull();
  });

  /// Clearing is its own press for the reason a blank field is a `Keep`: the two
  /// cannot be the same gesture. The author fields ride along, because the
  /// server writes both files in one request.
  it("clears the token without taking the author with it", async () => {
    const cleared: SettingsSaved = {
      settings: {
        git_author: TOLD.git_author,
        tokens: [],
        forges: TOLD.forges,
        authors: TOLD.authors.map((one) => ({ ...one, tokens: [] })),
        // Untouched by this form, and so untouched in what the save answers
        // with — see the sections below it for what does change these.
        languages: TOLD.languages,
        cleanup: TOLD.cleanup,
        at_once: TOLD.at_once,
        conflict_resolution: TOLD.conflict_resolution,
        share_on_done: TOLD.share_on_done,
        paths: TOLD.paths,
        app_control: TOLD.app_control,
        memory_ceiling: TOLD.memory_ceiling,
        ignored_comments: TOLD.ignored_comments,
        running: TOLD.running,
        mcp_servers: TOLD.mcp_servers,
        instructions: "Keep",
      },
      verified: [],
      refused: [],
      refused_servers: [],
      tried: [],
    };
    const fetching = theSettings(TOLD, json(cleared));
    const { container } = mountBoth();
    await waitFor(() => screen.getByRole("button", { name: "Clear" }));

    fireEvent.click(screen.getByRole("button", { name: "Clear" }));

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        git_author: TOLD.git_author,
        tokens: [{ forge: GITHUB, token: "Clear" }],
        // The rules ride along as an action rather than a value: nothing this
        // form does says anything about them — see [`IgnoredCommentsEdit`].
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        cleanup: CLEANUP,
        at_once: AT_ONCE,
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where it is
        // for that reason again: only the Git pane's own checkbox speaks for it.
        share_on_done: "Keep",
        ...PATHS,
        ...CEILING,
        // And the text every session is given, likewise: what is sent is what the
        // file holds afterwards, so a save that left it out would clear it.
        instructions: "Keep",
      }),
    );

    // And the card warns of the token alone: the author it never sent away is
    // still there, or the line would be naming it missing too.
    await waitFor(() =>
      expect(
        container.querySelector(`.${styles.gitCard} .${line.status}`)!
          .textContent,
      ).toBe("No GitHub token"),
    );
    expect(
      container.querySelector(`.${styles.gitCard} .${line.status}`)!.classList,
    ).toContain(line.warn);
  });
});

/// The third section of the same form: the comments nobody wants an agent
/// addressing, a row of two patterns apiece.
///
/// The rules are the one setting a save can be *refused* over, which is what
/// most of this is about: they go out only once a row has been touched, so the
/// two sections above cannot be turned down over a pattern they never showed
/// anybody, and a refusal leaves both files exactly as they were with the words
/// drawn at the row they name.
///
/// What a pattern really means is the server's — `crates/server/tests/
/// settings.rs` is what says which comments a rule matches and which rules are
/// refused. This side's job is to draw the rows, to send the list, and to put
/// the answer where the row it is about is.
describe("a token per forge", () => {
  /// A second Forge enabled is a second token under each Author (ADR-0030,
  /// *Forge*): a section of its own, labelled with the forge's name, under
  /// GitHub's — its declared scopes said where GitHub's list stands.
  const GITEA = "7a3d1f20-5b4e-4c8a-9e61-2d0f4b7c9a35";
  const TWO_FORGES: SettingsView = {
    ...TOLD,
    forges: [
      ...TOLD.forges,
      { uuid: GITEA, name: "Gitea", scopes: ["write:repository"] },
    ],
  };

  it("draws a token field for each enabled forge, named for it", async () => {
    theSettings(TWO_FORGES);
    const { container } = mountPane();

    await waitFor(() => screen.getByText("Gitea Token"));
    screen.getByText("GitHub Token");
    expect(container.querySelector(`#token-${GITEA}`)).not.toBeNull();
    screen.getByText("write:repository");
  });

  /// And a token typed there is sent under that forge's uuid alone, leaving
  /// GitHub's where it was.
  it("sends a token typed for the second forge under its own uuid", async () => {
    const fetching = theSettings(TWO_FORGES, json(SAVED));
    const { container } = mountPane();
    await waitFor(() => screen.getByText("Gitea Token"));

    fireEvent.input(container.querySelector(`#token-${GITEA}`)!, {
      target: { value: "gta_thetoken" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect((sent(fetching) as { tokens: unknown }).tokens).toEqual([
        { forge: GITEA, token: { Set: { token: "gta_thetoken" } } },
      ]),
    );
  });

  /// And the card says which forge an Author has no token for.
  it("says on the card which forge's token is missing", async () => {
    theSettings(TWO_FORGES);
    const { container } = mountCard();

    expect((await theLine(container)).textContent).toBe("No Gitea token");
  });
});

describe("the ignore rules", () => {
  /// The row a rule is drawn as, by where it stands: the two boxes in the order
  /// the section holds them.
  function boxes(which: number): [HTMLInputElement, HTMLInputElement] {
    return [
      screen.getAllByLabelText(/^Author$/)[which] as HTMLInputElement,
      screen.getAllByLabelText(/^Body$/)[which] as HTMLInputElement,
    ];
  }

  /// Whether a save is still out, which is what the Save button says: it is
  /// disabled while one is, and a press on it then is a press that goes
  /// nowhere.
  function saving(): boolean {
    return (screen.getByRole("button", { name: "Save" }) as HTMLButtonElement)
      .disabled;
  }

  /// What the save was answered with where it was turned down: neither file
  /// touched, so the settings are how they stood, and one row named.
  function turnedDown(...refused: SettingsSaved["refused"]): SettingsSaved {
    return {
      settings: TOLD,
      verified: [],
      refused,
      refused_servers: [],
      tried: [],
    };
  }

  const RULE = TOLD.ignored_comments[0]!;

  it("draws a row for each rule that is written down", async () => {
    theSettings(TOLD);
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    const [author, body] = boxes(0);
    expect(screen.getAllByLabelText(/^Author$/)).toHaveLength(1);
    expect(author.value).toBe(RULE.author);
    expect(body.value).toBe(RULE.body);
  });

  /// Empty is the ordinary condition rather than a setting half made, so it is
  /// said in the quiet a list with nothing in it is said in — no warning.
  it("says so where nothing is ignored", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => screen.getByText(/No comments are ignored\./));
    expect(screen.queryAllByLabelText(/^Author$/)).toHaveLength(0);
  });

  /// A row is added empty, for a rule to be written into. Nothing is sent by
  /// the press itself: the Save at the foot of the form is what saves.
  it("adds an empty row on the press", async () => {
    const fetching = theSettings(TOLD);
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.click(screen.getByRole("button", { name: "Add a rule" }));

    await waitFor(() =>
      expect(screen.getAllByLabelText(/^Author$/)).toHaveLength(2),
    );
    const [author, body] = boxes(1);
    expect(author.value).toBe("");
    expect(body.value).toBe("");
    expect(
      fetching.mock.calls.some(([, init]) => init?.method === "POST"),
    ).toBe(false);
  });

  /// The server writes the rules as one list, so what a touched row sends is
  /// the whole of it in the order it is drawn.
  it("sends the whole list once a row has been touched", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Body$/));

    fireEvent.input(boxes(0)[1], { target: { value: "^nit:" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toEqual({ Set: { rules: [{ author: RULE.author, body: "^nit:" }] } }),
    );
  });

  it("sends a rule that was added on the page", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.click(screen.getByRole("button", { name: "Add a rule" }));
    await waitFor(() => expect(boxes(1)[0]).toBeTruthy());
    fireEvent.input(boxes(1)[0], { target: { value: "dependabot" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toEqual({
        Set: {
          rules: [
            { author: RULE.author, body: RULE.body },
            { author: "dependabot", body: "" },
          ],
        },
      }),
    );
  });

  /// A row taken off the page is a rule taken out of the file, which is what an
  /// empty list says: the human has removed the last one.
  it("sends the list without a row that was removed", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByRole("button", { name: "Remove" }));

    fireEvent.click(screen.getByRole("button", { name: "Remove" }));
    await waitFor(() => screen.getByText(/No comments are ignored\./));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toEqual({ Set: { rules: [] } }),
    );
  });

  /// And the whole point of their travelling as an action: a save nobody made
  /// about the rules says nothing about them, so it is a save that cannot be
  /// refused over a pattern somebody hand-edited into the file weeks ago.
  it("says nothing about them where no row was touched", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Name"));

    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "Ada Byron" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toBe("Keep"),
    );
  });

  /// The refusal is drawn at the box it names, in the engine's own words, and
  /// what the human typed is still in front of them: nothing was written, so
  /// there is nothing to read back and nothing to reorder.
  it("draws a refused pattern at the box it is about", async () => {
    const why = "regex parse error: unclosed character class";
    theSettings(TOLD, json(turnedDown({ rule: 0, field: "Author", why })));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.input(boxes(0)[0], { target: { value: "[oh" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(why));
    expect(boxes(0)[0].value).toBe("[oh");
    expect(boxes(0)[1].value).toBe(RULE.body);
  });

  /// And the refusal there is no box to draw at, which is the rule itself: a
  /// row with neither pattern would ignore every comment there is.
  ///
  /// The page never sends one — a blank row comes off before the save goes out
  /// — so what this covers is the drawing rather than the way there: the
  /// refusal is the endpoint's, and anything that posts to it can be answered
  /// with one.
  it("draws a rule refused as a whole at its row", async () => {
    const why =
      "A rule with neither field would ignore every comment. Give it an " +
      "author, a body, or both.";
    theSettings(TOLD, json(turnedDown({ rule: 0, field: null, why })));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.input(boxes(0)[0], { target: { value: "dependabot" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(why));
    // The row it named is still there, refused rather than dropped, with what
    // was typed in it still in front of the human.
    expect(screen.getAllByLabelText(/^Author$/)).toHaveLength(1);
    expect(boxes(0)[0].value).toBe("dependabot");
  });

  /// A row nobody wrote anything in is not a rule, so it never goes out — which
  /// is what keeps a mis-tapped *Add a rule* from turning down a save about the
  /// author or the token, the one thing the whole `Keep`/`Set` arrangement is
  /// there to prevent.
  it("does not send a row nobody wrote anything in", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.click(screen.getByRole("button", { name: "Add a rule" }));
    await waitFor(() => expect(boxes(1)[0]).toBeTruthy());
    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "Ada Byron" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toEqual({ Set: { rules: [{ author: RULE.author, body: RULE.body }] } }),
    );

    // And it comes off the page with the press, so what is drawn and what was
    // sent are one list.
    await waitFor(() =>
      expect(screen.getAllByLabelText(/^Author$/)).toHaveLength(1),
    );
  });

  /// Which is also how a rule is deleted without pressing Remove: clearing both
  /// boxes says as much, and the save that follows says the list is shorter.
  it("sends the list without a rule whose boxes were cleared", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.input(boxes(0)[0], { target: { value: "" } });
    fireEvent.input(boxes(0)[1], { target: { value: "  " } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(
        (sent(fetching) as { ignored_comments: unknown }).ignored_comments,
      ).toEqual({ Set: { rules: [] } }),
    );
  });

  /// A refusal is the whole request refused, so nothing else the form was
  /// carrying landed either — the token field is unspent and the author is
  /// still what was typed rather than what the files say.
  it("keeps the rest of the form where a save was refused", async () => {
    theSettings(TOLD, json(turnedDown({ rule: 0, field: "Body", why: "no" })));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Body$/));

    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: "ada@analytical.engine" },
    });
    fireEvent.input(boxes(0)[1], { target: { value: "[oh" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText("no"));
    expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
      "ada@analytical.engine",
    );
  });

  /// And the words go with the press that answers them: what came back is about
  /// what was sent, and a second save is a second question.
  it("drops the refusal when the next save goes out", async () => {
    theSettings(
      TOLD,
      json(turnedDown({ rule: 0, field: "Author", why: "unclosed" })),
      json(SAVED),
    );
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Author$/));

    fireEvent.input(boxes(0)[0], { target: { value: "[oh" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => screen.getByText("unclosed"));
    // The words land before the save is over, so the second press waits for
    // the button rather than for them: pressing Save while it is still
    // disabled is a press that goes nowhere.
    await waitFor(() => expect(saving()).toBe(false));

    fireEvent.input(boxes(0)[0], { target: { value: "coderabbitai" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(screen.queryByText("unclosed")).toBeNull());
  });

  /// A save that landed is read back rather than echoed: the rows go back to
  /// following the server, which has just been told what they said.
  it("draws what the save came back with", async () => {
    const written: SettingsSaved = {
      settings: {
        ...SAVED.settings,
        ignored_comments: [{ author: "", body: "^nit:" }],
      },
      verified: [],
      refused: [],
      refused_servers: [],
      tried: [],
    };
    theSettings(TOLD, json(written));
    mountPane();
    await waitFor(() => screen.getAllByLabelText(/^Body$/));

    fireEvent.input(boxes(0)[1], { target: { value: "^nit:" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => expect(boxes(0)[0].value).toBe(""));
    expect(boxes(0)[1].value).toBe("^nit:");
  });
});

/// What a save beside the form answers with, which is the settings as they now
/// stand. Nothing either of those two controls sends can be refused: neither
/// says anything about the rules.
const answering = (standing: SettingsView): SettingsSaved => ({
  settings: standing,
  verified: [],
  refused: [],
  refused_servers: [],
  tried: [],
});

/// The checkbox beside the token: whether Done shares the record to the pull
/// request.
///
/// It is on this page because what it turns on is done with the token above it,
/// under the account that token belongs to. It saves itself — and unlike the
/// fields it stands among, which wait for Save.
describe("sharing on Done", () => {
  const theBox = (): HTMLInputElement =>
    screen.getByRole("checkbox", {
      name: "Share to pull request on Done",
    }) as HTMLInputElement;

  const sharing = (standing: SettingsView, on: boolean): SettingsView => ({
    ...standing,
    share_on_done: on,
  });

  /// Where it sits rather than whether anybody has been here: a Verkstead
  /// nobody has told anything draws it off.
  it("says where the setting stands", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => expect(theBox().checked).toBe(false));
  });

  it("saves the moment it is ticked, and leaves the credentials alone", async () => {
    const fetching = theSettings(TOLD, json(answering(sharing(TOLD, false))));
    mountPane();

    await waitFor(() => expect(theBox().checked).toBe(true));
    fireEvent.click(theBox());

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        // The author as the server holds it, and the token untouched: a tick is
        // not a submit.
        git_author: TOLD.git_author,
        tokens: [],
        share_on_done: { Set: { on: false } },
        // The rules ride along as an action rather than a value: a tick says
        // nothing about them — see [`ruleEdit`].
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        // And everything else in the file as it stands, because one request
        // writes the whole of it — the resolution aside, which the select
        // beside this checkbox owns and which a tick says nothing about.
        cleanup: CLEANUP,
        at_once: AT_ONCE,
        conflict_resolution: "Keep",
        ...PATHS,
        ...CEILING,
        // And the text every session is given, likewise: what is sent is what the
        // file holds afterwards, so a save that left it out would clear it.
        instructions: "Keep",
      }),
    );

    // And it follows the answer rather than the press.
    await waitFor(() => expect(theBox().checked).toBe(false));
  });

  /// A tick halfway through typing an address writes the checkbox and nothing
  /// else — and leaves what was being typed where it was.
  it("writes neither what was typed nor over it", async () => {
    const fetching = theSettings(TOLD, json(answering(sharing(TOLD, false))));
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: "ada@analytical." },
    });
    fireEvent.click(theBox());

    await waitFor(() =>
      expect(
        (sent(fetching) as { git_author: { email: string } }).git_author.email,
      ).toBe(TOLD.git_author.email),
    );

    expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
      "ada@analytical.",
    );
  });

  it("says so when the tick could not be saved", async () => {
    theSettings(TOLD, json({ error: "gone" }, 500));
    mountPane();

    await waitFor(() => expect(theBox().checked).toBe(true));
    fireEvent.click(theBox());

    await waitFor(() => screen.getByText(/couldn't be saved/));
  });
});

/// And the select above it: what a session sent at a pull request that will not
/// merge is told to do about it.
///
/// It was a card and a pane of its own at `/settings/conflicts`, with the two
/// strategies described under the picker and the cost of a rebase said beside
/// them. What is left is the select, labelled by its own subheading and saving
/// on the pick — the page says where things stand, and what a rebase costs is
/// `CONTEXT.md`'s to say rather than the pane's.
///
/// What is worth proving here is the pick and the pass-through: the page has one
/// endpoint and it writes both settings files, so a select that dropped the
/// author or the token on the way would be a setting that cost the credentials.
describe("how a conflict is resolved", () => {
  const thePicker = (): HTMLSelectElement =>
    screen.getByLabelText("Conflict Resolution") as HTMLSelectElement;

  const resolving = (
    standing: SettingsView,
    conflict_resolution: ConflictResolution,
  ): SettingsView => ({ ...standing, conflict_resolution });

  /// Where it sits rather than whether anybody has been here: a Verkstead
  /// nobody has told anything merges.
  it("says where the setting stands", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => expect(thePicker().value).toBe("Merge"));
  });

  /// The two words and nothing else: what each strategy does to a branch is no
  /// longer on this page.
  it("offers Merge and Rebase, and nothing under them", async () => {
    theSettings(UNSET);
    const { container } = mountPane();

    await waitFor(() => expect(thePicker().value).toBe("Merge"));

    expect(
      [...thePicker().options].map((option) => option.textContent),
    ).toEqual(["Merge", "Rebase"]);
    expect(container.textContent).not.toContain("force-push");
  });

  /// Picking is the press: the select saves itself, the way the checkbox under
  /// it does. The fixture rebases, so this is the pick that takes it back —
  /// a setting that could only be turned on would be one nobody could undo from
  /// a phone.
  it("saves the moment a strategy is picked, and leaves everything else alone", async () => {
    const fetching = theSettings(
      TOLD,
      json(answering(resolving(TOLD, "Merge"))),
    );
    mountPane();

    await waitFor(() => expect(thePicker().value).toBe("Rebase"));

    fireEvent.change(thePicker(), { target: { value: "Merge" } });

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        // The author as the server holds it, and the token untouched: a pick is
        // not a submit either.
        git_author: TOLD.git_author,
        tokens: [],
        ignored_comments: "Keep",
        mcp_servers: "Keep",
        // The one form of the page that speaks for the strategy, and it says
        // so as an action: the strategy is one record for the whole cluster.
        conflict_resolution: { Set: { resolution: "Merge" } },
        // And everything else in the file as it stands, the checkbox below it
        // included.
        // And whether Done shares the record to the pull request, left where it is
        // for that reason again: only the Git pane's own checkbox speaks for it.
        share_on_done: "Keep",
        cleanup: CLEANUP,
        at_once: AT_ONCE,
        ...PATHS,
        ...CEILING,
        // And the text every session is given, likewise: what is sent is what the
        // file holds afterwards, so a save that left it out would clear it.
        instructions: "Keep",
      }),
    );

    // And it follows the answer rather than the press.
    await waitFor(() => expect(thePicker().value).toBe("Merge"));
  });

  /// And the other way, off a Verkstead nobody has told anything: what a
  /// conflicted pull request does next really changes.
  it("takes a merge to a rebase", async () => {
    const fetching = theSettings(
      UNSET,
      json(answering(resolving(UNSET, "Rebase"))),
    );
    mountPane();

    await waitFor(() => expect(thePicker().value).toBe("Merge"));

    fireEvent.change(thePicker(), { target: { value: "Rebase" } });

    await waitFor(() =>
      expect(
        (sent(fetching) as { conflict_resolution: unknown })
          .conflict_resolution,
      ).toEqual({ Set: { resolution: "Rebase" } }),
    );

    await waitFor(() => expect(thePicker().value).toBe("Rebase"));
  });

  /// And the select goes back to saying what is written down, which is the
  /// half that matters: the error line is easy to scroll past on a phone, and
  /// a select left sitting on the refused pick is the page saying a strategy is
  /// set that the file has never been told. The checkbox under it already does
  /// this — see `Check.tsx` — and the select does it now too.
  it("says so when the pick could not be saved, and keeps none of it", async () => {
    theSettings(TOLD, json({ error: "gone" }, 500));
    mountPane();

    await waitFor(() => expect(thePicker().value).toBe("Rebase"));
    fireEvent.change(thePicker(), { target: { value: "Merge" } });

    await waitFor(() => screen.getByText(/couldn't be saved/));

    expect(thePicker().value).toBe("Rebase");
  });
});

/// The page the credentials head, on the routes the app really gives it: the
/// settings pane in the middle, the conversations beside it, and a details pane
/// for whatever the path names.
function thePage(at = "/settings", devices: DevicesView = THE_DEVICES) {
  const queries = client();

  serving(
    whenever("/api/ui/settings", json(TOLD)),
    whenever("/api/ui/profiles", json(PROFILES)),
    whenever("/api/ui/repos", json(REPOS)),
    whenever("/api/ui/update", json("Current")),
    // The Devices card is drawn off a read of its own, so the page needs one to
    // draw it at all — what this file asks of it is where it stands, and what
    // it says is `devices.test.tsx`'s.
    whenever("/api/ui/devices", json(devices)),
    whenever("/api/ui/conversations", json(SIDEBAR)),
    whenever("/api/ui/conversations/archived", json(HIDING_ARCHIVED)),
    whenever("/api/ui/abandoned-roadmaps", json([])),
  );

  const history = createMemoryHistory();
  history.set({ value: at });

  return {
    ...render(() => (
      <QueryClientProvider client={queries}>
        <MemoryRouter history={history}>
          {/* Nested exactly as `App.tsx` nests them, out of the page's own
              `panes()` rather than written out again: the nesting is what keeps
              the middle pane up while the leaf under it changes, so a mount that
              flattened them would be testing a page the app does not build —
              and a list spelled out here would be a second opinion about where
              a card leads, which is the drift that has left a card opening the
              catch-all before. */}
          <Route path="/settings" component={SettingsPage}>
            {settingsPanes()}
          </Route>
          <Route path="*" component={() => <p>somewhere else</p>} />
        </MemoryRouter>
      </QueryClientProvider>
    )),
    history,
  };
}

/// A second Author, under a uuid of its own and with a token of its own, and
/// no display name — so its rows read as its git name.
const SECOND: AuthorSaved = {
  id: "b7e1d2c3-4a5b-4c6d-8e7f-90a1b2c3d4e5",
  display_name: "",
  name: "Toby Cohen",
  email: "toby@example.com",
  tokens: [
    {
      forge: GITHUB,
      saved: { last_four: "home", at: githubToken(TOLD.tokens)!.at },
    },
  ],
};

/// And the settings with both: the first Author named *Work* for its rows,
/// and the second on the end of the list.
const TWO: SettingsView = {
  ...TOLD,
  authors: [{ ...TOLD.authors[0]!, display_name: "Work" }, SECOND],
};

/// And the settings with an Author made on another device beside this one's,
/// as the one list holds it here: a record like any other, with no token on
/// this device yet.
const ELSEWHERE: SettingsView = {
  ...TOLD,
  authors: [
    TOLD.authors[0]!,
    {
      id: CLIENT.id,
      display_name: CLIENT.display_name,
      name: CLIENT.name,
      email: CLIENT.email,
      tokens: [],
    },
  ],
};

/// What a uuid minted in the page looks like: a version-4 one.
const MINTED = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

/// Pick a row of the Author dropdown, by what it reads as.
async function pickAuthor(label: string) {
  fireEvent.click(screen.getByRole("combobox", { name: "Author" }));
  fireEvent.click(await waitFor(() => screen.getByRole("option", { name: label })));
}

/// Pick `author`, press **Remove author**, and the card's own Remove.
async function removing(author: AuthorSaved) {
  await pickAuthor(author.name);
  await pickAuthor("Remove author");

  const asking = await waitFor(() => screen.getByRole("dialog"));
  fireEvent.click(
    [...asking.querySelectorAll("button")].find(
      (one) => one.textContent === "Remove",
    )!,
  );
}

describe("the authors", () => {
  /// **Remove author** asks once, naming the Author, and sends nothing until
  /// the card's own Remove is pressed.
  it("asks once before removing an Author", async () => {
    const fetching = serving(
      whenever("/api/ui/settings", json(TWO)),
      whenever(
        `/api/ui/authors/${SECOND.id}/remove`,
        json({ Removed: { unasked: [] } }),
        "POST",
      ),
    );
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await pickAuthor(SECOND.name);
    await pickAuthor("Remove author");

    const asking = await waitFor(() =>
      screen.getByRole("dialog", { name: `Remove ${SECOND.name}?` }),
    );
    const removals = () =>
      fetching.mock.calls.filter(([asked]) =>
        String(asked).endsWith("/remove"),
      );
    expect(removals()).toHaveLength(0);

    fireEvent.click(
      [...asking.querySelectorAll("button")].find(
        (one) => one.textContent === "Remove",
      )!,
    );

    await waitFor(() => expect(removals()).toHaveLength(1));
  });

  /// Refused while registered repos point at it, naming each with its device
  /// under the dropdown — where the human is looking when they pressed it —
  /// and the member that wasn't answering.
  it("names the repos a removal was refused over, with their devices", async () => {
    serving(
      whenever("/api/ui/settings", json(TWO)),
      whenever(
        `/api/ui/authors/${SECOND.id}/remove`,
        json({
          InUse: {
            repos: [
              { name: "askance", device: null },
              { name: "verkstead", device: "desk-pc" },
            ],
            unasked: ["laptop"],
          },
        }),
        "POST",
      ),
    );
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await removing(SECOND);

    await waitFor(() =>
      screen.getByText(
        /askance on this device and verkstead on desk-pc are still this author's/,
      ),
    );
    screen.getByText(/laptop wasn't answering, so its repos weren't checked/);
    screen.getByRole("combobox", { name: "Repoint them all to…" });
  });

  /// **Repoint them all to…** offers every other Author, and a pick sends the
  /// repoint for the one whose removal was refused.
  it("repoints them all to the Author picked, and then the removal goes", async () => {
    const fetching = serving(
      whenever("/api/ui/settings", json(TWO)),
      whenever(
        `/api/ui/authors/${SECOND.id}/remove`,
        json({
          InUse: {
            repos: [{ name: "verkstead", device: "desk-pc" }],
            unasked: [],
          },
        }),
        "POST",
      ),
      whenever(
        `/api/ui/authors/${SECOND.id}/repoint`,
        json({ Removed: { unasked: [] } }),
        "POST",
      ),
    );
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await removing(SECOND);

    const picker = (await waitFor(() =>
      screen.getByRole("combobox", { name: "Repoint them all to…" }),
    )) as HTMLSelectElement;
    expect([...picker.options].map((one) => one.value).filter(Boolean)).toEqual(
      [TWO.authors[0]!.id],
    );

    fireEvent.change(picker, { target: { value: TWO.authors[0]!.id } });

    await waitFor(() => {
      const sent = fetching.mock.calls.find(([asked]) =>
        String(asked).endsWith("/repoint"),
      );
      expect(sent).toBeDefined();
      expect(JSON.parse(String(sent![1]!.body))).toEqual({
        author: TWO.authors[0]!.id,
      });
    });
    await waitFor(() =>
      expect(screen.queryByText(/still this author's/)).toBeNull(),
    );
  });

  /// A repo the repoint was refused on is named with why, and the Author
  /// stays.
  it("names a repo live work kept from being repointed", async () => {
    serving(
      whenever("/api/ui/settings", json(TWO)),
      whenever(
        `/api/ui/authors/${SECOND.id}/remove`,
        json({
          InUse: {
            repos: [{ name: "verkstead", device: "desk-pc" }],
            unasked: [],
          },
        }),
        "POST",
      ),
      whenever(
        `/api/ui/authors/${SECOND.id}/repoint`,
        json({
          Unrepointed: {
            repos: [
              {
                repo: { name: "verkstead", device: "desk-pc" },
                why: { InUse: { on: ["rate-limiting"], beside: [] } },
              },
            ],
            unasked: [],
          },
        }),
        "POST",
      ),
    );
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await removing(SECOND);

    const picker = await waitFor(() =>
      screen.getByRole("combobox", { name: "Repoint them all to…" }),
    );
    fireEvent.change(picker, { target: { value: TWO.authors[0]!.id } });

    await waitFor(() =>
      screen.getByText(
        /verkstead on desk-pc wasn't repointed\. rate-limiting is still going on it\..*The author stays\./,
      ),
    );
  });

  /// An Author made on another device is a row of the dropdown like any
  /// other, with no machine on it, and picked it is edited with the same
  /// fields and removed with the same press: it is a record this device holds
  /// (ADR-0028).
  it("lists an author made on another device with no machine on it", async () => {
    theSettings(ELSEWHERE);
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    fireEvent.click(screen.getByRole("combobox", { name: "Author" }));
    expect(
      within(screen.getByRole("listbox"))
        .getAllByRole("option")
        .map((option) => option.textContent),
    ).toEqual([
      authorLabel(TOLD.authors[0]!),
      "Client",
      "Add author",
      "Remove author",
    ]);
    fireEvent.click(screen.getByRole("option", { name: "Client" }));

    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        CLIENT.email,
      ),
    );
    expect(screen.queryByText(/at home on/)).toBeNull();

    fireEvent.click(screen.getByRole("combobox", { name: "Author" }));
    screen.getByRole("option", { name: "Remove author" });
  });

  /// Two Authors with one name and email stay two, made on two devices and
  /// never merged: two rows, until somebody removes one.
  it("draws two authors with one name and email as two rows", async () => {
    const twice: SettingsView = {
      ...TOLD,
      authors: [
        TOLD.authors[0]!,
        { ...TOLD.authors[0]!, id: CLIENT.id, tokens: [] },
      ],
    };
    theSettings(twice);
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    fireEvent.click(screen.getByRole("combobox", { name: "Author" }));
    expect(
      within(screen.getByRole("listbox"))
        .getAllByRole("option", { name: authorLabel(TOLD.authors[0]!) }),
    ).toHaveLength(2);
  });

  /// An Author edited on another device redraws here on the `authors` Nudge
  /// this device announces once it has pulled the record — the fields the
  /// Git section draws are the settings read, which that Nudge reads again.
  it("redraws an author edited on another device on the authors nudge", async () => {
    let standing = ELSEWHERE;
    serving(
      whenever("/api/ui/settings", () => json(standing)()),
      whenever("/api/ui/authors", () => json(oneList(standing))()),
    );
    streaming();
    const queries = client();
    render(() => (
      <QueryClientProvider client={queries}>
        <GitPane back={vi.fn()} />
      </QueryClientProvider>
    ));
    const listening = listenForNudges(queries);
    stream().opens();

    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));
    await pickAuthor("Client");
    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        CLIENT.email,
      ),
    );

    standing = {
      ...ELSEWHERE,
      authors: ELSEWHERE.authors.map((one) =>
        one.id === CLIENT.id ? { ...one, email: "ada@new.example" } : one,
      ),
    };
    stream().nudges({ kind: "authors" } satisfies Nudge);

    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        "ada@new.example",
      ),
    );

    listening();
  });

  /// With one Author there is no dropdown, and so no way to remove it.
  it("offers no removal with one Author", async () => {
    theSettings(TOLD);
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    expect(screen.queryByRole("option", { name: "Remove author" })).toBeNull();
    expect(screen.queryByRole("combobox", { name: "Author" })).toBeNull();
  });

  /// One Author is the pane as it was before there could be two: no dropdown,
  /// no display name, and only a quiet way to a second.
  it("draws no dropdown with one Author", async () => {
    theSettings(TOLD);
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    expect(screen.queryByRole("combobox", { name: "Author" })).toBeNull();
    expect(screen.queryByLabelText("Display name")).toBeNull();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
      TOLD.git_author.name,
    );
    screen.getByRole("button", { name: "Add author" });
  });

  /// And none with no Author at all either, where there is nothing yet to add
  /// a second to.
  it("offers no Add author before there is a first", async () => {
    theSettings(UNSET);
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    expect(screen.queryByRole("button", { name: "Add author" })).toBeNull();
  });

  it("draws the dropdown with both once a second is added", async () => {
    theSettings(TOLD);
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    fireEvent.click(screen.getByRole("button", { name: "Add author" }));

    const pick = await waitFor(() =>
      screen.getByRole("combobox", { name: "Author" }),
    );
    expect(pick.textContent).toContain("New author");

    // Empty fields over the new one, and its token field open: there is no
    // token of its to keep.
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("");
    expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("");
    screen.getByLabelText("Token");
    screen.getByLabelText("Display name");

    // And the first in the rows by its git name, nobody having named it.
    fireEvent.click(pick);
    screen.getByRole("option", { name: TOLD.git_author.name });
    screen.getByRole("option", { name: "New author" });
    screen.getByRole("option", { name: "Add author" });
  });

  it("labels each row by its display name, falling back to the git name", async () => {
    theSettings(TWO);
    mountPane();

    const pick = await waitFor(() =>
      screen.getByRole("combobox", { name: "Author" }),
    );
    expect(pick.textContent).toContain("Work");

    fireEvent.click(pick);
    screen.getByRole("option", { name: "Work" });
    screen.getByRole("option", { name: SECOND.name });
  });

  it("fills the fields with the Author picked", async () => {
    theSettings(TWO);
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await pickAuthor(SECOND.name);

    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        SECOND.email,
      ),
    );
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(
      SECOND.name,
    );
    // Its display name empty, with the git name standing in as the example.
    expect(
      (screen.getByLabelText("Display name") as HTMLInputElement).placeholder,
    ).toBe(SECOND.name);
    screen.getByText(githubToken(SECOND.tokens)!.last_four);
  });

  /// What was typed about one Author was typed about that one: switching drops
  /// it rather than carrying it onto the next, and switching back finds the
  /// first as the server has it.
  it("does not carry unsaved edits onto another Author", async () => {
    const fetching = theSettings(TWO, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: "half-typed@" },
    });
    await pickAuthor(SECOND.name);

    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        SECOND.email,
      ),
    );

    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect((sent(fetching) as { git_author: unknown }).git_author).toEqual({
        id: SECOND.id,
        display_name: "",
        name: SECOND.name,
        email: SECOND.email,
      }),
    );

    await pickAuthor("Work");
    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        TOLD.git_author.email,
      ),
    );
  });

  /// A token saved under the second Author is sent under its uuid alone —
  /// which is what leaves the first's where it was — and the account GitHub
  /// verified it as is said under the second's fields and not the first's.
  it("saves a token under the second Author and names its login", async () => {
    const fetching = theSettings(TWO, json({
      ...SAVED,
      settings: TWO,
      verified: [{ forge: GITHUB, verified: { Account: { login: "toby" } } }],
    }));
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await pickAuthor(SECOND.name);
    fireEvent.click(await waitFor(() => screen.getByRole("button", { name: "Replace" })));
    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => screen.getByText(/GitHub says it's/));
    expect(screen.getByText("toby")).toBeTruthy();

    const edit = sent(fetching) as {
      git_author: { id: string };
      tokens: unknown;
    };
    expect(edit.git_author.id).toBe(SECOND.id);
    expect(edit.tokens).toEqual([
      { forge: GITHUB, token: { Set: { token: TOKEN } } },
    ]);

    // And nothing of it under the first.
    await pickAuthor("Work");
    await waitFor(() =>
      expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe(
        TOLD.git_author.email,
      ),
    );
    expect(screen.queryByText(/GitHub says it's/)).toBeNull();
  });

  /// **Add author** is the same fields over a uuid minted in the page, which
  /// the save names it by — a uuid the server does not hold, so a new Author.
  it("saves an added Author under a fresh uuid", async () => {
    const fetching = theSettings(TWO, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));

    await pickAuthor("Add author");
    await waitFor(() =>
      expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe(""),
    );

    fireEvent.input(screen.getByLabelText("Display name"), {
      target: { value: "Client" },
    });
    fireEvent.input(screen.getByLabelText("Name"), {
      target: { value: "Ada Lovelace" },
    });
    fireEvent.input(screen.getByLabelText("Email"), {
      target: { value: "ada@client.example" },
    });
    fireEvent.input(screen.getByLabelText("Token"), {
      target: { value: TOKEN },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => sent(fetching));
    const edit = sent(fetching) as {
      git_author: { id: string; display_name: string; email: string };
      tokens: unknown;
    };
    expect(edit.git_author.id).toMatch(MINTED);
    expect(TWO.authors.map((one) => one.id)).not.toContain(edit.git_author.id);
    expect(edit.git_author.display_name).toBe("Client");
    expect(edit.git_author.email).toBe("ada@client.example");
    expect(edit.tokens).toEqual([
      { forge: GITHUB, token: { Set: { token: TOKEN } } },
    ]);
  });

  /// And an Author added and never filled in is nobody: the rest of the form
  /// still saves, about the first Author as it stands.
  it("writes no Author for one added and left blank", async () => {
    const fetching = theSettings(TOLD, json(SAVED));
    mountPane();
    await waitFor(() => screen.getByLabelText("Email"));

    fireEvent.click(screen.getByRole("button", { name: "Add author" }));
    await waitFor(() => screen.getByRole("combobox", { name: "Author" }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(sent(fetching)).toMatchObject({
        git_author: TOLD.git_author,
        tokens: [],
      }),
    );
  });

  /// The card: with two it names them both, and a warning names the Author it
  /// is about.
  it("names every Author on the card", async () => {
    theSettings(TWO);
    const { container } = mountCard();

    expect((await theLine(container)).textContent).toBe(`Work, ${SECOND.name}`);
  });

  it("says on the card which Author is missing a token", async () => {
    theSettings({ ...TWO, authors: [TWO.authors[0]!, { ...SECOND, tokens: [] }] });
    const { container } = mountCard();

    expect((await theLine(container)).textContent).toBe(
      `No GitHub token for ${SECOND.name}`,
    );
  });
});

/// The three panes of the frame, in the order they are walked through.
function panes(container: ParentNode): HTMLElement[] {
  return [...container.querySelectorAll<HTMLElement>(`.${shell.panes} > section`)];
}

describe("the settings page", () => {
  /// The same frame the workbench stands on, with the settings where the
  /// Timeline is: the conversations ride along, and the third pane is what the
  /// path names.
  it("stands on the three panes, with the conversations beside it", async () => {
    const { container } = thePage();

    await drawn(container, `.${styles.gitCard} .${line.status}`);

    expect(panes(container).map((pane) => pane.getAttribute("aria-label"))).toEqual([
      "Conversations",
      "Settings",
      "Details",
    ]);
    // The list is the workbench's own, drawn by the same component: its rows are
    // there, and so is the gear at the head of it.
    await waitFor(() => screen.getByText(SIDEBAR[0]!.branch));
    expect(container.querySelector(`.${shell.panes}`)!.getAttribute("data-pane")).toBe(
      "middle",
    );
  });

  /// One page for everything the human configures: what Verkstead itself was
  /// told, and the two things a Conversation is settled against — in the reading
  /// order a fresh install needs them in.
  it("holds the credentials, the devices, the profiles and the repos", async () => {
    const { container } = thePage();

    const settings = panes(container)[1]!;

    // The repo names are on the New conversation menu as well as on this list,
    // so each list is waited for inside the pane it belongs to.
    await drawn(settings, `.${styles.gitCard}`);
    await drawn(settings, `.${devicesCard.devicesCard}`);
    await drawn(settings, `.${profileList.profiles} .${profileList.profile}`);
    await drawn(settings, `.${repoList.reposCard}`);

    expect(settings.querySelectorAll("h1")).toHaveLength(1);
    expect(
      settings.querySelectorAll(`.${profileList.profiles} .${profileList.profile}`),
    ).toHaveLength(PROFILES.length);
  });

  /// And the Devices under the Git section, where the Sandbox stood and the
  /// Language support before it: what Verkstead *is* — one machine, or one of a
  /// cluster — reads before anything of what it was told (ADR-0033), and what
  /// each of those machines is configured as is on its tab.
  ///
  /// **And no Sandbox card at all**, which is the other half of that: the build
  /// caches, the binds and the app-control line are each a fact about one
  /// machine, so the section they stood in is gone whole rather than left as a
  /// rump — and nothing of it is drawn twice. The instructions read straight
  /// under the devices now.
  it("draws the devices under the git section and above the repos, with no sandbox card", async () => {
    const { container } = thePage();

    const settings = panes(container)[1]!;

    const git = await drawn(settings, `.${styles.gitCard}`);
    const devices = await drawn(settings, `.${devicesCard.devicesCard}`);
    const told = await drawn(settings, `.${instructions.instructionsCard}`);
    const repos = await drawn(settings, `.${repoList.reposCard}`);

    expect(
      git.compareDocumentPosition(devices) & Node.DOCUMENT_POSITION_FOLLOWING,
      "the devices read third, straight under the git section",
    ).toBeTruthy();
    expect(
      devices.compareDocumentPosition(told) & Node.DOCUMENT_POSITION_FOLLOWING,
      "the instructions read next, under them",
    ).toBeTruthy();
    expect(
      devices.compareDocumentPosition(repos) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(settings.querySelectorAll(`.${devicesCard.devicesCard}`)).toHaveLength(1);

    // And nothing of the section that stood between them: the pane's parts are
    // on the tabs, so a card for them here would be the second place each is
    // drawn.
    expect(
      [...settings.querySelectorAll("h2")].map((title) => title.textContent),
    ).not.toContain("Sandbox");
  });

  /// The gear is what opened this pane, so it reads as the open one — which is
  /// what the cards under it say about themselves.
  it("reads the gear in the conversations as open", async () => {
    const { container } = thePage();

    const gear = await drawn<HTMLButtonElement>(
      container,
      'button[aria-label="Settings"]',
    );
    expect(gear.getAttribute("aria-pressed")).toBe("true");
    expect(gear.classList).toContain(button.open);
  });

  /// And the list beside the settings is the list: pressing a Conversation on it
  /// opens that Conversation, from here as from anywhere.
  it("opens a conversation from the pane beside it", async () => {
    const { container, history } = thePage();

    // A row is a Conversation and a device, the sidebar being merged from the
    // whole cluster — and this fixture is a lone device's (see `reaching.ts`).
    const at = `[data-row="${rowKey(null, SIDEBAR[0]!.id)}"]`;
    const row = await drawn<HTMLElement>(
      container,
      `${at} [role="button"], ${at} button`,
    );
    fireEvent.click(row);

    await waitFor(() =>
      expect(history.get()).toBe(`/conversations/${SIDEBAR[0]!.id}`),
    );
  });

  /// No way back out of the settings: the conversations are beside them at
  /// every width, so leaving is pressing one of them. The details pane's way
  /// back to the settings is unchanged — see below.
  it("draws no way back to the conversations", async () => {
    const { container } = thePage();

    const settings = panes(container)[1]!;
    await drawn(settings, `.${head.head}`);
    expect(settings.querySelector(`.${shell.paneBack}`)).toBeNull();
    expect(screen.queryByText(/Conversations/, { selector: "button" })).toBeNull();
  });

  /// The switch about this device came with the Repos it was on, and it keeps
  /// the head's line it had. The banner about this server came with it; where
  /// that sits is `update.test.tsx`'s.
  it("keeps the notifications switch on the pane head's line", async () => {
    const { container } = thePage();

    await drawn(container, `.${styles.gitCard} .${line.status}`);

    expect(
      container.querySelector(`.${head.head} .${notifications.notifications}`),
    ).not.toBeNull();
  });

  /// Every form on this page is a pane of its own now, so what the middle pane
  /// carries is the way into each of them and none of their fields. There is no
  /// modal left anywhere on it.
  it("carries no form at all until a pane is opened", async () => {
    const { container } = thePage();

    await drawn(container, `.${repoList.reposCard}`);

    const settings = panes(container)[1]!;
    expect(settings.querySelector("dialog")).toBeNull();
    expect(settings.querySelector("form")).toBeNull();
    expect(screen.queryByLabelText("Name")).toBeNull();
    expect(screen.queryByLabelText(/absolute path/i)).toBeNull();
    expect(panes(container)[2]!.textContent).toBe("");
  });
});

describe("the path a details pane stands at", () => {
  /// The card opens the pane by navigating to where that pane stands, so what is
  /// open survives a reload and can be linked to. It replaces rather than
  /// pushes: the details of the settings are places in a page rather than pages.
  it("opens the git section at /settings/git, replacing", async () => {
    const { container, history } = thePage();

    const face = await drawn<HTMLElement>(container, `.${styles.gitCard}`);
    fireEvent.click(face);

    await waitFor(() => expect(history.get()).toBe("/settings/git"));

    // Replaced rather than pushed: the settings' own entry is the one that was
    // written over, so Back leaves the settings rather than walking out of the
    // pane that was just opened.
    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  /// The devices — this machine and every other in its cluster, each with its
  /// own configuration on its tab — is the other pane a word names, and it opens
  /// the way the git section does. It took the Sandbox's slot on the page and
  /// the Sandbox's own word is gone, so this is the press that used to be that
  /// card's.
  it("opens the devices at /settings/devices, replacing", async () => {
    const { container, history } = thePage();

    const face = await drawn<HTMLElement>(
      container,
      `.${devicesCard.devicesCard}`,
    );
    fireEvent.click(face);

    await waitFor(() => expect(history.get()).toBe("/settings/devices"));

    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  /// And the one text every session is given, which opens the same way again.
  it("opens the instructions at /settings/instructions, replacing", async () => {
    const { container, history } = thePage();

    const face = await drawn<HTMLElement>(
      container,
      `.${instructions.instructionsCard}`,
    );
    fireEvent.click(face);

    await waitFor(() => expect(history.get()).toBe("/settings/instructions"));

    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  it("draws the box in the details pane, and reads its card as open", async () => {
    const { container } = thePage("/settings/instructions");

    await waitFor(() => screen.getByLabelText("Instructions"));

    const face = await drawn<HTMLElement>(
      container,
      `.${instructions.instructionsCard}`,
    );
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);
  });

  /// Every part of the sandbox in the details pane, under this device's own tab:
  /// the build caches' line, the field that adds a bind and the ceiling's box,
  /// with the Devices card reading as open. They were one pane of their own at
  /// `/settings/sandbox`, and the card that opened it is gone — so this is where
  /// the page as a whole says they are drawn once and here.
  it("draws the caches, the binds and the ceiling on the tab, and reads the devices card as open", async () => {
    const { container } = thePage("/settings/devices");

    await waitFor(() => screen.getByText(/build cache is in its plugin's settings/));
    await waitFor(() => screen.getByLabelText("Add a path"));
    await waitFor(() => screen.getByLabelText("How much one session may take"));

    const face = await drawn<HTMLElement>(
      container,
      `.${devicesCard.devicesCard}`,
    );
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);

    // And each of them once: the middle pane draws no part of the old section
    // beside the tab that now holds it.
    expect(screen.getAllByLabelText("Add a path")).toHaveLength(1);
  });

  it("draws the form in the details pane, and reads the card as open", async () => {
    const { container } = thePage("/settings/git");

    await waitFor(() => screen.getByLabelText("Name"));

    const face = await drawn<HTMLElement>(container, `.${styles.gitCard}`);
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);

    // In the third pane rather than over the page: the modal is gone.
    expect(panes(container)[2]!.querySelector("form")).not.toBeNull();
    expect(container.querySelector("dialog")).toBeNull();
  });

  /// A cold load of a details pane — a reload, or a link somebody kept — opens
  /// on that pane, which is the level a narrow window shows.
  it("opens on the details when the path names one", async () => {
    const { container } = thePage("/settings/git");

    await waitFor(() => screen.getByLabelText("Name"));
    expect(container.querySelector(`.${shell.panes}`)!.getAttribute("data-pane")).toBe(
      "details",
    );
  });

  /// The walk on a narrow window is settings ↔ detail, with the list collapsed
  /// beside both rather than a level above them: nothing on this page stands
  /// it expanded.
  it("walks settings and detail with the list collapsed beside both", async () => {
    const { container } = thePage();
    const frame = container.querySelector<HTMLElement>(`.${shell.panes}`)!;
    const list = panes(container)[0]!;

    const face = await drawn<HTMLElement>(container, `.${styles.gitCard}`);
    expect(frame.dataset.pane).toBe("middle");
    expect(list.hasAttribute("data-expanded")).toBe(false);

    fireEvent.click(face);
    await waitFor(() => expect(frame.dataset.pane).toBe("details"));
    expect(list.hasAttribute("data-expanded")).toBe(false);

    fireEvent.click(
      await drawn<HTMLButtonElement>(panes(container)[2]!, `.${head.back}`),
    );
    await waitFor(() => expect(frame.dataset.pane).toBe("middle"));
    expect(list.hasAttribute("data-expanded")).toBe(false);
  });

  /// And the way back out of it is a change of level rather than a navigation:
  /// what is open stays open, and the URL goes on saying so.
  it("walks back to the settings without closing the pane", async () => {
    const { container, history } = thePage("/settings/git");

    await waitFor(() => screen.getByLabelText("Name"));
    const details = panes(container)[2]!;
    fireEvent.click(details.querySelector<HTMLButtonElement>(`.${head.back}`)!);

    await waitFor(() =>
      expect(
        container.querySelector(`.${shell.panes}`)!.getAttribute("data-pane"),
      ).toBe("middle"),
    );
    expect(history.get()).toBe("/settings/git");
  });

  /// A Profile is the first thing on this page with an id of its own, so it is
  /// the first whose pane stands behind a segment: `profiles/` keeps the ids
  /// apart from the panes a word names beside them.
  it("opens a profile at /settings/profiles/:id, replacing", async () => {
    const { container, history } = thePage();

    const face = await drawn<HTMLElement>(
      container,
      `.${profileList.profiles} .${profileList.profile}`,
    );
    fireEvent.click(face);

    await waitFor(() =>
      expect(history.get()).toBe(`/settings/profiles/${PROFILES[0]!.id}`),
    );

    // Replaced rather than pushed, as every detail of the settings is: Back
    // leaves the settings rather than walking out of the pane just opened.
    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  /// The blank form stands where a filled one does: it is the same pane asked
  /// about a Profile that does not exist yet.
  it("opens the blank form at /settings/profiles/new, replacing", async () => {
    const { container, history } = thePage();

    const plus = await drawn<HTMLButtonElement>(
      panes(container)[1]!,
      'button[aria-label="Add a profile"]',
    );
    fireEvent.click(plus);

    await waitFor(() => expect(history.get()).toBe("/settings/profiles/new"));

    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  it("draws the filled-in form in the details pane, and reads the card as open", async () => {
    const { container } = thePage(`/settings/profiles/${PROFILES[0]!.id}`);

    await waitFor(() =>
      expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe(
        PROFILES[0]!.name,
      ),
    );

    const face = await drawn<HTMLElement>(
      container,
      `.${profileList.profiles} .${profileList.profile}`,
    );
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);

    // The paths and the agent type the card gave up, in the pane that has room
    // for them: the account's paths are the form's own fields.
    const details = panes(container)[2]!;
    const account = PROFILES[0]!.account;
    if (account.agent_type !== "Claude") {
      throw new Error("this fixture should be a Claude account");
    }
    expect(
      (screen.getByLabelText(/Claude directory/) as HTMLInputElement).value,
    ).toBe(account.paths.claude_dir);
    expect(details.textContent).toContain(account.agent_type);

    // In the third pane rather than over the page: the modal is gone.
    expect(details.querySelector("form")).not.toBeNull();
    expect(container.querySelector("dialog")).toBeNull();
  });

  /// The plus reads as open while the pane it opens stands, the way a card
  /// does: it is another thing in this pane that has been selected.
  it("draws the blank form at /settings/profiles/new, and reads the plus as open", async () => {
    const { container } = thePage("/settings/profiles/new");

    await waitFor(() =>
      expect((screen.getByLabelText(/^Name/) as HTMLInputElement).value).toBe(""),
    );

    const plus = await drawn<HTMLButtonElement>(
      panes(container)[1]!,
      'button[aria-label="Add a profile"]',
    );
    expect(plus.getAttribute("aria-pressed")).toBe("true");
    expect(plus.classList).toContain(button.open);
    expect(container.querySelector("dialog")).toBeNull();
  });

  /// The Repos are one card with one pane, named by a word like the settings
  /// above them: there is nothing under this page named by a Repo's id any more.
  it("opens the repos at /settings/repos, replacing", async () => {
    const { container, history } = thePage();

    const face = await drawn<HTMLElement>(
      panes(container)[1]!,
      `.${repoList.reposCard}`,
    );
    fireEvent.click(face);

    await waitFor(() => expect(history.get()).toBe("/settings/repos"));

    // Replaced rather than pushed, as every detail of the settings is: Back
    // leaves the settings rather than walking out of the pane just opened.
    history.back();
    await waitFor(() => expect(history.get()).toBe("/"));
  });

  /// What the card could not hold, in the pane that has the room for it — and
  /// the card reading as open while that pane stands, like every other card.
  it("lists the repos in the details pane, and reads the card as open", async () => {
    const { container } = thePage("/settings/repos");

    const details = panes(container)[2]!;
    await waitFor(() =>
      expect(details.textContent).toContain(FIRST_REPO.name),
    );
    for (const repo of REPOS) {
      expect(details.textContent).toContain(repo.name);
    }

    const face = await drawn<HTMLElement>(
      panes(container)[1]!,
      `.${repoList.reposCard}`,
    );
    expect(face.getAttribute("aria-pressed")).toBe("true");
    expect(face.classList).toContain(card.open);
  });

  /// A cold load of a profile's pane — a reload, or a link somebody kept —
  /// opens on that pane, which is the level a narrow window shows.
  it("opens on the details when the path names a profile", async () => {
    const { container } = thePage(`/settings/profiles/${PROFILES[0]!.id}`);

    await waitFor(() => screen.getByLabelText(/^Name/));
    expect(container.querySelector(`.${shell.panes}`)!.getAttribute("data-pane")).toBe(
      "details",
    );
  });

  /// The tabs on a strip, which is every button on it but the ghost **+** at
  /// the end: that one turns to nothing, so it carries no `aria-pressed` and is
  /// not one of them. What it opens is `devices.test.tsx`'s.
  function theTabs(strip: Element): HTMLElement[] {
    return [...strip.querySelectorAll("button")].filter((press) =>
      press.hasAttribute("aria-pressed"),
    );
  }

  /// A cold load of a device's tab opens the Devices pane with that tab
  /// showing: `/settings/devices/<device-id>` is one pane asked about one of
  /// the things on it, the way `/settings/plugins/<uuid>` is, and which tab is
  /// showing is read off that path rather than held beside it. This is the seam
  /// — that the page hands the pane what the path named — and which tab draws
  /// what is `devices.test.tsx`'s.
  it("opens the tab the path names on the devices pane", async () => {
    const member = A_CLUSTER.members[0]!.identity;
    const { container } = thePage(`/settings/devices/${member.device}`, A_CLUSTER);

    const strip = await drawn(
      panes(container)[2]!,
      '[role="group"][aria-label="The devices of this cluster"]',
    );

    const tabs = theTabs(strip);

    expect(tabs).toHaveLength(1 + A_CLUSTER.members.length);
    expect(
      tabs.map((tab) => tab.getAttribute("aria-pressed")),
      "the member's own tab, which is the second: this device's leads",
    ).toEqual(["false", "true", "false"]);
    expect(tabs[1]!.textContent).toBe(member.name);
  });

  /// And a segment naming no device of this cluster opens this device's tab,
  /// with the URL left exactly as it was: a URL is a record of what was picked
  /// rather than a promise that it is still there, so nothing navigates to put
  /// it right.
  it("opens this device's tab where the path names no device", async () => {
    const { container, history } = thePage("/settings/devices/nonsense", A_CLUSTER);

    const strip = await drawn(
      panes(container)[2]!,
      '[role="group"][aria-label="The devices of this cluster"]',
    );

    const tabs = theTabs(strip);

    expect(
      tabs.map((tab) => tab.getAttribute("aria-pressed")),
      "this device's own, which is the first",
    ).toEqual(["true", "false", "false"]);
    expect(tabs[0]!.textContent).toBe(A_CLUSTER.this.name);
    expect(history.get()).toBe("/settings/devices/nonsense");
  });

  /// A segment that is no uuid anything is saved under still names a Profile's
  /// pane, and the pane says the Profile is gone rather than drawing a form: the
  /// URL is a record of what was picked rather than a promise that it is still
  /// there.
  it("says the profile is gone where the path names one nothing is saved under", async () => {
    const { container } = thePage("/settings/profiles/nonsense");

    await drawn(container, `.${profileList.profiles} .${profileList.profile}`);
    await waitFor(() =>
      expect(panes(container)[2]!.textContent).toContain("That profile is gone."),
    );
    expect(screen.queryByLabelText(/^Name/)).toBeNull();
  });
});

/// The arithmetic alone, which knows nothing of the page: a path is a value, and
/// a value is cheaper to hold true here than through a mounted one. What the
/// page does with it is the two suites above.
describe("where a settings details pane stands", () => {
  it("puts an id behind a segment of its own, and a word beside it", () => {
    expect(pathTo("git")).toBe("/settings/git");
    expect(pathTo("devices")).toBe("/settings/devices");
    expect(pathTo("instructions")).toBe("/settings/instructions");
    expect(pathTo(opensProfile("77777777-7777-4777-8777-777777777777"))).toBe(
      "/settings/profiles/77777777-7777-4777-8777-777777777777",
    );
    expect(pathTo(opensProfile("new"))).toBe("/settings/profiles/new");
    expect(pathTo("repos")).toBe("/settings/repos");
  });

  it("reads back everything it writes", () => {
    for (const opening of [
      "git",
      "devices",
      "instructions",
      "repos",
      opensProfile("77777777-7777-4777-8777-777777777777"),
      opensProfile("new"),
    ] as const) {
      expect(openingAt(pathTo(opening))).toBe(opening);
    }
  });

  /// Which Profile an opening is about, asked of the opening rather than of the
  /// path — it is what says which card reads as open.
  it("says which profile an opening names, and which names none", () => {
    expect(profileOpened(opensProfile("77777777-7777-4777-8777-777777777777"))).toBe("77777777-7777-4777-8777-777777777777");
    expect(profileOpened(opensProfile("new"))).toBe("new");
    expect(profileOpened("git")).toBeNull();
    expect(profileOpened("repos")).toBeNull();
    expect(profileOpened(null)).toBeNull();
  });

  /// A Profile's uuid is not read apart: any one segment under the profiles
  /// names one, and a uuid nothing is saved under is the pane's to answer.
  it.each([["nonsense"], ["7"], ["7.5"]])(
    "reads /settings/profiles/%s as a profile's opening",
    (which) => {
      expect(openingAt(`/settings/profiles/${which}`)).toBe(opensProfile(which));
    },
  );

  /// The settings' own path opens nothing, and neither does anything that is
  /// not a path of ours — whatever it starts with.
  it.each([
    ["/settings"],
    ["/settings/"],
    ["/settings/nonsense"],
    ["/settings/git/extra"],
    ["/settings/profiles"],
    ["/settings/profiles/77777777-7777-4777-8777-777777777777/extra"],
    // Every one of these named a Repo's own pane or the form that registered
    // another, and the segment reaches nothing now: the Repos are the word
    // above, whole.
    ["/settings/repos/7"],
    ["/settings/repos/new"],
    ["/settings/repos/nonsense"],
    ["/settings/repos/7/extra"],
    // And the word the Sandbox stood at, retired beside them: every part of
    // that pane is drawn on the tab of the machine it is a fact about, so there
    // is no root section for a path to open (ADR-0033).
    ["/settings/sandbox"],
    ["/conversations/3/events/7"],
    ["/"],
  ])("opens nothing at %s", (path) => {
    expect(openingAt(path)).toBeNull();
  });
});

describe("the routes the fold retired", () => {
  /// Not redirected: the two paths were pages, and they are not pages any more.
  /// A redirect would be a third opinion about where the Repos live, kept alive
  /// for a bookmark nobody has.
  for (const path of ["/repos", "/profiles"]) {
    it(`answers with the no-such-page fallback at ${path}`, async () => {
      window.history.pushState({}, "", path);
      // Through `App`, so the gate around the router is asked about first: a
      // machine with the objective met is what leaves these paths falling to
      // the catch-all rather than to the wizard.
      serving(whenever("/api/ui/onboarding", json(SET_UP)), json([]));

      render(() => <App />);

      await waitFor(() => screen.getByText("There's no page at this address."));
    });
  }
});

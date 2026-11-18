//! What becomes of an archived conversation, on the settings page: what the
//! card says of it, what the checkboxes in its pane put on the wire, and the two
//! durations hanging off them.
//!
//! Two halves mounted apart, because that is what they are: a card in the middle
//! pane saying what happens and when, and the controls that change it in the
//! details pane it opens.
//!
//! Two rows and two kinds of press. A checkbox is its own save, because a box
//! that needed a second one is not a box; a duration is typed, so it waits for a
//! Save. Every one of those saves sends the whole of the settings edit — the
//! author as it stands, the token untouched and the other row where the read
//! left it — because the server writes both files in one request, and that is
//! what these check is not lost.
//!
//! And each duration is nested under its own checkbox, which is the page's
//! pattern for configuration that only means something while something else is
//! on: greyed and refusing input while its box is unticked, and taking input
//! once it is ticked. Both rows are checked for it, because the two of them fall
//! back the two different ways and so each is drawn in the other's state.
//!
//! The read is a fixture the server's own tests wrote, so what the page is drawn
//! from is the shape the endpoint really answers with: `settings.json` is the
//! Verkstead that has been told everything — trimming at five days and deleting
//! at ninety — and `settings-unset.json` is the one nobody has been to, which is
//! the trim on at three and the delete off at thirty.

import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import type { JSX } from "solid-js";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { CleanupView, SettingsSaved, SettingsView } from "../src/api/types";
import card from "../src/CardButton.module.css";
import check from "../src/Check.module.css";
import { CleanupCard, CleanupPane } from "../src/settings/Cleanup";
import styles from "../src/settings/Cleanup.module.css";
import settingsCard from "../src/settings/SettingsCard.module.css";
import { json, serving, whenever } from "./serving";
import told from "./fixtures/settings.json" with { type: "json" };
import unset from "./fixtures/settings-unset.json" with { type: "json" };

const TOLD = told as SettingsView;
const UNSET = unset as SettingsView;

/// The binds the fixture holds, as a save puts them back on the wire — every
/// section's save carries them, because one request writes the whole of
/// `config.yaml`.
const PATHS = {
  sandbox_binds: ["/var/cache/verkstead-node", "/var/cache/verkstead-cargo"],
};

/// And the memory ceiling as a save puts it back: the figure the fixture holds,
/// because every section's save carries it — one request writes the whole of
/// `config.yaml`, so a figure left out would be a figure cleared.
const CEILING = { session_memory_ceiling: "20G" };

/// The languages the fixture holds, as a save puts them back on the wire: the
/// two keys the page writes, per language the read listed — the installer's own
/// beside the ones Verkstead ships. Carried by every section for the reason the
/// paths are: one request writes the whole of `config.yaml`, so a list left out
/// would be a list emptied. See [`heldLanguages`].
///
/// Gleam's size is one the language pane itself draws no field for, nothing here
/// reading it — and it is sent all the same, because it is a key of that entry
/// whoever wrote it. Go's goes out empty, which is what a size nobody has
/// configured comes to: the default is the server's to say, not this form's.
const LANGUAGES = {
  languages: [
    { name: "rust", enabled: true, size: "50G" },
    { name: "go", enabled: true, size: "" },
    { name: "node", enabled: true, size: "" },
    { name: "python", enabled: true, size: "" },
    { name: "dotnet", enabled: true, size: "" },
    { name: "cpp", enabled: true, size: "50G" },
    { name: "jvm", enabled: true, size: "" },
    { name: "gleam", enabled: true, size: "8G" },
  ],
};

/// The rest of `config.yaml` as every save from this pane sends it: what the
/// read said, left exactly where it was.
const REST = {
  git_author: TOLD.git_author,
  github_token: "Keep",
  // The rules ride along as an action rather than a value: nothing this form
  // does says anything about them — see [`IgnoredCommentsEdit`].
  ignored_comments: "Keep",
  mcp_servers: "Keep",
  ...LANGUAGES,
  // And how much Verkstead runs at once, as the strings a form holds, with
  // the tick they stand under where the read left it — see [`heldAtOnce`].
  at_once: {
    roadmap_stages: "1",
    conversations: "2",
    stages_side_by_side: true,
  },
  conflict_resolution: TOLD.conflict_resolution,
  share_on_done: TOLD.share_on_done,
  ...PATHS,
  ...CEILING,
  // And the text every session is given, likewise: what is sent is what the
  // file holds afterwards, so a save that left it out would clear it.
  instructions: "Keep",
};

/// The same settings with the Cleanup somewhere else — what a save answers with,
/// and what a fixture of a box ticked is drawn from.
function cleaning(standing: SettingsView, cleanup: CleanupView): SettingsView {
  return { ...standing, cleanup };
}

/// One row of it moved, the other left where it was.
function step(
  standing: SettingsView,
  which: "trim" | "delete",
  moved: Partial<CleanupView["trim"]>,
): SettingsView {
  return cleaning(standing, {
    ...standing.cleanup,
    [which]: { ...standing.cleanup[which], ...moved },
  });
}

afterEach(() => {
  vi.unstubAllGlobals();
});

/// Whichever half of the section a test is about, over one query client: both
/// halves read the same two files, so a test mounting the pair is reading them
/// once, exactly as the page does.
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
    ...mounting(() => <CleanupCard open={open} press={press} />),
    press,
  };
}

/// The controls in the details pane, and what its way back asked for.
function mountPane() {
  const back = vi.fn();
  return { ...mounting(() => <CleanupPane back={back} />), back };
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
    verified: null,
    refused: [],
    refused_servers: [],
    refused_sizes: [],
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
    const face = container.querySelector<HTMLElement>(`.${styles.cleanupCard}`);
    expect(face, "expected the card to be drawn").not.toBeNull();
    return face!;
  });
}

/// The card's one line of how the section stands — waited for, as the card is.
async function theStatus(container: ParentNode): Promise<HTMLElement> {
  const face = await theCard(container);
  const line = face.querySelector<HTMLElement>(`.${settingsCard.status}`);
  expect(line, "expected the card to say how the section stands").not.toBeNull();
  return line!;
}

/// The two checkboxes, each by the words beside it.
function box(named: RegExp): HTMLInputElement {
  return screen.getByRole("checkbox", { name: named }) as HTMLInputElement;
}

const theTrim = () => box(/^Trim archived/);
const theDelete = () => box(/^Delete archived/);

/// And the two groups hanging off them, in the order the pane draws them.
function groups(container: ParentNode): HTMLFieldSetElement[] {
  const nested = Array.from(
    container.querySelectorAll<HTMLFieldSetElement>(`.${check.nested}`),
  );
  expect(nested.length, "expected a nested group under each box").toBe(2);
  return nested;
}

const trimGroup = (container: ParentNode) => groups(container)[0]!;
const deleteGroup = (container: ParentNode) => groups(container)[1]!;

describe("the card", () => {
  /// The shape of the whole section, said in the one line somebody scanning
  /// the page reads: nobody has to open anything for a trim to happen, and
  /// nothing is ever deleted for somebody who has not asked.
  it("says what happens to an archived conversation and when", async () => {
    theSettings(UNSET);
    const { container } = mountCard();

    const line = await theStatus(container);
    expect(line.textContent).toBe("Trim after 3 days · delete never");
    // And as a reading, not a warning: a Verkstead nobody has been to is
    // waiting on nobody.
    expect(line.classList).not.toContain(settingsCard.warn);
  });

  it("says the durations somebody chose", async () => {
    theSettings(TOLD);
    const { container } = mountCard();

    const line = await theStatus(container);
    expect(line.textContent).toBe("Trim after 5 days · delete after 90 days");
  });

  it("says so where the trim is switched off", async () => {
    theSettings(step(TOLD, "trim", { enabled: false }));
    const { container } = mountCard();

    const line = await theStatus(container);
    expect(line.textContent).toBe("Trim never · delete after 90 days");
  });

  /// The two numbers as they stand even where the delete arrives first: the
  /// clocks are independent, so that is a reading rather than a fault, and the
  /// card's line is too short to explain it — the pane is where the ordering
  /// is said, so the card says the durations and nothing more, and not as a
  /// warning.
  it("says the durations as they stand when the delete lands first", async () => {
    theSettings(step(TOLD, "delete", { days: 2 }));
    const { container } = mountCard();

    const line = await theStatus(container);
    expect(line.textContent).toBe("Trim after 5 days · delete after 2 days");
    expect(line.classList).not.toContain(settingsCard.warn);
    expect(screen.queryByText(/The delete comes first/)).toBeNull();
    expect(container.querySelector(`.${styles.ordering}`)).toBeNull();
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

describe("the cleanup as the pane draws it", () => {
  /// Where the boxes sit rather than whether anybody has touched them, which is
  /// what the two defaults falling the two different ways means.
  it("reads as trimming and not deleting where nothing has been configured", async () => {
    theSettings(UNSET);
    mountPane();

    await waitFor(() => expect(theTrim().checked).toBe(true));
    expect(theDelete().checked).toBe(false);
  });

  /// A duration nobody configured is the default drawn as a placeholder rather
  /// than as text somebody typed — the field says what will happen without
  /// claiming anybody chose it.
  it("draws a duration nobody configured as the placeholder", async () => {
    theSettings(UNSET);
    mountPane();

    const field = (await waitFor(() =>
      screen.getByLabelText(/before trimming/),
    )) as HTMLInputElement;

    expect(field.value).toBe("");
    expect(field.placeholder).toBe("3");
  });

  it("draws a duration somebody configured as the value", async () => {
    theSettings(TOLD);
    mountPane();

    const field = (await waitFor(() =>
      screen.getByLabelText(/before trimming/),
    )) as HTMLInputElement;

    expect(field.value).toBe("5");
  });

  /// The duration of a step that never happens means nothing yet, so it is
  /// greyed — and greyed rather than taken away, because a field that vanished
  /// would say the setting had.
  it("greys a duration while its box is unticked", async () => {
    theSettings(UNSET);
    const { container } = mountPane();

    await waitFor(() => expect(theDelete().checked).toBe(false));

    expect(deleteGroup(container).disabled).toBe(true);
    expect(screen.getByLabelText(/before deleting/).matches(":disabled")).toBe(
      true,
    );
    expect(
      screen.getAllByRole("button", { name: "Save" })[1]!.matches(":disabled"),
    ).toBe(true);

    // And the row that is on is untouched by the one that is off.
    expect(trimGroup(container).disabled).toBe(false);
    expect(screen.getByLabelText(/before trimming/).matches(":disabled")).toBe(
      false,
    );
  });

  /// The other row, in the other state: the trim is the one that is on by
  /// default, so switching it off is what greys its own duration.
  it("greys the trim's duration once its box is unticked", async () => {
    theSettings(step(TOLD, "trim", { enabled: false }));
    const { container } = mountPane();

    await waitFor(() => expect(theTrim().checked).toBe(false));

    expect(trimGroup(container).disabled).toBe(true);
    expect(screen.getByLabelText(/before trimming/).matches(":disabled")).toBe(
      true,
    );
  });

  /// A greyed group refuses input rather than only looking as though it would:
  /// the browser will not take the press at all, so nothing is saved.
  it("refuses a save from a greyed duration", async () => {
    const fetching = theSettings(UNSET);
    mountPane();

    await waitFor(() => expect(theDelete().checked).toBe(false));

    fireEvent.click(screen.getAllByRole("button", { name: "Save" })[1]!);

    expect(
      fetching.mock.calls.some(([, init]) => init?.method === "POST"),
      "a disabled press is no press",
    ).toBe(false);
  });

  /// And it takes input once the box above it is ticked.
  it("takes a duration where its box is ticked", async () => {
    theSettings(TOLD);
    const { container } = mountPane();

    await waitFor(() => expect(theDelete().checked).toBe(true));

    expect(deleteGroup(container).disabled).toBe(false);
    expect(screen.getByLabelText(/before deleting/).matches(":disabled")).toBe(
      false,
    );
  });
});

describe("changing the cleanup", () => {
  /// A checkbox is its own save. What goes with it is everything else in the
  /// file as it stands: one request writes both files, so a tick here must not
  /// be able to take the credentials or the other row with it.
  it("saves the moment the trim is unticked, and leaves the rest alone", async () => {
    const off = step(TOLD, "trim", { enabled: false });
    const fetching = theSettings(TOLD, json(answering(off)));
    mountPane();

    await waitFor(() => expect(theTrim().checked).toBe(true));
    fireEvent.click(theTrim());

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        cleanup: {
          trim: { enabled: false, days: "5" },
          // The row this press was not about, exactly as the read left it.
          delete: { enabled: true, days: "90" },
        },
      }),
    );

    // And the box follows the answer rather than the press.
    await waitFor(() => expect(theTrim().checked).toBe(false));
  });

  /// And a tick never commits a duration nobody pressed Save on.
  ///
  /// One request writes the whole file, so a tick has to say something about
  /// both durations — and what it says is what the server last gave it. Typing
  /// the `1` of a `10` and then reaching for the other row's box would
  /// otherwise save a one-day trim nobody asked for.
  it("sends the server's durations when a box is ticked, not what is typed", async () => {
    const fetching = theSettings(
      TOLD,
      json(answering(step(TOLD, "delete", { enabled: false }))),
    );
    mountPane();

    const field = await waitFor(() => screen.getByLabelText(/before trimming/));
    fireEvent.input(field, { target: { value: "1" } });

    fireEvent.click(theDelete());

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        cleanup: {
          // Five, which is what the server holds — not the `1` sitting unsaved
          // in the box.
          trim: { enabled: true, days: "5" },
          delete: { enabled: false, days: "90" },
        },
      }),
    );

    // And what was typed is still there to finish typing: the tick did not
    // commit it, so the field did not let go of it either.
    await waitFor(() => expect(theDelete().checked).toBe(false));
    expect(
      (screen.getByLabelText(/before trimming/) as HTMLInputElement).value,
    ).toBe("1");
  });

  it("saves the moment the delete is ticked on", async () => {
    const on = step(UNSET, "delete", { enabled: true });
    const fetching = theSettings(UNSET, json(answering(on)));
    mountPane();

    await waitFor(() => expect(theDelete().checked).toBe(false));
    fireEvent.click(theDelete());

    await waitFor(() =>
      expect(
        (sent(fetching) as { cleanup: { delete: unknown } }).cleanup.delete,
      ).toEqual({ enabled: true, days: "" }),
    );

    await waitFor(() => expect(theDelete().checked).toBe(true));
  });

  /// A duration is typed, so it waits for a press: nothing is committed while
  /// somebody is halfway through writing `30`.
  it("sends a duration only when it is saved", async () => {
    const sooner = step(TOLD, "trim", { days: 2, days_configured: true });
    const fetching = theSettings(TOLD, json(answering(sooner)));
    mountPane();

    const field = await waitFor(() => screen.getByLabelText(/before trimming/));
    fireEvent.input(field, { target: { value: "2" } });

    expect(
      fetching.mock.calls.some(([, init]) => init?.method === "POST"),
      "typing is not saving",
    ).toBe(false);

    fireEvent.click(screen.getAllByRole("button", { name: "Save" })[0]!);

    await waitFor(() =>
      expect(sent(fetching)).toEqual({
        ...REST,
        cleanup: {
          trim: { enabled: true, days: "2" },
          delete: { enabled: true, days: "90" },
        },
      }),
    );
  });

  /// Clearing a field asks for the default back, which is what an empty
  /// duration means to the server — and the placeholder is what says so.
  it("sends an empty duration for a field the human cleared", async () => {
    const fetching = theSettings(
      TOLD,
      json(answering(step(TOLD, "trim", { days: 3, days_configured: false }))),
    );
    mountPane();

    const field = await waitFor(() => screen.getByLabelText(/before trimming/));
    fireEvent.input(field, { target: { value: "" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Save" })[0]!);

    await waitFor(() =>
      expect(
        (sent(fetching) as { cleanup: { trim: { days: string } } }).cleanup.trim
          .days,
      ).toBe(""),
    );

    // And the field is the placeholder again, which is the answer being drawn
    // rather than what was typed.
    await waitFor(() =>
      expect((screen.getByLabelText(/before trimming/) as HTMLInputElement).placeholder).toBe("3"),
    );
  });

  /// A delete sooner than the trim is saved as it was typed and said back in
  /// words: the pane reports the ordering rather than refusing it.
  it("saves a delete sooner than the trim, and says what it means", async () => {
    const sooner = step(TOLD, "delete", { days: 2, days_configured: true });
    const fetching = theSettings(TOLD, json(answering(sooner)));
    mountPane();

    const field = await waitFor(() => screen.getByLabelText(/before deleting/));
    fireEvent.input(field, { target: { value: "2" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Save" })[1]!);

    await waitFor(() =>
      expect(
        (sent(fetching) as { cleanup: { delete: { days: string } } }).cleanup
          .delete.days,
      ).toBe("2"),
    );

    await waitFor(() => screen.getByText(/The delete comes first/));
  });

  /// And the ordering is only said where there is one: with the delete off there
  /// is nothing to arrive first, however small the number left in its field.
  it("says nothing about the ordering while the delete is off", async () => {
    theSettings(step(TOLD, "delete", { enabled: false, days: 2 }));
    mountPane();

    await waitFor(() => expect(theDelete().checked).toBe(false));
    expect(screen.queryByText(/The delete comes first/)).toBeNull();
  });

  it("says so when the save fails", async () => {
    const fetching = theSettings(TOLD, () =>
      Promise.resolve(
        new Response("nope", { status: 503, statusText: "Unavailable" }),
      ),
    );
    mountPane();

    await waitFor(() => expect(theTrim().checked).toBe(true));
    fireEvent.click(theTrim());

    await waitFor(() => screen.getByText(/couldn't be saved/));
    expect(sent(fetching)).toBeTruthy();
  });
});

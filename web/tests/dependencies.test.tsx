//! The wizard's first step: the three screens it is now — what to install, the
//! run installing it, and what is left to do by hand — and the eight tabs of
//! instructions on the last of them.
//!
//! Two halves, and they are asked about in two ways. **What is drawn** is put in
//! front of the component as a reading — the golden fixtures `cargo test` writes
//! out of the real endpoint, so what the step is drawn over is what the server
//! actually said. **What the instructions say** is a table of this side's own,
//! the same eight answers on every Verkstead, so it is read as the table it is:
//! a command that is wrong is wrong on every machine, and nothing has to be
//! mounted to catch it.
//!
//! Some of the readings here are made rather than served: a machine whose
//! `bwrap` will not run, the two platforms this runner is not, and the run that
//! ended with one row it could not install. Each is a fixture with a field moved
//! — see [`stating`] and [`landed`] — because what the wizard has to draw for one
//! is a fact about the page, while what the server says about it is a Rust test
//! in `crates/server/src/onboarding.rs` and asked about there.

import { fireEvent, render, waitFor } from "@solidjs/testing-library";
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query";
import { createSignal } from "solid-js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type {
  AppControl,
  Dependency,
  DependencyState,
  Distro,
  HarnessEntry,
  InstallState,
  OnboardingView,
  RunView,
  Seen,
} from "../src/api/types";
import { knowHarnesses } from "../src/harnesses";
import { Dependencies } from "../src/setup/Dependencies";
import { SetupPage } from "../src/setup/SetupPage";
import type { Instruction } from "../src/setup/instructions";
import { DISTROS, GUIDES, instructionFor } from "../src/setup/instructions";
import { SETUP_SCREEN, SETUP_STEP } from "../src/setup/steps";
import { json, serving, whenever } from "./serving";
import failed from "./fixtures/onboarding-failed.json" with { type: "json" };
import harnesses from "./fixtures/harnesses.json" with { type: "json" };
import fresh from "./fixtures/onboarding-fresh.json" with { type: "json" };
import installing from "./fixtures/onboarding-installing.json" with { type: "json" };
import partWay from "./fixtures/onboarding-part-way.json" with { type: "json" };

/// A bare Ubuntu machine: nothing installed at all, and so no step met.
const FRESH = fresh as OnboardingView;

/// And the same machine once what a session needs is on it: a sandbox, `git`
/// and one harness, with the other three and `gh` still absent.
const PART_WAY = partWay as OnboardingView;

/// A run going: three rows ticked, the password dialog still up, and nothing
/// behind it yet.
const INSTALLING = installing as OnboardingView;

/// And a run over with nothing to show for it: the dialog was dismissed, so
/// every row of that elevated unit failed in the machine's own words — with a
/// vendor's own installer under them that would not run, failed in its.
const FAILED = failed as OnboardingView;

/// The two paths this step talks to.
const INSTALL = "/api/ui/onboarding/install";
const CANCEL = "/api/ui/onboarding/install/cancel";

/// What a machine with unprivileged user namespaces switched off says when
/// `bwrap` is asked for a namespace — the line that names what to change, which
/// is why the row carries it rather than a sentence of the wizard's own.
const REFUSAL =
  "bwrap: No permissions to creating new namespace, likely because the kernel " +
  "does not allow non-privileged user namespaces";

/// And what `apt` says about a name no archive carries, which is what the run
/// puts on a row it could not install.
const UNPACKAGED = "E: Unable to locate package codex";

/// The same reading with one row's state replaced.
///
/// The states this step has to draw outnumber the readings the server writes
/// fixtures for, and the missing ones are a machine's rather than a page's: a
/// `bwrap` that would not run, and the sandbox row on the two platforms this
/// runner is not. Every arm of the server's own answer is asked about in Rust,
/// where a platform is a value; what is asked here is what the page draws when
/// one arrives.
function stating(
  reading: OnboardingView,
  dependency: Dependency,
  state: DependencyState,
): OnboardingView {
  return {
    ...reading,
    dependencies: reading.dependencies.map((row) =>
      row.dependency === dependency ? { ...row, state } : row,
    ),
  };
}

/// And with what the run has made of one row replaced, which is the other half
/// of what a row carries while an install is going.
function made(
  reading: OnboardingView,
  dependency: Dependency,
  install: InstallState,
): OnboardingView {
  return {
    ...reading,
    dependencies: reading.dependencies.map((row) =>
      row.dependency === dependency ? { ...row, install } : row,
    ),
  };
}

/// A row that is there, where which file it is, is not what the test is about
/// — the sandbox on the two platforms that have no program to find is exactly
/// this on the wire.
const THERE: DependencyState = { state: "Present", at: null, target: null };

/// One row as a run that installed it leaves it: on the machine, and with
/// nothing left on it for the run to say.
///
/// **Which is the server's rule rather than this helper's convenience**, and
/// the reason this is `Idle` even where the row is one the run *failed* and
/// somebody then installed by hand: a row the probe finds is a row the reading
/// carries nothing of the run on — see `installing` in
/// `crates/server/src/onboarding.rs`. A fixture that put a refusal beside a
/// present row would be this suite drawing a screen the server never sends.
function landed(
  reading: OnboardingView,
  dependency: Dependency,
): OnboardingView {
  return stating(
    made(reading, dependency, { install: "Idle" }),
    dependency,
    THERE,
  );
}

/// And one as a run that could not: still missing, with why on it.
function refused(
  reading: OnboardingView,
  dependency: Dependency,
  why: string,
): OnboardingView {
  return stating(
    made(reading, dependency, { install: "Failed", why }),
    dependency,
    { state: "Absent", trouble: null, seen: null },
  );
}

/// The same reading with the run on it replaced, or taken off.
function running(reading: OnboardingView, run: RunView | null): OnboardingView {
  return { ...reading, run };
}

/// A run that is over.
const OVER: RunView = {
  phase: "Done",
  status: "2 of 3 installed",
  done: 3,
  total: 3,
  cancelling: false,
};

/// The three rows [`INSTALLING`] ticked, all of them landed: what the reading
/// after a run that worked says.
const LANDED = running(
  landed(landed(landed(INSTALLING, "Sandbox"), "Git"), "Codex"),
  { ...OVER, status: "3 of 3 installed" },
);

/// And the same run with one row it could not install: the sandbox and `git`
/// landed, and this distribution has no package under the name Codex is.
const ONE_FAILED = running(
  refused(landed(landed(INSTALLING, "Sandbox"), "Git"), "Codex", UNPACKAGED),
  OVER,
);

/// A Mac, where the sandbox is Apple's own and there is nothing to install.
const A_MAC: OnboardingView = {
  ...stating(FRESH, "Sandbox", THERE),
  platform: "MacOs",
  distro: "MacOs",
};

/// And a Windows machine, where a session's boundary is an identity rather than
/// a program: the sandbox row is the local account Verkstead's sessions run as,
/// and this one has not got it.
const WINDOWS: OnboardingView = {
  ...stating(FRESH, "Sandbox", {
    state: "Absent",
    trouble: "there is no local account vk-0123456789ab for this Data Directory",
    seen: null,
  }),
  platform: "Windows",
  distro: "Windows",
};

/// The step alone, over a machine that stands as `machine` says — and with the
/// readings after it in the test's own hands, which is what the frame does for
/// it in the app.
///
/// A query client and no router: the presses this step makes are mutations, and
/// how often the reading is taken again is the frame's — see
/// `onboarding.test.tsx`.
function mount(machine: OnboardingView) {
  const onwards = vi.fn();
  const poll = vi.fn();
  const name = vi.fn();
  const [reading, setReading] = createSignal(machine);
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });

  // The frame in miniature: what a press of this step's own answers with is
  // handed to the query rather than back to the step, and the reading the step
  // is drawn over is whatever the query last held. See `SetupPage.tsx`, which
  // is the same sentence in the app.
  client.getQueryCache().subscribe((event) => {
    if (event.query.queryKey[0] === "onboarding" && event.query.state.data) {
      setReading(event.query.state.data as OnboardingView);
    }
  });

  return {
    ...render(() => (
      <QueryClientProvider client={client}>
        <Dependencies
          reading={reading()}
          onwards={onwards}
          poll={poll}
          name={name}
        />
      </QueryClientProvider>
    )),
    onwards,
    poll,
    name,
    /// The machine read again, which is what the frame hands down every few
    /// seconds.
    read: setReading,
  };
}

/// A row that is absent because the name was seen somewhere a session cannot
/// use it — which is a `PATH` to fix rather than a program to install.
function elsewhere(seen: Seen): DependencyState {
  return { state: "Absent", trouble: null, seen };
}

/// One row of the step.
function row(container: ParentNode, dependency: Dependency): HTMLElement {
  return container.querySelector<HTMLElement>(
    `[data-dependency="${dependency}"]`,
  )!;
}

/// Which rows are drawn at all, in the order they were drawn.
function drawn(container: ParentNode): Array<string | undefined> {
  return [
    ...container.querySelectorAll<HTMLElement>("[data-dependency]"),
  ].map((row) => row.dataset.dependency);
}

/// The box on one row, where it carries one.
function box(
  container: ParentNode,
  dependency: Dependency,
): HTMLInputElement | null {
  return row(container, dependency).querySelector<HTMLInputElement>(
    'input[type="checkbox"]',
  );
}

/// Every machine the commands can be for, in the order the select lists them.
function tabs(container: ParentNode): HTMLElement[] {
  return [...container.querySelectorAll<HTMLElement>("[data-distro]")];
}

/// And which one is chosen.
function showing(container: ParentNode): string | undefined {
  return container.querySelector("select")?.value;
}

/// Choose the machine the commands are for.
function choose(container: ParentNode, distro: Distro): void {
  const select = container.querySelector("select")!;

  select.value = distro;
  fireEvent.change(select);
}

/// What the run said about one row on the by-hand screen, once its Failed pill
/// is opened — which it is not, to begin with.
function said(container: ParentNode, dependency: Dependency): string | null {
  const failed = press(row(container, dependency), "Failed");

  expect(failed.getAttribute("aria-expanded")).toBe("false");
  expect(row(container, dependency).querySelector("[data-failed]")).toBeNull();

  fireEvent.click(failed);

  return (
    row(container, dependency).querySelector("[data-failed]")?.textContent ??
    null
  );
}

/// A press, by the words on it.
///
/// Found by its own words rather than by a role query, which is what every other
/// suite here does with a button that may not be there yet.
function press(container: ParentNode, words: string): HTMLButtonElement {
  return [...container.querySelectorAll("button")].find(
    (button) => button.textContent === words,
  )!;
}

/// The press onwards: *Next*, on the checkbox screen *Install N* for the rows
/// it would install, and on the by-hand screen *Skip* where it leaves a row a
/// run failed behind.
function onwards(container: ParentNode): HTMLButtonElement {
  return [...container.querySelectorAll("button")].find((button) =>
    /^(Next|Skip|Install \d+)$/.test(button.textContent ?? ""),
  )!;
}

/// The checkbox screen's way past the run, to the commands for everything
/// missing.
function byHand(container: ParentNode): void {
  fireEvent.click(press(container, "Install by hand instead"));
}

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe("the checkbox screen", () => {
  /// The two rows nothing can run without start ticked; which of the five
  /// harnesses somebody wants is theirs to say, and `gh` is a choice.
  it("ticks the sandbox and git, and leaves the harnesses and gh alone", () => {
    const { container } = mount(FRESH);

    expect(box(container, "Sandbox")!.checked).toBe(true);
    expect(box(container, "Git")!.checked).toBe(true);

    for (const row of [
      "Claude",
      "Codex",
      "Grok",
      "OpenCode",
      "Agy",
      "Gh",
    ] as const) {
      expect(box(container, row)!.checked).toBe(false);
    }

    // And nothing a session could start on is ticked yet: two of the three the
    // objective wants are there, and no harness is.
    expect(onwards(container).disabled).toBe(true);
  });

  it("releases Next once a harness is ticked, and holds it again when one is not", () => {
    const { container } = mount(FRESH);

    fireEvent.click(box(container, "Claude")!);
    expect(onwards(container).disabled).toBe(false);

    // And the gating rows are what they are called: taking git off is a machine
    // no session could start on again.
    fireEvent.click(box(container, "Git")!);
    expect(onwards(container).disabled).toBe(true);
  });

  /// The whole of what a row asks for is the box, so the name is what names it:
  /// a press anywhere on the row's head is a tick.
  it("labels the box with the row's own name", () => {
    const { container } = mount(FRESH);
    const label = row(container, "Git").querySelector("label")!;

    expect(label.textContent).toContain("git");
    expect(label.querySelector('input[type="checkbox"]')).toBe(
      box(container, "Git"),
    );
  });

  /// A row that is there keeps its mark: the box stands where the mark would
  /// be, and a row that has nothing to install has nothing to tick.
  it("keeps the mark on a row that is already there", () => {
    const { container } = mount(PART_WAY);
    const git = row(container, "Git");

    expect(git.dataset.state).toBe("Present");
    expect(git.querySelector('[aria-label="Done"]')).not.toBeNull();
    expect(box(container, "Git")).toBeNull();

    // And one that is missing carries a box in the same place.
    expect(box(container, "Codex")!.checked).toBe(false);
  });

  /// And the sandbox row on Windows is a box like any other: what it is about
  /// there is the account a session runs as, which the wizard can make.
  it("carries a box on the Windows sandbox row", () => {
    const { container } = mount(WINDOWS);
    const sandbox = row(container, "Sandbox");

    expect(sandbox.dataset.state).toBe("Absent");
    expect(box(container, "Sandbox")!.checked).toBe(true);
  });

  /// Three groups, each under its own label: the two rows nothing runs
  /// without, the five harnesses as tiles, and the rest.
  it("draws the rows in three groups, the harnesses as tiles", () => {
    const { container } = mount(FRESH);
    const group = (label: string) =>
      container.querySelector<HTMLElement>(`[data-group="${label}"]`)!;

    expect(drawn(group("Required"))).toEqual(["Sandbox", "Git"]);
    expect(drawn(group("An agent"))).toEqual([
      "Claude",
      "Codex",
      "Grok",
      "OpenCode",
      "Agy",
    ]);
    expect(drawn(group("Optional"))).toEqual(["Gh"]);

    expect(group("Required").querySelector("h3")!.textContent).toBe(
      "RequiredEvery session needs both.",
    );
    expect(group("An agent").querySelector("h3")!.textContent).toBe(
      "An agentAt least one",
    );

    // Each tile names the command a session launches.
    expect(row(container, "OpenCode").querySelector("code")!.textContent).toBe(
      "opencode",
    );
    expect(row(container, "Agy").querySelector("code")!.textContent).toBe(
      "agy",
    );
  });

  /// A word for what the box and the tick say, and nothing else: which file a
  /// row found is the hint screen's to say.
  it("pills a row Installed or Missing, with no path under it", () => {
    const { container } = mount(PART_WAY);
    const git = row(container, "Git");

    expect(git.textContent).toContain("Installed");
    expect(git.textContent).not.toContain("Missing");
    expect(row(container, "Gh").textContent).toContain("Missing");

    expect(container.querySelector("[data-where]")).toBeNull();
    expect(container.textContent).not.toContain("/machine/bin");
  });

  /// The press says what it will do.
  it("names the press for the rows it would install, and Next for none", () => {
    const { container } = mount(FRESH);

    fireEvent.click(box(container, "Claude")!);
    expect(onwards(container).textContent).toBe("Install 3");

    fireEvent.click(box(container, "Sandbox")!);
    expect(onwards(container).textContent).toBe("Install 2");

    const { container: there } = mount(PART_WAY);
    expect(onwards(there).textContent).toBe("Next");
  });

  /// And why it is held, as one line beside it rather than a paragraph.
  it("says why the press is held beside it, and not once it is not", () => {
    const { container } = mount(FRESH);
    const said = () =>
      container.textContent!.includes(
        "A sandbox, git, and one agent are needed.",
      );

    expect(said()).toBe(true);

    fireEvent.click(box(container, "Claude")!);
    expect(said()).toBe(false);
  });

  /// Somebody installing by hand wants the commands for everything missing,
  /// ticked or not — and nothing is started on the machine.
  it("opens the hint screen over every missing row without starting a run", () => {
    const fetching = serving(json(FRESH));
    const { container } = mount(PART_WAY);

    byHand(container);

    expect(drawn(container)).toEqual(["Codex", "Grok", "OpenCode", "Agy", "Gh"]);
    expect(tabs(container).length).toBeGreaterThan(0);
    expect(container.querySelector("progress")).toBeNull();
    expect(fetching).not.toHaveBeenCalled();

    // And Back is the ticks again.
    fireEvent.click(press(container, "Back"));
    expect(box(container, "Codex")).not.toBeNull();
  });

  /// Everything this screen used to carry about installing something by hand is
  /// the hint screen's now: what is asked for here is a tick.
  it("carries no tabs, no PATH list and no instruction", () => {
    const { container } = mount(FRESH);

    expect(tabs(container)).toHaveLength(0);
    expect(container.textContent).not.toContain("Read once");
    expect(container.textContent).not.toContain("/machine/bin");
    expect(container.textContent).not.toContain("apt install");
  });

  /// A `bwrap` that is installed and will not make a namespace says why in its
  /// own words, and the line naming the sysctl to set is the one worth reading
  /// — on the hint screen, where a row has the room for it.
  it("puts the failed run's own words under the sandbox row by hand", () => {
    const { container } = mount(
      stating(FRESH, "Sandbox", {
        state: "Absent",
        trouble: REFUSAL,
        seen: null,
      }),
    );

    expect(row(container, "Sandbox").querySelector("pre")).toBeNull();

    byHand(container);

    expect(row(container, "Sandbox").querySelector("pre")!.textContent).toBe(
      REFUSAL,
    );
  });

  /// And the Windows sandbox row's own reason, the same way.
  it("says why the Windows sandbox row is missing by hand", () => {
    const { container } = mount(WINDOWS);

    expect(row(container, "Sandbox").textContent).not.toContain(
      "there is no local account",
    );

    byHand(container);

    expect(row(container, "Sandbox").textContent).toContain(
      "there is no local account",
    );
  });
});

describe("the press that starts the run", () => {
  it("posts what is ticked and opens the install screen", async () => {
    const fetching = serving(
      whenever(INSTALL, json(INSTALLING), "POST"),
      json(FRESH),
    );
    const { container } = mount(FRESH);

    fireEvent.click(box(container, "Codex")!);
    fireEvent.click(onwards(container));

    await waitFor(() =>
      expect(container.querySelector("progress")).not.toBeNull(),
    );

    const [path, init] = fetching.mock.calls[0]!;
    expect(String(path)).toBe(INSTALL);
    expect(init?.method).toBe("POST");
    expect(JSON.parse(String(init?.body))).toEqual({
      dependencies: ["Sandbox", "Git", "Codex"],
    });
  });

  /// A machine with nothing to install is a machine to walk past: the step is
  /// met by what is already on it.
  it("goes straight on where nothing is ticked", () => {
    const fetching = serving(json(PART_WAY));
    const { container, onwards: pressed } = mount(PART_WAY);

    fireEvent.click(onwards(container));

    expect(pressed).toHaveBeenCalledTimes(1);
    expect(fetching).not.toHaveBeenCalled();
  });

  it("is refused while what a session needs would still be missing", () => {
    const { container, onwards: pressed } = mount(FRESH);

    fireEvent.click(onwards(container));
    expect(pressed).not.toHaveBeenCalled();
  });

  /// The server refuses a press the wizard should not have made — a second run
  /// while one is going, and a press after the wizard is over — and what it
  /// refuses in is the sentence to draw.
  it("says what the server refused, in the server's own words", async () => {
    serving(
      whenever(
        INSTALL,
        json({ error: "An install is already running." }, 409),
        "POST",
      ),
      json(FRESH),
    );
    const { container } = mount(FRESH);

    fireEvent.click(box(container, "Claude")!);
    fireEvent.click(onwards(container));

    await waitFor(() =>
      expect(container.textContent).toContain("An install is already running."),
    );
    // And the screen is where it was: nothing was started, so there is nothing
    // to watch.
    expect(container.querySelector("progress")).toBeNull();
  });
});

describe("the install screen", () => {
  /// A run that is going is the screen to be on whatever this device was left
  /// on: somebody pressed Next here a moment ago, or on the phone beside it.
  it("draws the bar, the count and the status line the server wrote", () => {
    const { container, name } = mount(INSTALLING);
    const bar = container.querySelector("progress")!;

    expect(name).toHaveBeenLastCalledWith("Installing");
    expect(bar.value).toBe(0);
    expect(bar.max).toBe(3);
    expect(container.querySelector("[data-count]")!.textContent).toBe(
      "0 of 3 installed",
    );
    expect(container.querySelector("[data-status]")!.textContent).toBe(
      "Waiting for the password dialog on ada-box…",
    );
  });

  /// The one moment of a run with something for the human to do, and it is
  /// somewhere else: the status goes in the callout, with where to answer it.
  it("puts the status in the callout while it asks, and on a line otherwise", () => {
    const { container, read } = mount(INSTALLING);
    const callout = () => container.querySelector("[data-asking]");

    expect(callout()!.textContent).toContain(
      "Waiting for the password dialog on ada-box…",
    );
    expect(callout()!.textContent).toContain(
      "Answer it on the machine Verkstead runs on, not here.",
    );

    read(
      running(INSTALLING, {
        ...OVER,
        phase: "Installing",
        status: "Installing bubblewrap, git",
        done: 0,
      }),
    );

    expect(callout()).toBeNull();
    expect(container.querySelector("[data-status]")!.textContent).toBe(
      "Installing bubblewrap, git",
    );
  });

  /// The ticked rows, and the word on the one the run is on. A row waiting its
  /// turn says nothing: the bar says how far the run has got.
  it("lists the ticked rows, Installing on the ones the run is on", () => {
    const { container, read } = mount(INSTALLING);

    expect(drawn(container)).toEqual(["Sandbox", "Git", "Codex"]);
    expect(row(container, "Sandbox").textContent).toContain("Installing");

    // The sandbox in, git under way, and Codex waiting its turn.
    read(
      running(made(landed(INSTALLING, "Sandbox"), "Codex", { install: "Idle" }), {
        ...OVER,
        phase: "Installing",
        done: 1,
      }),
    );

    expect(drawn(container)).toEqual(["Sandbox", "Git", "Codex"]);
    expect(row(container, "Sandbox").textContent).not.toContain("Installing");
    expect(
      row(container, "Sandbox").querySelector('[aria-label="Done"]'),
    ).not.toBeNull();
    expect(row(container, "Git").textContent).toContain("Installing");
    expect(row(container, "Codex").textContent).not.toContain("Installing");
  });

  /// Nothing onwards to press while a run goes: the screen moves on by itself.
  it("has Cancel as its only press", () => {
    const { container } = mount(INSTALLING);

    expect(
      [...container.querySelectorAll("button")].map(
        (button) => button.textContent,
      ),
    ).toEqual(["Cancel"]);
  });

  it("fills the bar as the run gets through it", () => {
    const { container, read } = mount(INSTALLING);

    read(running(INSTALLING, { ...OVER, phase: "Installing", done: 2 }));

    expect(container.querySelector("progress")!.value).toBe(2);
    expect(container.querySelector("[data-count]")!.textContent).toBe(
      "2 of 3 installed",
    );
  });

  it("posts the cancel, and reads cancelling until the unit under way is over", async () => {
    // The press cannot stop a package manager that is already unpacking, so
    // what it answers with is the run still going, with the cancel on it.
    const waiting = running(INSTALLING, {
      ...OVER,
      phase: "Installing",
      cancelling: true,
    });
    const fetching = serving(
      whenever(CANCEL, json(waiting), "POST"),
      json(INSTALLING),
    );
    const { container } = mount(INSTALLING);

    fireEvent.click(press(container, "Cancel"));

    await waitFor(() => expect(fetching).toHaveBeenCalled());
    expect(String(fetching.mock.calls[0]![0])).toBe(CANCEL);

    // And the button says what it is waiting for until the unit under way is
    // over.
    await waitFor(() =>
      expect(press(container, "Cancelling…")).not.toBeUndefined(),
    );
    expect(press(container, "Cancelling…").disabled).toBe(true);
  });

  /// Nobody is asked to press anything about a run they watched finish.
  it("moves the step on by itself when every ticked row landed", () => {
    const { container, read, onwards: pressed } = mount(INSTALLING);

    expect(pressed).not.toHaveBeenCalled();

    read(LANDED);

    expect(pressed).toHaveBeenCalledTimes(1);
    expect(container.querySelector("progress")).toBeNull();
  });

  /// And where one did not, the screen that says what to do about it — with
  /// that row alone on it, whatever else was ticked.
  it("opens the hint screen where a ticked row is still missing", () => {
    const { container, read, onwards: pressed } = mount(INSTALLING);

    read(ONE_FAILED);

    expect(pressed).not.toHaveBeenCalled();
    expect(drawn(container)).toEqual(["Codex"]);
    expect(said(container, "Codex")).toBe(UNPACKAGED);
    expect(container.querySelector("[data-detected]")!.textContent).toBe(
      "0 of 1 found",
    );
    // The sandbox and git landed and no agent did, so a session still could
    // not start.
    expect(onwards(container).disabled).toBe(true);
  });
});

describe("the hint screen", () => {
  /// The screen a reload lands back on, which is what the rows the run failed
  /// say: what was ticked is this device's and nowhere on the wire.
  function hinting(machine: OnboardingView) {
    localStorage.setItem(SETUP_SCREEN, "hints");

    return mount(machine);
  }

  it("draws the rows the run could not install, with the instruction under each", () => {
    const { container } = hinting(ONE_FAILED);

    expect(drawn(container)).toEqual(["Codex"]);
    expect(row(container, "Codex").textContent).toContain(
      "npm install -g @openai/codex",
    );
  });

  /// The password dialog dismissed: every row of that one elevated unit failed
  /// in whatever the platform refused it in, so the hint screen is all of them
  /// — and the vendor's own installer that ran after it is there beside them,
  /// in the line it printed rather than in the dialog's.
  it("draws every row a unit failed, with what each of them said", () => {
    const { container } = hinting(FAILED);

    expect(drawn(container)).toEqual(["Sandbox", "Git", "Claude"]);
    expect(said(container, "Sandbox")).toBe("Error: (-128) User canceled.");
    expect(said(container, "Claude")).toBe(
      "The installer could not reach the network.",
    );
    expect(container.querySelector("[data-detected]")!.textContent).toBe(
      "0 of 3 found",
    );
    expect(container.querySelector("[data-missing]")!.textContent).toBe(
      "3 still missing",
    );
  });

  it("chooses the machine this one says it is, and lists all nine", () => {
    const { container } = hinting(ONE_FAILED);

    expect(showing(container)).toBe("Ubuntu");
    expect(tabs(container).map((tab) => tab.dataset.distro)).toEqual([
      ...DISTROS,
    ]);
  });

  /// The list of tabs is a plain array, and a `Distro` is a union of strings
  /// that is gone by the time this runs: a machine left out of it has no tab
  /// at all, and nothing in the viewer would say so. `GUIDES` is the half the
  /// type checker holds exhaustive — a `Record<Distro, Guide>` — so the two
  /// are read against each other here.
  /// And the two Macs are drawn side by side. The strip scrolls on a phone, and
  /// the human reading it is the one the detection went wrong about — so the
  /// other Mac has to be the tab next door rather than the one past every
  /// Linux.
  it("lists the two Macs beside each other", () => {
    const { container } = hinting(ONE_FAILED);
    const drawn = tabs(container).map((tab) => tab.dataset.distro);

    expect(drawn.indexOf("MacOsIntel")).toBe(drawn.indexOf("MacOs") + 1);
  });

  it("lists every machine the server can say it is", () => {
    expect([...DISTROS].sort()).toEqual(Object.keys(GUIDES).sort());
  });

  /// An Intel Mac is not the other Mac: Homebrew's installer refuses it
  /// outright, so the line every `brew` row on the other tab stands on is not
  /// drawn here at all — and what is drawn instead is the one sentence saying
  /// why two tabs read *macOS*.
  it("opens the Intel Mac's own tab, with no Homebrew above it", () => {
    // The run that failed, read off the other Mac: the same rows left over,
    // and the machine underneath them saying which Mac it is.
    const { container } = hinting({
      ...ONE_FAILED,
      platform: "MacOs",
      distro: "MacOsIntel",
    });

    expect(showing(container)).toBe("MacOsIntel");
    expect(container.querySelector("[data-before]")).toBeNull();

    expect(container.textContent).toContain(
      "Homebrew no longer supports Intel Macs",
    );

    // And the rows are what a Mac with no package manager can be told: Apple's
    // own dialog for git, and a binary to unpack for the GitHub CLI.
    expect(GUIDES.MacOsIntel.rows.Git.command).toBe("xcode-select --install");
    expect(GUIDES.MacOsIntel.rows.Gh.command).toBeUndefined();
    expect(GUIDES.MacOsIntel.rows.Gh.link).toBe(
      "https://github.com/cli/cli/releases",
    );
    expect(GUIDES.MacOsIntel.rows.Gh.note).toContain("~/.local/bin");

    // And nothing on the tab is Homebrew's, which is the whole of what it is.
    for (const instruction of Object.values(GUIDES.MacOsIntel.rows)) {
      expect(instruction.command ?? "").not.toContain("brew");
      expect(instruction.alternative?.command ?? "").not.toContain("brew");
    }

    expect(GUIDES.MacOsIntel.before).toBeUndefined();
  });

  /// And the tab that is Homebrew's says nothing about Intel: the sentence is
  /// the other one's, drawn where this one draws Homebrew's line.
  it("says which Mac a tab is on the one that is not Homebrew's", () => {
    const { container } = hinting(ONE_FAILED);

    choose(container, "MacOs");

    expect(container.textContent).not.toContain(
      "Homebrew no longer supports Intel Macs",
    );

    expect(GUIDES.MacOs.about).toBeUndefined();
  });

  /// The detection is a guess off `/etc/os-release` — a derivative names its
  /// parent, and a machine nobody has heard of names nothing — so the other
  /// seven are a press away for the human who can see the machine.
  it("shows another machine's commands when it is chosen, and keeps it chosen", () => {
    const { container, read } = hinting(ONE_FAILED);

    choose(container, "Windows");

    expect(showing(container)).toBe("Windows");
    expect(row(container, "Codex").textContent).toContain("npm install -g");

    // And the machine read again, as it is every ten seconds, is not a reason
    // to put the human back on the one detected.
    read({ ...ONE_FAILED });

    expect(showing(container)).toBe("Windows");
  });

  /// Most of the Mac tab's commands are a `brew install`, so a Mac that
  /// reached this screen because Homebrew could not be installed needs the one
  /// line that gets it — drawn once above the rows rather than under each of
  /// the four that are one. It says the `brew` commands rather than all of
  /// them: Claude Code and Grok Build are their vendors' own installers here.
  it("draws the Mac's Homebrew above the rows, and no other tab's", () => {
    const { container } = hinting(ONE_FAILED);

    expect(container.querySelector("[data-before]")).toBeNull();

    choose(container, "MacOs");

    const before = container.querySelector("[data-before]")!;

    expect(before.textContent).toContain(
      "https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh",
    );
    expect(before.textContent).toContain("The brew commands below need Homebrew");
    expect(before.textContent).not.toContain("Every command below");
  });

  /// The leading install is the one to run, so the other way to get the same
  /// program stands behind a link naming where it comes from.
  it("keeps the alternative behind a link naming where it is from", () => {
    const { container } = hinting(FAILED);
    const claude = () => row(container, "Claude");

    expect(claude().textContent).toContain(
      "curl -fsSL https://claude.ai/install.sh | bash",
    );
    expect(claude().querySelector("[data-alternative]")).toBeNull();
    expect(claude().textContent).not.toContain("sudo npm install -g");

    fireEvent.click(press(claude(), "Or from npm"));

    expect(claude().querySelector("[data-alternative]")!.textContent).toContain(
      "sudo npm install -g @anthropic-ai/claude-code",
    );

    // And every command, the alternative's among them, is a line to copy.
    expect(
      [...claude().querySelectorAll("button")].filter(
        (button) => button.textContent === "Copy",
      ),
    ).toHaveLength(2);
  });

  /// A PATH read at startup is a PATH that does not have the directory this
  /// morning's install landed in, and the list itself is the server's own
  /// rather than a sentence about one: both are facts about this machine, so
  /// they are drawn once, in a box under the rows, whichever machine the
  /// commands are for.
  it("lists the PATH a session is given under the rows, and says it was read once", () => {
    const { container } = hinting(ONE_FAILED);
    const box = () => container.querySelector("[data-path]")!;
    const said = () =>
      [...container.querySelectorAll("p")].filter((line) =>
        line.textContent!.includes("Read once, when Verkstead starts."),
      );
    const path = () =>
      [...box().querySelectorAll("ol li code")].map(
        (entry) => entry.textContent,
      );

    expect(box().textContent).toContain("PATH");
    expect(said()).toHaveLength(1);
    expect(box().contains(said()[0]!)).toBe(true);
    expect(said()[0]!.textContent).toContain("started again");
    expect(path()).toEqual(ONE_FAILED.path);

    // Under the list of rows rather than above it.
    const rows = row(container, "Codex").parentElement!;
    expect(
      rows.compareDocumentPosition(box()) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    // The select is which machine the commands are for, which neither of those
    // is about: choosing another leaves them where they were.
    for (const distro of DISTROS) {
      choose(container, distro);

      expect(said()).toHaveLength(1);
      expect(path()).toEqual(ONE_FAILED.path);
    }
  });

  /// The count moves under somebody who is watching it: the page reads the
  /// machine again while they are in the other window installing.
  it("counts what has been found, and releases Next once the objective is met", () => {
    const { container, read, onwards: pressed, name } = hinting(ONE_FAILED);

    expect(name).toHaveBeenLastCalledWith("Install the Rest by Hand");
    expect(container.querySelector("[data-detected]")!.textContent).toBe(
      "0 of 1 found",
    );
    expect(onwards(container).disabled).toBe(true);

    read(landed(ONE_FAILED, "Codex"));

    expect(container.querySelector("[data-detected]")!.textContent).toBe(
      "1 of 1 found",
    );
    expect(container.querySelector("[data-missing]")!.textContent).toBe(
      "0 still missing",
    );

    fireEvent.click(onwards(container));
    expect(pressed).toHaveBeenCalledTimes(1);
  });

  /// One rule however the screen was reached: a sandbox, git and one agent.
  /// Waiting for every listed row would be waiting for `gh` and every harness
  /// once the screen was reached by hand.
  it("releases the press by the objective, not by every row it lists", () => {
    const { container, read } = mount(FRESH);

    byHand(container);

    expect(drawn(container)).toEqual([
      "Sandbox",
      "Git",
      "Claude",
      "Codex",
      "Grok",
      "OpenCode",
      "Agy",
      "Gh",
    ]);
    expect(onwards(container).disabled).toBe(true);

    read(landed(landed(FRESH, "Sandbox"), "Git"));
    expect(onwards(container).disabled).toBe(true);

    read(landed(landed(landed(FRESH, "Sandbox"), "Git"), "Grok"));
    expect(onwards(container).disabled).toBe(false);
    expect(container.querySelector("[data-detected]")!.textContent).toBe(
      "3 of 8 found",
    );
  });

  /// After a run, a press that leaves a row it failed behind is a skip, and
  /// says so; once nothing it failed is missing it is Next again.
  it("reads Skip after a run while a row it failed is still missing", () => {
    const { container, read, onwards: pressed } = hinting(
      running(
        refused(
          refused(landed(landed(INSTALLING, "Sandbox"), "Git"), "Codex", UNPACKAGED),
          "Claude",
          "The installer could not reach the network.",
        ),
        OVER,
      ),
    );

    expect(drawn(container)).toEqual(["Claude", "Codex"]);
    expect(onwards(container).textContent).toBe("Skip");
    expect(onwards(container).disabled).toBe(true);

    // Claude lands, which meets the objective with Codex still missing.
    read(
      running(
        refused(
          landed(landed(landed(INSTALLING, "Sandbox"), "Git"), "Claude"),
          "Codex",
          UNPACKAGED,
        ),
        OVER,
      ),
    );

    expect(onwards(container).textContent).toBe("Skip");
    expect(onwards(container).disabled).toBe(false);

    // And Codex too: nothing the run failed is left behind.
    read(
      running(
        landed(
          landed(landed(landed(INSTALLING, "Sandbox"), "Git"), "Claude"),
          "Codex",
        ),
        OVER,
      ),
    );

    expect(onwards(container).textContent).toBe("Next");

    fireEvent.click(onwards(container));
    expect(pressed).toHaveBeenCalledTimes(1);
  });

  /// From the link there was no run, so nothing is being skipped.
  it("reads Next by hand, whatever is still missing", () => {
    const { container } = mount(PART_WAY);

    byHand(container);

    expect(drawn(container)).toEqual(["Codex", "Grok", "OpenCode", "Agy", "Gh"]);
    expect(onwards(container).textContent).toBe("Next");
    expect(onwards(container).disabled).toBe(false);
  });

  /// Somebody copying commands into a terminal who reloads is put back where
  /// they were, over every row still missing — not on the ticks, there having
  /// been no run to fail one.
  it("lands a reload back on the screen opened by hand", () => {
    const first = mount(PART_WAY);
    byHand(first.container);
    first.unmount();

    const { container } = mount(PART_WAY);

    expect(drawn(container)).toEqual(["Codex", "Grok", "OpenCode", "Agy", "Gh"]);
    expect(onwards(container).textContent).toBe("Next");
  });

  /// And a device whose earlier run failed a row, which then chose to install
  /// by hand, reloads onto the by-hand list rather than onto the run's: every
  /// row missing, and nothing being skipped.
  it("lands a reload on the by-hand list, not the run's, after a run failed", () => {
    const first = mount(ONE_FAILED);
    byHand(first.container);
    const listed = drawn(first.container);
    first.unmount();

    const { container } = mount(ONE_FAILED);

    expect(drawn(container)).toEqual(listed);
    expect(listed.length).toBeGreaterThan(1);
    expect(onwards(container).textContent).toBe("Next");
  });

  /// A row lands where it was rather than leaving the list: the count is what
  /// moves, and a list that emptied itself would be a screen with nothing on it
  /// saying nothing had happened.
  it("keeps a row that lands, and ticks it", () => {
    const { container, read } = hinting(ONE_FAILED);

    read(landed(ONE_FAILED, "Codex"));

    expect(drawn(container)).toEqual(["Codex"]);
    expect(row(container, "Codex").dataset.state).toBe("Present");
  });

  /// Which is how a row nobody wants after all is unticked: the ticks are on
  /// the screen before this one.
  it("goes back to the ticks", () => {
    const { container } = hinting(ONE_FAILED);

    fireEvent.click(press(container, "Back"));

    expect(drawn(container)).toEqual([
      "Sandbox",
      "Git",
      "Claude",
      "Codex",
      "Grok",
      "OpenCode",
      "Agy",
      "Gh",
    ]);
    expect(box(container, "Codex")!.checked).toBe(true);
  });
});

describe("how often the step asks for the machine", () => {
  /// The bar and the status line are drawn from the reading, so the interval is
  /// how often that screen moves at all.
  it("asks for two seconds while a run is going", () => {
    const { poll } = mount(INSTALLING);

    expect(poll).toHaveBeenLastCalledWith(2_000);
  });

  /// And goes on asking on the hint screen, which is the one place the step
  /// stands met and there is still something to watch for.
  it("asks for the ordinary interval while a hinted row is missing, and lets go once it lands", () => {
    const { poll, read } = mount(INSTALLING);

    read(ONE_FAILED);
    expect(poll).toHaveBeenLastCalledWith(10_000);

    read(landed(ONE_FAILED, "Codex"));
    expect(poll).toHaveBeenLastCalledWith(null);
  });

  it("asks for nothing at all while somebody is ticking", () => {
    const { poll } = mount(FRESH);

    expect(poll).toHaveBeenLastCalledWith(null);
  });
});

/// Drawn on the hint screen, reached by hand: a row that is there has a path
/// to say once it has landed under somebody watching, and a row that is not
/// has where its name was seen.
describe("where each program was found", () => {
  /// The hint screen over every row a bare machine is missing, and then the
  /// machine read again once some of them have landed.
  function landing(machine: OnboardingView) {
    const mounted = mount(FRESH);

    byHand(mounted.container);
    mounted.read(machine);

    return mounted;
  }

  /// And over a machine as it is.
  function hinted(machine: OnboardingView) {
    const mounted = mount(machine);

    byHand(mounted.container);

    return mounted;
  }

  /// Which `claude` a session got is the whole of what this feature is about: a
  /// distribution's, too old to connect, and the human's own under
  /// `~/.local/bin` are the same tick and two different programs.
  it("draws the resolved path under a row that is there", () => {
    const { container } = landing(PART_WAY);
    const git = row(container, "Git").querySelector("[data-where]")!;

    expect(git.querySelector("[data-at]")!.textContent).toBe("/machine/bin/git");
    expect(git.querySelector("[data-target]")).toBeNull();
  });

  /// And the file at the end of the link, which is what the vendor's own
  /// installer leaves: the name a session resolved, and the version it really
  /// runs.
  it("draws the link's target after it where the two differ", () => {
    const { container } = landing(PART_WAY);
    const claude = row(container, "Claude").querySelector("[data-where]")!;

    expect(claude.querySelector("[data-at]")!.textContent).toBe(
      "/machine/bin/claude",
    );
    expect(claude.querySelector("[data-target]")!.textContent).toBe(
      "/home/you/.local/share/claude/versions/0.0.0/claude",
    );
  });

  /// A row that named no file has nothing to draw: the sandbox on a Mac is
  /// Apple's own rather than a program anybody went looking for.
  it("draws nothing under a row that named no file", () => {
    const { container } = landing(A_MAC);

    expect(row(container, "Sandbox").querySelector("[data-where]")).toBeNull();
  });

  /// A program on the server's own `PATH` that no session's holds: the human
  /// has it, and what is wanted is the directory on the `PATH` Verkstead is
  /// started with rather than another install.
  it("says where a name was seen when a session cannot reach it", () => {
    const { container } = hinted(
      stating(
        PART_WAY,
        "Codex",
        elsewhere({ seen: "Beyond", at: "/opt/foo/bin/codex" }),
      ),
    );
    const codex = row(container, "Codex");
    const note = codex.querySelector('[data-seen="Beyond"]')!;

    expect(codex.dataset.state).toBe("Absent");
    expect(note.textContent).toContain("/opt/foo/bin/codex");
    expect(note.textContent).toContain("isn't on the PATH a session gets");
  });

  /// A link into an install nothing binds, and one with nothing at the end of
  /// it: two different things to do about, so two different sentences.
  it("says where a link leads, and when it leads nowhere", () => {
    const { container } = hinted(
      stating(
        stating(
          PART_WAY,
          "Codex",
          elsewhere({
            seen: "Leading",
            at: "/home/you/.local/bin/codex",
            target: "/opt/codex/codex",
          }),
        ),
        "Grok",
        elsewhere({ seen: "Dangling", at: "/home/you/.local/bin/grok" }),
      ),
    );

    const leading = row(container, "Codex").querySelector(
      '[data-seen="Leading"]',
    )!;

    expect(leading.textContent).toContain("/home/you/.local/bin/codex");
    expect(leading.textContent).toContain("/opt/codex/codex");
    expect(leading.textContent).toContain("a session can't reach");

    const dangling = row(container, "Grok").querySelector(
      '[data-seen="Dangling"]',
    )!;

    expect(dangling.textContent).toContain("/home/you/.local/bin/grok");
    expect(dangling.textContent).toContain("nothing at the end of it");
  });

  /// And a `claude` that is the desktop app: a program the human really has
  /// that a session is not launched as, so the row says which of the two it is
  /// and goes on drawing the install under it.
  it("says when the name is the desktop app rather than the CLI", () => {
    const { container } = hinted(
      stating(
        WINDOWS,
        "Claude",
        elsewhere({
          seen: "Desktop",
          at: "C:\\Users\\you\\AppData\\Local\\AnthropicClaude\\app-1.2.3\\claude.exe",
        }),
      ),
    );
    const claude = row(container, "Claude");
    const note = claude.querySelector('[data-seen="Desktop"]')!;

    expect(claude.dataset.state).toBe("Absent");
    expect(note.textContent).toContain("AnthropicClaude");
    expect(note.textContent).toContain(
      "desktop app, not the command-line tool",
    );
    expect(note.textContent).toContain("installed separately");

    // And it names no command of its own, because the row's own instruction is
    // directly under it — which on the one tab this row can appear on leads
    // with Anthropic's installer and keeps npm as the alternative beneath it.
    // A command in the sentence would put the row's second choice above its
    // first.
    expect(note.textContent).not.toContain("npm install");
    expect(note.textContent).not.toContain("install.ps1");

    expect(GUIDES.Windows.harnesses.Claude.command).toBe(
      "irm https://claude.ai/install.ps1 | iex",
    );
    expect(GUIDES.Windows.harnesses.Claude.alternative?.command).toBe(
      "npm install -g @anthropic-ai/claude-code",
    );
  });

  /// And an `opencode` on the 1.x line: a program the human really has and no
  /// session can be started on, the port to opencode 2 having taken the 1.x
  /// backend with it. So the row says which release it found and goes on
  /// drawing the install that replaces it.
  it("says when the opencode found is the line before this one", () => {
    const { container } = hinted(
      stating(
        PART_WAY,
        "OpenCode",
        elsewhere({
          seen: "TooOld",
          at: "/usr/bin/opencode",
          version: "1.19.6",
        }),
      ),
    );
    const opencode = row(container, "OpenCode");
    const note = opencode.querySelector('[data-seen="TooOld"]')!;

    expect(opencode.dataset.state).toBe("Absent");
    expect(note.textContent).toContain("/usr/bin/opencode");
    expect(note.textContent).toContain("is opencode 1.19.6");
    expect(note.textContent).toContain("needs opencode 2");

    // And it names no command of its own: the row's own instruction is
    // directly under it, and that is a different line on each of the nine
    // tabs.
    expect(note.textContent).not.toContain("npm");
  });

  /// And a name on no `PATH` at all was seen nowhere: nothing is said under it
  /// but what to install.
  it("says nothing under a name that was seen nowhere", () => {
    const { container } = hinted(PART_WAY);
    const grok = row(container, "Grok");

    expect(grok.dataset.state).toBe("Absent");
    expect(grok.querySelector("[data-seen]")).toBeNull();
  });
});

describe("what each machine is told to run", () => {
  /// What each machine installs bubblewrap with — the five distributions whose
  /// package names are written down. *Other Linux* is not among them: what it
  /// gets is the generic list, because a command pasted from the wrong package
  /// manager is worse than a sentence.
  const BUBBLEWRAP: Partial<Record<Distro, string>> = {
    NixOs: "environment.systemPackages = [ pkgs.bubblewrap ];",
    Ubuntu: "sudo apt install bubblewrap",
    Fedora: "sudo dnf install bubblewrap",
    Debian: "sudo apt install bubblewrap",
    Arch: "sudo pacman -S bubblewrap",
  };

  /// And git, which every OS with a package manager has one for — and which
  /// both Macs lead with Apple's own dialog instead. Every Mac has a
  /// /usr/bin/git, and without the command line tools behind it that file is a
  /// stub that opens this dialog rather than running, so the line that gets a
  /// Mac a working git is the one that installs them.
  const GIT: Partial<Record<Distro, string>> = {
    MacOs: "xcode-select --install",
    MacOsIntel: "xcode-select --install",
    Windows: "winget install --id Git.Git",
    NixOs: "environment.systemPackages = [ pkgs.git ];",
    Ubuntu: "sudo apt install git",
    Fedora: "sudo dnf install git",
    Debian: "sudo apt install git",
    Arch: "sudo pacman -S git",
  };

  it("names an exact command for bubblewrap on every distribution that has one", () => {
    for (const [distro, command] of Object.entries(BUBBLEWRAP)) {
      expect(GUIDES[distro as Distro].rows.Sandbox.command).toBe(command);
    }

    // And says what is needed in words where there is no command to give.
    expect(GUIDES.OtherLinux.rows.Sandbox.command).toBeUndefined();
    expect(GUIDES.OtherLinux.rows.Sandbox.note).toContain("bubblewrap");
  });

  it("names an exact command for git on every OS that has a package manager", () => {
    for (const [distro, command] of Object.entries(GIT)) {
      expect(GUIDES[distro as Distro].rows.Git.command).toBe(command);
    }

    expect(GUIDES.OtherLinux.rows.Git.note).toContain("git");
  });

  /// And Homebrew's git is kept under Apple's dialog on the tab that has a
  /// brew, rather than instead of it: it is the git a developer's Mac usually
  /// runs, and it is a line to paste as much as the one above it is — so it is
  /// an instruction of its own with a copy button beside it.
  ///
  /// The Intel tab keeps nothing under its, there being no brew on that
  /// machine to install one with.
  it("keeps Homebrew's git under Apple's dialog on the Mac that has a brew", () => {
    expect(GUIDES.MacOs.rows.Git.alternative?.command).toBe("brew install git");
    expect(GUIDES.MacOs.rows.Git.alternative?.note).toBeTruthy();

    expect(GUIDES.MacOsIntel.rows.Git.alternative).toBeUndefined();

    // And both of them say what the git already on the machine is, which is
    // the whole of why the dialog leads.
    for (const mac of ["MacOs", "MacOsIntel"] as const) {
      expect(GUIDES[mac].rows.Git.note).toContain("/usr/bin");
      expect(GUIDES[mac].rows.Git.note).toContain("command line tools");
    }
  });

  it("names an exact command for each harness the OS packages", () => {
    for (const distro of DISTROS) {
      for (const harness of ["Claude", "OpenCode"] as const) {
        expect(GUIDES[distro].harnesses[harness].command).toBeTruthy();
      }
    }

    expect(GUIDES.MacOs.harnesses.OpenCode.command).toBe("brew install opencode");

    // And opencode 2's package on the Mac that has no Homebrew to install the
    // formula with: its vendor script installs the 1.x line and refuses 2.x,
    // so this row is npm's here as it is on every other tab — without the
    // sudo, this Mac's node being the human's own.
    expect(GUIDES.MacOsIntel.harnesses.OpenCode.command).toBe(
      "npm uninstall -g opencode-ai && npm install -g @opencode/cli",
    );
  });

  /// Both packages ship a program called `opencode` and npm refuses to
  /// overwrite one it did not install, so an install with `opencode-ai` still
  /// there lands nothing at all — which is why every tab that installs the
  /// package takes the old one off in front of it, and the wizard's own run
  /// does the same.
  it("takes opencode 1 off the machine before installing opencode 2", () => {
    for (const distro of DISTROS) {
      const opencode = GUIDES[distro].harnesses.OpenCode;

      // Homebrew's formula is already 2.x and `brew install` upgrades an
      // outdated install, and NixOS installs from its configuration rather
      // than from a command: neither names a package to remove.
      if (distro === "MacOs" || distro === "NixOs") {
        expect(opencode.command).not.toContain("opencode-ai");
        continue;
      }

      expect(opencode.command).toContain("@opencode/cli");
      expect(opencode.command).toMatch(/npm uninstall -g opencode-ai(;| &&)/);
      expect(opencode.command?.indexOf("uninstall")).toBeLessThan(
        opencode.command?.indexOf("install -g @opencode/cli") ?? 0,
      );
      expect(opencode.note).toContain("opencode 1");
    }
  });

  /// The `grok-cli` in nixpkgs is somebody else's agent and the one on npm is a
  /// proxy around claude-code: either would install a different program under
  /// the name a session launches. So Grok Build is xAI's own page on all nine
  /// tabs and a command on none of them.
  /// Nothing carries agy but Google's own installer, so that is the line on
  /// every tab: the shell script on the Linuxes and both Macs, the PowerShell
  /// one on Windows, and no alternative under either.
  it("gives the Antigravity CLI Google's installer on every one of them", () => {
    for (const distro of DISTROS) {
      const agy = GUIDES[distro].harnesses.Agy;

      expect(agy.command).toBe(
        distro === "Windows"
          ? "irm https://antigravity.google/cli/install.ps1 | iex"
          : "curl -fsSL https://antigravity.google/cli/install.sh | bash",
      );
      expect(agy.alternative).toBeUndefined();
      expect(agy.note).toContain(
        distro === "Windows" ? "%LOCALAPPDATA%\\agy\\bin" : "~/.local/bin",
      );
    }
  });

  it("gives Grok Build the vendor's page on every one of them", () => {
    for (const distro of DISTROS) {
      const grok = GUIDES[distro].harnesses.Grok;

      expect(grok.command).toBeUndefined();
      expect(grok.link).toBe("https://x.ai/cli");
    }
  });

  it("says where a binary has to land on the row it belongs to", () => {
    for (const distro of DISTROS) {
      // Where a session looks is the server's own list, drawn above the rows
      // from the wire — no tab says it. What a tab still says is where each
      // installer puts its binary, which on Windows is the same directory
      // under the name Windows gives it.
      expect(GUIDES[distro].harnesses.Claude.note).toContain(
        distro === "Windows" ? "%USERPROFILE%\\.local\\bin" : "~/.local/bin",
      );
    }
  });

  /// The whole of why this feature exists: a distribution's claude can be too
  /// old to connect — Ubuntu's under WSL was — so the install that stays
  /// current is what a row leads with, and the packaged one waits under it.
  it("leads Claude Code with the native installer on every tab", () => {
    for (const distro of DISTROS) {
      const claude = GUIDES[distro].harnesses.Claude;

      expect(claude.command).toBe(
        distro === "Windows"
          ? "irm https://claude.ai/install.ps1 | iex"
          : "curl -fsSL https://claude.ai/install.sh | bash",
      );

      // Both Macs are a tab with nothing under the row and nothing to say
      // about a PATH — the same instruction on either, `~/.local/bin` being on
      // the floor of both. See the test below, which is that row's own.
      if (distro === "MacOs" || distro === "MacOsIntel") continue;

      // And says the one thing the command cannot: which PATH has to name
      // where it landed, and that Verkstead reads that PATH once.
      expect(claude.note).toContain("PATH of the shell Verkstead is started");
      expect(claude.note).toContain("Start Verkstead again");

      // With this machine's own package kept under it rather than instead of
      // it: a line to paste, with a note of its own.
      expect(claude.alternative?.command).toBeTruthy();
      expect(claude.alternative?.note).toBeTruthy();
    }
  });

  /// And the Mac says nothing about a shell's PATH or a restart, because a Mac
  /// session's PATH is composed with the home's own ~/.local/bin at its head
  /// whichever way Verkstead was started — ADR-0016's *Macs*. Homebrew's
  /// claude-code cask was that row for as long as the Dock's PATH could not
  /// see that directory, and it is gone.
  it("says nothing about a shell's PATH on either Mac's Claude row", () => {
    for (const claude of [
      GUIDES.MacOs.harnesses.Claude,
      GUIDES.MacOsIntel.harnesses.Claude,
    ]) {
      expect(claude.command).toBe(
        "curl -fsSL https://claude.ai/install.sh | bash",
      );
      expect(claude.alternative).toBeUndefined();
      expect(claude.note).toContain("~/.local/bin");
      expect(claude.note).toContain("every Mac session's PATH");
      expect(claude.note).not.toContain("PATH of the shell");
      expect(claude.note).not.toContain("Start Verkstead again");
    }
  });

  /// And the name Homebrew kept it under is nowhere on the Mac's tab at all:
  /// a second install of the same program, and the one that goes stale. The
  /// other tabs still say `@anthropic-ai/claude-code`, which is npm's package
  /// and their row's alternative.
  it("names Homebrew's claude-code cask on no tab", () => {
    const said = (instruction: Instruction) => [
      instruction.command,
      instruction.note,
      instruction.alternative?.command,
      instruction.alternative?.note,
    ];

    for (const instruction of Object.values(GUIDES.MacOs.rows)) {
      for (const line of said(instruction)) {
        expect(line ?? "").not.toContain("claude-code");
      }
    }

    for (const distro of DISTROS) {
      for (const instruction of Object.values(GUIDES[distro].rows)) {
        for (const line of said(instruction)) {
          expect(line ?? "").not.toContain("--cask claude-code");
        }
      }

      for (const line of said(GUIDES[distro].before ?? {})) {
        expect(line ?? "").not.toContain("claude-code");
      }
    }
  });

  /// The Mac is the one tab whose every command wants the same thing first,
  /// and Homebrew is a thing Verkstead installs rather than a thing it assumes:
  /// a Mac reaches this screen at all when that install is what failed.
  it("names Homebrew's own line on the Mac's tab and on no other", () => {
    expect(GUIDES.MacOs.before?.command).toBe(
      '/bin/bash -c "$(curl -fsSL ' +
        'https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"',
    );
    expect(GUIDES.MacOs.before?.note).toContain("/opt/homebrew");

    for (const distro of DISTROS) {
      if (distro === "MacOs") continue;

      expect(GUIDES[distro].before).toBeUndefined();
    }
  });

  /// The sentence this step used to carry on all eight tabs, which said the
  /// vendor's installer put claude somewhere no session could look. A session
  /// looks wherever the server's own PATH names now, so nothing may say it.
  it("says on no tab that a session cannot look where the installer lands", () => {
    for (const distro of DISTROS) {
      for (const instruction of Object.values(GUIDES[distro].rows)) {
        for (const note of [instruction.note, instruction.alternative?.note]) {
          expect(note ?? "").not.toContain("isn't on the PATH a session gets");
          expect(note ?? "").not.toContain("which isn't on the PATH");
        }
      }
    }
  });

  /// The Windows sandbox row is an account rather than an install, and the
  /// wizard makes one: what this tab carries is the same thing by hand, for
  /// whoever is here because it could not.
  it("names the elevated command the Windows sandbox row is met by", () => {
    expect(GUIDES.Windows.rows.Sandbox.command).toBe(
      "verkstead session-account create",
    );
    expect(GUIDES.Windows.rows.Sandbox.note).toContain(
      "Ticking this row makes it",
    );
    expect(GUIDES.Windows.rows.Sandbox.note).toContain(
      "Run as administrator",
    );
  });

  /// And it names the Data Directory this server keeps, which is the one line
  /// on any of the eight tabs that is about this machine rather than about an
  /// operating system.
  ///
  /// **Because the verb resolves the platform's default without it.** An
  /// account is named after the directory whose sessions run as it, so a bare
  /// line pasted on a server keeping one of its own makes an account of a
  /// different name, leaves the row absent and says nothing about why — and the
  /// row gates the step, so that is the wizard stuck. Which is a server started
  /// from a terminal or a unit file, and that is precisely the one that reaches
  /// this screen: it had no way to raise the dialog.
  it("names this server's Data Directory in the Windows sandbox line", () => {
    expect(
      instructionFor("Windows", "Sandbox", "C:\\ProgramData\\verkstead")
        .command,
    ).toBe(
      'verkstead session-account create --data-dir "C:\\ProgramData\\verkstead"',
    );

    // And the bare line where the reading names no directory, that being the
    // best there is to offer rather than a reason to draw nothing.
    expect(instructionFor("Windows", "Sandbox", null).command).toBe(
      "verkstead session-account create",
    );

    // Every other row on that tab, and the same row on every other tab, is the
    // written-down answer and nothing to do with this server.
    expect(instructionFor("Windows", "Git", "C:\\elsewhere")).toEqual(
      GUIDES.Windows.rows.Git,
    );
    expect(instructionFor("Ubuntu", "Sandbox", "/var/lib/verkstead")).toEqual(
      GUIDES.Ubuntu.rows.Sandbox,
    );
  });
});

/// The whole page for these, because what is being asked about is the reading
/// arriving again: the screens are the step's and the interval that moves them
/// is the frame's.
describe("the step over the page's own interval", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  function page() {
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
    });

    return render(() => (
      <QueryClientProvider client={client}>
        <SetupPage />
      </QueryClientProvider>
    ));
  }

  it("ticks a row installed in another window within ten seconds, and advances only when pressed", async () => {
    // The bare machine first, and every read after it a machine somebody has
    // just installed what was missing on.
    serving(json(FRESH), json(PART_WAY));

    const { container } = page();

    await waitFor(() => expect(row(container, "Sandbox")).toBeTruthy());
    expect(row(container, "Sandbox").dataset.state).toBe("Absent");
    expect(onwards(container).disabled).toBe(true);

    await vi.advanceTimersByTimeAsync(10_000);

    await waitFor(() =>
      expect(row(container, "Sandbox").dataset.state).toBe("Present"),
    );
    expect(onwards(container).disabled).toBe(false);

    // And nothing has moved: a step that advanced under somebody's hands is a
    // page that changed while they were reading it.
    expect(localStorage.getItem(SETUP_STEP)).toBeNull();
    expect(
      container
        .querySelector('[data-step="dependencies"]')!
        .getAttribute("aria-current"),
    ).toBe("step");

    fireEvent.click(onwards(container));

    await waitFor(() =>
      expect(localStorage.getItem(SETUP_STEP)).toBe("accounts"),
    );
  });

  /// The press, the run, and the step moving on when the run is over: what the
  /// human does is tick and press once.
  it("presses once, watches the run, and opens the next step when it lands", async () => {
    serving(
      whenever(INSTALL, json(INSTALLING), "POST"),
      json(FRESH),
      json(LANDED),
    );

    const { container } = page();

    await waitFor(() => expect(box(container, "Codex")).toBeTruthy());
    fireEvent.click(box(container, "Codex")!);
    fireEvent.click(onwards(container));

    // The bar at nothing done of the three that were ticked, and the server's
    // own line under it.
    await waitFor(() =>
      expect(container.querySelector("progress")).not.toBeNull(),
    );
    expect(container.querySelector("[data-count]")!.textContent).toBe(
      "0 of 3 installed",
    );
    expect(container.querySelector("[data-status]")!.textContent).toBe(
      "Waiting for the password dialog on ada-box…",
    );

    // And the run lands two seconds later, with nobody pressing anything.
    await vi.advanceTimersByTimeAsync(2_000);

    await waitFor(() =>
      expect(localStorage.getItem(SETUP_STEP)).toBe("accounts"),
    );
  });
});

describe("the WSL row", () => {
  /// `reading` with the WSL row on the end of it, which is where a Windows
  /// server draws it — see `Machine::rows` in `crates/server/src/onboarding.rs`.
  /// None of the served fixtures is a Windows machine, so the row is put on.
  function wsl(
    reading: OnboardingView,
    state: DependencyState,
    install: InstallState = { install: "Idle" },
  ): OnboardingView {
    return {
      ...reading,
      dependencies: [
        ...reading.dependencies.filter((row) => row.dependency !== "Wsl"),
        { dependency: "Wsl", state, install },
      ],
    };
  }

  const NO_WSL: DependencyState = { state: "Absent", trouble: null, seen: null };
  const RESTART: DependencyState = { state: "Owed", owed: "Restart" };
  const NO_ANNEX: DependencyState = { state: "Owed", owed: "Annex" };
  const VIRTUALIZATION: DependencyState = {
    state: "Refused",
    barred: "Virtualization",
  };

  it("draws the row unticked on Windows, under the human's own words", () => {
    const { container } = mount(wsl(WINDOWS, NO_WSL));

    expect(drawn(container).at(-1)).toBe("Wsl");
    expect(row(container, "Wsl").textContent).toContain(
      "Linux development (WSL)",
    );
    expect(box(container, "Wsl")!.checked).toBe(false);
  });

  /// The served readings are a Linux's, and a Linux server draws no WSL row.
  it("is not drawn on a machine that is not Windows", () => {
    const { container } = mount(FRESH);

    expect(drawn(container)).not.toContain("Wsl");
  });

  /// It never holds the step up: a session on this machine needs none of it.
  it("leaves Next to what a session needs", () => {
    const { container } = mount(wsl(stating(WINDOWS, "Claude", THERE), NO_WSL));

    expect(onwards(container).disabled).toBe(false);
  });

  /// WSL answering after the restart is somebody who ticked the row once, and
  /// the poll that reads it is the whole of what ticks it.
  it("ticks itself once WSL answers with no Annex in it", () => {
    const { container, read } = mount(wsl(WINDOWS, NO_WSL));

    expect(box(container, "Wsl")!.checked).toBe(false);

    read(wsl(WINDOWS, NO_ANNEX));

    expect(box(container, "Wsl")!.checked).toBe(true);
  });

  it("draws the row refused with the reason and no box when virtualization is off", async () => {
    const fetching = serving(
      whenever(INSTALL, json(INSTALLING), "POST"),
      json(FRESH),
    );
    const { container } = mount(wsl(WINDOWS, VIRTUALIZATION));
    const refused = row(container, "Wsl");

    expect(box(container, "Wsl")).toBeNull();
    expect(refused.querySelector("[data-barred]")!.textContent).toContain(
      "Virtualization is off in this PC's firmware settings",
    );

    // And a press cannot carry it.
    fireEvent.click(box(container, "Claude")!);
    fireEvent.click(onwards(container));

    await waitFor(() => expect(fetching).toHaveBeenCalled());
    expect(JSON.parse(String(fetching.mock.calls[0]![1]?.body))).toEqual({
      dependencies: ["Sandbox", "Git", "Claude"],
    });
  });

  /// The run turned WSL on, and the restart that finishes it is the human's:
  /// the row lands on the hint screen with that instruction and no command.
  it("lands a restart owed on the hint screen with its own instruction", () => {
    const run: RunView = { ...OVER, phase: "Installing", done: 0, total: 1 };
    const { container, read } = mount(
      running(wsl(WINDOWS, NO_WSL, { install: "Installing" }), run),
    );

    read(running(wsl(WINDOWS, RESTART), { ...OVER, done: 1, total: 1 }));

    expect(drawn(container)).toEqual(["Wsl"]);
    expect(row(container, "Wsl").textContent).toContain(
      "Restart Windows to finish turning WSL on",
    );
    expect(row(container, "Wsl").querySelector("code")).toBeNull();
    expect(onwards(container).disabled).toBe(true);
  });

  /// And a server that cannot raise the dialog sends it there with both
  /// commands, the way it sends every other row.
  it("gives both commands on the hint screen where nothing could raise them", () => {
    localStorage.setItem(SETUP_SCREEN, "hints");

    const { container } = mount(
      wsl(WINDOWS, NO_WSL, {
        install: "Failed",
        why: "Verkstead has no way to ask this machine for a password.",
      }),
    );

    expect(drawn(container)).toContain("Wsl");
    expect(row(container, "Wsl").textContent).toContain(
      "wsl --install --no-distribution; wsl --update",
    );
  });
});

describe("what the WSL row is told to run", () => {
  it("turns WSL on and updates it on the Windows tab, as an administrator", () => {
    const windows = GUIDES.Windows.rows.Wsl;

    expect(windows.command).toBe(
      "wsl --install --no-distribution; wsl --update",
    );
    expect(windows.note).toContain("Run as administrator");
    expect(windows.note).toContain("restart Windows");
  });

  it("names no command on a tab that is not Windows", () => {
    for (const distro of DISTROS.filter((distro) => distro !== "Windows")) {
      expect(GUIDES[distro].rows.Wsl.command, distro).toBeUndefined();
    }
  });

  it("says to restart on every tab where the restart is owed", () => {
    for (const distro of DISTROS) {
      expect(
        instructionFor(distro, "Wsl", null, { state: "Owed", owed: "Restart" }),
        distro,
      ).toEqual({
        note: "Restart Windows to finish turning WSL on, then come back to this step.",
      });
    }
  });
});

/// A manifest's install that names no package, which is the whole of what
/// the commands-only cases below declare.
const NO_PACKAGES = { npm: null, brew: null, cask: null, nix: null };

describe("the Smart App Control warning", () => {
  /// `reading` with the machine's code-integrity state on it, which none of the
  /// served fixtures carries: they are a Linux's, and the setting is Windows'
  /// own.
  function guarded(
    reading: OnboardingView,
    app_control: AppControl | null,
  ): OnboardingView {
    return { ...reading, app_control };
  }

  /// The warning as it is drawn, or nothing where none is.
  function warning(container: ParentNode): HTMLElement | null {
    return container.querySelector<HTMLElement>("[data-app-control]");
  }

  /// Enforcing is the state this whole thing exists for: a session that cannot
  /// run what it builds, said in those words rather than in the policy's.
  it("says what enforcing means for a session, with no box to press", () => {
    const { container } = mount(guarded(WINDOWS, "Enforcing"));

    expect(warning(container)!.dataset.appControl).toBe("Enforcing");
    expect(warning(container)!.textContent).toContain(
      "Smart App Control is enforcing on this machine.",
    );
    expect(warning(container)!.textContent).toContain(
      "A session can't run an executable it builds here.",
    );
    expect(warning(container)!.querySelector("input")).toBeNull();
  });

  /// Evaluation blocks nothing today, and the line says so rather than reading
  /// as the state above: what makes it worth drawing at all is that Windows
  /// decides on its own whether to start enforcing it.
  it("words evaluation apart, as a machine that can cross into enforcing", () => {
    const { container } = mount(guarded(WINDOWS, "Evaluation"));

    expect(warning(container)!.dataset.appControl).toBe("Evaluation");
    expect(warning(container)!.textContent).toContain(
      "Smart App Control is evaluating on this machine.",
    );
    expect(warning(container)!.textContent).toContain("It blocks nothing today");
    expect(warning(container)!.textContent).toContain(
      "whether to start enforcing it",
    );
  });

  /// Neither state is a row, and neither is anything Next waits on: nothing
  /// here installs the setting and nothing here turns it off.
  it("leaves the rows and the press as they were", () => {
    const { container } = mount(guarded(stating(WINDOWS, "Claude", THERE), "Enforcing"));

    expect(drawn(container)).not.toContain("AppControl");
    expect(onwards(container).disabled).toBe(false);
  });

  /// And a machine with nothing to warn about says nothing, which is every Unix
  /// and every Windows box the human has turned the setting off on.
  it("says nothing where there is nothing to warn about", () => {
    expect(warning(mount(guarded(WINDOWS, null)).container)).toBeNull();
    expect(warning(mount(FRESH).container)).toBeNull();
  });
});

describe("a plugin's harness", () => {
  /// The stub harness an enabled Agent plugin declares, as the harness list
  /// says it: its name, its mark, its binary, and the command its manifest
  /// declares for the machine the server is on.
  const STUB = "a05b6f7c-8d9e-4fa0-9b1c-3d4e5f6a7b8c";

  const entry: HarnessEntry = {
    ...(harnesses as HarnessEntry[])[0]!,
    id: STUB,
    name: "Stub Harness",
    mark: '<svg xmlns="http://www.w3.org/2000/svg"/>',
    binary: "stub-harness",
    login: null,
    install: {
      instructions: "https://example.com/stub-harness",
      commands: ["npm install -g stub-harness"],
      ...NO_PACKAGES,
    },
  };

  /// A bare machine with the plugin's row drawn after the built-ins, the way
  /// the server draws it.
  const WITH_A_PLUGIN: OnboardingView = {
    ...FRESH,
    dependencies: [
      ...FRESH.dependencies.filter((row) => row.dependency !== "Gh"),
      {
        dependency: STUB,
        state: { state: "Absent", trouble: null, seen: null },
        install: { install: "Idle" },
      },
      ...FRESH.dependencies.filter((row) => row.dependency === "Gh"),
    ],
  };

  beforeEach(() =>
    knowHarnesses([...(harnesses as HarnessEntry[]), entry]),
  );
  afterEach(() => knowHarnesses(harnesses as HarnessEntry[]));

  it("is a tile among the harnesses, named as the list names it", () => {
    const { container } = mount(WITH_A_PLUGIN);
    const tile = row(container, STUB);

    expect(tile.textContent).toContain("Stub Harness");
    expect(tile.textContent).toContain("stub-harness");
    expect(box(container, STUB)!.checked).toBe(false);

    // One harness is enough, and this one is a harness like the rest.
    fireEvent.click(box(container, STUB)!);
    expect(onwards(container).disabled).toBe(false);
  });

  it("is told to run what its manifest declares, on every tab", () => {
    for (const distro of DISTROS) {
      const told = instructionFor(distro, STUB, null);

      expect(told.command).toBe("npm install -g stub-harness");
      expect(told.link).toBe("https://example.com/stub-harness");
    }
  });

  it("shows a line apiece where its manifest declares several", () => {
    knowHarnesses([
      ...(harnesses as HarnessEntry[]),
      {
        ...entry,
        install: {
          instructions: null,
          commands: ["npm install -g stub-harness  # global", "stub-harness --setup"],
          ...NO_PACKAGES,
        },
      },
    ]);

    const told = instructionFor("Ubuntu", STUB, null);

    expect(told.command).toBe("npm install -g stub-harness  # global\nstub-harness --setup");
  });

  it("links nothing but a web page, whatever its manifest says", () => {
    knowHarnesses([
      ...(harnesses as HarnessEntry[]),
      {
        ...entry,
        install: {
          instructions: "javascript:alert(1)",
          commands: ["stub-harness --setup"],
          ...NO_PACKAGES,
        },
      },
    ]);

    const told = instructionFor("Ubuntu", STUB, null);

    expect(told.link).toBeUndefined();
    expect(told.command).toBe("stub-harness --setup");
  });

  it("says so where its manifest declares nothing to run", () => {
    knowHarnesses([
      ...(harnesses as HarnessEntry[]),
      { ...entry, install: { instructions: null, commands: [], ...NO_PACKAGES } },
    ]);

    const told = instructionFor("Ubuntu", STUB, null);

    expect(told.command).toBeUndefined();
    expect(told.note).toBe("Its plugin doesn't say how to install it.");
  });

  /// A package its manifest names is said the way each tab says a
  /// built-in's: npm's with that tab's node, the nixpkgs line, a cask on the
  /// Mac with Homebrew — and on the Intel Mac, which has none, where its
  /// binary goes instead, under the link to its own instructions.
  it("is told its package the way each tab tells a built-in's", () => {
    const packaged = (install: Partial<HarnessEntry["install"]>) =>
      knowHarnesses([
        ...(harnesses as HarnessEntry[]),
        {
          ...entry,
          install: {
            instructions: "https://example.com/stub-harness",
            commands: [],
            ...NO_PACKAGES,
            ...install,
          },
        },
      ]);

    packaged({ npm: "@example/stub", nix: "stub" });

    expect(instructionFor("Ubuntu", STUB, null).command).toBe(
      "sudo npm install -g @example/stub",
    );
    expect(instructionFor("Arch", STUB, null).note).toContain("sudo pacman -S npm");
    expect(instructionFor("Windows", STUB, null).command).toBe(
      "npm install -g @example/stub",
    );
    expect(instructionFor("NixOs", STUB, null).command).toBe(
      "environment.systemPackages = [ pkgs.stub ];",
    );

    packaged({ cask: "stub" });

    expect(instructionFor("MacOs", STUB, null)).toEqual({
      command: "brew install --cask stub",
      note: "A cask rather than a formula.",
    });

    const intel = instructionFor("MacOsIntel", STUB, null);
    expect(intel.command).toBeUndefined();
    expect(intel.link).toBe("https://example.com/stub-harness");
    expect(intel.note).toContain("Stub Harness installs with Homebrew");
    expect(intel.note).toContain("~/.local/bin");
  });

  /// And Codex is one: its row's lines come from its manifest, as the
  /// server's harness list carries it, rather than from the tables.
  it("is how Codex is told what to run", () => {
    expect(instructionFor("Ubuntu", "Codex", null).command).toBe(
      "sudo npm install -g @openai/codex",
    );
    expect(instructionFor("NixOs", "Codex", null).command).toBe(
      "environment.systemPackages = [ pkgs.codex ];",
    );
    expect(instructionFor("Windows", "Codex", null).command).toBe(
      "npm install -g @openai/codex",
    );
  });
});

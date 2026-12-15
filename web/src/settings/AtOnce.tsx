//! How much Verkstead runs at once — the **Scheduling** section of the settings
//! page, whose limits are its **Concurrency** part: how many stages of one
//! roadmap may be under way together, and how many Conversations take a place
//! across the whole server.
//!
//! Two numbers and one card, rather than a field tucked inside a section about
//! something else — the question both answer is *how much of this machine does
//! Verkstead help itself to*, and there is more than one answer to it. They limit
//! different things and both are in force: the roadmap's is about how much of one
//! effort is open at once, and the server's is there for the machine, a stage
//! being a heavy build and a test run on hardware everything else shares.
//!
//! **And whether a roadmap fans out at all is the tick the first of them stands
//! under** — *Run stages side by side* — which is **off where nobody has said**,
//! unlike every other default in this section. In sequence a roadmap's branches
//! are one chain, every stage cut from the top of it and every join rebase moving
//! nothing, which is the cheaper of the two answers to be handed by a Verkstead
//! nobody has been to. It saves itself the moment it is pressed, the way the Git
//! pane's share-on-Done tick does, and what rides along with it is the numbers as
//! the *server* holds them rather than as the fields do — see [`heldAtOnce`]: a
//! tick pressed halfway through typing a limit writes the tick and nothing else.
//!
//! **Three and four where nobody has said the numbers**, which, side by side, is
//! a declared roadmap shaped like a fan getting on with its fan while no one
//! roadmap takes the whole server. Set the roadmap's to one and a declared
//! roadmap runs its stages one at a time in whatever order its declarations
//! allow; set the server's to one and Verkstead starts nothing by itself while
//! anything at all is running — which is what somebody reaches for on a machine
//! that is doing too much.
//!
//! **The roadmap's limit hangs off that tick**, so while stages run in sequence it
//! is drawn disabled, with the number still in it and a line beside it saying when
//! it applies: one at a time is the mode rather than a limit anybody chose, and a
//! field cleared on the human's behalf would throw away something they typed. The
//! card says the mode in the count's place for that same reason — *stages in
//! sequence · 4 conversations*, rather than a *1 stage* claiming somebody set a
//! one.
//!
//! **A place is taken by every stage that is under way, whatever it is doing**,
//! and a place on the server by every Conversation with a session running or a
//! driver registered — a grilling, a Review, a Tinker, another roadmap's stage
//! alike. A stage waiting on an answer and a stage waiting to join the chain are
//! both holding one, so a roadmap in sequence — or one set to a limit of one —
//! starts its next stage when the one before it settles and not before. That is
//! the human's own choice rather than an oversight, and the pane says it in a
//! line.
//!
//! **And the pane says how many of the server's places are taken as it was
//! drawn.** A server whose places are all held by stages waiting on answers
//! starts nothing more until one is answered, and a number nobody could see would
//! leave that looking like a stall. A reading rather than a setting: it is off the
//! same two registers a start is weighed against, as of the moment the page asked,
//! and it can stand above the limit — a press goes ahead over it and is counted
//! from then on.
//!
//! Two halves in two panes, like every section beside it: a card in the middle
//! pane saying how much runs at once, and the fields that change it in the
//! details pane it opens, at `/settings/scheduling`. Both read the one settings
//! query the rest of the page reads, and the save goes through the one settings
//! endpoint — so the author, the token and the rest ride along as they stand.
//!
//! One press per field, the way a duration on the Cleanup pane is saved: the
//! numbers are typed, so nothing is committed while somebody is halfway through
//! writing one. Either press sends both numbers and the tick with them, the page
//! having one request to write the whole file with. The tick is the one control
//! here that is its own press.
//!
//! **And these are the one pair of fields here the page itself refuses.** The
//! ignore rules can be turned down as well, but by the server, over a pattern it
//! could not compile. Everywhere else what cannot be read is the default asked for
//! back — an empty box, a word where a number goes — and that holds here too, for
//! the empty box. What does not is a number below one: what it asks for is a
//! roadmap, or a server, that never starts anything, and a page that quietly
//! turned it into three would be a page that saved something else. So the press is
//! refused and the line says what a number here can be.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import {
  Match,
  Show,
  Switch as Choose,
  createSignal,
  type JSX,
} from "solid-js";

import { Check, Nested } from "../Check";
import { PaneSticky } from "../Panes";
import { loadSettings, saveSettings } from "../api/client";
import type {
  AtOnceEdit,
  AtOnceView,
  SettingsEdit,
  SettingsSaved,
  SettingsView,
} from "../api/types";
import { useReading } from "../freshness";
import { Empty, ErrorLine, Note } from "../notices";
import { PaneHead } from "../workbench/PaneHead";
import {
  heldAtOnce,
  heldAuthor,
  heldCeiling,
  heldCleanup,
  heldPaths,
} from "./held";
import styles from "./AtOnce.module.css";
import { SettingsCard } from "./SettingsCard";

/// What the section is called, in the one place both panes read it from.
const TITLE = "Scheduling";

/// The settings as they stand, read once for the two panes that draw them — the
/// same read, by the same key, that every other section of this page makes.
///
/// **This device's own, whichever tab of the Devices section is open**: what
/// this section draws is the cluster's work settings and has no device in it, so
/// the call and the key are what they have always been — see `useSettings` in
/// `PathEditor.tsx`, which is the read a device's tab makes of that device.
function useSettings() {
  return useReading(() => ({
    queryKey: ["settings"],
    queryFn: () => loadSettings(null),
    freshness: { reconcile: "id" },
  }));
}

/// A count with the word it counts, so the line reads `1 stage` rather than
/// `1 stages`.
function counted(many: number, one: string): string {
  return `${many} ${one}${many === 1 ? "" : "s"}`;
}

/// What the card's line says of the roadmap's half: how many of its stages may
/// run together, or the mode in that count's place while they run in sequence.
///
/// The number is still there to be drawn while the tick is off — it is the limit
/// kept for when the tick goes back on — but a card saying *1 stage* would be
/// reading as a limit somebody chose, which is the one thing one at a time is
/// not.
function howMuchOfOneRoadmap(at: AtOnceView): string {
  return at.stages_side_by_side
    ? counted(at.roadmap_stages, "stage")
    : "stages in sequence";
}

/// How much Verkstead runs at once, as the card that opens the section.
export function AtOnceCard(props: {
  /// Whether the pane beside this is the one that is open.
  open: boolean;
  /// What pressing it does, which is opening that pane.
  press: () => void;
}): JSX.Element {
  const settings = useSettings();

  return (
    <Choose>
      <Match when={settings.isPending}>
        <Empty>Reading the settings…</Empty>
      </Match>
      <Match when={settings.isError}>
        <ErrorLine>
          The settings couldn't be read. {settings.error?.message}
        </ErrorLine>
      </Match>
      <Match when={settings.data?.at_once}>
        {(atOnce) => (
          <SettingsCard
            class={styles.atOnceCard}
            title={TITLE}
            open={props.open}
            press={props.press}
            status={`${howMuchOfOneRoadmap(atOnce())} · ${counted(
              atOnce().conversations,
              "conversation",
            )}`}
          />
        )}
      </Match>
    </Choose>
  );
}

/// Whether what has been typed is a number Verkstead would run on, and what is
/// wrong with it where it is not.
///
/// `null` for a field there is nothing to say about, which includes the empty one:
/// clearing it is how the default is asked for back, and there is nothing to
/// refuse in that.
///
/// `what` is what the number counts, because the line says it back: a floor
/// nobody can read is one somebody argues with.
function refused(typed: string, what: string): string | null {
  const said = typed.trim();

  if (said === "") {
    return null;
  }

  return /^\d+$/.test(said) && Number(said) >= 1
    ? null
    : `That isn't a whole number of ${what}. Use one or more, or leave it empty for the default.`;
}

/// And the fields that change it, which is the details pane the card opens.
///
/// Two fields and a press each. There is no Cancel: a details pane is left by
/// opening something else or by the way back a narrow window draws, and what was
/// typed and never saved goes with it.
export function AtOncePane(props: {
  /// The way back to the settings, which is the pane this one was entered from.
  back: () => void;
}): JSX.Element {
  const queries = useQueryClient();
  const settings = useSettings();

  // What has been typed into each field, or `null` while nothing has — a field
  // follows the server until somebody touches it, as the build cache's size does.
  const [stagesTyped, setStagesTyped] = createSignal<string | null>(null);
  const [serverTyped, setServerTyped] = createSignal<string | null>(null);

  const told = (): SettingsView | undefined => settings.data;
  const atOnce = (): AtOnceView | undefined => told()?.at_once;

  /// What one field holds: what was typed, else the number somebody configured,
  /// else nothing at all — because a limit nobody chose is drawn as the
  /// placeholder underneath rather than as text in the box.
  const held = (
    limit: number | undefined,
    configured: boolean | undefined,
    typed: string | null,
  ) => typed ?? (configured ? String(limit) : "");

  const stages = () =>
    held(
      atOnce()?.roadmap_stages,
      atOnce()?.roadmap_stages_configured,
      stagesTyped(),
    );
  const conversations = () =>
    held(
      atOnce()?.conversations,
      atOnce()?.conversations_configured,
      serverTyped(),
    );

  /// Where the side-by-side tick stands, which is off until somebody has been
  /// here — the read's answer rather than a signal of this page's, the way the
  /// Git pane's share-on-Done tick is: a box shows where things stand rather
  /// than where somebody pressed, so only an answer arriving moves it.
  const sideBySide = () => atOnce()?.stages_side_by_side ?? false;

  /// What is wrong with what is in each box, where anything is: the one refusal
  /// on this page that is the page's own rather than the server's.
  const stagesTrouble = () => refused(stages(), "stages");
  const serverTrouble = () => refused(conversations(), "conversations");

  /// Both fields as the page holds them, typed numbers and all, which is what
  /// either press sends: one request writes the whole of `config.yaml`, so the
  /// field this press is not about rides along as it stands on screen.
  const both = (): AtOnceEdit => ({
    roadmap_stages: stages().trim(),
    conversations: conversations().trim(),
    // And the tick the first of them stands under, where it stands: a save that
    // said nothing about it would untick it, one request writing the whole of
    // `config.yaml`. The tick commits itself, so where it stands is the read.
    stages_side_by_side: sideBySide(),
  });

  /// What a save from this pane carries, given what it has to say about the
  /// limits: everything else in both files as it stands.
  ///
  /// One place that knows it, rather than one per control to fall out of step —
  /// the fields' Save and the tick's own press both go through here, as the Git
  /// pane's checkbox and select go through its `beside`.
  const beside = (at_once: AtOnceEdit): SettingsEdit => ({
    // The rest of both files as they stand: the endpoint writes them whole,
    // so a section left out would be a section emptied.
    git_author: heldAuthor(told()),
    // Untouched. This form has no business with the credentials, and a
    // blank token field read as *clear this* is exactly what `Keep` is
    // here to stop.
    tokens: [],
    // And what becomes of an archived Conversation — see [`heldCleanup`].
    cleanup: heldCleanup(told()),
    conflict_resolution: told()?.conflict_resolution ?? "Merge",
    share_on_done: told()?.share_on_done ?? false,
    // And the paths as they stand — see [`heldPaths`].
    ...heldPaths(told()),
    // And the ceiling one session is bounded at — see [`heldCeiling`].
    session_memory_ceiling: heldCeiling(told()),
    // And the text every session is given, left where it is: it is one
    // record for the whole cluster, and a form that sent the text it last
    // read could write it back over a newer one — see [`InstructionsEdit`].
    instructions: "Keep",
    // And the ignore rules left exactly where they are. Alone among the
    // settings they travel as an action rather than a value: this form has
    // nothing to say about them, and one that spoke for them could have its
    // own save refused over a pattern it never showed anybody — see
    // [`IgnoredCommentsEdit`].
    ignored_comments: "Keep",
    // And the declared MCP servers, for the reason beside it: they are the
    // other setting that travels as an action, and a section that spoke for
    // them could have its own save refused over a name somebody hand-edited
    // into the file weeks ago — see [`McpServersEdit`].
    mcp_servers: "Keep",
    // And the one thing this form is about — see [`both`] for what the fields'
    // press sends and [`flipping`] for what the tick's does.
    at_once,
  });

  /// What the answer to any save from here does: the fields follow it from then
  /// on, and the page is told what both files now hold.
  const landed = (saved: SettingsSaved) => {
    // What was typed goes, because the answer is now what the fields follow.
    setStagesTyped(null);
    setServerTyped(null);

    // The save's answer *is* a fresh read of both files, so a second read
    // would learn nothing and could only disagree with what is on screen.
    queries.setQueryData(["settings"], saved.settings);
  };

  const save = useMutation(() => ({
    mutationFn: (at_once: AtOnceEdit) => saveSettings(null, beside(at_once)),
    onSuccess: landed,
  }));

  /// The tick's own save, which is its own press — the way the Git pane's
  /// share-on-Done checkbox saves itself.
  ///
  /// The numbers it carries are the *server's* rather than the fields' — see
  /// [`heldAtOnce`]. A tick pressed halfway through typing a limit would
  /// otherwise commit the `5` of a `50` somebody thought better of, and a press
  /// that is not the limit's Save has no business writing the limit. It would
  /// have the page's own refusal to get past as well, over a number this press
  /// was never about.
  ///
  /// And the answer puts the fields back on what the file holds — [`landed`] is
  /// the fields' own save's as well — so nothing is left in a box claiming to
  /// have been saved. Which matters most here: a tick going off greys the
  /// roadmap's field, and a half-typed number greyed out is one nobody can
  /// finish.
  ///
  /// A mutation of its own rather than the fields', so a save the tick could not
  /// make is said under the tick that made it.
  const flipping = useMutation(() => ({
    mutationFn: (stages_side_by_side: boolean) =>
      saveSettings(
        null,
        beside({ ...heldAtOnce(told()), stages_side_by_side }),
      ),
    onSuccess: landed,
  }));

  /// A press on either field, which sends both as the page holds them — and is
  /// refused while either of them holds a number nothing could be run at, this
  /// one request being what writes them both.
  const commit = (ev: SubmitEvent) => {
    ev.preventDefault();

    if (stagesTrouble() !== null || serverTrouble() !== null) {
      return;
    }

    save.mutate(both());
  };

  return (
    <>
      <PaneSticky>
        <PaneHead back={{ to: "Settings", go: props.back }} title={TITLE} />
      </PaneSticky>

      <Choose>
        <Match when={settings.isPending}>
          <Empty>Reading the settings…</Empty>
        </Match>
        <Match when={settings.isError}>
          <ErrorLine>
            The settings couldn't be read. {settings.error?.message}
          </ErrorLine>
        </Match>
        <Match when={atOnce()}>
          {(set) => (
            // The limits are the Concurrency part of Scheduling: under a
            // heading of their own, so what else is said about when work runs
            // has a part of its own to stand in beside them.
            <section class={styles.part}>
              <h3>Concurrency</h3>
              <form class={styles.atOnce} onSubmit={commit}>
                {/* The one thing about these numbers a human cannot work out from
                  them: which work is counted. A stage nobody is waiting on and a
                  stage waiting on an answer take a place alike, so a roadmap — or
                  a whole server — can be holding all of them without anything
                  running. */}
                <Note>
                  Every stage under way holds a place, even one waiting on you,
                  as does every conversation with a session or run going. A
                  change applies from the next start, and stops nothing.
                </Note>

                {/* Whether a roadmap fans out at all, which the limit under it
                  hangs off. Its own press: the tick is the answer, so there is
                  nothing half-written for a Save to wait for. */}
                <div class={styles.mode}>
                  <Check
                    label="Run stages side by side"
                    on={sideBySide()}
                    disabled={flipping.isPending}
                    flip={(on) => flipping.mutate(on)}
                  />
                </div>

                <Show when={flipping.isError}>
                  <ErrorLine class={styles.failure}>
                    The settings couldn't be saved. {flipping.error?.message}
                  </ErrorLine>
                </Show>

                {/* The limit, hanging off that tick: while stages run in
                  sequence it is not consulted, so the browser greys it and
                  refuses it for nothing — and the number stays in the box,
                  because it is the limit the roadmap goes back to. */}
                <Nested on={sideBySide()}>
                  <label for="at-once-roadmap-stages">
                    Stages of one roadmap at once
                  </label>
                  <div class={styles.field}>
                    <input
                      id="at-once-roadmap-stages"
                      type="text"
                      inputmode="numeric"
                      autocapitalize="off"
                      autocorrect="off"
                      spellcheck={false}
                      // The default, so an empty box reads as the number nobody
                      // has chosen rather than as no number at all.
                      placeholder={String(set().roadmap_stages)}
                      value={stages()}
                      disabled={save.isPending}
                      onInput={(ev) => setStagesTyped(ev.currentTarget.value)}
                    />
                    <button type="submit" disabled={save.isPending}>
                      Save
                    </button>
                  </div>

                  <Show when={stagesTrouble()}>
                    {(why) => (
                      <ErrorLine class={styles.failure}>{why()}</ErrorLine>
                    )}
                  </Show>
                </Nested>

                {/* And why it is greyed, outside the group rather than in it: a
                  line dimmed with the fields it explains is the one line here
                  somebody has to be able to read. */}
                <Show when={!sideBySide()}>
                  <p class={styles.inSequence}>
                    This limit applies while stages run side by side.
                  </p>
                </Show>

                <label for="at-once-conversations">
                  Conversations across the whole server
                </label>
                <div class={styles.field}>
                  <input
                    id="at-once-conversations"
                    type="text"
                    inputmode="numeric"
                    autocapitalize="off"
                    autocorrect="off"
                    spellcheck={false}
                    placeholder={String(set().conversations)}
                    value={conversations()}
                    disabled={save.isPending}
                    onInput={(ev) => setServerTyped(ev.currentTarget.value)}
                  />
                  <button type="submit" disabled={save.isPending}>
                    Save
                  </button>
                </div>

                <Show when={serverTrouble()}>
                  {(why) => (
                    <ErrorLine class={styles.failure}>{why()}</ErrorLine>
                  )}
                </Show>

                {/* What the limit above is measured against, beside it: a server
                  holding every place starts nothing more until one comes free,
                  and this is what says so rather than leaving it to look like a
                  stall. As of the read this pane was drawn from — it can stand
                  above the limit, a press going ahead over it. */}
                <p class={styles.taken}>
                  <span class={styles.places}>
                    {set().places_taken} of {set().conversations}
                  </span>{" "}
                  taken when this was read.
                </p>

                <Show when={save.isError}>
                  <ErrorLine class={styles.failure}>
                    The settings couldn't be saved. {save.error?.message}
                  </ErrorLine>
                </Show>
              </form>
            </section>
          )}
        </Match>
      </Choose>
    </>
  );
}

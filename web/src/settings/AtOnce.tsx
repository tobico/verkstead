//! When Verkstead works a roadmap's stages side by side — the **Scheduling**
//! section of the settings page, which holds that one switch.
//!
//! **Whether a roadmap fans out at all** is what is left here: a tick, *Run
//! stages side by side*, which is **off where nobody has said**, unlike every
//! other default in the settings. In sequence a roadmap's branches are one
//! chain, every stage cut from the top of it and every join rebase moving
//! nothing, which is the cheaper of the two answers to be handed by a Verkstead
//! nobody has been to. It saves itself the moment it is pressed, the way the Git
//! pane's share-on-Done tick does, and what rides along with it is everything
//! else in `config.yaml` as the read left it — the numbers among them, as the
//! *server* holds them rather than as anybody's field does, see [`heldAtOnce`].
//!
//! **And how many run at once is no longer here** (ADR-0033). Both numbers —
//! how many stages of one roadmap may be under way together, and how many
//! Conversations take a place across the whole server — are on each device's
//! tab in the **Devices** section now, as the **Concurrency** part beside that
//! device's Memory Ceiling: the question they answer is *how much of this
//! machine does Verkstead help itself to*, which is a fact about one box rather
//! than a decision about how the work is done. So the pane carries a line
//! pointing at where they went, the way an Annex's tab reaches Components — see
//! `Concurrency.tsx`.
//!
//! This switch stays because it is the other kind of thing: it is about how the
//! work is done rather than about one machine's capacity, and a roadmap worked
//! in sequence is worked in sequence on every device its stages land on.
//!
//! **Which is why it is one record for the whole cluster** (ADR-0033), ticked
//! here and read by every device after a pull. So the tick travels as an
//! action rather than as a value — see [`SideBySideEdit`] — and this pane's
//! press is the only form that sends one: every other, the **Concurrency**
//! part of a device's tab included, sends `Keep` beside the numbers it does
//! speak for, so a page drawn before another device's tick never unticks it.
//!
//! **Its card says the mode alone** — *stages side by side* or *stages in
//! sequence* — the count having become a number this pane no longer sets.
//!
//! Two halves in two panes, like every section beside it: a card in the middle
//! pane saying which way a roadmap is worked, and the switch that changes it in
//! the details pane it opens, at `/settings/scheduling`. Both read the one
//! settings query the rest of the page reads — **this device's**, whichever tab
//! of the Devices section is open — and the save goes through the one settings
//! endpoint, so the author, the token and the rest ride along as they stand.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import { Match, Show, Switch as Choose, type JSX } from "solid-js";

import { Check } from "../Check";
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

/// What the card's line says: which of the two ways a roadmap is worked.
///
/// The mode and nothing else. How many stages a roadmap fans out to is that
/// device's own number now, asked on its tab, and a card here that counted them
/// would be counting this machine's on a page about the whole cluster's work.
function howARoadmapIsWorked(at: AtOnceView): string {
  return at.stages_side_by_side ? "stages side by side" : "stages in sequence";
}

/// Which way a roadmap is worked, as the card that opens the section.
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
            status={howARoadmapIsWorked(atOnce())}
          />
        )}
      </Match>
    </Choose>
  );
}

/// And the switch that changes it, which is the details pane the card opens.
///
/// One tick, what it means, and the way through to the numbers it is a switch
/// over. There is no Cancel and nothing to Save: a tick is the whole answer, so
/// it commits itself the moment it is pressed.
export function AtOncePane(props: {
  /// The way back to the settings, which is the pane this one was entered from.
  back: () => void;
  /// And the way through to the **Devices** section, where how many run at once
  /// is set: the same navigation a card makes, done from inside this pane.
  devices: () => void;
}): JSX.Element {
  const queries = useQueryClient();
  const settings = useSettings();

  const told = (): SettingsView | undefined => settings.data;
  const atOnce = (): AtOnceView | undefined => told()?.at_once;

  /// Where the tick stands, which is off until somebody has been here — the
  /// read's answer rather than a signal of this page's, the way the Git pane's
  /// share-on-Done tick is: a box shows where things stand rather than where
  /// somebody pressed, so only an answer arriving moves it.
  const sideBySide = () => atOnce()?.stages_side_by_side ?? false;

  /// What a save from this pane carries, given what it has to say about the
  /// tick: everything else in the file as it stands.
  const beside = (at_once: AtOnceEdit): SettingsEdit => ({
    // The rest of the file as it stands: the endpoint writes it whole, so a
    // section left out would be a section emptied.
    git_author: heldAuthor(told()),
    // Untouched. This form has no business with the credentials, and a
    // blank token field read as *clear this* is exactly what `Keep` is
    // here to stop.
    tokens: [],
    // And what becomes of an archived Conversation, left where it is: both
    // steps are one record for the whole cluster, and a form that sent the rows
    // it last read could write them back over days typed on another device —
    // see [`CleanupEdit`].
    cleanup: "Keep",
    // And how a conflict is resolved, left where it is: it is one record for
    // the whole cluster, and a form that sent the word it last read could
    // write it back over a pick made on another device — see
    // [`ConflictResolutionEdit`].
    conflict_resolution: "Keep",
    // And whether Done shares the record to the pull request, left where it
    // is for that reason again: a form that sent the tick it last read could
    // untick one made on another device — see [`ShareOnDoneEdit`].
    share_on_done: "Keep",
    // And the paths as they stand — see [`heldPaths`].
    ...heldPaths(told()),
    // And the ceiling one session is bounded at — see [`heldCeiling`].
    session_memory_ceiling: heldCeiling(told()),
    // And the text every session is given, left where it is: it is one
    // record for the whole cluster, and a form that sent the text it last
    // read could write it back over a newer one — see [`InstructionsEdit`].
    instructions: "Keep",
    // And the ignore rules left exactly where they are, for the reason the
    // tick above them is: they are one record for the whole cluster too, and
    // this form has nothing to say about them — nor any business having its
    // own save refused over a pattern it never showed anybody — see
    // [`IgnoredCommentsEdit`].
    ignored_comments: "Keep",
    // And the declared MCP servers, for the reason beside it: they are the
    // other setting that travels as an action, and a section that spoke for
    // them could have its own save refused over a name somebody hand-edited
    // into the file weeks ago — see [`McpServersEdit`].
    mcp_servers: "Keep",
    // And the section the tick is one field of: the two numbers as the
    // *server* holds them — see [`heldAtOnce`], they are set on each device's
    // tab now and a save that left them out would clear them — with the tick
    // itself as this pane's own answer, it being the one form that speaks for
    // it (ADR-0033).
    at_once,
  });

  /// The tick's own save, which is its own press — the way the Git pane's
  /// share-on-Done checkbox saves itself.
  ///
  /// And the answer puts the page back on what the file holds, the save's answer
  /// being a fresh read of it: a second read would learn nothing and could only
  /// disagree with what is on screen.
  const flipping = useMutation(() => ({
    mutationFn: (on: boolean) =>
      saveSettings(
        null,
        beside({ ...heldAtOnce(told()), stages_side_by_side: { Set: { on } } }),
      ),
    onSuccess: (saved: SettingsSaved) => {
      queries.setQueryData(["settings"], saved.settings);
    },
  }));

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
          <div class={styles.atOnce}>
            {/* What the two modes do, which is the one thing about this tick a
                human cannot read off its words. */}
            <Note>
              Side by side, a roadmap starts every stage that's ready, up to the
              limit on the device running it. In sequence its stages are one
              chain, each cut from the top of the last.
            </Note>

            {/* The tick itself. Its own press: the tick is the answer, so there
                is nothing half-written for a Save to wait for. */}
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

            {/* And the way through to the numbers this switch is a switch over,
                which are each device's own now: a line of the pane, the way an
                Annex's tab reaches Components. */}
            <p class={styles.elsewhere}>
              How many run at once is set per device, on its tab in{" "}
              <button
                type="button"
                class={styles.through}
                onClick={() => props.devices()}
              >
                Devices
              </button>
              .
            </p>
          </div>
        </Match>
      </Choose>
    </>
  );
}

//! What becomes of a Conversation the human has archived, on the settings page:
//! the trim that takes its bulk some days on, and the delete that takes the
//! whole of it later.
//!
//! The one section here about the record rather than about a machine.
//! Everything else Verkstead does keeps what it was given; this is where it is
//! told to let go, and both clocks start at the archiving — the moment the human
//! said they were finished looking.
//!
//! **Two rows that fall back the two different ways**, which is the shape of the
//! whole section. The trim is **on** at three days: what it takes is the full
//! agent output, the Transcripts and the session names, which is everything a
//! Share never carried, so a human should not be keeping gigabytes of it for
//! never having found this page. The delete is **off** at thirty: it is the one
//! thing in Verkstead that forgets, and forgetting is not something to start
//! doing to somebody who has never said it should.
//!
//! Nothing here refuses anything, a delete sooner than the trim included: the
//! two clocks run from the archiving independently, so the Conversation is
//! simply deleted before it was ever trimmed. The pane says so where the two
//! numbers read that way, because it is a surprising thing to have typed rather
//! than a mistake to correct.
//!
//! Two halves in two panes, which is what the settings page is: a card in the
//! middle pane saying what happens and when, and the controls that change it in
//! the details pane it opens, at `/settings/cleanup`. Both read the one settings
//! query every other section reads, and the save goes through the one settings
//! endpoint, which writes both files — so the author, the token and the rest
//! ride along as they stand.
//!
//! Two ways to save, because there are two kinds of control: a checkbox saves
//! itself the moment it is ticked — a box that needed a second press to mean
//! anything is not a box — and a duration is typed, so it saves on a press of
//! its own; nothing is committed while somebody is halfway through writing `30`.
//!
//! Which is why **a tick sends the durations the server last gave it** rather
//! than what the fields hold. One request writes the whole file, so a tick has
//! to say something about both durations, and saying what is in the boxes would
//! commit a half-typed number nobody pressed Save on — the `1` of a `10`, and on
//! the *other* row at that, there being two of them here. What was typed stays
//! typed: the tick did not save it, so the field goes on holding it and its own
//! Save is still what commits it.
//!
//! Each duration hangs off its own checkbox, which is the page's one pattern for
//! configuration that only means something while something else is on: indented
//! under the box it belongs to, and greyed and refusing input while that box is
//! off — see [`Nested`]. Greyed rather than taken away, because a field that
//! vanished would say the setting had, and it has not.
//!
//! **Each box says what goes, and no more.** What the trim takes and what the
//! delete takes are said in full in `CONTEXT.md`, under **Trimmed** and
//! **Deleted**; what is on the pane is the two labels, a line under each naming
//! what it removes and what it leaves, and the two durations. The line about the
//! delete landing first stays, because it is a reading of the numbers in the
//! boxes rather than an explanation of what a control is for.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import { Match, Show, Switch as Choose, createSignal, type JSX } from "solid-js";

import { Check, Nested } from "../Check";
import { PaneSticky } from "../Panes";
import { loadSettings, saveSettings } from "../api/client";
import type {
  CleanupRows,
  CleanupStepView,
  CleanupView,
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
import styles from "./Cleanup.module.css";
import { SettingsCard } from "./SettingsCard";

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

/// Whether the two durations read as a delete that arrives before the trim ever
/// would.
///
/// Only where both are on: with the delete off there is nothing to arrive
/// first, and with the trim off nothing was ever going to happen at the other
/// number.
function deletedFirst(cleanup: CleanupView): boolean {
  return (
    cleanup.trim.enabled &&
    cleanup.delete.enabled &&
    cleanup.delete.days <= cleanup.trim.days
  );
}

/// What is said where they do. Not a refusal and not an error: the two clocks
/// run from the archiving independently, so this is what those numbers mean
/// rather than what is wrong with them.
function deletedFirstNote(): JSX.Element {
  return (
    <p class={styles.ordering}>
      The delete comes first at these durations, so an archived conversation is
      deleted before it is ever trimmed.
    </p>
  );
}

/// One of the two steps, in the card's line: after how long, or never.
function after(step: CleanupStepView, does: string): string {
  return step.enabled ? `${does} after ${step.days} days` : `${does} never`;
}

/// What becomes of an archived Conversation, as the card that opens the
/// section.
export function CleanupCard(props: {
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
      <Match when={settings.data?.cleanup}>
        {(cleanup) => (
          <SettingsCard
            class={styles.cleanupCard}
            title="Cleanup"
            open={props.open}
            press={props.press}
            status={`${after(cleanup().trim, "Trim")} · ${after(
              cleanup().delete,
              "delete",
            )}`}
          />
        )}
      </Match>
    </Choose>
  );
}

/// And the controls that change it, which is the details pane the card opens.
///
/// There is no Save over the whole of it and no Cancel: each checkbox is its own
/// press and each duration has one of its own, and a details pane is left by
/// opening something else or by the way back a narrow window draws.
export function CleanupPane(props: {
  /// The way back to the settings, which is the pane this one was entered from.
  back: () => void;
}): JSX.Element {
  const queries = useQueryClient();
  const settings = useSettings();

  // What has been typed into each field, or `null` while nothing has — the
  // field follows the server until somebody touches it, as the build cache's
  // size does.
  const [trimTyped, setTrimTyped] = createSignal<string | null>(null);
  const [deleteTyped, setDeleteTyped] = createSignal<string | null>(null);

  const told = (): SettingsView | undefined => settings.data;
  const cleanup = () => told()?.cleanup;

  /// What one field holds: what was typed, else the days somebody configured,
  /// else nothing at all — because a duration nobody chose is drawn as the
  /// placeholder underneath rather than as text in the box.
  const held = (step: CleanupStepView | undefined, typed: string | null) =>
    typed ?? (step?.days_configured ? String(step.days) : "");

  const trimDays = () => held(cleanup()?.trim, trimTyped());
  const deleteDays = () => held(cleanup()?.delete, deleteTyped());

  /// The two rows as they stand on the page, typed durations and all, which is
  /// what a duration's own Save sends: one request writes the whole of
  /// `config.yaml`, so the row this press is not about rides along as it is.
  const rows = (): CleanupRows => ({
    trim: { enabled: cleanup()?.trim.enabled ?? true, days: trimDays() },
    delete: { enabled: cleanup()?.delete.enabled ?? false, days: deleteDays() },
  });

  /// What a save is asked to do: the two rows, and whether the durations in
  /// them are ones the human pressed Save on.
  ///
  /// The second half is what says whether the typed text has been committed —
  /// and so whether the fields should let go of it and follow the server again.
  /// A tick's save carries the durations as they stand on the server, so it
  /// commits nothing anybody typed and leaves the boxes alone.
  type Asked = { edit: CleanupRows; committed: boolean };

  const save = useMutation(() => ({
    mutationFn: ({ edit }: Asked) => {
      const author = heldAuthor(told());

      return saveSettings(null, {
        git_author: author,
        // Untouched. This form has no business with the credentials, and a
        // blank token field read as *clear this* is exactly what `Keep` is
        // here to stop.
        tokens: [],
        // Both rows, which is what one save of them is: they are one record for
        // the whole cluster, and this pane is the only form that speaks for it
        // — see [`CleanupEdit`].
        cleanup: { Set: { cleanup: edit } },
        // And how much Verkstead runs at once — see [`heldAtOnce`].
        at_once: heldAtOnce(told()),
        // And how a conflict is resolved, left where it is: it is one record
        // for the whole cluster, and a form that sent the word it last read
        // could write it back over a pick made on another device — see
        // [`ConflictResolutionEdit`].
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where
        // it is for that reason again: a form that sent the tick it last read
        // could untick one made on another device — see [`ShareOnDoneEdit`].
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
        // And the declared MCP servers left where they are, for the reason
        // beside it: they are the other setting that travels as an action, and a
        // section that spoke for them could have its own save refused over a
        // name somebody hand-edited into the file weeks ago — see
        // [`McpServersEdit`].
        mcp_servers: "Keep",
      });
    },
    onSuccess: (saved: SettingsSaved, asked: Asked) => {
      // What was typed goes, because the answer is now what the fields follow —
      // and only where this save was the one that committed it. A tick's was
      // not, so what somebody is halfway through writing is still theirs.
      if (asked.committed) {
        setTrimTyped(null);
        setDeleteTyped(null);
      }

      // The save's answer *is* a fresh read of both files, so a second read
      // would learn nothing and could only disagree with what is on screen.
      queries.setQueryData(["settings"], saved.settings);
    },
  }));

  /// A box ticked, which saves itself: the row it is on takes the new answer,
  /// the other rides along as it stands, and both durations go as the server
  /// last gave them — see this module's header.
  const flip = (which: keyof CleanupRows, enabled: boolean) => {
    const standing = heldCleanup(told());

    save.mutate({
      edit: { ...standing, [which]: { ...standing[which], enabled } },
      committed: false,
    });
  };

  /// And a duration pressed, which sends both rows as the page holds them —
  /// the field it was pressed from included.
  const commit = (ev: SubmitEvent) => {
    ev.preventDefault();
    save.mutate({ edit: rows(), committed: true });
  };

  return (
    <>
      <PaneSticky>
        <PaneHead back={{ to: "Settings", go: props.back }} title="Cleanup" />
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
        <Match when={cleanup()}>
          {(set) => (
            <div class={styles.cleanup}>
              <section class={styles.step}>
                <Check
                  label="Trim archived conversations"
                  on={set().trim.enabled}
                  disabled={save.isPending}
                  flip={(enabled) => flip("trim", enabled)}
                />
                <Note>
                  Their agent output and transcripts are removed. Their
                  timelines stay.
                </Note>

                <Nested on={set().trim.enabled}>
                  <form class={styles.timing} onSubmit={commit}>
                    <label for="cleanup-trim-days">
                      Days after archiving before trimming
                    </label>
                    <div class={styles.field}>
                      <input
                        id="cleanup-trim-days"
                        type="text"
                        inputmode="numeric"
                        autocapitalize="off"
                        autocorrect="off"
                        spellcheck={false}
                        // The default, so an empty box reads as the duration
                        // nobody has chosen rather than as no duration at all.
                        placeholder={String(set().trim.days)}
                        value={trimDays()}
                        onInput={(ev) => setTrimTyped(ev.currentTarget.value)}
                      />
                      <button type="submit" disabled={save.isPending}>
                        Save
                      </button>
                    </div>
                  </form>
                </Nested>
              </section>

              <section class={styles.step}>
                <Check
                  label="Delete archived conversations"
                  on={set().delete.enabled}
                  disabled={save.isPending}
                  flip={(enabled) => flip("delete", enabled)}
                />
                <Note>
                  Their timelines are removed from Verkstead for good. Their
                  branches stay.
                </Note>

                <Nested on={set().delete.enabled}>
                  <form class={styles.timing} onSubmit={commit}>
                    <label for="cleanup-delete-days">
                      Days after archiving before deleting
                    </label>
                    <div class={styles.field}>
                      <input
                        id="cleanup-delete-days"
                        type="text"
                        inputmode="numeric"
                        autocapitalize="off"
                        autocorrect="off"
                        spellcheck={false}
                        placeholder={String(set().delete.days)}
                        value={deleteDays()}
                        onInput={(ev) => setDeleteTyped(ev.currentTarget.value)}
                      />
                      <button type="submit" disabled={save.isPending}>
                        Save
                      </button>
                    </div>
                  </form>
                </Nested>
              </section>

              <Show when={deletedFirst(set())}>{deletedFirstNote()}</Show>

              <Show when={save.isError}>
                <ErrorLine class={styles.failure}>
                  The settings couldn't be saved. {save.error?.message}
                </ErrorLine>
              </Show>
            </div>
          )}
        </Match>
      </Choose>
    </>
  );
}

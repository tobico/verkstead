//! The memory ceiling — the **Memory Ceiling** part of a device's tab in the
//! **Devices** section: how much memory one session on that machine may take
//! before the kernel ends it (ADR-0032).
//!
//! **A part of the tab rather than a section of its own.** A sandbox says what
//! a session may *reach*, and this is the second bound beside it: memory is the
//! one thing a session exhausts without reaching anything at all. So it reads
//! as one more fact about what a session runs inside — see `Configuration.tsx`,
//! which is the body under a tab's reading and where it is drawn.
//!
//! **The device's figure rather than the cluster's, and whichever device's tab
//! it is on** (ADR-0033). What a session may take is a fact about the machine it
//! is taken from, so nothing is mirrored anywhere: the same part on another tab
//! is that device's own number, read of that device and written back to it over
//! the **Relay**. Which device that is comes off the page it is drawn on rather
//! than from a prop — see `reaching.ts` — so the read, the save and the answer
//! the save comes back with all name one device out of one account of which it
//! is.
//!
//! **And a save is built from that device's own reading.** One request writes
//! the whole of `config.yaml`, so what rides along is every other value in
//! *that* machine's file as that machine's read left it — see `held.ts`. A save
//! that carried this device's binds and Cleanup to a member would be this
//! machine's configuration written over that machine's, under cover of a
//! ceiling nobody else touched.
//!
//! The field follows the server until somebody touches it, and the default
//! stands in the placeholder rather than in the box, because a figure nobody
//! chose should not look like a choice.
//!
//! **Drawn only where there is a ceiling to draw.** A Mac's seatbelt and a
//! Windows local account bound what a session reaches and not what it takes, so
//! the server's reading is `memory_ceiling: null` on both and this part draws
//! nothing at all — the way the Desktop section draws nothing outside the app.
//! Which means a Mac's tab and a Windows device's tab draw no ceiling, however
//! the machine the tab is read from is bounded.
//!
//! The one refusal here is the page's own: a figure nothing can read as a size
//! is turned down rather than sent, the way the Scheduling pane turns down a
//! limit below one. And a figure a hand-edit wrote into the file that is not a
//! size is said under the field, with what sessions are bounded at meanwhile,
//! because that is the one state the field alone cannot show.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import {
  Match,
  Show,
  Switch as Choose,
  createSignal,
  type JSX,
} from "solid-js";

import { saveSettings } from "../api/client";
import type {
  MemoryCeilingView,
  SettingsEdit,
  SettingsSaved,
  SettingsView,
} from "../api/types";
import { Empty, ErrorLine, Note } from "../notices";
import { keyOf, useDevice } from "../reaching";
import {
  heldAtOnce,
  heldAuthor,
  heldPaths,
} from "./held";
import { useSettings } from "./PathEditor";
import styles from "./MemoryCeiling.module.css";

/// What the part is called, in the one place its heading reads it.
const TITLE = "Memory Ceiling";

/// The grammar a figure is read by, which is the server's own — see
/// `crate::sandbox::ceiling::read`: a number, optionally a space, and a unit of
/// `k`, `M`, `G` or `T` with an optional `i` and an optional `B` after it. A
/// number with no unit is bytes.
///
/// Said here as well as there because this is the refusal the human meets: a
/// figure the server would fall back over is one that silently did nothing, and
/// a page that sent it would have written a typo into `config.yaml` and drawn
/// the default beside it.
const FIGURE = /^\d+(?:\.\d+)?\s*(?:[KMGT]i?B?)?$/i;

/// What is wrong with what is in the box, or `null` where there is nothing
/// wrong with it.
///
/// `null` for the empty box too: clearing it is how the device's own default is
/// asked for back, and there is nothing to refuse in that.
export function refused(typed: string): string | null {
  const said = typed.trim();

  if (said === "" || (FIGURE.test(said) && Number.parseFloat(said) > 0)) {
    return null;
  }

  return "That isn't a size. Use a figure like 8G or 20 GB, or leave it empty for the default.";
}

/// The part as a device's tab draws it: the heading, the line saying what the
/// ceiling does, the field, and its press.
///
/// **Drawn inside the tab's `Reaching`**, which is what says whose ceiling this
/// is. Nothing here is handed a device: the read, the save and the cache entry
/// the answer lands on all come off that one value.
export function MemoryCeiling(): JSX.Element {
  const queries = useQueryClient();
  const device = useDevice();
  const settings = useSettings();

  // What has been typed, or `null` while nothing has — the field follows the
  // server until somebody touches it, as the build cache's size does.
  const [typed, setTyped] = createSignal<string | null>(null);

  const told = (): SettingsView | undefined => settings.data;
  const ceiling = (): MemoryCeilingView | undefined =>
    told()?.memory_ceiling ?? undefined;

  /// What the box holds: what was typed, else the figure somebody wrote, else
  /// nothing at all — the default being drawn as the placeholder underneath.
  const held = () => {
    const standing = ceiling();

    return typed() ?? (standing?.size_configured ? standing.size : "");
  };

  const trouble = () => refused(held());

  /// What a save from this part carries: the figure as the box holds it, and
  /// everything else in `config.yaml` as it stands.
  ///
  /// One request writes the whole file, so a part that left a value out would be
  /// a part that emptied it — see `held.ts`, which is where the rest of it comes
  /// from.
  ///
  /// **As *that device's* read left it**, which is what `told()` is on a
  /// member's tab: the binds, the Cleanup, the at-once block and the resolution
  /// strategy all come off the reading the tab is drawn from, so a save on a
  /// member writes back the file that member answered with.
  const beside = (session_memory_ceiling: string): SettingsEdit => ({
    git_author: heldAuthor(told()),
    // Untouched. This part has no business with the credentials, and a blank
    // token field read as *clear this* is exactly what an empty list is here
    // to stop: a token is a Forge's now, and none named is none written.
    tokens: [],
    // And what becomes of an archived Conversation, left where it is: both
    // steps are one record for the whole cluster, and a form that sent the rows
    // it last read could write them back over days typed on another device —
    // see [`CleanupEdit`].
    cleanup: "Keep",
    at_once: heldAtOnce(told()),
    // And how a conflict is resolved, left where it is: it is one record for
    // the whole cluster, and a form that sent the word it last read could
    // write it back over a pick made on another device — see
    // [`ConflictResolutionEdit`].
    conflict_resolution: "Keep",
    // And whether Done shares the record to the pull request, left where it
    // is for that reason again: a form that sent the tick it last read could
    // untick one made on another device — see [`ShareOnDoneEdit`].
    share_on_done: "Keep",
    ...heldPaths(told()),
    session_memory_ceiling,
    // And the text every session is given, left where it is: it is one record
    // for the whole cluster, and a part that sent the text it last read could
    // write it back over a newer one saved on another device.
    instructions: "Keep",
    // And the ignore rules and the declared servers as actions rather than
    // values, for the reason every other part sends them that way: the rules
    // are one record for the whole cluster, and a part that spoke for either
    // could have its own save refused over something somebody hand-edited into
    // the file weeks ago.
    ignored_comments: "Keep",
    mcp_servers: "Keep",
  });

  const save = useMutation(() => ({
    mutationFn: (figure: string) => saveSettings(device(), beside(figure)),
    onSuccess: (saved: SettingsSaved) => {
      // Onto the reading for the device the save was made on, and no other:
      // the answer is that machine's file read back, so a save on a member's
      // tab must not land on the entry this device's own tab is drawn from.
      queries.setQueryData(keyOf(device(), "settings"), saved.settings);

      // And the box back on what the file holds, so nothing is left in it
      // claiming to have been saved.
      setTyped(null);
    },
  }));

  const commit = (ev: SubmitEvent) => {
    ev.preventDefault();

    if (trouble() !== null) {
      return;
    }

    save.mutate(held().trim());
  };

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
      <Match when={ceiling()}>
        {(standing) => (
          <section>
            <h3 class={styles.heading}>{TITLE}</h3>

            <form class={styles.ceiling} onSubmit={commit}>
              {/* The two things about this figure a human cannot read off it:
                  what happens at it, and when a change takes effect. Two
                  sentences, which is what `docs/copy.md` allows an explanation
                  beside a control — so what happens at the ceiling is one
                  sentence rather than two. */}
              <Note>
                A session that goes past this is ended, nothing else on the
                machine is, and the conversation carries on with a note saying
                what happened. A change applies from the next session, and stops
                nothing.
              </Note>

              <label for="session-memory-ceiling">
                How much one session may take
              </label>

              <div class={styles.field}>
                <input
                  id="session-memory-ceiling"
                  type="text"
                  autocapitalize="off"
                  autocorrect="off"
                  spellcheck={false}
                  // The default, so an empty box reads as the figure nobody has
                  // chosen rather than as no ceiling at all.
                  placeholder={standing().default_size}
                  value={held()}
                  disabled={save.isPending}
                  onInput={(ev) => setTyped(ev.currentTarget.value)}
                />
                <button type="submit" disabled={save.isPending}>
                  Save
                </button>
              </div>

              <Show when={trouble()}>
                {(why) => <ErrorLine class={styles.failure}>{why()}</ErrorLine>}
              </Show>

              {/* A figure a hand-edit wrote that is not a size: kept as written,
                  and sessions bounded at the default meanwhile. */}
              <Show when={standing().size_unread}>
                <p class={styles.warning}>
                  The figure in <code>config.yaml</code>,{" "}
                  <code>{standing().size}</code>, isn't a size, so sessions are
                  bounded at {standing().default_size}.
                </p>
              </Show>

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
  );
}

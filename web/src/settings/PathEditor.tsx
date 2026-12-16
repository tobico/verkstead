//! What a path is edited with: the read, the write, and the rows and the field
//! it is drawn as.
//!
//! Its own module rather than the Sandbox binds part's own — see
//! `SandboxBinds.tsx`, which is the one part drawing these. There were two of them: a Repo's pane carried
//! the binds written for its name, out of this same read and this same save, and
//! the parts were kept here so that two lists of the same entries could not come
//! to two accounts of what one is. Both that pane and a bind written for a Repo
//! are gone, and the parts stay where they are: what a row is and how it is
//! written is a question of its own, and the pane around them is about where
//! they are drawn.
//!
//! Every row says the same three things wherever it is drawn. What it names;
//! whose it is, where that is the installation's, because a unit's word is not
//! something a phone can rewrite and a row offering to take one away would be
//! offering something the server would ignore; and whether the server can
//! currently see what it names, in the server's own words. That last is the one
//! thing a human cannot check from a phone — a directory nobody has made, a path
//! typed with a letter missing, and a directory outside what a hardened unit can
//! see all look the same in a text field, and all three are an entry that does
//! nothing.
//!
//! The field an entry is written into browses. It is the shared path field —
//! see `PathField.tsx` — so what fills it is the same dropdown wherever the
//! workbench asks for a path, and the typing it extends is untouched: a press
//! sends whatever the box holds, tapped together or typed straight in. **And it
//! browses the device the tab is for**, that field reading which device the
//! page around it is about exactly as the read below does — so a path added on
//! a member's tab is tapped together out of *that* machine's directories.
//!
//! And every press is a save of the whole of `config.yaml` with the rest of it
//! riding along as it stands. There is nothing to commit afterwards, and — the
//! point of doing it this way — the answer to the save is what says whether the
//! new entry resolves. Only the server can know that, so a row typed and left
//! uncommitted could never report it. On a member's tab that server is the
//! member's own, which is the whole point: a path that resolves here and not
//! there is exactly what nobody can check from a phone.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import { For, Show, createSignal, type JSX } from "solid-js";

import { PathField } from "../PathField";
import { QuietButton } from "../QuietButton";
import { loadSettings, saveSettings } from "../api/client";
import type {
  BindEntry,
  PathResolution,
  PathSource,
  SettingsSaved,
  SettingsView,
} from "../api/types";
import { useReading } from "../freshness";
import { Empty } from "../notices";
import { keyOf, useDevice } from "../reaching";
import {
  heldAtOnce,
  heldAuthor,
  heldCeiling,
  heldPaths,
} from "./held";
import styles from "./PathEditor.module.css";

/// The settings as they stand, read once for every pane that draws them — the
/// same read, by the same key, that every other section of the settings page
/// makes.
///
/// **Of whichever device the page around it is about** (ADR-0033). A device's
/// tab in the Devices section draws that device's own configuration, so the
/// read is addressed and keyed by the device the tab says it is — see
/// `reaching.ts`, which is the one account of that the viewer has. Nothing is
/// threaded through the parts: a part reads which device it is on from the page
/// it is drawn on, the way the path field's browse already does.
///
/// `null` is this device, which is what every section outside a tab gets, so
/// the key and the call are what they have always been there.
export function useSettings() {
  const device = useDevice();

  return useReading(() => ({
    queryKey: keyOf(device(), "settings"),
    queryFn: () => loadSettings(device()),
    freshness: { reconcile: "id" },
  }));
}

/// One entry of the list as it is drawn: what the server said about it, and
/// where it stands among the settings' *own* entries of it.
///
/// The second is what a Remove sends, and it is not where the row stands on the
/// page: the installation's entries are interleaved with them and are no part of
/// the file at all. Counted rather than looked up by path, because nothing stops
/// a file naming the same directory twice and a removal that took both would be
/// taking away something nobody pressed. `-1` for a row the settings do not own,
/// which is a row with no Remove on it.
export type Row<Entry> = { entry: Entry; held: number };

/// The entries of the list, each told where it stands among the settings' own.
///
/// The count is a place in the file rather than a place on the page, which is
/// what lets the installation's entries sit among them without a Remove counting
/// past the wrong one.
export function rowed<Entry extends { source: PathSource }>(
  entries: Entry[],
): Row<Entry>[] {
  let held = 0;

  return entries.map((entry) => ({
    entry,
    held: entry.source === "Settings" ? held++ : -1,
  }));
}

/// Why the server cannot see what an entry names, or `null` where it can.
export function unresolved(resolution: PathResolution): string | null {
  return resolution === "Resolves" ? null : resolution.Unresolved.why;
}

/// A list with the entry standing at `at` taken out of it.
export function without(entries: string[], at: number): string[] {
  return entries.filter((_, which) => which !== at);
}

/// The settings read, and the one write every press on the list makes.
///
/// One request writes the whole of `config.yaml`, so a save carries every value
/// in it and the caller rewrites the binds it is about — `writeBinds` is that.
/// The author, the token and the share-on-Done switch ride
/// along the same way: what is sent is what the file holds afterwards, so a
/// list or a value left out would be one emptied.
///
/// **Of whichever device the tab it is drawn on is about** (ADR-0033), which is
/// the same value the read above comes off: the post goes to that device's own
/// settings endpoint over the **Relay**, the rest of the file rides along as
/// *that* machine's reading holds it, and the answer — being that file read
/// back — lands on that device's entry of the cache and no other's. A save
/// built from this device's reading would be this machine's sandbox written
/// over that machine's, under cover of a bind nobody else touched.
export function useWritingPaths() {
  const queries = useQueryClient();
  const device = useDevice();
  const settings = useSettings();

  const told = (): SettingsView | undefined => settings.data;

  /// The settings' own entries of the list, as the strings a save sends back.
  const held = () => heldPaths(told());

  const save = useMutation(() => ({
    mutationFn: (lists: { sandbox_binds: string[] }) => {
      const standing = told();

      return saveSettings(device(), {
        // The rest of both files as they stand, as *that device's* read left
        // them: the endpoint writes them whole, and a paths editor has no
        // business with any of it.
        git_author: heldAuthor(standing),
        tokens: [],
        // And what becomes of an archived Conversation, left where it is: both
        // steps are one record for the whole cluster, and a form that sent the
        // rows it last read could write them back over days typed on another
        // device — see [`CleanupEdit`].
        cleanup: "Keep",
        // And how much Verkstead runs at once, likewise — see [`heldAtOnce`].
        at_once: heldAtOnce(standing),
        // And how a conflict is resolved, left where it is: it is one record
        // for the whole cluster, and a form that sent the word it last read
        // could write it back over a pick made on another device — see
        // [`ConflictResolutionEdit`].
        conflict_resolution: "Keep",
        // And whether Done shares the record to the pull request, left where
        // it is for that reason again: a form that sent the tick it last read
        // could untick one made on another device — see [`ShareOnDoneEdit`].
        share_on_done: "Keep",
        // And the ceiling one session is bounded at — see [`heldCeiling`].
        session_memory_ceiling: heldCeiling(standing),
        // And the text every session is given, left where it is: it is one
        // record for the whole cluster, and a form that sent the text it last
        // read could write it back over a newer one — see [`InstructionsEdit`].
        instructions: "Keep",
        ...lists,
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
    onSuccess: (saved: SettingsSaved) => {
      // The save's answer *is* a fresh read of both files, and it is the only
      // thing that knows whether what was just added resolves.
      //
      // Onto the reading for the device the save was made on, and no other: a
      // bind added on a member's tab must not land on the entry this device's
      // own tab is drawn from.
      queries.setQueryData(keyOf(device(), "settings"), saved.settings);
    },
  }));

  return {
    settings,
    told,
    held,
    save,
    writeBinds: (sandbox_binds: string[]) => save.mutate({ sandbox_binds }),
  };
}

/// One list's rows, or the line that says it has none.
export function Rows(props: {
  rows: Row<BindEntry>[];
  /// What is said where the list is empty.
  none: string;
  /// Whether a save is in flight, which is what stops a second press landing on
  /// a list the first one is still rewriting.
  saving: boolean;
  /// Take one away, by where it stands among the settings' own.
  remove: (held: number) => void;
}): JSX.Element {
  return (
    <Show when={props.rows.length > 0} fallback={<Empty>{props.none}</Empty>}>
      <ul class={styles.rows}>
        <For each={props.rows}>
          {(row) => (
            <li class={styles.row}>
              <div class={styles.what}>
                <span class={styles.path}>{row.entry.path}</span>

                {/* Whose the entry is, said only on the ones nothing here can
                    change: the settings' own are the ordinary case, and a
                    label on every row would say nothing. */}
                <Show when={row.entry.source === "Installation"}>
                  <span class={styles.source}>the installation's</span>
                </Show>
              </div>

              {/* The one thing a human cannot check from a phone, in the
                  server's own words. */}
              <Show when={unresolved(row.entry.resolution)}>
                {(why) => <p class={styles.unresolved}>{why()}</p>}
              </Show>

              <Show when={row.held >= 0}>
                <QuietButton
                  class={styles.remove}
                  onClick={() => {
                    if (!props.saving) {
                      props.remove(row.held);
                    }
                  }}
                >
                  Remove
                </QuietButton>
              </Show>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}

/// And the field another is written into, with the press that saves it.
///
/// A browsing field rather than a bare box — see `PathField.tsx`. What the form
/// is has not moved: the path is still typed, Add still sends whatever the field
/// holds, and what the server makes of that path is still the only thing that
/// decides what it does. What browsing adds is the one thing a text field never
/// had, which is a look at what is actually there — and that is exactly what
/// somebody answering the workbench from a phone cannot do for themselves.
///
/// Anywhere the server can read, which is what every path field in the
/// workbench is: a bind names somebody else's directory, and there was never a
/// rule about where one could be.
export function Adding(props: {
  /// What the field is called on the page, and what its label points at.
  id: string;
  label: string;
  placeholder: string;
  saving: boolean;
  add: (path: string) => void;
}): JSX.Element {
  const [typed, setTyped] = createSignal("");

  const commit = (ev: SubmitEvent) => {
    ev.preventDefault();

    const path = typed().trim();
    if (path === "") {
      return;
    }

    // Cleared on the press rather than on the answer: what was in the box has
    // gone to the server, and the row it becomes is what the answer draws.
    setTyped("");
    props.add(path);
  };

  return (
    <form class={styles.adding} onSubmit={commit}>
      <label for={props.id}>{props.label}</label>
      <div class={styles.field}>
        <PathField
          id={props.id}
          placeholder={props.placeholder}
          value={typed()}
          write={(path) => setTyped(path)}
        />
        <button type="submit" disabled={props.saving}>
          Add
        </button>
      </div>
    </form>
  );
}

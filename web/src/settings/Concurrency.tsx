//! How much of one machine Verkstead helps itself to — the **Concurrency** part
//! of a device's tab in the **Devices** section: how many stages of one roadmap
//! may be under way on it together, and how many Conversations take a place on
//! it across the whole server.
//!
//! **A part of the tab rather than the Scheduling pane's** (ADR-0033). The
//! question both numbers answer is the one the code has always worded *how much
//! of this machine does Verkstead help itself to*, which is the Memory
//! Ceiling's kind of fact rather than work policy: a stage is a heavy build and
//! a test run on hardware everything else on that box shares. So they stand
//! beside the ceiling, under the name of the machine they are true of, and are
//! read and written over the **Relay** from any device of the cluster. What is
//! left behind in **Scheduling** is the one setting there that is about the
//! work rather than about one machine's capacity: whether a roadmap fans out at
//! all — see `AtOnce.tsx`.
//!
//! **Which device that is comes off the page it is drawn on** rather than from
//! a prop — see `reaching.ts` and `useSettings` in `PathEditor.tsx` — so the
//! read, the save and the entry the answer lands on all name one device out of
//! one account of which it is. And the save is built from *that* device's own
//! reading: one request writes the whole of `config.yaml`, so what rides along
//! is every other value in that machine's file as that machine's read left it
//! — see `held.ts`.
//!
//! **Three and four where nobody has said the numbers**, which, side by side,
//! is a declared roadmap shaped like a fan getting on with its fan while no one
//! roadmap takes the whole machine. Set the roadmap's to one and a declared
//! roadmap runs its stages one at a time in whatever order its declarations
//! allow; set the server's to one and Verkstead starts nothing by itself while
//! anything at all is running, which is what somebody reaches for on a machine
//! that is doing too much.
//!
//! **The roadmap's limit hangs off the side-by-side tick**, which is the one
//! thing on this part that is set somewhere else — and the one thing drawn
//! here that is the whole cluster's rather than this machine's (ADR-0033):
//! while a roadmap's stages run in sequence the number is drawn disabled, with
//! the figure still in it and a line beside it saying when it applies. One at a
//! time is the mode rather than a limit anybody chose, and a field cleared on
//! the human's behalf would throw away something they typed. A press here
//! sends that switch as `Keep` and writes no record of it: the numbers are
//! this machine's business, and the tick is the Scheduling pane's.
//!
//! **A place is taken by every stage that is under way, whatever it is doing**,
//! and a place on the server by every Conversation with a session running or a
//! driver registered — a grilling, a Review, a Tinker, another roadmap's stage
//! alike. A stage waiting on an answer and a stage waiting to join the chain are
//! both holding one, so a roadmap in sequence — or one set to a limit of one —
//! starts its next stage when the one before it settles and not before. That is
//! the human's own choice rather than an oversight, and the part says it in a
//! line.
//!
//! **And how many of the machine's places are taken as the tab was drawn**, as a
//! reading rather than a setting: a device whose places are all held by stages
//! waiting on answers starts nothing more until one is answered, and a number
//! nobody could see would leave that looking like a stall. It is off the same
//! two registers a start is weighed against, as of the moment the tab asked, and
//! it can stand above the limit — a press goes ahead over it and is counted from
//! then on.
//!
//! **An Annex's tab draws them as its Keeper's** (ADR-0033, amending
//! ADR-0024): a Keeper writes the at-once block into its Annex's
//! `config.yaml` at every boot, the pair being two devices on one machine's
//! hardware, so there is nothing to edit here and a line says whose numbers
//! they are. An edit made on that tab would be written over at the next boot,
//! which is why there is nothing to make one with. Everything else on an
//! Annex's tab is its own — its binds, and its Memory Ceiling, which the
//! Keeper's generated flake may already have set to suit the box.
//!
//! One press per field, the way a duration on the Cleanup pane is saved: the
//! numbers are typed, so nothing is committed while somebody is halfway through
//! writing one. Either press sends both numbers, the page having one request to
//! write the whole file with.
//!
//! **And these are the one pair of fields the page itself refuses.** Everywhere
//! else what cannot be read is the default asked for back — an empty box, a word
//! where a number goes — and that holds here too, for the empty box. What does
//! not is a number below one: what it asks for is a roadmap, or a machine, that
//! never starts anything, and a page that quietly turned it into three would be
//! a page that saved something else. So the press is refused and the line says
//! what a number here can be.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import {
  Match,
  Show,
  Switch as Choose,
  createSignal,
  type JSX,
} from "solid-js";

import { Nested } from "../Check";
import { saveSettings } from "../api/client";
import type {
  AtOnceEdit,
  AtOnceView,
  SettingsEdit,
  SettingsSaved,
  SettingsView,
} from "../api/types";
import { Empty, ErrorLine, Note } from "../notices";
import { keyOf, useDevice } from "../reaching";
import { heldAuthor, heldCeiling, heldPaths } from "./held";
import { useSettings } from "./PathEditor";
import styles from "./Concurrency.module.css";

/// What the part is called, in the one place its heading reads it.
const TITLE = "Concurrency";

/// Whether what has been typed is a number Verkstead would run on, and what is
/// wrong with it where it is not.
///
/// `null` for a field there is nothing to say about, which includes the empty
/// one: clearing it is how the default is asked for back, and there is nothing
/// to refuse in that.
///
/// `what` is what the number counts, because the line says it back: a floor
/// nobody can read is one somebody argues with.
export function refused(typed: string, what: string): string | null {
  const said = typed.trim();

  if (said === "") {
    return null;
  }

  return /^\d+$/.test(said) && Number(said) >= 1
    ? null
    : `That isn't a whole number of ${what}. Use one or more, or leave it empty for the default.`;
}

/// The part as a device's tab draws it: the heading, the line saying what holds
/// a place, the two numbers, and what the machine's places stand at.
///
/// **Drawn inside the tab's `Reaching`**, which is what says whose numbers
/// these are. Nothing here is handed a device: the read, the save and the cache
/// entry the answer lands on all come off that one value.
export function Concurrency(props: {
  /// Whose **Annex** this device is, where it is one — see `keeperOf`. The
  /// numbers are then that Keeper's, written in at every boot, so the tab draws
  /// them with nothing to press.
  keeper?: string | null;
}): JSX.Element {
  const queries = useQueryClient();
  const device = useDevice();
  const settings = useSettings();

  // What has been typed into each field, or `null` while nothing has — a field
  // follows the server until somebody touches it, as the ceiling's does.
  const [stagesTyped, setStagesTyped] = createSignal<string | null>(null);
  const [serverTyped, setServerTyped] = createSignal<string | null>(null);

  const told = (): SettingsView | undefined => settings.data;
  const atOnce = (): AtOnceView | undefined => told()?.at_once;

  /// Whether this tab's device is an Annex, which is what says there is nothing
  /// here to press.
  const annexed = () => props.keeper != null;

  /// And what the line on such a tab calls the device the numbers follow: its
  /// Keeper's name, *this device* on the Keeper itself, and the Keeper in the
  /// abstract where the reading holds no row for it — the way the mark beside
  /// the name draws *annex* alone rather than naming a device by its id.
  const follows = () => (props.keeper ? props.keeper : "this annex's keeper");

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

  /// Where the side-by-side tick stands, which is what says whether the
  /// roadmap's limit means anything — off until somebody has been to the
  /// Scheduling pane. The whole cluster's answer rather than this device's
  /// (ADR-0033), drawn here only to say when the number applies; nothing on
  /// this part writes it.
  const sideBySide = () => atOnce()?.stages_side_by_side ?? false;

  /// What is wrong with what is in each box, where anything is: the one refusal
  /// on this part that is the page's own rather than the server's.
  const stagesTrouble = () => refused(stages(), "stages");
  const serverTrouble = () => refused(conversations(), "conversations");

  /// Both numbers as the page holds them, typed figures and all, which is what
  /// either press sends: one request writes the whole of `config.yaml`, so the
  /// field this press is not about rides along as it stands on screen.
  const both = (): AtOnceEdit => ({
    roadmap_stages: stages().trim(),
    conversations: conversations().trim(),
    // And the tick the first of them stands under left exactly where it is:
    // it is one record for the whole cluster, where these two numbers are this
    // machine's own, so a part that sent the answer its own read showed could
    // untick a tick made on another device since — see [`SideBySideEdit`]. It
    // is pressed on the Scheduling pane and nowhere else.
    stages_side_by_side: "Keep",
  });

  /// What a save from this part carries, given what it has to say about the
  /// numbers: everything else in that machine's file as its own read left it.
  ///
  /// **As *that device's* read left it**, which is what `told()` is on a
  /// member's tab: the binds, the ceiling, the Cleanup and the resolution
  /// strategy all come off the reading the tab is drawn from, so a save on a
  /// member writes back the file that member answered with.
  const beside = (at_once: AtOnceEdit): SettingsEdit => ({
    git_author: heldAuthor(told()),
    // Untouched. This part has no business with the credentials, and a blank
    // token field read as *clear this* is exactly what an empty list is here to
    // stop: a token is a Forge's now, and none named is none written.
    tokens: [],
    // What becomes of an archived Conversation, left where it is: both steps
    // are one record for the whole cluster, and a form that sent the rows it
    // last read could write them back over days typed on another device — see
    // [`CleanupEdit`].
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
    // And the one thing this part is about — see [`both`].
    at_once,
  });

  const save = useMutation(() => ({
    mutationFn: (at_once: AtOnceEdit) => saveSettings(device(), beside(at_once)),
    onSuccess: (saved: SettingsSaved) => {
      // What was typed goes, because the answer is now what the fields follow.
      setStagesTyped(null);
      setServerTyped(null);

      // Onto the reading for the device the save was made on, and no other:
      // the answer is that machine's file read back, so a save on a member's
      // tab must not land on the entry this device's own tab is drawn from.
      queries.setQueryData(keyOf(device(), "settings"), saved.settings);
    },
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
          <section>
            <h3 class={styles.heading}>{TITLE}</h3>

            <form class={styles.concurrency} onSubmit={commit}>
              {/* The one thing about these numbers a human cannot work out from
                  them: which work is counted. A stage nobody is waiting on and
                  a stage waiting on an answer take a place alike, so a roadmap
                  — or a whole machine — can be holding all of them without
                  anything running.

                  What a change does is said only where one can be made: an
                  Annex's numbers are written in at every boot, so a sentence
                  about pressing Save would be about a press that is not
                  there. */}
              <Note>
                Every stage under way holds a place, even one waiting on you, as
                does every conversation with a session or run going.
                <Show when={!annexed()}>
                  {" "}
                  A change applies from the next start, and stops nothing.
                </Show>
              </Note>

              <Show
                when={!annexed()}
                fallback={
                  <>
                    {/* An Annex's, read off its file and nothing to press: the
                        Keeper writes this block in at every boot, so what the
                        tab can do about them is say whose they are. */}
                    <p class={styles.standing}>
                      <span class={styles.what}>
                        Stages of one roadmap at once
                      </span>{" "}
                      <span class={styles.number}>{set().roadmap_stages}</span>
                    </p>

                    <Show when={!sideBySide()}>
                      <p class={styles.inSequence}>
                        This limit applies while stages run side by side.
                      </p>
                    </Show>

                    <p class={styles.standing}>
                      <span class={styles.what}>
                        Conversations across the whole server
                      </span>{" "}
                      <span class={styles.number}>{set().conversations}</span>
                    </p>

                    <p class={styles.kept}>
                      These follow {follows()}, which writes them into this
                      annex at every boot. A change made here wouldn't last.
                    </p>
                  </>
                }
              >
                {/* The limit, hanging off that tick: while stages run in
                    sequence it is not consulted, so the browser greys it and
                    refuses it for nothing — and the number stays in the box,
                    because it is the limit the roadmap goes back to. */}
                <Nested on={sideBySide()}>
                  <label for="concurrency-roadmap-stages">
                    Stages of one roadmap at once
                  </label>
                  <div class={styles.field}>
                    <input
                      id="concurrency-roadmap-stages"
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

                <label for="concurrency-conversations">
                  Conversations across the whole server
                </label>
                <div class={styles.field}>
                  <input
                    id="concurrency-conversations"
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
              </Show>

              {/* What the limit above is measured against, beside it: a machine
                  holding every place starts nothing more until one comes free,
                  and this is what says so rather than leaving it to look like a
                  stall. As of the read this tab was drawn from — it can stand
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
  );
}

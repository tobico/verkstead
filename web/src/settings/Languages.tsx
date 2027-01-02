//! The **Build caches** part of a device's tab in the **Devices** section, and
//! the one thing in it: whether that device's server can see an sccache.
//!
//! **No language has a row here.** Every language is a Language plugin's —
//! the seven Verkstead ships are six built-in plugins, and an installer's own
//! `languages:` entry in `config.yaml` is drawn as a plugin of its own — so a
//! language's switch is its plugin's tick on the Plugins page, cluster-wide
//! (Set 1762, Q11a), its size its plugin's `size` setting, and its cache usage
//! and Clear its plugin's pane (Set 1784, Q2) — see `LanguageCache.tsx`. An
//! entry of that file that won't load is its plugin's trouble, on its row.
//!
//! What this part keeps is the one thing that is not a language's (Set 1784,
//! Q3): the line saying there is no sccache where the server can see one,
//! drawn on the **Devices** card as well — see `Devices.tsx`, which says this
//! device's own — because whoever needs to read it is precisely whoever is not
//! editing.
//!
//! The card and the part read the one query, which is the one the credentials
//! above them read: one payload holds both files, and a read apiece would be
//! two opinions about what is saved.
//!
//! **And the part itself is on a device's tab** (ADR-0033), whether sccache is
//! there to be handed to a session being a fact about one machine's disk — see
//! `Configuration.tsx`, which is the body of a tab and where this stands. That
//! is the whole of what this part had to learn: the shared read is of whichever
//! device the page around it is about — see `useSettings` in `PathEditor.tsx` —
//! so the part asks the machine whose tab it is on without being told which
//! that is. A copy of that read lived here and keyed this device's own, which
//! on a member's tab would have drawn this machine's answer under that
//! machine's name.

import { Match, Show, Switch as Choose, type JSX } from "solid-js";

import type { LanguageView, SettingsView } from "../api/types";
import { Empty, ErrorLine, Note } from "../notices";
import styles from "./Languages.module.css";
import { useSettings } from "./PathEditor";

/// What the section is called, wherever it names itself: the card's heading and
/// the pane's head.
const TITLE = "Build Caches";

/// What is said where a session's compiling is not cached, which the server has
/// already decided.
///
/// Drawn on the card and in the panel of each language compiling through
/// sccache, because it is the same sentence in both: said where somebody would
/// otherwise wonder why nothing got faster. Not an error — the builds still
/// work, and a language with downloads still shares them.
///
/// Worded for every language that compiles through sccache rather than for
/// Rust's: C/C++ has no downloads to fall back on, so the sentence says what is
/// lost and leaves what is kept to the language.
///
/// **And it is something to go and do**, which it was not always. `cached`
/// carried a third answer for a while: a Windows server was a machine where no
/// session could reach a compile server at all, because the AppContainer a
/// session ran in was refused the loopback the client talks to its server over,
/// and telling somebody to install sccache there would have changed nothing. A
/// session on that platform runs as a local account of Verkstead's own now and
/// reaches the loopback like anything else, so the answer went with the reason
/// for it and what is left everywhere is an instruction.
function uncompiled(): JSX.Element {
  return (
    <p class={styles.warning}>
      The server can't see an sccache, so <em>compiles</em> aren't cached and
      every session compiles again what the last one did. Install sccache on the
      server to cache them.
    </p>
  );
}

/// Whether the warning above is worth drawing for one language.
///
/// Only for a language that is switched on, because the rest of it is only true
/// then: switched off, nothing of that language is cached at all, and a line
/// singling out its compiles would be wrong exactly where somebody has just
/// turned it off.
///
/// The setup card's own warning is gated on more than this: it is drawn only
/// for a Repo a switched-on language compiling through sccache detects, because
/// that is a note above a press rather than a page about the machine — see
/// `ConversationView::compiles_uncached`, which the server works out with the
/// switch already in hand.
function warned(language: LanguageView): boolean {
  return (
    language.enabled &&
    language.compiling !== null &&
    language.compiling !== "Cached"
  );
}

/// And whether it is worth drawing on the card, which is about the machine:
/// any language it is true of.
function warnedAny(told: SettingsView | undefined): boolean {
  return (told?.languages ?? []).some(warned);
}

/// What the Devices card says about this device's build caches where something
/// is waiting on the human — compiles nothing caches — or nothing at all where
/// nothing is. See `Devices.tsx`, which is the card, and `bindWarnings` in
/// `SandboxBinds.tsx`, which is the one beside it.
export function cacheWarnings(told: SettingsView): string[] {
  return warnedAny(told) ? ["No sccache"] : [];
}

/// And the part itself: the Build caches part of a device's tab, under its
/// own heading — see `Configuration.tsx`, which is the body it stands in.
export function BuildCaches(): JSX.Element {
  const settings = useSettings();

  return (
    <section>
      <h3 class={styles.heading}>{TITLE}</h3>

      <Choose>
        <Match when={settings.isPending}>
          <Empty>Reading the settings…</Empty>
        </Match>
        <Match when={settings.isError}>
          <ErrorLine>
            The settings couldn't be read. {settings.error?.message}
          </ErrorLine>
        </Match>
        <Match when={settings.data}>
          {(set) => (
            <div class={styles.languages}>
              {/* Whether compiles are cached, which is no language's: the
                  server's own environment. */}
              <Show when={warnedAny(set())}>{uncompiled()}</Show>

              <Note>
                A language's build cache is in its plugin's settings, on the
                Plugins page.
              </Note>
            </div>
          )}
        </Match>
      </Choose>
    </section>
  );
}

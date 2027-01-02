//! The sandbox binds — the **Sandbox binds** part of a device's tab in the
//! **Devices** section: the extra paths every sandbox on that machine is given,
//! over and above the worktree a session works in.
//!
//! They are said in two places — the installation's flags or environment, and
//! `config.yaml` — and a session gets the union of the two. So both are drawn
//! here, and each row says which of the two said it: the installation's are the
//! unit's word and there is nothing on a phone that could rewrite a unit, so
//! they are read-only wherever they appear, and only the settings' own are added
//! and taken away.
//!
//! An empty list is the ordinary state rather than a machine half set up: a
//! session reaches its own worktree, its Repo's git directory and its Profile's
//! account without anything being said here, and a path is what somebody adds
//! when one needs a package registry or a cache beyond that.
//!
//! Every row reports whether the server can currently see what it names, which
//! is the one thing a human cannot check from a phone. A directory nobody has
//! made, a path typed with a letter missing, and a directory that is there but
//! outside the namespace a hardened unit can see all look the same in a text
//! field, and all three are an entry that does nothing. The server works out
//! which it is and says so in words — see `crate::paths` — and on a nix install
//! that sentence is how somebody learns the installer has to widen the unit
//! before what they saved can work. **On a member's tab those sentences are
//! that member's server's**, which is the whole point of the hop: a path that
//! resolves here and not there is exactly what nobody can check from a phone.
//!
//! The Devices card counts the ones **this device's** server cannot see —
//! [`bindWarnings`], which this file hands it. A path that has quietly
//! stopped resolving is exactly what nobody goes looking for, so the one warning
//! there is has to be where somebody scanning the settings will meet it. A
//! member's is on that member's tab and nowhere else: a sleeping laptop's unseen
//! bind is not something the middle pane could know without asking every device
//! in the cluster whenever it is drawn.
//!
//! Every bind is here, because every bind is a path each sandbox gets. A bind
//! could once be written for one Repo — `name=path` — and that grammar is gone:
//! an entry still in it reaches no session, draws no row, and is dropped from
//! the file by the next save this part makes.
//!
//! A part rather than a section of its own: what is bound into a sandbox is a
//! fact about one machine, so it is drawn under the name of the machine it is
//! true of, beside the build caches above it and the Memory Ceiling below —
//! see `Configuration.tsx`, which is the body of a tab. It had a section of
//! its own once, and then a pane shared with the caches at
//! `/settings/sandbox`; both are gone, and the word with them.
//!
//! The part is the list and nothing else: its heading, one line saying what it
//! is for, the rows, and the field that adds another.
//!
//! A row saves on its own press. Adding one is the Add beside the field and
//! taking one away is the Remove on the row, and each is a save of the whole
//! file with the rest of it riding along as that device's reading holds it —
//! see `PathEditor.tsx`, which is what the read and the save are made with.

import { Match, Show, Switch as Choose, type JSX } from "solid-js";

import type { BindEntry, PathsView } from "../api/types";
import { Empty, ErrorLine, Note } from "../notices";
import {
  Adding,
  Rows,
  type Row,
  rowed,
  unresolved,
  useWritingPaths,
  without,
} from "./PathEditor";
import styles from "./SandboxBinds.module.css";

/// The binds, as the rows this pane draws — every one of them, whichever of the
/// two sources said it.
///
/// An entry nothing could be read out of is one of them: it is a row somebody
/// has to be able to correct.
function drawn(paths: PathsView | undefined): Row<BindEntry>[] {
  return rowed(paths?.binds ?? []);
}

/// How many entries the list holds that name something the server cannot
/// currently see — whoever said them, because the installation's own go stale
/// the same way a settings row does.
function unseen(paths: PathsView | undefined): number {
  return (paths?.binds ?? []).filter((entry) => unresolved(entry.resolution))
    .length;
}

/// A count with the word it counts, so a line reads `1 bind` rather than
/// `1 binds`.
function counted(many: number, one: string): string {
  return `${many} ${one}${many === 1 ? "" : "s"}`;
}

/// What the Devices card says about this device's binds where something is
/// waiting on the human — an entry the server cannot see — or nothing at all
/// where nothing is.
///
/// On the card and not only on the tab, which is what makes the rows findable:
/// a tab is somewhere you go to edit binds, and a path that has quietly stopped
/// resolving is exactly what nobody goes looking for. Said in the fewest words
/// that name it, the row being where the server's own sentence is.
///
/// Counted rather than named, for the room a card's one line has: how many
/// there are is what sends somebody to the tab, and which they are is what the
/// tab says.
export function bindWarnings(paths: PathsView | undefined): string[] {
  const many = unseen(paths);

  return many > 0 ? [`${counted(many, "bind")} unseen`] : [];
}

/// And the list itself: the Sandbox binds part of a device's tab, under its own
/// heading — see `Configuration.tsx`, which is the body it stands in.
///
/// **Drawn inside the tab's `Reaching`**, which is what says whose binds these
/// are. Nothing here is handed a device: the read, the save, the cache entry
/// the answer lands on and the browse behind the add field all come off that
/// one value.
///
/// There is no Save over the whole of it and no Cancel: each row is its own
/// press, and a details pane is left by opening something else or by the way
/// back a narrow window draws.
export function SandboxBinds(): JSX.Element {
  const { settings, told, held, save, writeBinds } = useWritingPaths();

  return (
    <section>
      <h3 class={styles.heading}>Sandbox Binds</h3>

      <Choose>
        <Match when={settings.isPending}>
          <Empty>Reading the settings…</Empty>
        </Match>
        <Match when={settings.isError}>
          <ErrorLine>
            The settings couldn't be read. {settings.error?.message}
          </ErrorLine>
        </Match>
        <Match when={told()?.paths}>
          {(paths) => (
            <div>
              {/* What the part is for, in the one line a pane on this page
                  says its own in, under the heading that names these on the
                  tab. */}
              <Note>
                These paths are bound into every session's sandbox.
              </Note>

              <Rows
                rows={drawn(paths())}
                none="No paths are bound yet. Add one below."
                saving={save.isPending}
                remove={(at) => writeBinds(without(held().sandbox_binds, at))}
              />

              <Adding
                id="sandbox-path"
                label="Add a path"
                placeholder="/var/cache/something"
                saving={save.isPending}
                add={(path) => writeBinds([...held().sandbox_binds, path])}
              />

              <Show when={save.isError}>
                <ErrorLine class={styles.failure}>
                  The settings couldn't be saved. {save.error?.message}
                </ErrorLine>
              </Show>
            </div>
          )}
        </Match>
      </Choose>
    </section>
  );
}

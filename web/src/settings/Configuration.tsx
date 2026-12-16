//! What one device is configured as, drawn on that device's tab of the
//! **Devices** section: the body under the reading, and the line that stands
//! in its place where the device cannot be reached.
//!
//! **A fact about one machine is read and written on that machine's tab**
//! (ADR-0033). Whether Smart App Control is on, whether the server can see an
//! sccache, what is bound into a session's sandbox, how much memory one may
//! take and how much of the box Verkstead helps itself to are each true of one
//! box and of no other, so they are drawn under the name of the box they are
//! true of — on a phone as readily as on the machine itself, the call going to
//! that member over the **Relay**.
//!
//! **The tab says which device it is and the parts read it**, rather than each
//! being handed one: the viewer has one account of which device a page is
//! reaching — see `reaching.ts` — and the parts already read it. The settings
//! read is keyed and addressed by it (see `useSettings` in `PathEditor.tsx`),
//! and so is the browse behind the binds' add field, so the read, the save and
//! the browse all address one device out of one account of which it is.
//!
//! **And a save goes back the way the read came**, which is what makes a tab
//! more than a reading: a figure typed or a path added on a member's tab is
//! posted to that member's own settings endpoint, built out of that member's
//! reading, and the file it answers with replaces that member's reading alone —
//! see `MemoryCeiling.tsx`, `SandboxBinds.tsx` and `Concurrency.tsx`, which are
//! the parts here that are edited rather than only said.
//!
//! **The whole of the Sandbox is here**, there being no root section left: the
//! app-control line, the build caches, the binds and the ceiling were one pane
//! at `/settings/sandbox`, and every one of them is a fact about one machine, so
//! a rump section would have held nothing cluster-wide. The at-once numbers
//! arrive the same way, out of the **Scheduling** pane rather than that one: the
//! question they answer is *how much of this machine does Verkstead help itself
//! to*, which is the ceiling's kind of fact, and what is left behind there is
//! the one switch about how the work is done. What is left in the
//! middle pane is the warnings — *no sccache*, *1 bind unseen*, *Smart App
//! Control enforcing* — which the **Devices** card says for this device alone,
//! after the count it already carries; a member's are on that member's tab,
//! because a page that said them would be asking every device in the cluster
//! each time it was drawn.
//!
//! **An unreachable member's tab asks it nothing.** Where the membership's last
//! dial found nothing, [`Unreachable`] stands where this body would, and this
//! component is never drawn — so no read goes out at all and a sleeping laptop
//! is not something the page sits spinning on. A member that *was* reachable
//! and refused the hop is the other case, and that one is said rather than
//! hidden: the refusal is the hop's own wording, said once where the body would
//! be rather than by every part that read it, and the app does not go back for
//! three more of them (see `retrying` in `api/client.ts`). The waiting is one
//! line in the same place, which over the hop is seconds of it.

import { Match, Show, Switch as Choose, type JSX } from "solid-js";

import { APP_CONTROL } from "../appControl";
import { Empty, ErrorLine } from "../notices";
import { Concurrency } from "./Concurrency";
import styles from "./Configuration.module.css";
import { BuildCaches } from "./Languages";
import { MemoryCeiling } from "./MemoryCeiling";
import { useSettings } from "./PathEditor";
import { SandboxBinds } from "./SandboxBinds";

/// The configuration itself: the standing line where there is one, then the
/// parts, each under its own heading.
///
/// **Drawn inside the tab's `Reaching`**, which is what says whose
/// configuration this is — see `Devices.tsx`, which is where the tab provides
/// it. Nothing here names a device: a part that asked would be a second account
/// of what the tab already says.
///
/// Whose **Annex** the device is comes in as a prop all the same, which is the
/// one thing here that is not: it is a fact about the cluster rather than about
/// the device's own file, read off the membership the strip above is drawn from
/// — see `keeperOf`, and [`Concurrency`], which is the part it changes.
export function Configuration(props: {
  /// Whose Annex this tab's device is, where it is one, as the membership holds
  /// it: `null` on every other tab.
  keeper?: string | null;
}): JSX.Element {
  const settings = useSettings();

  return (
    <Choose>
      {/* One line where the body goes, while the read is in flight.

          **Said once, by the tab rather than by each part.** Every part here
          reads the one query, so a part that said it for itself said it again
          after the part above it: a relayed read is seconds long — the hop
          walks every address the device advertised at two seconds apiece — and
          what stood there was four of this sentence under two headings with
          nothing beneath them. The parts keep the branch all the same, because
          each of them is mounted alone in its own tests and a part that drew
          nothing until its read landed would be a part that said nothing about
          why. */}
      <Match when={settings.isPending}>
        <Empty class={styles.instead}>Reading the settings…</Empty>
      </Match>

      {/* And one line where the hop refused, which on a member's tab is the
          ordinary other answer: a device that was up when the strip was drawn
          is a 502 by the time the tab is opened. The hop's own wording, asked
          once — see `retrying` in `api/client.ts`. */}
      <Match when={settings.isError}>
        <ErrorLine class={styles.instead}>
          The settings couldn't be read. {settings.error?.message}
        </ErrorLine>
      </Match>

      <Match when={settings.data}>
        <div class={styles.parts}>
          {/* Whether Smart App Control is on, over the parts.

              **Said where it was said, now under the name of the machine it is
              about.** It is a reading of one Windows box rather than a setting,
              and it is read long after the wizard said it — which is exactly
              what a tab reached from a phone is for. A device whose reading
              says nothing draws no line, which is every Mac and every Linux
              box and every Windows box the setting is off on.

              Drawn as the warning it is, which is the shape the part below
              already wears for a condition of its own. Read-only, and nothing
              beside it to press: turning the setting off is the human's
              one-way decision in Windows Security, and Verkstead never writes
              it. The words are the wizard's — see `APP_CONTROL`. */}
          <Show when={settings.data?.app_control}>
            {(said) => (
              <p class={styles.appControl}>
                {APP_CONTROL[said()].said} {APP_CONTROL[said()].means}
              </p>
            )}
          </Show>

          {/* And whether this machine's disk has an sccache on it for a session
              to be handed. A language's own cache is its plugin's,
              cluster-wide, and stays on the Plugins page. */}
          <BuildCaches />

          {/* And the paths bound into every sandbox on this machine, whichever
              of the two sources said them — the installation's flags as the
              unit's read-only word, and the settings' own, which are added and
              taken away here. Each row says whether *this* machine's server can
              see what it names, which is the one thing a human cannot check
              from a phone: see `SandboxBinds.tsx`. The add field browses this
              device too, so a path is tapped together out of the directories
              that are actually there. */}
          <SandboxBinds />

          {/* And how much memory one session on this machine may take before the
              kernel ends it — the bound beside what a sandbox says a session may
              reach, written back to this device's own `config.yaml` over the
              hop. Nothing at all on a Mac's tab or a Windows device's, whose
              sandboxes bound the first and not the second: see
              `MemoryCeiling.tsx`. */}
          <MemoryCeiling />

          {/* And how much of this machine Verkstead helps itself to beside it:
              how many stages of one roadmap it works on this box together, and
              how many Conversations take a place on it. The ceiling's kind of
              fact rather than work policy, which is why they read together —
              and an Annex's are its Keeper's, written into its file at every
              boot, so that tab draws them with nothing to press: see
              `Concurrency.tsx`. */}
          <Concurrency keeper={props.keeper} />
        </div>
      </Match>
    </Choose>
  );
}

/// And what stands in its place where the device cannot be reached.
///
/// **Nothing is asked and nothing is offered.** The reading above this says the
/// device is unreachable and keeps everything it knew of it, this being where an
/// Unlink is pressed; what this line adds is why there is no configuration under
/// it, which is the one thing the reading cannot say. A page that asked anyway
/// would walk every address the device advertised at two seconds apiece to
/// arrive at the same sentence.
export function Unreachable(props: { name: string }): JSX.Element {
  return (
    <p class={styles.unreachable}>
      {props.name} can't be reached. Its configuration is read from the device
      itself, so there's nothing to show here until it answers.
    </p>
  );
}

//! What one device is configured as, drawn on that device's tab of the
//! **Devices** section: the body under the reading, and the line that stands
//! in its place where the device cannot be reached.
//!
//! **A fact about one machine is read and written on that machine's tab**
//! (ADR-0033). Whether Smart App Control is on, whether the server can see an
//! sccache, what is bound into a session's sandbox and how much memory one may
//! take are each true of one box and of no other, so they are drawn under the
//! name of the box they are true of — on a phone as readily as on the machine
//! itself, the call going to that member over the **Relay**.
//!
//! **The tab says which device it is and the parts read it**, rather than each
//! being handed one: the viewer has one account of which device a page is
//! reaching — see `reaching.ts` — and the parts already read it. The settings
//! read is keyed and addressed by it (see `useSettings` in `PathEditor.tsx`),
//! and so is the browse behind the binds' add field, so the read, the save and
//! the browse all address one device out of one account of which it is.
//!
//! **And a save goes back the way the read came**, which is what makes a tab
//! more than a reading: a figure typed on a member's tab is posted to that
//! member's own settings endpoint, built out of that member's reading, and the
//! file it answers with replaces that member's reading alone — see
//! `MemoryCeiling.tsx`, which is the first part here to be edited rather than
//! only said.
//!
//! **An unreachable member's tab asks it nothing.** Where the membership's last
//! dial found nothing, [`Unreachable`] stands where this body would, and this
//! component is never drawn — so no read goes out at all and a sleeping laptop
//! is not something the page sits spinning on. A member that *was* reachable
//! and refused the hop is the other case, and that one is said rather than
//! hidden: the refusal is the hop's own wording, drawn by the part that asked
//! for it, and the app does not go back for three more of them (see `retrying`
//! in `api/client.ts`).

import { Show, type JSX } from "solid-js";

import { APP_CONTROL } from "../appControl";
import styles from "./Configuration.module.css";
import { BuildCaches } from "./Languages";
import { MemoryCeiling } from "./MemoryCeiling";
import { useSettings } from "./PathEditor";

/// The configuration itself: the standing line where there is one, then the
/// parts, each under its own heading.
///
/// **Drawn inside the tab's `Reaching`**, which is what says whose
/// configuration this is — see `Devices.tsx`, which is where the tab provides
/// it. Nothing here names a device: a part that asked would be a second account
/// of what the tab already says.
export function Configuration(): JSX.Element {
  const settings = useSettings();

  return (
    <div class={styles.parts}>
      {/* Whether Smart App Control is on, over the parts.

          **Said where it was said, now under the name of the machine it is
          about.** It is a reading of one Windows box rather than a setting, and
          it is read long after the wizard said it — which is exactly what a tab
          reached from a phone is for. A device whose reading says nothing draws
          no line, which is every Mac and every Linux box and every Windows box
          the setting is off on.

          Drawn as the warning it is, which is the shape the part below already
          wears for a condition of its own. Read-only, and nothing beside it to
          press: turning the setting off is the human's one-way decision in
          Windows Security, and Verkstead never writes it. The words are the
          wizard's — see `APP_CONTROL`. */}
      <Show when={settings.data?.app_control}>
        {(said) => (
          <p class={styles.appControl}>
            {APP_CONTROL[said()].said} {APP_CONTROL[said()].means}
          </p>
        )}
      </Show>

      {/* And whether this machine's disk has an sccache on it for a session to
          be handed. A language's own cache is its plugin's, cluster-wide, and
          stays on the Plugins page. */}
      <BuildCaches />

      {/* And how much memory one session on this machine may take before the
          kernel ends it — the bound beside what a sandbox says a session may
          reach, written back to this device's own `config.yaml` over the hop.
          Nothing at all on a Mac's tab or a Windows device's, whose sandboxes
          bound the first and not the second: see `MemoryCeiling.tsx`. */}
      <MemoryCeiling />
    </div>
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

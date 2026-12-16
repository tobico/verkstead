//! The devices this workbench is one of, on the settings page: this machine,
//! and every other in its cluster.
//!
//! **A settings section of its own** (ADR-0033), which reverses the choice
//! ADR-0020 took. The list was the third section of the Remote Access pane,
//! because linking two machines is how this one is reached as much as the
//! serve and the key are. What has changed since is the list itself — it has
//! grown the Discovered rows, the pending joins and a per-row Update — and
//! what is arriving on it, which is each device's whole Sandbox configuration
//! on a tab of its own. That is more than a section of somebody else's pane
//! carries, so there is a `devices` word, a card and a route of its own now,
//! and Remote Access is left with what is about reaching *this* machine.
//!
//! **And a tab is where that device is configured**, not only where it is read
//! — see [`Configuration`](./Configuration.tsx), which is the body under the
//! reading. What a sandbox holds and how much of the box Verkstead takes are
//! facts about one machine, so they are drawn under the name of the machine
//! they are true of and asked of that machine over the **Relay**: the tab
//! provides the device and everything inside it reads it, so the read, the save
//! and the browse address one device out of one account of which it is. The
//! root **Sandbox** section those parts stood in is gone, whole: there is no
//! card, no pane and no `sandbox` word, and a sandbox is configured here.
//!
//! **The card says how many devices are linked to this one** — *other*
//! devices, this one being the tab the strip already holds, and nought said as
//! a sentence rather than as a silence. Counted off the members the reading
//! holds rather than answered beside them, so the sentence and the strip cannot
//! come to disagree about one membership. And after it *update available*, where
//! any device of the cluster is behind the latest stable release: the one
//! thing on this page somebody would want to be told without opening the pane.
//!
//! **And after both, what this device's own configuration is waiting on** — see
//! [`waiting`]: *no sccache*, *1 bind unseen*, *Smart App Control enforcing*,
//! which is what the Sandbox card said before that card went. A warning the
//! open tab alone shows is one nobody opens the tab to find, so they are said
//! where somebody scanning the settings meets them, drawn as the warnings they
//! are. **This device's own and no member's**: that is read off the one
//! settings query every section of this page shares, so the card asks nothing
//! the page was not asking already — where a line about a member's would be a
//! middle pane dialling every machine in the cluster each time it was drawn,
//! and saying nothing about the sleeping ones.
//!
//! The membership itself is a reading rather than a setting, and the two are
//! two reads: the name is the hostname, the word for the OS is the platform's
//! own — *Linux (WSL)* where the kernel says so, which is the one case a
//! hostname cannot tell apart — and the addresses are read off the machine's
//! interfaces at the moment it answers.
//!
//! **A strip of tabs over a body** — see [`Cluster`]: this device's tab first,
//! then a tab apiece for the devices linked to it, each labelled with the
//! hostname and the mark for its OS, and under the strip the whole reading of
//! the one showing. One shape always, the strip being drawn as one tab where
//! nothing is linked, because linking is reached from this pane on a device
//! that has never linked. Which tab is showing is read off the path, the way
//! the settings' own openings are, and under the reading stands that device's
//! own configuration, whole. What is read off this machine on its own tab is
//! what a member answers with on its.
//!
//! **Every member's tab carries an Unlink and this device's tab does not**,
//! there being nothing to unlink this machine from itself. It is the second of
//! the two departures this pane makes from *nothing is confirmed twice* — Add
//! is the first — and it departs for the reason Remove on a Repo does: it
//! cannot be taken back, so it is asked once, over the page, naming the device
//! — see [`Confirm`]. What it does is not cut this device's own half of a link
//! but take the device out of the cluster for everybody, which is what the
//! card says in the sentence under the name.
//!
//! **Save an Annex's tab, which reads *annex of* its Keeper and has none**
//! (ADR-0024) — *annex of this device* on the Keeper itself — and its Keeper's
//! tab on the Annex, which has none either: the membership is the Keeper's,
//! and the server refuses the press on both. An Annex's tab is where its
//! Keeper reaches **Components**, by a link in the body: the row was pressed
//! whole to open that pane, and a press on a tab is what turns to the tab.
//!
//! **And whose Annex a device is reaches the body with it**, which is the one
//! fact down there that is the cluster's rather than that device's own file's:
//! an Annex's at-once numbers are its Keeper's, written into its `config.yaml`
//! at every boot (ADR-0033, amending ADR-0024), so its tab draws them with
//! nothing to press and a line saying whose they are. Everything else on it is
//! the Annex's own — see [`Concurrency`](./Concurrency.tsx).
//!
//! **A member the last dial could not reach is the same tab, its body dimmed,
//! reading *unreachable*.** It is not taken off the strip and nothing about it
//! is left out: a machine with its lid shut is still one of this cluster, and
//! what the body says is that a press on it would find nobody there. Which is
//! this device's own finding rather than anything the far end said, so it
//! arrives beside the identity rather than in it — and its Unlink is drawn and
//! works exactly as a live one's, the machine that is never coming back being
//! most of what the press is for. **What such a tab has none of is the
//! configuration**, that being the one thing on it that is not already in
//! hand: a line stands where the body would, saying why, and nothing is asked
//! of the device at all — see [`Unreachable`](./Configuration.tsx).
//!
//! **And a ghost + at the end of the strip, which is where linking is** — see
//! [`Linking`], the one card both halves of it stand on. The **+** is not a
//! device and the strip is what it stands in; what it opens is the app's one
//! modal, holding the [`Discovered`] list with an **Add** on each row and the
//! box for an address somebody types. Nothing draws either of them anywhere
//! else.
//!
//! **Both halves together, which is the whole reason that card exists.** A
//! device on this LAN or this tailnet is a row with one press on it — what
//! another Verkstead said about itself, over mDNS or when it was asked: its
//! name, the mark for its OS, the addresses it was found at, and where it was
//! found, *LAN*, *Tailscale*, or both words where both halves found it, one
//! machine being one row. A device neither half reaches is an address somebody
//! types, which is what covers a Windows machine and the WSL on it. They are two
//! ways of asking one question, and somebody who opened the card came to link a
//! machine rather than to pick which way to look for one.
//!
//! **A reading of its own rather than a field of the membership**, and that is
//! what keeps the two apart: a browse hears something every few seconds, and the
//! cluster's own tabs are not re-read for any of it — see [`useDiscovered`]. Its
//! own kind of Nudge carries the rows, so a device turning up draws one without a
//! reload; and because a browse is cold when it starts, the first answer is empty
//! however many machines are out there. Which is why the empty list reads as one
//! still listening rather than as a network with nothing on it. The one thing on
//! an interval here is the *asking*, which is what tells the server somebody is
//! still looking — see [`LOOKING`].
//!
//! **And the card is what holds the browse open** rather than arranging it: a
//! browse nothing has read for five minutes is dropped, so the read made as the
//! card is built starts a fresh one and the asking goes up and down with the
//! card. Nothing is asked of the server while nobody is looking.
//!
//! Members are not in that list, nor is this device, nor is a device a press has
//! already been made on — the server leaves all three out, so a device moves from
//! the list to the strip rather than being drawn in both.
//!
//! **And a press on either half is a Join.** A row's names the device rather than
//! one of its addresses: the row holds every place this machine found that
//! device, and the server works down them in the order it found them. A typed
//! address is asked at the port it carries, and at the peer port otherwise —
//! every device answers there unless its host was told another. A row that had
//! gone stale — nothing answered at any of the addresses it was found at — is
//! refused in the words the dial put it in, naming the device, and dropped from
//! the list: nothing is there to draw. A device that answered and merely said no
//! keeps its row, because it is exactly where the row said it was.
//!
//! **And what either press leaves is a tab of its own** — see [`Waiting`] —
//! reading *waiting for confirmation on* the device that answered, with **this
//! device's own fingerprint** under it and a Cancel. This device's rather than
//! the far end's, deliberately: the modal over there draws the same string, and
//! the pair exists for one person reading a phone and another reading a screen to
//! compare by eye. Which is also why it is a tab rather than a row inside the
//! card: that comparison is made while walking to the other machine, and a row
//! the card took away with it would have gone at exactly that moment. Nothing has
//! been agreed while such a tab is drawn, so it is not a member and counts for
//! nothing on the card. A request nobody answered inside ten minutes reads
//! expired, and one the far end came back and said no to reads refused; both are
//! dismissed by the same press that cancels a live one, and the tab is left
//! standing rather than taken away — somebody pressed Add and is owed the answer.
//! What ends it the other way is the far end saying yes, which arrives as a
//! member and takes the tab with it.

import { useMutation, useQueryClient } from "@tanstack/solid-query";
import {
  For,
  Match,
  Show,
  Switch as Choose,
  createSignal,
  createUniqueId,
  type JSX,
} from "solid-js";

import { faHourglassHalf, faPlus } from "@fortawesome/free-solid-svg-icons";

import { AnnexMark, keeperOf } from "../AnnexMark";
import { Icon } from "../Icon";
import { Modal } from "../Modal";
import { PaneSticky } from "../Panes";
import { ON_A_CARD } from "../appControl";
import {
  addDevice,
  addFound,
  cancelJoin,
  loadDiscovered,
  unlinkDevice,
  updateAll,
  updateMember,
  updateThisDevice,
} from "../api/client";
import type {
  DeviceIdentity,
  DevicesView,
  DiscoveredDevice,
  InstallKind,
  LinkedDevice,
  PendingJoin,
  SettingsView,
} from "../api/types";
import { listed, osIcon, sessionsOn, useDevices } from "../devices";
import { useReading } from "../freshness";
import { Empty, ErrorLine, Note } from "../notices";
import { Reaching, type Device } from "../reaching";
import { PaneHead } from "../workbench/PaneHead";
import { Configuration, Unreachable } from "./Configuration";
import styles from "./Devices.module.css";
import { cacheWarnings } from "./Languages";
import { useSettings } from "./PathEditor";
import { bindWarnings } from "./SandboxBinds";
import { SettingsCard } from "./SettingsCard";

/// How often an open pane says it is still looking, in milliseconds — see
/// [`useDiscovered`], which is the one reading on this page with an interval.
///
/// **Not a poll for the rows.** Those arrive as a `discovered` Nudge, the way
/// every other list in this viewer arrives (ADR-0009). What this is for is the
/// server's own browse, which is held open by the list being read and dropped
/// once nothing has read it for five minutes: a browse that has heard nothing new
/// announces nothing, so on a quiet LAN nothing would read this list at all and
/// the browse would stop under a pane somebody is sitting in front of.
///
/// A minute, which is five renewals inside that spell — so a tick lost to a slow
/// answer costs nothing — and slow enough that the tailnet probe this read also
/// makes is a handful of dials a minute rather than a burst.
///
/// **And it stops whenever nobody is looking**, which is what keeps it from being
/// the poll ADR-0009 retired: the interval goes with the pane, and a tab in the
/// background is not ticking either. Such a browse is dropped, rightly — and the
/// read a tab does on coming back to the front starts a fresh one.
const LOOKING = 60 * 1000;

/// And the devices out there that this one is *not* in a cluster with, which is
/// the Discovered list under those rows.
///
/// **A read of its own beside the one above rather than a field of it**, and that
/// is what it is for: a browse hears something every few seconds, and a list
/// arriving on the same answer as the membership would be the rows the pane had
/// already drawn replaced each time the LAN said anything. What a `discovered`
/// Nudge re-reads is this and nothing else.
///
/// **And this read is what holds the browse open.** The server starts browsing
/// when it is first asked and stops once nothing has asked for a spell — a phone
/// that closes a tab says nothing — so the first answer is empty or short and the
/// rows arrive over the seconds after it, each announced.
///
/// **Which is why this one reading is on an interval** — see [`LOOKING`]. The
/// rows still arrive by Nudge, exactly as ADR-0009 has every other list in this
/// viewer arrive: what the interval is for is not the data but the *saying that
/// somebody is still looking*, which is the one thing a Nudge cannot carry. A
/// browse that has heard nothing new announces nothing, so on a quiet LAN a pane
/// sitting open would go a whole spell without a read and the server would stop
/// browsing under it — and the device the human is waiting for, started a few
/// minutes after they opened the pane, would never be heard at all.
///
/// **It is also what makes the probe of the tailnet happen**, which is the other
/// half of the list and is asked rather than heard: a tailnet has no multicast for
/// a device to announce itself over, so the server asks its peers as this is read.
/// Which is why the answer can take a moment where the LAN half is instant, and
/// why the tailnet rows are in the first answer rather than arriving after it —
/// and why the interval is a minute rather than a few seconds.
///
/// Merged by the device id, like the reading above and for its reason: a browse
/// that heard one more device leaves the rows it already drew alone. So an
/// interval that answers the same rows leaves the page exactly as it stands.
/// **And nothing of it is kept once the card goes**, which is the other half of
/// the card holding the browse open: a browse nothing has read for five minutes
/// is dropped, so rows kept from the last visit would be a card drawing a list
/// of machines against a browse that is no longer running. `gcTime: 0` is what
/// says so — the reading goes with the card, and the read that builds the next
/// one starts a browse of its own, which is cold and fills over the seconds
/// after it exactly as the first was.
function useDiscovered() {
  return useReading(() => ({
    queryKey: ["discovered"],
    queryFn: loadDiscovered,
    refetchInterval: LOOKING,
    gcTime: 0,
    freshness: { reconcile: "device" },
  }));
}

/// How many devices are linked to this one, as a sentence.
///
/// The line the card carries — *other* devices, because this device is the tab
/// the strip already holds and nothing is linked to itself. Nought is a sentence
/// rather than a silence: a workbench that says nothing about devices reads as
/// one that has not heard of them.
///
/// Counted off the members the reading holds rather than answered beside them,
/// so the sentence and the strip cannot come to disagree about one membership.
function linked(count: number): string {
  if (count === 0) return "no devices linked";

  return `${count} ${count === 1 ? "device" : "devices"} linked`;
}

/// What is waiting on the human about **this device's** own configuration, in
/// the fewest words that name each — the line the card carries after the count.
///
/// **The Sandbox card said these, and there is no Sandbox card** (ADR-0033):
/// every part of that section is a fact about one machine and has gone to that
/// machine's tab, so the warnings went with them. A warning the open tab alone
/// shows is one nobody opens the tab to find — *no sccache*, *1 bind unseen*
/// and *Smart App Control enforcing* are exactly what somebody scanning the
/// settings has to meet — so this card takes them over, it being where a device
/// is now read.
///
/// **This device's own, and no member's.** The reading behind it is the one
/// every section of this page shares, which is this machine's; a member's
/// warnings are on that member's tab, because a card that said them would be a
/// middle pane asking every device in the cluster over the hop each time it was
/// drawn — and saying nothing for the sleeping ones.
///
/// The machine's own condition leads, it being about neither of the other two:
/// what a session can do with what it builds, over what the caches and the
/// binds hand it.
function waiting(told: SettingsView | undefined): string[] {
  if (told === undefined) {
    return [];
  }

  return [
    ...(told.app_control ? [ON_A_CARD[told.app_control]] : []),
    ...cacheWarnings(told),
    ...bindWarnings(told.paths),
  ];
}

/// Whether any device of this cluster is behind the latest stable release,
/// which is the tag the card carries after the count.
///
/// This device and the members together, because the card is about the cluster
/// rather than about the machine the page came from: a member two releases back
/// is the thing somebody wants to be told, and it is the tab they would never
/// have gone looking for. The verdict is the server's own, out of the Update
/// Notice's check, so nothing is tagged with that check off.
function behind(list: DevicesView): boolean {
  return (
    list.this_update_available !== null ||
    list.members.some((member) => member.update_available)
  );
}

/// What devices there are, as the card that opens the section.
export function DevicesCard(props: {
  /// Whether the pane beside this is the one that is open.
  open: boolean;
  /// What pressing it does, which is opening that pane.
  press: () => void;
}): JSX.Element {
  const devices = useDevices();

  // What this machine is configured as, which is what the warnings after the
  // count are read off — the same reading every section of this page shares,
  // so the card makes no read the page was not making already.
  const settings = useSettings();

  return (
    <Choose>
      <Match when={devices.isPending}>
        <Empty>Reading the devices…</Empty>
      </Match>
      <Match when={devices.isError}>
        <ErrorLine>
          The devices couldn't be read. {devices.error?.message}
        </ErrorLine>
      </Match>
      <Match when={devices.data}>
        {(here) => {
          const said = () => waiting(settings.data);

          return (
            <SettingsCard
              class={styles.devicesCard}
              title="Devices"
              open={props.open}
              press={props.press}
              // Only what this device's configuration is waiting on: the count
              // is the cluster as it stands and the release tag is a fact about
              // it, neither of them anything to put right here.
              warn={said().length > 0}
              status={
                <>
                  {linked(here().members.length)}
                  <Show when={behind(here())}> · update available</Show>
                  <For each={said()}>{(what) => <> · {what}</>}</For>
                </>
              }
            />
          );
        }}
      </Match>
    </Choose>
  );
}

/// And the pane the card opens: the strip of tabs with the one showing under
/// it, the Discovered rows below that, the box that links one by address, and
/// the joins waiting to be answered.
export function DevicesPane(props: {
  /// The way back to the settings, which is the pane this one was entered from.
  back: () => void;
  /// Which device's tab the path names, or `null` where it names none — read
  /// off the URL by the settings page and handed in, so that which tab is
  /// showing has one account rather than two (see `openings.ts`).
  showing: string | null;
  /// And turning to a tab, which is a navigation to where that tab stands.
  show: (device: string) => void;
  /// And the way to the Components pane, which the link on this device's own
  /// Annex's tab opens — the settings page's to say, where it has one.
  components?: () => void;
}): JSX.Element {
  return (
    <>
      <PaneSticky>
        <PaneHead back={{ to: "Settings", go: props.back }} title="Devices" />
      </PaneSticky>

      <Devices
        showing={props.showing}
        show={props.show}
        components={props.components}
      />
    </>
  );
}

/// The devices this workbench is one of: this one, and every other in its
/// cluster. The body of [`DevicesPane`], whole.
///
/// **It asks nothing of Tailscale**, which is what the move out of that pane
/// settled for good (ADR-0033): a machine that has never heard of a tailnet has
/// a device identity all the same, and the list that stood on every state of
/// the Remote Access pane for exactly that reason now stands in a pane where
/// the question never arises.
///
/// The name is the hostname the machine answers to and the mark beside it is
/// the word for its OS — a WSL wears a mark of its own and reads *Linux (WSL)*,
/// which is what tells it from the Windows it shares a hostname with, and the
/// case a cluster of two tabs is drawn for. *This device* is what
/// marks which of them is this machine, and it is what stands where a member's
/// tab carries its **Unlink**: there is nothing to unlink this machine from
/// itself.
///
/// A member the last dial found nothing at is dimmed and reads *unreachable*,
/// which is the one other way a member's tab is drawn — and its Unlink works
/// exactly as any other's, a machine that is never coming back being most of
/// what the press is for.
///
/// **And linking is behind the ghost + at the end of the strip** — see
/// [`Linking`]. Everything else on this pane is the machine read again, and
/// both halves of the one thing that is typed rather than read stand together
/// on a card of their own.
///
/// **The asking is this component's**, rather than each tab's, for the reason
/// the Repos pane keeps it above its list: the card names the device it is
/// about, and one card over a pane is one thing on the page at a time. The
/// device a press asked about is held here and given to it.
function Devices(props: {
  /// Which device's tab the path names, or `null` where it names none — see
  /// [`Cluster`], which is what resolves it against what is linked.
  showing: string | null;
  /// And turning to a tab.
  show: (device: string) => void;
  /// What the link on this device's own Annex's tab does — see [`Cluster`].
  components?: () => void;
}): JSX.Element {
  const devices = useDevices();

  // The device a press on Unlink asked about, while the card asking is up — or
  // `null` while none is. The whole identity rather than its id: the card names
  // it, and the press is made from the card rather than from the tab.
  const [asking, setAsking] = createSignal<DeviceIdentity | null>(null);

  const queries = useQueryClient();

  // Whether the card behind the ghost **+** is up — see [`Linking`]. Held here
  // rather than inside the card because the **+** is on the strip and every way
  // out of the card is the card's: one signal is what both ends set.
  const [linking, setLinking] = createSignal(false);

  /// What either half of the linking answers with: the section read again, the
  /// card shut, and the pane turned to the tab the press left.
  ///
  /// **Turned to it**, because that tab *is* the answer to the press. The row
  /// this replaced stood on the pane under the box that made it, and a strip
  /// that merely grew a tab somewhere along it would put the fingerprint two
  /// people are about to compare one press away. Which join is the new one is
  /// read off the answer against the reading the press was made from, there
  /// being nothing else that tells one request from another.
  const landed = (reading: DevicesView) => {
    const already = new Set(
      (devices.data?.pending ?? []).map((join) => join.request),
    );

    queries.setQueryData(["devices"], reading);
    setLinking(false);

    const fresh = reading.pending.find((join) => !already.has(join.request));
    if (fresh !== undefined) props.show(fresh.request);
  };

  // And the press itself, which answers with the section read again — so the
  // tab goes out of this answer rather than out of a second request, the way
  // Add and Cancel below are answered.
  const drop = useMutation(() => ({
    mutationFn: (device: string) => unlinkDevice(device),
    onSuccess: (reading: DevicesView) =>
      queries.setQueryData(["devices"], reading),
  }));

  /// And what the press on the card that asked does, which is the unlink.
  const confirmed = () => {
    const device = asking();
    setAsking(null);

    if (device !== null) drop.mutate(device.device);
  };

  // And this device's own Update, asked first — see [`useThisUpdate`].
  const update = useThisUpdate(devices);

  // The member a press on Update asked about, while the card asking is up —
  // or `null` while none is. Its id rather than its reading, so the card names
  // the sessions running there as the section read again says them.
  const [updatingAsked, setUpdatingAsked] = createSignal<string | null>(null);

  // The member the card is about, out of the latest reading.
  const asked = (): LinkedDevice | undefined =>
    devices.data?.members.find(
      (member) => member.identity.device === updatingAsked(),
    );

  // And the press itself, answered with the section read again: *updating…*
  // from that answer, or the line saying why not on the member's tab.
  const tell = useMutation(() => ({
    mutationFn: (device: string) => updateMember(device),
    onSuccess: (reading: DevicesView) =>
      queries.setQueryData(["devices"], reading),
  }));

  /// A press on a member's Update, which asks first — with the section read
  /// again, so the sessions the card names are the ones running as it is
  /// drawn.
  const askUpdate = (member: LinkedDevice) => {
    void queries.invalidateQueries({ queryKey: ["devices"] });
    setUpdatingAsked(member.identity.device);
  };

  /// And the press on the card, which tells the member.
  const updateConfirmed = () => {
    const device = updatingAsked();
    setUpdatingAsked(null);

    if (device !== null) tell.mutate(device);
  };

  return (
    <section class={styles.devices}>
      <Choose>
        <Match when={devices.isPending}>
          <Empty>Reading the devices…</Empty>
        </Match>
        {/* A read failing while this device's own Update is going is the
            server going away to be relaunched, which the tab says rather than
            the failure: *restarting…* until the new one answers. */}
        <Match
          when={
            devices.isError && devices.data?.this_updating
              ? devices.data
              : null
          }
        >
          {(here) => (
            <Cluster
              of={here()}
              showing={props.showing}
              show={props.show}
              link={() => setLinking(true)}
              restarting
              unlink={setAsking}
              unlinking={drop.isPending}
              components={props.components}
            />
          )}
        </Match>
        <Match when={devices.isError}>
          <ErrorLine class={styles.failure}>
            The devices couldn't be read. {devices.error?.message}
          </ErrorLine>
        </Match>
        <Match when={devices.data}>
          {(here) => (
            <Cluster
              of={here()}
              showing={props.showing}
              show={props.show}
              link={() => setLinking(true)}
              update={update.ask}
              updating={update.press.isPending}
              updateMember={askUpdate}
              telling={tell.isPending}
              unlink={setAsking}
              unlinking={drop.isPending}
              components={props.components}
            />
          )}
        </Match>
      </Choose>

      <Show when={update.press.isError}>
        <ErrorLine class={styles.failure}>
          This device couldn't be updated. {update.press.error?.message}
        </ErrorLine>
      </Show>

      <Show when={drop.isError}>
        <ErrorLine class={styles.failure}>
          The device couldn't be unlinked. {drop.error?.message}
        </ErrorLine>
      </Show>

      <Show when={tell.isError}>
        <ErrorLine class={styles.failure}>
          The device couldn't be updated. {tell.error?.message}
        </ErrorLine>
      </Show>

      {/* And both halves of linking, behind the ghost **+** at the end of the
          strip: what a browse heard, with a press apiece that needs nothing
          typed, and the box for the devices a browse cannot reach. */}
      <Linking open={linking()} close={() => setLinking(false)} landed={landed} />

      {/* Asked before anything happens, the way Remove on a Repo is: one press
          in a list, on a phone, that cannot be taken back. */}
      <Confirm
        open={asking() !== null}
        question={`Unlink ${asking()?.name ?? ""}?`}
        why="It leaves the cluster for every device and is told to forget the rest, so linking it again needs somebody to allow it."
        verb="Unlink"
        keep={() => setAsking(null)}
        act={confirmed}
      />

      {/* And this device's own Update, asked for the same reason: what it
          stops is every session running here (ADR-0027). */}
      {update.card}

      {/* And a member's, asked for that reason too: what it stops is every
          session running there. */}
      <Confirm
        open={asked() !== undefined}
        question={`Update ${asked()?.identity.name ?? ""}?`}
        why={updateWhy(
          asked()?.update_release ?? null,
          asked()?.running ?? [],
          asked()?.running_drafts ?? 0,
        )}
        verb="Update"
        keep={() => setUpdatingAsked(null)}
        act={updateConfirmed}
      />
    </section>
  );
}

/// This device's own Update, as both places that offer it press it: its
/// Devices tab, and the Update Notice's banner (ADR-0027, *A device updates
/// itself*). One press each, and the same card in front of either — the one
/// asking *Update wolf?* with the release and the sessions running here.
///
/// The press answers with the Devices section read again, so the tab reads
/// *updating…* from that answer and is then polled through the restart — see
/// [`useDevices`]. `card` is drawn wherever the press is offered; it is up
/// only between a press and the answer to it.
export function useThisUpdate(devices: ReturnType<typeof useDevices>) {
  const queries = useQueryClient();

  const press = useMutation(() => ({
    mutationFn: updateThisDevice,
    onSuccess: (reading: DevicesView) =>
      queries.setQueryData(["devices"], reading),
  }));

  // Whether the card asking is up. Asked before anything happens, because the
  // restart stops every session here.
  const [asking, setAsking] = createSignal(false);

  /// A press on Update, which asks first — with the section read again, so
  /// the sessions the card names are the ones running as it is drawn.
  const ask = () => {
    void queries.invalidateQueries({ queryKey: ["devices"] });
    setAsking(true);
  };

  /// And the press on the card, which is the Update.
  const confirmed = () => {
    setAsking(false);
    press.mutate();
  };

  const card = (
    <Confirm
      open={asking() && devices.data !== undefined}
      question={`Update ${devices.data?.this.name ?? ""}?`}
      why={updateWhy(
        devices.data?.this_update_available ?? null,
        devices.data?.this_running ?? [],
        devices.data?.this_running_drafts ?? 0,
      )}
      verb="Update"
      keep={() => setAsking(false)}
      act={confirmed}
    />
  );

  return {
    press,
    ask,
    card,
    /// Whether Update is offered at all: see [`offeredUpdate`].
    offered: (): boolean =>
      devices.data !== undefined && offeredUpdate(devices.data),
  };
}

/// **Update all**, as the Update Notice's banner presses it: every member
/// whose tab offers Update, told at once, and this device last where its own
/// tab offers it (ADR-0027, *Members first, this device last*). The server
/// runs it to its end, so the page that pressed can close.
///
/// Offered where it would update a member — with none, it would be this
/// device's own Update, which the banner already carries — and not while one
/// is going. The card names every device it updates, this one last, and the
/// sessions running on all of them.
export function useUpdateAll(devices: ReturnType<typeof useDevices>) {
  const queries = useQueryClient();

  const press = useMutation(() => ({
    mutationFn: updateAll,
    onSuccess: (reading: DevicesView) =>
      queries.setQueryData(["devices"], reading),
  }));

  const [asking, setAsking] = createSignal(false);

  // The members it tells, out of the latest reading.
  const members = (): LinkedDevice[] =>
    devices.data?.members.filter(offeredMemberUpdate) ?? [];

  // And this device, where it goes last.
  const last = (): DeviceIdentity | null =>
    devices.data !== undefined && offeredUpdate(devices.data)
      ? devices.data.this
      : null;

  const names = (): string[] => [
    ...members().map((member) => member.identity.name),
    ...(last() === null ? [] : [last()!.name]),
  ];

  const why = (): string => {
    const told = members();
    const here = last();
    const release =
      devices.data?.this_update_available ?? told[0]?.update_release ?? null;

    const branches = [
      ...told.flatMap((member) => member.running),
      ...(here === null ? [] : (devices.data?.this_running ?? [])),
    ];
    const drafts =
      told.reduce((count, member) => count + member.running_drafts, 0) +
      (here === null ? 0 : (devices.data?.this_running_drafts ?? 0));

    if (names().length < 2) return updateWhy(release, branches, drafts);

    return updateWhy(release, branches, drafts, "Each", here?.name ?? null);
  };

  const ask = () => {
    void queries.invalidateQueries({ queryKey: ["devices"] });
    setAsking(true);
  };

  const confirmed = () => {
    setAsking(false);
    press.mutate();
  };

  const card = (
    <Confirm
      open={asking() && names().length > 0}
      question={`Update ${listed(names())}?`}
      why={why()}
      verb="Update all"
      keep={() => setAsking(false)}
      act={confirmed}
    />
  );

  return {
    press,
    ask,
    card,
    /// Whether one is going, pressed here or on any workbench of this device.
    going: (): boolean => devices.data?.updating_all ?? false,
    /// Whether Update all is offered: a member to update, and none going.
    offered: (): boolean =>
      members().length > 0 && !(devices.data?.updating_all ?? false),
  };
}

/// What an Update does, as its confirm card says it: the release the device
/// restarts on, and the sessions running there, which the restart stops and
/// startup resumes (ADR-0027, *A confirm card names the sessions that will be
/// stopped*). Each branch by name and the drafts counted, *rate-limiting and
/// 2 drafts*. With none running, the release alone. The same words on this
/// device's card and a member's, and Update all's — *Each restarts on
/// Verkstead 0.3.0, wolf last, …*, naming the device that goes `last`.
function updateWhy(
  release: string | null,
  branches: string[],
  drafts: number,
  who = "It",
  last: string | null = null,
): string {
  const after = last === null ? "" : `, ${last} last`;
  const onto = `${who} restarts on Verkstead ${release ?? "the latest release"}${after}`;
  const sessions = sessionsOn(branches, drafts);

  if (sessions === null) return `${onto}.`;

  return `${onto}, and ${sessions} will be stopped and resumed.`;
}

/// What a press on a device's tab is answered with before anything has
/// happened: the question naming the act and the device, one sentence of what
/// it does, and the two ways out. Unlink asks it, and Update on this device's
/// own tab.
///
/// The device is named on the card because the tab it was pressed on is behind
/// it — the shape the Repos pane's confirm takes, for its reason: a card reading
/// *Unlink this device?* over a strip of them would be asking about whichever
/// tab the human remembers pressing.
///
/// And the sentence under the name is what makes each press different from
/// every other in the app: an Unlink is not this device's own half of a link
/// being cut, it is the device leaving the cluster for everybody; an Update
/// stops every session running here.
function Confirm(props: {
  /// Whether the card is up.
  open: boolean;
  /// The question, *Unlink crow?*.
  question: string;
  /// And the one sentence of what the press does.
  why: string;
  /// And the press's own verb.
  verb: string;
  /// The way back, which is what Escape and a press on the backdrop come to as
  /// well: every way out of this card but the one button leaves things alone.
  keep: () => void;
  /// And the press it asked about, made.
  act: () => void;
}): JSX.Element {
  // The heading's own id, for the `aria-labelledby` that names the card by it.
  const id = createUniqueId();

  return (
    <Modal
      class={styles.confirming!}
      open={props.open}
      close={props.keep}
      labelledBy={id}
    >
      <p id={id} class={styles.confirmingTitle}>
        {props.question}
      </p>
      <p class={styles.confirmingWhy}>{props.why}</p>
      <div class={styles.confirmingOut}>
        {/* Both classes, as every confirm pair in the app carries them: the
            global one is the paint, and the module's is what the card stands
            the filled press out of. */}
        <button
          type="button"
          class={`${styles.secondary!} secondary`}
          onClick={() => props.keep()}
        >
          Cancel
        </button>
        <button type="button" onClick={() => props.act()}>
          {props.verb}
        </button>
      </div>
    </Modal>
  );
}

/// The cluster: a strip holding a tab per device, and under it the tab that is
/// showing — this device's first, then a tab apiece for the devices linked to
/// it, then the joins this one has asked for and not been answered on, and last
/// the ghost **+** that opens the linking.
///
/// **This device's tab leads** rather than being sorted among them — it is the
/// tab somebody opening this pane is looking for, and the only one read off the
/// machine the page is served from. The members follow in the order the reading
/// gives them, which is by the name each is shown under. Each tab is labelled
/// with the hostname and the mark for its OS, the mark being what tells a
/// Windows machine from the WSL that answers to the same hostname.
///
/// **Tabs are buttons that say which they are**, carrying `aria-pressed` — the
/// way the Code pane's tab strip and the Output pane's Transcript/Screen switch
/// are written, rather than an ARIA tablist. They are all always there,
/// `aria-pressed` is the one word that says which is showing, and what each one
/// does is show something that is already read.
///
/// **One shape always**: the strip is drawn where nothing is linked too, as one
/// tab. A flat list that grew tabs at the second device was turned down as two
/// shapes for one thing — and linking is reached from this pane on a device that
/// has never linked.
///
/// **Which tab is showing is read off the path**, the way the settings' own
/// openings are: the child segment is resolved against the members and this
/// device here, and one naming no device of this cluster shows this device's
/// with the URL left exactly as it was — a URL is a record of what was picked
/// rather than a promise that it is still there.
///
/// **This device's tab is the one without an Unlink**, which is why the press is
/// given to the members alone rather than to [`Reading`] for every tab to
/// decide: there is nothing to unlink this machine from itself, and a tab that
/// has no press is a tab that is handed none.
///
/// **And an Annex's tab has none either, nor its Keeper's on the Annex**
/// (ADR-0024, *The Keeper's Join*): the membership is the Keeper's, and the
/// server refuses the press on both. An Annex's tab says whose it is instead —
/// see [`keeperOf`].
///
/// **A join waiting to be answered is a tab too**, after the members: nothing
/// has been agreed, so it is not a member and counts for nothing on the card —
/// but the fingerprint on it is compared by eye while somebody walks to the
/// other machine, and a row inside the **+** card would have gone with the card
/// at exactly that moment. What the path names such a tab under is the request,
/// there being no Device Id for a machine nothing has been agreed with.
///
/// **And the + is a ghost tab at the end of the strip**, which is the one thing
/// on it that is not a tab: it turns to nothing, so there is nothing for
/// `aria-pressed` to say about it, and what it opens is the card both halves of
/// linking stand on — see [`Linking`].
///
/// **The body under the strip is told which device it is**, by the one value
/// the viewer's device dimension is made of — see `reaching.ts`. Everything
/// drawn inside a tab reads that rather than being handed it, so the
/// configuration under the reading asks the machine the tab is for, and the
/// path field inside it browses that same machine, without either of them being
/// told twice. This device's own tab provides `null`, which is what the read it
/// has always made is keyed by.
function Cluster(props: {
  of: DevicesView;
  /// Which device's tab the path names, or `null` where it names none.
  showing: string | null;
  /// And turning to a tab, which is the whole of what pressing one does.
  show: (device: string) => void;
  /// And what the ghost **+** at the end of the strip opens, which is the one
  /// card both halves of linking stand on.
  link: () => void;
  /// Whether this device's server has stopped answering mid-Update, which its
  /// tab reads as *restarting…* — see [`Devices`].
  restarting?: boolean;
  /// What Update on this device's own tab does, where it is drawn.
  update?: () => void;
  /// And whether that press is going through.
  updating?: boolean;
  /// What Update on a member's tab asks about, where a tab offers one —
  /// see [`offeredMemberUpdate`].
  updateMember?: (member: LinkedDevice) => void;
  /// And whether a member's is going through, which greys the presses on
  /// the members' tabs while it is.
  telling?: boolean;
  /// What a press on a member's tab asks about, which is the whole of what a
  /// tab does with one: the card above this pane is what acts.
  unlink: (device: DeviceIdentity) => void;
  /// And whether one is going through, which greys every press on the cluster
  /// while it is: the reading is about to be made again and a second press
  /// would be about the reading before it.
  unlinking: boolean;
  /// What the link on this device's own Annex's tab does: open the Components
  /// pane, where the box is kept. An Annex of another device's draws no link.
  components?: () => void;
}): JSX.Element {
  /// Whether the strip holds a tab under this id at all: this device, one of
  /// the members, or one of the joins waiting to be answered.
  const held = (id: string): boolean =>
    props.of.this.device === id ||
    props.of.members.some((member) => member.identity.device === id) ||
    props.of.pending.some((join) => join.request === id);

  /// And which tab is showing: the one the path names, where the strip holds
  /// one under that id, and this device's otherwise.
  const showing = (): string => {
    const want = props.showing;

    return want !== null && held(want) ? want : props.of.this.device;
  };

  /// The member whose tab is showing, or `undefined` where it is this
  /// device's own or a join's.
  const member = (): LinkedDevice | undefined =>
    props.of.members.find((one) => one.identity.device === showing());

  /// And the join whose tab is showing, where it is one of those.
  const waiting = (): PendingJoin | undefined =>
    props.of.pending.find((join) => join.request === showing());

  /// Which device the tab showing is about, as everything drawn inside it reads
  /// it — see `reaching.ts`, which is the viewer's one account of that.
  ///
  /// **`null` is this device**, which is what its own tab provides and what
  /// every key outside a tab keeps: the configuration under this device's tab
  /// is read exactly as the root section read it. A join's tab is `null` too,
  /// nothing having been agreed with the machine it was sent to — there is no
  /// Device Id to reach and nothing on such a tab that reads one.
  const reaching = (): Device => member()?.identity.device ?? null;

  /// One tab, drawn the same whichever of the reading's lists it came off —
  /// see [`Tab`].
  ///
  /// **The strip draws its three lists rather than one list built here**, and
  /// that is the whole of why this is a tab of its own rather than the body of
  /// a single `For`. [`For`] keys by object reference, so a list made fresh on
  /// every read is an array of objects it has never seen: every button on the
  /// strip is torn down and built again whenever anything about the cluster
  /// moves — a member linked or unlinked, a rename landing, a join arriving or
  /// answered — and the focus ring goes to the page body with them, in the
  /// middle of somebody tabbing along the strip. Drawn over what the reading
  /// holds, a device whose entry came back the same keeps its button.
  ///
  /// It is the care the body under the strip is already given, where the
  /// `Match`es are keyed against the merged reading for the same reason, and
  /// what the Code pane's own strip does.
  const Turn = (tab: Tab): JSX.Element => (
    <button
      type="button"
      class={styles.tab}
      aria-pressed={showing() === tab.id}
      onClick={() => props.show(tab.id)}
    >
      {/* The mark, which is the half of the label that tells a Windows
          machine from the WSL answering to the same hostname — and the
          glass on a join, which is the one thing such a tab has to
          say. */}
      <Icon
        of={tab.of === undefined ? faHourglassHalf : osIcon(tab.of.os)}
        label={tab.of === undefined ? "waiting" : tab.of.os}
        class={styles.tabMark}
      />
      <span class={styles.tabName}>{tab.name}</span>
    </button>
  );

  return (
    <>
      <div
        class={styles.strip}
        role="group"
        aria-label="The devices of this cluster"
      >
        {/* This device's own, which is the one tab the strip always has: the
            shape is the same drawn for a cluster of one as for a cluster of
            six. */}
        <Turn
          id={props.of.this.device}
          name={props.of.this.name}
          of={props.of.this}
        />

        {/* Then the members, in the order the reading gives them. */}
        <For each={props.of.members}>
          {(member: LinkedDevice) => (
            <Turn
              id={member.identity.device}
              name={member.identity.name}
              of={member.identity}
            />
          )}
        </For>

        {/* And then the joins waiting to be answered, after every device
            there is agreement with. */}
        <For each={props.of.pending}>
          {(join: PendingJoin) => <Turn id={join.request} name={join.name} />}
        </For>

        {/* And the ghost at the end of it, which is not a device: the strip is
            what it stands in, and what it opens is the card both halves of
            linking are behind. It turns to nothing, so it says nothing about
            which tab is showing. */}
        <button
          type="button"
          class={`${styles.tab} ${styles.plus}`}
          aria-label="Link another device"
          onClick={() => props.link()}
        >
          <Icon of={faPlus} class={styles.tabMark} />
        </button>
      </div>

      {/* The body under the strip, told which device it is about: everything
          drawn inside a tab reads that off the page rather than being handed
          it, which is one account of which device the read, the save and the
          browse all address — see [`reaching`] above and `reaching.ts`.

          Around the whole of the body rather than around the configuration
          alone, so that a part arriving on a tab gets the device by being drawn
          there. */}
      <Reaching.Provider value={reaching}>
        {/* Keyed on whatever the tab showing is about, the way the list this
            replaced keyed its rows: the reading is merged by device id, so a
            device whose reading did not change is the same object and the body
            under the strip is left standing across a re-read. Unkeyed, the
            props below would be getters called after a tab going away had
            already torn the branch down. */}
        <Choose
          fallback={
            <>
              <Reading
                of={props.of.this}
                here
                differs={false}
                newer={props.of.this_update_available !== null}
                install={props.of.this_install}
                progress={progress(props.of, props.restarting ?? false)}
                update={
                  offeredUpdate(props.of) && !props.restarting
                    ? props.update
                    : undefined
                }
                unlinking={props.updating}
                failed={props.of.this_update_trouble}
                trouble={props.of.annex_trouble}
                keeper={keeperOf(props.of, props.of.this)}
              />

              {/* And what this machine is configured as, read off this machine
                  the way the root section read it. Whose Annex it is rides in
                  beside it, which is the one fact of the body that is the
                  cluster's rather than the file's: an Annex's at-once numbers
                  are its Keeper's, written in at every boot. */}
              <Configuration keeper={keeperOf(props.of, props.of.this)} />
            </>
          }
        >
          {/* This device's own fingerprint rather than the far end's, and that
              is the whole point of it: the modal on the other machine draws the
              same string, and the two are there for one person reading a phone
              and another reading a screen to compare by eye. */}
          <Match when={waiting()} keyed>
            {(join: PendingJoin) => (
              <Waiting on={join} fingerprint={props.of.this.fingerprint} />
            )}
          </Match>

          <Match when={member()} keyed>
            {(one: LinkedDevice) => (
              <>
                <Reading
                  of={one.identity}
                  unreachable={!one.reachable}
                  differs={differs(props.of, one.identity)}
                  newer={one.update_available}
                  install={
                    one.identity.kept_by === null
                      ? (one.identity.install ?? undefined)
                      : undefined
                  }
                  who={one.identity.name}
                  note={memberNote(props.of, one)}
                  progress={memberProgress(one)}
                  update={
                    props.updateMember && offeredMemberUpdate(one)
                      ? () => props.updateMember?.(one)
                      : undefined
                  }
                  trouble={one.trouble}
                  keeper={keeperOf(props.of, one.identity)}
                  components={
                    one.identity.kept_by === props.of.this.device
                      ? props.components
                      : undefined
                  }
                  unlink={
                    unlinkable(props.of, one.identity)
                      ? () => props.unlink(one.identity)
                      : undefined
                  }
                  unlinking={props.unlinking || props.telling}
                />

                {/* And that member's own configuration, asked of that member
                    over the hop — or the line saying why there is none, where
                    the last dial found nobody there. Nothing is read on such a
                    tab: the component that would ask is never drawn. */}
                <Show
                  when={one.reachable}
                  fallback={<Unreachable name={one.identity.name} />}
                >
                  <Configuration keeper={keeperOf(props.of, one.identity)} />
                </Show>
              </>
            )}
          </Match>
        </Choose>
      </Reaching.Provider>
    </>
  );
}

/// What [`Turn`] is told to draw: one tab of the strip, which is a device of
/// this cluster or a join waiting to be answered.
///
/// The two are one kind of thing on the strip because they are one kind of
/// thing to turn to — a name under a mark, with a body under it — and what
/// tells them apart is the one field: a device has an identity, and a join has
/// nothing but a name and a request, nothing having been agreed with the
/// machine it was sent to.
type Tab = {
  /// What the path names this tab under: a Device Id, or a join's request.
  id: string;
  /// And the hostname on it, which is the half of the label that is read.
  name: string;
  /// The device it is about, where it is one — the mark comes off its OS word,
  /// and a join wears the glass instead.
  of?: DeviceIdentity;
};

/// The line a member's tab says about updating it where it can't say how by
/// hand: an Annex follows its Keeper, which re-pins it to its own release at
/// every start, and a member from before the install kind was said can't be
/// updated from here — said only once a newer release exists for it.
function memberNote(list: DevicesView, member: LinkedDevice): string | null {
  const name = member.identity.name;
  const keeper = keeperOf(list, member.identity);

  if (keeper !== null) {
    return keeper
      ? `Kept on ${keeper}'s release, so it's updated when ${keeper} is.`
      : "Kept on its keeper's release, so it's updated with it.";
  }

  if ((member.identity.install ?? null) === null && member.update_available) {
    return `${name} is on a release that can't be updated from here. Update it on ${name}.`;
  }

  return null;
}

/// Whether a member's tab is offered an Unlink: not an Annex's, and not
/// the Keeper's on its own Annex.
function unlinkable(list: DevicesView, of: DeviceIdentity): boolean {
  return of.kept_by === null && of.device !== list.this.kept_by;
}

/// The installs electron-updater can take onto a newer release — the
/// server's `InstallKind::updates_itself`.
const UPDATES_ITSELF: InstallKind[] = ["AppImage", "MacApp", "WindowsInstall"];

/// Whether this device's own tab is offered Update: an install that updates
/// itself, behind the latest stable release, and no Update already going.
function offeredUpdate(list: DevicesView): boolean {
  return (
    UPDATES_ITSELF.includes(list.this_install) &&
    list.this_update_available !== null &&
    list.this_updating === null
  );
}

/// Whether a member's tab is offered Update, as this device's own is (see
/// [`offeredUpdate`]): an install that updates itself, behind the latest
/// stable release, answering, and no Update already going. Never an Annex's,
/// which follows its Keeper.
function offeredMemberUpdate(member: LinkedDevice): boolean {
  const install = member.identity.install ?? null;

  return (
    member.identity.kept_by === null &&
    install !== null &&
    UPDATES_ITSELF.includes(install) &&
    member.update_available &&
    member.reachable &&
    member.updating === null
  );
}

/// The word a member's tab reads while an Update pressed here goes:
/// *updating…*, with how much is down once its app has said, and
/// *restarting…* once it has gone quiet — which this device's server says,
/// being still up. `null` while none is going.
function memberProgress(member: LinkedDevice): string | null {
  if (member.updating === null) return null;
  if (member.restarting) return "restarting…";

  const { percent } = member.updating;

  return percent === null ? "updating…" : `updating… ${percent}%`;
}

/// The word this device's tab reads while its Update goes (ADR-0027):
/// *updating…* from the press, with how much is down once the app has said,
/// and *restarting…* once its server has stopped answering — the viewer's
/// word, the server that would say it being the one that has gone. `null`
/// while no Update is going.
function progress(list: DevicesView, restarting: boolean): string | null {
  if (list.this_updating === null) return null;
  if (restarting) return "restarting…";

  const { percent } = list.this_updating;

  return percent === null ? "updating…" : `updating… ${percent}%`;
}

/// Whether a member runs another release than this device, which draws its
/// version line in a colour of its own. A member that says none has no line to
/// colour, and one this device cannot read its own release off has nothing to
/// differ from.
function differs(list: DevicesView, of: DeviceIdentity): boolean {
  return (
    of.version !== null &&
    list.this.version !== null &&
    of.version !== list.this.version
  );
}

/// One tab's body: the OS mark, the name, the release it runs, and every
/// address a peer could reach that device on — with *this device* beside the
/// name on the one that is this machine.
///
/// One component for every tab because they are one thing drawn: what the pane
/// shows of a device is the same three facts whether it is this one or another,
/// and the answer behind them is the same shape either way. What differs is only
/// where it was read — this machine now, or the far end at the last exchange.
///
/// **Everything the row it replaces held**, the mark and the name among it: the
/// strip above carries a mark of its own so that two machines of one hostname
/// are told apart on the strip, and the body is the whole reading of the device
/// whichever way somebody got to it.
///
/// The addresses are drawn only where there are any. A device on neither a
/// tailnet nor a network answers with none, which is an answer rather than a
/// failure — it still has a name and a mark, and an empty line under them would
/// say something went wrong.
///
/// *unreachable* stands where *this device* stands on the tab above, and dims
/// the whole of the body with it: the two are the same kind of thing said, a
/// fact about the device rather than something to press. Everything about the
/// device stays drawn — the mark, the name and the addresses — because none of
/// it has stopped being true, and this is where the Unlink is pressed.
///
/// **And the Unlink is drawn wherever one was given**, which is every member's
/// tab but an Annex's and its Keeper's on the Annex: this device's tab has
/// none, there being nothing to unlink this machine from itself. A dimmed tab's
/// press is drawn exactly as a live one's and works exactly as one — the
/// machine that is never coming back is most of what an Unlink is for, and a
/// press that greyed itself out on the one device somebody needs it on would be
/// the feature refusing its own case.
///
/// **The release is drawn in a colour of its own where it differs from this
/// device's**, with no word beside it: the number is what says it, and the
/// colour is what makes the eye find it (ADR-0027, *Seeing versions*). And a
/// device behind the latest stable release reads *update available* where
/// *unreachable* stands, set as that word is — the server's verdict, out of
/// the Update Notice's own check, so a tab is never tagged with the check off.
///
/// **And every tab says how to update it by hand** where its install can't
/// update itself, a member's naming the member — and an Annex's says it
/// follows its Keeper instead, and a member too old to say its install says it
/// can't be updated from here once a newer release exists: see [`memberNote`].
///
/// **And this device's own tab carries Update** where its install updates
/// itself and a newer stable release exists (ADR-0027, *A device updates
/// itself*): *updating…* then stands where *update available* did, and
/// *restarting…* once the server has gone — see [`progress`].
///
/// **And this device's own Annex's tab reaches the Components pane by a link in
/// here.** Its row was pressed whole to open that pane; a press on a tab is
/// what turns to the tab, so the way through is a line of the body with
/// **Components** as a link in it. On any other device the same tab draws no
/// such line: Components is the Keeper's.
function Reading(props: {
  of: DeviceIdentity;
  here?: boolean;
  unreachable?: boolean;
  /// Whether its release differs from this device's — see [`differs`].
  differs?: boolean;
  /// And whether a newer stable release exists than the one it runs.
  newer?: boolean;
  /// And what it was installed as: an install that can't update itself says
  /// how to update it by hand — see [`ByHand`].
  install?: InstallKind;
  /// And what that line calls the device: *this device* on its own tab, and
  /// a member's name on the member's.
  who?: string;
  /// And a member's line about updating it where there is no by-hand line to
  /// draw — see [`memberNote`].
  note?: string | null;
  /// And the word for its Update while one is going, on this device's own
  /// tab — see [`progress`]. Drawn where *update available* stands, in place
  /// of it.
  progress?: string | null;
  /// And what Update does, where this tab is offered one.
  update?: () => void;
  /// And why this device's last Update didn't take it onto the release, on
  /// this device's own tab — drawn under the addresses as the server said it.
  /// No rollback (ADR-0027): the line stands until a press or a higher
  /// release.
  failed?: string | null;
  /// And why its box would not come up, on a Keeper's tab for its own Annex
  /// that would not — drawn under the addresses, as the server said it. On
  /// the Keeper's own tab where the Annex has no tab yet to carry it.
  trouble?: string | null;
  /// Whose Annex this is, where it is one — see [`keeperOf`].
  keeper?: string | null;
  /// What the **Components** link in this body opens, where there is one to
  /// draw: this device's own Annex's tab carries the line, and no other tab
  /// does.
  components?: () => void;
  /// What a press asks about, where this tab has one to press.
  unlink?: () => void;
  /// And whether one is already going through.
  unlinking?: boolean;
}): JSX.Element {
  return (
    <div
      class={styles.device}
      classList={{ [styles.unreachable!]: props.unreachable }}
    >
      <Icon of={osIcon(props.of.os)} label={props.of.os} class={styles.os} />

      <div class={styles.about}>
        <p class={styles.deviceName}>
          {props.of.name}
          <Show when={props.here}>
            {" "}
            <span class={styles.here}>this device</span>
          </Show>
          <Show when={props.keeper != null}>
            {" "}
            <AnnexMark keeper={props.keeper!} class={styles.annex} />
          </Show>
          <Show when={props.unreachable}>
            {" "}
            <span class={styles.away}>unreachable</span>
          </Show>
          <Show when={props.progress}>
            {(word) => (
              <>
                {" "}
                <span class={styles.newer}>{word()}</span>
              </>
            )}
          </Show>
          <Show when={props.newer && !props.progress}>
            {" "}
            <span class={styles.newer}>update available</span>
          </Show>
        </p>

        {/* The release it runs, as the Annex's Components row draws its own.
            None from a Verkstead from before the release was said, rather
            than a guess. */}
        <Show when={props.of.version}>
          {(version) => (
            <p
              class={styles.version}
              classList={{ [styles.differs!]: props.differs }}
            >
              Verkstead {version()}
            </p>
          )}
        </Show>

        <Show when={props.of.addresses.length > 0}>
          <p class={styles.addresses}>{props.of.addresses.join(", ")}</p>
        </Show>

        <Show when={props.install} keyed>
          {(install) => (
            <ByHand install={install} who={props.who ?? "this device"} />
          )}
        </Show>

        <Show when={props.note}>
          {(note) => <p class={styles.byHand}>{note()}</p>}
        </Show>

        <Show when={props.failed}>
          {(failed) => <p class={styles.trouble}>{failed()}</p>}
        </Show>

        <Show when={props.trouble}>
          {(trouble) => <p class={styles.trouble}>{trouble()}</p>}
        </Show>

        {/* And the way through to where this Annex is kept, on its Keeper's
            copy of its tab and nowhere else. A line of the body rather than a
            press on the tab, a press on a tab being what turns to it. */}
        <Show when={props.components !== undefined}>
          <p class={styles.kept}>
            This annex is kept in{" "}
            <button
              type="button"
              class={styles.through}
              onClick={() => props.components?.()}
            >
              Components
            </button>
            .
          </p>
        </Show>
      </div>

      <Show when={props.update} keyed>
        {(press) => (
          <button
            type="button"
            class={styles.update}
            disabled={props.unlinking}
            onClick={() => press()}
          >
            Update
          </button>
        )}
      </Show>

      <Show when={props.unlink} keyed>
        {(ask) => (
          <button
            type="button"
            class={styles.unlink}
            disabled={props.unlinking}
            onClick={() => ask()}
          >
            Unlink
          </button>
        )}
      </Show>
    </div>
  );
}

/// How to update an install that can't update itself, under its addresses —
/// and nothing for the three that can (ADR-0027, *A device updates itself*).
/// The same line on a member's tab as on this device's, naming the member.
///
/// **Drawn whether or not *update available* is**, because it says what this
/// install is as much as what to do: the tab of an up-to-date NixOS host is
/// where somebody finds out how the next release will reach it. Nothing is
/// ever attempted on these, so there is no press beside the line.
function ByHand(props: { install: InstallKind; who: string }): JSX.Element {
  return (
    <Choose>
      <Match when={props.install === "Nix"}>
        <p class={styles.byHand}>
          Installed with nix. Update {props.who} with <code>nix flake update</code>{" "}
          and <code>nixos-rebuild switch</code>.
        </p>
      </Match>
      <Match when={props.install === "Checkout"}>
        <p class={styles.byHand}>
          Built from a checkout. Update {props.who} with <code>git pull</code>{" "}
          and <code>cargo build</code>.
        </p>
      </Match>
      <Match when={props.install === "Binary"}>
        <p class={styles.byHand}>
          Run from a downloaded binary. Update {props.who} by downloading the
          latest release's <code>verkstead</code>.
        </p>
      </Match>
    </Choose>
  );
}

/// **Discovered**: the devices out there that this one is not in a cluster with,
/// each with one press to link it (ADR-0020, *Discovery*).
///
/// **The other half of the box beside it**, and the two stand on one card — see
/// [`Linking`]. A device on the same LAN says what it is over mDNS, a node of
/// the same tailnet says what it is when this one asks, and a row here is either
/// of those said back — the name, the mark for its OS, where it was found and
/// how — so that linking two machines needs nobody to know either one's address.
/// What the typed box is left for is the cases neither half can cross: a Windows
/// machine and the WSL on it, which is NAT rather than a bug, a device listening
/// on a port nothing assumes, and whatever else is on a network of its own.
///
/// **Its own reading rather than a field of the membership**, which is what
/// keeps the two apart: a browse hears something every few seconds, and the
/// cluster's own tabs are not re-read for any of it — see [`useDiscovered`].
///
/// **And that reading is what holds the browse open**, which is why this list
/// is built and torn down with the card it stands on rather than drawn on the
/// pane: the read made here starts a browse, the interval says somebody is
/// still looking, and both go when the card does — see [`LOOKING`]. So nothing
/// is asked of the server while nobody is looking at the answer.
///
/// **Empty reads as looking rather than as nothing there**, because a browse is
/// cold when it starts: the first answer is empty however many machines are on
/// the LAN, and the rows arrive over the seconds after it. A line saying nothing
/// was found would be a line that is wrong for the first second of every visit
/// to this pane.
///
/// **Members are not here**, nor is this device, nor is one a press has already
/// been made on — the server leaves all three out, so a device that has just been
/// pressed moves from this list to the strip behind the card rather than being
/// drawn twice.
///
/// **The press is this component's rather than each row's**, for the reason the
/// asking above the cluster's list is that component's: one thing on the page at
/// a time. A press names the device it was made on, the answer redraws the
/// section, and a refusal is drawn once under the list in the words it came back
/// in — which name the device themselves, a row being stale by the time somebody
/// presses it being exactly what they are about.
function Discovered(props: {
  /// What a press answers with — see `landed` in [`Devices`], which redraws the
  /// section, shuts this card and turns to the tab the press left.
  landed: (reading: DevicesView) => void;
}): JSX.Element {
  const found = useDiscovered();
  const queries = useQueryClient();

  // Which row is being asked about, so that the press on it reads *Asking…*
  // while the others are only held. `null` while nothing is in flight.
  const [pressed, setPressed] = createSignal<string | null>(null);

  const ask = useMutation(() => ({
    mutationFn: (device: string) => addFound(device),

    // The membership comes out of the answer, the way the typed press's does —
    // and the list this row was on is re-read rather than reasoned about here:
    // the server leaves out the device a join is now pending for, and leaves out
    // a row it has forgotten for want of an answer, which is the same re-read
    // either way.
    onSuccess: (reading: DevicesView) => props.landed(reading),
    onSettled: () => void queries.invalidateQueries({ queryKey: ["discovered"] }),
  }));

  const press = (device: string) => {
    setPressed(device);
    ask.mutate(device);
  };

  return (
    <div class={styles.found}>
      <p class={styles.foundTitle}>Discovered</p>

      <Choose>
        <Match when={found.isError}>
          <ErrorLine class={styles.failure}>
            What this device has heard couldn't be read.{" "}
            {found.error?.message}
          </ErrorLine>
        </Match>

        <Match when={found.data?.length}>
          <ul class={styles.list}>
            <For each={found.data}>
              {(device: DiscoveredDevice) => (
                <Heard
                  of={device}
                  add={press}
                  asking={ask.isPending ? pressed() : null}
                />
              )}
            </For>
          </ul>
        </Match>

        <Match when={true}>
          <Note>
            Devices on this network and tailnet appear here as they're found.
            Link one that doesn't by its address below.
          </Note>
        </Match>
      </Choose>

      <Show when={ask.isError}>
        <ErrorLine class={styles.failure}>
          The device couldn't be asked. {ask.error?.message}
        </ErrorLine>
      </Show>
    </div>
  );
}

/// One device heard of: the mark for its OS, the name, where it was found, and
/// the press that links it.
///
/// Drawn as a device's own body is, because it is the same three facts said — a
/// name, a mark and the addresses under them. What is different is the word
/// beside the name, which stands where *this device* and *unreachable* stand on
/// those: where this device was heard, which is a fact about the row rather than
/// something to press.
///
/// **And the press is an Add rather than a link being made.** Nothing has been
/// agreed with a device that has only advertised itself, or only answered that it
/// is there: what the press does is the same Join the typed box makes, and what it
/// leaves is the same pending row with a fingerprint on it for two people to
/// compare — after which this row is gone, a device a join is pending for being
/// one the list leaves out.
///
/// **What it names is the device rather than an address.** The row holds every
/// place this device found it, and the server works down them in that order: a
/// row that sent one of its addresses would be the page choosing which of them is
/// the live one.
function Heard(props: {
  of: DiscoveredDevice;
  add: (device: string) => void;
  asking: string | null;
}): JSX.Element {
  return (
    <li class={styles.device}>
      <Icon of={osIcon(props.of.os)} label={props.of.os} class={styles.os} />

      <div class={styles.about}>
        <p class={styles.deviceName}>
          {props.of.name} <span class={styles.source}>{where(props.of)}</span>
        </p>

        <p class={styles.addresses}>{props.of.addresses.join(", ")}</p>
      </div>

      {/* The row names a device, and what is dialled is every address the
          discovery found for it. Every press is held while one is in flight, and
          the one that was made says so. */}
      <button
        type="button"
        class={styles.add}
        disabled={props.asking !== null}
        onClick={() => props.add(props.of.device)}
      >
        {props.asking === props.of.device ? "Asking…" : "Add"}
      </button>
    </li>
  );
}

/// The word for each way a device was heard of.
///
/// A table rather than the words in the markup, because the answer is a list: a
/// device on one LAN and one tailnet is found twice and is one row, and what the
/// row says is both.
const WHERE: Record<DiscoveredDevice["found"][number], string> = {
  Lan: "LAN",
  Tailscale: "Tailscale",
};

/// Where a device was heard, as the row reads it: *LAN*, *Tailscale*, and both
/// words where both found it.
function where(device: DiscoveredDevice): string {
  return device.found.map((on) => WHERE[on]).join(" and ");
}

/// One join this device has asked for and not been answered on, as the body of
/// its own tab: where it knocked, who answered, and what the person at the other
/// machine is being asked to compare.
///
/// **A tab that is not a device.** It wears no OS mark and lists no addresses,
/// because nothing has been agreed: what is known is that somebody typed an
/// address or pressed a row, something answered, and a human over there has been
/// asked. The glass stands where an OS mark stands on a device's own body, on
/// the tab and in here — the one thing such a tab has to say is that it is
/// waiting.
///
/// **A tab rather than a row inside the + card**, which is the whole of why it
/// is drawn here: the fingerprint under the name is compared by eye while
/// somebody walks to the other machine, and a row the card took away with it
/// would have gone at exactly that moment.
///
/// **The fingerprint is this device's own.** The modal on the far end draws the
/// same string, and the pair exists to be read aloud between two people at two
/// screens; a row that showed the far end's would be each of them reading the
/// other's back.
///
/// **Three things it can say, and two of them are over.** It is waiting; or the
/// human at the other machine said no, which came back over the link the join
/// was posted on; or nobody answered inside ten minutes. A refusal outranks an
/// expiry, because it is the thing that really happened — a request refused
/// three minutes in stays a refusal however long the tab is left up.
///
/// **Cancel, and Dismiss on one that is over**, which are the same press: the
/// human is done with a request that came to nothing, and which word it wears is
/// a fact about the join. A tab that is over is left standing rather than taken
/// away — somebody pressed Add and is owed the answer.
function Waiting(props: { on: PendingJoin; fingerprint: string }): JSX.Element {
  const queries = useQueryClient();

  const take = useMutation(() => ({
    mutationFn: () => cancelJoin(props.on.request),
    onSuccess: (reading: DevicesView) =>
      queries.setQueryData(["devices"], reading),
  }));

  /// Whether there is anything left to wait for, which is the one question the
  /// whole row is drawn off: the fingerprint is worth comparing only while
  /// somebody is standing in front of it, and the press reads Dismiss once
  /// nobody is.
  const over = () => props.on.refused || props.on.expired;

  return (
    <div class={styles.device} classList={{ [styles.unreachable!]: over() }}>
      <Icon of={faHourglassHalf} label="waiting" class={styles.os} />

      <div class={styles.about}>
        <p class={styles.deviceName}>
          <Choose>
            <Match when={props.on.refused}>
              {props.on.name} refused the request.
            </Match>

            <Match when={props.on.expired}>
              The request to {props.on.name} expired.
            </Match>

            <Match when={true}>
              Waiting for confirmation on {props.on.name}.
            </Match>
          </Choose>
        </p>

        <p class={styles.addresses}>{props.on.address}</p>

        {/* Drawn only while somebody could still be comparing it: a request
            that is over is one nobody is standing in front of any more. */}
        <Show when={!over()}>
          <p class={styles.addresses}>{props.fingerprint}</p>
        </Show>

        <button
          type="button"
          class={styles.take}
          disabled={take.isPending}
          onClick={() => take.mutate()}
        >
          {over() ? "Dismiss" : "Cancel"}
        </button>

        <Show when={take.isError}>
          <ErrorLine class={styles.failure}>
            The request couldn't be cancelled. {take.error?.message}
          </ErrorLine>
        </Show>
      </div>
    </div>
  );
}

/// **Add**: the address of another Verkstead, and the press that asks it.
///
/// **The one control on this pane that configures rather than reads.** The list
/// beside it is the machine said back — what it has heard of the devices it is
/// not linked to — and this is the one place somebody types something in. Which
/// is the same departure Unlink makes on a member's tab, and the one Remove on a
/// Repo made before either.
///
/// **A port is optional and usually absent**: every device answers on the peer
/// port unless its host was told another, and the human should not have to know
/// which that is. One typed with a port is asked at it.
///
/// **It stands open on the card** — see [`Linking`]. It was behind a dropdown
/// while it stood on the pane, because a field under the list for good was the
/// one form most visits had no use for; the card is now the thing that is
/// hidden, and a dropdown inside it would be the same door asked twice.
///
/// What a press leaves is a tab of its own — see [`Waiting`] — and the card goes
/// with the answer, the tab it asked for being what the pane turns to. A refusal
/// is drawn in the words the dial put it in, under the box that made it: a
/// machine that is off, an address nobody is at and a Verkstead that would not
/// have it are three different things to do something about.
function Add(props: {
  /// What a press answers with — see `landed` in [`Devices`], which redraws the
  /// section, shuts the card and turns to the tab the press left.
  landed: (reading: DevicesView) => void;
}): JSX.Element {
  const [typed, setTyped] = createSignal("");

  const ask = useMutation(() => ({
    mutationFn: (address: string) => addDevice(address),
    onSuccess: (reading: DevicesView) => props.landed(reading),
  }));

  const press = (ev: Event) => {
    ev.preventDefault();

    const address = typed().trim();
    if (address) ask.mutate(address);
  };

  return (
    <form class={styles.linking} onSubmit={press}>
      <label for="link-address">Address</label>

      <div class={styles.field}>
        <input
          id="link-address"
          type="text"
          autocapitalize="off"
          autocorrect="off"
          spellcheck={false}
          placeholder="hostname or address"
          value={typed()}
          disabled={ask.isPending}
          onInput={(ev) => setTyped(ev.currentTarget.value)}
        />
        <button
          type="submit"
          disabled={ask.isPending || typed().trim().length === 0}
        >
          {ask.isPending ? "Asking…" : "Add"}
        </button>
      </div>

      <Note>
        Asks that device to link with this one. Somebody allows it there by
        comparing the fingerprint shown here.
      </Note>

      <Show when={ask.isError}>
        <ErrorLine class={styles.failure}>
          The device couldn't be asked. {ask.error?.message}
        </ErrorLine>
      </Show>
    </form>
  );
}

/// **Linking**: the one card both halves of it stand on, behind the ghost **+**
/// at the end of the tab strip.
///
/// **Both halves together, which is the whole reason the card exists.** A device
/// on this LAN or this tailnet is a row with one press on it — see
/// [`Discovered`] — and a device neither half reaches is an address somebody
/// types, which is what covers a Windows machine and the WSL on it — see
/// [`Add`]. They are two ways of asking one question, and somebody who opened
/// this came to link a machine rather than to pick which way to look for one.
/// Nothing draws either of them anywhere else.
///
/// **And the card is what holds the browse open**, rather than arranging it: the
/// server starts browsing when the list is first read and drops a browse nothing
/// has read for five minutes, and `Modal` builds its children only while it is
/// up. So the read [`Discovered`] makes on being built starts a fresh browse,
/// the interval that says somebody is still looking goes up and down with the
/// card — see [`LOOKING`] — and nothing is asked of the server while nobody is
/// looking at the answer.
///
/// **The one `Modal`**, as every other card drawn over this page is: the top
/// layer, the backdrop, Escape and the focus are the platform's, and what is
/// said here is only what stands on it. Every way out leaves the cluster exactly
/// as it was, there being nothing on this card that acts until a press is made
/// on one of its two halves.
function Linking(props: {
  /// Whether the card is up.
  open: boolean;
  /// The way out, which Escape and a press on the backdrop come to as well.
  close: () => void;
  /// And what either half answers with — see `landed` in [`Devices`].
  landed: (reading: DevicesView) => void;
}): JSX.Element {
  // The heading's own id, for the `aria-labelledby` that names the card by it.
  const id = createUniqueId();

  return (
    <Modal
      class={styles.linkingCard!}
      open={props.open}
      close={props.close}
      labelledBy={id}
    >
      <p id={id} class={styles.linkingTitle}>
        Link another device
      </p>

      <Discovered landed={props.landed} />

      <Add landed={props.landed} />
    </Modal>
  );
}

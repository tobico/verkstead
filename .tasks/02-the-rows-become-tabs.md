# 02. The rows become tabs

## What to build

The device rows become a tab strip over a body, which is the shape the whole
roadmap is for: stage 02 of it puts each device's Sandbox configuration on its
tab, and this is the tab it goes on.

**The strip.** This device's tab first — it is the one somebody opening the pane
is looking for, and the only one read off the machine the page is served from —
then the members in the order the reading gives them, which is by the name each
is shown under. Each tab is labelled with the hostname and the OS mark, the mark
being what tells a Windows machine from the WSL that answers to the same
hostname.

**Tabs are buttons that say which they are**, carrying `aria-pressed` — the way
the Code pane's tab strip and the Output pane's Transcript/Screen switch are
written, and not an ARIA tablist. They are all always there, `aria-pressed` is
the one word that says which is showing, and what each one does is show
something that is already drawn.

**One shape always**: the strip draws with one tab where nothing is linked. A
flat list that grew tabs at the second device was turned down as two shapes for
one thing.

**A tab's body holds everything its row held** — the OS mark, the name, every
address a peer could reach that device on, the release it runs in a colour of
its own where it differs from this device's and with no word beside it, the
*update available* tag, *this device* on this machine's own tab, *unreachable*
where the last dial found nothing, the line saying how to update it by hand
where its install cannot update itself, a member's note where there is no
by-hand line to draw, and the trouble lines. A tab whose device is unreachable
is drawn dimmed as its row was, with everything about it still on it: a machine
with its lid shut is still one of this cluster.

**Unlink** stands on every member's tab but an **Annex**'s and the Keeper's on
its own Annex, where the server refuses the press on both; this device's tab has
none, there being nothing to unlink this machine from itself. **Update** stands
where the install can update itself and a newer stable release exists. Both
confirm cards are exactly as they were, naming the device and saying what the
press costs — an Unlink takes the device out of the cluster for everybody, an
Update stops every session running there.

**An Annex's tab reaches Components by a link in its body.** The row was pressed
whole to open the Components pane; a tab's press is what selects the tab, so the
way through moves into the body as a line with **Components** as a link in it.
Only on the Annex's Keeper — on any other device that Annex's tab has no such
link, Components being the Keeper's.

**A kept link opens a tab.** The path's child segment is resolved against the
members and this device; one naming no device opens this device's tab, and the
URL is left alone — it is a record of what was picked rather than a promise that
it is still there. Which tab is showing has one account, read off the path, the
way the settings' own openings are.

**Discovered, Add and the pending rows stay below the strip for now.** They move
behind the **+** in task 03, and drawing them under the strip in the meantime is
what keeps this task to the rows.

## Acceptance criteria

- [ ] The strip draws this device's tab first and then the members by name, each
      labelled with the hostname and the OS mark, as buttons carrying
      `aria-pressed`; with nothing linked it is one tab.
- [ ] A tab holds everything its row held — the mark, name and addresses, the
      release with its colour and tag, *this device* or *unreachable*, and the
      by-hand, note and trouble lines — and Unlink and member Update behave
      exactly as the rows did, confirm cards included.
- [ ] An Annex's tab reaches the Components pane by a link in its body on its
      Keeper, and carries no such link on any other device; it has no Unlink,
      nor does the Keeper's tab on the Annex.
- [ ] `/settings/devices/<device-id>` opens that device's tab, and a segment
      naming no device opens this device's with the URL left as it was.

# 01. The Devices section

## Goal

The settings page has a **Devices** section of its own: a card in the middle
pane (the Sandbox section's old slot, third), and a pane whose body is a tab
per device — this device first, then the members by name, each labelled with
the hostname and the OS mark. A tab holds what the list's row held: the
reading (OS, name, addresses, release with its colour and tag), *this device*
or Unlink, and Update where the install can update itself. A pending join is a
tab of its own holding the waiting card. A ghost **+** tab opens a modal
holding both halves of linking: the Discovered list with Add on each row, and
the typed-address form. Remote Access keeps the Tailscale reading, the serve
checkbox, the QR login link and the workbench key, and its card drops the
linked count, which moves to the Devices card. No storage changes: this stage
moves and redraws what exists.

## Decisions in force

- **A section of its own, reversing the recorded choice.** CONTEXT.md's
  **Devices** term records that a section of its own was considered and not
  taken; [ADR-0033](../../adr/0033-a-setting-is-the-clusters-or-the-devices.md)
  takes it now, because the list has grown (Discovered, pending, per-row
  Update) and stage 02 puts each device's configuration on its tab. This stage
  rewrites the **Devices** and **Remote Access** terms, replacing the
  *Becoming* pointers.
- **One shape always.** The strip draws even with no members — one tab and the
  ghost **+** — so linking is reached from here on a device that has never
  linked. A flat list that grew tabs at the second device was turned down as
  two shapes for one thing.
- **A pending join is a tab** because the fingerprint on the waiting card is
  compared by eye while walking to the other machine; a row only inside the
  **+** modal would vanish when the modal closed.
- **The split with Remote Access**: that pane keeps what is about reaching
  *this* machine (serve, QR, key, the Tailscale reading); everything
  device-shaped moves — the list, Add, Discovered, pending, Update, Unlink,
  and the *N devices linked* count, counted off the rows as today.
- ***Update all* is untouched**: it lives on the Update Notice banner, not in
  the list.
- **The Components section stays its own section** — an install wizard, not a
  reading of a linked device. An **Annex** draws a tab like any member, the
  Keeper's mark and no Unlink, as its row has today.
- **House patterns**: tabs are buttons that say which they are
  (`aria-pressed`, as the Code pane's tab strip and the Output pane's
  Transcript/Screen switch), and the modal is the one `Modal` component.
  Copy follows `docs/copy.md`.

## Proposed tasks (provisional)

1. **The section's skeleton** — a `devices` word in the settings openings, a
   Devices card (count, update tag, trouble line) in the Sandbox slot, and an
   empty pane reached from it; the Remote Access card drops the count.
   - `/settings/devices` opens the pane; the card says *N devices linked* as
     the Remote Access card did.
   - The openings keep deep-linking a tab (`/settings/devices/<device-id>`),
     the way `/settings/profiles/<uuid>` already does.
2. **The tab strip and the device tabs** — this device, members, Annex mark;
   each tab drawing the reading, Unlink and Update with today's confirms.
   - The strip draws with no members: one tab and the ghost **+**.
   - Unlink and member Update behave exactly as the rows did, confirm cards
     included.
3. **Linking behind the +** — the modal with the Discovered list (its browse
   held open while the modal shows) and the typed-address form; a pending join
   as a waiting tab with cancel and dismiss.
4. **Remote Access slimmed, and the docs** — the pane loses its third section;
   the **Devices** and **Remote Access** terms rewritten in CONTEXT.md; viewer
   suite updated.

## Re-verify at start

- Assumes the Devices list still lives wholly in `web/src/settings/Remote.tsx`
  (`Devices`, `List`, `Row`, `Waiting`, `Discovered`, `Add`, `Confirm`) and
  reads `GET /api/ui/devices` through `useDevices()`.
- Assumes the settings openings are `web/src/settings/openings.ts` (`WORDS`),
  with `profiles/:profile` as the pattern for a deep-linked child.
- Assumes the Discovered browse is held open by the 60-second refetch of
  `GET /api/ui/devices/discovered` while the list is drawn — the modal must
  keep that property.
- Assumes *Update all* is on the Update Notice banner
  (`web/src/update/UpdateNotice.tsx`) and not in the list.
- Assumes the incoming-join modal (`web/src/Joining.tsx`) is mounted in the
  app shell and is unaffected.

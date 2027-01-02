# A setting is the cluster's or the device's

Amends [ADR-0020](0020-cluster-mode.md), under which the Devices list grew
inside the Remote Access pane rather than as a settings section of its own —
a choice CONTEXT.md recorded under **Devices** and this reverses — amends
[ADR-0024](0024-the-annex.md), whose *The Annex has no settings of its own*
rests on the settings page having "no device select, so nothing in the UI
reaches an Annex's", which is the thing built here — and extends
[ADR-0028](0028-records-are-the-clusters.md), whose facility was *shaped so
another table can follow*: **one** more kind follows it here, `work_settings`,
holding the five settings below as a record apiece under a fixed uuid — the
granularity this left to the stage that built it, where it first read *three
more record kinds*. A record per setting rather than per pane because the merge
is per record and each control speaks for its own value alone: a strategy
picked on one device at the moment a switch is ticked on another loses nothing
of either. And one kind rather than five because a kind is a table, a route and
a pull, where what parts these settings is only which value a record holds —
the Cleanup's two steps being the one place a pane is the unit, since a step's
days mean nothing without whether that step is on. The Peer
Listener, the Member Gate, the Relay, the membership and the join flow all
stand as ADR-0020 set them out; what changes is where a device is drawn and
which settings belong to whom.

Decided in the grilling of 2026-12-15 (Sets 400 and 402), and amended on the
review of the roadmap that stages it (Set 403), which is where the amendment of
ADR-0024 and the named exceptions below were settled. The roadmap that builds
it is `docs/roadmaps/devices-section/`.

## What was there, and what it cost

The Devices list — the rows, Add, the Discovered list, the pending joins,
Update and Unlink — was the third section of the Remote Access pane, which
also carries the Tailscale reading, the serve checkbox, the login QR and the
workbench key. The Sandbox section configured only this device: the binds and
the Memory Ceiling are that device's `config.yaml` keys, and the pane never
read another member's, so changing a laptop's binds meant opening that
laptop's workbench. And five work settings were device-local without anything
having chosen that: the Git pane's conflict resolution, share on Done and
ignored comments, the Cleanup pane's trim and delete, and the at-once numbers —
set on one device, they surprised on every other. ADR-0024 had already called
that list *about the work rather than the machine* and had a Keeper copy it
into its Annex at every boot, which is as far as a device select nobody had
built could take it.

Meanwhile the transport for all of it already existed. Any `/api/ui/` call can
be sent to a member under `/api/ui/members/<device>/…`, and the settings
endpoint is served to members over it — only `/api/ui/remote`,
`/api/ui/devices`, `/api/ui/push` and `/api/ui/forwards` are kept to a device
itself. No viewer code used that for settings.

## The decision

Each of the following was settled there, and the alternative named is what was
turned down.

- **Devices is a settings section of its own**, with a card in the middle pane
  (taking the Sandbox section's slot, third) and a pane whose body is a tab
  per device. Remote Access keeps what is about reaching *this* machine — the
  Tailscale reading, the serve checkbox, the QR login link and the workbench
  key — and hands everything device-shaped to the new section, the *N devices
  linked* count included. Keeping the list inside Remote Access, the choice
  made when the pane first grew it, is what this unmakes: the list has since
  taken on the Discovered rows, pending joins and per-row Update, and now
  takes each device's configuration too, which is more than a section of
  somebody else's pane carries.

- **A tab per device, one shape always.** This device's tab first, then the
  members by name, each labelled with the hostname and the OS mark — the mark
  being what tells a Windows machine from its WSL. A Verkstead with no members
  still draws the strip, one tab and the ghost **+**; a flat layout that grew
  tabs at the second device was turned down as two shapes for one thing. A
  pending join draws as a tab of its own holding the waiting card, because the
  fingerprint it shows is compared by eye while walking to the other machine.
  The **+** tab opens a modal holding both halves of linking: the Discovered
  list with Add on each row, and the typed-address form. An **Annex** draws a
  tab like any member — its Keeper's mark, no Unlink, as its row has today.

- **A tab holds the device's reading and the whole Sandbox pane.** Smart App
  Control, the build-cache note, the binds and the Memory Ceiling move onto
  the tab, each drawn only where that device has one, and the root Sandbox
  section disappears. Moving only the binds and the ceiling, leaving a root
  Sandbox section behind, was turned down: everything in that pane is a fact
  about one device, so a rump section would have held nothing cluster-wide.

- **A member's settings are read and written over the relay, live.** The tab
  calls that device's own settings endpoint under `/api/ui/members/<device>/…`;
  an edit lands in that device's `config.yaml` at once. Replicating the
  device-local settings as per-device records — editable while the member
  sleeps, adopted when it wakes — was turned down: it is a new record kind and
  a migration out of `config.yaml` to buy edits that have nothing to apply to
  until the machine is back anyway. An unreachable member's tab says so and
  offers nothing to edit. ADR-0028's line stands: the binds and the ceiling
  stay in `config.yaml`; what changes is who can reach them, not where they
  live.

- **Every work setting outside Devices is the cluster's.** That is the
  invariant the section buys: a fact about one machine lives on that machine's
  tab, and every setting about the work holds everywhere, whichever device it
  was set from. What stands outside it is named in the last decision below
  rather than left to be discovered. So the Git pane's conflict resolution,
  share on Done and ignored comments, and the Cleanup pane's trim and delete,
  become **Replicated records** under
  ADR-0028's rules — each device's `config.yaml` value taken up once the way
  the Instructions were, stamped older than any edit, the Device Id breaking
  ties. Keeping them device-local was turned down: nothing about a merge
  preference or a forgetting policy is machine-shaped.

- **The at-once numbers move onto the device's tab** rather than replicating,
  because the question they answer is the code's own words — *how much of this
  machine does Verkstead help itself to* — which is the Memory Ceiling's kind
  of fact. **The side-by-side switch replicates**: whether a roadmap's stages
  fan out at all is work policy, not capacity, so it parts from the numbers it
  shared a section with. The Scheduling section stays, one switch and its
  explanation. Replicating the numbers, and moving the switch with them, were
  each turned down.

- **An Annex's work settings stop being copied in.** ADR-0024 has a Keeper
  write them into its Annex's `config.yaml` at every boot — Cleanup, the whole
  at-once block, the conflict resolution, share on Done and the ignored
  comments — *because* the settings page had no device select and nothing in
  the UI reached an Annex's. The tabs are that device select. Cleanup, the
  conflict resolution, share on Done, the ignored comments and the side-by-side
  switch become Replicated records here, which an Annex holds as it already
  holds the Instructions and the MCP servers, so the copy-in is left with the
  at-once numbers alone — the one thing a Keeper and its Annex genuinely share,
  being two devices on one machine's hardware. An Annex's tab draws those
  numbers as its Keeper's and offers no editing of them, the way its row offers
  no Unlink and its release follows the Keeper's pinning. Leaving the copy-in
  whole was turned down: the take-up ignores a key written back by hand, so the
  Annex's file would have disagreed with its own records at every boot.

- **The invariant is over the work settings, and the sections outside it are
  named.** The Desktop section is the app's own, read over the preload bridge
  of the machine the page is on, and stays as it is. Remote Access is a reading
  of this machine, and `/api/ui/remote` is one of the four paths the Member
  Gate keeps to a device itself by design; it stays as it is too. Folding
  Remote Access into this device's tab was turned down. Three more stand
  outside the invariant rather than contradicting it, each for a reason of its
  own:

  - **Repos** is a registry rather than a setting, and a device's own by
    construction: a row is an absolute path on *that* machine, and a member
    serves its whole registry so another device can match its own repository
    against it (ADR-0020, *Repos across devices*). ADR-0024 drew the same line
    — "what stays the Annex's is what is about its machine: its Repos, its
    Members, its sandbox binds". Two devices holding different lists is the
    design and not a disagreement.
  - **Components** is what this machine has installed beyond the wizard's
    checks — an install wizard rather than a reading of a linked device, and
    the one place an Annex's box is kept. Drawn only on a machine that can
    have one.
  - **A Plugin's own pane** draws this machine's language cache sizes and a
    Clear beside them, which are a reading of one disk and an act on it.
    What a Plugin is told stays the cluster's, as its record already is.

  Drawing each device's Repos on its own tab instead was weighed and turned
  down: it is a registry with a reach of its own — the compose page's dropdown
  is what registers, and this page only lists and unregisters — and the
  invariant is bought without it.

## What this does not change

The join and exchange flow, the Member Gate's four kept-to-itself prefixes,
and the Relay are as ADR-0020 left them — the settings ride a door that was
already open. The binds and the Memory Ceiling stay device-local keys in
`config.yaml`, as ADR-0028 recorded. *Update all* already lives on the Update
Notice banner, not in the list, and is untouched. The Desktop section, the
serve, the QR link and the workbench key stay where they are. The Components
section stays a section of its own: it is an install wizard, not a reading of
a linked device. An Annex is still its Keeper's to make, boot and pin, still
holds no Authors, Instructions or MCP servers of its own, and its Repos, its
Members and its binds are still its own (ADR-0024) — what changes is that four
of its work settings and the side-by-side switch arrive as records rather than
as a file written over it.
And a Verkstead in no cluster behaves as it did, one tab standing where its one
device's sections stood.

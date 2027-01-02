# 02. A member's sandbox over the relay

## Goal

Every device's tab in the Devices section carries that device's whole Sandbox
configuration, and it reads and writes on any device of the cluster: the Smart
App Control line, the build-cache note, the Sandbox binds, the Memory Ceiling
and the at-once numbers, each drawn only where that device has one. A member's
tab reaches that device's own settings endpoint over the Relay
(`/api/ui/members/<device>/…`), so an edit lands in that device's
`config.yaml` at once; an unreachable member's tab says so and offers nothing
to edit. The root Sandbox section disappears, and the Scheduling section is
left holding the side-by-side switch alone.

## Decisions in force

- **Relay, not replication**
  ([ADR-0033](../../adr/0033-a-setting-is-the-clusters-or-the-devices.md)).
  Replicated per-device records — editable while a member sleeps, adopted when
  it wakes — were turned down: a new record kind and a migration out of
  `config.yaml` to buy edits with nothing to apply to until the machine is
  back. The binds and the ceiling stay `config.yaml` keys, as ADR-0028
  recorded; what changes is who can reach them.
- **The transport is already open.** The settings endpoint is served to
  members over the Relay — only `/api/ui/remote`, `/api/ui/devices`,
  `/api/ui/push` and `/api/ui/forwards` are kept to a device itself — and the
  viewer already relays per-device calls elsewhere by wrapping paths with
  `on(device, path)` and keying queries with `keyOf`. The member settings
  Nudges already arrive re-announced under the device id.
- **The whole pane moves**, not just the editable parts: everything in the
  Sandbox pane is a fact about one device, so a rump root section would have
  held nothing cluster-wide. Smart App Control stays said where it was said,
  now on the Windows device's tab.
- **The at-once numbers are the Memory Ceiling's kind of fact** — the code's
  own words: *how much of this machine does Verkstead help itself to* — so
  they join the tab. The side-by-side switch is work policy and stays behind
  in the Scheduling section, one switch and its explanation (it replicates in
  stage 03, which is independent of this one).
- **An Annex's tab draws the at-once numbers as its Keeper's**
  ([ADR-0033](../../adr/0033-a-setting-is-the-clusters-or-the-devices.md),
  amending ADR-0024): a Keeper writes the at-once block into its Annex's
  `config.yaml` at every boot, the pair being two devices on one machine's
  hardware, so the numbers are drawn on that tab with a line saying they follow
  the Keeper and are not edited there — an edit made there would be written
  over at the next boot. Everything else on an Annex's tab is its own: its
  binds, and its Memory Ceiling, which a Keeper's generated flake may already
  have set to suit the box's RAM.
- **A save is built from that device's own read.** The settings save posts the
  whole edit, each section rebuilding the rest from the last read; for a
  member's tab the held values must come from that member's view, never this
  device's.
- **An unreachable member offers nothing to edit**: the tab draws the identity
  the membership last held and a line saying the device cannot be reached, the
  way a relayed page already fails (502 from the Relay, no retry).
- This stage rewrites the **Sandbox Configuration**, **Memory Ceiling** and
  **Place on the server** terms in CONTEXT.md, replacing the *Becoming*
  pointers, and the other places that say "the settings page's Sandbox
  section" — the Smart App Control reading among them, and
  `docs/design/verkstead.md`, which says in so many words that the key is "the
  **Memory Ceiling** part of the settings page's Sandbox section".

## Proposed tasks (provisional)

1. **Settings reads and writes take a device** — `loadSettings` and
   `saveSettings` wrapped with `on(device, …)`, query keys through
   `keyOf(device, "settings")`, saves built from that device's read.
   - This device's tab edits exactly as the old Sandbox pane did.
   - A member's tab shows that member's binds, ceiling and warnings, and a
     save lands in that member's `config.yaml`.
2. **The Sandbox pane onto the tabs, the root section gone** — the Sandbox
   card and pane removed from the openings; each tab draws Smart App Control,
   build caches, binds and ceiling off its device's view, absent parts drawn
   as today (no ceiling off Linux, no Smart App Control off Windows).
3. **The at-once numbers onto the tab, Scheduling slimmed** — the numbers
   drawn and saved per device beside the ceiling; the Scheduling section keeps
   the side-by-side switch alone.
   - An Annex's tab draws them as its Keeper's, with no editing and a line
     saying they follow the Keeper.
4. **The asleep member and the edges** — the unreachable tab's line, relayed
   refusals surfaced on the tab rather than retried, and the viewer suite
   covering a member tab read, a member save, and an unreachable member.
5. **Docs** — **Sandbox Configuration**, **Memory Ceiling** and **Place on the
   server** rewritten in CONTEXT.md; the sentence in
   `docs/design/verkstead.md` that puts the Memory Ceiling in the settings
   page's Sandbox section rewritten with them; the wizard's and the priming's
   "Sandbox section" wording checked.

## Re-verify at start

- Assumes stage 01 landed: the tabs exist and the Devices section owns the
  per-device layout.
- Assumes `GET/POST /api/ui/settings` is still one endpoint for the whole
  page, the save still posts the whole `SettingsEdit` with *keep* for the
  replicated parts, and the held-values helpers are still
  `web/src/settings/held.ts`. If stage 03 landed first, the Git, Cleanup and
  side-by-side values will already be replicated records riding that same
  endpoint — the member-tab save must still send *keep* shapes for them.
- Assumes the relay still strips cookies, bridges what it bridges, and answers
  400/404/502 as `RefusedError.relayed` with no retry.
- Assumes member settings Nudges still re-announce under the device id
  (`keyOf(device, "settings")` in `web/src/nudge.ts`).
- Assumes a Keeper still copies the at-once block into its Annex's
  `config.yaml` at every boot — `Config::working_as` in
  `crates/server/src/settings.rs`, called from `InTheBox::working_as` in
  `crates/server/src/annex/booting.rs`. Stage 03 narrows that copy to the
  numbers alone; whichever stage lands first, the numbers on an Annex's tab
  are read-only either way.
- Assumes the Smart App Control reading and the sccache warning still arrive
  on the settings view (`app_control`, cache warnings) rather than a separate
  endpoint.

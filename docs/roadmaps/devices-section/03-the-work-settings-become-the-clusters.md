# 03. The work settings become the cluster's

## Goal

The five work settings that were device-local for no reason hold for the whole
cluster: the Git pane's conflict resolution, share on Done and ignored
comments, the Cleanup pane's trim and delete, and the side-by-side switch. A
save on any device is what every device's next read shows and every device's
server obeys. The panes look as they did; what changes is that two devices can
no longer disagree.

## Decisions in force

- **Replicated records under ADR-0028's rules**
  ([ADR-0033](../../adr/0033-a-setting-is-the-clusters-or-the-devices.md)):
  newest write wins, the Device Id breaking a tie, on the facility
  `crates/server/src/replicating/` already runs — the Instructions record is
  the closest precedent (one record, a fixed uuid, no deletion).
- **Take-up the Instructions' way**: each device's `config.yaml` values taken
  up once at start and dropped from the file, stamped older than any edit so
  no device's old file beats a human's save; a key written back by hand is
  ignored, the log saying so.
- **Stale pages must not write old values back.** The settings save posts the
  whole edit, so these sections need the *keep* treatment the Instructions
  already have: only the section's own form speaks for its values, and a page
  drawn before another device's save arrived never writes the old ones back.
- **Granularity is this stage's to settle** (it was not grilled): one record
  per section — Git, Cleanup, side-by-side — under fixed uuids narrows what a
  concurrent save on two devices can lose to one section, and matches how the
  panes save; one record for all five is simpler but makes a Cleanup save on
  one device race a Git save on another. Ground it against how the facility's
  kinds are cheapest to add, and quiz if it turns out to matter.
- **What stays device-local is deliberate**: the binds, the Memory Ceiling and
  the at-once numbers are facts about a machine (stage 02); Desktop is the
  app's own; Remote Access reads this machine; Repos is a registry of that
  machine's own paths and Components its install wizard, and a Plugin's pane
  draws its own disk — the ADR names all five. The invariant this stage
  completes is over the server's work settings, and nothing here is a reason to
  go looking at the other sections.
- **The Keeper's copy-in loses what becomes a record.** ADR-0024 has a Keeper
  write Cleanup, the whole at-once block, the conflict resolution, share on
  Done and the ignored comments into its Annex's `config.yaml` at every boot,
  *because* the settings page had no device select. Four of those and the
  side-by-side switch become records here, so they leave `Config::working_as`
  in this stage — the way the `instructions:` key left it in the commit that
  made the Instructions a record, and the `mcp_servers:` key in the one that
  made the MCP servers records — and the at-once numbers are what it goes on
  copying. Left in, the take-up would ignore a key the Keeper rewrote at every
  boot and say so in the log, and the Annex's file would disagree with its own
  records for good.
- **At-once numbers are not here.** They move onto the device tab in stage 02;
  this stage takes only the switch out of the Scheduling pair. The two stages
  are independent — whichever lands second leaves the Scheduling section
  holding the switch alone, cluster-wide.

## Proposed tasks (provisional)

1. **The record kinds and the merge** — the new kinds on the replicating
   facility, served to members beside the existing ones, with the
   newest-write-wins tests the other kinds have.
   - A save on one device reaches a member's read after a pull.
   - A removal never applies: these records are edited, not removed.
2. **Take-up out of config.yaml** — each key read once, dropped, stamped older
   than any edit; a device that never had one wipes nobody's; an Annex takes
   nothing up.
3. **The server obeys the record** — conflict resolution, share on Done,
   ignored comments, cleanup and the side-by-side switch read off the records
   wherever the server consulted `config.yaml`.
4. **The page saves keep** — the Git, Cleanup and Scheduling forms send their
   values only when their own form changed, the Instructions pattern; viewer
   suite covering a stale page not writing back.
5. **The Annex stops being copied to** — `Config::working_as` narrowed to the
   at-once numbers, and the Annex reading the four work settings and the
   side-by-side switch off its records as it reads the Instructions.
   - A boot copies the numbers and nothing else, and a key already dropped by
     the take-up stays dropped.
   - A cluster's Annex obeys a save made on its Keeper, and one made on any
     other device of the cluster.
6. **Docs** — the **Resolution strategy** term rewritten in CONTEXT.md,
   replacing its *Becoming* pointer: it says the strategy lives in
   `config.yaml` and that an absent key means merge, and after this stage an
   absent *record* is what does. CONTEXT.md checked besides for sentences that
   say these are a device's, the **Annex** and **Keeper** terms rewritten where
   they list what a Keeper copies in, and ADR-0024's *The Annex has no settings
   of its own* rewritten to what is left of it (the Cleanup and at-once section
   notes in `settings.rs` module docs too).

## Re-verify at start

- Assumes the replicating facility and its take-up live in
  `crates/server/src/replicating/` with the Instructions record
  (`instructions.rs`) as the one-fixed-uuid precedent, and kinds are served at
  `GET /api/peer/v1/records/<kind>`.
- Assumes the five values still live in `config.yaml` as `conflict_resolution`,
  `share_on_done`, `ignored_comments`, `cleanup` and `at_once.stages_side_by_side`,
  read through `crates/server/src/settings.rs`.
- Assumes the settings POST still carries *keep* shapes for replicated
  sections and the panes rebuild the rest from the last read
  (`web/src/settings/held.ts`).
- Assumes a Keeper still copies the five into its Annex at every boot —
  `Config::working_as` in `crates/server/src/settings.rs`, called from
  `InTheBox::working_as` in `crates/server/src/annex/booting.rs` — and that an
  Annex still takes nothing up (`replicating/instructions.rs` is the
  precedent for both halves).
- If stage 02 has not landed, the at-once numbers are still beside the switch:
  take only the switch, and leave the numbers device-local where they are.

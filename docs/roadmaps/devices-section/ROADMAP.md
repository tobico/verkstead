# Devices section roadmap

The Devices list leaves the Remote Access pane for a settings section of its
own: a tab per device of the cluster, each tab holding that device's reading
and its whole Sandbox configuration — readable and writable from any device
over the Relay — with linking behind a ghost **+** tab. Behind the move is one
invariant: **a setting is the cluster's or the device's** — a fact about one
machine lives on that machine's tab, and every setting about the *work* holds
for the whole cluster whichever device it was set from, which makes the Git
pane's three work settings, Cleanup and the side-by-side switch Replicated
records. What stands outside the invariant, the ADR names: the Desktop section
is the app's own, Remote Access is a reading of this machine, Repos is a
registry of that machine's paths, Components is its install wizard, and a
Plugin's pane draws its own disk. The decisions and their why are in
[ADR-0033](../../adr/0033-a-setting-is-the-clusters-or-the-devices.md), which
amends ADR-0020 and ADR-0024 and extends ADR-0028; CONTEXT.md carries a pointer
on each of the six terms it changes — **Devices**, **Remote Access**, **Sandbox
Configuration**, **Memory Ceiling**, **Resolution strategy** and **Place on the
server** — and the stage that makes each true rewrites the term.
`docs/design/verkstead.md` has a sentence of its own to rewrite, where it says
the Memory Ceiling is part of the settings page's Sandbox section.

Each stage is one feature: one branch, one review unit. Task chunkings inside
the briefs are provisional — re-grounded against the codebase when the stage
starts.

01 is the section itself: the move out of Remote Access, the tabs and the
linking modal, no storage change at all. 02 stands on it — the tabs are where
the sandbox lands — and brings the first relayed settings read and write, the
at-once numbers moving with the rest. 03 puts the work settings on the
replication facility ADR-0028 built and stands on nothing here: it can land
before, between or after the other two.

## Stages

- [x] 01: The Devices section — [brief](01-the-devices-section.md) — no dependencies
- [x] 02: A member's sandbox over the relay — [brief](02-a-members-sandbox-over-the-relay.md) — after 01
- [ ] 03: The work settings become the cluster's — [brief](03-the-work-settings-become-the-clusters.md) — no dependencies *(in progress: `roadmaps/devices-section/03-the-work-settings-become-the-clusters`)*

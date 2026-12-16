# The work settings become the cluster's

The five work settings that were device-local for no reason hold for the whole
cluster: the Git pane's conflict resolution, share on Done and ignored
comments, the Cleanup pane's trim and delete, and the side-by-side switch. A
save on any device is what every device's next read shows and what every
device's server obeys. The panes look as they did; what changes is that two
devices can no longer disagree.

Each of the five becomes a **Replicated record** on the facility ADR-0028
built, under one kind with a record per key, merged by its rules — the newest
write wins, the Device Id breaks a tie. Each key is taken up out of that
device's `config.yaml` once and dropped, the way the Instructions text was, and
from then on a hand-written key is ignored with a log line. What stays
device-local stays device-local, and the Keeper's copy-in into its Annex loses
the five as they land, keeping the at-once numbers it goes on copying.

Roadmap stage: [03: The work settings become the cluster's](docs/roadmaps/devices-section/03-the-work-settings-become-the-clusters.md)

## Tasks

- [x] 01: The record kind and the conflict resolution — [details](01-the-record-kind-and-the-conflict-resolution.md)
- [x] 02: Share on Done and the ignored comments — [details](02-share-on-done-and-the-ignored-comments.md)
- [x] 03: The Cleanup — [details](03-the-cleanup.md)
- [x] 04: The side-by-side switch — [details](04-the-side-by-side-switch.md)
- [x] 05: The Annex stops being copied to — [details](05-the-annex-stops-being-copied-to.md)
- [ ] 06: The words — [details](06-the-words.md)

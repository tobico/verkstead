# Stages in sequence

Running roadmap stages side by side has proved to cost more than it buys: a
roadmap's branches end up as many separate GitHub stacks, with not every stage
branching off the last, and putting them back into sequence to merge is
complicated. This makes the fan-out a choice. A tick on the Scheduling pane —
**Run stages side by side** — restores it; unconfigured, every roadmap runs one
stage at a time, so its branches form one chain, every stage branching off the
last, and every join rebase moves nothing.

The setting governs the scheduler only. Staging still declares the true
dependencies in `ROADMAP.md`, so flipping the tick back fans out again from the
next start — in-flight roadmaps included, the setting being read afresh at
every start like the limits beside it.

## Tasks

- [x] 01: The scheduler runs stages in sequence — [details](01-scheduler-in-sequence.md)
- [x] 02: The setting over the wire — [details](02-setting-over-the-wire.md)
- [ ] 03: The tick on the Scheduling pane — [details](03-scheduling-pane-tick.md)

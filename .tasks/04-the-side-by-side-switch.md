# 04. The side-by-side switch

## What to build

The last of the five: whether a roadmap works its stages side by side or in
sequence. Ticked on one device, a roadmap fans out on every device its stages
land on; the two at-once numbers it is a switch over stay each machine's own,
on that device's tab in the Devices section, and are not touched here.

The switch leaves the `at_once:` block in `config.yaml` the numbers stay in and
becomes a record of the kind at a fixed uuid of its own. It is taken up out of
that block once under its own marker, stamped older than any edit, and dropped
from it — the numbers left standing beside it, the block itself staying for
them — and a switch written back into the block by hand afterwards is ignored
with a log line. A block whose switch says only what the default says writes no
record, the default being off where nobody has said.

The Scheduling pane's tick speaks for the switch and saves itself at the press,
as it does now; every other form sends it keep-shaped. A **Concurrency** save
on a member's tab is about that machine's numbers and writes no switch record
at all, whichever device it was made from and whichever member it was made
about.

## Acceptance criteria

- [ ] Ticked on one device, a roadmap works its stages side by side on
      another, after a pull — and the two at-once numbers stay each device's
      own, unchanged by the save.
- [ ] A Concurrency save on a member's tab writes no switch record and moves
      no stamp, and a save of the switch writes neither device's numbers.
- [ ] The switch is taken up once and dropped from the block, the numbers left
      beside it in the file; a switch left at the default writes no record;
      one written back by hand afterwards is ignored with a log line.

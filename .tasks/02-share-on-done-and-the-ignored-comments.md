# 02. Share on Done and the ignored comments

## What to build

The Git pane's other two work settings join the kind task 01 declared, each at
a fixed uuid of its own: share on Done, and the comment rules a review's
comments are ignored by. A tick on one device shares on Done everywhere, and a
rule added on one device is a comment ignored on every device.

Both are taken up the way the strategy was — each key read out of this
device's `config.yaml` once under its own marker, stamped older than any edit,
dropped from the file, and ignored with a log line if it is written back by
hand — and both keep the rule that only a value the human chose is taken up: a
`share_on_done: false` that no tick ever set is dropped without a record, and
rules the file never held take nothing up.

The ignored comments stay the setting that travels as an action rather than a
value: the pane's own form sends the rules it drew, every other form sends them
keep-shaped, and a pattern that will not compile is still turned down at the
press rather than at some other section's save.

Neither record is ever removed: these settings are edited, and an empty rule
list is an empty list rather than an absence, so a removal never applies to
either.

## Acceptance criteria

- [ ] A tick on one device is a share on Done on another, and a rule added on
      one device is a comment ignored on another, each after a pull.
- [ ] A pattern that will not compile is refused at the press, and refuses no
      save made from another section of the page.
- [ ] Each key is taken up once under its own marker and dropped from the
      file; a default-valued key writes no record; a hand-written key
      afterwards is ignored with a log line.
- [ ] A save from any other section leaves both records' stamps where they
      were, and neither record is ever written as removed.

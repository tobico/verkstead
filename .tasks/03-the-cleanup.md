# 03. The Cleanup

## What to build

The Cleanup pane's two settings — how long an archived Conversation is kept
before its working tree is trimmed, and how long before the Conversation
itself is deleted — become the third record of the kind, so every device's
sweep works to the same answer. Days saved on one device are what another
device's sweep uses after a pull.

The whole `cleanup:` block is this record's value, both steps together: they
are one pane, one form and one save, and a step's days mean nothing without
whether that step is on. It is taken up out of `config.yaml` once under its own
marker, stamped older than any edit and dropped from the file, and a block
written back by hand afterwards is ignored with a log line.

The default rule holds here too, and the block is where it bites hardest: the
pane writes both steps' switches on every save whether or not anybody touched
them, so a block that says only what the defaults already say is dropped
without a record. Dropping the block cleanly means the key goes absent rather
than serialising as an empty mapping.

The pane speaks for the block; every other form sends it keep-shaped, so a page
drawn before another device's save never writes the old days back.

## Acceptance criteria

- [ ] Days and switches saved on one device are what another device's sweep
      uses, after a pull — and that device's pane draws them on its next read.
- [ ] A device whose file never held the block takes nothing up, and one
      whose block says only what the defaults say writes no record; either
      way the key is absent from the file afterwards rather than left empty.
- [ ] A hand-written `cleanup:` block after the take-up is ignored with a log
      line, and the record stands.
- [ ] A save from any other section leaves the Cleanup record's stamp where it
      was.

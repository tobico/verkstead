# 01. The record kind and the conflict resolution

## What to build

The work settings become a kind of **Replicated record** on the facility
ADR-0028 built — declared, served on the records route and pulled like every
kind beside it — and the first of the five goes through it end to end: a
resolution strategy picked on any device of the cluster is what every device's
next resolution session is told.

**One kind, a record per key.** The kind holds one work setting's value, and
which setting it is, is its uuid: five fixed uuids written down beside the
keys they stand for, the way the Instructions' one record is. This task
declares the kind and the first of the five uuids; the tasks after it add
theirs to the same kind, so each setting's save is merged apart from the
others and two devices saving different settings at once lose nothing.

The whole table of a kind deserializes in one read, here and on the member
being pulled, so a record this release does not know has to be readable as
*something* rather than failing the kind. Hence the body is a typed value with
a way through for one it cannot place:

```rust
#[derive(Serialize, Deserialize, PartialEq, Clone)]
#[serde(untagged)]
pub enum Fields {
    /// A setting this release knows, tagged by which.
    Known(Setting),
    /// And one a newer device wrote, kept as it arrived so a merge here
    /// neither drops it nor rewrites it.
    Unknown(serde_json::Value),
}
```

**The take-up is per key.** `conflict_resolution:` is read out of this
device's `config.yaml` once, stamped older than any edit and dropped from the
file, under a marker of its own — the way one Plugin language is taken up
apart from the rest — so the tasks after this one take up their own keys
without disturbing it. From then on a hand-written key is ignored with a log
line saying so.

**And only a value the human chose is taken up.** Every form on the settings
page sends all five settings on every save, so most devices' files hold
`conflict_resolution: merge` written on their behalf rather than picked. A key
holding the default is dropped from the file and no record is written for it,
which leaves the Device Id's tie-break deciding only ever between two real
choices.

**The page keeps what it did not draw.** The Git pane's select speaks for the
strategy; every other form sends it keep-shaped, the way they already send the
Instructions, so a page drawn before another device's pick never writes the
old strategy back.

The server needs nothing taught: every read of the five is through the
settings overlay, which lays the held records over the file.

## Acceptance criteria

- [ ] A strategy picked on one device is what another device's next
      resolution session is told, after a pull — and the pane on that device
      draws it on its next read.
- [ ] A device whose file never named a strategy takes nothing up and wipes
      nobody's pick; a device whose file holds the default takes nothing up
      either, and the key is gone from the file afterwards. An Annex takes
      nothing up.
- [ ] A hand-written `conflict_resolution:` after the take-up is ignored, with
      a log line, and the record stands.
- [ ] A save from any other section of the settings page leaves the record's
      stamp where it was, and the kind is served and pulled with the rest.

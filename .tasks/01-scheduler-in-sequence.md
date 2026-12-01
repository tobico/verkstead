# 01. The scheduler runs stages in sequence

## What to build

A new boolean in `config.yaml`, under the `at_once` section beside the two
limits, saying whether a roadmap's stages may run side by side. Absent,
unreadable or false means **in sequence**, which is the new default; true
restores today's fan-out. Lenient serde like every key beside it, stored as the
option and read through an accessor that defaults false, read afresh at the
point of use so a flip bites at the next start with no restart.

While stages run in sequence, every roadmap is driven **one stage at a time**:

- **Declarations are still honoured.** The ready set is computed exactly as
  today — a stage is ready when every stage it stands on has settled — and the
  lowest-numbered ready stage starts, alone. Strict file order was rejected in
  the grilling: it could start a stage before one its own line declares it
  stands on, such as a line saying `after 03` on stage 02.
- **The trigger is unchanged**: a dependency is satisfied by the stage before
  it settling, never by its pull request merging. The chain, the joins and the
  stage's branch base are untouched — run one at a time, each stage is cut from
  the top of the chain and its join rebase moves nothing, which is the point of
  the feature.
- **The server-wide conversations limit is untouched** and still in force.
- **The stored stages-at-once limit keeps its value and its meaning for when
  stages run side by side.** It is not consulted while in sequence: one is the
  mode, not a limit somebody set.
- **Continue a roadmap is clamped the same way**: the press starts the one
  lowest-numbered ready stage rather than every ready stage.

A ready stage held back because another stage of its roadmap is under way gets
a Timeline sentence naming the mode — that stages run in sequence, and what it
waits behind — rather than one naming a limit of one. On-screen copy rules
(`docs/copy.md`): short, plain, full sentences, no em-dashes. The viewer's
state words are unchanged — such a stage still reads *waiting for a place*.

Decisions from the grilling, so they are not reopened:

- **Scheduler only.** Telling staging to write in-order roadmaps was rejected:
  the roadmap file keeps the true dependency record, and the flip then reaches
  in-flight roadmaps at their next start.
- **Default in sequence.** An unconfigured Verkstead runs roadmaps one stage at
  a time. Existing tests that assume the fan-out must opt in.
- **Settle, not merge, stays the trigger.** ADR-0021's reason stands: a roadmap
  never waits on the human where it need not.

Write the decision down as a new ADR building on ADR-0021 — the fan-out stays
and becomes a choice, off by default, because a parallel roadmap ends up as
many separate GitHub stacks with not every stage branching off the last.
Update `CONTEXT.md`'s **Stage** entry — the paragraph on what starts and the
two limits — to carry the mode, in the glossary's own voice.

## Acceptance criteria

- [ ] With nothing configured, a declared roadmap with two ready roots starts
      only the lower-numbered one; the other starts when the first settles.
- [ ] With the key set true, both roots start, up to the two limits, exactly as
      today.
- [ ] Flipping the key in `config.yaml` changes what the next start does, with
      no restart.
- [ ] A held stage's Timeline sentence says stages run in sequence rather than
      naming a limit.
- [ ] Continue a roadmap starts one stage while in sequence.
- [ ] The ADR and the `CONTEXT.md` update land beside the behaviour.
- [ ] The server suite passes under the new default.

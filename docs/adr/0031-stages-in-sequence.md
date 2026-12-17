# Stages run side by side only where asked

Builds on [ADR-0021](0021-parallel-stages.md), *Stages run side by side*, and
revises one half of it: *What starts, and how many*. The fan-out stays, the
declarations stay, the chain and the joins stay, and the two limits stay where
they are. What changes is that running a roadmap's stages side by side is now a
**choice**, and it is off where nobody has made it.

Decided in the grilling of 2026-12-01, out of the human's own words: putting a
fanned-out roadmap back into sequence to merge it *"ends up being very
complicated, and I think it's often less work just to do everything in
sequence"*.

## What was there

Every roadmap fanned out. A settle started every stage whose dependencies had
settled, up to three stages of one roadmap and four Conversations across the
server, and *Continue a roadmap* started every ready stage the same way.

What that cost is the shape of the branches rather than the scheduling. A
roadmap's stages are each cut from the top of its chain and join it at their
finish, so stages worked side by side finish in whatever order their work takes
and the chain is built in that order — which is several GitHub stacks rather than
one, not every stage branching off the last, and a join rebase that has real
work to do. Setting the roadmap's limit to one was already a way to avoid it, but
it is a limit of one rather than a mode: it reads as a number somebody chose,
it is what a held stage is told, and nothing says that one is the ordinary way
to run a roadmap.

## The decision

**A roadmap's stages run in sequence unless Settings says side by side.**
`at_once.stages_side_by_side` in `config.yaml`, beside the two limits it belongs
with, drawn as a tick — *Run stages side by side* — in the Scheduling pane's
Concurrency part. Absent, false, or anything else that is not `true` runs every
roadmap **one stage at a time**.
*(Amended by [ADR-0033](0033-a-setting-is-the-clusters-or-the-devices.md): the
switch is a **replicated record** for the whole cluster, the key taken up out of
`config.yaml` once and dropped, and no record is what *absent* now means. The
two limits it was written beside are each device's own, on that device's tab, so
the tick stands in the Scheduling pane alone. Everything below holds as written,
read against the record rather than the key.)*

- **Off where nobody has said**, unlike every other default in that section. The
  others are the answer a human would have chosen anyway; this one is the answer
  they get before they have chosen, and the cheaper of the two to be given
  unasked — in sequence, a roadmap's branches form one chain, every stage is cut
  from the top of it, and every join rebase moves nothing.
- **The scheduler only.** Telling the staging skill to write in-order roadmaps
  was rejected: `ROADMAP.md` keeps the true dependency record whichever way the
  switch is set, so flipping it back fans a roadmap out again from the next
  start, in-flight roadmaps included. A roadmap written under one setting is not
  a roadmap that can only run under it.
- **Declarations are still honoured.** The ready set is computed exactly as it is
  side by side — a stage is ready when every stage it stands on has settled — and
  the lowest-numbered ready stage starts, alone. Strict file order was rejected:
  it would start a stage before one its own line declares it stands on, such as a
  line reading `after 03` on stage 02.
- **Settling, not merging, is still what satisfies a dependency.** ADR-0021's
  reason stands: a roadmap does not wait on the human where it need not. One
  stage at a time means the next stage starts as the one before it settles, and
  not when its pull request lands.
- **The server-wide limit is untouched** and still in force, as is everything
  ADR-0021 settled about what takes a place: a stage waiting on the human or
  waiting to join holds its roadmap's one place, and a halted stage keeps it
  until somebody Resumes or closes it.
- **The stored stages-at-once limit keeps its value and its meaning.** It is not
  consulted while the switch is off — one is the mode rather than a limit
  somebody set — and the pane draws that field disabled with the number still in
  it, so ticking the box again is the roadmap back at the limit it had. Clearing
  the field instead was rejected: it throws away something the human typed.
- **Continue a roadmap is clamped the same way.** The press stands in for
  whatever would otherwise have started them, so what it starts is what a settle
  would have: one stage.
- **Read afresh at the point of use**, the way the two numbers beside it are, so
  a tick flipped from a phone decides what the next start does with nothing
  restarted and nothing already running stopped.

**And a held stage is told the mode rather than a limit.** A ready stage waiting
behind a stage of its own roadmap gets a sentence naming what holds it — that
this roadmap runs its stages in sequence, and that one of them is already under
way — rather than ADR-0021's *this roadmap runs one stage at a time, and its
places are taken*, which would send the human to a settings field to raise a
number nobody set. The viewer's own words are unchanged: such a stage still reads
*waiting for a place*, because the word is the state and which of the two holds
it is the Timeline's to say.

## What is left open

- **Turning the switch on for one roadmap.** It is the server's setting, as both
  limits are. A Repo or a roadmap that wanted the fan-out while the rest of the
  machine ran in sequence was not asked for and has nowhere to be written down.
- **Saying that the chain would have been simpler.** Nothing counts what a
  roadmap's fan-out cost at its joins, so nothing suggests the tick either way.

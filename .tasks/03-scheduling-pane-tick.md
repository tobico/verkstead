# 03. The tick on the Scheduling pane

## What to build

The control, in the **Concurrency** part of the Scheduling pane: a tick
labelled **Run stages side by side**, off by default, saving at once the way
the Git section's *Share to pull request on Done* tick does — one request
carrying the whole file, the answer written back into the settings query.

While the tick is off:

- The **Stages of one roadmap at once** field reads disabled — its stored
  value still shown, nothing cleared — with a line beside it saying the limit
  applies while stages run side by side. The grilling chose disabled over
  editable.
- The Scheduling card's status line names the mode in place of the stage
  count: `stages in sequence · 4 conversations`. With the tick on it reads as
  today.

Copy per `docs/copy.md`: sentence case on the label, short plain sentences
beside controls, no em-dashes on screen, British spelling. Update the pane's
own doc comment, which today explains setting the roadmap's limit to one as
the way to run in single file.

## Acceptance criteria

- [ ] The tick draws from the settings read, flips with one press, and the
      card and the field follow without a reload.
- [ ] While off, the stages field is disabled, keeps its stored value, and the
      line says why.
- [ ] The card reads `stages in sequence · N conversations` while off.
- [ ] The viewer suite passes.

# 02. The setting over the wire

## What to build

The settings endpoint carries the new mode both ways, so the viewer can draw
and change it. The Scheduling section's view says whether stages run side by
side, beside the two limits and the places taken; the edit carries it back;
and the save endpoint writes it into `config.yaml` with the rest of the file.

Follow the existing shape end to end: the render crate's settings view and
edit types, the generated TypeScript (the generator's root-type list), the
server's save handler building the whole `Config`, and the positional
constructor plus the keep-what-the-page-never-drew paths.

Every settings pane sends the whole file on save, so every pane's save must
keep the mode exactly as it stands — the panes that today send the
concurrency section from what they read carry it along unchanged.

No viewer controls yet — that is task 03. This task is the wire and its tests.

## Acceptance criteria

- [ ] A roundtrip through the settings endpoint flips the key in
      `config.yaml`, and a read says the mode as the file has it.
- [ ] Saving any other section — Git, Cleanup, Languages, Instructions, MCP
      servers — leaves the mode untouched.
- [ ] The generated TypeScript types carry the field and the viewer builds.

# 06. The ceiling is configurable

## What to build

Replace the fixed 8 GB constant from task 02 with a value the human can set,
following the pattern the shared Rust build cache's size already uses:

- **A `config.yaml` key**, read at **every session spawn**, so a change applies
  to the next session without restarting the server. A missing, empty or
  unparseable value falls back to the default rather than refusing to start.
- **A per-device default of 8 GB from the module.** The packaged NixOS module
  passes the default the same way it passes the build-cache directory, so a
  device with nothing set in `config.yaml` gets 8 GB, and a device's generated
  flake (the Annex's, written by its Keeper) can set a figure suited to its own
  RAM. The ceiling is about the machine, so it is the device's, not copied from a
  Keeper the way the work settings are.
- **A settings-page control** that reads and writes the key, read and written
  through the settings API the way the other sandbox settings are. Its copy — the
  label, the help line, any unit — follows `docs/copy.md` (lowercase on screen,
  sentence case, British spelling, a plain sentence of explanation).

The ceiling the session is actually launched with is what task 04's primed
sentence names, so the figure the agent is told must be the one in force for that
session, not the constant.

## Acceptance criteria

- [ ] Changing the ceiling in `config.yaml` applies to the next session without a
      server restart; an absent or bad value uses the default.
- [ ] The module passes an 8 GB default, so a device with no key set is bounded at
      8 GB.
- [ ] The settings page shows and sets the ceiling, in copy that follows
      `docs/copy.md`.

# 09. Installs move to @opencode/cli

## What to build

Make setup put a 2.x opencode on every machine, and lift every 1.x install it
finds — the pick that dropped 1.x made setup the upgrade path, so no install
may be left behind.

The channels, as the grilling settled them off what each channel actually
ships today:

- **npm `@opencode/cli`** on Linux, Windows and Intel Macs. It ships native
  packages for every platform including darwin-x64, so the Intel-Mac vendor
  script — which explicitly refuses to install 2.x — is retired for npm.
- **Where `opencode-ai` (the 1.x package) is installed, setup removes it**
  and installs `@opencode/cli` in its place: two packages shipping the same
  `opencode` binary name cannot coexist, and an upgrade that leaves the old
  one shadowing the new has changed nothing.
- **brew stays the channel on Apple silicon** — its stable formula is
  already 2.x, so that arm's work is upgrading an install that is still on
  an old formula, not switching channels.
- **The Annex is untouched**: its nix expression already lands a 2.x
  opencode, and the grilling chose to leave it alone.

Setup's existing "is it there" check becomes "is it there *and 2.x*": a
machine whose opencode answers 1.x is a machine setup has work on, exactly
what task 08's refusal points the human at.

This task lands the code and verifies the Linux arm end to end on this
machine; tasks 10 and 11 verify the Windows and Mac arms where they run.

## Acceptance criteria

- [ ] On Linux: a machine with 1.x `opencode-ai` comes out of setup on
      `@opencode/cli` with one `opencode` on PATH answering 2.x, and a clean
      machine gets 2.x — both verified for real here, suite-covering the
      decision logic.
- [ ] The Windows and Intel-Mac arms take the same npm path in code, the
      Apple-silicon arm stays brew, and the Annex expression is unchanged.
- [ ] Setup treats a 1.x answer as work to do, not as installed.

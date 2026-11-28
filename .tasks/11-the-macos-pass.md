# 11. The macOS pass

## What to build

Prove the port on a Mac — the install channels split by architecture there,
and only a Mac can show either of them working.

- **On the Mac at hand, run setup for real** through the channel its
  architecture takes: brew on Apple silicon (upgrading whatever formula
  version is installed to the 2.x stable), npm `@opencode/cli` on Intel —
  the arm that replaced the vendor script, which refuses 2.x and is retired.
  The other architecture's arm is reviewed in code and left to CI; say so in
  the task's wrap-up rather than claiming it verified.
- **A real session end to end**: launch, at work, live transcript, idle,
  resume — same bar as the Windows pass.
- **The suite**: green on macOS.

As on Windows: whatever only shows here gets fixed on this branch as part of
the pass.

## Acceptance criteria

- [ ] Setup on this Mac lands a 2.x opencode through the channel its
      architecture calls for, verified for real, and the wrap-up names which
      architecture was verified.
- [ ] A real OpenCode session on macOS starts, shows at work, renders its
      transcript live, and ends on idle; resume works.
- [ ] The suite is green on macOS.

# 10. The Windows pass

## What to build

Prove the port on Windows — everything only Windows can show, on a real 2.x
there. The Brief's original measurements were taken against 2.4.2 on Windows,
so this pass is also where those claims meet the built backend.

- **Setup**: run it for real. A Windows machine on 1.x `opencode-ai` comes
  out on `@opencode/cli`, one `opencode` answering 2.x.
- **The session under ConPTY**: launch, the at-work state, the transcript
  and the end on idle — the state escape of task 03 read out of a ConPTY
  stream, which chunks differently than a Unix pty and is exactly where the
  cross-read buffering earns itself.
- **The suite**: green on Windows, including the 2.x fixtures and the fake
  opencode.

Whatever only shows up here — an escape mangled by ConPTY, a path shape in
the store rows, an npm quirk — gets fixed on this branch as part of the pass,
not filed away.

## Acceptance criteria

- [ ] Setup on Windows lands 2.x, lifting a 1.x install where one is found,
      verified for real.
- [ ] A real OpenCode session on Windows starts, shows at work, renders its
      transcript live, and ends on idle; resume works.
- [ ] The suite is green on Windows.

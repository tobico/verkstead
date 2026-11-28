# 01. Launch on the 2.x line

## What to build

Replace the 1.x launch arm with one a 2.x binary accepts, and keep everything
around it working: the session starts, works, and ends on idle exactly as an
OpenCode session does today.

The 1.x line is dead on 2.x, measured: the 2.x TUI rejects `-m`/`--model`
outright (it prints help and exits), and the `mini` subcommand that does take
`--model` rejects `--auto`. The top-level TUI flags that survive are
`--standalone --server --auto --continue --session --prompt`. So the 2.x line
is the TUI with:

    opencode --standalone --auto --prompt <brief>

- `--standalone`, because 2.x otherwise talks to a background service, and a
  sandboxed session must be whole in itself.
- `--auto` is still the one approvals-bypass flag, as ADR-0011 wants.
- `--prompt` still auto-submits the Brief, measured on 2.3.0.
- **The model moves out of argv and into the opencode config Verkstead already
  writes**, as the `model` key. Measured: a reachable config'd model wins; an
  unreachable one is *silently* dropped for the newest available. That silence
  is accepted — the drawn banner names what actually runs, and the human sees
  it on the screen.

Two environment facts, both measured:

- `OPENCODE_DB` is still honoured by 2.x (the default store path moved, the
  env var pins it), so the sandbox keeps setting it and nothing downstream
  moves.
- `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS` is dead: with it set to a
  day, 2.x still killed a shell tool call at exactly 120 s. A timeout the agent
  *passes* above the default is honoured, and no config key replaces the
  default (the 2.x schema's only timeouts are MCP and provider ones). Drop the
  env var; the loss is accepted.

Idle does not change in this task: 2.x still draws the `esc interrupt` at-work
label, measured under a PTY, so the existing at-work-line reading keeps
working until task 03 replaces it. The TUI still takes the alternate screen.

The fake opencode the suite launches moves to the 2.x argv shape with this
task, and asserts the model is in the written config rather than argv.

## Acceptance criteria

- [ ] A fake-2.x session starts from a Start press, shows at work, and ends on
      idle, with the suite green.
- [ ] The model the Pairing names lands in the written opencode config, and no
      `-m`/`--model` (nor any other 1.x-only flag) remains in the launch arm.
- [ ] `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS` is gone from the sandbox
      environment; `OPENCODE_DB` stays.
- [ ] The flags leaned on (`--standalone --auto --prompt`, config `model`) are
      re-verified against a real 2.x on this machine, and the release is named
      in the commit or the notes the code keeps.

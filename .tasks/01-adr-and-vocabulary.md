# 01. ADR-0032 and the vocabulary

## What to build

The decision, written down first, so every task after this one reads the design
off the branch rather than inventing it. No code in this slice.

Write **ADR-0032** under `docs/adr/`, in the house style of the ADRs around it
(a title, the context and the incident it answers, then a `## The decision`
section whose bullets each name the alternative they beat). It records:

- **A per-session memory ceiling.** Each Linux session runs in a cgroup of its
  own under a delegated subtree, with a hard ceiling (8 GB by default), swap
  denied (`memory.swap.max=0`), and `memory.oom.group=1` so the kernel kills the
  whole session cgroup atomically. `OOMPolicy=continue` on the unit is the second
  line. Rejected: `OOMPolicy=continue` alone (the runaway still grows against the
  whole VM, the global OOM killer picks any victim, the swap-thrash freeze
  stays); `systemd-run --scope` per launch (a D-Bus dependency where a delegated
  subtree the server writes itself is enough); an active PSI/events watcher that
  kills early (the kernel's own group kill at the ceiling, read at the reap, is
  simpler).
- **The auto-continue memory stop.** A memory kill is not a stop that waits for a
  press. The server writes a notice and carries the Conversation on by itself,
  priming the agent that it passed the ceiling. Rejected: a stop that blocks on
  the human every time (the human chose auto-continue with a message).
- **The loop is bounded.** Three memory kills in a row on one Conversation stop
  it for the human instead, with a push; a session that ends without a kill
  resets the count. Rejected: an unbounded auto-continue (a stubborn rerun would
  loop forever, quietly burning an account).
- **The amendment to ADR-0030.** A carried session is normally primed with one
  sentence and nothing about why it stopped. The memory kill is the one exception:
  the agent is told why, so it adapts rather than repeats.

Then teach the vocabulary. Update **`CONTEXT.md`** where a memory ceiling, a
memory kill and its carry-on belong — the **Sandbox** term at least, and
wherever the **Stopped** / **Carried Conversation** terms need the memory
exception. Update **`docs/design/verkstead.md`**'s *Execution and sandboxing*
section to describe the ceiling and the kill. Use the project's own words and
avoid the terms `CONTEXT.md` lists under *Avoid*.

Read `CONTEXT.md`, `docs/copy.md`, `docs/design/verkstead.md` and ADR-0030
before writing, as the project's `CLAUDE.md` requires.

## Acceptance criteria

- [ ] ADR-0032 exists and states the four decisions above, each with the
      alternative it beat, in the ADR house style.
- [ ] `CONTEXT.md` describes the ceiling, the memory kill and the carry-on in the
      house vocabulary, with any new term's *Avoid* list.
- [ ] `docs/design/verkstead.md`'s sandboxing section covers the ceiling and the
      kill.

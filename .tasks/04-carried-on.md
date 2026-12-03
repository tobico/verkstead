# 04. Carried on, and told why

## What to build

When a session is killed for memory (the fact task 03 records), Verkstead does
not leave the Conversation stopped and waiting. It writes a **notice** to the
Timeline saying a session ran out of memory and was carried on, and it **carries
the Conversation on by itself** — the same carry-on machinery ADR-0030 already
uses, which resumes the harness's own session so the agent comes back on its own
transcript rather than a fresh re-prime that could set it a different job.

The carried session is **primed with one sentence that says why**: that the last
session was killed for passing the memory ceiling, naming the figure (8 GB by
default — read the ceiling that was in force). This is the deliberate exception
ADR-0030 is amended for: normally a carried session is told nothing about why it
stopped, so the human isn't shown the bad news twice, but here the agent needs to
know so it adapts rather than reruns the thing that ran away.

**No push while it is carrying on.** The human sees the notice on the Timeline,
but nothing wakes their phone — nothing is waiting on them, because it carried
on. (The push comes only when task 05's cap trips into a real stop.)

The carry-on happens without anyone pressing anything: the kernel kill is not a
restart, so the server itself drives the next launch off the recorded memory
kill. Make sure the carried session really is picked up as the same
Conversation's work (ADR-0030's rule that the job must not change under a
carry-on), not a fresh session that re-derives a different job.

The classification (a memory kill becomes a notice-plus-carry-on rather than a
waiting stop) and the primed sentence are shared server logic and are
unit-testable with a synthetic memory-kill input — the end-to-end proof under a
real kill is task 07. Wording the human reads (the notice) follows
`docs/copy.md`; the primed sentence is agent-facing prompt text, in the
documents' register.

## Acceptance criteria

- [ ] A recorded memory kill writes a Timeline notice and relaunches the
      Conversation on the harness's own resume, as the same work.
- [ ] The carried session's prime names the ceiling the killed session passed.
- [ ] No push is sent while the Conversation is carrying on, and unit tests cover
      the classify-and-prime logic.

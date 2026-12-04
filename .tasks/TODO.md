# Session memory bound

A session that exhausts memory on a Linux Verkstead — the Annex on dragon in
particular — currently takes down `verkstead.service` with it: the kernel
OOM-kills the runaway, systemd's default `OOMPolicy=stop` stops the whole unit,
every session and the server die, and the restart drives the same Conversation
again, which re-runs the same thing. When the OOM killer doesn't act in time the
WSL VM thrashes swap and freezes instead.

This feature bounds each session so a runaway dies alone, is reported, and does
not loop. Each Linux session runs in its own cgroup under a delegated subtree
with a hard memory ceiling (8 GB by default), swap denied and `memory.oom.group`
set, so the kernel kills the whole session cgroup and nothing else. The server
reads `memory.events` as it reaps the exit, writes a notice, and carries the
Conversation on by itself — the agent resumes on its own transcript, primed with
a sentence saying it passed the ceiling, so it adapts rather than reruns. Three
memory kills in a row on one Conversation stop it for the human instead, with a
push. The decisions are recorded in ADR-0032, which amends ADR-0030 to let a
carried session be told why it was killed.

## Tasks

- [x] 01: ADR-0032 and the vocabulary — [details](01-adr-and-vocabulary.md)
- [x] 02: A session is killed alone — [details](02-killed-alone.md) — on linux
- [x] 03: A memory kill is told from a crash — [details](03-detect-memory-kill.md) — on linux
- [x] 04: Carried on, and told why — [details](04-carried-on.md)
- [x] 05: Three in a row stops for you — [details](05-three-in-a-row.md)
- [x] 06: The ceiling is configurable — [details](06-configurable-ceiling.md)
- [ ] 07: The VM test ties it together — [details](07-vm-test.md) — on linux

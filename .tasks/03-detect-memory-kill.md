# 03. A memory kill is told from a crash

## What to build

The server must know *why* a session's process tree went away: a kernel memory
kill is a different thing from an ordinary crash or a clean exit, and the slices
after this one act on the difference.

When a session is reaped, a process killed by the kernel for memory exits by
signal and carries no exit code — which on its own is indistinguishable from any
other signal kill. What tells them apart is the session cgroup's `memory.events`:
its `oom_kill` count is non-zero when the kernel OOM-killed something in that
cgroup. Read it at the reap, before the cgroup from task 02 is torn down, and
record on the session's ending that it was a memory kill.

This is Linux-only: it reads the per-session cgroup task 02 created. On the other
platforms there is no such cgroup and nothing to read, and a session there is
never a memory kill.

Reading the events is best-effort and must never get in the way: a cgroup that
has already gone, or a read that fails, means *not a memory kill* rather than a
failed reap or a leaked cgroup. The teardown in task 02 still happens.

Nothing acts on the recorded fact yet — tasks 04 and 05 do. This slice is the
reading and the record, demonstrable by a memory-killed session being marked as
one in the record while an ordinary crash and a clean exit are not.

## Acceptance criteria

- [ ] A session the kernel killed for memory is recorded as a memory kill; a
      clean exit and an ordinary (non-memory) crash are not.
- [ ] Reading `memory.events` never blocks or fails the reap, and never leaves the
      cgroup un-torn-down.

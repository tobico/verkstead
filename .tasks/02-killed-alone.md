# 02. A session is killed alone

## What to build

The core of the feature, end to end: a Linux session that exhausts memory is
killed inside its own cgroup, and nothing else dies. The server and every other
session keep running, and the WSL VM does not thrash swap.

Two halves land together, because neither works without the other:

- **The unit gets what a delegated cgroup subtree needs.** The packaged NixOS
  module gives `verkstead.service` cgroup delegation (so the server may create
  child cgroups and set memory limits within its own subtree) and
  `OOMPolicy=continue` (so a kernel OOM kill anywhere in the unit never stops the
  whole service). The existing hardening sets `ProtectControlGroups=true`, which
  remounts the cgroup tree read-only; delegation is meant to carve the unit's own
  subtree back out as writable, and **this slice owns proving that the server can
  actually write the memory files under the hardening as it stands** — adjusting
  the hardening only if it genuinely blocks the write, and saying why in a
  comment the way the other relaxations there are justified.

- **Each Linux session runs in its own cgroup.** When a session is launched on
  Linux, the server creates a child cgroup under its delegated subtree, sets a
  hard memory ceiling on it (a fixed 8 GB for now — task 06 makes it
  configurable), sets `memory.swap.max=0` so the session cannot touch swap, and
  sets `memory.oom.group=1` so the kernel kills every process in the cgroup
  atomically when it crosses the ceiling. The session's process tree is placed in
  that cgroup. When the session ends — however it ends — the cgroup is torn down.

This is the Linux bwrap sandbox alone. The seatbelt (macOS) and Windows account
renderings are untouched.

Also **size the session's `/tmp`**. Today it is an unbounded tmpfs; give it an
explicit size equal to the ceiling, so a `/tmp` fill can't be an unaccounted
growth vector.

A session the server kills on purpose (a step landing, a human's Stop) must not
be confused with one the kernel killed for memory — the teardown of the cgroup
is the same, but the reason the process exited is read elsewhere (task 03).

## Acceptance criteria

- [ ] A session that allocates past the ceiling is killed, and the server and a
      second concurrent session keep running.
- [ ] The session cannot allocate into swap; its cgroup is removed when it ends,
      however it ends.
- [ ] A `nix/vm-test.nix` assertion proves a runaway dies alone under the real
      packaged unit — the service survives, and the delegated subtree was
      writable under the hardening.

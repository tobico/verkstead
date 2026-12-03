# 07. The VM test ties it together

## What to build

Prove the whole flow under the packaged unit, in `nix/vm-test.nix`, the way the
existing `verkstead-sandbox-probe` subtest proves the sandbox surface under the
real `serviceConfig`. Task 02 already added the die-alone assertion; this slice
covers the reporting and the loop bound, which need a real kernel kill to flow
all the way through — the part that shared-code unit tests in tasks 04 and 05
cannot reach.

A probe that allocates past the ceiling, run under the unit's own hardening, so
that:

- it is killed inside its own cgroup while the service and a second probe keep
  running (confirming task 02 under this subtest too);
- the kill is detected as a memory kill (task 03), a notice is written and the
  Conversation is carried on rather than left stopped (task 04);
- three kills in a row trip a real stop that waits for the human (task 05);
- the delegated subtree really was writable under `ProtectControlGroups` and the
  rest of the hardening — i.e. the ceiling was actually set, not silently
  skipped.

This is a NixOS VM test and runs only on Linux. Follow the shape of the existing
subtests — a probe unit running the service's own config, reporting over the
journal, asserted from the Python test script.

## Acceptance criteria

- [ ] The subtest asserts a runaway dies alone, is detected, writes its notice and
      is carried on, and that three in a row trip the waiting stop.
- [ ] It asserts the delegated subtree was writable under the unit's hardening, so
      a hardening change that silently disabled the ceiling would fail here.

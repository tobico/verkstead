# 06. Memory sync and the mirror on the 2.x store

## What to build

Re-read everything the mirror and memory sync believe about OpenCode off a
real 2.x, and fix what drifted. The mechanism itself does not change: the
store is still carried newest-whole as a database with its `-wal` and `-shm`
siblings, under the same size cap, and `OPENCODE_DB` still pins the path —
measured, so nothing structural moves.

What this slice actually does:

- The sandbox's OpenCode notes were written off opencode 1.18.30 — the WAL
  claims, the logout-preserves-inode claim, the list of files OpenCode
  writes. Re-verify each against the 2.x release on this machine and rewrite
  the notes to name it. What 2.x no longer writes comes off the mirror
  allowlist (task 05 already took `auth.json`); what it newly writes gets a
  deliberate decision, not a silent pass.
- The memory-sync unit test that reads `SELECT … FROM session` moves to
  `session_v2`.
- One consequence to write down where the mirror code explains itself: the
  carried database now *contains* the `credential` rows. That is within one
  Account — its own store moving between its own sessions and devices — and
  the grilling ruled out version gates on transfer and mirror, so nothing
  blocks; but the note should say that logins ride the memory carry as a
  side effect, while task 05's export/import remains the channel that is
  *relied on*.

## Acceptance criteria

- [ ] Memory sync carries a real 2.x `opencode.db` whole, wal and shm beside
      it, and a session on the receiving end reads it.
- [ ] The mirror allowlist matches what a 2.x actually writes, and the
      sandbox's OpenCode notes name the 2.x release they were read off.
- [ ] Suite and unit fixtures that still spoke 1.x here are on the 2.x
      schema.

# 01. Carry a Claude log by something both ends agree on

## What to build

A carried Claude log that reaches every device of the cluster whatever each one
calls its checkout — or, where it cannot, a device that says so rather than
resuming from a copy that stops short.

**What stands today.** `transcript::filed` moves a carried Claude log under the
`projects/` entry this device's Worktree names, because inside the sandbox that
entry and the Repo's are the only two a session can see. That is right for the
device the work lands on. The way back is not, because the memory sync names the
same entry off each device's own directory name:

- the device about to run a session sends
  `stem = conversation.worktree.file_name()` — `mirroring::memory::pulled`;
- the device holding the account answers by joining that stem onto its own
  worktrees directory — `peer::memory`, and the Claude part is
  `projects/<entry of that path>` with `Whose::Everything` in
  `sandbox::root::Root::synced`;
- a device that cut its checkout before the branch was renamed keeps the old
  directory name for good: a Conversation coming home goes back into the
  checkout it already has — `peer::checkouts`, `standing`.

So once the log sits under the new name's entry, every device still carrying the
old name asks for an entry that does not hold it. Two ways that lands:

- **A device whose mirror is empty gets nothing**, finds no log, and falls back
  to Verkstead's own Resume with a Notice saying so. #336's *Not covered*
  paragraph names this half, and it is honest as far as it goes.
- **A device that still holds its own pre-move copy resumes against that.** A
  pull deletes nothing (`left_behind`, `written_down`), and `filed` asks first
  whether the log is already under this Worktree's entry — so the answer is that
  device's own copy, which stops where that device last left off. The session
  resumes the same id against a short transcript with nothing saying so, appends
  to it, and its write-back puts that branch of the history back into the
  account's old-name entry. One session id, two divergent logs, and a human
  reading a conversation that was picked up where it wasn't.

**Two shapes were put in the review and neither was chosen**, deliberately: the
measuring belongs to whoever builds it.

- *Name the part by the session rather than by the directory.* The question
  already carries every session id of the Conversation
  (`MemoryWanted::sessions`, which Grok's and agy's parts use through
  `Whose::Called` and `Whose::Databases`). A Claude part of that kind — the logs
  called `<id>.jsonl` and the directory beside each, wherever under `projects/`
  they sit — crosses whatever either end calls its checkout. `Whose::Called`
  walks directories rather than files, so this wants a variant of its own, and
  the receiving end's check that a file lands under the part it was labelled
  with has to take the new shape.
- *Make the stem the Conversation's rather than each device's.* The stem is only
  ever read off `conversation.worktree.file_name()`. A name agreed when the work
  is first cut and carried with the Conversation would close both halves, and
  the original bug with them. It is a schema and a protocol change, and it has
  to answer what a member on an older build sends.

**Three things worth knowing before measuring.**

- Claude Code appends to a log in place rather than rewriting it — checked on
  2.1.330 on Linux, the file growing on the same inode — so length is a fair
  test of which of two copies is the later one, if it comes to that. Check it
  again on the release in play, and on Windows, before leaning on it.
- A hard link into both entries looks like a fix and is not: a pulled file is
  written beside and renamed over, which breaks the link and forks the two names
  on the first write-back.
- In a launch the sync runs before the carrying decision and the sandbox is
  built after both (`sessions::Sessions::start`), so nothing has made this
  Worktree's `projects/` entry at the moment `filed` runs.

## Acceptance criteria

- [ ] A Conversation whose branch was renamed after its Worktree was cut carries
      its Claude conversation on in both directions — onto the device the work
      moves to and back onto the device it came from — and the log each resume
      reads holds every turn the Conversation has had.
- [ ] No device resumes a Claude session against a log that is a strict prefix
      of one another device holds: either the whole log reaches it, or it
      re-primes and the Timeline says why.
- [ ] Tested where the change sits: the part naming on both ends where the fix
      is in the memory question, `transcript::filed` where it is there.
- [ ] CONTEXT.md's **Carried Conversation**, and the fourth reason a
      Conversation gets Verkstead's own Resume, say what the rule has become —
      the gap #336 left under *Not covered* included.
- [ ] Whatever was read off a real claude is named with its release, as ADR 0006
      asks.

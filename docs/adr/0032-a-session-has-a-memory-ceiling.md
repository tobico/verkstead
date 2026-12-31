# A session has a memory ceiling

A **Sandbox** bounds what a session may *reach* and has never bounded what it
may *take*. This gives it the second bound: on Linux, each session runs under a
memory ceiling of its own, and a session that passes it is killed alone,
reported, and carried on with one sentence saying what happened to it.

It amends [ADR-0030](0030-a-cut-off-session-is-carried-on.md) in two places, and
the first of them is the note. A session carried on is told nothing about why it
stopped, because the stop wrote its own **Notice** and a second telling is the
same bad news twice; a session killed for passing the ceiling is the one
exception, because the thing it has to know is the thing it did. **The second is
the reading that decides there is a carry-on to put the note on**, and it is
there so that the first one happens at all: a kill lands before the session has
written a line of its step, so a run's cut-off read off what the **Worktree**
holds calls every kill a step that finished and sends no sentence anywhere.
Everything else about a carry-on stands word for word.

Decided 2026-12-03, out of the incident below. The machine it happened on is an
**Annex** ([ADR-0024](0024-the-annex.md)), which is where it was always going to
happen first: a NixOS inside WSL, capped by WSL's own default at about 47 GB of
RAM and 12 GB of swap, with every session of the human's Linux work on it.

## The incident

From 2 December 2026 the Annex on dragon froze or restarted over and over. What
did it was one session's `bun test`, which grew to between 43 and 46 GB within a
couple of minutes of starting — the whole of the box, give or take — and the
journal of each round reads the same three lines:

```
kernel: Out of memory: Killed process 27602 (bun) ... anon-rss:46092160kB
verkstead.service: The kernel OOM killer killed some processes in this unit.
verkstead.service: Failed with result 'oom-kill'.
```

Three things were wrong at once, and each is worse than the one before it.

**One session's growth was the whole machine's.** Nothing bounded a session: the
unit set no memory keys at all, bubblewrap put a session in no cgroup of its own,
and its `/tmp` was a tmpfs with no size on it. So a runaway inside one
Conversation was a runaway against the box, and where the kernel's own killer did
not act in time the VM thrashed its swap and stopped answering at all — which is
the half of the incident the journal has nothing to say about, because by then
nothing was being written down.

**One process's kill was every session's.** systemd's default `OOMPolicy=stop`
stops the whole unit when the kernel OOM-kills any process in it, and every
session runs under `verkstead.service`. So one test took down the server, the
sessions of every other Conversation, and — the service being the Annex's reason
to be up — the usefulness of the VM with it.

**And the way back in ran the same test again.** The restart's own pass picked
the Conversation up, the session that had been cut off was taken up where it
stopped, and the agent came back mid-turn with no idea anything had happened to
it and the same command still to run. Which is the carry-on working exactly as
written: ADR-0030 is *for* a session that nobody ended on purpose, and nothing
in it could know that this one had been ended by what it did.

## The decision

Each of the following was decided here, and the alternative named is what was
turned down.

- **A session runs in a cgroup of its own, under a ceiling of its own.** On Linux
  the server creates a child cgroup per session under the subtree systemd
  delegates to the unit, and writes three things into it before the session's
  process tree is placed there: `memory.max` at the ceiling — 8 GB where nobody
  has said otherwise — `memory.swap.max` at zero, so nothing of a session ever
  reaches swap, and `memory.oom.group`, so the kernel kills every process in the
  cgroup together. The group kill is what makes *killed alone* true in both
  directions: the whole session dies, rather than whichever child was fattest at
  the moment, and nothing outside the cgroup is a candidate at all. The cgroup is
  torn down when the session ends, however it ends.

  **And a Terminal is one of them, which is worth saying because it is the one
  a human is watching.** A Terminal and a Profile's login are launches of the
  same Sandbox, so each gets a cgroup and the same ceiling without anything here
  being about them — and a `bun test` typed into a Terminal by hand is exactly
  the thing the incident was made of. So a Terminal whose shell the kernel killed
  says so on its own screen, in the two facts the human's Notice opens with: what
  happened to it, and the figure it passed. A login says nothing, there being no
  screen to say it on and nobody waiting on one.

  **`OOMPolicy=continue` on the unit alone was turned down**, and is kept as the
  second line below. It answers the second of the three things that went wrong and
  neither of the others: a session with no ceiling still grows against the whole
  box, the kernel's own killer still picks its victim from everything on the
  machine rather than from the session that did it, and the swap-thrash freeze —
  where no kill comes in time for a policy to have an opinion about — stays
  exactly as it was.

  **A `systemd-run --scope` per launch was turned down.** It is the same cgroup
  with a dependency on the bus in front of it, and a session's launch is a path
  where a bus that is not answering has to mean something; a delegated subtree is
  a directory the server writes with the same calls it uses for everything else
  under the **Data Directory**.

  **And a watcher that kills early was turned down**: something of Verkstead's
  reading `memory.events` or the cgroup's pressure as a session runs, and ending
  it before the kernel would. The kernel's own group kill at the ceiling is the
  same outcome with nothing of ours in the way of it, read once where the session
  is reaped rather than watched for the whole time a session runs.

- **The session's `/tmp` is sized at the ceiling too.** It is a tmpfs, so what is
  written to it is the machine's memory under another name, and an unsized one is
  the same runaway by a path the ceiling does not see. A size equal to the ceiling
  rather than a figure of its own: two numbers to hold in mind where one does the
  job, and the question either of them answers is the same one.

- **`OOMPolicy=continue` is the unit's second line.** The ceiling is what should
  make a kernel kill inside the unit a thing that happens to one session; the
  policy is what makes it survivable where something is killed that the ceiling
  never covered — the server's own process, a compile server, a session on a
  device whose cgroup write did not land. A kill the ceiling did not cause is
  still not a reason to stop every other session.

- **A memory kill is read at the reap, off the cgroup the session ran in.** A
  process the kernel killed for memory exits by signal with no code, which is
  every other signal kill as well; what tells them apart is `oom_kill` in that
  cgroup's `memory.events`, read before the cgroup is torn down. The reading is
  best effort and never in the way: a cgroup already gone, or a read that fails,
  is *not a memory kill* rather than a reap that failed or a cgroup left behind.
  Which also says what the other two platforms are — a Mac's seatbelt and
  Windows' local account have no such cgroup, so no session there is ever a memory
  kill, and nothing of this reaches them.

- **A memory kill carries the Conversation on by itself.** It is not a
  **Stopped** Conversation waiting for a press: the server writes a Notice
  saying a session ran out of memory and was carried on, and drives the next
  launch itself, off the fact it recorded at the reap. Nothing reaches a phone
  while it is carrying on, there being nothing anybody is being asked.

  **A stop that waits for the human every time was turned down**, and it is the
  human's own call: a session that has just been told it took 46 GB has somewhere
  obvious to go next, and the thing worth waking somebody for is the Conversation
  that keeps doing it rather than the one that did it once.

- **And the carried session is told why, which is the amendment.** One sentence,
  beside the one ADR-0030 already sends: that the session before it was killed for
  passing the memory ceiling, with the figure that was in force. It is the one
  occasion where the ordinary silence about the stop is wrong, and the reason is
  the incident's own — the agent is mid-turn in its own thinking, and the thing it
  is in the middle of is what killed it. Told, it narrows the test, runs it in
  parts, or says it cannot be run here; not told, it runs it again, which is what
  the restart loop was made of.

- **Three memory kills in a row stop the Conversation for the human instead.** An
  auto-continue with nothing at the end of it is the same loop, quieter: an agent
  that is sure of its command runs it again every time it is asked. So consecutive
  memory kills are counted against the Conversation, the first two carry on, and
  the third is a real stop — one that waits for a press, carries the marks, and
  reaches a phone, because by then there is something only the human can decide.
  It is **Verkstead**'s own brake rather than a circumstance, which is what sends
  the push and what keeps the next server up from picking it up unasked.

  **The count is consecutive, and a session that ends without a kill resets it.** A
  long Conversation that hits the ceiling once a day is working; one that hits it
  three times with nothing in between is looping, and that is the whole of the
  difference the count is trying to read. **An unbounded auto-continue was turned
  down** for what it costs where it is wrong: an account spent overnight on one
  command, with a Timeline full of Notices nobody was woken for.

- **A wrap-up's fix session is the same** (*refined 2026-12-31*). One killed over a
  failing check or a conflict is carried on and told the ceiling like any other,
  where the next launch is about the same feedback, and the wrap-up that
  dispatched it ends as its replacement starts, so there is never a second one
  beside it. **And the kill is not counted as a go at the check**: a fix that was
  written and never pushed because its test suite took the box is no evidence
  that the check can't be fixed, and counted as one it stopped the run saying
  that fixing had been tried twice, which was not what had happened. What stops a
  run of kills is the count above, in the words that say so.

- **A wrap-up's batch session is carried on over the comments it was answering**
  (*refined 2026-12-31*). They are written down as addressed as the session is
  dispatched, so a kill that left them written down lost them: the wrap-up that
  carried on found nothing unanswered and settled over what nobody had seen to.
  They go back to being unread before the Conversation is carried on, the third
  kill's stop included. The batch dispatched about them next is the killed
  session resumed, with any Question Set it was idling on still open, and a
  fresh one where something more has been said since: a resumed session is sent
  the note rather than the comments, and would never hear of the new one.

- **The ceiling is the device's own, and read at every spawn.** A key in
  `config.yaml`, read where each session is launched the way the build cache's
  size is, so a figure changed from a phone applies to the next session with
  nothing restarted; absent, empty or unreadable is the default rather than a
  refusal to start. The packaged module passes 8 GB as the default, and the flake
  a Keeper generates for its Annex may pass a figure suited to that box's RAM. Not
  a work setting copied across the cluster: what a session may take is a fact
  about the machine it is taken from, and the one number that would be wrong on
  every other device of the cluster.

## What this does not change

Nothing about the **Sandbox**'s surface: the same binds, the same network, the
same **Built Root**. The filesystem is still the boundary, and this is a bound of
another kind beside it rather than a hole in that one.

Nothing about a **Stop**, a **Force stop** or the stops Verkstead already pulls:
they are recorded, marked and pushed exactly as they were. And nothing about the
occasions a Conversation is already carried on — an arrival, an answer that
widened a sandbox, *Keep it here*, and an ordinary session cut off part way
through — each of which keeps its own row, its own note of one sentence, and its
own clause on the **Timeline**.

**Except that it adds a second thing to the fourth of them, which this section
said it did not** (*refined 2026-12-15, after four sessions of a stage were
killed measuring a test suite's coverage and each was replaced by a fresh one
that measured it again*). The sentence naming the ceiling was to be the whole of
it, and the sentence was never sent: what a run reads *part way through* off is
what the session left standing in its **Worktree**, a kill lands while the
session is still finding something out, so it leaves nothing standing and every
such kill read as a session that had finished its step. No carry-on was written,
so there was nothing for the note to go on. A session the kernel killed for its
memory is therefore read as part way through whatever the **Worktree** holds,
which is the second place this amends
[ADR-0030](0030-a-cut-off-session-is-carried-on.md) and is written up in the
bullet of it that it amends.

Nothing on a Mac or on Windows, where a session is bounded by neither of these
and a runaway there is the incident as it stands. Said outright because it is a
gap rather than a decision that those platforms do not need one.

## What is left open

- **A ceiling per Conversation or per Repo.** It is the device's one number today.
  A Repo whose test suite really wants 20 GB raises the figure for every session
  on that machine, which is the bluntest thing that works.
- **CPU and disk.** The same cgroup can hold `cpu.max` and the same session can
  fill the Worktree's own filesystem, and neither is bounded here. Memory is what
  took the box down.
- **systemd-oomd.** `ManagedOOMMemoryPressure` on the unit would act on pressure
  before any ceiling is reached, which is a different question from this one — what
  to do about a machine that is short of memory for reasons no single session
  explains — and is worth asking once the ceiling has been running for a while.
- **Telling the human a session is near its ceiling.** Nothing watches a session's
  usage, so the first thing anybody hears is the Notice saying one was killed.

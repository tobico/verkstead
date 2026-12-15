# A cut-off session is carried on

Generalises the **Carried Conversation** of
[ADR-0020](0020-cluster-mode.md)'s *Transfer*, which is where a session ended
mid-turn was first picked up by the harness's own resume rather than replaced by
a fresh one, and joins the two occasions already borrowed from it:
[ADR-0028](0028-adding-from-an-answer.md), *The carrying-on is the Carried
Conversation's, on this device*, where an answer that widens the sandbox ends the
session waiting on it; and [ADR-0029](0029-work-is-placed-by-platform.md), where
*Keep it here* ends the session that asked to move the work. All three stand
where they stood. What this adds is the occasion none of them is: a session that
nobody ended on purpose.

The incident it was written for. Conversation 25 ran a Tinker under a Profile
bound on another device, so this annex ran it from an **Account mirror**; the
session asked a Question Set and sat idle; the other device refreshed that login
overnight and spent the refresh token the mirror's copy held; the human answered
at half past midnight, the session's own refresh failed, and the run stopped.
**Resume** was pressed, and what started was not the follow-up reading the three
answers: it was a fresh session that recomputed the job, decided the follow-up
was over and its work was on no pull request, and went to open one. The human
got the conversation back by typing `/resume` at the **Screen** by hand. Two
things had gone wrong at once — the agent's own thinking was thrown away, and the
job changed under it — and the second is the worse of the two.

## The decision

**A session cut off mid-turn is carried on; one that finished its step is not.**
*Cut off* means the session stopped before its step was done, whatever stopped
it. One whose step was done is left to Verkstead's own **Resume** exactly as it
was, because what comes after a finished step is a fresh session however anybody
decides it — there is no conversation to lose.

Each of the following was decided while this was built, and the alternative
named is what was turned down.

- **The occasion is read at the launch rather than written at the stop.** The
  other three occasions are each somebody's act, with something running to write
  the `continued_sessions` row as it goes. A stop is nobody's answer, and two of
  the ways a session is cut off leave nothing running to write anything: a crash,
  and a server killed or shut down, there being no graceful path out of this
  process. So the reading sits in the recompute that every way back in passes
  through — the human's press, a login's own carry-on after a sign-out, a
  restart's startup pass, and an arrival — and writes the row there for the
  launch after it to spend. Writing a row at each stop was turned down: it
  answers the stops that have something running to write one, and leaves the
  crash and the kill with nothing — and a shutdown hook for those is a promise a
  `SIGKILL` breaks. Which is also why a restart and a crash cost this nothing:
  there was never anything to run at either.

- **Mid-turn is the state's own reading, not a flag.** A **grilling**'s is
  unconditional — picking a direction moves the Conversation out of Grilling, so
  one still grilling with a session behind it was cut off whatever stopped it. A
  **run**'s is the state of the task it was building, read off `.tasks/` and the
  branch by the same reading the launch itself makes of them: every step of a run
  ends in a commit, so a session that left its work standing was part way through
  and one that got its commit in stopped between two steps. **Except a Stage's
  planning** (*refined 2026-11-30, after a planning session signed out reading
  its Answers and was started over*): it is the step that writes `.tasks/`, so
  before it lands there is no step there to read, and the backlog's reading
  said *between steps* over every planning cut off. So a Stage whose branch has
  written no backlog reads *part way through* — its landing is the plan commit
  and nothing else — by the same reading that decides the launch is the
  planning. **And except a session the kernel killed for its memory**
  (*refined 2026-12-15, after four sessions of a stage were killed measuring a
  test suite's coverage and each was replaced by a fresh one that measured it
  again*): a kill lands while the session is still finding something out, so
  there is nothing standing in the Worktree for the backlog's reading to see and
  every one of them read as a step that had finished. So a kill named on the
  newest session's ending row reads *part way through* wherever there is a
  backlog to have been in the middle of, whatever the Worktree holds — see
  [ADR-0032](0032-a-session-has-a-memory-ceiling.md), whose own sentence naming
  the ceiling is what that carry-on then sends. A **follow-up**'s and
  an **investigation**'s are how the session ended, a round of either being a
  conversation with nothing of it on the branch: a session taken away while it
  was running and one that fell over where it stood were each mid-sentence, and
  one that exited cleanly had the turn it was having. Reading the stop's own kind
  instead was turned down — a force stop over a run that had just committed is
  not a conversation anybody is losing, and a crash over one that had is not
  either.

- **An inline implementation and a roadmap's own writing are read where their
  session is launched.** Neither has a backlog to have been part way through, so
  what each of them is in the middle of is the artifact its one step ends on: the
  pull request an inline run goes to, and the document a roadmap's writing
  commits. Both of those are read by the driver that takes the run up rather than
  by anything in the recompute — an inline run asks GitHub over the network — and
  both of those drivers may come out as a wrap-up or a stop with no session in it
  at all. So the row goes in in front of the launch that carries the step on,
  which in each of them is the one arm that launches anything. Writing it in the
  recompute with the backlog's was turned down and is why these two were left out
  of the first cut: a row nothing spends sits there until the next session of the
  work takes it up, and that session is told to resume a conversation that had
  nothing to do with it. Which leaves one press to answer for, because it is the
  only one that reaches these two drivers meaning something else: a **Steer**
  writes nothing, the human saying what is to happen instead replacing the
  session that stopped rather than picking it up.

- **And a wrap-up's Review is the third of those** (*refined 2026-12-04, after a
  resumed review was started over from the branch*). This was first written with
  **Wrapping** left out altogether, on the grounds that a review whose session
  is gone had a rule of its own: the one session that could finish it was gone,
  no other is ever sent to finish somebody else's, and what it had decided, half
  done and never started were beyond asking. That rule predates this one and
  answers the same question worse — the session *is* there to be asked, because
  the harness kept the conversation it was having, and it is the one participant
  that read the branch, made the findings and read the human's picks. So the
  review joins the two above: unsettled, its session gone, however it ended, is
  cut off, and the row goes in in front of the one arm that launches anything,
  because a wrap-up's watchers may launch nothing whatever. **Read off the
  proposal standing**, the settle being the review's one turn boundary — a review
  settles when its session ends cleanly or sends the Conversation back to build
  what it split out — and that proposal is also the only evidence there is that a
  review session ran at all, so a review that went before it had asked anything
  is read as a branch nobody has read. **And read off the session that asked it
  still being the newest on the record** (*refined 2026-12-04, after a review
  that could have been carried on from a check's fix session*), which is the same
  reading's other half rather than a second question of its own: the proposal
  says a review session ran, and this says the conversation the record would
  carry on is that session's. What a cut-off row names is the Conversation's
  newest session whatever it was sent for, nothing recording a role, and the
  review reads this inside a Turn it may have queued hours for — so a fix session
  dispatched at a red check in the window between a way back in and that queue
  landing is the newest session with no part in the review, and carried on as the
  review it would settle one over a branch nobody read. Compared by the session's
  name rather than by the order of the Events, so that a conversation already
  carried on once still answers yes: a resumed session prints into a Capture of
  its own, newer than the Set, and that Capture carries the name of the session
  it resumed. **And the Set it was idling on stays open
  across the stop**, answerable from a phone while the run waits, which is the
  second and third occasions' reversal rather than a rule of the review's.
  Closing it at the stop was turned down for the reason it was ever done: it was
  Verkstead reaching for the lock on the human's behalf because it knew the
  reader had gone, and the reader has not gone. What is left of that is the
  launch, which locks it on every way its own resume comes out *no* and reads the
  branch afresh instead.

- **And every way back into a wrap-up means the same thing by the review it
  finds.** The ways of starting a wrap-up's watchers used to differ over exactly
  one thing, and it was this: a review found already asking was a stop where a
  server found it and something to read past where the human had pressed Resume.
  With the carry-on there is nothing left to differ over — the session that asked
  is picked up whoever is looking — so the argument that said which went away,
  and the restart's startup pass, a login's own carry-on and an arrival each
  carry a cut-off review on with nobody asked, the way they carry on every other
  state. The resolve press needs no exception for reaching a settled review:
  being settled is what it reads off the record, and a settled review launches
  nothing.

- **And a roadmap's own writing is mostly a grilling's cut-off, not this one.** A
  roadmap Conversation passes straight from Grilling to Wrapping — its building
  belongs to its Stages — so the session that writes the document is the grilling
  session reading on into the staging skill, and one cut off doing that is carried
  on by the grilling's unconditional reading. What the launch reading answers for
  is the window on the other side of a steer into Implementing: a staging session
  launched there and cut off before it had written a word. Worth writing down
  because the two readings look like alternatives and are not — a roadmap
  Conversation reaches the second one only by being steered.

- **The job must not change under a carry-on.** A launch with a conversation
  standing to be carried on *is* the session that was cut off, resumed, so what
  it works is its own turn's to decide. The drivers that re-derive a job before
  launching ask whether one is standing before they re-derive it: a follow-up is
  picked up as that follow-up rather than diverted into opening a pull request,
  and a backlog with nothing left in it is carried on rather than decided again
  — as the finish where this branch wrote that backlog and worked it to empty,
  and as the planning where it is a stage that never wrote one, the finish's
  landing being `.tasks/TODO.md` gone and the planning's being the same file
  arrived, so reading either as the other sees a session out against a rule its
  own commit makes false.
  This is the incident's own fix, and it is the half that was not about losing
  context: a recompute is the right answer for a fresh session and the wrong
  question entirely for a resumed one.

- **Every way a session is cut off, by that one reading.** A sign-out stop, a
  sign-out on a login replaced since, a **Force stop**, an **Agent Profile** out
  of usage window, a stall found over a session that fell over, a harness that
  exited or crashed mid-turn, and a restart, a kill or a shutdown over a session
  that was running. The plain **Stop** needs no rule of its own: it lets the step
  it found reach its own end, so the session it stops is one whose turn was over
  and the reading says *between steps* about it by itself. A **Steer** never
  reaches the reading at all — the human saying what is to happen instead
  replaces that session, which is ADR-0020's rule unchanged.

- **A stop waiting for a press keeps its cut-off until the press.** A restart
  leaves a stop somebody decided on exactly where it stands, so it reads nothing
  and writes nothing down, and the force stop answered the next morning finds
  the session that stopped as it stood. Which falls out of reading at the launch
  rather than at the stop: the question is asked where a session is about to
  start, so a Conversation nothing is starting for has nothing written against
  it.

- **The note is one sentence, and says nothing about why it stopped.** The stop
  wrote its own **Notice** at the time, and a second telling is the human reading
  the same bad news twice. The **Question Sets** the session was idling on are
  named under the ids they already have — nothing moved, so nothing was
  renumbered — with the `verkstead answers` line that fetches the Answers, and
  they are left **open** rather than locked, as the second and third occasions
  leave theirs: the reader is the one coming back. No note at all was turned down
  for a mechanical reason that is worth writing down — every harness takes the
  prompt as its first turn, so an empty note is a resumed agent sitting at its
  prompt until the stall sweep stops it.
  *Amended by [ADR-0032](0032-a-session-has-a-memory-ceiling.md), **A session
  has a memory ceiling**: a session the kernel killed for passing its ceiling is
  told why, in one sentence naming the figure it passed, because what it is
  mid-turn in is the thing that killed it. That is the one exception, and the
  rest of this bullet holds for every other way a session is cut off.*

- **And the Timeline says which of the two it was**, in a clause of the cut-off's
  own: the session that was resumed, or the reason it was not. Four of
  ADR-0020's five reasons still part the two outcomes. No session on the record
  is one of them here, read by the launch itself rather than known at an arrival
  — a session that really ran under a backend that names none, and one whose own
  id was never written down — and a Pairing on another harness, a record that is
  not where the harness will look for it, and the harness refusing are the other
  three. The memory switch is not one here, for ADR-0028's reason: nothing
  moved, so the Conversation's own home holds the log either way. And a
  Conversation no session ever ran for says nothing at all, there having been
  nothing to cut off.

- **And the account readers begin again where the resumed session does.** A
  harness that resumes a conversation draws it again, so the sign-out line or the
  exhausted-window line the run stopped on the first time lands back on the
  terminal, the frame and the **Capture** of a session whose account is perfectly
  good. Every reader that can stop a run opens where this session does: what it
  has printed is empty, the frame is the one it draws, and the log is followed
  from the length the launch measured before it started. The log is the one of
  the three that needed it, being the one record that outlives a session.

- **And an opening is not enough where the line is drawn again into it**
  (*refined 2026-12-04, after a carried-on run was stopped at once by the banner
  its resume drew*). The clause above answers for the record a resumed session
  inherits and for nothing else: a line drawn afresh onto an empty terminal is
  in front of every reading, however the reading opened. claude's `/login` line
  is read in its log alone and is therefore answered by that offset — see
  [ADR-0022](0022-verkstead-runs-the-login.md) — and its usage-window banner is
  not, being written as a record of claude's own kind rather than as the failed
  turn's answer, so nothing of it reaches the Transcript to be read there at
  all. That one is answered by the **latch** instead, the one the repaints of a
  wait are already held off by: a carried-on session of a backend that draws
  what it resumes is watched with it raised, so the redraw reads as the wait
  already stopped on, and the first look that finds no banner in any record with
  the session still printing hands the reading back. What this costs is the
  window between the resume and the session moving past its own past, in which a
  window really run out of lands as the ordinary stall — and the alternative,
  reading the banner in a record that never holds it, is a run that is never
  stopped for a window at all.

## What this does not change

The three occasions above keep their own rows, their own notes and their own
clauses on the Timeline, and the guard that the cut-off reading writes nothing
where a row already stands is what keeps them theirs. Nothing about a stop
changes: it is recorded the same way, marked the same way, and reaches a phone
or does not by the same rule — what changes is what the press after it starts.
A Conversation that finished its step still gets Verkstead's own Resume, which
is a complete way to take work up. **Wrapping** is still the state whose press
starts the five watchers rather than a session, and the cut-off it reads is the
**Review**'s alone: the other four watchers are pollers with no conversation
behind them, so a wrap-up with nothing to review is a press that reads nothing
and writes nothing down. And nothing here is the human's to answer: both outcomes
are a session appearing on the Timeline, and the clause beside it is there to say
which, not to ask anything.

Two neighbours of the incident were deliberately left out, and both are easier
with this in place: a mirrored sign-out carrying on by itself where the bound
device's login has been replaced since, and a **Notice** that names *dragon*
where two devices are called that.

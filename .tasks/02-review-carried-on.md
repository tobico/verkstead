# 02. Carry a cut-off review on from the press

## What to build

A review whose session is gone is today a stop that reads afresh: the unanswered
Set is closed as the stop is raised, and Resume reads the branch over in a
session as new as the first. That rule predates ADR-0030, whose carry-on brings
back the very session that made the findings — so the review becomes the
reading's ordinary case rather than its one exception.

The reading: **unsettled and its session gone, however it ended, is cut off.**
The review settles only when its session ends cleanly (or sends the Conversation
back to build what it split out), so the settle is its one turn boundary — a
session that exited cleanly with its Set still unanswered is cut off too, and is
resumed to re-await the answers rather than stopped as abandoned.

The row is written in front of the review launch and spent by the launch itself,
the way the inline implementation and the roadmap's own writing write theirs:
the wrap-up's watchers may launch nothing at all, so nothing is written in the
recompute. With a conversation standing to be carried on, the review session is
resumed with the harness's own resume, re-taking the Turn on the Worktree as any
review does. The Set the gone session was idling on **stays open across the
stop**, answerable from the phone while the run waits, and the stop's words stop
claiming the questions went off. An answered Set whose session went mid-fixing
is picked up by the same rule: the resumed session reads back the answers it was
acting on.

Where the launch falls back to Verkstead's own Resume — the harness refusing, a
record that is not where it looks, a Pairing on another harness, the Profile's
memory off — the Set is closed **then**, and the branch is read afresh exactly
as today, the reason said on the Timeline as every fallback is. And a Steer
still replaces the gone session rather than picking it up, as it does
everywhere else.

## Acceptance criteria

- [ ] Resume over a review stopped mid-flight resumes the review session — the
      same session id, the carried-on Notice on the Timeline — with its Set
      still open, held in a test.
- [ ] The fallback to a fresh reading closes the Set and says why on the
      Timeline, and the fresh session reads the branch as it then stands.
- [ ] A review session that went after its Set was answered is carried on, and
      the wrap-up still settles on its clean end.
- [ ] The stop raised over a gone review no longer claims its questions were
      closed.

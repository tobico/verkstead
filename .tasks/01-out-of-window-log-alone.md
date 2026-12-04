# 01. Read claude's out-of-window line in its log alone

## What to build

A conversation carried on past an out-of-window stop is stopped again the moment
it comes up: claude draws every message of a conversation it resumes, the old
*Usage limit reached* line among them, and the out-of-window Watch reads a claude
session's terminal and frame as well as its backend's own log — so the redraw
reads as a fresh limit and the run stops at once. The sign-out watcher hit
exactly this failure and was fixed by reading claude's sign-out in its log alone
(the per-record rule the sign-out module calls `ReadIn`), the log being followed
from where the new session begins in it, so the line a run stopped on sits
behind the reading however often a resume draws it again.

Give the out-of-window Watch the same per-backend rule: claude's limit phrase is
read in its backend's log alone. Codex and grok stay read in every record —
nobody has watched their redraws — and a backend with no phrase stays skipped.

**Verify first that claude writes the limit line into its log.** The incident's
line was `● Usage limit reached · continuing automatically at 10pm · esc to
cancel`, and the redraw tripping the watcher implies the line is in the log,
since what a resume redraws is the log — but prove it against a real log before
building on it. **If it turns out to be screen-only**, the human has already
approved the fallback, so build that without asking again: keep all three
records for claude, and have a carried-on session's Watch start with its latch
raised — released by the first thing printed that is not the banner — so the
redraw never stops the run and a genuinely fresh banner after it still does.

## Acceptance criteria

- [ ] A claude session carried on past an out-of-window stop is not stopped
      again by the redrawn line — held in a test, the way the sign-out fix's
      tests hold the same promise.
- [ ] A genuine limit hit by a carried-on claude session still stops the run,
      the reset words read off the new line.
- [ ] Codex and grok are read in every record exactly as before, and a backend
      with no phrase is still skipped.
- [ ] The documents that describe the three-record reading carry the claude
      rule: the limits module's own account, the ADR covering the out-of-window
      stop, and CONTEXT.md's clauses under **Stopped** and **Carried
      Conversation** about where a carried-on session's records open.

# 08. The version on the record, and the 1.x refusal

## What to build

Know which opencode a Profile runs before a session starts on it: probe the
binary, keep the answer, put the release on the record, and refuse 1.x by
name.

- **The probe** runs `opencode --version` and caches the answer — once per
  Start press at most, never per poll. The precedent to follow is the
  signed-out check that already runs a harness at press time and remembers
  what it said; the cached version sits beside the other per-Profile harness
  readings and feeds the same broken-Profile machinery.
- **The record names the release.** Every OpenCode session's record carries
  the version that ran it — that is what makes a measured behaviour (an
  escape shape, a store schema) attributable later, and it is the whole of
  what the grilling wanted from version-awareness: no gates anywhere else.
  Transfer and mirror stay ungated deliberately.
- **A 1.x binary refuses Start** the way a broken Profile does today: a new
  broken-variant flowing through the render enum, the generated viewer
  types, and the viewer's trouble copy — a refusal that names the Profile
  and points at setup, in the voice `docs/copy.md` sets. Not an error, not a
  silent fallback: the 1.x launch arm no longer exists, so starting would
  only fail strangely later.

A binary that answers with neither a 1.x nor a 2.x version (or does not
answer) stays what it is today — missing or broken by the existing readings —
this task adds no new suspicion beyond the 1.x case.

## Acceptance criteria

- [ ] A Start on a Profile whose `opencode` reports 1.x is refused by name,
      pointing at setup, through the same surface other broken Profiles use.
- [ ] The probe's answer is cached — one run per press, suite-covered — and a
      2.x Profile starts untouched.
- [ ] The session record names the opencode release that ran it, visible
      wherever the record already names the harness.

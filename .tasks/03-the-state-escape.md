# 03. The state escape

## What to build

Teach the server to read the state escape the 2.x TUI emits, and take two
things from it: the opencode session id, and the working/idle state.

Measured on 2.3.0 under a PTY: the TUI emits an OSC sequence numbered 7501
whose payload is colon-separated key=value fields — a `state` of `working`,
`idle` or `clear`, the opencode session id as `id=ses_…` (present once the
session exists), an `app=opencode` marker, and a base64 title. It arrives in
the ordinary byte stream of the terminal.

Nothing in the server extracts escapes today — the capture path only *skips*
OSC sequences whole, and the screen model's vt crate keeps the grid without
exposing OSC payloads. So this is a small new streaming scanner on the relay
path, and it must buffer across reads: a sequence can split between chunks
exactly the way UTF-8 already does there, and the existing cross-chunk
decoding is the pattern to follow.

**The session id** comes from the first escape that carries one. The store
finder from task 02 stays as the fallback — the escape is how the id arrives
early and surely, the finder is what answers when no escape ever comes.

**Idle** follows the reported state, as a new way of judging beside the two
that exist (the drawn at-work signature, and plain byte-quiet):

- Until the first state escape arrives, judge the session the way a backend
  with no signature is judged — byte-quiet. That keeps a 2.x build that stops
  emitting the escape from being unreadable.
- Once escapes flow, `working` holds the session at work and `idle`/`clear`
  start the road to rest — **through the existing three-second-quiet check**,
  kept deliberately: the escape says the agent believes it is done, the quiet
  confirms the screen has settled.
- The long-stop stays behind all of it, unchanged, catching a session whose
  `working` never ends.

The drawn `esc interrupt` signature retires with this task — the escape is
the 2.x way, and the byte-quiet fallback covers its absence.

The fake opencode in the suite learns to emit the escape (and one variant
that never does, for the fallback), and the cross-chunk split gets a test of
its own.

## Acceptance criteria

- [ ] The opencode session id is known as soon as the escape carries it, with
      the store finder still answering when no escape arrives.
- [ ] Working and idle follow the escape on a fake that emits it, through the
      three-second-quiet check; a fake that never emits it is judged
      byte-quiet, and the long-stop still ends a session whose at-work state
      never clears.
- [ ] An escape split across two reads is parsed whole, suite-covered.
- [ ] The payload fields leaned on are re-verified against a real 2.x on this
      machine, naming the release.

# 02. Read the 2.x store

## What to build

Move the store reader off the 1.x tables and onto the 2.x schema, so a 2.x
session's transcript renders live again. After task 01 a session runs but the
reader finds no `session`/`event` tables in a 2.x store and falls back to
Capture-only; this task gives it back the store.

The 2.x schema, read off a real 2.3.0 store:

- `session_v2` — id, project_id, workspace_id, parent_id, directory, path,
  title, version, timestamps. This is the session row.
- `session_message` and `session_part` — the conversation itself, message
  rows with their part rows.
- `event` still exists but is **unused** — nothing in 2.x writes the 1.x
  event stream, so the reader cannot stay on it.

What the reader keeps, unchanged in spirit:

- **The finder**: newest `session_v2` row for the session's directory, the
  same bargain as today's finder on `session`.
- **The cursor**: the reader polls forward from where it left off; pick the
  2.x column that gives a stable ordering the way `seq` did.
- **Read-only, with the one exception** the grilling kept: the single
  directory rewrite for a carried session (task 04 moves it to `session_v2`).
- **The unreadable-store fallback**: a store whose shape this build does not
  recognise still turns the session Capture-only after the same few polls,
  never an error. That now covers a *future* 3.x store the way it covered 2.x
  until this branch.

On the render side, a new dispatch turns `session_message`/`session_part`
rows into transcript lines. The 1.x dispatch (`message.part.updated.1` and
kin) **stays**: lines already on the record were written by it and the record
outlives the backend. Use `opencode session export` output as the reference
for what the part shapes mean — it prints the same messages and parts as
clean JSON — but read the rows from the store, not the exporter.

The inline-SQL 1.x fixtures in the reader's unit tests and the suite's
`opencode_store()` move to 2.x DDL written off the real store (transfer's
fixtures move in task 04 with the rewrite they exercise).

## Acceptance criteria

- [ ] A session on a 2.x store fixture renders a live transcript: prompts,
      replies and tool calls appear as rows arrive.
- [ ] The finder returns the newest 2.x session for the directory, and the
      cursor never re-renders rows it has already read.
- [ ] A store with neither the 1.x nor the 2.x shape still falls back to
      Capture-only, suite-covered.
- [ ] Stored 1.x transcripts still render exactly as before.

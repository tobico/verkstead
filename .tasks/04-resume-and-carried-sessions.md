# 04. Resume and carried sessions

## What to build

Resume a 2.x session into its own opencode conversation, and keep a Carried
Conversation landing in its new home.

**Resume** stays what it was in shape: the launch line from task 01 gains
`--session <ses_id>` when the Conversation carries an opencode session id
(which task 03 now reads off the escape). Measured on 2.3.0: starting with a
session id from *another* directory runs the session in the directory its
store row records — the 1.18.31 behaviour holds — which is exactly why the
rewrite below exists.

**The directory rewrite** moves to the 2.x table. The one write the reader is
allowed — rewriting a carried or brought session's recorded directory so a
resume lands in the Conversation's new home — becomes

    UPDATE session_v2 SET directory = ? WHERE id = ?

The grilling kept this bargain deliberately: 2.x offers `session import`, but
it refuses an id already in the store, so it cannot re-home a session that is
already there — the direct write remains the only way, and it stays the single
write against an otherwise read-only store. Check whether the sibling `path`
column on `session_v2` also encodes the home and needs the same rewrite;
decide off what a real 2.x does when the two disagree, and name the release.

The transfer suite's inline 1.x fixtures (`opencode_store`, `opencode_session`
and kin) move to the 2.x schema with this task, since the rewrite is what they
exercise.

## Acceptance criteria

- [ ] An ended 2.x session resumes into the same opencode session: the old
      rows are still its transcript and the new turn lands after them.
- [ ] A Carried Conversation re-homed to a new directory resumes there, not in
      the directory it left, suite-covered on 2.x fixtures.
- [ ] The store stays read-only but for the one rewrite, and the rewrite
      matches what a real 2.x resume actually reads, release named.

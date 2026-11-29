# A Claude log that crosses whatever each checkout is called

One finding of the review of **Carry a Claude conversation on when its branch was
renamed** (#336), split out because it is the memory question's naming rather
than anything the move itself can fix.

The move that pull request added puts a carried Claude log under the entry of
`projects/` that *this* device's Worktree names, that being the only entry a
session can see besides the Repo's. The memory sync names that same entry off
each device's own checkout directory name — so once the log has moved, a device
whose checkout still carries the old name asks for an entry that no longer holds
it, and the one that still has its own pre-move copy resumes from that instead.
The task below is the whole of it.

## Tasks

- [ ] 01: Carry a Claude log by something both ends agree on — [details](01-a-log-that-crosses-by-name.md)

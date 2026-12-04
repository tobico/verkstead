# Resume carry-ons

Two fixes to how a stopped session is picked up again. A conversation carried on
past an out-of-window stop is stopped again the moment it comes up, because the
out-of-window reader trips on the old banner claude redraws; and the wrap-up's
review is the one session ADR-0030 left out, so resuming a stopped review throws
away that session's whole reading of the branch and closes the questions it
asked. The grilling settled both: claude's limit line is read in its log alone,
the way its sign-out already is, and a review cut off — unsettled, its session
gone, however it ended — is carried on from every way back in, its Set left
open, with the fresh reading kept as the fallback.

## Tasks

- [x] 01: Read claude's out-of-window line in its log alone — [details](01-out-of-window-log-alone.md)
- [x] 02: Carry a cut-off review on from the press — [details](02-review-carried-on.md)
- [ ] 03: Every other way back in carries a cut-off review on — [details](03-every-way-back-in.md)
